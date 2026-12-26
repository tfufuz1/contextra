//! # Modul: engine
//!
//! **Zweck:** `Engine::open` / `Engine::close` — Komposition von `LsmStorage`,
//! `EngineApplier`, `ErasureGate` und `CollectionHandle` (`SPEC §4`, `AP-4`).

use std::collections::BTreeSet;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;

use contextra_crypto::{InstallKey, KeyProvider, KeyResolveContext, SameDevicePolicy};
use contextra_ports::erasure::{
    DocScope, EraseRequest, ErasureError, JobView, KeyPattern, KeyRevocationTarget, KeyScope,
    ResolvedScope, Verdict,
};
use contextra_ports::{CommitRequest, StorageEngine};
use contextra_store::erasure::pending_signal::PendingSignal;
#[cfg(test)]
use contextra_store::record::decode_vector_key;
use contextra_store::record::{
    catalog_key, decode_catalog_key, decode_manifest_key, decode_record_key, manifest_key,
    manifest_prefix, record_key, record_prefix, vector_key, ChunkRecord, DocumentManifest,
    SealedDocumentManifest,
};
use contextra_store::{LsmConfig, LsmStorage, OpenReport};
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, ContextraError, DocKey,
    EraseTarget as PortEraseTarget, ErasureException, ErasureId, GenerationId, ModelMismatchDetail,
    Result, TenantId, TxId,
};

use crate::apply::metadata::MetadataIndex;
use crate::apply::views::{analyze_text, CollectionView, TextView};
use crate::apply::EngineApplier;
use crate::collection::CollectionHandle;
use crate::collection::DocLocks;
use crate::compute_pool::{ComputePool, WorkClass};
use crate::erasure::driver::{decode_intent, encode_intent, union_exceptions, ErasureDriver};
use crate::erasure::kernel;
use crate::erasure::{
    EraseOptions, EraseOutcome, EraseStage, ErasureBacklog, ErasureConfig, ErasureGate,
};
use crate::relations::index::RelationIndex;

/// Präfix der persistenten Collection-Löschabsichten (`erase-col-intent:{tenant}:{col}`, `AP6`).
const COL_INTENT_PREFIX: &[u8] = b"erase-col-intent:";
/// Maximale Zahl der Schlüsselwiderrufsziele je Journal-Auftrag (`MAX_KEY_REVOCATION_TARGETS`).
const MAX_KEY_TARGETS_PER_JOB: usize = 4096;

/// Konfiguration der `Engine`.
#[derive(Clone)]
pub struct EngineConfig {
    pub lsm: LsmConfig,
    pub erasure: ErasureConfig,
    /// Obergrenze gleichzeitiger Suchen (`B-704`). `None` heißt
    /// `std::thread::available_parallelism()`, ersatzweise 1.
    pub max_concurrent_searches: Option<NonZeroUsize>,
}

impl EngineConfig {
    /// Erzeugt eine `EngineConfig` mit dem angegebenen `LsmConfig`.
    pub fn new(lsm: LsmConfig) -> Self {
        Self {
            lsm,
            erasure: ErasureConfig::default(),
            max_concurrent_searches: None,
        }
    }

    /// Standardkonfiguration für das Datenverzeichnis `path`.
    ///
    /// Einstieg für die Fassade (`D-141`), die `contextra-store` nicht direkt kennt.
    pub fn at_path(path: impl Into<std::path::PathBuf>) -> Self {
        Self::new(LsmConfig {
            path: path.into(),
            ..LsmConfig::default()
        })
    }

    /// Aktiviert die Verschlüsselung im Ruhezustand mit der Passphrase.
    pub fn with_passphrase(mut self, passphrase: String) -> Self {
        self.lsm.encryption_passphrase =
            Some(Arc::new(contextra_crypto::SecretString::new(passphrase)));
        self
    }

    /// Aktiviert die Verschlüsselung im Ruhezustand über einen [`KeyProvider`] (`B-49b`, `D-191`).
    ///
    /// # Errors
    /// Liefert Fehler des [`KeyProvider`] (z. B. `PolicyViolation`, `CapabilityUnsupported`).
    pub fn with_key_provider(
        mut self,
        provider: &dyn KeyProvider,
        same_device: SameDevicePolicy,
    ) -> Result<Self> {
        let ctx = KeyResolveContext {
            data_dir: &self.lsm.path,
            same_device,
        };
        let secret = provider.secret(&ctx)?;
        self.lsm.encryption_passphrase = Some(Arc::new(secret));
        Ok(self)
    }

    /// Begrenzt die Zahl gleichzeitiger Suchen (`B-704`).
    pub fn with_max_concurrent_searches(mut self, n: NonZeroUsize) -> Self {
        self.max_concurrent_searches = Some(n);
        self
    }

    /// Setzt den Durability-Modus des WAL.
    pub fn with_durability(mut self, mode: contextra_store::lsm::DurabilityMode) -> Self {
        self.lsm.durability_mode = mode;
        self
    }
}

/// Gesundheitszustand der Engine (u. a. Hintergrundarbeiter für `pending-delete.list`, `B-55d`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EngineHealth {
    /// `true`, sobald ein Hintergrundarbeiter unerwartet mit Fehler endete oder der
    /// Textindex noch nicht vollständig ist (Suchergebnisse können Treffer vermissen).
    pub degraded: bool,
    /// Anzahl fehlgeschlagener oder erzwungen abgebrochener Läufe des Pending-Delete-Workers.
    pub pending_worker_failures: u64,
    /// `true`, solange der Textindex nach dem Öffnen im Hintergrund nachgezogen wird.
    pub text_index_rebuilding: bool,
    /// Anzahl gescheiterter Nachzüge; die betroffene Collection bleibt bis zum nächsten
    /// Öffnen unvollständig durchsuchbar.
    pub text_rebuild_failures: u64,
    /// Unlesbare Vektorsegmente bestehender Collections (`F-01`): Die betroffenen Dokumente
    /// stehen in `documents_without_vector` und müssen neu eingebettet werden.
    pub lost_vector_segments: usize,
    /// Angenommene, noch nicht abgeschlossene Löschaufträge; sie laufen von selbst weiter.
    pub open_erasures: usize,
    /// Gescheiterte Läufe der Wiederaufnahme seit dem Öffnen.
    pub erasure_resume_failures: u64,
}

#[derive(Default)]
struct EngineHealthState {
    degraded: AtomicBool,
    pending_worker_failures: AtomicU64,
}

impl EngineHealthState {
    fn record_pending_worker_failure(&self) {
        self.pending_worker_failures.fetch_add(1, Ordering::Relaxed);
        self.degraded.store(true, Ordering::Release);
    }

    fn snapshot(&self) -> EngineHealth {
        EngineHealth {
            degraded: self.degraded.load(Ordering::Acquire),
            pending_worker_failures: self.pending_worker_failures.load(Ordering::Relaxed),
            text_index_rebuilding: false,
            text_rebuild_failures: 0,
            lost_vector_segments: 0,
            open_erasures: 0,
            erasure_resume_failures: 0,
        }
    }
}

/// Stand des asynchronen Textindex-Nachzugs (`RankingAsync`, `Z-9`).
#[derive(Default)]
pub(crate) struct TextRebuild {
    pending: tokio::sync::watch::Sender<usize>,
    failures: AtomicU64,
}

impl TextRebuild {
    pub(crate) fn pending(&self) -> usize {
        *self.pending.borrow()
    }

    fn failures(&self) -> u64 {
        self.failures.load(Ordering::Acquire)
    }

    /// Wartet, bis kein Nachzug mehr läuft. Ein Generationswechsel darf erst danach beginnen,
    /// sonst übernähme er eine halb gefüllte Textsicht.
    pub(crate) async fn wait(&self) {
        let mut rx = self.pending.subscribe();
        // Der Sender lebt in `self`; `changed` kann deshalb nicht scheitern.
        while *rx.borrow_and_update() > 0 {
            if rx.changed().await.is_err() {
                return;
            }
        }
    }

    fn spawn(
        self: &Arc<Self>,
        pool: Option<&'static ComputePool>,
        view: Arc<CollectionView>,
        live_text: Vec<(ChunkSlot, String)>,
    ) -> tokio::task::JoinHandle<()> {
        self.pending.send_modify(|n| *n = n.saturating_add(1));
        let ticket = RebuildTicket {
            rebuild: Arc::clone(self),
            succeeded: false,
        };
        let job = move || {
            // Das ganze Ticket übernehmen: Eine Closure erfasst sonst nur das kopierbare Feld
            // `succeeded`, und das Ticket meldete schon beim Verlassen von `spawn` das Ende.
            let mut ticket = ticket;
            match merge_text_rebuild(&view, live_text) {
                Ok(()) => ticket.succeeded = true,
                Err(e) => tracing::error!(error = %e, "asynchroner Text-Rebuild abgebrochen"),
            }
        };
        // `run` wartet auf das Permit; `try_spawn_background` verwürfe den Nachzug.
        tokio::spawn(async move {
            let Some(pool) = pool else {
                tracing::error!("Text-Rebuild ohne Rechenpool abgebrochen");
                return;
            };
            if let Err(e) = pool.run(WorkClass::L2, job).await {
                tracing::error!(error = %e, "asynchroner Text-Rebuild abgebrochen");
            }
        })
    }
}

/// Meldet das Ende eines Nachzugs, auch bei Panik oder Abbruch des Tasks.
struct RebuildTicket {
    rebuild: Arc<TextRebuild>,
    succeeded: bool,
}

impl Drop for RebuildTicket {
    fn drop(&mut self) {
        if !self.succeeded {
            self.rebuild.failures.fetch_add(1, Ordering::AcqRel);
        }
        self.rebuild
            .pending
            .send_modify(|n| *n = n.saturating_sub(1));
    }
}

/// Führt den Altstand in die **laufende** Textsicht ein, statt sie zu ersetzen: Während des
/// Nachzugs schreibt und retired der Applier weiter in dieselbe Sicht.
///
/// Slots werden innerhalb einer Generation nie wiederverwendet. Ein Slot, der schon indiziert
/// ist (WAL-Replay) oder inzwischen retired wurde, wird übersprungen. Die Retired-Prüfung
/// läuft unter derselben Sperre wie das Einfügen; ein späteres Retire trifft den Eintrag.
fn merge_text_rebuild(view: &CollectionView, live_text: Vec<(ChunkSlot, String)>) -> Result<()> {
    let present: roaring::RoaringBitmap = {
        let st = view.state.read();
        if st.text.is_restored_from_segments() {
            return Ok(());
        }
        let (_, lengths) = st.text.freeze(|_| true);
        lengths.into_iter().map(|(slot, _)| slot.0).collect()
    };
    for batch in live_text.chunks(LOAD_TEXT_BATCH_SIZE) {
        // Analyse außerhalb der Sperre, damit Schreiber nicht warten.
        let analyses =
            crate::compute_pool::par_map(batch, |(slot, text)| (*slot, analyze_text(text)));
        let mut st = view.state.write();
        for (slot, analysis) in analyses {
            if present.contains(slot.0) || view.vis.is_retired(slot) {
                continue;
            }
            analysis
                .and_then(|a| st.text.insert_analysis(slot, &a))
                .map_err(|e| ContextraError::Internal(format!("Textindex: {e}").into()))?;
        }
    }
    Ok(())
}

