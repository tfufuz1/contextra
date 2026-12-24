//! # Modul: collection::resume
//!
//! **Zweck:** Führt angenommene Löschungen zu Ende: offene Journal-Aufträge, Absichten ohne
//! Auftrag und Folgeschritte beendeter Aufträge (Quellenzustand, Löschbeleg). Aufgerufen von
//! `erase`, vom Wiederaufnahme-Worker und von `Engine::resume_erasures`.
//!
//! Sperrreihenfolge überall: Dokumentsperren, dann [`ErasureDriver::run`](crate::erasure::driver::ErasureDriver);
//! die Wiederaufnahme hält davor `resume_check`. Offene Journal-Aufträge laufen nur unter `run`
//! ([`CollectionHandle::drive_open_jobs`]).
//!
//! Invarianten: Ein Plan verlässt das Journal erst, wenn der Beleg committet ist. Eine Absicht
//! verschwindet nur durch die Bereinigung selbst; nicht lesbare bleiben stehen und zählen als
//! `stuck_documents` (`D-222` Nr. 10). Überblick: [`crate::erasure`].

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;
use std::time::Duration;

use bytes::Bytes;
use contextra_ports::erasure::JobView;
use contextra_ports::{CommitRequest, StagedOp, StorageEngine};
use contextra_store::record::{decode_manifest_key, manifest_key};
use contextra_types::{
    CatalogColId, ContextraError, DocKey, ErasureException, ErasureId, Result, TenantId, TxId,
};

use super::purge::{DocRecords, ErasureMarks, ScanCoverage, MAX_ERASE_BATCH_DOCS};
use super::{hex_key, CollectionHandle};
use crate::erasure::driver::{
    decode_exceptions, decode_intent, decode_intent_key, encode_exceptions, intent_key, kept_key,
    slots_key, split_key, union_exceptions, Receipt, ResumeCheck, INTENT_PREFIX, SPLIT_PREFIX,
};
use crate::erasure::{
    kernel, DiskFinding, EraseOptions, ErasureBacklog, ErasureEvidence, ErasureReceipt, PurgeBasis,
};

/// Kleinster und größter Abstand zwischen zwei Versuchen des Workers.
const RETRY_MIN: Duration = Duration::from_millis(250);
const RETRY_MAX: Duration = Duration::from_secs(5);
/// Absichten je Seite.
const INTENT_PAGE: usize = 256;

impl CollectionHandle {
    /// Dasselbe Handle für eine andere Collection derselben Engine.
    fn for_collection(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        name: contextra_types::CollectionName,
    ) -> Self {
        let mut handle = self.clone();
        handle.tenant = tenant;
        handle.col = col;
        handle.name = name;
        handle
    }

    /// Setzt offene Aufträge fort: mit `wanted` nur solche, die einen dieser Schlüssel
    /// enthalten, sonst alle. Liefert die Manifestschlüssel der beendeten Aufträge und die
    /// Fehler der übrigen. Der Aufrufer hält `erasure.run`.
    pub(super) async fn drive_open_jobs(
        &self,
        wanted: Option<&BTreeSet<Bytes>>,
    ) -> Result<(BTreeSet<Bytes>, Vec<(JobView, ContextraError)>)> {
        // Beendet, aber Folgeschritte fehlen: zuerst nachholen, sonst fehlt der Beleg.
        self.finish_completed(None).await?;
        let mut done = BTreeSet::new();
        let mut failed = Vec::new();
        for job in self.storage.erasure_kernel().open_jobs() {
            if wanted.is_some_and(|w| !w.iter().any(|key| job.scope.keys.contains(key))) {
                continue;
            }
            match kernel::drive_job(&self.storage, job.id, &self.erasure).await {
                Ok(_) => {
                    done.extend(manifest_keys_of(&job));
                    self.finish_completed(None).await?;
                }
                Err(e) => failed.push((job, e)),
            }
        }
        Ok((done, failed))
    }

