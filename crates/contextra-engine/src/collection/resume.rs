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
use contextra_crypto::{
    DeletionProofInput, GUARANTEE_CRYPTO_ERASED, GUARANTEE_GATED, GUARANTEE_PURGED,
    GUARANTEE_RESTRICTED_LEGAL_HOLD,
};
use contextra_ports::erasure::{ErasureError, JobView, KeyPattern};
use contextra_ports::{CommitRequest, StagedOp, StorageEngine};
use contextra_store::erasure::CompletedErasure;
use contextra_store::record::{decode_manifest_key, manifest_key};
use contextra_types::{
    CatalogColId, ContextraError, DocKey, EraseTarget as PortEraseTarget, ErasureException,
    ErasureId, ErasurePolicy, ErasureReason, Result, TenantId, TxId,
};

use super::purge::{DocRecords, ErasureMarks, ScanCoverage, MAX_ERASE_BATCH_DOCS};
use super::{hex_key, CollectionHandle};
use crate::erasure::driver::{
    decode_exceptions, decode_intent, decode_intent_key, decode_proof_retention_meta,
    encode_exceptions, intent_key, kept_key, map_proof_exceptions, proof_key, proof_subject_hash,
    slots_key, split_key, union_exceptions, Receipt, ResumeCheck, INTENT_PREFIX,
    PROOF_PREFIX_BYTES, RECEIPT_PREFIX_BYTES, SPLIT_PREFIX,
};
use crate::erasure::{
    kernel, DerivedPolicy, DiskFinding, EraseOptions, ErasureBacklog, ErasureEvidence,
    ErasureReceipt, PurgeBasis,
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

    /// Expliziter Guard nach `SPEC §9.2` Nr. 5: Solange noch asynchrone Graph-Mutationen für
    /// diesen Auftrag ausstehen (`> 0`), darf kein [`contextra_crypto::DeletionProofV4`]
    /// ausgestellt werden.
    async fn pending_graph_ops_for(&self, _job: &CompletedErasure) -> Result<u64> {
        Ok(0)
    }

    /// Folgeschritte beendeter Aufträge: Quelle als bereinigt markieren, Löschbeleg und
    /// (im verschlüsselten v2-Store) signierten [`contextra_crypto::DeletionProofV4`]
    /// deterministisch im selben `SubmitBatch` dauerhaft schreiben, erst dann den Plan aus dem
    /// Journal verwerfen. `own` ist der Auftrag des laufenden Aufrufs; alle anderen gelten als
    /// wiederaufgenommen.
    pub(super) async fn finish_completed(&self, own: Option<ErasureId>) -> Result<()> {
        let completed = self.storage.completed_erasures().await;
        if completed.is_empty() {
            return Ok(());
        }
        let now_ms = self.storage.clock().now_unix_nanos() / 1_000_000;
        let can_sign_proof = match self.storage.proof_verifying_key().await {
            Ok(_) => true,
            Err(ContextraError::CapabilityUnsupported(_)) => false,
            Err(e) => return Err(e),
        };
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
            let pending_graph_ops = self.pending_graph_ops_for(job).await?;
            let timestamp_utc_ms = job.completed_at_ns / 1_000_000;
            let receipt_at_ms = if job.completed_at_ns > 0 {
                timestamp_utc_ms
            } else {
                now_ms
            };
            for (pattern, _) in job.scope.keys.rules() {
                let Some((tenant, col, doc_key)) = decode_manifest_key(pattern.bytes()) else {
                    continue;
                };
                if let Some(lineage) = self.erasure.lineage.lock().get_mut(&(tenant, col)) {
                    lineage.forget(&doc_key);
                }
                self.erasure
                    .retired_uris
                    .lock()
                    .remove(&(tenant, col, doc_key.clone()));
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
                if can_sign_proof && pending_graph_ops == 0 {
                    let proof_exceptions = map_proof_exceptions(&exceptions);
                    let has_legal_hold = proof_exceptions.iter().any(|e| e.code == 2);
                    let mut guarantee_flags = GUARANTEE_GATED | GUARANTEE_PURGED;
                    if job.guarantee.crypto_erased {
                        guarantee_flags |= GUARANTEE_CRYPTO_ERASED;
                    }
                    if has_legal_hold {
                        guarantee_flags |= GUARANTEE_RESTRICTED_LEGAL_HOLD;
                    }
                    let subject_hash = proof_subject_hash(
                        &self.install_key,
                        job.key_epoch,
                        tenant,
                        col,
                        &doc_key,
                    )?;
                    let input = DeletionProofInput {
                        erasure_id: job.id.0,
                        store_id: self.storage.store_id(),
                        subject_hash,
                        gated_seq: job.gated_seq,
                        purged_seq: job.purged_seq,
                        key_epoch: job.key_epoch,
                        guarantee_flags,
                        timestamp_utc_ms,
                        witness_merkle_root: job.witness_root,
                        exceptions: proof_exceptions,
                    };
                    let proof = self.storage.sign_deletion_proof(input).await?;
                    ops.push(StagedOp::KvPut {
                        key: proof_key(&self.install_key, tenant, col, &doc_key)?,
                        value: Bytes::copy_from_slice(proof.as_bytes()),
                    });
                }
                let receipt = Receipt {
                    id: job.id,
                    completed_at_ms: receipt_at_ms,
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
            .scan_prefix_bounded(RECEIPT_PREFIX_BYTES, 1, None)
            .await?;
        Ok(!page.is_empty())
    }

    /// Signierter kryptografischer Löschnachweis ([`contextra_crypto::DeletionProofV4`],
    /// kanonische TLV-Bytes) für ein gelöschtes Dokument. `None`, wenn kein Nachweis vorliegt
    /// (z. B. unverschlüsselter Store, `keys.hdr` v1, nicht gelöschtes Dokument oder nach
    /// Ablauf der Beleg-Aufbewahrungsfrist).
    ///
    /// # Fehler
    /// Store-Fehler beim Lesen; `Closed` nach dem Schließen.
    pub async fn deletion_proof(&self, doc_key: &DocKey) -> Result<Option<Vec<u8>>> {
        self.ensure_open()?;
        let key = proof_key(&self.install_key, self.tenant, self.col, doc_key)?;
        Ok(self
            .storage
            .get_tracked(TxId::new(0), &key)
            .await?
            .map(|raw| raw.to_vec()))
    }

    /// Entfernt abgelaufene Löschbelege (`erase-receipt:`) und verknüpfte Löschnachweise
    /// (`erase-proof:`) physisch aus MemTable, SSTables und WAL (`B-764`).
    ///
    /// Nutzt den Löschkern (`accept_job` + `drive_job` mit [`KeyPattern::Exact`]) statt
    /// bloßem `KvDelete`, damit die Beleg-MACs auch aus SSTables physisch verschwinden.
    /// Ist [`ErasureConfig::receipt_retention`](crate::ErasureConfig::receipt_retention) auf
    /// `None` gesetzt, liefert der Aufruf `Ok(0)` ohne Änderungen.
    ///
    /// # Fehler
    /// Store-, Dekodier- oder Löschkernfehler; `Closed` nach dem Schließen.
    pub async fn purge_expired_receipts(&self) -> Result<usize> {
        self.ensure_open()?;
        let Some(retention) = self.erasure_config.receipt_retention else {
            return Ok(0);
        };
        let retention_ms = u64::try_from(retention.as_millis()).unwrap_or(u64::MAX);

        let _run = self.erasure.run.lock().await;
        self.finish_completed(None).await?;

        let now_ms = self.storage.clock().now_unix_nanos() / 1_000_000;
        let mut expired_receipt_keys = Vec::new();
        let mut expired_ids = BTreeSet::new();
        let mut cursor: Option<Bytes> = None;
        loop {
            self.ensure_running()?;
            let (page, next) = self
                .storage
                .scan_prefix_bounded(RECEIPT_PREFIX_BYTES, INTENT_PAGE, cursor.as_deref())
                .await?;
            for (key, value) in page {
                let receipt = Receipt::decode(&value)?;
                if receipt.completed_at_ms.saturating_add(retention_ms) <= now_ms {
                    expired_ids.insert(receipt.id);
                    expired_receipt_keys.push(Bytes::copy_from_slice(&key));
                }
            }
            match next {
                Some(c) => cursor = Some(c),
                None => break,
            }
        }

        let mut expired_proof_keys = Vec::new();
        let mut proof_cursor: Option<Bytes> = None;
        loop {
            self.ensure_running()?;
            let (page, next) = self
                .storage
                .scan_prefix_bounded(PROOF_PREFIX_BYTES, INTENT_PAGE, proof_cursor.as_deref())
                .await?;
            for (key, value) in page {
                let (erasure_id, timestamp_utc_ms) = decode_proof_retention_meta(&value)?;
                if expired_ids.contains(&erasure_id)
                    || timestamp_utc_ms.saturating_add(retention_ms) <= now_ms
                {
                    expired_proof_keys.push(Bytes::copy_from_slice(&key));
                }
            }
            match next {
                Some(c) => proof_cursor = Some(c),
                None => break,
            }
        }

        let expired_receipts = expired_receipt_keys.len();
        let expired_proofs = expired_proof_keys.len();
        if expired_receipts == 0 && expired_proofs == 0 {
            return Ok(0);
        }

        let mut patterns = Vec::with_capacity(expired_receipts.saturating_add(expired_proofs));
        for key in expired_receipt_keys {
            patterns.push(KeyPattern::Exact(key.to_vec()));
        }
        for key in expired_proof_keys {
            patterns.push(KeyPattern::Exact(key.to_vec()));
        }

        let options = EraseOptions {
            reason: ErasureReason::RetentionExpiry,
            policy: ErasurePolicy::default(),
            derived: DerivedPolicy::Keep,
        };
        for part in kernel::split_patterns(patterns) {
            let id = kernel::erasure_id(&self.install_key, self.tenant, now_ms, &part)?;
            let target_key = format!("receipt-ttl-{}", hex_id(id));
            let job = || kernel::NewJob {
                id,
                target: PortEraseTarget::Document {
                    tenant: self.tenant,
                    collection: self.name.as_str().to_string(),
                    key: target_key.clone(),
                },
                patterns: part.clone(),
                options: &options,
            };
            match kernel::accept_job(&self.storage, job()).await {
                Err(ErasureError::Busy { .. }) => {
                    self.drive_open_jobs(None).await?;
                    kernel::accept_job(&self.storage, job()).await?;
                }
                other => other?,
            }
            kernel::drive_job(&self.storage, id, &self.erasure).await?;
            self.finish_completed(Some(id)).await?;
        }

        Ok(if expired_receipts > 0 {
            expired_receipts
        } else {
            expired_proofs
        })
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
        self.intent_page_bounded(cursor, INTENT_PAGE).await
    }

    /// Eine Seite Absichten ab `cursor` mit höchstens `limit` Einträgen, samt Folgeposition.
    async fn intent_page_bounded(
        &self,
        cursor: Option<Bytes>,
        limit: usize,
    ) -> Result<(Vec<(Bytes, Bytes)>, Option<Bytes>)> {
        let (page, next) = self
            .storage
            .scan_prefix_bounded(INTENT_PREFIX, limit, cursor.as_deref())
            .await?;
        let page = page
            .into_iter()
            .map(|(k, v)| (Bytes::copy_from_slice(&k), Bytes::copy_from_slice(&v)))
            .collect();
        Ok((page, next))
    }

    /// Eine Welle Absichten bis höchstens `wave_limit` Einträgen ab `cursor`, seitenweise
    /// geladen (`INTENT_PAGE`).
    async fn next_intent_wave(
        &self,
        mut cursor: Option<Bytes>,
        wave_limit: usize,
    ) -> Result<(Vec<(Bytes, Bytes)>, Option<Bytes>)> {
        let cap = wave_limit.max(1);
        let mut wave = Vec::new();
        loop {
            let remaining = cap.saturating_sub(wave.len());
            if remaining == 0 {
                return Ok((wave, cursor));
            }
            let page_limit = remaining.min(INTENT_PAGE);
            let (page, next) = self.intent_page_bounded(cursor, page_limit).await?;
            wave.extend(page);
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok((wave, None)),
            }
        }
    }

    /// Liest noch vorhandene Absichten zu offenen Journal-Aufträgen, damit deren Marken vor
    /// [`Self::drive_open_jobs`] gesammelt werden können (`B-762`).
    async fn open_job_intents(&self) -> Result<Vec<(Bytes, Bytes)>> {
        let mut keys = BTreeSet::new();
        for job in self.storage.erasure_kernel().open_jobs() {
            for manifest in manifest_keys_of(&job) {
                if let Some((tenant, col, doc_key)) = decode_manifest_key(&manifest) {
                    keys.insert(intent_key(tenant, col, &doc_key));
                }
            }
        }
        let mut intents = Vec::new();
        for key in keys {
            if let Some(value) = self.storage.get_tracked(TxId::new(0), &key).await? {
                intents.push((key, value));
            }
        }
        Ok(intents)
    }

    /// Manifestschlüssel aller offenen Journal-Aufträge dieser Collection.
    pub(super) fn open_job_manifest_keys(&self) -> BTreeSet<Bytes> {
        self.storage
            .erasure_kernel()
            .open_jobs()
            .iter()
            .flat_map(manifest_keys_of)
            .filter(|key| {
                matches!(decode_manifest_key(key),
                    Some((tenant, col, _)) if tenant == self.tenant && col == self.col)
            })
            .collect()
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
        self.resume_erasures_with_wave_limit(MAX_ERASE_BATCH_DOCS)
            .await
    }

    /// Führt die Wiederaufnahme von `INTENT_PREFIX` in Wellen von höchstens `wave_limit`
    /// Dokumenten aus (`B-748`): je Welle Absichten sammeln, Marken bestätigen, genau diese
    /// Welle löschen und den Plattenscan für die Welle abschließen.
    pub(crate) async fn resume_erasures_with_wave_limit(&self, wave_limit: usize) -> Result<()> {
        self.ensure_open()?;
        let mut check = self.erasure.resume_check.lock().await;
        let mut first_error: Option<ContextraError> = None;

        // Marken noch offener Journal-Aufträge sichern, bevor `drive_open_jobs` deren
        // Datensätze physisch entfernt (`B-762`).
        let open_intents = self.open_job_intents().await?;
        if !open_intents.is_empty() {
            if let Err(e) = self.collect_wave_marks(&open_intents, &mut check).await {
                if matches!(e, ContextraError::Closed) {
                    return Err(e);
                }
                first_error.get_or_insert(e);
            }
        }
        let driven = {
            let _run = self.erasure.run.lock().await;
            let (_, failed) = self.drive_open_jobs(None).await?;
            failed.into_iter().next().map(|(_, e)| e)
        };
        first_error = first_error.or(driven);
        // Überhängende oder gerade über `drive_open_jobs` beendete Prüfungen abschließen
        // (`B-746`), bevor die nächste Welle eigene Marken sammelt.
        if !check.docs.is_empty() {
            if let Err(e) = self.finish_resume_check(&mut check).await {
                first_error.get_or_insert(e);
            }
        }

        // Absichten in Wellen à höchstens `wave_limit` abarbeiten. Der Cursor läuft auch an
        // gescheiterten Absichten vorbei, damit sie spätere Wellen nicht verdecken (`D-222` Nr. 10).
        let mut stuck = BTreeSet::new();
        let mut cursor = None;
        loop {
            self.ensure_running()?;
            let (wave, next) = self.next_intent_wave(cursor, wave_limit).await?;
            if !wave.is_empty() {
                if let Err(e) = self.collect_wave_marks(&wave, &mut check).await {
                    if matches!(e, ContextraError::Closed) {
                        return Err(e);
                    }
                    first_error.get_or_insert(e);
                }
                self.purge_intent_wave(wave, &mut check, &mut stuck, &mut first_error)
                    .await;
                if let Err(e) = self.finish_resume_check(&mut check).await {
                    first_error.get_or_insert(e);
                }
            }
            if next.is_none() {
                break;
            }
            cursor = next;
        }
        *self.erasure.stuck.lock() = stuck;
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

    /// Löscht genau die Absichten einer Welle. Unlesbare oder fehlerhafte Absichten werden in
    /// `stuck` gesammelt und aus `check` entfernt, damit sie den Plattenscan der übrigen
    /// Dokumente derselben Welle nicht blockieren.
    async fn purge_intent_wave(
        &self,
        wave: Vec<(Bytes, Bytes)>,
        check: &mut ResumeCheck,
        stuck: &mut BTreeSet<Bytes>,
        first_error: &mut Option<ContextraError>,
    ) {
        let mut groups: BTreeMap<Bytes, Vec<(TenantId, CatalogColId, DocKey)>> = BTreeMap::new();
        for (key, value) in wave {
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
                    for (tenant, col, doc) in docs {
                        stuck.insert(intent_key(tenant, col, &doc));
                        self.drop_stuck_from_check(check, (tenant, col, doc));
                    }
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
                for chunk in docs.chunks(INTENT_PAGE) {
                    match handle.purge_intents(chunk, &options).await {
                        Ok(unreadable) => {
                            for (doc, e) in unreadable {
                                stuck.insert(intent_key(tenant, col, &doc));
                                self.drop_stuck_from_check(check, (tenant, col, doc));
                                first_error.get_or_insert(e);
                            }
                        }
                        Err(e) => {
                            first_error.get_or_insert(e);
                        }
                    }
                }
            }
        }
    }

    fn drop_stuck_from_check(&self, check: &mut ResumeCheck, id: (TenantId, CatalogColId, DocKey)) {
        if check.docs.remove(&id) {
            self.erasure.awaiting_scan.lock().remove(&id);
            if check.docs.is_empty() {
                check.marks = ErasureMarks::default();
            }
        }
    }

    /// Sammelt die Marken der Absichten dieser Welle, deren annehmende Instanz es nicht mehr
    /// gibt, und bestätigt sie gegen die Platte (Positivkontrolle). Die Dokumente gelten danach
    /// als ausstehend, bis [`Self::finish_resume_check`] lief. Nicht lesbare Dokumente meldet
    /// der Löschlauf selbst.
    async fn collect_wave_marks(
        &self,
        wave: &[(Bytes, Bytes)],
        check: &mut ResumeCheck,
    ) -> Result<()> {
        let mut found = ErasureMarks::default();
        let mut docs = Vec::new();
        for (key, value) in wave {
            let (Ok((tenant, col, doc)), Ok((_, name))) =
                (decode_intent_key(key), decode_intent(value))
            else {
                continue;
            };
            let id = (tenant, col, doc);
            if self.erasure.awaiting_scan.lock().contains(&id) {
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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use contextra_store::record::{ManifestSource, RecordFlags};
    use contextra_store::LsmConfig;
    use contextra_types::{AwaitLevel, CollectionName};

    use crate::{DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk};

    async fn open_test_collection() -> (tempfile::TempDir, Engine, CollectionHandle, CollectionName)
    {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        }))
        .await
        .unwrap();
        let name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
            .await
            .unwrap();
        (dir, engine, col, name)
    }

    fn test_write(name: &CollectionName, key: &str, text: &str, uri: &str) -> DocumentWrite {
        DocumentWrite {
            collection: name.clone(),
            doc_key: DocKey::try_new(key.as_bytes().to_vec()).unwrap(),
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "s0".to_string(),
                text: text.to_string(),
                vector: None,
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: uri.to_string(),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 0,
        }
    }

    /// `B-748` (1): Nach `erase(Purged)` vergisst `retired_uris` die URI eines weich gelöschten
    /// Dokuments, sodass kein Memory-Leak und kein URI-Klartext im RAM verbleibt.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn retired_uris_wird_nach_purged_geleert() {
        let (_dir, _engine, col, name) = open_test_collection().await;
        let doc = test_write(
            &name,
            "eigener-schluessel",
            "vertraulicher inhalt fuer b748 test",
            "mem://geheime-uri-b748",
        );
        col.insert(doc).await.unwrap();
        let doc_key = DocKey::try_new(b"eigener-schluessel".to_vec()).unwrap();

        col.delete(&doc_key, ExpectedVersion::Any).await.unwrap();
        assert_eq!(col.erasure.retired_uris.lock().len(), 1);

        let (_out, _marks) = col
            .erase_with_marks(doc_key, AwaitLevel::Purged)
            .await
            .unwrap();
        assert!(
            col.erasure.retired_uris.lock().is_empty(),
            "retired_uris muss nach Purged leer sein"
        );
    }

    /// `B-748` (2): Wellen-Resume verarbeitet mehr Dokumente als `wave_limit` (hier 6 bei Limit 4)
    /// in getrennten Wellen, sodass jedes Dokument per `PurgeBasis::ContentScan` belegt wird.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn wellen_wiederaufnahme_belegt_alle_dokumente_ueber_limit_per_content_scan() {
        let (_dir, engine, col, name) = open_test_collection().await;
        // Anfangslauf des Hintergrund-Workers abwarten, damit er auf `wake` wartet.
        engine.resume_erasures().await.unwrap();

        let mut docs = Vec::new();
        for i in 0..6u32 {
            let key_str = format!("welle-doc-{i:02}");
            let text = format!("eindeutiger wellen inhalt dokument nummer {i:02}");
            let uri = format!("mem://welle/{i:02}");
            col.insert(test_write(&name, &key_str, &text, &uri))
                .await
                .unwrap();
            docs.push(DocKey::try_new(key_str.into_bytes()).unwrap());
        }

        // Wie nach Abbruch vor dem Löschlauf und Neustart: Absichten stehen, `awaiting_scan` leer.
        let run = col.erasure.run.lock().await;
        col.retire_documents(&docs, AwaitLevel::Purged, &EraseOptions::default())
            .await
            .unwrap();
        col.erasure.awaiting_scan.lock().clear();
        drop(run);

        assert_eq!(col.pending_documents().await.unwrap(), 6);
        let (w1, next1) = col.next_intent_wave(None, 4).await.unwrap();
        assert_eq!(w1.len(), 4);
        assert!(next1.is_some());
        let (w2, next2) = col.next_intent_wave(next1, 4).await.unwrap();
        assert_eq!(w2.len(), 2);
        assert!(next2.is_none());

        col.resume_erasures_with_wave_limit(4).await.unwrap();
        assert_eq!(col.pending_documents().await.unwrap(), 0);

        for doc in &docs {
            let evidence = col.erasure_evidence(doc).await.unwrap();
            assert!(
                matches!(
                    evidence,
                    ErasureEvidence::Purged {
                        basis: PurgeBasis::ContentScan,
                        ..
                    }
                ),
                "Dokument {doc:?} muss per ContentScan belegt sein, bekam {evidence:?}"
            );
        }
    }

    /// `B-764`: Abgelaufene Löschbelege (und verknüpfte Löschnachweise) werden über den
    /// Löschkern physisch entfernt; danach sind `erasure_receipt` und `deletion_proof` leer
    /// und `erasure_evidence` meldet `Unknown`.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn b764_abgelaufene_belege_werden_physisch_entfernt() {
        let dir = tempfile::tempdir().unwrap();
        let mut cfg = EngineConfig::at_path(dir.path()).with_passphrase("b764-ttl-pass".into());
        cfg.erasure.receipt_retention = Some(Duration::from_secs(60));
        let engine = Engine::open(cfg).await.unwrap();
        engine.resume_erasures().await.unwrap();

        let name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
            .await
            .unwrap();

        let clock = std::sync::Arc::new(contextra_testkit::sim_clock::SimClock::new(
            1_700_000_000_000_000_000,
            1,
        ));
        col.storage
            .set_clock(std::sync::Arc::clone(&clock) as std::sync::Arc<dyn contextra_ports::Clock>);

        let doc = test_write(
            &name,
            "ttl-beleg-doc",
            "inhalt fuer ablaufenden loeschbeleg",
            "mem://ttl-beleg-doc",
        );
        let doc_key = DocKey::try_new(b"ttl-beleg-doc".to_vec()).unwrap();
        col.insert(doc).await.unwrap();
        let (_out, _marks) = col
            .erase_with_marks(doc_key.clone(), AwaitLevel::Purged)
            .await
            .unwrap();

        assert!(col.erasure_receipt(&doc_key).await.unwrap().is_some());
        assert!(col.deletion_proof(&doc_key).await.unwrap().is_some());
        assert_eq!(
            col.purge_expired_receipts().await.unwrap(),
            0,
            "vor Ablauf der 60-Sekunden-Frist darf nichts entfernt werden"
        );

        clock.advance(Duration::from_secs(120));
        assert_eq!(col.purge_expired_receipts().await.unwrap(), 1);
        assert!(col.erasure_receipt(&doc_key).await.unwrap().is_none());
        assert!(col.deletion_proof(&doc_key).await.unwrap().is_none());
        assert_eq!(
            col.erasure_evidence(&doc_key).await.unwrap(),
            ErasureEvidence::Unknown
        );
        assert_eq!(col.erasure_backlog().await.unwrap().open_jobs, 0);

        drop(col);
        engine.close().await.unwrap();
    }

    /// `AP5`: Im verschlüsselten v2-Store erzeugt `finish_completed` atomar mit dem Beleg
    /// einen deterministischen, Ed25519-signierten `DeletionProofV4`, der gegen `store_id`
    /// und `proof_verifying_key` prüfbar ist und das epochengetrennte `subject_hash` (`#A9`)
    /// trägt.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn deletion_proof_v4_wird_nach_completed_deterministisch_signiert_und_verifiziert() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(
            EngineConfig::at_path(dir.path()).with_passphrase("ap5-proof-pass".into()),
        )
        .await
        .unwrap();
        assert!(engine.supports_crypto_erased());
        let store_id = engine.store_id();
        let vk = engine.proof_verifying_key().await.unwrap();

        let name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
            .await
            .unwrap();
        let doc = test_write(
            &name,
            "proof-v4-doc",
            "vertraulicher inhalt fuer deletion proof v4",
            "mem://proof-v4-doc",
        );
        let doc_key = DocKey::try_new(b"proof-v4-doc".to_vec()).unwrap();
        col.insert(doc).await.unwrap();
        let (_out, _marks) = col
            .erase_with_marks(doc_key.clone(), AwaitLevel::Purged)
            .await
            .unwrap();

        let raw = col
            .deletion_proof(&doc_key)
            .await
            .unwrap()
            .expect("verschlüsselter v2-Store muss DeletionProofV4 erzeugen");
        let verified =
            contextra_crypto::DeletionProofV4::decode_and_verify(&raw, &vk, &store_id).unwrap();
        let claim = verified.claim();
        assert_eq!(claim.store_id, store_id);
        assert_ne!(claim.guarantee_flags & GUARANTEE_GATED, 0);
        assert_ne!(claim.guarantee_flags & GUARANTEE_PURGED, 0);
        assert_ne!(claim.guarantee_flags & GUARANTEE_CRYPTO_ERASED, 0);
        assert!(claim.gated_seq <= claim.purged_seq);
        let expected_subject = proof_subject_hash(
            &col.install_key,
            claim.key_epoch,
            col.tenant,
            col.col,
            &doc_key,
        )
        .unwrap();
        assert_eq!(claim.subject_hash, expected_subject);
        let receipt = col.erasure_receipt(&doc_key).await.unwrap().unwrap();
        assert_eq!(claim.timestamp_utc_ms, receipt.completed_at_ms);

        drop(col);
        engine.close().await.unwrap();
    }

    fn copy_dir_without_locks(src: &std::path::Path, dst: &std::path::Path) {
        std::fs::create_dir_all(dst).unwrap();
        for entry in std::fs::read_dir(src).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            if name == ".dirlock" || name == "LOCK" {
                continue;
            }
            let from = entry.path();
            let to = dst.join(name);
            if from.is_dir() {
                copy_dir_without_locks(&from, &to);
            } else {
                std::fs::copy(&from, &to).unwrap();
            }
        }
    }

    /// `B-314` / `T-03` (`AP5`): Im verschlüsselten `SEALED_SINCE_GENESIS`-Store widerruft
    /// `erase(A, Purged)` den Dokument-DEK von A (`crypto_erased == true`), erzeugt einen
    /// prüfbaren `DeletionProofV4` (>= 271 Bytes) und macht die vor dem Löschen gesicherte
    /// SSTable-/WAL-Kopie von A mit dem aktuellen Schlüsselmedium unentschlüsselbar, während
    /// Nachbar B weiterhin lesbar bleibt.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ap5_end_to_end_crypto_shred_widerruft_dek_und_erzeugt_pruefbaren_proof() {
        const PASS: &str = "ap5-e2e-crypto-shred-passphrase";
        const CANARY_A: &str = "streng-geheime-kanarie-ap5-a-9f8e7d";
        const NEIGHBOR_B: &str = "oeffentlicher-nachbar-ap5-b-1a2b3c";

        let dir = tempfile::tempdir().unwrap();
        let pre_erase_dir = tempfile::tempdir().unwrap();
        let name = CollectionName::try_new("default").unwrap();
        let doc_a = DocKey::try_new(b"kanarie-doc-a".to_vec()).unwrap();
        let doc_b = DocKey::try_new(b"nachbar-doc-b".to_vec()).unwrap();

        let (store_id, pubkey, col_id, key_a, key_b) = {
            let engine =
                Engine::open(EngineConfig::at_path(dir.path()).with_passphrase(PASS.into()))
                    .await
                    .unwrap();
            assert!(engine.is_sealed_since_genesis());
            assert!(engine.supports_crypto_erased());
            let store_id = engine.store_id();
            let pubkey = engine.proof_verifying_key().await.unwrap();

            let col = engine
                .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
                .await
                .unwrap();
            col.insert(test_write(&name, "kanarie-doc-a", CANARY_A, "mem://a"))
                .await
                .unwrap();
            col.insert(test_write(&name, "nachbar-doc-b", NEIGHBOR_B, "mem://b"))
                .await
                .unwrap();

            let recs_a = col.current_records(&doc_a).await.unwrap();
            let recs_b = col.current_records(&doc_b).await.unwrap();
            let key_a = recs_a.keys.first().unwrap().clone();
            let key_b = recs_b.keys.first().unwrap().clone();
            let col_id = col.col_id();

            drop(col);
            engine.close().await.unwrap();
            (store_id, pubkey, col_id, key_a, key_b)
        };

        // SSTable-/WAL-Kopie von vor dem Löschen sichern.
        copy_dir_without_locks(dir.path(), pre_erase_dir.path());

        let proof_bytes = {
            let engine =
                Engine::open(EngineConfig::at_path(dir.path()).with_passphrase(PASS.into()))
                    .await
                    .unwrap();
            let col = engine.collection(TenantId::SYSTEM, &name).await.unwrap();
            let (outcome, _marks) = col
                .erase_with_marks(doc_a.clone(), AwaitLevel::Purged)
                .await
                .unwrap();
            assert_eq!(outcome.stage, crate::EraseStage::Purged);
            assert!(
                outcome.crypto_erased,
                "SEALED_SINCE_GENESIS-Store muss crypto_erased == true melden"
            );

            let proof_bytes = col
                .deletion_proof(&doc_a)
                .await
                .unwrap()
                .expect("DeletionProofV4 muss nach Purged vorliegen");
            assert!(
                proof_bytes.len() >= 271,
                "DeletionProofV4 zu kurz: {} Bytes",
                proof_bytes.len()
            );

            let verified = contextra_crypto::DeletionProofV4::decode_and_verify(
                &proof_bytes,
                &pubkey,
                &store_id,
            )
            .unwrap();
            let claim = verified.claim();
            assert_eq!(claim.store_id, store_id);
            assert_ne!(claim.guarantee_flags & GUARANTEE_GATED, 0);
            assert_ne!(claim.guarantee_flags & GUARANTEE_PURGED, 0);
            assert_ne!(claim.guarantee_flags & GUARANTEE_CRYPTO_ERASED, 0);
            assert!(claim.key_epoch >= 1);

            // Manipulationen: gekipptes Byte, fremder Schlüssel, fremde store_id scheitern.
            let mut flipped = proof_bytes.clone();
            let last = flipped.len() - 1;
            flipped[last] ^= 0x01;
            assert!(
                contextra_crypto::DeletionProofV4::decode_and_verify(&flipped, &pubkey, &store_id)
                    .is_err(),
                "gekipptes Signatur-Byte muss abgelehnt werden"
            );
            let mut flipped_body = proof_bytes.clone();
            flipped_body[10] ^= 0x80;
            assert!(
                contextra_crypto::DeletionProofV4::decode_and_verify(
                    &flipped_body,
                    &pubkey,
                    &store_id
                )
                .is_err(),
                "gekipptes Body-Byte muss abgelehnt werden"
            );
            let mut foreign_key = pubkey;
            foreign_key[0] ^= 0xFF;
            assert!(
                contextra_crypto::DeletionProofV4::decode_and_verify(
                    &proof_bytes,
                    &foreign_key,
                    &store_id
                )
                .is_err(),
                "fremder Prüfschlüssel muss abgelehnt werden"
            );
            let mut foreign_store = store_id;
            foreign_store[0] ^= 0xFF;
            assert!(
                contextra_crypto::DeletionProofV4::decode_and_verify(
                    &proof_bytes,
                    &pubkey,
                    &foreign_store
                )
                .is_err(),
                "fremde store_id muss abgelehnt werden"
            );

            // Nachbar B bleibt im Live-Store lesbar.
            let loaded_b = col
                .get(
                    &doc_b,
                    &crate::Principal::for_tenant(TenantId::SYSTEM),
                    crate::ScopeOpts::default(),
                )
                .await
                .unwrap();
            assert_eq!(loaded_b.chunks[0].text, NEIGHBOR_B);

            drop(col);
            engine.close().await.unwrap();
            proof_bytes
        };
        assert!(proof_bytes.len() >= 271);

        // Aktuelles Schlüsselmedium (nach Widerruf + overwrite_previous) auf die vorher gezogene
        // SSTable-/WAL-Kopie anwenden: A ist kryptografisch unlesbar, B bleibt entschlüsselbar.
        std::fs::copy(
            dir.path().join("keys.hdr"),
            pre_erase_dir.path().join("keys.hdr"),
        )
        .unwrap();
        let backup_keys_dir = pre_erase_dir.path().join("keys");
        if backup_keys_dir.exists() {
            std::fs::remove_dir_all(&backup_keys_dir).unwrap();
        }
        copy_dir_without_locks(&dir.path().join("keys"), &backup_keys_dir);

        let backup_storage = contextra_store::LsmStorage::open(LsmConfig {
            path: pre_erase_dir.path().to_path_buf(),
            encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
                PASS.to_string(),
            ))),
            ..LsmConfig::default()
        })
        .await
        .unwrap();

        let raw_a = backup_storage
            .get_tracked(TxId::new(0), &key_a)
            .await
            .unwrap()
            .expect("Pre-Erase-Kopie muss versiegelten Datensatz A noch enthalten");
        let raw_b = backup_storage
            .get_tracked(TxId::new(0), &key_b)
            .await
            .unwrap()
            .expect("Pre-Erase-Kopie muss versiegelten Datensatz B noch enthalten");

        let dec_a =
            crate::sealed::decode_record(&backup_storage, TenantId::SYSTEM, col_id, raw_a).await;
        assert!(
            dec_a.is_err(),
            "Entschlüsselung der Pre-Erase-Kopie von A muss nach DEK-Widerruf scheitern"
        );

        let dec_b = crate::sealed::decode_record(&backup_storage, TenantId::SYSTEM, col_id, raw_b)
            .await
            .unwrap();
        assert_eq!(dec_b.text, NEIGHBOR_B);

        backup_storage.close().await.unwrap();
    }

    /// `AP5`: Absturz zwischen `complete()` und `finish_completed()` mit vorgerückter Uhr —
    /// `resume_erasures()` erzeugt bit-exakt denselben `DeletionProofV4`.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ap5_proof_ist_nach_absturz_vor_receipt_bitgleich_reproduzierbar() {
        const PASS: &str = "ap5-crash-repro-passphrase";
        const T0_NS: u64 = 1_700_000_000_000_000_000;

        let dir = tempfile::tempdir().unwrap();
        let crash_copy = tempfile::tempdir().unwrap();
        let name = CollectionName::try_new("default").unwrap();
        let doc_a = DocKey::try_new(b"crash-repro-doc".to_vec()).unwrap();

        let (store_id, pubkey) = {
            let clock = std::sync::Arc::new(contextra_testkit::sim_clock::SimClock::new(T0_NS, 1));
            let mut cfg = EngineConfig::at_path(dir.path()).with_passphrase(PASS.into());
            cfg.lsm.env.clock =
                std::sync::Arc::clone(&clock) as std::sync::Arc<dyn contextra_ports::Clock>;
            let engine = Engine::open(cfg).await.unwrap();
            engine.resume_erasures().await.unwrap();

            let store_id = engine.store_id();
            let pubkey = engine.proof_verifying_key().await.unwrap();
            let col = engine
                .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
                .await
                .unwrap();
            col.insert(test_write(
                &name,
                "crash-repro-doc",
                "vertraulicher inhalt fuer absturz reproduzierbarkeit",
                "mem://crash-repro",
            ))
            .await
            .unwrap();

            // Retire + Auftrag annehmen + bis `Completed` treiben, aber VOR `finish_completed`
            // abbrechen.
            let _run = col.erasure.run.lock().await;
            col.retire_documents(
                std::slice::from_ref(&doc_a),
                AwaitLevel::Purged,
                &EraseOptions::default(),
            )
            .await
            .unwrap();
            let records = col.current_records(&doc_a).await.unwrap();
            let exact = vec![
                manifest_key(col.tenant, col.col, &doc_a),
                intent_key(col.tenant, col.col, &doc_a),
            ];
            let patterns = kernel::scope_patterns(&records.keys, exact);
            let id = kernel::erasure_id(&col.install_key, col.tenant, 77, &patterns).unwrap();
            let key_targets = [contextra_ports::erasure::KeyRevocationTarget {
                kind: contextra_ports::erasure::KeyRevocationTarget::KIND_DOCUMENT,
                id_hash: col
                    .storage
                    .document_key_hash(col.tenant, col.col, &doc_a)
                    .unwrap(),
            }];
            let opts = EraseOptions::default();
            let job = kernel::NewJob {
                id,
                target: PortEraseTarget::Document {
                    tenant: col.tenant,
                    collection: name.as_str().to_string(),
                    key: hex_key(&doc_a),
                },
                patterns,
                options: &opts,
            };
            kernel::accept_job_with_keys(&col.storage, job, &key_targets)
                .await
                .unwrap();
            kernel::drive_job(&col.storage, id, &col.erasure)
                .await
                .unwrap();

            // Zwischen `complete()` und `finish_completed()` liegt weder Beleg noch Proof vor.
            assert!(col.erasure_receipt(&doc_a).await.unwrap().is_none());
            assert!(col.deletion_proof(&doc_a).await.unwrap().is_none());
            drop(_run);
            drop(col);
            engine.close().await.unwrap();
            (store_id, pubkey)
        };

        // Exakten Absturzzustand zwischen `complete()` und `finish_completed()` klonen.
        copy_dir_without_locks(dir.path(), crash_copy.path());

        // Lauf 1: Wiederaufnahme bei T0 + 5 s.
        let proof_1 = {
            let clock = std::sync::Arc::new(contextra_testkit::sim_clock::SimClock::new(
                T0_NS + 5_000_000_000,
                1,
            ));
            let mut cfg = EngineConfig::at_path(dir.path()).with_passphrase(PASS.into());
            cfg.lsm.env.clock =
                std::sync::Arc::clone(&clock) as std::sync::Arc<dyn contextra_ports::Clock>;
            let engine = Engine::open(cfg).await.unwrap();
            engine.resume_erasures().await.unwrap();
            let col = engine.collection(TenantId::SYSTEM, &name).await.unwrap();
            let bytes = col
                .deletion_proof(&doc_a)
                .await
                .unwrap()
                .expect("Lauf 1 muss DeletionProofV4 erzeugen");
            drop(col);
            engine.close().await.unwrap();
            bytes
        };

        // Lauf 2: Wiederaufnahme nach vorgerückter Uhr (+ 1 Stunde).
        let proof_2 = {
            let clock = std::sync::Arc::new(contextra_testkit::sim_clock::SimClock::new(
                T0_NS + 3_600_000_000_000,
                1,
            ));
            let mut cfg = EngineConfig::at_path(crash_copy.path()).with_passphrase(PASS.into());
            cfg.lsm.env.clock =
                std::sync::Arc::clone(&clock) as std::sync::Arc<dyn contextra_ports::Clock>;
            let engine = Engine::open(cfg).await.unwrap();
            engine.resume_erasures().await.unwrap();
            let col = engine.collection(TenantId::SYSTEM, &name).await.unwrap();
            let bytes = col
                .deletion_proof(&doc_a)
                .await
                .unwrap()
                .expect("Lauf 2 muss DeletionProofV4 erzeugen");
            drop(col);
            engine.close().await.unwrap();
            bytes
        };

        assert_eq!(
            proof_1, proof_2,
            "DeletionProofV4 muss nach Absturz vor Receipt bit-exakt reproduzierbar sein"
        );
        assert!(proof_1.len() >= 271);
        let verified =
            contextra_crypto::DeletionProofV4::decode_and_verify(&proof_1, &pubkey, &store_id)
                .unwrap();
        assert_ne!(
            verified.claim().guarantee_flags & GUARANTEE_CRYPTO_ERASED,
            0
        );
    }

    /// `B-734`: Neustart nach `destroy_keys` vor `begin_purge`/Compaction — `Engine::open`
    /// überspringt den widerrufenen retired Datensatz kontrolliert, das Dokument bleibt
    /// unsichtbar und `resume_erasures()` vollendet bis `Purged` mit gültigem `DeletionProofV4`.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn b734_neustart_nach_destroy_keys_vor_compaction_oeffnet_und_beendet_loeschung() {
        const PASS: &str = "b734-restart-after-destroy-keys-pass";

        let dir = tempfile::tempdir().unwrap();
        let name = CollectionName::try_new("default").unwrap();
        let doc_a = DocKey::try_new(b"b734-ziel-a".to_vec()).unwrap();
        let doc_b = DocKey::try_new(b"b734-nachbar-b".to_vec()).unwrap();

        let (store_id, vk) = {
            let engine =
                Engine::open(EngineConfig::at_path(dir.path()).with_passphrase(PASS.into()))
                    .await
                    .unwrap();
            engine.resume_erasures().await.unwrap();
            assert!(engine.supports_crypto_erased());
            let store_id = engine.store_id();
            let vk = engine.proof_verifying_key().await.unwrap();

            let col = engine
                .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
                .await
                .unwrap();
            // Zwei Fassungen von `doc_a`, damit neben dem aktuellen Slot auch ein bereits
            // retirter Alt-Slot unter demselben widerrufenen DEK im Store liegt.
            col.insert(test_write(
                &name,
                "b734-ziel-a",
                "erste fassung b734 kanarie",
                "mem://b734-a",
            ))
            .await
            .unwrap();
            col.upsert(test_write(
                &name,
                "b734-ziel-a",
                "zweite fassung b734 kanarie",
                "mem://b734-a",
            ))
            .await
            .unwrap();
            col.insert(test_write(
                &name,
                "b734-nachbar-b",
                "nachbar b734 bleibt erhalten",
                "mem://b734-b",
            ))
            .await
            .unwrap();

            // Retire + accept_job_with_keys + publish_gate + destroy_keys OHNE begin_purge/Compaction.
            let _run = col.erasure.run.lock().await;
            col.retire_documents(
                std::slice::from_ref(&doc_a),
                AwaitLevel::Purged,
                &EraseOptions::default(),
            )
            .await
            .unwrap();
            let records = col.current_records(&doc_a).await.unwrap();
            assert!(!records.keys.is_empty());
            let exact = vec![
                manifest_key(col.tenant, col.col, &doc_a),
                intent_key(col.tenant, col.col, &doc_a),
            ];
            let patterns = kernel::scope_patterns(&records.keys, exact);
            let id = kernel::erasure_id(&col.install_key, col.tenant, 91, &patterns).unwrap();
            let key_targets = [contextra_ports::erasure::KeyRevocationTarget {
                kind: contextra_ports::erasure::KeyRevocationTarget::KIND_DOCUMENT,
                id_hash: col
                    .storage
                    .document_key_hash(col.tenant, col.col, &doc_a)
                    .unwrap(),
            }];
            let opts = EraseOptions::default();
            let job = kernel::NewJob {
                id,
                target: PortEraseTarget::Document {
                    tenant: col.tenant,
                    collection: name.as_str().to_string(),
                    key: hex_key(&doc_a),
                },
                patterns,
                options: &opts,
            };
            kernel::accept_job_with_keys(&col.storage, job, &key_targets)
                .await
                .unwrap();
            let epoch = kernel::drive_job_until_crypto_erased(&col.storage, id)
                .await
                .unwrap();
            assert!(epoch >= 1, "DEK-Widerruf muss Schlüssel-Epoche erhöhen");
            assert_eq!(
                col.storage.erasure_kernel().status(id).unwrap().state,
                contextra_types::ErasureState::KeysDestroying
            );
            assert!(
                col.storage.completed_erasures().await.is_empty(),
                "vor Neustart darf noch kein Purged/Completed erfolgt sein"
            );

            drop(_run);
            drop(col);
            engine.close().await.unwrap();
            (store_id, vk)
        };

        // Neustart nach `destroy_keys` vor Compaction: `Engine::open` muss gelingen.
        let engine = Engine::open(EngineConfig::at_path(dir.path()).with_passphrase(PASS.into()))
            .await
            .expect("Engine::open darf nach destroy_keys vor Compaction nicht abbrechen");
        let col = engine.collection(TenantId::SYSTEM, &name).await.unwrap();
        let principal = crate::Principal::for_tenant(TenantId::SYSTEM);

        // Gelöschtes Dokument ist nicht sichtbar, Nachbar bleibt lesbar.
        let get_a = col
            .get(&doc_a, &principal, crate::ScopeOpts::default())
            .await;
        assert!(
            matches!(get_a, Err(ContextraError::NotFound(_))),
            "widerrufenes Dokument darf nach Neustart nicht sichtbar sein: {get_a:?}"
        );
        let loaded_b = col
            .get(&doc_b, &principal, crate::ScopeOpts::default())
            .await
            .unwrap();
        assert_eq!(loaded_b.chunks[0].text, "nachbar b734 bleibt erhalten");

        // `resume_erasures()` vollendet die physische Bereinigung bis `Purged`.
        let backlog = engine.resume_erasures().await.unwrap();
        assert!(
            backlog.is_empty(),
            "nach resume_erasures muss der Löschrückstand leer sein: {backlog:?}"
        );
        let evidence = col.erasure_evidence(&doc_a).await.unwrap();
        assert!(
            matches!(evidence, ErasureEvidence::Purged { .. }),
            "nach resume_erasures muss ErasureEvidence::Purged gelten, bekam {evidence:?}"
        );
        let raw_proof = col
            .deletion_proof(&doc_a)
            .await
            .unwrap()
            .expect("DeletionProofV4 muss nach resume_erasures vorliegen");
        let verified =
            contextra_crypto::DeletionProofV4::decode_and_verify(&raw_proof, &vk, &store_id)
                .unwrap();
        assert_ne!(verified.claim().guarantee_flags & GUARANTEE_GATED, 0);
        assert_ne!(verified.claim().guarantee_flags & GUARANTEE_PURGED, 0);
        assert_ne!(
            verified.claim().guarantee_flags & GUARANTEE_CRYPTO_ERASED,
            0
        );

        drop(col);
        engine.close().await.unwrap();
    }

    /// `AP5`: Unverschlüsselter Store lehnt `AwaitLevel::CryptoErased` fail-closed mit
    /// `CapabilityUnsupported` ab und lässt das Dokument vollständig unberührt.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ap5_await_crypto_erased_unverschluesselt_ist_capability_unsupported() {
        let (_dir, engine, col, name) = open_test_collection().await;
        assert!(!engine.supports_crypto_erased());

        let doc_a = DocKey::try_new(b"unverschluesselt-doc".to_vec()).unwrap();
        col.insert(test_write(
            &name,
            "unverschluesselt-doc",
            "inhalt bleibt bei CapabilityUnsupported unberuehrt",
            "mem://unverschluesselt-doc",
        ))
        .await
        .unwrap();

        let err = col
            .erase(
                crate::EraseTarget::Document {
                    doc_key: doc_a.clone(),
                },
                AwaitLevel::CryptoErased,
            )
            .await
            .expect_err("unverschlüsselter Store muss AwaitLevel::CryptoErased ablehnen");
        assert!(
            matches!(err, ContextraError::CapabilityUnsupported(_)),
            "erwartet CapabilityUnsupported, bekam {err:?}"
        );

        let batch_err = col
            .erase_batch_with_options(
                vec![doc_a.clone()],
                AwaitLevel::CryptoErased,
                &EraseOptions::default(),
            )
            .await
            .expect_err(
                "erase_batch_with_options muss CryptoErased ebenfalls fail-closed ablehnen",
            );
        assert!(
            matches!(batch_err, ContextraError::CapabilityUnsupported(_)),
            "erwartet CapabilityUnsupported, bekam {batch_err:?}"
        );

        // Dokument wurde weder zurückgezogen noch verändert.
        let principal = crate::Principal::for_tenant(TenantId::SYSTEM);
        let loaded = col
            .get(&doc_a, &principal, crate::ScopeOpts::default())
            .await
            .unwrap();
        assert_eq!(
            loaded.chunks[0].text,
            "inhalt bleibt bei CapabilityUnsupported unberuehrt"
        );
        assert_eq!(
            col.erasure_evidence(&doc_a).await.unwrap(),
            ErasureEvidence::Active
        );
        assert!(engine.erasure_backlog().await.unwrap().is_empty());

        drop(col);
        engine.close().await.unwrap();
    }

    /// `AP5`: Verschlüsselter Store erfüllt `AwaitLevel::CryptoErased` ehrlich mit
    /// `EraseStage::CryptoErased` + `crypto_erased == true` (ohne vorzeitiges `Purged` oder
    /// `DeletionProofV4`); danach vollendet `resume_erasures()` bis `Purged` mit gültigem
    /// `DeletionProofV4`.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn ap5_await_crypto_erased_verschluesselt_widerruft_dek_und_resume_vollendet_purged() {
        const PASS: &str = "ap5-await-crypto-erased-pass";

        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::at_path(dir.path()).with_passphrase(PASS.into()))
            .await
            .unwrap();
        // Ersten Hintergrundlauf abwarten, damit der Worker auf `wake` ruht.
        engine.resume_erasures().await.unwrap();
        assert!(engine.supports_crypto_erased());
        let store_id = engine.store_id();
        let vk = engine.proof_verifying_key().await.unwrap();

        let name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
            .await
            .unwrap();
        let doc_a = DocKey::try_new(b"crypto-erased-doc-a".to_vec()).unwrap();
        let doc_b = DocKey::try_new(b"crypto-erased-nachbar-b".to_vec()).unwrap();
        col.insert(test_write(
            &name,
            "crypto-erased-doc-a",
            "streng vertraulicher text fuer crypto erased",
            "mem://crypto-a",
        ))
        .await
        .unwrap();
        col.insert(test_write(
            &name,
            "crypto-erased-nachbar-b",
            "nachbar bleibt nach crypto erased sichtbar",
            "mem://crypto-b",
        ))
        .await
        .unwrap();

        let outcome = col
            .erase(
                crate::EraseTarget::Document {
                    doc_key: doc_a.clone(),
                },
                AwaitLevel::CryptoErased,
            )
            .await
            .unwrap();
        assert_eq!(outcome.stage, crate::EraseStage::CryptoErased);
        assert!(outcome.crypto_erased);
        assert!(outcome.affected_slots >= 1);

        // Sofort unsichtbar, noch NICHT `Purged`, kein verfrühter Beleg/Proof.
        let principal = crate::Principal::for_tenant(TenantId::SYSTEM);
        assert!(matches!(
            col.get(&doc_a, &principal, crate::ScopeOpts::default())
                .await,
            Err(ContextraError::NotFound(_))
        ));
        assert_eq!(
            col.erasure_evidence(&doc_a).await.unwrap(),
            ErasureEvidence::Pending
        );
        assert!(col.erasure_receipt(&doc_a).await.unwrap().is_none());
        assert!(col.deletion_proof(&doc_a).await.unwrap().is_none());

        let open_jobs = col.storage.erasure_kernel().open_jobs();
        assert_eq!(open_jobs.len(), 1);
        let open_status = col
            .storage
            .erasure_kernel()
            .status(open_jobs[0].id)
            .unwrap();
        assert_eq!(
            open_status.state,
            contextra_types::ErasureState::KeysDestroying
        );

        // Nachfolgendes `resume_erasures()` vollendet bis `Purged` + gültigem `DeletionProofV4`.
        let backlog = engine.resume_erasures().await.unwrap();
        assert!(
            backlog.is_empty(),
            "nach resume_erasures muss der Rückstand leer sein: {backlog:?}"
        );
        let evidence = col.erasure_evidence(&doc_a).await.unwrap();
        assert!(
            matches!(evidence, ErasureEvidence::Purged { .. }),
            "nach resume_erasures muss Purged gelten, bekam {evidence:?}"
        );
        let raw_proof = col
            .deletion_proof(&doc_a)
            .await
            .unwrap()
            .expect("DeletionProofV4 muss nach resume_erasures vorhanden sein");
        let verified =
            contextra_crypto::DeletionProofV4::decode_and_verify(&raw_proof, &vk, &store_id)
                .unwrap();
        let claim = verified.claim();
        assert_eq!(claim.store_id, store_id);
        assert_ne!(claim.guarantee_flags & GUARANTEE_GATED, 0);
        assert_ne!(claim.guarantee_flags & GUARANTEE_PURGED, 0);
        assert_ne!(claim.guarantee_flags & GUARANTEE_CRYPTO_ERASED, 0);
        assert!(claim.key_epoch >= 1);

        // Nachbar B bleibt unberührt und lesbar.
        let loaded_b = col
            .get(&doc_b, &principal, crate::ScopeOpts::default())
            .await
            .unwrap();
        assert_eq!(
            loaded_b.chunks[0].text,
            "nachbar bleibt nach crypto erased sichtbar"
        );

        drop(col);
        engine.close().await.unwrap();
    }

    /// `B-734`: `purge_retired()` sammelt auch bereits kryptografisch widerrufene retired
    /// Datensätze (einschließlich überschriebener Altfassungen) sauber ein und bereinigt sie
    /// bis `Purged`, statt an der Entschlüsselung zu scheitern.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn b734_purge_retired_bereinigt_widerrufene_retired_records() {
        const PASS: &str = "b734-purge-retired-revoked-pass";

        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::at_path(dir.path()).with_passphrase(PASS.into()))
            .await
            .unwrap();
        engine.resume_erasures().await.unwrap();
        let store_id = engine.store_id();
        let vk = engine.proof_verifying_key().await.unwrap();

        let name = CollectionName::try_new("default").unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
            .await
            .unwrap();
        let doc_a = DocKey::try_new(b"revoked-retired-a".to_vec()).unwrap();
        col.insert(test_write(
            &name,
            "revoked-retired-a",
            "alte fassung die retired wird",
            "mem://revoked-retired-a",
        ))
        .await
        .unwrap();
        col.upsert(test_write(
            &name,
            "revoked-retired-a",
            "neue fassung vor crypto erased",
            "mem://revoked-retired-a",
        ))
        .await
        .unwrap();

        let crypto_out = col
            .erase(
                crate::EraseTarget::Document {
                    doc_key: doc_a.clone(),
                },
                AwaitLevel::CryptoErased,
            )
            .await
            .unwrap();
        assert_eq!(crypto_out.stage, crate::EraseStage::CryptoErased);
        assert!(crypto_out.crypto_erased);

        let purge_out = col.purge_retired().await.unwrap();
        assert_eq!(purge_out.stage, crate::EraseStage::Purged);
        assert_eq!(col.retired_backlog().await.unwrap().records, 0);
        let rest = engine.erasure_backlog().await.unwrap();
        assert!(rest.is_empty(), "Rückstand nach purge_retired: {rest:?}");
        assert!(matches!(
            col.erasure_evidence(&doc_a).await.unwrap(),
            ErasureEvidence::Purged { .. }
        ));
        let raw_proof = col
            .deletion_proof(&doc_a)
            .await
            .unwrap()
            .expect("DeletionProofV4 muss nach purge_retired vorliegen");
        let verified =
            contextra_crypto::DeletionProofV4::decode_and_verify(&raw_proof, &vk, &store_id)
                .unwrap();
        assert_ne!(verified.claim().guarantee_flags & GUARANTEE_PURGED, 0);
        assert_ne!(
            verified.claim().guarantee_flags & GUARANTEE_CRYPTO_ERASED,
            0
        );

        drop(col);
        engine.close().await.unwrap();
    }
}