/// Bericht von [`Engine::quiesce`]: was nach Ablauf noch offen ist.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct QuiesceReport {
    /// Laufende Textindex-Nachzüge.
    pub text_rebuilds_pending: usize,
    /// Collections, deren Vektorindex-Aufbau noch läuft oder fällig ist.
    pub vector_builds_pending: usize,
    /// Offene Löschaufträge. Der Wiederaufnahme-Worker setzt sie fort; einer, den eine
    /// Sicherung oder ein anderer Halter aufhält, bleibt bis zu dessen Freigabe stehen.
    pub open_erasure_jobs: usize,
}

impl QuiesceReport {
    /// `true`, wenn nichts mehr offen ist.
    pub fn is_quiescent(&self) -> bool {
        *self == Self::default()
    }
}

/// Abstand zwischen zwei Prüfungen in [`Engine::quiesce`].
const QUIESCE_POLL: Duration = Duration::from_millis(5);

/// Frist für das geordnete Ende des Aufräum-Arbeiters.
const PENDING_WORKER_STOP_TIMEOUT: Duration = Duration::from_secs(5);

/// Lebenszyklus-Handle für den Thread von `LsmStorage::run_pending_delete_worker`.
struct PendingDeleteWorker {
    signal: Arc<PendingSignal>,
    health: Arc<EngineHealthState>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl PendingDeleteWorker {
    fn start(storage: Arc<LsmStorage>, health: Arc<EngineHealthState>) -> Result<Self> {
        let signal = storage.pending_delete_signal();
        let task_health = Arc::clone(&health);
        // Gibt der Thread die letzte Referenz auf den Store frei, braucht dessen Abbau
        // weiterhin die Runtime.
        let runtime = tokio::runtime::Handle::current();
        let handle = std::thread::Builder::new()
            .name("ctx-pending-delete".into())
            .spawn(move || {
                let _runtime = runtime.enter();
                run_pending_delete_loop(move || storage.run_pending_delete_worker(), &task_health);
            })
            .map_err(|e| ContextraError::Internal(format!("pending-delete thread: {e}").into()))?;
        Ok(Self {
            signal,
            health,
            handle: Some(handle),
        })
    }

    fn request_stop(&self) {
        if let Err(e) = self.signal.stop() {
            tracing::error!(error = %e, "pending-delete worker stop failed");
            self.health.record_pending_worker_failure();
        }
    }

    /// Stoppt den Worker kooperativ und joint den Thread mit fester Frist (`D-199`).
    async fn shutdown(&mut self) {
        self.request_stop();
        let Some(handle) = self.handle.take() else {
            return;
        };
        let join = tokio::task::spawn_blocking(move || handle.join());
        match tokio::time::timeout(PENDING_WORKER_STOP_TIMEOUT, join).await {
            Ok(Ok(Ok(()))) => {}
            Ok(_) => {
                tracing::error!("pending-delete worker thread panicked");
                self.health.record_pending_worker_failure();
            }
            Err(_) => {
                tracing::error!("pending-delete worker stop timed out; detaching thread");
                self.health.record_pending_worker_failure();
            }
        }
    }
}

impl Drop for PendingDeleteWorker {
    fn drop(&mut self) {
        let Some(handle) = self.handle.take() else {
            return;
        };
        self.request_stop();
        // Kurz abwarten: Der Thread hält den Store samt Verzeichnissperre.
        for _ in 0..1_000 {
            if handle.is_finished() {
                if handle.join().is_err() {
                    tracing::error!("pending-delete worker thread panicked");
                }
                return;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        tracing::error!("pending-delete worker still busy on drop; detaching thread");
    }
}

/// Frist für das geordnete Ende des Wiederaufnahme-Workers. Ein Abbruch danach ist sicher: Der
/// Auftrag steht im Journal und läuft nach dem Öffnen weiter.
const RESUME_WORKER_STOP_TIMEOUT: Duration = Duration::from_secs(10);

/// Lebenszyklus-Handle des Wiederaufnahme-Workers für Löschaufträge.
#[derive(Default)]
struct ResumeWorker {
    running: Option<(Arc<ErasureDriver>, tokio::task::JoinHandle<()>)>,
}

impl ResumeWorker {
    fn start(handle: CollectionHandle, driver: Arc<ErasureDriver>) -> Self {
        Self {
            running: Some((driver, tokio::spawn(handle.run_resume_worker()))),
        }
    }

    async fn shutdown(&mut self) {
        let Some((driver, mut task)) = self.running.take() else {
            return;
        };
        driver.request_stop();
        match tokio::time::timeout(RESUME_WORKER_STOP_TIMEOUT, &mut task).await {
            Ok(Ok(())) => {}
            Ok(Err(e)) => tracing::error!(error = %e, "Wiederaufnahme-Worker gescheitert"),
            Err(_) => {
                tracing::error!("Wiederaufnahme-Worker endet nicht rechtzeitig; Abbruch");
                task.abort();
                if let Err(e) = task.await {
                    if !e.is_cancelled() {
                        tracing::error!(error = %e, "Wiederaufnahme-Worker gescheitert");
                    }
                }
            }
        }
    }
}

impl Drop for ResumeWorker {
    fn drop(&mut self) {
        if let Some((driver, task)) = self.running.take() {
            driver.request_stop();
            task.abort();
        }
    }
}

fn run_pending_delete_loop<F>(run: F, health: &EngineHealthState)
where
    F: FnOnce() -> std::result::Result<(), contextra_types::ErasureError>,
{
    if let Err(err) = run() {
        tracing::error!(error = %err, "pending-delete worker terminated with error");
        health.record_pending_worker_failure();
    }
}

/// Zentrale Contextra-Engine (Ring 3, Klasse C).
pub struct Engine {
    data_dir: PathBuf,
    storage: Arc<LsmStorage>,
    applier: Arc<EngineApplier>,
    erasure_gate: Arc<ErasureGate>,
    erasure_config: ErasureConfig,
    install_key: Arc<InstallKey>,
    doc_locks: Arc<DocLocks>,
    erasure: Arc<ErasureDriver>,
    resume_worker: ResumeWorker,
    search_slots: Arc<tokio::sync::Semaphore>,
    hybrid_slots: Arc<tokio::sync::Semaphore>,
    health: Arc<EngineHealthState>,
    pending_worker: PendingDeleteWorker,
    text_rebuild: Arc<TextRebuild>,
    text_tasks: Vec<tokio::task::JoinHandle<()>>,
}

impl Engine {
    /// Öffnet die Engine mit `LsmStorage::open_with_applier` und spielt vorhandene
    /// WAL-Frames deterministisch in den `EngineApplier` ein (`AP-3`, `AP-4`).
    ///
    /// `install.key` wird erst nach `LsmStorage::open_with_applier` geladen: dann existiert das
    /// Verzeichnis, und der Store hat bereits seine Prüfungen (Format, `keys.hdr`) bestanden.
    /// Ein abgelehntes Öffnen legt so keine Datei an (CG-08, D-92).
    pub async fn open(config: EngineConfig) -> Result<Self> {
        let dir = config.lsm.path.clone();
        let applier = Arc::new(EngineApplier::new());
        let storage = LsmStorage::open_with_applier(
            config.lsm,
            Arc::clone(&applier) as Arc<dyn contextra_ports::CommitApplier>,
        )
        .await?;
        applier.set_sealed_since_genesis(storage.is_sealed_since_genesis());
        // `#A3`: Neue verschlüsselte Stores leiten `install.key` deterministisch aus dem
        // Store-Schlüssel ab, ohne eine Klartextdatei anzulegen. Eine bereits existierende
        // Bestandsdatei `install.key` bleibt für Altdaten-Kompatibilität vorrangig.
        // Unverschlüsselte Stores nutzen weiter `InstallKey::load_or_create` über das `Vfs` (`B-746`).
        let install_key = match storage.derive_install_key()? {
            Some(derived) => {
                let path = dir.join(contextra_crypto::install::INSTALL_KEY_FILE);
                if storage.vfs().exists(&path)? {
                    InstallKey::load_or_create(storage.vfs().as_ref(), &dir)
                        .map_err(ContextraError::from)?
                } else {
                    derived
                }
            }
            None => InstallKey::load_or_create(storage.vfs().as_ref(), &dir)
                .map_err(ContextraError::from)?,
        };
        let install_key = Arc::new(install_key);

        let storage = Arc::new(storage);
        let derived_rebuild_needed = storage.derived_rebuild_needed();
        let pending_text =
            reload_collections_single_scan(&storage, &applier, derived_rebuild_needed).await?;
        load_missing_vectors(&storage, &applier).await?;
        let text_rebuild = Arc::new(TextRebuild::default());
        // `RankingAsync` (`Z-9`): Text-Tokenisierung außerhalb des synchronen Open-Pfads.
        let text_tasks = pending_text
            .into_iter()
            .map(|(view, live_text)| {
                text_rebuild.spawn(crate::compute_pool::default_pool(), view, live_text)
            })
            .collect();
        let erasure_gate = Arc::new(ErasureGate::new());
        let search_limit = config.max_concurrent_searches.map_or_else(
            || std::thread::available_parallelism().map_or(1, NonZeroUsize::get),
            NonZeroUsize::get,
        );

        let health = Arc::new(EngineHealthState::default());
        let pending_worker = PendingDeleteWorker::start(Arc::clone(&storage), Arc::clone(&health))?;

        let mut engine = Self {
            data_dir: dir,
            storage,
            applier,
            erasure_gate,
            erasure_config: config.erasure,
            install_key,
            doc_locks: Arc::new(DocLocks::new()),
            erasure: Arc::new(ErasureDriver::default()),
            resume_worker: ResumeWorker::default(),
            search_slots: Arc::new(tokio::sync::Semaphore::new(search_limit)),
            hybrid_slots: Arc::new(tokio::sync::Semaphore::new(
                search_limit.saturating_sub(1).max(1),
            )),
            health,
            pending_worker,
            text_rebuild,
            text_tasks,
        };
        // Setzt offene Collection-Löschabsichten (`erase-col-intent:`) nach einem Absturz
        // zwischen `DropCollection`-Commit und `accept_job` fort (`AP6`).
        if let Err(e) = engine.resume_col_intents().await {
            tracing::warn!(
                error = %e,
                "Wiederaufnahme offener Collection-Löschabsichten beim Öffnen noch offen"
            );
        }
        // Setzt beim Öffnen fort, was ein Absturz oder ein Dateihalter offengelassen hat.
        engine.resume_worker =
            ResumeWorker::start(engine.maintenance_handle()?, Arc::clone(&engine.erasure));
        Ok(engine)
    }

    /// Wechselt die Verschlüsselungspassphrase über `old` und `new` (`B-49b`, `D-191`, `D-215`).
    ///
    /// Nutzdaten bleiben unberührt; den Weg je nach `keys.hdr` wählt der Store
    /// ([`LsmStorage::change_passphrase`]).
    ///
    /// # Errors
    /// Fehler der Schlüsselanbieter oder von [`LsmStorage::change_passphrase`].
    pub async fn change_passphrase(
        &self,
        old: &dyn KeyProvider,
        new: &dyn KeyProvider,
        same_device: SameDevicePolicy,
    ) -> Result<()> {
        let ctx = KeyResolveContext {
            data_dir: &self.data_dir,
            same_device,
        };
        let old_secret = old.secret(&ctx)?;
        let new_secret = new.secret(&ctx)?;
        self.storage.change_passphrase(old_secret, new_secret).await
    }

    /// Öffnungs- und Recovery-Bericht des Stores (`B-700`, `D-183`): gekürzte WAL-Enden,
    /// Verlusthinweis und fehlgeschlagene Aufräumschritte. Unveränderlich nach `open`.
    ///
    /// Ein Produkt muss `recovered_with_loss`, `wal_tail_loss` und `wal_torn_tail_total`
    /// auswerten, sonst erfährt es nichts über verworfene Schreibreste.
    pub fn open_report(&self) -> &OpenReport {
        self.storage.open_report()
    }

    /// `true`, wenn der Store ab Genesis strikt mit Dokument-DEKs versiegelt ist
    /// (`INCOMPAT_SEALED_SINCE_GENESIS`, `D-229`).
    #[must_use]
    pub fn is_sealed_since_genesis(&self) -> bool {
        self.storage.is_sealed_since_genesis()
    }

    /// Eindeutige 16-Byte-Kennung dieses Stores aus dem `MANIFEST`.
    #[must_use]
    pub fn store_id(&self) -> [u8; 16] {
        self.storage.store_id()
    }

    /// `true`, wenn der Store `G2` (`crypto_erased`) belegen kann: aktive Schlüsselregistratur
    /// (`keys.hdr` v2) und ab Generation 1 versiegelt (`INCOMPAT_SEALED_SINCE_GENESIS`).
    #[must_use]
    pub fn supports_crypto_erased(&self) -> bool {
        self.storage.supports_crypto_erased()
    }

    /// Öffentlicher Ed25519-Prüfschlüssel dieses Stores für
    /// [`contextra_crypto::DeletionProofV4`].
    ///
    /// # Errors
    /// `CapabilityUnsupported` ohne Schlüsselregistratur (`keys.hdr` v2); `Closed`, `Storage`
    /// oder `Crypto` bei geschlossenem Store oder beschädigtem Schlüsselbestand.
    pub async fn proof_verifying_key(&self) -> Result<[u8; 32]> {
        self.storage.proof_verifying_key().await
    }

    /// Legt eine Collection an oder öffnet sie, falls sie schon existiert, und bindet
    /// den Embedding-Fingerprint (`D-48`, `D-97` Nr. 1).
    ///
    /// Die `CatalogColId` vergibt der Store-Aktor; die Engine liest sie nach dem Commit
    /// aus dem Katalog, statt sie selbst zu zählen. Mit `expected_dim == 0` entsteht eine
    /// Collection ohne Vektorsicht (reiner Volltext).
    ///
    /// # Errors
    ///
    /// - [`ContextraError::ModelMismatch`], wenn ein anderer Fingerprint oder eine andere
    ///   Dimension gebunden ist.
    /// - [`ContextraError::DurabilityOutcomeUnknown`], wenn der Store den Ausgang eines
    ///   Commits nicht kennt.
    /// - Store-Fehler beim Commit oder beim Lesen des Katalogs.
    pub async fn create_collection(
        &self,
        tenant: TenantId,
        name: CollectionName,
        expected_dim: u32,
        fingerprint: &[u8],
    ) -> Result<CollectionHandle> {
        // Eine bestehende Collection wird nie umgebunden (`PS-F07`): Dimension und
        // Fingerprint müssen der Bindung genau entsprechen.
        if let Some(col) = self.read_col_id(tenant, &name).await? {
            let bound = read_binding(&self.storage, tenant, col).await?;
            let matches = match &bound {
                Some((dim, fp)) => *dim == expected_dim && fp.as_ref() == fingerprint,
                None => expected_dim == 0,
            };
            if !matches {
                let (dim, fp_len) = bound.map_or((0, 0), |(d, f)| (d, f.len()));
                return Err(ContextraError::ModelMismatch(Box::new(
                    ModelMismatchDetail {
                        collection: name.as_str().to_string(),
                        stored: format!("dim={dim},len={fp_len}"),
                        offered: format!("dim={expected_dim},len={}", fingerprint.len()),
                    },
                )));
            }
        }
        // Ein einziger Commit: Katalogeintrag und Bindung landen im selben WAL-Frame
        // (`B-55`). Bei `expected_dim == 0` gibt es keine Bindung.
        let bind = expected_dim > 0;
        self.storage
            .submit_commit(CommitRequest::CreateCollection {
                tenant,
                name: name.clone(),
                expected_dim: bind.then_some(expected_dim),
                fingerprint_bytes: bind.then(|| fingerprint.to_vec()),
            })
            .await
            .into_result()?;
        let col = self.read_col_id(tenant, &name).await?.ok_or_else(|| {
            ContextraError::Internal("catalog entry missing after CreateCollection".into())
        })?;
        Ok(self.handle(tenant, col, name, expected_dim))
    }

    /// Liefert ein `CollectionHandle` für eine bereits angelegte Collection.
    ///
    /// Id und gebundene Dimension kommen bei jedem Aufruf aus dem Store-Katalog.
    ///
    /// # Errors
    ///
    /// - [`ContextraError::NotFound`], wenn die Collection nicht existiert.
    /// - [`ContextraError::Serialization`], wenn der Fingerprint-Eintrag nicht lesbar ist.
    /// - Store-Fehler beim Lesen.
    pub async fn collection(
        &self,
        tenant: TenantId,
        name: &CollectionName,
    ) -> Result<CollectionHandle> {
        let col = self.read_col_id(tenant, name).await?.ok_or_else(|| {
            ContextraError::NotFound(format!("collection not found: {}", name.as_str()).into())
        })?;
        let expected_dim = read_binding(&self.storage, tenant, col)
            .await?
            .map_or(0, |(dim, _)| dim);
        Ok(self.handle(tenant, col, name.clone(), expected_dim))
    }

    /// Listet die Collections eines Mandanten in Namensordnung aus dem Store-Katalog.
    ///
    /// # Errors
    ///
    /// Store-Fehler beim Lesen des Katalogs.
    pub async fn collections(&self, tenant: TenantId) -> Result<Vec<CollectionName>> {
        let prefix = format!("t:{}:cat:", tenant.as_u64());
        let pairs = self
            .storage
            .scan_prefix_tracked(TxId::new(0), prefix.as_bytes())
            .await?;
        Ok(pairs
            .iter()
            .filter_map(|(key, _)| decode_catalog_key(key))
            .filter(|(t, _)| *t == tenant)
            .map(|(_, name)| name)
            .collect())
    }

    /// Erzeugt ein `CollectionHandle` direkt über eine bekannte `(TenantId, CatalogColId)`.
    #[cfg(feature = "test-utils")]
    pub fn collection_by_id(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        name: CollectionName,
        expected_dim: u32,
    ) -> CollectionHandle {
        self.handle(tenant, col, name, expected_dim)
    }

    fn handle(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        name: CollectionName,
        expected_dim: u32,
    ) -> CollectionHandle {
        if self.applier.view(tenant, col).is_none() {
            // Legt nur die leere Sicht an; der Rückgabewert (die Sicht selbst) wird hier nicht gebraucht.
            self.applier
                .get_or_create_view(tenant, col, GenerationId(0));
        }
        self.bare_handle(tenant, col, name, expected_dim)
    }

    /// Handle ohne eigene Collection für Arbeiten über alle Collections hinweg.
    fn maintenance_handle(&self) -> Result<CollectionHandle> {
        let name = CollectionName::try_new("maintenance".to_string())?;
        Ok(self.bare_handle(TenantId::SYSTEM, CatalogColId(0), name, 0))
    }

    fn bare_handle(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        name: CollectionName,
        expected_dim: u32,
    ) -> CollectionHandle {
        CollectionHandle {
            tenant,
            col,
            name,
            expected_dim,
            storage: Arc::clone(&self.storage),
            applier: Arc::clone(&self.applier),
            erasure_gate: Arc::clone(&self.erasure_gate),
            erasure_config: self.erasure_config.clone(),
            install_key: Arc::clone(&self.install_key),
            doc_locks: Arc::clone(&self.doc_locks),
            erasure: Arc::clone(&self.erasure),
            text_rebuild: Arc::clone(&self.text_rebuild),
            search_slots: Arc::clone(&self.search_slots),
            hybrid_slots: Arc::clone(&self.hybrid_slots),
            #[cfg(test)]
            records_read: Arc::default(),
            #[cfg(test)]
            purge_jobs: Arc::default(),
        }
    }

    async fn read_col_id(
        &self,
        tenant: TenantId,
        name: &CollectionName,
    ) -> Result<Option<CatalogColId>> {
        let Some(value) = self
            .storage
            .get_tracked(TxId::new(0), &catalog_key(tenant, name.as_str()))
            .await?
        else {
            return Ok(None);
        };
        let raw = <[u8; 4]>::try_from(value.as_ref()).map_err(|_| {
            ContextraError::Serialization("catalog entry is not a 4-byte collection id".into())
        })?;
        Ok(Some(CatalogColId(u32::from_le_bytes(raw))))
    }

    /// Liefert den zugrundeliegenden `EngineApplier` (nur mit Feature `test-utils`).
    #[cfg(feature = "test-utils")]
    pub fn applier(&self) -> &Arc<EngineApplier> {
        &self.applier
    }

    /// Liefert den zugrundeliegenden `LsmStorage` (nur mit Feature `test-utils`).
    #[cfg(feature = "test-utils")]
    pub fn storage(&self) -> &Arc<LsmStorage> {
        &self.storage
    }

    /// Liefert das `ErasureGate` (nur mit Feature `test-utils`).
    #[cfg(feature = "test-utils")]
    pub fn erasure_gate(&self) -> &Arc<ErasureGate> {
        &self.erasure_gate
    }

    /// Aktueller Gesundheitszustand der Engine (u. a. Pending-Delete-Worker, `B-55d`).
    pub fn health(&self) -> EngineHealth {
        let mut health = self.health.snapshot();
        health.text_index_rebuilding = self.text_rebuild.pending() > 0;
        health.text_rebuild_failures = self.text_rebuild.failures();
        health.lost_vector_segments = self.storage.lost_vector_segments().len();
        health.open_erasures = self.storage.erasure_kernel().open_jobs().len();
        health.erasure_resume_failures = self.erasure.failures.load(Ordering::Relaxed);
        health.degraded |= health.text_index_rebuilding
            || health.text_rebuild_failures > 0
            || health.lost_vector_segments > 0;
        health
    }

    /// Rückstand der Löschkette: offene Aufträge, ihr Alter und noch gehaltene Dateien.
    ///
    /// # Errors
    /// Store-Fehler beim Lesen; `Closed` nach dem Schließen.
    pub async fn erasure_backlog(&self) -> Result<ErasureBacklog> {
        let mut backlog = self.maintenance_handle()?.erasure_backlog().await?;
        let col_intents = self.count_col_intents().await?;
        backlog.pending_documents = backlog.pending_documents.saturating_add(col_intents);
        Ok(backlog)
    }

    /// Setzt alle angenommenen Löschungen sofort fort und wartet auf das Ergebnis. Der
    /// Hintergrund-Worker tut dasselbe von selbst; der Aufruf ist für Betreiber, die nicht auf
    /// dessen nächsten Versuch warten wollen.
    ///
    /// # Errors
    /// Der erste Grund, aus dem ein Auftrag offen bleibt; die übrigen wurden dennoch versucht.
    pub async fn resume_erasures(&self) -> Result<ErasureBacklog> {
        self.resume_col_intents().await?;
        let handle = self.maintenance_handle()?;
        handle.resume_erasures().await?;
        self.erasure_backlog().await
    }

    /// Entfernt eine Collection dauerhaft und physisch aus Katalog, RAM-Sichten, WAL,
    /// SSTables, `CSG2`-Segmenten und (bei Dokument-DEKs) der Schlüsselregistratur (`AP6`).
    ///
    /// Nach dem atomaren `DropCollection`-Commit ist die Collection sofort unsichtbar;
    /// parallele `insert`/`upsert`-Aufrufe auf alten Handles scheitern deterministisch mit
    /// [`ContextraError::NotFound`]. Die `CatalogColId` wird im laufenden Prozess nie
    /// wiederverwendet (kein ABA).
    ///
    /// Die Standard-Collection `"default"` ist gegen einzelnes Löschen geschützt
    /// ([`PortEraseTarget::validate`]) und kann nur über [`Self::erase_tenant`] im Zuge
    /// eines vollständigen Mandanten-Offboardings entfernt werden.
    ///
    /// Alle innerhalb der Collection liegenden Ableitungen (`derived_from`) werden zusammen
    /// mit ihren Quellen vollständig entfernt. Bei Verwendung von
    /// [`DerivedPolicy::Keep`](crate::DerivedPolicy::Keep) ist zu beachten, dass behaltene
    /// Ableitungen Personenbezug tragen können und nur bei Anonymität oder eigener
    /// Rechtsgrundlage zulässig sind (`B-765`).
    ///
    /// # Errors
    /// - [`ContextraError::InvalidInput`], wenn `name` `"default"` ist.
    /// - [`ContextraError::NotFound`], wenn die Collection nicht existiert.
    /// - [`ContextraError::DurabilityOutcomeUnknown`], wenn ein Teilauftrag nach dauerhafter
    ///   Annahme offen bleibt (z. B. Dateihalter, Abbruch); der Auftrag wird beim Neustart
    ///   bzw. über [`Self::resume_erasures`] fortgesetzt und meldet niemals vorzeitig `Purged`.
    /// - [`ContextraError::Closed`] nach [`Self::close`].
    pub async fn drop_collection(
        &self,
        tenant: TenantId,
        name: &CollectionName,
        options: &EraseOptions,
    ) -> Result<EraseOutcome> {
        let result = self
            .drop_collection_inner(tenant, name, options, false)
            .await;
        if result.is_err() {
            self.erasure.wake.notify_one();
        }
        result
    }

    /// Entfernt einen gesamten Mandanten dauerhaft und physisch aus dem Store (`AP6`).
    ///
    /// Löscht zunächst alle Collections des Mandanten (einschließlich `"default"`) und führt
    /// abschließend einen mandantenweiten Löschauftrag (`KeyPattern::Prefix(b"t:{tenant}:")`)
    /// über denselben Journalautomaten aus. Andere Mandanten bleiben vollständig unberührt.
    ///
    /// # Errors
    /// - [`ContextraError::DurabilityOutcomeUnknown`], sobald ein Teilauftrag offen bleibt;
    ///   in diesem Fall wird niemals [`EraseStage::Purged`] gemeldet.
    /// - [`ContextraError::Closed`] nach [`Self::close`].
    pub async fn erase_tenant(
        &self,
        tenant: TenantId,
        options: &EraseOptions,
    ) -> Result<EraseOutcome> {
        if self.storage.is_closed() {
            return Err(ContextraError::Closed);
        }
        let mut affected_slots = 0usize;
        let mut exceptions: Vec<ErasureException> = Vec::new();
        let cols = self.collections(tenant).await?;
        let mut all_crypto_erased = self.storage.supports_crypto_erased() && !cols.is_empty();
        for col_name in cols {
            let outcome = match self
                .drop_collection_inner(tenant, &col_name, options, true)
                .await
            {
                Ok(outcome) => outcome,
                Err(e) => {
                    self.erasure.wake.notify_one();
                    return Err(e);
                }
            };
            affected_slots = affected_slots.saturating_add(outcome.affected_slots);
            all_crypto_erased &= outcome.crypto_erased;
            union_exceptions(&mut exceptions, &outcome.exceptions);
        }

        let target = PortEraseTarget::Tenant { tenant };
        target.validate().map_err(ContextraError::from)?;
        let patterns = vec![
            KeyPattern::Prefix(format!("t:{}:", tenant.as_u64()).into_bytes()),
            KeyPattern::Prefix(format!("erase-intent:{}:", tenant.as_u64()).into_bytes()),
            KeyPattern::Prefix(format!("erase-col-intent:{}:", tenant.as_u64()).into_bytes()),
        ];
        let docs = vec![DocScope::Tenant { tenant }];

        let (tail_exceptions, _tail_crypto, need_resume) = {
            let _run = self.erasure.run.lock().await;
            match self
                .purge_scope_jobs_locked(tenant, &target, patterns, docs, options, Vec::new())
                .await
            {
                Ok(res) => res,
                Err(e) => {
                    self.erasure.wake.notify_one();
                    return Err(e);
                }
            }
        };
        union_exceptions(&mut exceptions, &tail_exceptions);
        if need_resume {
            self.maintenance_handle()?.resume_erasures().await?;
        }
        Ok(EraseOutcome {
            stage: EraseStage::Purged,
            affected_slots,
            exceptions,
            exceptions_unknown: false,
            derived_kept: 0,
            crypto_erased: all_crypto_erased,
        })
    }

    /// Setzt persistente Collection-Löschabsichten (`erase-col-intent:{tenant}:{col}`) nach
    /// einem Absturz zwischen `DropCollection`-Commit und `accept_job` über denselben
    /// Journalautomaten bis `Completed` fort (`AP6`).
    ///
    /// Liefert die Anzahl der vollständig abgeschlossenen Collection-Löschabsichten.
    pub async fn resume_col_intents(&self) -> Result<usize> {
        if self.storage.is_closed() {
            return Err(ContextraError::Closed);
        }
        const PAGE_SIZE: usize = 256;
        let mut pending = Vec::new();
        let mut cursor: Option<Bytes> = None;
        loop {
            let (page, next) = self
                .storage
                .scan_prefix_bounded(COL_INTENT_PREFIX, PAGE_SIZE, cursor.as_deref())
                .await?;
            for (k, v) in page {
                pending.push((Bytes::copy_from_slice(&k), Bytes::copy_from_slice(&v)));
            }
            match next {
                Some(c) => cursor = Some(c),
                None => break,
            }
        }
        let mut finished = 0usize;
        for (intent_k, intent_v) in pending {
            let (tenant, col) = decode_col_intent_key(&intent_k)?;
            let (options, name) = decode_intent(&intent_v)?;
            let (doc_keys, _) = self
                .collect_collection_doc_keys_and_slots(tenant, col)
                .await?;
            let key_targets = self.build_key_targets(tenant, col, &doc_keys)?;
            let port_target = if name.as_str() == "default" {
                PortEraseTarget::Tenant { tenant }
            } else {
                PortEraseTarget::Collection {
                    tenant,
                    collection: name.as_str().to_string(),
                }
            };
            let need_resume = {
                let _run = self.erasure.run.lock().await;
                if self
                    .storage
                    .get_tracked(TxId::new(0), &intent_k)
                    .await?
                    .is_none()
                {
                    continue;
                }
                let patterns = collection_erase_patterns(tenant, col, &name, &intent_k);
                let docs = vec![DocScope::Collection {
                    tenant,
                    collection: name.as_str().to_string(),
                }];
                let (_, _, need_resume) = self
                    .purge_scope_jobs_locked(
                        tenant,
                        &port_target,
                        patterns,
                        docs,
                        &options,
                        key_targets,
                    )
                    .await?;
                need_resume
            };
            if need_resume {
                self.maintenance_handle()?.resume_erasures().await?;
            }
            finished = finished.saturating_add(1);
        }
        Ok(finished)
    }

    async fn drop_collection_inner(
        &self,
        tenant: TenantId,
        name: &CollectionName,
        options: &EraseOptions,
        allow_default: bool,
    ) -> Result<EraseOutcome> {
        if self.storage.is_closed() {
            return Err(ContextraError::Closed);
        }
        let port_target = if allow_default && name.as_str() == "default" {
            PortEraseTarget::Tenant { tenant }
        } else {
            PortEraseTarget::Collection {
                tenant,
                collection: name.as_str().to_string(),
            }
        };
        port_target.validate().map_err(ContextraError::from)?;

        let Some(col) = self.read_col_id(tenant, name).await? else {
            return Err(ContextraError::NotFound(
                format!("collection not found: {}", name.as_str()).into(),
            ));
        };

        let (doc_keys, affected_slots) = self
            .collect_collection_doc_keys_and_slots(tenant, col)
            .await?;
        let key_targets = self.build_key_targets(tenant, col, &doc_keys)?;

        let intent_k = col_intent_key(tenant, col);
        let intent_v = encode_intent(options, name)?;

        let (exceptions, crypto_erased, need_resume) = {
            let _run = self.erasure.run.lock().await;

            // Atomarer Drop im Aktor: entfernt Collection aus Katalog und RAM-Sichten
            // (sofort unsichtbar, paralleles `upsert` liefert `NotFound`, `next_col_ids`
            // bleibt unverändert) und persistiert `erase-col-intent:{t}:{col}` im selben
            // WAL-Frame für Crash-Recovery.
            let drop_seq = self
                .storage
                .submit_commit(CommitRequest::DropCollection {
                    tenant,
                    name: name.clone(),
                    intent_key: intent_k.clone(),
                    intent_value: intent_v,
                })
                .await
                .into_result()?;
            let mut rx = self.storage.watch_visible_seq();
            while rx.borrow_and_update().as_u64() < drop_seq.as_u64() {
                if rx.changed().await.is_err() {
                    break;
                }
            }

            // Prozesslokale Caches der entfernten Collection sofort freigeben.
            self.erasure.old_generations.lock().remove(&(tenant, col));
            self.erasure.lineage.lock().remove(&(tenant, col));
            self.erasure.deferred.lock().remove(&(tenant, col));
            self.erasure
                .retired_uris
                .lock()
                .retain(|(t, c, _), _| !(*t == tenant && *c == col));
            self.erasure
                .awaiting_scan
                .lock()
                .retain(|(t, c, _)| !(*t == tenant && *c == col));

            let patterns = collection_erase_patterns(tenant, col, name, &intent_k);
            let docs = vec![DocScope::Collection {
                tenant,
                collection: name.as_str().to_string(),
            }];
            self.purge_scope_jobs_locked(tenant, &port_target, patterns, docs, options, key_targets)
                .await?
        };
        if need_resume {
            self.maintenance_handle()?.resume_erasures().await?;
        }
        Ok(EraseOutcome {
            stage: EraseStage::Purged,
            affected_slots,
            exceptions,
            exceptions_unknown: false,
            derived_kept: 0,
            crypto_erased,
        })
    }

    async fn count_col_intents(&self) -> Result<usize> {
        const PAGE_SIZE: usize = 256;
        let mut count = 0usize;
        let mut cursor: Option<Bytes> = None;
        loop {
            let (page, next) = self
                .storage
                .scan_prefix_bounded(COL_INTENT_PREFIX, PAGE_SIZE, cursor.as_deref())
                .await?;
            count = count.saturating_add(page.len());
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(count),
            }
        }
    }

    async fn read_max_generation(&self, tenant: TenantId, col: CatalogColId) -> Result<u64> {
        let from_view = self.applier.view(tenant, col).map_or(0, |v| v.gen.as_u64());
        let key = format!("t:{}:c:{}:gen", tenant.as_u64(), col.as_u32());
        let from_kv = match self
            .storage
            .get_tracked(TxId::new(0), key.as_bytes())
            .await?
        {
            Some(raw) => raw.first_chunk::<8>().map_or(0, |b| u64::from_le_bytes(*b)),
            None => 0,
        };
        Ok(from_view.max(from_kv))
    }

    /// Sammelt seitenweise alle Dokumentschlüssel einer Collection (aus Manifesten und, falls
    /// Dokument-DEKs aktiv sind, auch aus Datensätzen aller Generationen für bereits retired
    /// Dokumente) sowie die Anzahl der gespeicherten Datensätze (`AP6`).
    async fn collect_collection_doc_keys_and_slots(
        &self,
        tenant: TenantId,
        col: CatalogColId,
    ) -> Result<(BTreeSet<DocKey>, usize)> {
        const PAGE_SIZE: usize = 256;
        let mut doc_keys = BTreeSet::new();
        let m_prefix = manifest_prefix(tenant, col);
        let mut cursor: Option<Bytes> = None;
        loop {
            let (page, next) = self
                .storage
                .scan_prefix_bounded(&m_prefix, PAGE_SIZE, cursor.as_deref())
                .await?;
            for (key, _) in page {
                if let Some((k_tenant, k_col, doc_key)) = decode_manifest_key(&key) {
                    if k_tenant == tenant && k_col == col {
                        doc_keys.insert(doc_key);
                    }
                }
            }
            match next {
                Some(c) => cursor = Some(c),
                None => break,
            }
        }

        let max_gen = self.read_max_generation(tenant, col).await?;
        let need_dek_keys = self.storage.uses_document_keys();
        let mut affected_slots = 0usize;
        for gen in 0..=max_gen {
            let r_prefix = record_prefix(tenant, col, GenerationId(gen));
            let mut r_cursor: Option<Bytes> = None;
            loop {
                let (page, next) = self
                    .storage
                    .scan_prefix_bounded(&r_prefix, PAGE_SIZE, r_cursor.as_deref())
                    .await?;
                affected_slots = affected_slots.saturating_add(page.len());
                if need_dek_keys && !page.is_empty() {
                    let values: Vec<Bytes> = page
                        .into_iter()
                        .map(|(_, v)| Bytes::copy_from_slice(&v))
                        .collect();
                    let decoded =
                        crate::sealed::decode_records(&self.storage, tenant, col, values).await?;
                    for rec in decoded {
                        match rec {
                            Ok(record) => {
                                doc_keys.insert(record.doc_key);
                            }
                            // Bereits widerrufener DEK (z. B. Crash-Recovery): kein erneuter
                            // Widerruf für dieses Dokument erforderlich.
                            Err(ContextraError::Crypto(_)) => {}
                            Err(e) => return Err(e),
                        }
                    }
                }
                match next {
                    Some(c) => r_cursor = Some(c),
                    None => break,
                }
            }
        }
        Ok((doc_keys, affected_slots))
    }

    fn build_key_targets(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_keys: &BTreeSet<DocKey>,
    ) -> Result<Vec<KeyRevocationTarget>> {
        if !self.storage.uses_document_keys() || doc_keys.is_empty() {
            return Ok(Vec::new());
        }
        let mut targets = Vec::with_capacity(doc_keys.len());
        for doc_key in doc_keys {
            let id_hash = self.storage.document_key_hash(tenant, col, doc_key)?;
            targets.push(KeyRevocationTarget {
                kind: KeyRevocationTarget::KIND_DOCUMENT,
                id_hash,
            });
        }
        targets.sort_unstable();
        targets.dedup();
        Ok(targets)
    }

    /// Führt eine Menge von Löschmustern und optionalen `KeyRevocationTarget`s unter gehaltener
    /// `erasure.run`-Sperre über den Journalautomaten aus. Teilt Muster über `split_patterns`
    /// (> 4.096 Regeln / 1 MiB) und Schlüsselziele in Blöcke <= 4.096 auf; der letzte
    /// Teilauftrag trägt den letzten Schlüsselblock sowie die Absichtsregel.
    ///
    /// Liefert `(exceptions, crypto_erased, need_resume_for_doc_receipts)`. Bei offenem
    /// Teilauftrag kehrt die Methode immer mit `Err(DurabilityOutcomeUnknown)` zurück
    /// (niemals `Purged`).
    async fn purge_scope_jobs_locked(
        &self,
        tenant: TenantId,
        port_target: &PortEraseTarget,
        patterns: Vec<KeyPattern>,
        docs: Vec<DocScope>,
        options: &EraseOptions,
        key_targets: Vec<KeyRevocationTarget>,
    ) -> Result<(Vec<ErasureException>, bool, bool)> {
        let first_pattern = patterns.first().cloned();
        let pattern_parts = kernel::split_patterns(patterns);
        let mut jobs: Vec<(Vec<KeyPattern>, Vec<KeyRevocationTarget>)> = Vec::new();
        let had_key_targets = !key_targets.is_empty();

        // Übersteigt die Zahl der DEKs `MAX_KEY_TARGETS_PER_JOB`, laufen vorbereitende
        // Schlüsselblöcke vorab (ohne Absichtsschlüssel), und der letzte Schlüsselblock hängt
        // am letzten regulären Teilauftrag.
        let mut key_chunks: Vec<Vec<KeyRevocationTarget>> = key_targets
            .chunks(MAX_KEY_TARGETS_PER_JOB)
            .map(|c| c.to_vec())
            .collect();
        let last_key_chunk = key_chunks.pop().unwrap_or_default();
        if let Some(prefix_pat) = first_pattern {
            for extra_keys in key_chunks {
                jobs.push((vec![prefix_pat.clone()], extra_keys));
            }
        }
        let total_pattern_parts = pattern_parts.len();
        for (idx, part) in pattern_parts.into_iter().enumerate() {
            let keys_for_part = if idx.saturating_add(1) == total_pattern_parts {
                last_key_chunk.clone()
            } else {
                Vec::new()
            };
            jobs.push((part, keys_for_part));
        }

        let mut exceptions = Vec::new();
        let mut all_keys_crypto_erased = self.storage.supports_crypto_erased() && had_key_targets;
        for (part_idx, (part_patterns, part_keys)) in jobs.into_iter().enumerate() {
            let pin = self.storage.pin_current();
            let seq_seed = pin.seq_no().saturating_add(part_idx as u64);
            drop(pin);
            let id = kernel::erasure_id(&self.install_key, tenant, seq_seed, &part_patterns)?;

            match accept_scope_job(
                &self.storage,
                id,
                port_target,
                &part_patterns,
                &docs,
                options,
                &part_keys,
            )
            .await
            {
                Err(ErasureError::Busy { .. }) => {
                    // Journal voll: offene Aufträge abarbeiten und einmal erneut annehmen.
                    for open in self.storage.erasure_kernel().open_jobs() {
                        kernel::drive_job(&self.storage, open.id, &self.erasure).await?;
                    }
                    if !self.has_unreceipted_doc_erasure().await {
                        self.storage
                            .forget_completed_erasures()
                            .await
                            .map_err(ContextraError::from)?;
                    }
                    accept_scope_job(
                        &self.storage,
                        id,
                        port_target,
                        &part_patterns,
                        &docs,
                        options,
                        &part_keys,
                    )
                    .await
                    .map_err(ContextraError::from)?;
                }
                other => other.map_err(ContextraError::from)?,
            }

            let more = kernel::drive_job(&self.storage, id, &self.erasure).await?;
            union_exceptions(&mut exceptions, &more);
            if !part_keys.is_empty() && self.storage.supports_crypto_erased() {
                let job_crypto = self
                    .storage
                    .completed_erasures()
                    .await
                    .iter()
                    .any(|done| done.id == id && done.guarantee.crypto_erased);
                all_keys_crypto_erased &= job_crypto;
            }
        }

        let need_resume = self.has_unreceipted_doc_erasure().await;
        if !need_resume {
            self.storage
                .forget_completed_erasures()
                .await
                .map_err(ContextraError::from)?;
        }
        Ok((exceptions, all_keys_crypto_erased, need_resume))
    }

    async fn has_unreceipted_doc_erasure(&self) -> bool {
        self.storage.completed_erasures().await.iter().any(|job| {
            job.scope
                .keys
                .rules()
                .iter()
                .any(|(p, _)| decode_manifest_key(p.bytes()).is_some())
        })
    }

    /// Wartet höchstens `timeout` auf Hintergrundarbeit (Textindex, Vektorindex, Löschung) und
    /// meldet die Reste (`B-750`). Schließt nichts; danach kann weitergearbeitet werden.
    ///
    /// Ein Zeitüberschreiten ist kein Fehler: Der Bericht nennt, was offen ist. Die Frist wird
    /// über die `Clock` des Stores gemessen. Flush und Compaction des Stores sind nicht erfasst.
    pub async fn quiesce(&self, timeout: Duration) -> Result<QuiesceReport> {
        if self.storage.is_closed() {
            return Err(ContextraError::Closed);
        }
        let clock = self.storage.clock();
        let start = clock.monotonic_nanos();
        loop {
            let mut report = QuiesceReport {
                text_rebuilds_pending: self.text_rebuild.pending(),
                vector_builds_pending: 0,
                open_erasure_jobs: 0,
            };
            for (tenant, col) in self.applier.view_ids() {
                if let Some(view) = self.applier.view(tenant, col) {
                    // Ein fälliger Aufbau startet sonst erst mit der nächsten Suche.
                    crate::apply::views::maybe_spawn_hnsw_build(&view);
                    if !view.state.read().vectors.is_idle() {
                        report.vector_builds_pending =
                            report.vector_builds_pending.saturating_add(1);
                    }
                }
            }
            // Ein beendeter Auftrag ohne Löschbeleg gilt noch als offen (`L-2`).
            let open = self.storage.erasure_kernel().open_jobs().len();
            report.open_erasure_jobs =
                open.saturating_add(self.storage.completed_erasures().await.len());
            let idle = report.is_quiescent();
            let elapsed = Duration::from_nanos(clock.monotonic_nanos().saturating_sub(start));
            if idle || elapsed >= timeout {
                return Ok(report);
            }
            tokio::time::sleep(QUIESCE_POLL).await;
        }
    }

    /// Schließt die Engine sauber (D-199: Hintergrundarbeiter zuerst, dann letzte `fdatasync`-Gruppe).
    pub async fn close(mut self) -> Result<()> {
        self.applier.cancel_all_hnsw_builds();
        self.resume_worker.shutdown().await;
        self.pending_worker.shutdown().await;
        // Erst den Nachzug abschließen: Der Flush beim Schließen schriebe sonst eine halbe
        // Textsicht in die Segmente, die das nächste Öffnen für vollständig hielte.
        for task in std::mem::take(&mut self.text_tasks) {
            if let Err(e) = task.await {
                tracing::error!(error = %e, "Text-Rebuild-Task gescheitert");
            }
        }
        self.storage.close().await
    }
}

/// Gebundene Dimension und Fingerprint aus `t:{tenant}:c:{col}:fp` (Wert: `dim` u32 LE,
/// dann Fingerprint). Fehlt der Eintrag, hat die Collection keine Vektorsicht.
pub(crate) async fn read_binding(
    storage: &LsmStorage,
    tenant: TenantId,
    col: CatalogColId,
) -> Result<Option<(u32, Bytes)>> {
    // Schlüsselformat gespiegelt aus `contextra_store::lsm::catalog_state::fingerprint_key`
    // (dort `pub(crate)`).
    let key = format!("t:{}:c:{}:fp", tenant.as_u64(), col.as_u32());
    let Some(value) = storage.get_tracked(TxId::new(0), key.as_bytes()).await? else {
        return Ok(None);
    };
    match value.get(..4).map(<[u8; 4]>::try_from) {
        Some(Ok(raw)) => Ok(Some((u32::from_le_bytes(raw), value.slice(4..)))),
        _ => Err(ContextraError::Serialization(
            "fingerprint entry too short".into(),
        )),
    }
}

fn col_intent_key(tenant: TenantId, col: CatalogColId) -> Bytes {
    Bytes::from(format!("erase-col-intent:{}:{}", tenant.as_u64(), col.as_u32()).into_bytes())
}

fn decode_col_intent_key(key: &[u8]) -> Result<(TenantId, CatalogColId)> {
    let bad =
        || ContextraError::Serialization("Collection-Löschabsichtsschlüssel nicht lesbar".into());
    let rest = key.strip_prefix(COL_INTENT_PREFIX).ok_or_else(bad)?;
    let text = std::str::from_utf8(rest).map_err(|_| bad())?;
    let (t_str, c_str) = text.split_once(':').ok_or_else(bad)?;
    let tenant = TenantId(t_str.parse::<u64>().map_err(|_| bad())?);
    let col = CatalogColId(c_str.parse::<u32>().map_err(|_| bad())?);
    Ok((tenant, col))
}

/// Schlüsselregeln eines Collection-Löschauftrags (`AP6`):
/// 1. Collection-Präfix `t:{tenant}:c:{col}:` (Datensätze, Vektoren, Manifeste, `:fp`, `:gen`,
///    Katalogzeilen `0x02`/`0x03`/`0x06`, `CSG2`-Segmente),
/// 2. etwaige offene Dokument-Löschabsichten `erase-intent:{tenant}:{col}:`,
/// 3. Katalog-Mapping `t:{tenant}:cat:{name}` (Klartextname),
/// 4. Collection-Löschabsicht `erase-col-intent:{tenant}:{col}` (zuletzt, damit sie bei
///    geteilten Plänen bis zum letzten Teilauftrag stehen bleibt).
fn collection_erase_patterns(
    tenant: TenantId,
    col: CatalogColId,
    name: &CollectionName,
    intent_key: &Bytes,
) -> Vec<KeyPattern> {
    vec![
        KeyPattern::Prefix(collection_prefix(tenant, col)),
        KeyPattern::Prefix(
            format!("erase-intent:{}:{}:", tenant.as_u64(), col.as_u32()).into_bytes(),
        ),
        KeyPattern::Exact(catalog_key(tenant, name.as_str()).to_vec()),
        KeyPattern::Exact(intent_key.to_vec()),
    ]
}

async fn accept_scope_job(
    storage: &LsmStorage,
    id: ErasureId,
    target: &PortEraseTarget,
    patterns: &[KeyPattern],
    docs: &[DocScope],
    options: &EraseOptions,
    key_targets: &[KeyRevocationTarget],
) -> std::result::Result<(), ErasureError> {
    let rules = patterns.iter().cloned().map(|p| (p, Verdict::In)).collect();
    let scope = ResolvedScope::new(
        id,
        target.kind(),
        target,
        KeyScope::new(rules)?,
        docs.to_vec(),
        0,
    );
    let req = EraseRequest {
        id,
        target: target.clone(),
        reason: options.reason,
        policy: options.policy.clone(),
    };
    storage
        .erasure_kernel()
        .accept_with_keys(&req, &scope, key_targets)
        .await?;
    Ok(())
}

#[cfg(test)]
thread_local! {
    /// Beim Öffnen gelesene Vektorschlüssel (`B-739`).
    static VECTOR_KEYS_LOADED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Füllt Manifeste und ACL-Bitmaps aller Sichten aus dem KV-Bestand (Gegenstück zu
/// `EngineApplier::restore`, das sie aus Segmenten nicht herstellt).
/// Gemeinsames Schlüsselpräfix einer Collection für Manifeste (`:dm:`) und Records (`:g:`).
///
/// Wegen `b'd' < b'g'` liefert ein einziger `BorrowingScan` über dieses Präfix zuerst alle
/// Dokument-Manifeste und danach alle Chunk-Datensätze (`F-01`, `B-43e`).
fn collection_prefix(tenant: TenantId, col: CatalogColId) -> Vec<u8> {
    format!("t:{}:c:{}:", tenant.as_u64(), col.as_u32()).into_bytes()
}

/// Liest Manifeste, Taint, Metadaten, Relationen und optional Text jeder Collection aus
/// **genau einem** `BorrowingScan` (`F-01`, `B-43e`, `Z-9`).
///
/// Bei `derived_rebuild_needed == true` werden die `MandatorySync`-Schichten (`VisTable`,
/// `MetadataIndex`, `RelationIndex`, ACL/Taint) synchron vor dem ersten Treffer aufgebaut
/// (bis dahin bleibt `security_index_ready == false` → fail-closed), während `TextView`
/// (`RankingAsync`) asynchron im Hintergrund nachgezogen wird.
///
/// Ohne diesen Schritt wäre nach einem sauberen `close` jedes Dokument unsichtbar,
/// weil der Store dann ohne WAL-Replay bis zum Segmentstand öffnet.
async fn reload_collections_single_scan(
    storage: &Arc<LsmStorage>,
    applier: &EngineApplier,
    derived_rebuild_needed: bool,
) -> Result<Vec<PendingText>> {
    let mut pending = Vec::new();
    for (tenant, col) in applier.view_ids() {
        let (_scans, pending_text) = reload_one_collection_single_scan(
            storage,
            applier,
            tenant,
            col,
            derived_rebuild_needed,
        )
        .await?;
        pending.extend(pending_text);
    }
    Ok(pending)
}

/// Ein lebendes Manifest verweist auf einen Slot, den die Sicht nie gesehen hat: Ein Cutover
/// wurde ohne die alten Manifeste wiedereingespielt (`B-758`).
fn view_lacks_slots(
    view: &CollectionView,
    visible: &roaring::RoaringBitmap,
    live: &roaring::RoaringBitmap,
) -> bool {
    let lacks = live
        .iter()
        .any(|slot| !visible.contains(slot) && !view.vis.is_retired(ChunkSlot(slot)));
    if lacks {
        tracing::warn!(
            tenant = view.tenant.0,
            collection = view.col.0,
            "Abgeleitete Sicht unvollständig, wird aus den Datensätzen neu aufgebaut"
        );
    }
    lacks
}

/// Sicht und Altstand der Texte, die im Hintergrund nachzuziehen sind.
type PendingText = (Arc<CollectionView>, Vec<(ChunkSlot, String)>);

/// Prüft, ob mindestens ein offener Löschauftrag im Erasure-Kernel `key` abdeckt (`B-734`).
fn has_open_erasure_job_for_key(open_jobs: &[JobView], key: &[u8]) -> bool {
    open_jobs.iter().any(|job| job.scope.keys.contains(key))
}

/// Führt genau einen `BorrowingScan` über `t:{tenant}:c:{col}:` aus und gibt
/// `(scan_count, optionaler asynchroner Text-Nachzug)` zurück.
async fn reload_one_collection_single_scan(
    storage: &LsmStorage,
    applier: &EngineApplier,
    tenant: TenantId,
    col: CatalogColId,
    derived_rebuild_needed: bool,
) -> Result<(usize, Option<PendingText>)> {
    let Some(view) = applier.view(tenant, col) else {
        return Ok((0, None));
    };
    if derived_rebuild_needed {
        view.set_security_index_ready(false);
    }

    // Beim Wiedereinspielen übergangene Inhalte: Ein Text aus Segmenten ist dann unvollständig.
    if view.state.read().content_pending {
        view.state.write().text = TextView::default();
    }
    let applied_seq = applier.applied_seq();
    let mut derived_rebuild_needed = derived_rebuild_needed;
    let mut skip_text_rebuild = view.state.read().text.is_restored_from_segments();
    // Die Manifeste sortieren vor den Datensätzen; danach steht fest, ob die Sicht vollständig ist.
    let mut checked = false;
    let vis_from_view = view
        .vis
        .visible_bitmap(applied_seq, view.next_slot.load(Ordering::Acquire));

    let mut manifests = Vec::new();
    let mut sealed_manifests: Vec<(contextra_types::DocKey, Vec<ChunkSlot>, Bytes)> = Vec::new();
    let mut kv_visible = roaring::RoaringBitmap::new();
    let mut content = ReloadContent::default();
    // Versiegelte Datensätze werden nach dem Scan gesammelt geöffnet: je Schlüsseldatei einmal.
    let mut sealed: Vec<(ChunkSlot, Bytes)> = Vec::new();

    // Genau ein BorrowingScan über die Manifeste (`:dm:`) und die Datensätze der aktuellen
    // Generation (`:g:{gen}:r:`). Vektoren (`:v:`) und abgelöste Generationen überspringt er
    // (`B-739`): Er bräuchte sie nicht und läse sie ganz ein.
    // `BorrowingScan::advance` filtert Tombstones und aktive `StoreGate`-Sperren live (`INV-DELETE-2`).
    // Die obere Grenze schließt die Vektoren der aktuellen Generation aus: `;` folgt auf `:`.
    let records = record_prefix(tenant, col, view.gen);
    let mut end = records.clone();
    if let Some(last) = end.last_mut() {
        *last = b';';
    }
    let mut cursor = storage
        .open_range_cursor(
            std::ops::Bound::Included(collection_prefix(tenant, col).as_slice()),
            std::ops::Bound::Excluded(end.as_slice()),
            applied_seq.as_u64(),
        )
        .await?;
    let scan_count = 1usize;

    let mut live_slots = roaring::RoaringBitmap::new();
    while let Some((key, value)) = cursor.advance()? {
        #[cfg(test)]
        if decode_vector_key(key).is_some() {
            VECTOR_KEYS_LOADED.with(|n| n.set(n.get() + 1));
        }
        if let Some((k_tenant, k_col, doc_key)) = decode_manifest_key(key) {
            if k_tenant != tenant || k_col != col {
                continue;
            }
            if crate::sealed::is_sealed_manifest(value) {
                let sm = SealedDocumentManifest::decode(value)?;
                let mut m_slots = Vec::new();
                if sm.gen == view.gen {
                    m_slots.clone_from(&sm.chunk_slots);
                    for &slot in &sm.chunk_slots {
                        live_slots.insert(slot.as_u32());
                    }
                }
                sealed_manifests.push((doc_key, m_slots, Bytes::copy_from_slice(value)));
            } else {
                if storage.is_sealed_since_genesis() {
                    return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
                }
                let manifest = DocumentManifest::decode(value)?;
                if manifest.gen == view.gen {
                    for &slot in &manifest.chunk_slots {
                        live_slots.insert(slot.as_u32());
                    }
                }
                manifests.push((doc_key, manifest));
            }
            continue;
        }
        if !checked {
            checked = true;
            if !derived_rebuild_needed && view_lacks_slots(&view, &vis_from_view, &live_slots) {
                derived_rebuild_needed = true;
                skip_text_rebuild = false;
            }
            if derived_rebuild_needed {
                kv_visible = live_slots
                    .iter()
                    .filter(|&slot| !view.vis.is_retired(ChunkSlot(slot)))
                    .collect();
            }
        }
        if !key.starts_with(&records) {
            // Manifeste sortieren vor allen Generationen; hier beginnt eine abgelöste.
            cursor.seek(&records)?;
            continue;
        }
        if let Some((_, _, _, slot)) = decode_record_key(key) {
            if crate::sealed::is_sealed(value) {
                sealed.push((slot, Bytes::copy_from_slice(value)));
                continue;
            }
            if storage.is_sealed_since_genesis() {
                return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
            }
            let record = ChunkRecord::decode(value)?;
            // Annahme [A]: Bei gekürzter WAL / fehlendem Derived-Cache stammt `visible`
            // aus den lebenden `:dm:`-Manifesten desselben Scans (`b'd' < b'g'`).
            let visible = if derived_rebuild_needed {
                kv_visible.contains(slot.as_u32())
            } else {
                vis_from_view.contains(slot.as_u32())
            };
            let text_mode = TextMode::of(skip_text_rebuild, derived_rebuild_needed);
            content.absorb(slot, record, visible, text_mode)?;
        }
    }
    drop(cursor);

    let open_jobs = storage.erasure_kernel().open_jobs();
    let mut skipped_revoked_manifests = 0usize;
    let mut skipped_revoked_records = 0usize;

    if !sealed_manifests.is_empty() {
        let mut meta = Vec::with_capacity(sealed_manifests.len());
        let mut to_decode = Vec::with_capacity(sealed_manifests.len());
        for (doc_key, m_slots, raw) in sealed_manifests {
            meta.push((doc_key.clone(), m_slots));
            to_decode.push((doc_key, raw));
        }
        let opened = crate::sealed::decode_manifests(storage, tenant, col, to_decode).await?;
        for ((doc_key, m_slots), manifest) in meta.into_iter().zip(opened) {
            match manifest {
                Ok(m) => manifests.push((doc_key, m)),
                Err(ContextraError::Crypto(_))
                    if has_open_erasure_job_for_key(
                        &open_jobs,
                        &manifest_key(tenant, col, &doc_key),
                    ) =>
                {
                    // Widerrufener DEK bei offenem Löschauftrag (`B-734`): Manifest und seine
                    // Slots aus den Live-Bitmaps entfernen, damit `resume_erasures()` die
                    // physische Bereinigung abschließen kann.
                    for slot in m_slots {
                        live_slots.remove(slot.as_u32());
                        kv_visible.remove(slot.as_u32());
                    }
                    skipped_revoked_manifests = skipped_revoked_manifests.saturating_add(1);
                    tracing::debug!(
                        tenant = tenant.0,
                        col = col.0,
                        "Versiegeltes Manifest mit widerrufenem DEK wegen offenem Löschauftrag beim Öffnen übersprungen"
                    );
                }
                Err(e) => return Err(e),
            }
        }
    }

    if !sealed.is_empty() {
        let (slots, values): (Vec<ChunkSlot>, Vec<Bytes>) = sealed.into_iter().unzip();
        let records = crate::sealed::decode_records(storage, tenant, col, values).await?;
        for (slot, record) in slots.into_iter().zip(records) {
            let visible = if derived_rebuild_needed {
                kv_visible.contains(slot.as_u32())
            } else {
                vis_from_view.contains(slot.as_u32())
            };
            match record {
                Ok(record) => {
                    let text_mode = TextMode::of(skip_text_rebuild, derived_rebuild_needed);
                    content.absorb(slot, record, visible, text_mode)?;
                }
                Err(err @ ContextraError::Crypto(_)) => {
                    let r_key = record_key(tenant, col, view.gen, slot);
                    let retired_or_erasing = !live_slots.contains(slot.as_u32())
                        || view.vis.is_retired(slot)
                        || has_open_erasure_job_for_key(&open_jobs, &r_key);
                    if retired_or_erasing {
                        // Widerrufener DEK eines bereits retired oder in Löschung befindlichen
                        // Datensatzes (`B-734`): kontrolliert überspringen, damit `Engine::open`
                        // nicht abbricht und `resume_erasures()` die physische Bereinigung
                        // abschließen kann.
                        skipped_revoked_records = skipped_revoked_records.saturating_add(1);
                        tracing::debug!(
                            tenant = tenant.0,
                            col = col.0,
                            gen = view.gen.0,
                            slot = slot.0,
                            "Versiegelten Datensatz mit widerrufenem DEK (retired/offener Löschauftrag) beim Öffnen übersprungen"
                        );
                    } else {
                        // Fail-closed: Aktives Dokument ohne offenen Löschauftrag darf fehlenden
                        // oder korrupten Schlüssel niemals stillschweigend verbergen.
                        return Err(err);
                    }
                }
                Err(e) => return Err(e),
            }
        }
    }

    if skipped_revoked_manifests > 0 || skipped_revoked_records > 0 {
        tracing::debug!(
            tenant = tenant.0,
            col = col.0,
            skipped_revoked_manifests,
            skipped_revoked_records,
            "Widerrufene Datensätze/Manifeste beim Öffnen für ausstehende Bereinigung übersprungen"
        );
    }

    // Kein Datensatz gelesen: trotzdem keine Lücke stillschweigend übernehmen.
    if !checked && !derived_rebuild_needed && view_lacks_slots(&view, &vis_from_view, &live_slots) {
        derived_rebuild_needed = true;
        skip_text_rebuild = false;
    }
    if !checked && derived_rebuild_needed {
        kv_visible = live_slots
            .iter()
            .filter(|&slot| !view.vis.is_retired(ChunkSlot(slot)))
            .collect();
    }

    let ReloadContent {
        tainted,
        metadata,
        relations,
        mut text,
        mut live_batch,
        async_text,
    } = content;

    if derived_rebuild_needed {
        // Was `restore` und Wiedereinspielen an Text geliefert haben, ist hier nicht belegt
        // vollständig: aus den Datensätzen neu aufbauen (`B-758`).
        if !skip_text_rebuild {
            view.state.write().text = TextView::default();
        }
        // Synchroner Nachzug der `VisTable` (`MandatorySync`) aus den lebenden Manifesten.
        for slot_u32 in kv_visible.iter() {
            let slot = contextra_types::ChunkSlot(slot_u32);
            view.observe_slot(slot);
            if !view.vis.visible(slot, applied_seq) {
                view.vis.record_insert(slot, applied_seq);
                view.total_slots.fetch_add(1, Ordering::AcqRel);
            }
        }
        applier.reload_manifests(tenant, col, manifests, tainted, None, (metadata, relations));
        let pending = if skip_text_rebuild || async_text.is_empty() {
            None
        } else {
            Some((view, async_text))
        };
        return Ok((scan_count, pending));
    }

    if !live_batch.is_empty() {
        flush_text_batch(&mut text, &mut live_batch)?;
    }
    applier.reload_manifests(
        tenant,
        col,
        manifests,
        tainted,
        Some(text),
        (metadata, relations),
    );
    Ok((scan_count, None))
}

/// Wohin der Text eines gelesenen Datensatzes geht.
#[derive(Clone, Copy)]
enum TextMode {
    /// Die Segmente tragen ihn schon.
    Skip,
    /// Vor dem ersten Treffer.
    Sync,
    /// Im Hintergrund (`RankingAsync`).
    Async,
}

impl TextMode {
    fn of(skip: bool, derived_rebuild: bool) -> Self {
        match (skip, derived_rebuild) {
            (true, _) => Self::Skip,
            (false, false) => Self::Sync,
            (false, true) => Self::Async,
        }
    }
}

/// Sekundärdaten, die das Öffnen aus den Datensätzen aufbaut.
#[derive(Default)]
struct ReloadContent {
    tainted: roaring::RoaringBitmap,
    metadata: MetadataIndex,
    relations: RelationIndex,
    text: TextView,
    live_batch: Vec<(ChunkSlot, String)>,
    async_text: Vec<(ChunkSlot, String)>,
}

impl ReloadContent {
    fn absorb(
        &mut self,
        slot: ChunkSlot,
        record: ChunkRecord,
        visible: bool,
        text_mode: TextMode,
    ) -> Result<()> {
        if record.flags.tainted {
            self.tainted.insert(slot.as_u32());
        }
        if !visible {
            return Ok(());
        }
        self.metadata.insert(slot, &record.metadata);
        self.relations.insert(slot, &record)?;
        match text_mode {
            TextMode::Skip => {}
            TextMode::Async => self.async_text.push((slot, record.text)),
            TextMode::Sync => {
                self.live_batch.push((slot, record.text));
                if self.live_batch.len() >= LOAD_TEXT_BATCH_SIZE {
                    flush_text_batch(&mut self.text, &mut self.live_batch)?;
                }
            }
        }
        Ok(())
    }
}

const LOAD_TEXT_BATCH_SIZE: usize = 256;
/// Vektorschlüssel je Lesestapel beim Öffnen; begrenzt die Vollpräzision im RAM.
const LOAD_VECTOR_BATCH_SIZE: usize = 512;

/// Lädt die Vektoren lebender Slots aus dem Store, die das WAL nicht eingespielt hat (`B-717`).
///
/// Ein Slot ohne Vektorschlüssel ist ein Chunk ohne Vektor: Der Store schreibt Datensatz und
/// Vektor im selben Commit, ein Lesefehler bricht das Öffnen ab.
async fn load_missing_vectors(storage: &LsmStorage, applier: &EngineApplier) -> Result<()> {
    for (tenant, col) in applier.view_ids() {
        let Some(view) = applier.view(tenant, col) else {
            continue;
        };
        let missing: Vec<(ChunkSlot, contextra_types::DocKey)> = {
            let st = view.state.read();
            st.manifests
                .iter()
                .filter(|(_, manifest)| manifest.gen == view.gen)
                .flat_map(|(doc_key, manifest)| {
                    manifest
                        .chunk_slots
                        .iter()
                        .copied()
                        .map(move |slot| (slot, doc_key.clone()))
                })
                .filter(|(slot, _)| {
                    !st.has_vector.contains(slot.as_u32()) && !view.vis.is_retired(*slot)
                })
                .collect()
        };
        if missing.is_empty() {
            continue;
        }
        let reader = storage.open_batch_reader(u64::MAX).await;
        for batch in missing.chunks(LOAD_VECTOR_BATCH_SIZE) {
            let keys: Vec<Bytes> = batch
                .iter()
                .map(|(slot, _)| vector_key(tenant, col, view.gen, *slot))
                .collect();
            let refs: Vec<&[u8]> = keys.iter().map(|key| key.as_ref()).collect();
            let found = reader.get_many(&refs)?;
            let mut present_slots = Vec::with_capacity(batch.len());
            let mut to_decode = Vec::with_capacity(batch.len());
            for ((slot, doc_key), raw) in batch.iter().zip(found) {
                if let Some(raw) = raw {
                    present_slots.push(*slot);
                    to_decode.push((doc_key.clone(), raw));
                }
            }
            if to_decode.is_empty() {
                continue;
            }
            let decoded = crate::sealed::decode_vectors(storage, tenant, col, to_decode).await?;
            let mut st = view.state.write();
            for (slot, vec_res) in present_slots.into_iter().zip(decoded) {
                let (_dim, values) = vec_res?;
                st.vectors.put(slot, &values).map_err(|e| {
                    ContextraError::Internal(format!("Vektor beim Öffnen abgelehnt: {e}").into())
                })?;
                st.has_vector.insert(slot.as_u32());
            }
            st.vectors.publish();
        }
        crate::apply::views::maybe_spawn_hnsw_build(&view);
    }
    Ok(())
}

fn flush_text_batch(
    text: &mut TextView,
    live: &mut Vec<(contextra_types::ChunkSlot, String)>,
) -> Result<()> {
    // Die Analyse ist der teure Teil und je Datensatz unabhängig; blockweise Verarbeitung
    // begrenzt den Spitzen-RAM (P5).
    let analyses = crate::compute_pool::par_map(live, |(slot, record_text)| {
        (*slot, analyze_text(record_text))
    });
    for (slot, analysis) in analyses {
        analysis
            .and_then(|a| text.insert_analysis(slot, &a))
            .map_err(|e| ContextraError::Internal(format!("Textindex: {e}").into()))?;
    }
    live.clear();
    Ok(())
}

#[cfg(test)]
mod pending_worker_tests {
    use super::*;

    #[test]
    fn worker_error_sets_degraded_and_increments_counter() {
        let health = EngineHealthState::default();

        run_pending_delete_loop(
            || {
                Err(contextra_types::ErasureError::InvalidTarget(
                    "simulierter Worker-Fehler",
                ))
            },
            &health,
        );

        let snap = health.snapshot();
        assert!(snap.degraded);
        assert_eq!(snap.pending_worker_failures, 1);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod clean_open_tests {
    use super::*;
    use crate::collection::SearchQuery;
    use crate::commit::{DocumentWrite, ExpectedVersion, IngestChunk};
    use contextra_store::record::{ManifestSource, MetadataScalar, RecordFlags};
    use contextra_types::{DocKey, FilterExpr};
    use std::collections::{BTreeMap, BTreeSet};

    fn doc_key(doc: &str) -> DocKey {
        DocKey::try_new(doc.as_bytes().to_vec()).unwrap()
    }

    /// Dokument mit genau einem Chunk ohne Vektor (Collection-Dimension 0).
    fn text_doc(col: &str, doc: &str, text: &str, tag: Option<&str>) -> DocumentWrite {
        let metadata = tag.map_or_else(BTreeMap::new, |t| {
            BTreeMap::from([("tag".to_string(), MetadataScalar::Str(t.to_string()))])
        });
        DocumentWrite {
            collection: CollectionName::try_new(col).unwrap(),
            doc_key: doc_key(doc),
            chunks: vec![IngestChunk {
                chunk_index: 0,
                section_id: "sec-0".to_string(),
                text: text.to_string(),
                vector: None,
                metadata,
                flags: RecordFlags::new(false, 0),
            }],
            source: ManifestSource {
                uri: format!("mem://{doc}"),
                mime: "text/plain".to_string(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            expected_version: ExpectedVersion::Any,
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 0,
        }
    }

    fn tag_eq(value: &str) -> FilterExpr {
        FilterExpr::Eq {
            field: "tag".to_string(),
            value: serde_json::json!(value),
        }
    }

    /// Während des Text-Nachzugs geschriebene Dokumente dürfen nicht verloren gehen und
    /// gelöschte nicht wiederkehren.
    #[tokio::test]
    async fn text_nachzug_behaelt_zwischenzeitliche_schreibvorgaenge() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::at_path(dir.path()))
            .await
            .unwrap();
        let tenant = TenantId(1);
        let col = engine
            .create_collection(tenant, CollectionName::try_new("race").unwrap(), 0, b"")
            .await
            .unwrap();
        col.upsert(text_doc("race", "alt", "apfel eins", None))
            .await
            .unwrap();
        col.upsert(text_doc("race", "weg", "apfel zwei", None))
            .await
            .unwrap();
        let view = engine.applier.view(tenant, col.col_id()).unwrap();
        // Zustand direkt nach einem Öffnen mit Neuaufbau: noch keine Textsicht.
        view.state.write().text = TextView::default();
        let (_, pending) = reload_one_collection_single_scan(
            &engine.storage,
            &engine.applier,
            tenant,
            col.col_id(),
            true,
        )
        .await
        .unwrap();

        col.upsert(text_doc("race", "neu", "apfel drei", None))
            .await
            .unwrap();
        col.delete(&doc_key("weg"), ExpectedVersion::Any)
            .await
            .unwrap();
        let (view, live_text) = pending.unwrap();
        merge_text_rebuild(&view, live_text).unwrap();

        let mut query = SearchQuery::new(tenant, 10);
        query.text = Some("apfel".to_string());
        let found: BTreeSet<DocKey> = col
            .search(query)
            .await
            .unwrap()
            .hits
            .into_iter()
            .map(|h| h.doc_key)
            .collect();
        assert_eq!(found, BTreeSet::from([doc_key("alt"), doc_key("neu")]));
        engine.close().await.unwrap();
    }

    #[tokio::test]
    async fn text_nachzug_ist_in_health_sichtbar_und_quiesce_meldet_ihn() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::at_path(dir.path()))
            .await
            .unwrap();
        let tenant = TenantId(1);
        let col = engine
            .create_collection(tenant, CollectionName::try_new("q").unwrap(), 0, b"")
            .await
            .unwrap();
        let view = engine.applier.view(tenant, col.col_id()).unwrap();
        let guard = view.state.read();
        let task = engine.text_rebuild.spawn(
            crate::compute_pool::default_pool(),
            Arc::clone(&view),
            vec![(ChunkSlot(99), "birne".into())],
        );
        let health = engine.health();
        assert!(
            health.text_index_rebuilding && health.degraded,
            "{health:?}"
        );
        drop(guard);
        task.await.unwrap();

        // Ein noch offener Nachzug steht im Bericht, die Frist ist kein Fehler.
        engine.text_rebuild.pending.send_modify(|n| *n += 1);
        let report = engine.quiesce(Duration::from_millis(20)).await.unwrap();
        assert_eq!(report.text_rebuilds_pending, 1);
        assert!(!report.is_quiescent());
        engine.text_rebuild.pending.send_modify(|n| *n -= 1);

        let report = engine.quiesce(Duration::from_secs(10)).await.unwrap();
        assert!(report.is_quiescent(), "{report:?}");
        assert!(!engine.health().degraded);
        engine.close().await.unwrap();
    }

    /// `B-720`: Ein belegtes `L2`-Permit verzögert den Nachzug, verwirft ihn aber nicht.
    #[tokio::test]
    async fn text_nachzug_wartet_auf_das_l2_permit() {
        use crate::compute_pool::ComputePoolConfig;

        // Eigener Pool, damit der Test keine anderen aushungert.
        let pool: &'static ComputePool = Box::leak(Box::new(
            ComputePool::new(ComputePoolConfig::micro()).unwrap(),
        ));
        let (release, gate) = std::sync::mpsc::channel::<()>();
        assert!(pool.try_spawn_background(move || gate.recv().unwrap()));

        let rebuild = Arc::new(TextRebuild::default());
        let view = Arc::new(CollectionView::new(
            TenantId(1),
            contextra_types::CatalogColId(1),
            contextra_types::GenerationId(0),
        ));
        let task = rebuild.spawn(
            Some(pool),
            Arc::clone(&view),
            vec![(ChunkSlot(1), "birne".into())],
        );
        assert_eq!(rebuild.pending(), 1);
        release.send(()).unwrap();
        task.await.unwrap();

        assert_eq!((rebuild.pending(), rebuild.failures()), (0, 0));
        assert_eq!(view.state.read().text.freeze(|_| true).1.len(), 1);
    }

    #[tokio::test]
    async fn security_index_rebuilding_fails_closed() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::at_path(dir.path()))
            .await
            .unwrap();
        let tenant = TenantId(1);
        let col = engine
            .create_collection(tenant, CollectionName::try_new("f01").unwrap(), 0, b"")
            .await
            .unwrap();