    /// Folgeschritte beendeter Aufträge: Quelle als bereinigt markieren, Löschbeleg dauerhaft
    /// schreiben, erst dann den Plan aus dem Journal verwerfen. `own` ist der Auftrag des
    /// laufenden Aufrufs; alle anderen gelten als wiederaufgenommen.
    pub(super) async fn finish_completed(&self, own: Option<ErasureId>) -> Result<()> {
        let completed = self.storage.completed_erasures().await;
        if completed.is_empty() {
            return Ok(());
        }
        let now_ms = self.storage.clock().now_unix_nanos() / 1_000_000;
        let mut ops = Vec::new();
        // Ausnahmen jedes beendeten Auftrags, auch ohne Manifestschlüssel, gehen in die Marken
        // geteilter Pläne ein (`B-742`).
        let mut ended = Vec::new();
        for job in &completed {
            union_exceptions(&mut ended, &job.exceptions);
        }
        let mut splits = if ended.is_empty() {
            BTreeMap::new()
        } else {
            self.split_markers().await?
        };
        for marker in splits.values_mut() {
            union_exceptions(marker, &ended);
        }
        let mut dropped = BTreeSet::new();
        for job in &completed {
            for (pattern, _) in job.scope.keys.rules() {
                let Some((tenant, col, doc_key)) = decode_manifest_key(pattern.bytes()) else {
                    continue;
                };
                if let Some(lineage) = self.erasure.lineage.lock().get_mut(&(tenant, col)) {
                    lineage.forget(&doc_key);
                }
                let hex = hex_key(&doc_key);
                let kept = kept_key(&self.install_key, tenant, col, &hex)?;
                let derived_kept = match self.storage.get_tracked(TxId::new(0), &kept).await? {
                    Some(raw) => {
                        ops.push(StagedOp::KvDelete { key: kept });
                        let count = <[u8; 8]>::try_from(raw.as_ref()).map_err(|_| {
                            ContextraError::Serialization("Behalten-Marke nicht lesbar".into())
                        })?;
                        u64::from_le_bytes(count)
                    }
                    None => 0,
                };
                let slots = slots_key(&self.install_key, tenant, col, &hex)?;
                if self
                    .storage
                    .get_tracked(TxId::new(0), &slots)
                    .await?
                    .is_some()
                {
                    ops.push(StagedOp::KvDelete { key: slots });
                }
                let split = split_key(&self.install_key, tenant, col, &hex)?;
                if !splits.contains_key(&split) {
                    if let Some(raw) = self.storage.get_tracked(TxId::new(0), &split).await? {
                        splits.insert(split.clone(), decode_exceptions(&raw)?);
                    }
                }
                let mut exceptions = job.exceptions.clone();
                if let Some(marker) = splits.get(&split) {
                    union_exceptions(&mut exceptions, marker);
                    // Die Absicht geht mit dem letzten Teilauftrag: Ohne sie ist der Plan durch.
                    let intent = intent_key(tenant, col, &doc_key);
                    if self
                        .storage
                        .get_tracked(TxId::new(0), &intent)
                        .await?
                        .is_none()
                    {
                        dropped.insert(split);
                    }
                }
                let receipt = Receipt {
                    id: job.id,
                    completed_at_ms: now_ms,
                    resumed: own != Some(job.id),
                    exceptions: Some(exceptions),
                    derived_kept: Some(derived_kept),
                    disk_finding: DiskFinding::Open,
                    older_format: false,
                };
                ops.push(StagedOp::KvPut {
                    key: Receipt::key(&self.install_key, tenant, col, &hex)?,
                    value: receipt.encode()?,
                });
            }
        }
        for (key, marker) in &splits {
            ops.push(if dropped.contains(key) {
                StagedOp::KvDelete { key: key.clone() }
            } else {
                StagedOp::KvPut {
                    key: key.clone(),
                    value: encode_exceptions(marker)?,
                }
            });
        }
        if !ops.is_empty() {
            let seq = self
                .storage
                .submit_commit(CommitRequest::SubmitBatch { ops })
                .await
                .into_result()?;
            self.wait_visible(seq).await?;
        }
        self.storage
            .forget_completed_erasures()
            .await
            .map_err(ContextraError::from)
    }

