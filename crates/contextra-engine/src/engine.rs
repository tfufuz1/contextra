//! # Modul: engine
//!
//! **Zweck:** `Engine::open` / `Engine::close` — Komposition von `LsmStorage`,
//! `EngineApplier`, `ErasureGate` und `CollectionHandle` (`SPEC §4`, `AP-4`).

use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;

use contextra_crypto::{InstallKey, KeyManager, KeyProvider, KeyResolveContext, SameDevicePolicy};
use contextra_ports::CommitRequest;
use contextra_store::record::{
    catalog_key, decode_catalog_key, decode_manifest_key, decode_record_key, manifest_prefix,
    record_prefix, ChunkRecord, DocumentManifest,
};
use contextra_store::{LsmConfig, LsmStorage, OpenReport};
use contextra_types::{
    CatalogColId, CollectionName, ContextraError, GenerationId, ModelMismatchDetail, Result,
    TenantId, TxId,
};

use crate::apply::metadata::MetadataIndex;
use crate::apply::views::{analyze_text, TextView};
use crate::apply::EngineApplier;
use crate::collection::CollectionHandle;
use crate::collection::DocLocks;
use crate::erasure::{ErasureConfig, ErasureGate};
use crate::relations::index::RelationIndex;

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
    /// `true`, sobald ein Hintergrundarbeiter unerwartet mit Fehler endete.
    pub degraded: bool,
    /// Anzahl fehlgeschlagener oder erzwungen abgebrochener Läufe des Pending-Delete-Workers.
    pub pending_worker_failures: u64,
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
        }
    }
}

/// Intervall, in dem beim Herunterfahren erneut `notify_one` gesendet wird, damit ein
/// verlorenes Permit in `retry_until_drained` den Stopp nicht verzögert (`B-55d`).
const PENDING_WORKER_STOP_POLL: Duration = Duration::from_millis(25);
/// Maximale Warte-Schritte beim Herunterfahren (`200 * 25 ms = 5 s`).
const PENDING_WORKER_STOP_MAX_TICKS: u32 = 200;

/// Lebenszyklus-Handle für den Hintergrundarbeiter von `LsmStorage::run_pending_delete_worker`.
struct PendingDeleteWorker {
    stop_flag: Arc<AtomicBool>,
    stop_notify: Arc<tokio::sync::Notify>,
    health: Arc<EngineHealthState>,
    handle: Option<tokio::task::JoinHandle<()>>,
}

impl PendingDeleteWorker {
    fn start(storage: Arc<LsmStorage>, health: Arc<EngineHealthState>) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let stop_notify = Arc::new(tokio::sync::Notify::new());
        let task_stop_flag = Arc::clone(&stop_flag);
        let task_stop_notify = Arc::clone(&stop_notify);
        let task_health = Arc::clone(&health);
        let handle = tokio::spawn(async move {
            run_pending_delete_loop(
                move || async move { storage.run_pending_delete_worker(task_stop_notify).await },
                task_stop_flag,
                task_health,
            )
            .await;
        });
        Self {
            stop_flag,
            stop_notify,
            health,
            handle: Some(handle),
        }
    }

    /// Stoppt den Worker kooperativ und joint das Handle mit fester Frist (`D-199`).
    async fn shutdown(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        self.stop_notify.notify_waiters();
        let Some(mut handle) = self.handle.take() else {
            return;
        };
        let mut ticks = 0u32;
        loop {
            tokio::select! {
                res = &mut handle => {
                    if let Err(err) = res {
                        tracing::error!(error = %err, "pending-delete worker task panicked or aborted");
                        self.health.record_pending_worker_failure();
                    }
                    return;
                }
                () = tokio::time::sleep(PENDING_WORKER_STOP_POLL) => {
                    ticks = ticks.saturating_add(1);
                    if ticks >= PENDING_WORKER_STOP_MAX_TICKS {
                        tracing::error!("pending-delete worker stop timed out; aborting task");
                        handle.abort();
                        self.health.record_pending_worker_failure();
                        if let Err(err) = handle.await {
                            if !err.is_cancelled() {
                                tracing::error!(error = %err, "pending-delete worker failed during abort join");
                            }
                        }
                        return;
                    }
                    // Zweites Permit senden, falls ein vorheriges in `retry_until_drained`
                    // konsumiert wurde, bevor die äußere `select!`-Schleife erreicht war.
                    self.stop_notify.notify_one();
                }
            }
        }
    }
}

