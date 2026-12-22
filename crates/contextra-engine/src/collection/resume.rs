//! # Modul: collection::resume
//!
//! **Zweck:** Führt angenommene Löschungen zu Ende: offene Journal-Aufträge, Absichten ohne
//! Auftrag und Folgeschritte beendeter Aufträge (Quellenzustand, Löschbeleg). Aufgerufen von
//! `erase`, vom Wiederaufnahme-Worker und von `Engine::resume_erasures`.
//!
//! Sperrreihenfolge überall: Dokumentsperren, dann [`ErasureDriver::run`](crate::erasure::driver::ErasureDriver).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;
use std::time::Duration;

use bytes::Bytes;
use contextra_ports::erasure::JobView;
use contextra_ports::{CommitRequest, StagedOp, StorageEngine};
use contextra_store::lsm::SourceState;
use contextra_store::record::{decode_manifest_key, manifest_key};
use contextra_types::{CatalogColId, ContextraError, DocKey, ErasureId, Result, TenantId, TxId};

use super::{hex_key, CollectionHandle};
use crate::erasure::driver::{
    decode_intent, decode_intent_key, intent_key, Receipt, INTENT_PREFIX,
};
use crate::erasure::{kernel, EraseOptions, ErasureBacklog, ErasureEvidence};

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
        for job in &completed {
            for (pattern, _) in job.scope.keys.rules() {
                let Some((tenant, col, doc_key)) = decode_manifest_key(pattern.bytes()) else {
                    continue;
                };
                let source = self.storage.source_record(tenant, col, &doc_key).await?;
                if source.is_some_and(|s| s.state == SourceState::Retired) {
                    self.storage
                        .mark_source_purged(tenant, col, &doc_key)
                        .await?;
                }
                let receipt = Receipt {
                    id: job.id,
                    completed_at_ms: now_ms,
                    resumed: own != Some(job.id),
                };
                ops.push(StagedOp::KvPut {
                    key: Receipt::key(&self.install_key, tenant, col, &hex_key(&doc_key))?,
                    value: receipt.encode(),
                });
            }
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

    /// Löschbeleg eines Dokuments. Er entsteht nur nach `Completed` ([`Self::finish_completed`])
    /// und hängt am dauerhaften Installationsschlüssel. Das Journal kann ihn nach einem Neustart
    /// nicht bestätigen: Dessen MAC-Schlüssel gilt nur für einen Prozess.
    pub(super) async fn receipt(&self, doc_key: &DocKey) -> Result<Option<Receipt>> {
        let key = Receipt::key(&self.install_key, self.tenant, self.col, &hex_key(doc_key))?;
        let Some(raw) = self.storage.get_tracked(TxId::new(0), &key).await? else {
            return Ok(None);
        };
        Receipt::decode(&raw).map(Some)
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
        let open = self
            .storage
            .erasure_kernel()
            .open_jobs()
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
        Ok(match self.receipt(doc_key).await? {
            Some(receipt) => ErasureEvidence::Purged {
                erasure_id: receipt.id.0.iter().map(|b| format!("{b:02x}")).collect(),
                completed_at_ms: receipt.completed_at_ms,
            },
            None => ErasureEvidence::Unknown,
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
        let now = self.storage.clock().now_unix_nanos();
        let oldest_age_ms = open
            .iter()
            .filter_map(|job| erasures.status(job.id))
            .map(|status| now.saturating_sub(status.requested_at) / 1_000_000)
            .max();
        Ok(ErasureBacklog {
            open_jobs: open.len(),
            pending_documents: self.pending_documents().await?,
            oldest_age_ms,
            outstanding_files: self.storage.erasure_outstanding_files().await,
        })
    }

    /// Führt jede angenommene Löschung der Engine so weit wie möglich zu Ende und holt
    /// zurückgestellte Verdichtungen nach. Ein hängender Auftrag hält die übrigen nicht auf;
    /// der erste Fehler wird am Ende gemeldet.
    pub(crate) async fn resume_erasures(&self) -> Result<()> {
        self.ensure_open()?;
        let mut first_error = {
            let _run = self.erasure.run.lock().await;
            let (_, failed) = self.drive_open_jobs(None).await?;
            failed.into_iter().next().map(|(_, e)| e)
        };
        // Je Seite, Collection und Optionen ein Stapel. Der Cursor läuft auch an gescheiterten
        // Absichten vorbei, damit sie spätere nicht verdecken.
        let mut cursor = None;
        loop {
            self.ensure_running()?;
            let (page, next) = self.intent_page(cursor).await?;
            let mut groups: BTreeMap<Bytes, Vec<(TenantId, CatalogColId, DocKey)>> =
                BTreeMap::new();
            for (key, value) in page {
                groups
                    .entry(value)
                    .or_default()
                    .push(decode_intent_key(&key)?);
            }
            for (value, docs) in groups {
                let (options, name) = decode_intent(&value)?;
                let mut by_col: BTreeMap<(TenantId, CatalogColId), Vec<DocKey>> = BTreeMap::new();
                for (tenant, col, doc) in docs {
                    by_col.entry((tenant, col)).or_default().push(doc);
                }
                for ((tenant, col), docs) in by_col {
                    let handle = self.for_collection(tenant, col, name.clone());
                    if let Err(e) = handle.purge_intents(&docs, &options).await {
                        first_error.get_or_insert(e);
                    }
                }
            }
            if next.is_none() {
                break;
            }
            cursor = next;
        }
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

    pub(super) async fn purge_intents(
        &self,
        docs: &[DocKey],
        options: &EraseOptions,
    ) -> Result<()> {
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
        if pending.is_empty() {
            return Ok(());
        }
        let mut older = self
            .older_generations(Some(&pending.iter().map(|d| (*d).clone()).collect()))
            .await?;
        let mut chunk = Vec::with_capacity(pending.len());
        for doc_key in pending {
            let mut records = self.retired_records(doc_key).await?;
            if let Some(more) = older.remove(doc_key) {
                records.absorb(more);
            }
            chunk.push((doc_key.clone(), records));
        }
        self.purge_documents(chunk, options, true).await.map(|_| ())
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
                    self.storage.erasure_pending_delete_notify().notify_one();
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