    /// Alle Marken geteilter Pläne.
    async fn split_markers(&self) -> Result<BTreeMap<Bytes, Vec<ErasureException>>> {
        let mut out = BTreeMap::new();
        let mut cursor: Option<Bytes> = None;
        loop {
            let (page, next) = self
                .storage
                .scan_prefix_bounded(SPLIT_PREFIX, INTENT_PAGE, cursor.as_deref())
                .await?;
            for (key, value) in page {
                out.insert(Bytes::copy_from_slice(&key), decode_exceptions(&value)?);
            }
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(out),
            }
        }
    }

    /// `true`, wenn der Store irgendeinen Löschbeleg führt. Belege sind nicht nach Quelle
    /// suchbar: Ihr Schlüssel ist ein MAC über den Dokumentschlüssel (`D-222` Nr. 8).
    ///
    /// # Fehler
    /// Store-Fehler beim Lesen; `Closed` nach dem Schließen.
    pub async fn has_erasure_receipts(&self) -> Result<bool> {
        self.ensure_open()?;
        let (page, _) = self
            .storage
            .scan_prefix_bounded(b"erase-receipt:", 1, None)
            .await?;
        Ok(!page.is_empty())
    }

    /// Löschbeleg eines Dokuments. Er entsteht nur nach `Completed` ([`Self::finish_completed`])
    /// und hängt am dauerhaften Installationsschlüssel. Das Journal kann ihn später nicht
    /// bestätigen: Der Plan wird nach dem Beleg verworfen.
    pub(super) async fn receipt(&self, doc_key: &DocKey) -> Result<Option<Receipt>> {
        let key = Receipt::key(&self.install_key, self.tenant, self.col, &hex_key(doc_key))?;
        let Some(raw) = self.storage.get_tracked(TxId::new(0), &key).await? else {
            return Ok(None);
        };
        Receipt::decode(&raw).map(Some)
    }

    /// Inhalt des Löschbelegs eines Dokuments, auch nach Neustart und Wiederaufnahme
    /// (`D-222` Nr. 7). `None`: Es gibt keinen Beleg. Ob nichts mehr im Store liegt, sagt nur
    /// [`Self::erasure_evidence`].
    ///
    /// # Fehler
    /// Store-Fehler beim Lesen; `Closed` nach dem Schließen.
    pub async fn erasure_receipt(&self, doc_key: &DocKey) -> Result<Option<ErasureReceipt>> {
        self.ensure_open()?;
        Ok(self.receipt(doc_key).await?.map(|r| ErasureReceipt {
            erasure_id: hex_id(r.id),
            completed_at_ms: r.completed_at_ms,
            exceptions: r.exceptions,
            derived_kept: r
                .derived_kept
                .and_then(|n| usize::try_from(n).into_iter().next()),
            disk_finding: r.disk_finding,
        }))
    }

    /// Merkt, dass diese Instanz die Löschung angenommen hat: Ihr Aufrufer kann die Platte
    /// noch durchsuchen.
    pub(super) fn await_scan(&self, doc_key: &DocKey) {
        self.erasure
            .awaiting_scan
            .lock()
            .insert((self.tenant, self.col, doc_key.clone()));
    }

    /// `true`: Der Beleg wartet auf einen Scan, der nie mehr kommt. Die Marken lagen nur im
    /// Speicher der Instanz, die die Löschung angenommen hat (`D-226`).
    fn scan_lost(&self, doc_key: &DocKey, receipt: &Receipt) -> bool {
        receipt.disk_finding == DiskFinding::Open
            && !receipt.older_format
            && !self.erasure.awaiting_scan.lock().contains(&(
                self.tenant,
                self.col,
                doc_key.clone(),
            ))
    }

    /// Hält den Befund des Plattenscans in den Löschbelegen fest (`B-744`, `D-222` Nr. 9).
    /// [`Self::erasure_evidence`] meldet für diese Dokumente nur mit
    /// [`DiskFinding::Clean`] oder [`DiskFinding::SealOnly`] `Purged`. Dokumente ohne Beleg
    /// bleiben unberührt. Ein schon verlorener Scan wird durch [`DiskFinding::NotCheckable`]
    /// nicht zurückgestuft: Eine Wiederholung nach einem Abbruch hat keine Marken.
    ///
    /// # Fehler
    /// Store- und Commit-Fehler; `Closed` nach dem Schließen.
    pub async fn record_disk_check(&self, doc_keys: &[DocKey], finding: DiskFinding) -> Result<()> {
        self.ensure_open()?;
        for doc_key in doc_keys {
            let _doc = self.doc_locks.write(self.tenant, self.col, doc_key).await;
            let lost = self
                .receipt(doc_key)
                .await?
                .is_some_and(|receipt| self.scan_lost(doc_key, &receipt));
            if !(lost && finding == DiskFinding::NotCheckable) {
                self.amend_receipts(std::slice::from_ref(doc_key), |receipt| {
                    // Einen gefundenen Rest widerlegt nur ein Scan, nicht sein Ausbleiben.
                    if receipt.disk_finding != DiskFinding::Residue || finding == DiskFinding::Clean
                    {
                        receipt.disk_finding = finding;
                    }
                })
                .await?;
                self.erasure
                    .awaiting_scan
                    .lock()
                    .remove(&(self.tenant, self.col, doc_key.clone()));
            }
        }
        Ok(())
    }

    /// Hält den Befund eines Scans nach `marks` in den Belegen der `doc_keys` fest (`B-767`).
    /// [`DiskFinding::Clean`] bekommt nur ein Dokument, nach dem mit eigener Textmarke gesucht
    /// wurde; ein anderes in diesem Aufruf gelöschtes erhält [`DiskFinding::NotCheckable`].
    /// Dokumente, die dieser Aufruf nicht gelöscht hat, bleiben unberührt. Ein Rest lässt sich
    /// keinem Dokument zuordnen und gilt für alle gelöschten mit Marken.
    /// [`DiskFinding::SealOnly`] ist eine Eigenschaft des Stores und gilt für alle `doc_keys`.
    ///
    /// # Fehler
    /// Wie [`Self::record_disk_check`].
    pub async fn record_scan(
        &self,
        marks: &ErasureMarks,
        doc_keys: &[DocKey],
        finding: DiskFinding,
    ) -> Result<()> {
        if finding == DiskFinding::SealOnly {
            return self.record_disk_check(doc_keys, finding).await;
        }
        let mut found = Vec::new();
        let mut unchecked = Vec::new();
        for doc_key in doc_keys {
            match marks.coverage(&(self.tenant, self.col, doc_key.clone())) {
                ScanCoverage::NotErased => {}
                ScanCoverage::Searched => found.push(doc_key.clone()),
                ScanCoverage::Unsearched if finding == DiskFinding::Residue => {
                    found.push(doc_key.clone());
                }
                ScanCoverage::Unmarked | ScanCoverage::Unsearched => {
                    unchecked.push(doc_key.clone());
                }
            }
        }
        self.record_disk_check(&found, finding).await?;
        self.record_disk_check(&unchecked, DiskFinding::NotCheckable)
            .await
    }

    /// Ändert vorhandene Löschbelege in einem Commit.
    pub(super) async fn amend_receipts(
        &self,
        doc_keys: &[DocKey],
        change: impl Fn(&mut Receipt),
    ) -> Result<()> {
        let mut ops = Vec::new();
        for doc_key in doc_keys {
            let Some(mut receipt) = self.receipt(doc_key).await? else {
                continue;
            };
            change(&mut receipt);
            ops.push(StagedOp::KvPut {
                key: Receipt::key(&self.install_key, self.tenant, self.col, &hex_key(doc_key))?,
                value: receipt.encode()?,
            });
        }
        if ops.is_empty() {
            return Ok(());
        }
        let seq = self
            .storage
            .submit_commit(CommitRequest::SubmitBatch { ops })
            .await
            .into_result()?;
        self.wait_visible(seq).await
    }

    /// Belegter Löschzustand eines Dokuments. Grundlage sind Manifest, offene Aufträge,
    /// gespeicherte Datensätze und Löschbeleg, nie eine Bytesuche. Ohne Beleg heißt die
    /// Antwort [`ErasureEvidence::Unknown`], nicht `Purged`.
    ///
    /// # Fehler
    /// Store-Fehler beim Lesen; `Closed` nach dem Schließen.
    pub async fn erasure_evidence(&self, doc_key: &DocKey) -> Result<ErasureEvidence> {
        self.ensure_open()?;
        // Wie ein Schreiber: Kein Löschvorgang liegt halb zwischen den Lesezugriffen.
        let _doc = self.doc_locks.write(self.tenant, self.col, doc_key).await;
        if self
            .read_existing_manifest_under_pin(doc_key)
            .await?
            .is_some()
        {
            return Ok(ErasureEvidence::Active);
        }
        let manifest = manifest_key(self.tenant, self.col, doc_key);
        let intent = intent_key(self.tenant, self.col, doc_key);
        // Reihenfolge: erst offene, dann beendete Aufträge ohne Beleg. So fällt keiner beim
        // Übergang zwischen beiden durch.
        let open = self
            .storage
            .erasure_kernel()
            .open_jobs()
            .iter()
            .any(|job| job.scope.keys.contains(&manifest))
            || self
                .storage
                .completed_erasures()
                .await
                .iter()
                .any(|job| job.scope.keys.contains(&manifest));
        if open
            || self
                .storage
                .get_tracked(TxId::new(0), &intent)
                .await?
                .is_some()
        {
            return Ok(ErasureEvidence::Pending);
        }
        let mut records = self.current_records(doc_key).await?.keys;
        let want = BTreeSet::from([doc_key.clone()]);
        for (_, older) in self.older_generations(Some(&want)).await? {
            records.extend(older.keys);
        }
        if !records.is_empty() {
            return Ok(ErasureEvidence::Retired {
                records: records.len(),
            });
        }
        let Some(receipt) = self.receipt(doc_key).await? else {
            return Ok(ErasureEvidence::Unknown);
        };
        let basis = match receipt.disk_finding {
            DiskFinding::Clean => PurgeBasis::ContentScan,
            DiskFinding::SealOnly => PurgeBasis::Seal,
            DiskFinding::Open if self.scan_lost(doc_key, &receipt) => PurgeBasis::Seal,
            // Der Plattenscan widerlegt den Beleg.
            DiskFinding::Residue => return Ok(ErasureEvidence::Pending),
            DiskFinding::Open | DiskFinding::NotCheckable => return Ok(ErasureEvidence::Unscanned),
        };
        Ok(ErasureEvidence::Purged {
            erasure_id: hex_id(receipt.id),
            completed_at_ms: receipt.completed_at_ms,
            basis,
        })
    }

    /// Eine Seite Absichten ohne abgeschlossenen Auftrag ab `cursor`, samt Folgeposition.
    async fn intent_page(
        &self,
        cursor: Option<Bytes>,
    ) -> Result<(Vec<(Bytes, Bytes)>, Option<Bytes>)> {
        let (page, next) = self
            .storage
            .scan_prefix_bounded(INTENT_PREFIX, INTENT_PAGE, cursor.as_deref())
            .await?;
        let page = page
            .into_iter()
            .map(|(k, v)| (Bytes::copy_from_slice(&k), Bytes::copy_from_slice(&v)))
            .collect();
        Ok((page, next))
    }

    async fn pending_documents(&self) -> Result<usize> {
        let mut count = 0usize;
        let mut cursor = None;
        loop {
            let (page, next) = self.intent_page(cursor).await?;
            count = count.saturating_add(page.len());
            if next.is_none() {
                return Ok(count);
            }
            cursor = next;
        }
    }

    /// Rückstand der Löschkette.
    pub(crate) async fn erasure_backlog(&self) -> Result<ErasureBacklog> {
        self.ensure_open()?;
        let erasures = self.storage.erasure_kernel();
        let open = erasures.open_jobs();
        // Beendet, aber noch ohne Löschbeleg: weiter offen (`L-2`). Erst nach den offenen lesen,
        // damit ein Auftrag beim Übergang höchstens doppelt, nie gar nicht zählt.
        let unreceipted = self.storage.completed_erasures().await.len();
        let now = self.storage.clock().now_unix_nanos();
        let oldest_age_ms = open
            .iter()
            .filter_map(|job| erasures.status(job.id))
            .map(|status| now.saturating_sub(status.requested_at) / 1_000_000)
            .max();
        Ok(ErasureBacklog {
            open_jobs: open.len().saturating_add(unreceipted),
            pending_documents: self.pending_documents().await?,
            oldest_age_ms,
            outstanding_files: self
                .storage
                .erasure_outstanding_files()
                .await
                .map_err(|e| ContextraError::Storage(e.to_string().into()))?,
            stuck_documents: self.erasure.stuck.lock().len(),
        })
    }

    /// Führt jede angenommene Löschung der Engine so weit wie möglich zu Ende und holt
    /// zurückgestellte Verdichtungen nach. Ein hängender Auftrag hält die übrigen nicht auf;
    /// der erste Fehler wird am Ende gemeldet.
    pub(crate) async fn resume_erasures(&self) -> Result<()> {
        self.ensure_open()?;
        // Marken fremder Löschungen sammeln, solange die Datensätze noch da sind (`B-762`).
        let mut check = self.erasure.resume_check.lock().await;
        let marked = self.collect_resume_marks(&mut check).await;
        let mut first_error = marked.err();
        let driven = {
            let _run = self.erasure.run.lock().await;
            let (_, failed) = self.drive_open_jobs(None).await?;
            failed.into_iter().next().map(|(_, e)| e)
        };
        first_error = first_error.or(driven);
        // Je Seite, Collection und Optionen ein Stapel. Der Cursor läuft auch an gescheiterten
        // Absichten vorbei, damit sie spätere nicht verdecken.
        // Absichten, die dieser Durchlauf absondern musste (`D-222` Nr. 10).
        let mut stuck = BTreeSet::new();
        let mut cursor = None;
        loop {
            self.ensure_running()?;
            let (page, next) = self.intent_page(cursor).await?;
            let mut groups: BTreeMap<Bytes, Vec<(TenantId, CatalogColId, DocKey)>> =
                BTreeMap::new();
            for (key, value) in page {
                match decode_intent_key(&key) {
                    Ok(doc) => groups.entry(value).or_default().push(doc),
                    Err(e) => {
                        stuck.insert(key);
                        first_error.get_or_insert(e);
                    }
                }
            }
            for (value, docs) in groups {
                let (options, name) = match decode_intent(&value) {
                    Ok(intent) => intent,
                    Err(e) => {
                        stuck.extend(
                            docs.iter()
                                .map(|(tenant, col, doc)| intent_key(*tenant, *col, doc)),
                        );
                        first_error.get_or_insert(e);
                        continue;
                    }
                };
                let mut by_col: BTreeMap<(TenantId, CatalogColId), Vec<DocKey>> = BTreeMap::new();
                for (tenant, col, doc) in docs {
                    by_col.entry((tenant, col)).or_default().push(doc);
                }
                for ((tenant, col), docs) in by_col {
                    let handle = self.for_collection(tenant, col, name.clone());
                    match handle.purge_intents(&docs, &options).await {
                        Ok(unreadable) => {
                            for (doc, e) in unreadable {
                                stuck.insert(intent_key(tenant, col, &doc));
                                first_error.get_or_insert(e);
                            }
                        }
                        Err(e) => {
                            first_error.get_or_insert(e);
                        }
                    }
                }
            }
            if next.is_none() {
                break;
            }
            cursor = next;
        }
        *self.erasure.stuck.lock() = stuck;
        if let Err(e) = self.finish_resume_check(&mut check).await {
            first_error.get_or_insert(e);
        }
        drop(check);
        if let Some(e) = first_error {
            return Err(e);
        }
        let deferred = std::mem::take(&mut *self.erasure.deferred.lock());
        for (tenant, col) in deferred {
            let handle = self.for_collection(tenant, col, self.name.clone());
            if let Err(e) = handle.run_compaction().await {
                // Nicht verlieren: Der Worker versucht sie im nächsten Durchlauf wieder.
                self.erasure.deferred.lock().insert((tenant, col));
                first_error.get_or_insert(e);
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    /// Sammelt die Marken der Absichten, deren annehmende Instanz es nicht mehr gibt, und
    /// bestätigt sie gegen die Platte (Positivkontrolle). Die Dokumente gelten danach als
    /// ausstehend, bis [`Self::finish_resume_check`] lief. Höchstens
    /// [`MAX_ERASE_BATCH_DOCS`] je Lauf; für die übrigen trägt das Siegel (`D-226`). Nicht
    /// lesbare Dokumente meldet der Löschlauf selbst.
    async fn collect_resume_marks(&self, check: &mut ResumeCheck) -> Result<()> {
        let mut cursor = None;
        let mut found = ErasureMarks::default();
        let mut docs = Vec::new();
        loop {
            let (page, next) = self.intent_page(cursor).await?;
            for (key, value) in page {
                let (Ok((tenant, col, doc)), Ok((_, name))) =
                    (decode_intent_key(&key), decode_intent(&value))
                else {
                    continue;
                };
                let id = (tenant, col, doc);
                if docs.len() >= MAX_ERASE_BATCH_DOCS
                    || self.erasure.awaiting_scan.lock().contains(&id)
                {
                    continue;
                }
                let handle = self.for_collection(tenant, col, name);
                match handle.resume_marks(&id.2).await {
                    // Ohne eigene Textmarke wird nach dem Dokument nicht gesucht: Es bleibt
                    // beim Siegel, statt den Scan eines anderen als Grundlage zu nennen.
                    Ok(marks) if marks.text_len() == 0 => {}
                    Ok(marks) => {
                        found.extend(marks);
                        docs.push(id);
                    }
                    Err(ContextraError::Closed) => return Err(ContextraError::Closed),
                    Err(e) => {
                        tracing::warn!(error = %e, "Marken der Wiederaufnahme nicht lesbar");
                    }
                }
            }
            if next.is_none() || docs.len() >= MAX_ERASE_BATCH_DOCS {
                break;
            }
            cursor = next;
        }
        if docs.is_empty() {
            return Ok(());
        }
        check.marks.extend(self.confirm_marks(found).await?);
        for id in docs {
            self.erasure.awaiting_scan.lock().insert(id.clone());
            check.docs.insert(id);
        }
        Ok(())
    }

    /// Marken eines Dokuments, dessen Löschung wiederaufgenommen wird.
    async fn resume_marks(&self, doc_key: &DocKey) -> Result<ErasureMarks> {
        let _doc = self.doc_locks.write(self.tenant, self.col, doc_key).await;
        let mut records = self.intent_records(doc_key).await?;
        self.mark_vectors(&mut records).await?;
        if self
            .read_existing_manifest_under_pin(doc_key)
            .await?
            .is_none()
        {
            records.mark_names();
        }
        Ok(records.marks)
    }

    /// Durchsucht die Platte nach den Marken, sobald alle zugehörigen Löschungen beendet sind und
    /// ihre Belege stehen, und hält den Befund darin fest; bis dahin bleiben Marken und Dokumente
    /// vorgemerkt (`B-746`). Konnte nichts geprüft werden, bleibt der Beleg
    /// „Scan offen“ und damit nach `D-226` beim Siegel.
    async fn finish_resume_check(&self, check: &mut ResumeCheck) -> Result<()> {
        if check.docs.is_empty() {
            return Ok(());
        }
        // Ein Auftrag ohne Beleg: Der Befund fände nichts, woran er haften kann, und der
        // später geschriebene Beleg gälte nur nach dem Siegel.
        let open = self.storage.erasure_kernel().open_jobs();
        let unreceipted = self.storage.completed_erasures().await;
        for (tenant, col, doc) in &check.docs {
            let manifest = manifest_key(*tenant, *col, doc);
            if open.iter().any(|job| job.scope.keys.contains(&manifest))
                || unreceipted
                    .iter()
                    .any(|job| job.scope.keys.contains(&manifest))
            {
                return Ok(());
            }
            let intent = intent_key(*tenant, *col, doc);
            if self
                .storage
                .get_tracked(TxId::new(0), &intent)
                .await?
                .is_some()
            {
                return Ok(());
            }
        }
        let root = self.storage.data_path().to_path_buf();
        let (mut marks, mut hits) = scan(root.clone(), check.marks.clone()).await?;
        let mut shared = 0usize;
        if hits > 0 {
            // Gleicher Text in einem gespeicherten Datensatz ist kein Rest.
            for (tenant, col) in self.applier.collection_ids() {
                let handle = self.for_collection(tenant, col, self.name.clone());
                shared = shared.saturating_add(handle.exclude_stored_texts(&mut marks).await?);
            }
            (marks, hits) = if marks.is_empty() {
                (marks, 0)
            } else {
                scan(root, marks).await?
            };
        }
        let finding = if hits > 0 {
            Some(DiskFinding::Residue)
        } else if marks.text_len() > 0 && shared == 0 {
            Some(DiskFinding::Clean)
        } else {
            None
        };
        // Erst nach dem Commit austragen: Scheitert er, versucht es der nächste Lauf erneut.
        while let Some(id) = check.docs.first().cloned() {
            let (tenant, col, doc) = &id;
            if let Some(finding) = finding {
                self.for_collection(*tenant, *col, self.name.clone())
                    .record_disk_check(std::slice::from_ref(doc), finding)
                    .await?;
            } else {
                self.erasure.awaiting_scan.lock().remove(&id);
            }
            check.docs.remove(&id);
        }
        check.marks = ErasureMarks::default();
        Ok(())
    }

    /// Liefert die Dokumente, deren Datensätze nicht lesbar waren; sie halten die übrigen
    /// nicht auf und behalten ihre Absicht.
    pub(super) async fn purge_intents(
        &self,
        docs: &[DocKey],
        options: &EraseOptions,
    ) -> Result<Vec<(DocKey, ContextraError)>> {
        let _docs = self
            .doc_locks
            .purge_many(self.tenant, self.col, docs.iter())
            .await;
        let _run = self.erasure.run.lock().await;
        // Die Seite entstand ohne Sperren: Ein anderer Lauf kann die Absicht inzwischen erledigt
        // haben. Ein neuer Auftrag bliebe offen, wenn das Schließen ihn abbricht.
        let mut pending = Vec::with_capacity(docs.len());
        for doc_key in docs {
            let intent = intent_key(self.tenant, self.col, doc_key);
            if self
                .storage
                .get_tracked(TxId::new(0), &intent)
                .await?
                .is_some()
            {
                pending.push(doc_key);
            }
        }
        let mut chunk = Vec::with_capacity(pending.len());
        let mut unreadable = Vec::new();
        for doc_key in pending {
            match self.intent_records(doc_key).await {
                Ok(records) => chunk.push((doc_key.clone(), records)),
                Err(ContextraError::Closed) => return Err(ContextraError::Closed),
                Err(e) => unreadable.push((doc_key.clone(), e)),
            }
        }
        if !chunk.is_empty() {
            self.purge_documents(chunk, options, true).await?;
        }
        Ok(unreadable)
    }

    /// Alles, was die Wiederaufnahme für ein Dokument physisch entfernen muss.
    async fn intent_records(&self, doc_key: &DocKey) -> Result<DocRecords> {
        #[cfg(test)]
        if self.erasure.unreadable.lock().contains(doc_key) {
            return Err(ContextraError::Serialization("Test: nicht lesbar".into()));
        }
        let mut records = self.retired_records(doc_key).await?;
        let want = BTreeSet::from([doc_key.clone()]);
        if let Some(older) = self.older_generations(Some(&want)).await?.remove(doc_key) {
            records.absorb(older);
        }
        Ok(records)
    }

    pub(super) fn ensure_running(&self) -> Result<()> {
        if self.erasure.is_stopped() {
            return Err(ContextraError::Closed);
        }
        Ok(())
    }

    /// Schleife des Wiederaufnahme-Workers. Läuft beim Öffnen einmal sofort, danach nach
    /// jedem Wecken und, solange etwas offen ist, mit wachsendem Abstand.
    pub(crate) async fn run_resume_worker(self) {
        let mut delay = RETRY_MIN;
        while !self.erasure.is_stopped() {
            let settled = match self.resume_erasures().await {
                Ok(()) => self.erasure.deferred.lock().is_empty(),
                Err(ContextraError::Closed) => return,
                Err(e) => {
                    self.erasure.failures.fetch_add(1, Ordering::Relaxed);
                    tracing::warn!(error = %e, "Wiederaufnahme von Löschaufträgen noch offen");
                    // Der Aufräum-Worker schläft nach seinem Versuchslimit bis zum nächsten Ereignis.
                    if let Err(e) = self.storage.pending_delete_signal().wake() {
                        tracing::error!(error = %e, "Aufräum-Worker nicht weckbar");
                    }
                    false
                }
            };
            if settled {
                delay = RETRY_MIN;
                tokio::select! {
                    () = self.erasure.stopped() => return,
                    () = self.erasure.wake.notified() => {}
                }
            } else {
                tokio::select! {
                    () = self.erasure.stopped() => return,
                    () = tokio::time::sleep(delay) => {}
                }
                delay = delay.saturating_mul(2).min(RETRY_MAX);
            }
        }
    }
}

/// Scan im Hintergrund-Pool; liefert die Marken zurück und die Zahl der Vorkommen.
async fn scan(root: std::path::PathBuf, marks: ErasureMarks) -> Result<(ErasureMarks, usize)> {
    crate::compute_pool::run_background(move || {
        let (_, _, hits) = marks.scan_dir(&root)?;
        Ok::<_, ContextraError>((marks, hits))
    })
    .await?
}

fn hex_id(id: ErasureId) -> String {
    id.0.iter().map(|b| format!("{b:02x}")).collect()
}

/// Manifestschlüssel im Auftrag.
fn manifest_keys_of(job: &JobView) -> impl Iterator<Item = Bytes> + '_ {
    job.scope
        .keys
        .rules()
        .iter()
        .map(|(pattern, _)| pattern.bytes())
        .filter(|key| decode_manifest_key(key).is_some())
        .map(Bytes::copy_from_slice)
}