impl Drop for PendingDeleteWorker {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        self.stop_notify.notify_waiters();
        if let Some(handle) = self.handle.take() {
            handle.abort();
        }
    }
}

async fn run_pending_delete_loop<F, Fut>(
    run: F,
    stop_flag: Arc<AtomicBool>,
    health: Arc<EngineHealthState>,
) where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = std::result::Result<(), contextra_types::ErasureError>>,
{
    if stop_flag.load(Ordering::Acquire) {
        return;
    }
    if let Err(err) = run().await {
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
    search_slots: Arc<tokio::sync::Semaphore>,
    health: Arc<EngineHealthState>,
    pending_worker: PendingDeleteWorker,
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
        let vfs = contextra_store::io_seam::RealFs;
        let install_key = InstallKey::load_or_create(&vfs, &dir).map_err(|e| {
            ContextraError::Internal(format!("install key load failed: {e}").into())
        })?;
        let install_key = Arc::new(install_key);

        let storage = Arc::new(storage);
        reload_manifests(&storage, &applier).await?;
        let erasure_gate = Arc::new(ErasureGate::new());
        let search_limit = config.max_concurrent_searches.map_or_else(
            || std::thread::available_parallelism().map_or(1, NonZeroUsize::get),
            NonZeroUsize::get,
        );

        let health = Arc::new(EngineHealthState::default());
        let pending_worker = PendingDeleteWorker::start(Arc::clone(&storage), Arc::clone(&health));

        Ok(Self {
            data_dir: dir,
            storage,
            applier,
            erasure_gate,
            erasure_config: config.erasure,
            install_key,
            doc_locks: Arc::new(DocLocks::new()),
            search_slots: Arc::new(tokio::sync::Semaphore::new(search_limit)),
            health,
            pending_worker,
        })
    }

    /// Wechselt die Verschlüsselungspassphrase über `old` und `new` (`B-49b`, `D-191`).
    ///
    /// Verpackt nur den DEK in `keys.hdr` neu; Nutzdaten bleiben unberührt.
    /// Argon2id und atomares Schreiben laufen auf dem Blocking-Pool.
    ///
    /// # Errors
    /// Fehler der Schlüsselanbieter oder von [`KeyManager::change_passphrase`].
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
        let data_dir = self.data_dir.clone();
        tokio::task::spawn_blocking(move || {
            let vfs = contextra_store::io_seam::RealFs;
            KeyManager::change_passphrase(&vfs, &data_dir, &old_secret, new_secret)
                .map_err(ContextraError::from)
        })
        .await
        .map_err(|e| ContextraError::Internal(format!("change_passphrase task join: {e}").into()))?
    }

    /// Öffnungs- und Recovery-Bericht des Stores (`B-700`, `D-183`): gekürzte WAL-Enden,
    /// Verlusthinweis und fehlgeschlagene Aufräumschritte. Unveränderlich nach `open`.
    ///
    /// Ein Produkt muss `recovered_with_loss`, `wal_tail_loss` und `wal_torn_tail_total`
    /// auswerten, sonst erfährt es nichts über verworfene Schreibreste.
    pub fn open_report(&self) -> &OpenReport {
        self.storage.open_report()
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
            search_slots: Arc::clone(&self.search_slots),
            #[cfg(test)]
            records_read: Arc::default(),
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
        self.health.snapshot()
    }

    /// Schließt die Engine sauber (D-199: Hintergrundarbeiter zuerst, dann letzte `fdatasync`-Gruppe).
    pub async fn close(mut self) -> Result<()> {
        self.applier.cancel_all_hnsw_builds();
        self.pending_worker.shutdown().await;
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

/// Füllt Manifeste und ACL-Bitmaps aller Sichten aus dem KV-Bestand (Gegenstück zu
/// `EngineApplier::restore`, das sie aus Segmenten nicht herstellt).
///
/// Ohne diesen Schritt wäre nach einem sauberen `close` jedes Dokument unsichtbar,
/// weil der Store dann ohne WAL-Replay bis zum Segmentstand öffnet.
async fn reload_manifests(storage: &LsmStorage, applier: &EngineApplier) -> Result<()> {
    for (tenant, col) in applier.view_ids() {
        let pairs = storage
            .scan_prefix_tracked(TxId::new(0), &manifest_prefix(tenant, col))
            .await?;
        let mut manifests = Vec::with_capacity(pairs.len());
        for (key, value) in &pairs {
            let Some((_, _, doc_key)) = decode_manifest_key(key) else {
                return Err(ContextraError::Serialization(
                    "unreadable document manifest key".into(),
                ));
            };
            manifests.push((doc_key, DocumentManifest::decode(value)?));
        }
        let (tainted, text, metadata, relations) =
            load_records(storage, applier, tenant, col).await?;
        applier.reload_manifests(tenant, col, manifests, tainted, text, (metadata, relations));
    }
    Ok(())
}

/// Liest alle Datensätze der aktuellen Generation: Taint-Markierung (EN-3) und Textsicht.
///
/// `restore` stellt beides nicht her. Ohne Taint griffe der Filter nach einem Neustart erst in
/// der Hydration, also nach Top-k (`I-ENG-4`). Die Textsicht entsteht hier aus den Chunk-Texten
/// der sichtbaren Slots neu, damit nach einem Analyzer-Wechsel keine alten Terme bleiben.
/// Ein Präfix-Scan je Collection; Kosten O(Datensätze) einmal beim Öffnen.
async fn load_records(
    storage: &LsmStorage,
    applier: &EngineApplier,
    tenant: TenantId,
    col: CatalogColId,
) -> Result<(
    roaring::RoaringBitmap,
    TextView,
    MetadataIndex,
    RelationIndex,
)> {
    let mut relations = RelationIndex::default();
    let mut tainted = roaring::RoaringBitmap::new();
    let mut text = TextView::default();
    let mut metadata = MetadataIndex::default();
    let Some(view) = applier.view(tenant, col) else {
        return Ok((tainted, text, metadata, relations));
    };
    let skip_text_rebuild = view.state.read().text.is_restored_from_segments();
    let visible = view.vis.visible_bitmap(
        applier.applied_seq(),
        view.next_slot.load(Ordering::Acquire),
    );
    let mut cursor = storage
        .open_prefix_cursor(
            &record_prefix(tenant, col, view.gen),
            applier.applied_seq().as_u64(),
        )
        .await?;
    let mut live: Vec<(contextra_types::ChunkSlot, String)> = if skip_text_rebuild {
        Vec::new()
    } else {
        Vec::with_capacity(LOAD_TEXT_BATCH_SIZE)
    };
    while let Some((key, value)) = cursor.advance()? {
        let Some((_, _, _, slot)) = decode_record_key(key) else {
            return Err(ContextraError::Serialization(
                "unreadable chunk record key".into(),
            ));
        };
        let record = ChunkRecord::decode(value)?;
        if record.flags.tainted {
            tainted.insert(slot.as_u32());
        }
        if visible.contains(slot.as_u32()) {
            metadata.insert(slot, &record.metadata);
            relations.insert(slot, &record)?;
            if !skip_text_rebuild {
                live.push((slot, record.text));
                if live.len() >= LOAD_TEXT_BATCH_SIZE {
                    flush_text_batch(&mut text, &mut live)?;
                }
            }
        }
    }
    if !live.is_empty() {
        flush_text_batch(&mut text, &mut live)?;
    }
    Ok((tainted, text, metadata, relations))
}

const LOAD_TEXT_BATCH_SIZE: usize = 256;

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

    #[tokio::test]
    async fn worker_error_sets_degraded_and_increments_counter() {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let health = Arc::new(EngineHealthState::default());

        run_pending_delete_loop(
            || async {
                Err(contextra_types::ErasureError::InvalidTarget(
                    "simulierter Worker-Fehler",
                ))
            },
            stop_flag,
            Arc::clone(&health),
        )
        .await;

        let snap = health.snapshot();
        assert!(snap.degraded);
        assert_eq!(snap.pending_worker_failures, 1);
    }

    #[tokio::test]
    async fn worker_does_not_start_when_stop_already_set() {
        let stop_flag = Arc::new(AtomicBool::new(true));
        let health = Arc::new(EngineHealthState::default());
        let called = Arc::new(AtomicBool::new(false));
        let called_clone = Arc::clone(&called);

        run_pending_delete_loop(
            || async move {
                called_clone.store(true, Ordering::Release);
                Ok(())
            },
            stop_flag,
            Arc::clone(&health),
        )
        .await;

        assert!(!called.load(Ordering::Acquire));
        assert!(!health.snapshot().degraded);
    }
}