        col.upsert(text_doc("f01", "doc-1", "sicherer inhalt", None))
            .await
            .unwrap();

        let view = engine.applier.view(tenant, col.col_id()).unwrap();
        view.set_security_index_ready(false);

        let mut q = SearchQuery::new(tenant, 5);
        q.text = Some("sicherer".to_string());
        let resp = col.search(q).await.unwrap();
        assert!(resp.hits.is_empty(), "fail-closed muss hits=[] liefern");
        assert!(resp.degraded);
        assert!(resp.security_index_rebuilding);

        view.set_security_index_ready(true);
        let mut q2 = SearchQuery::new(tenant, 5);
        q2.text = Some("sicherer".to_string());
        let resp2 = col.search(q2).await.unwrap();
        assert!(!resp2.security_index_rebuilding);
        assert_eq!(resp2.hits.len(), 1);

        engine.close().await.unwrap();
    }

    /// `B-739`: Das Öffnen liest weder Vektoren noch endet es vor dem letzten Datensatz.
    #[tokio::test]
    async fn oeffnen_liest_keinen_vektorschluessel() {
        let dir = tempfile::tempdir().unwrap();
        let tenant = TenantId(1);
        let name = CollectionName::try_new("v").unwrap();
        let engine = Engine::open(EngineConfig::at_path(dir.path()))
            .await
            .unwrap();
        let col = engine
            .create_collection(tenant, name.clone(), 2, b"fp")
            .await
            .unwrap();
        for doc in ["a", "b", "c"] {
            let mut write = text_doc("v", doc, "birne", None);
            write.embedding_fingerprint = b"fp".to_vec();
            write.chunks[0].vector = Some(vec![1.0, 0.0]);
            col.insert(write).await.unwrap();
        }
        drop(col);
        engine.close().await.unwrap();

        VECTOR_KEYS_LOADED.with(|n| n.set(0));
        let engine = Engine::open(EngineConfig::at_path(dir.path()))
            .await
            .unwrap();
        assert_eq!(VECTOR_KEYS_LOADED.with(std::cell::Cell::get), 0);
        engine.text_rebuild.wait().await;
        let col = engine.collection(tenant, &name).await.unwrap();
        let mut q = SearchQuery::new(tenant, 5);
        q.text = Some("birne".to_string());
        assert_eq!(col.search(q).await.unwrap().hits.len(), 3);
        drop(col);
        engine.close().await.unwrap();
    }

    #[tokio::test]
    async fn single_scan_rebuilds_mandatory_sync_and_excludes_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let engine = Engine::open(EngineConfig::at_path(dir.path()))
            .await
            .unwrap();
        let tenant = TenantId(1);
        let col = engine
            .create_collection(tenant, CollectionName::try_new("f01b").unwrap(), 0, b"")
            .await
            .unwrap();

        col.upsert(text_doc(
            "f01b",
            "live-doc",
            "sichtbarer eintrag",
            Some("aktiv"),
        ))
        .await
        .unwrap();
        col.upsert(text_doc(
            "f01b",
            "del-doc",
            "geloeschter eintrag",
            Some("geloescht"),
        ))
        .await
        .unwrap();

        // Logisch löschen (`Retired`).
        col.delete(&doc_key("del-doc"), ExpectedVersion::Any)
            .await
            .unwrap();

        let (scans, pending_text) = reload_one_collection_single_scan(
            &engine.storage,
            &engine.applier,
            tenant,
            col.col_id(),
            true,
        )
        .await
        .unwrap();

        assert_eq!(scans, 1, "genau ein BorrowingScan erwartet");
        assert!(
            pending_text.is_some(),
            "RankingAsync-Text bleibt für den asynchronen Nachzug"
        );

        let view = engine.applier.view(tenant, col.col_id()).unwrap();
        assert!(view.is_security_index_ready());

        let allowed = {
            let st = view.state.read();
            let all = view.vis.visible_bitmap(
                engine.applier.applied_seq(),
                view.next_slot.load(Ordering::Acquire),
            );
            let live_match = st.metadata.eval(&tag_eq("aktiv"), &all, &|| false).unwrap();
            let del_match = st
                .metadata
                .eval(&tag_eq("geloescht"), &all, &|| false)
                .unwrap();
            (live_match.len(), del_match.len(), st.manifests.len())
        };
        assert_eq!(
            allowed.0, 1,
            "lebender Datensatz im MandatorySync-MetadataIndex"
        );
        assert_eq!(
            allowed.1, 0,
            "gelöschter Datensatz darf nicht im MandatorySync-MetadataIndex auftauchen"
        );
        assert_eq!(allowed.2, 1, "nur das lebende Manifest geladen");

        engine.close().await.unwrap();
    }
}
