//! # Crash-Recovery des LSM-Trees (`MFW5` + `MANIFEST V5`, `D-81`, `D-90`, `D-92`, `D-96`)
//!
//! Prüft zuerst Dateisystemklasse (`SPEC §9.3`) und Store-Format rein lesend (`D-92`),
//! lädt gültige SSTables, spielt ausstehende `MFW5`-Segmente streaming mit 1-MiB-Puffer
//! über `CommitApplier` ein (`I-9`..`I-12`, `T-APPLY-1`, `T-APPLY-2`) und startet den
//! WAL-Writer-Aktor sowie Applier-Task.

use super::actor::{apply_batch_to_memtable, ActorInit, Mfw5PipelineHandle};
use super::*;
use crate::budget::BudgetLedger;
use crate::compaction::{CompactionEngine, MergeOperator};
use crate::io_seam::RewriteTarget;
use crate::manifest::{ManifestAccess, ManifestEdit, StoreOpenKind, WalPosition};
use crate::memtable::MemTable;
use crate::sstable::{create_block_cache_with_shards, SstableReader};
use crate::time_index::TimeIndex;
use crate::txn::{SnapshotRegistry, TxBuffer};
use crate::wal::mfw5::{
    discard_unstarted_segment, list_mfw5_segments, unsealed_segment, unstarted_segment,
    Mfw5ReplayReport, Mfw5SegmentReader, OpenReport, SegmentFacts,
};
use contextra_ports::gate::ReadGate;
use contextra_ports::{
    CommitApplier, NoopCommitApplier, ResourceBudget, ResourceTracker, Vfs, WalOp,
};
use contextra_sys::{classify_filesystem, SysFsClass};
use contextra_types::{CommitSeq, ContextraError, FsClass, ProfileId, Result, TOMBSTONE_BIT};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

pub(crate) use crate::util::next_temp_file_counter;

fn map_fs_class(sys: SysFsClass) -> FsClass {
    match sys {
        SysFsClass::Local => FsClass::Local,
        SysFsClass::Tmpfs => FsClass::Tmpfs,
        SysFsClass::CowWithHint => FsClass::CowWithHint,
        SysFsClass::Network => FsClass::Network,
        SysFsClass::Fuse => FsClass::Fuse,
        SysFsClass::CloudSync => FsClass::CloudSync,
        SysFsClass::FatExfat => FsClass::FatExfat,
        SysFsClass::Unknown => FsClass::Unknown,
        SysFsClass::OverlayFs => FsClass::OverlayFs,
        SysFsClass::VirtioFs => FsClass::VirtioFs,
    }
}

/// Zählt einen fehlgeschlagenen Aufräumschritt beim Öffnen und meldet ihn (`B-41a`, `D-182`).
///
/// Das Öffnen bricht deshalb nicht ab: Die Datei bleibt liegen und wird beim nächsten Öffnen
/// erneut versucht. Der Zähler landet in `OpenReport::cleanup_failed_total`.
fn note_cleanup_failure(counter: &mut u64, path: &std::path::Path, err: &ContextraError) {
    *counter = counter.saturating_add(1);
    let fehlerklasse = match err {
        ContextraError::Io(_) => "io",
        ContextraError::NotFound(_) => "nicht_gefunden",
        _ => "storage",
    };
    tracing::warn!(
        pfad = ?path,
        fehlerklasse,
        "Open-Aufräumen: Datei nicht entfernt (cleanup_failed_total): {err}"
    );
}

/// Entfernt WAL-Segmente mit `id < min_replay_seg_id` und nimmt sie aus `segments` heraus.
///
/// Nur über `pending-delete.list` (`D-222` Nr. 4). Ein Fehler verhindert das Öffnen nicht: Er
/// zählt in `cleanup_failed_total`, und solange ein Segment liegt, versiegelt kein Löschauftrag
/// (`erasure::inventory`). Liefert die Zahl der entfernten Dateien.
async fn remove_stale_wal_segments(
    pending: &crate::erasure::pending::PendingDelete,
    segments: &mut Vec<(u32, std::path::PathBuf)>,
    min_replay_seg_id: u32,
    cleanup_failed_total: &mut u64,
) -> u64 {
    let (stale, keep): (Vec<_>, Vec<_>) = std::mem::take(segments)
        .into_iter()
        .partition(|(id, _)| *id < min_replay_seg_id);
    *segments = keep;
    let paths: Vec<_> = stale.into_iter().map(|(_, path)| path).collect();
    match pending.remove_after_commit(&paths).await {
        Ok(removed) => u64::from(removed),
        Err(err) => {
            *cleanup_failed_total = cleanup_failed_total.saturating_add(1);
            tracing::warn!("Open-Inventur: WAL-Segmente nicht entfernt: {err}");
            0
        }
    }
}

/// Übernimmt den Befund am Ende eines WAL-Segments in den Öffnungsbericht.
fn note_wal_tail(open_report: &mut OpenReport, rep: Mfw5ReplayReport) {
    open_report.decode_elapsed_ns = open_report
        .decode_elapsed_ns
        .saturating_add(rep.decode_elapsed_ns);
    open_report.wal_torn_tail_total = open_report
        .wal_torn_tail_total
        .saturating_add(rep.wal_torn_tail_total);
    open_report.recovered_with_loss |= rep.recovered_with_loss;
    if rep.wal_tail_loss.is_some() {
        open_report.wal_tail_loss = rep.wal_tail_loss;
    }
}

/// Macht das letzte beschriebene WAL-Segment dauerhaft, bevor der Replay daraus SSTables
/// schreibt oder der Writer neue Frames anhängt (`INV-RECOVER-1`).
///
/// Ältere Segmente sind es schon: Der Writer wechselt erst nach erfolgreichem `fsync`.
/// Fehlt der Platz für die Kopie, wird an Ort und Stelle neu geschrieben, damit ein volles
/// Dateisystem das Öffnen und damit das Löschen nicht verhindert.
async fn harden_last_segment(
    open_reader: impl Fn() -> Result<Mfw5SegmentReader>,
    open_report: &mut OpenReport,
) -> Result<()> {
    let reader = open_reader()?;
    let tmp = crate::io_seam::temp_path_for(reader.path());
    let first = rewrite_segment(reader, RewriteTarget::NewFile(tmp), open_report).await;
    match first {
        Err(error) if super::ops::compaction::is_enospc_error(&error) => {
            tracing::warn!(%error, "Kein Platz für die WAL-Kopie, Segment wird überschrieben");
            rewrite_segment(open_reader()?, RewriteTarget::InPlace, open_report).await
        }
        other => other,
    }
}

async fn rewrite_segment(
    reader: Mfw5SegmentReader,
    target: RewriteTarget,
    open_report: &mut OpenReport,
) -> Result<()> {
    let (res, rep) = tokio::task::spawn_blocking(move || reader.rewrite_durable(target))
        .await
        .map_err(|e| ContextraError::Storage(format!("WAL-Neuschreiben: {e}").into()))?;
    note_wal_tail(open_report, rep);
    res
}

/// Zählt Dateien in `quarantine/` und `wal.quarantine/` (fehlende Verzeichnisse zählen 0).
fn count_quarantine_files(
    store_io: &crate::io_seam::StoreIo,
    dir: &std::path::Path,
) -> Result<u64> {
    let mut total = 0u64;
    for sub in ["quarantine", "wal.quarantine"] {
        match store_io.vfs().list_dir(&dir.join(sub)) {
            Ok(names) => {
                total = total.saturating_add(u64::try_from(names.len()).unwrap_or(u64::MAX))
            }
            Err(ContextraError::NotFound(_)) => {}
            Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(total)
}

pub(super) async fn directory_is_pristine(
    store_io: &crate::io_seam::StoreIo,
    path: &std::path::Path,
) -> Result<bool> {
    let entries = store_io.read_dir(path).await.map_err(|e| {
        ContextraError::Storage(format!("Failed to read data dir for pristine check: {e}").into())
    })?;

    for entry_path in entries {
        let name_str = entry_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");
        if name_str.starts_with("wal-")
            || name_str.starts_with("wal_")
            || name_str == "wal.log"
            || name_str.ends_with(".wal")
            || name_str.ends_with(".sst")
            || name_str == "MANIFEST"
        {
            return Ok(false);
        }
    }

    Ok(true)
}

/// `true`, wenn ein WAL-Segment verschlüsselt ist (das `MANIFEST` prüft der Aufrufer). Ohne Passphrase und ohne `keys.hdr` fiele
/// das sonst erst auf, nachdem das Öffnen Dateien verändert hat.
async fn holds_ciphertext(
    store_io: &crate::io_seam::StoreIo,
    path: &std::path::Path,
) -> Result<bool> {
    for entry_path in store_io.read_dir(path).await? {
        let Some(name) = entry_path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".wal") {
            continue;
        }
        let file = store_io
            .vfs()
            .open(&entry_path, &contextra_ports::VfsOpenOptions::read_only())?;
        let mut head = [0u8; crate::wal::mfw5::MFW5_HEADER_LEN];
        let mut filled = 0;
        while let Some(rest) = head.get_mut(filled..).filter(|rest| !rest.is_empty()) {
            let n = file
                .read_at(rest, filled as u64)
                .map_err(ContextraError::Io)?;
            if n == 0 {
                break;
            }
            filled += n;
        }
        let head = head.get(..filled).unwrap_or_default();
        // Ein unbeschriebenes oder zerrissenes Segment belegt nichts; das prüft der Replay.
        let encrypted = matches!(
            crate::wal::mfw5::Mfw5Header::decode(head),
            Ok(header) if header.is_encrypted()
        );
        if encrypted {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Rein lesende Open-Prüfung (`D-92`, WPS-09): `store_format = 8` bzw. Altbestand, dazu
/// verschlüsselter Bestand ohne `keys.hdr` und `keys.hdr` ohne Passphrase.
///
/// Läuft zweimal: vor der Sperre, damit eine Ablehnung nichts verändert, und unter der Sperre,
/// weil nur dort der Befund stabil ist (SB-28). Leseordnung: erst das Verzeichnis, dann
/// `keys.hdr`. Ein Öffner legt `keys.hdr` vor dem MANIFEST an (beides atomar); wer in dieser
/// Ordnung liest, sieht deshalb kein MANIFEST ohne das ältere `keys.hdr` und lehnt einen
/// gerade entstehenden verschlüsselten Store nicht fälschlich ab.
pub(super) async fn preflight(
    config: &LsmConfig,
    store_io: &crate::io_seam::StoreIo,
) -> Result<StoreOpenKind> {
    let open_kind = crate::manifest::inspect_store_format(&config.path, store_io).await?;
    crate::wal::mfw5::reject_other_wal_versions(store_io, &config.path)?;
    let vfs = store_io.vfs();
    let pristine = match config.encryption_passphrase {
        Some(_) => {
            !vfs.exists(&config.path)? || directory_is_pristine(store_io, &config.path).await?
        }
        None => true,
    };
    // Erst der Geheimtext, dann `keys.hdr`: Entsteht der Store gerade nebenher, ist `keys.hdr`
    // älter als jeder Geheimtext und wird nicht übersehen.
    let ciphertext = config.encryption_passphrase.is_none()
        && vfs.exists(&config.path)?
        && (crate::manifest::v3::is_encrypted(vfs.as_ref(), &config.path)?
            || holds_ciphertext(store_io, &config.path).await?);
    let has_keys = vfs.exists(&config.path.join(contextra_crypto::keys_file::KEYS_FILE))?;
    if config.encryption_passphrase.is_none() && has_keys {
        return Err(ContextraError::InvalidInput(
            "Store ist verschlüsselt (keys.hdr), aber keine Passphrase angegeben".into(),
        ));
    }
    if !has_keys && (!pristine || ciphertext) {
        return Err(ContextraError::UnsupportedStoreVersion {
            found: "verschlüsselter Store ohne keys.hdr".into(),
        });
    }
    Ok(open_kind)
}

fn contains_legacy_tx_intent_key(sst: &SstableReader) -> Result<bool> {
    const PREFIX: &[u8] = b"__tx_intent:";
    const PREFIX_END: &[u8] = b"__tx_intent;";
    let first = sst.first_key();
    let last = sst.last_key();
    if !first.is_empty()
        && !last.is_empty()
        && (PREFIX_END < first.as_ref() || PREFIX > last.as_ref())
    {
        return Ok(false);
    }
    let mut found = false;
    sst.scan_keys_sync(|k, _| {
        if k.starts_with(PREFIX) {
            found = true;
            return Ok(false);
        }
        Ok(k <= PREFIX_END)
    })?;
    Ok(found)
}

/// So lange wartet ein Commit auf freies Schreibbudget (SPEC §9.1).
const WRITE_DEADLINE: std::time::Duration = std::time::Duration::from_secs(2);

impl LsmStorage {
    pub async fn new(config: LsmConfig) -> Result<Self> {
        Self::open_full(
            config,
            None,
            super::config::RecoveryPolicy::Quarantine,
            Arc::new(NoopCommitApplier),
        )
        .await
    }

    pub async fn new_with_recovery_policy(
        config: LsmConfig,
        recovery_policy: super::config::RecoveryPolicy,
    ) -> Result<Self> {
        Self::open_full(config, None, recovery_policy, Arc::new(NoopCommitApplier)).await
    }

    pub async fn open_with_recovery_policy(
        config: LsmConfig,
        recovery_policy: super::config::RecoveryPolicy,
    ) -> Result<Self> {
        Self::new_with_recovery_policy(config, recovery_policy).await
    }

    pub async fn new_with_merge_operator(
        config: LsmConfig,
        merge_operator: Option<Arc<dyn MergeOperator>>,
    ) -> Result<Self> {
        Self::open_full(
            config,
            merge_operator,
            super::config::RecoveryPolicy::Quarantine,
            Arc::new(NoopCommitApplier),
        )
        .await
    }

    pub(super) async fn open_full(
        mut config: LsmConfig,
        merge_operator: Option<Arc<dyn MergeOperator>>,
        recovery_policy: super::config::RecoveryPolicy,
        applier: Arc<dyn CommitApplier>,
    ) -> Result<Self> {
        if config.block_cache_shards == 0 || !config.block_cache_shards.is_power_of_two() {
            return Err(ContextraError::InvalidInput(
                format!(
                    "block_cache_shards must be > 0 and a power of two, got {}",
                    config.block_cache_shards
                )
                .into(),
            ));
        }

        // F1.3 / INV-ENOSPC-1 (`D-57`, `D-201`): Dateisystemklasse vor jedem Schreibzugriff prüfen.
        let fs_class = map_fs_class(classify_filesystem(&config.path));
        // B-55c: `tmpfs` nie still als `Local`: ohne ausdrückliches Opt-in abgelehnt.
        if matches!(fs_class, FsClass::OverlayFs) {
            tracing::warn!("Datenverzeichnis liegt auf overlayfs: Dauerhaftigkeit unbelegt");
        }
        if fs_class.is_rejected()
            || (matches!(fs_class, FsClass::Tmpfs) && !config.allow_volatile_fs)
            || (config.reject_cow_fs && matches!(fs_class, FsClass::CowWithHint))
        {
            return Err(ContextraError::UnsupportedFilesystem { class: fs_class });
        }

        let env = config.env.clone();
        let store_io = env.io.clone();
        let vfs: Arc<dyn Vfs> = Arc::clone(store_io.vfs());

        // D-92: Ablehnung vor jeder Mutation (Verzeichnis, Sperrdateien, `keys.hdr`, MANIFEST),
        // damit ein abgelehntes Verzeichnis bitgleich bleibt. Der Befund ist nur ein Schutz;
        // maßgeblich ist die Wiederholung unter der Sperre (SB-28).
        preflight(&config, &store_io).await?;

        // B-55c: Vor `create_dir_all` fehlende Zwischenverzeichnisse merken, danach bis zum
        // Elternverzeichnis syncen (relative Pfade: `Some("")` -> `"."`).
        let mut dirs_to_sync = Vec::new();
        let mut cur = config.path.as_path();
        while !cur.as_os_str().is_empty() && !vfs.exists(cur)? {
            let parent = crate::io_seam::parent_dir(cur);
            dirs_to_sync.push(parent.to_path_buf());
            if parent == cur || parent == std::path::Path::new(".") {
                break;
            }
            cur = parent;
        }
        vfs.create_dir_all(&config.path)?;
        if dirs_to_sync.is_empty() {
            if let Some(parent) = config.path.parent() {
                let norm = if parent.as_os_str().is_empty() {
                    std::path::Path::new(".")
                } else {
                    parent
                };
                vfs.sync_dir(norm)?;
            }
        } else {
            for p in dirs_to_sync {
                vfs.sync_dir(&p)?;
            }
        }

        let dir_lock = super::lifetime::acquire_dir_lock(
            &config.path,
            config.durability_mode,
            config.dir_lock_wait,
            env.clock.as_ref(),
        )
        .await?;
        let lifetime = super::lifetime::StoreLifetime::new(dir_lock);
        // SB-28: Zwischen Vorprüfung und Sperre kann ein anderer Öffner den Store angelegt
        // (`Fresh` → bestehend) oder verschlüsselt haben. Nur dieser Befund gilt.
        let open_kind = preflight(&config, &store_io).await?;

        let keys = match config.encryption_passphrase.clone() {
            Some(passphrase) => {
                Some(super::keys::open_or_create(&config, passphrase, open_kind).await?)
            }
            None => None,
        };
        let key_manager = keys.as_ref().map(|k| Arc::clone(&k.key_manager));
        let health = Arc::new(super::health::HealthState::default());
        // `INV-DELETE-5`: `Regulated` verkürzt die Löschfrist, nie verlängert es sie.
        if config.profile == Some(contextra_types::DeploymentProfile::Regulated) {
            let regulated = std::time::Duration::from_secs(
                u64::from(contextra_types::PURGE_DEADLINE_HOURS_REGULATED) * 3600,
            );
            config.compaction.tombstone_deadline =
                config.compaction.tombstone_deadline.min(regulated);
        }
        let clock_arc: Arc<dyn contextra_ports::Clock> = Arc::clone(&env.clock);
        let clock_lock = Arc::new(parking_lot::RwLock::new(Arc::clone(&clock_arc)));
        let metrics_sink_container = Arc::new(parking_lot::RwLock::new(Arc::new(
            contextra_ports::NoopMetricsSink,
        )
            as Arc<dyn contextra_ports::MetricsSink>));

        let erasure_cfg = crate::erasure::StoreErasureConfig::for_data_dir(&config.path);
        let (erasure_kernel, mut erasure_boot_report, erasure_temp_paths) =
            crate::erasure::StoreErasureKernel::open_early_with_key(
                erasure_cfg,
                config.path.clone(),
                store_io.clone(),
                Arc::clone(&health),
                Arc::clone(&clock_lock),
                key_manager.clone(),
            )
            .await
            .map_err(|e| {
                ContextraError::Storage(format!("Erasure kernel open failed: {e}").into())
            })?;
        let erasure = Arc::new(erasure_kernel);

        let access = ManifestAccess::new(
            store_io.clone(),
            &config.path,
            Arc::clone(&clock_arc),
            key_manager.as_deref(),
        )?;
        let manifest = match open_kind {
            StoreOpenKind::Fresh => {
                let store_id = match keys.as_ref().and_then(|k| k.store_id) {
                    Some(store_id) => store_id,
                    None => {
                        let mut store_id = [0u8; 16];
                        env.entropy.fill_key_bytes(&mut store_id)?;
                        store_id
                    }
                };
                let profile = config.profile.map_or(ProfileId::STANDARD, ProfileId::from);
                let sealed_since_genesis = keys.as_ref().is_some_and(|k| k.registry.is_some());
                access
                    .create_with_flags(store_id, profile, sealed_since_genesis)
                    .await?
            }
            StoreOpenKind::Existing => access.open().await?,
        };
        // `D-215`: Erst das `MANIFEST` mit der Epoche, dann die alten Schlüsselplätze nullen.
        let key_registry = keys.and_then(|k| k.registry);
        // `AP3-8`: v1-Downgrade verhindern (`INCOMPAT_DOC_DEK` erfordert `keys.hdr` v2).
        if manifest.state().doc_dek() && key_registry.is_none() {
            return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
        }
        let sealed_since_genesis = manifest.state().sealed_since_genesis();
        // `AP3-8`: Strict-Mode bei `INCOMPAT_SEALED_SINCE_GENESIS` verbietet ein v1-Klartextjournal.
        if sealed_since_genesis
            && crate::erasure::journal::is_legacy_v1_on_disk(
                &store_io,
                &config.path.join("erasure"),
            )
            .await?
        {
            return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
        }
        if let Some(registry) = &key_registry {
            super::keys::anchor_pending(registry, &manifest).await?;
        }
        #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
        {
            let ledger = Arc::new(crate::file_ledger::FileLedger::new(config.path.clone()));
            ledger.sync_manifest_names(&manifest.state());
            store_io.attach_file_ledger(ledger);
        }
        erasure.pending_ref().attach_manifest(manifest.clone())?;
        if !erasure_boot_report.fail_closed {
            erasure_boot_report.pending_deleted = erasure
                .boot_cleanup(&erasure_temp_paths)
                .await
                .map_err(|e| {
                ContextraError::Storage(format!("Erasure kernel open failed: {e}").into())
            })?;
        }

        let manifest_state = manifest.state();
        let wal_checkpoint = manifest_state.wal_checkpoint();
        let manifest_applied_seq = manifest_state.applied_seq();
        let confirmed_wal = manifest_state.confirmed_wal();
        let latest_artifacts = manifest_state.latest_artifacts().clone();
        let restorable_views_seq = manifest_state.restorable_views_seq();

        // S-01 / WPS-05: Konservative Open-Inventur. Unbekannte abgeleitete Dateien ohne
        // Manifest-Verweis werden zuerst nach `orphan/` verschoben und erst nach zwei
        // weiteren sauberen Öffnungen entfernt.
        let mut orphan_derived_deleted = 0u64;
        let mut orphan_derived_quarantined = 0u64;
        // B-41a (D-182): Fehlgeschlagenes Aufräumen zählt, bricht das Öffnen aber nicht ab.
        let mut cleanup_failed_total = 0u64;
        if open_kind == StoreOpenKind::Existing {
            let mut keep = latest_artifacts.file_names();
            // Vorgemerkte Dateien bleiben am Platz: Nach `orphan/` verschoben, hielte der nächste
            // Abbau sie für entfernt, obwohl ihr Inhalt noch da ist.
            keep.extend(
                erasure
                    .pending_ref()
                    .snapshot_entries()
                    .await
                    .map_err(ContextraError::from)?,
            );
            let (quarantined, deleted) = handle_orphan_derived_inventory(
                &store_io,
                &config.path,
                &keep,
                erasure.pending_ref(),
            )
            .await?;
            orphan_derived_quarantined = quarantined;
            orphan_derived_deleted = deleted;
        }

        // P1 Stufe 1: Nicht veröffentlichte Merge-Reste in `staging/` beim Öffnen abräumen
        // (eigene Regel außerhalb von `is_derived_file`).
        let staging_dir = config.path.join("staging");
        match store_io.read_dir(&staging_dir).await {
            Ok(entries) => {
                let mut staged_deleted = 0u64;
                for path in entries {
                    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                        continue;
                    };
                    let staged_path = staging_dir.join(name);
                    record_hardlink_if_any(&store_io, erasure.pending_ref(), &staged_path).await?;
                    store_io.remove_file(&staged_path).await?;
                    staged_deleted = staged_deleted.saturating_add(1);
                }
                if staged_deleted > 0 {
                    store_io.sync_dir(&staging_dir).await?;
                }
            }
            Err(ContextraError::NotFound(_)) => {}
            Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }

        let listed_ssts = manifest_state.sst_names();
        let mut sst_files = Vec::new();
        let mut reported_orphans = Vec::new();
        let mut cleanup_removed_any = false;
        let mut cleanup_sync_dir_failed = 0u64;
        // B-555: Was sich nicht entfernen lässt, kann gelöschte Daten enthalten und zählt deshalb
        // für Löschaufträge als ausstehend.
        let mut unremoved = Vec::new();
        let dir_entries = store_io
            .read_dir(&config.path)
            .await
            .map_err(|e| ContextraError::Storage(format!("Failed to read data dir: {e}").into()))?;

        for path in dir_entries {
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if file_name.ends_with(".tmp")
                || path.extension().is_some_and(|ext| ext == "tmp")
                || crate::io_seam::is_legacy_temp_name(file_name)
            {
                record_hardlink_if_any(&store_io, erasure.pending_ref(), &path).await?;
                match store_io.remove_file(&path).await {
                    Ok(()) => cleanup_removed_any = true,
                    Err(e) => {
                        note_cleanup_failure(&mut cleanup_failed_total, &path, &e);
                        unremoved.push(path);
                    }
                }
            } else if path.extension().is_some_and(|ext| ext == "sst") {
                if listed_ssts.contains(file_name) {
                    sst_files.push(path);
                } else if crate::manifest::v3::parse_sst_file_name(file_name).is_some() {
                    // Rest einer nicht veröffentlichten Änderung. Das `MANIFEST` ist seit
                    // `resume` dauerhaft, die Datei kann also nicht mehr dazugehören.
                    record_hardlink_if_any(&store_io, erasure.pending_ref(), &path).await?;
                    match store_io.remove_file(&path).await {
                        Ok(()) => cleanup_removed_any = true,
                        Err(e) => {
                            note_cleanup_failure(&mut cleanup_failed_total, &path, &e);
                            unremoved.push(path);
                        }
                    }
                } else {
                    match recovery_policy {
                        super::config::RecoveryPolicy::Fail => {
                            return Err(ContextraError::Storage(
                                format!("UnmanifestedSstable: {:?}", path).into(),
                            ));
                        }
                        super::config::RecoveryPolicy::Quarantine => {
                            let quarantine_dir = config.path.join("quarantine");
                            store_io
                                .create_dir_all(&quarantine_dir)
                                .await
                                .map_err(|e| {
                                    ContextraError::Storage(
                                        format!(
                                            "Failed to create orphan quarantine directory: {e}"
                                        )
                                        .into(),
                                    )
                                })?;
                            let quarantine_path = quarantine_dir.join(format!(
                                "{}.{}.{}",
                                file_name,
                                clock_arc.now_unix_nanos(),
                                next_temp_file_counter()
                            ));
                            store_io
                                .rename(&path, &quarantine_path)
                                .await
                                .map_err(|e| {
                                    ContextraError::Storage(
                                        format!(
                                            "Failed to quarantine unmanifested SSTable {:?}: {e}",
                                            path
                                        )
                                        .into(),
                                    )
                                })?;
                            store_io.sync_dir(&quarantine_dir).await?;
                            store_io.sync_dir(&config.path).await?;
                            reported_orphans.push(path.clone());
                        }
                    }
                }
            }
        }
        // `B-597` (`D-222` Nr. 3): Die Positivliste des Siegels lässt Temp-Reste in diesen
        // Verzeichnissen zu; vor dem ersten Schreiber müssen die eines Absturzes weg.
        for sub in ["erasure", "keys"] {
            let dir = config.path.join(sub);
            let entries = match store_io.read_dir(&dir).await {
                Ok(entries) => entries,
                Err(ContextraError::NotFound(_)) => continue,
                Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => continue,
                Err(e) => return Err(e),
            };
            let mut removed = false;
            for path in entries {
                if path.extension().is_none_or(|ext| ext != "tmp") {
                    continue;
                }
                match store_io.remove_file(&path).await {
                    Ok(()) => removed = true,
                    Err(e) => {
                        note_cleanup_failure(&mut cleanup_failed_total, &path, &e);
                        unremoved.push(path);
                    }
                }
            }
            if removed {
                if let Err(e) = store_io.sync_dir(&dir).await {
                    cleanup_sync_dir_failed = cleanup_sync_dir_failed.saturating_add(1);
                    tracing::warn!(dir = ?dir, error = %e, "B-597: sync_dir nach Temp-Aufräumen fehlgeschlagen");
                }
            }
        }
        if !unremoved.is_empty() {
            erasure
                .pending_ref()
                .remove_after_commit(&unremoved)
                .await
                .map_err(|e| ContextraError::Storage(format!("pending-delete: {e}").into()))?;
        }
        if cleanup_removed_any {
            if let Err(e) = store_io.sync_dir(&config.path).await {
                cleanup_sync_dir_failed = cleanup_sync_dir_failed.saturating_add(1);
                tracing::warn!(dir = ?config.path, error = %e, "B-55c: sync_dir nach Startup-Cleanup fehlgeschlagen");
            }
        }
        erasure_boot_report.orphans = reported_orphans;

        sst_files.sort();
        // SPEC §11 (`ResourceBudget`): Block-Cache erhält 25 % von `max_ram_mb` (`SB-19`).
        let block_cache_mb = usize::try_from(config.max_ram_mb / 4).unwrap_or(usize::MAX);
        let block_cache = create_block_cache_with_shards(block_cache_mb, config.block_cache_shards);
        let mut sstables_vec = Vec::new();
        let mut max_sst_seq = 0u64;

        for path in sst_files {
            let reader = SstableReader::open_with_vfs(
                &path,
                Arc::clone(&block_cache),
                key_manager.clone(),
                Arc::clone(&vfs),
            )
            .await?;

            if contains_legacy_tx_intent_key(&reader)? {
                return Err(ContextraError::UnsupportedStoreVersion {
                    found: "legacy __tx_intent key in SSTable".into(),
                });
            }

            let raw_sst_max_seq = reader.metadata().max_seq & !TOMBSTONE_BIT;
            if raw_sst_max_seq > max_sst_seq {
                max_sst_seq = raw_sst_max_seq;
            }
            sstables_vec.push(Arc::new(reader));
        }

        sstables_vec.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);

        let max_ram_bytes = config
            .max_ram_mb
            .saturating_mul(1024 * 1024)
            .max(256 * 1024);
        let budget_ledger = Arc::new(BudgetLedger::new(max_ram_bytes));
        let budget_config = ResourceBudget {
            memory_limit: max_ram_bytes,
        };
        let resource_tracker = Arc::new(ResourceTracker::new(budget_config));
        // WPS-08: höchstens die Hälfte des Budgets im Replay-RAM, damit ein großer letzter
        // Batch nach dem letzten Zwischen-Flush noch hineinpasst.
        let replay_flush_threshold = budget_ledger
            .write_share_bytes()
            .min(max_ram_bytes / 2)
            .max(64 * 1024);

        let (mut initial_state, mut time_index) =
            load_catalog_rows(&sstables_vec, erasure.gate_ref())?;
        let persisted_time_entries = time_index.len();

        let mut wal_segments = list_mfw5_segments(&store_io, &config.path)?;
        let min_replay_seg_id = wal_checkpoint.map_or(0, |cp| cp.min_replay_seg_id);
        // I-STO-7: Segmente unter dem Checkpoint stammen aus einem Absturz zwischen Manifest
        // und Unlink; der Replay überspringt sie ohnehin, also gleich entfernen.
        let pending = erasure.pending_ref();
        let sync_failures_before = pending.sync_failures();
        let stale_wal_deleted = remove_stale_wal_segments(
            pending,
            &mut wal_segments,
            min_replay_seg_id,
            &mut cleanup_failed_total,
        )
        .await;
        let sync_dir_failed_total = cleanup_sync_dir_failed
            .saturating_add(pending.sync_failures().saturating_sub(sync_failures_before));
        let quarantine_files = count_quarantine_files(&store_io, &config.path)?;
        let mut current_tag = wal_checkpoint.map_or([0u8; 16], |cp| cp.anchor_tag);
        let sst_hwm = crate::manifest::wire_seq_to_commit(max_sst_seq);
        let mut next_expected_seq = manifest_applied_seq.next().unwrap_or(manifest_applied_seq);
        let mut highest_seq = manifest_applied_seq.max(sst_hwm);

        let mut open_report = OpenReport {
            orphan_derived_deleted,
            orphan_derived_quarantined,
            stale_wal_deleted,
            quarantine_files,
            cleanup_failed_total,
            sync_dir_failed_total,
            ..OpenReport::default()
        };
        let mut replay_memtable = MemTable::new();
        let segment_counter = Arc::new(AtomicU64::new(0));
        let snapshot_registry = Arc::new(SnapshotRegistry::with_clock(Arc::clone(&clock_arc)));
        let replay_quarantine_dir = config.path.join("wal.quarantine");
        let gate = erasure.gate_ref();
        let gate_active = gate.is_active();

        let mut last_seg_info: Option<(u32, std::path::PathBuf, u64, [u8; 16], bool)> = None;

        let effective_tail_policy =
            if matches!(recovery_policy, super::config::RecoveryPolicy::Fail) {
                crate::wal::mfw5::WalTailPolicy::Fail
            } else {
                config.wal_tail_policy
            };

        // WPS-03 (§3.4) + `F-01`: Sichten zuerst aus den Segmenten des letzten FusedFlush setzen.
        // Beschädigte Segmente sortiert `restore_segments` aus; SSTable, WAL und Manifest
        // bleiben fail-closed.
        let restore = super::ops::segment_restore::restore_segments(
            &store_io,
            &config.path,
            &latest_artifacts.segments,
            restorable_views_seq,
            key_manager.as_deref(),
            &initial_state,
            clock_arc.now_unix_nanos(),
        )
        .await?;
        if let Some(views) = &restore.views {
            applier.restore(views)?;
            open_report.segments_loaded = restore.loaded;
        }
        if let Some(healthy) = restore.cleaned {
            let st = manifest.state();
            let mut cleaned = st.latest_artifacts().clone();
            cleaned.segments = healthy;
            let edit = ManifestEdit::default().artifacts(st.artifacts_seq(), &cleaned)?;
            manifest.publish(edit).await?;
        }
        open_report.derived_segments_degraded_total = restore.derived_broken;
        open_report.quarantine_files = open_report
            .quarantine_files
            .saturating_add(restore.quarantined);
        let derived_rebuild_needed = restore.rebuild_needed;
        let lost_vector_segments = restore.lost_vectors;
        let applier_from_seq = restorable_views_seq.unwrap_or(CommitSeq::ZERO);

        let unstarted_last = match wal_segments.last() {
            Some((id, path)) => unstarted_segment(&store_io, path, *id)?,
            None => None,
        };
        let unsealed_id = unsealed_segment(&wal_segments, unstarted_last);
        // `B-551`: Was das `MANIFEST` in einem Segment bezeugt, muss dort noch stehen.
        let begun = wal_segments
            .iter()
            .rev()
            .skip(usize::from(unstarted_last.is_some()))
            .any(|(id, _)| *id == confirmed_wal.seg_id);
        if confirmed_wal.offset > 0 && !begun {
            return Err(ContextraError::wal_corruption_at(
                confirmed_wal.seg_id,
                0,
                "confirmed WAL segment is missing or empty",
            ));
        }
        // Letztes Segment mit Frames; dahinter liegt höchstens ein unbeschriebenes.
        let last_written_id = wal_segments
            .iter()
            .rev()
            .nth(usize::from(unstarted_last.is_some()))
            .map(|(id, _)| *id);

        for (seg_id, seg_path) in &wal_segments {
            if *seg_id < min_replay_seg_id {
                continue;
            }
            // ST-25/B-08: Ein Absturz zwischen Anlegen des neuen Segments und dem ersten
            // Schreiben hinterlässt ein letztes Segment ohne Header (leer oder nur Nullen),
            // einer mitten im Header dessen Anfang (`D-183`).
            // Daraus wurde nichts bestätigt: Datei dauerhaft entfernen, der Writer legt sie neu
            // an. Nur am Ende; davor bleibt es Korruption. Reste ohne Header sind mehrdeutig und
            // folgen der `WalTailPolicy` (`B-52`).
            let is_last = wal_segments.last().map(|(id, _)| id) == Some(seg_id);
            if let Some(kind) = unstarted_last.filter(|_| is_last) {
                if kind != crate::wal::mfw5::UnstartedSegment::Blank {
                    // Verworfen, nicht still: B-52 zählt den Rest mit.
                    open_report.wal_torn_tail_total =
                        open_report.wal_torn_tail_total.saturating_add(1);
                    tracing::warn!(
                        pfad = ?seg_path,
                        "WAL-Segment ohne gültigen Header verworfen ({kind:?})"
                    );
                }
                if let Some(loss) = discard_unstarted_segment(
                    &store_io,
                    (*seg_id, seg_path),
                    kind,
                    effective_tail_policy,
                    &replay_quarantine_dir,
                )? {
                    open_report.wal_tail_loss = Some(loss);
                }
                break;
            }
            let confirmed_here = confirmed_wal.seg_id == *seg_id;
            let facts = SegmentFacts {
                sealed: unsealed_id != Some(*seg_id) || *seg_id < confirmed_wal.seg_id,
                confirmed_to: if confirmed_here {
                    confirmed_wal.offset
                } else {
                    0
                },
                // Ohne Checkpoint ist nur der Anschluss an ein schon gelesenes Segment bekannt.
                gapless: wal_checkpoint.is_some() || last_seg_info.is_some(),
            };
            let open_reader = || {
                Mfw5SegmentReader::open(
                    &env,
                    seg_path,
                    &replay_quarantine_dir,
                    key_manager.as_ref(),
                    effective_tail_policy,
                    config.durability_mode,
                    next_expected_seq,
                    current_tag,
                )?
                .with_facts(facts)
            };
            // `AP3-8`: Bei `INCOMPAT_SEALED_SINCE_GENESIS` muss jedes WAL-Segment den abgeleiteten
            // WAL-Domänenschlüssel (`MFW5_FLAG_DERIVED_WAL_KEY`) tragen — vor `harden_last_segment`
            // und vor jedem Replay-Frame prüfen.
            if sealed_since_genesis {
                let file = store_io
                    .vfs()
                    .open(seg_path, &contextra_ports::VfsOpenOptions::read_only())?;
                let mut head = [0u8; crate::wal::mfw5::MFW5_HEADER_LEN];
                let mut filled = 0usize;
                while let Some(rest) = head.get_mut(filled..).filter(|rest| !rest.is_empty()) {
                    let n = file
                        .read_at(rest, filled as u64)
                        .map_err(ContextraError::Io)?;
                    if n == 0 {
                        break;
                    }
                    filled = filled.saturating_add(n);
                }
                if let Ok(hdr) =
                    crate::wal::mfw5::Mfw5Header::decode(head.get(..filled).unwrap_or_default())
                {
                    if !hdr.uses_derived_wal_key() {
                        return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
                    }
                }
            }
            if last_written_id == Some(*seg_id) {
                harden_last_segment(open_reader, &mut open_report).await?;
            }
            let mut reader = open_reader()?;

            let replay_chunk_max_bytes = usize::try_from(replay_flush_threshold / 2)
                .unwrap_or(usize::MAX)
                .clamp(1, crate::wal::mfw5::REPLAY_BATCH_MAX_BYTES);
            let mut replay_chunk = Vec::with_capacity(crate::wal::mfw5::REPLAY_BATCH_FRAMES);
            while reader.next_batch_chunk_bounded(
                crate::wal::mfw5::REPLAY_BATCH_FRAMES,
                replay_chunk_max_bytes,
                &mut replay_chunk,
            )? > 0
            {
                // 1. Vorvalidierung & Katalogzustand in strenger `CommitSeq`-Reihenfolge.
                for batch in &replay_chunk {
                    // D-92: Alt-Keys im Replay strikt verweigern.
                    let legacy = batch.ops.iter().any(|op| match op {
                        WalOp::KvPut { key, .. } | WalOp::KvDelete { key } => {
                            key.as_ref().starts_with(b"__tx_intent:")
                        }
                        _ => false,
                    });
                    if legacy {
                        return Err(ContextraError::UnsupportedStoreVersion {
                            found: "legacy __tx_intent key in WAL".into(),
                        });
                    }
                    // `AP3-8`: Strict-Mode bei `INCOMPAT_SEALED_SINCE_GENESIS` — unversiegelte
                    // Records, Vektoren oder Manifeste im WAL sind Integritätsverletzungen.
                    if sealed_since_genesis {
                        let unsealed = batch.ops.iter().any(|op| match op {
                            WalOp::PutRecord { record_bytes, .. } => {
                                record_bytes.first() != Some(&crate::record::SEALED_VALUE_VERSION)
                            }
                            WalOp::PutVector { .. } => true,
                            WalOp::PutSealedVector { sealed_bytes, .. } => {
                                sealed_bytes.first() != Some(&crate::record::SEALED_VALUE_VERSION)
                            }
                            WalOp::PutManifest { manifest_bytes, .. } => {
                                manifest_bytes.first()
                                    != Some(&crate::record::SEALED_MANIFEST_VERSION)
                            }
                            _ => false,
                        });
                        if unsealed {
                            return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
                        }
                    }
                    // SB-31: ablehnen statt später bei jedem Flush zu scheitern; nichts wird verworfen.
                    crate::limits::check_replayable(&batch.ops, batch.commit_seq.as_u64())?;
                    // Dieselbe Mutation wie im Aktor (ST-05): ein Frame, den der Aktor zugelassen
                    // hat, muss sich hier anwenden lassen; sonst ist das WAL nicht vertrauenswürdig.
                    if initial_state
                        .apply_batch(batch.commit_seq, &batch.ops)
                        .is_err()
                    {
                        return Err(ContextraError::WalApplyFailed {
                            seq: batch.commit_seq.as_u64(),
                        });
                    }
                }

                // 2. Stapel-Replay auf dem `CommitApplier` (`B-547`): Frames `<= S` stecken schon
                //    in den restaurierten Sichten (`WPS-03`). Die Anwendung bleibt strikt
                //    sequenziell nach `CommitSeq`.
                if let Some(first_idx) = replay_chunk
                    .iter()
                    .position(|b| b.commit_seq > applier_from_seq)
                {
                    if let Some(applier_slice) = replay_chunk.get(first_idx..) {
                        if let Err(violation) = applier.apply_batches_replay(applier_slice) {
                            return Err(ContextraError::WalApplyFailed {
                                seq: violation.seq.as_u64(),
                            });
                        }
                    }
                }

                // 3. `TimeIndex`, `replay_memtable` & inkrementeller Flush je Batch.
                for batch in &replay_chunk {
                    if batch.commit_seq > manifest_applied_seq
                        && time_index
                            .entries()
                            .last()
                            .is_none_or(|&(_, last_ti_seq)| batch.commit_seq > last_ti_seq)
                    {
                        time_index.record(batch.commit_unix_ms, batch.commit_seq)?;
                    }

                    // ST-01: Frames bis `sst_hwm` liegen schon in SSTables (z. B. aus einem
                    // früheren Replay-Flush). Sie laufen durch Applier und Zustandsaufbau, aber
                    // nicht erneut in die MemTable; sonst entstünden bei jedem Öffnen neue SSTs.
                    if batch.commit_seq <= sst_hwm {
                        continue;
                    }

                    // Filter ggf. über aktives Erasure-Gate (`MayDrop`).
                    if gate_active {
                        let seq_val = batch.commit_seq.as_u64();
                        for (op, op_key) in crate::record::frame_keys(&batch.ops) {
                            match op {
                                WalOp::KvPut { key, value } => {
                                    if gate
                                        .discard_rule(key.as_ref(), contextra_types::Seq(seq_val))
                                        != contextra_ports::gate::DiscardRule::MayDrop
                                    {
                                        replay_memtable.put(
                                            key.clone(),
                                            value.clone(),
                                            seq_val,
                                            seq_val,
                                        );
                                    }
                                }
                                WalOp::KvDelete { key } => {
                                    if gate
                                        .discard_rule(key.as_ref(), contextra_types::Seq(seq_val))
                                        != contextra_ports::gate::DiscardRule::MayDrop
                                    {
                                        replay_memtable.put(
                                            key.clone(),
                                            Bytes::new(),
                                            seq_val | TOMBSTONE_BIT,
                                            seq_val,
                                        );
                                    }
                                }
                                _ => {
                                    if let Some(op_key) = op_key {
                                        super::actor::apply_op_to_memtable(
                                            &replay_memtable,
                                            op,
                                            op_key,
                                            seq_val,
                                        );
                                    }
                                }
                            }
                        }
                    } else {
                        apply_batch_to_memtable(&replay_memtable, batch);
                    }
                    if replay_memtable.size() > 0 {
                        replay_memtable.mark_born(batch.commit_unix_ms);
                    }

                    // T-APPLY-1 (`D-90`): Inkrementeller SSTable-Flush bei Budgetüberschreitung während WAL-Replay.
                    if replay_memtable.size() as u64 >= replay_flush_threshold {
                        // `B-588`: Das Segment ist hier schon dauerhaft. Ohne diese Grenze könnte
                        // es vor den SSTables enden, ohne dass es auffällt.
                        manifest.confirmed_wal().advance(WalPosition {
                            seg_id: *seg_id,
                            offset: reader.offset(),
                        });
                        let sst_path = manifest.allocate_sst().await?;
                        let mut staleness =
                            crate::compaction::deadline::Staleness::new(sstables_vec.clone());
                        let mut builder = SstableBuilder::create_with_vfs(
                            &sst_path,
                            key_manager.clone(),
                            Arc::clone(&vfs),
                        )
                        .await?
                        .with_max_seq_override(batch.commit_seq.as_u64());
                        let mut previous: Option<Bytes> = None;
                        for (k, v, seq, tx) in replay_memtable.iter() {
                            let versions = if previous.as_ref() == Some(&k) { 2 } else { 1 };
                            staleness.observe(&k, versions, seq & TOMBSTONE_BIT != 0);
                            previous = Some(k.clone());
                            builder.add(&k, &v, seq, tx).await?;
                        }
                        let (_metadata, witness) = builder.finish_durable().inspect_err(|err| {
                            if crate::io_seam::is_replaced_sync_open(err) {
                                store_io.write_stats().record_replaced_sync_open();
                            }
                        })?;
                        let reader = SstableReader::open_with_vfs(
                            &sst_path,
                            Arc::clone(&block_cache),
                            key_manager.clone(),
                            Arc::clone(&vfs),
                        )
                        .await?;
                        let stamp = staleness.stamp(
                            replay_memtable.born_ms(),
                            manifest.deadline_clock().now_unix_ms(),
                        );
                        reader.set_oldest_tombstone_ms(stamp);
                        manifest
                            .publish(ManifestEdit::default().add_sst(witness, stamp))
                            .await?;
                        sstables_vec.push(Arc::new(reader));
                        replay_memtable = MemTable::new();
                    }
                }
            }

            let (hdr, seg_rep) = reader.finish();
            if sealed_since_genesis && !hdr.uses_derived_wal_key() {
                return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
            }
            let legacy_encrypted = hdr.is_encrypted() && !hdr.uses_derived_wal_key();
            open_report.frames_replayed = open_report
                .frames_replayed
                .saturating_add(seg_rep.frames_replayed);
            open_report.batches_replayed = open_report
                .batches_replayed
                .saturating_add(seg_rep.batches_replayed());
            current_tag = seg_rep.last_tag;
            if let Some(last_s) = seg_rep.last_seq {
                if last_s > highest_seq {
                    highest_seq = last_s;
                }
                next_expected_seq = last_s.next().unwrap_or(last_s);
            }
            last_seg_info = Some((
                *seg_id,
                seg_path.clone(),
                seg_rep.valid_end_offset,
                current_tag,
                legacy_encrypted,
            ));
            note_wal_tail(&mut open_report, seg_rep);
        }

        sstables_vec.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);
        let published = manifest.state();
        for sst in &sstables_vec {
            sst.set_oldest_tombstone_ms(published.oldest_tombstone_ms(sst.file_path()));
        }
        open_report.visible_seq = highest_seq;

        // WPS-10: Stage-SSTs ohne dauerhaften `CompactCutover` austragen. Erst das Manifest,
        // dann die Datei; bleibt sie liegen, löscht das nächste Öffnen sie als tot.
        let (orphan_stages, live): (Vec<_>, Vec<_>) = sstables_vec
            .into_iter()
            .partition(|sst| super::ops::cutover::is_orphan_stage(sst, &initial_state));
        sstables_vec = live;
        if !orphan_stages.is_empty() {
            let removals = orphan_stages
                .iter()
                .try_fold(ManifestEdit::default(), |edit, sst| {
                    edit.remove_file(sst.file_path())
                })?;
            manifest.publish(removals).await?;
            let mut removed_stage = false;
            for sst in orphan_stages {
                let path = sst.file_path().to_path_buf();
                block_cache.evict_file(sst.file_id());
                drop(sst);
                record_hardlink_if_any(&store_io, erasure.pending_ref(), &path).await?;
                match store_io.remove_file(&path).await {
                    Ok(()) => removed_stage = true,
                    Err(e) => {
                        note_cleanup_failure(&mut open_report.cleanup_failed_total, &path, &e);
                        erasure
                            .pending_ref()
                            .remove_after_commit(&[path])
                            .await
                            .map_err(|e| {
                                ContextraError::Storage(format!("pending-delete: {e}").into())
                            })?;
                    }
                }
            }
            if removed_stage {
                if let Err(e) = store_io.sync_dir(&config.path).await {
                    open_report.sync_dir_failed_total =
                        open_report.sync_dir_failed_total.saturating_add(1);
                    tracing::warn!(dir = ?config.path, error = %e, "B-55c: sync_dir nach orphan_stages-Cleanup fehlgeschlagen");
                }
            }
        }

        // `D-229` §3 (AP3-7): Nach vollständigem WAL-Replay und Stage-Bereinigung, vor dem Start
        // des Schreibers, unreferenzierte Dokument-DEKs fail-safe einsammeln.
        if let Some(registry) = &key_registry {
            open_report.orphan_deks_collected =
                super::doc_keys::collect_orphan_deks(super::doc_keys::OrphanDekScan {
                    registry,
                    manifest: &manifest,
                    io: &store_io,
                    data_dir: &config.path,
                    erasure: &erasure,
                    erasure_boot_report: &erasure_boot_report,
                    health: &health,
                    derived_rebuild_needed,
                    open_report: &open_report,
                    catalog: &initial_state,
                    sstables: &sstables_vec,
                    replay_memtable: &replay_memtable,
                })
                .await?;
        }

        // `B-599`: Aus den Katalogzeilen geladene Generationswechsel ohne eigene `cutover_seq`
        // gelten konservativ als beim letzten bekannten Stand geschehen.
        initial_state.init_loaded_cutover_seqs(highest_seq);

        let remaining_mem_bytes = replay_memtable.size() as u64;
        if remaining_mem_bytes > 0 {
            budget_ledger.add_memtable_bytes(remaining_mem_bytes);
            // Replay-Daten liegen schon im RAM und dürfen nicht verworfen werden;
            // eine Budgetüberschreitung wird sichtbar gemacht statt verschluckt.
            // WPS-08 (SB-08): fail-closed statt `warn!`. Nach den Zwischen-Flushes ist der Rest
            // kleiner als die Schwelle; ein Treffer hier heißt, die Konfiguration passt nicht.
            if resource_tracker
                .consume_memory(remaining_mem_bytes)
                .is_err()
            {
                return Err(ContextraError::ReplayBudgetExceeded {
                    needed: remaining_mem_bytes,
                    limit: max_ram_bytes,
                });
            }
        }

        let sstables = Arc::new(crate::lsm::lock_order::OrderedRwLock::new(
            crate::lsm::lock_order::RANK_SSTABLES_RWLOCK,
            sstables_vec,
        ));

        let pins = Arc::new(
            super::pins::DurablePins::load(
                config.path.clone(),
                store_io.clone(),
                Arc::clone(&snapshot_registry),
            )
            .await?,
        );

        let spawner = lifetime.spawner();
        let pressure_monitor = crate::system_pressure::SystemPressureMonitor::new_with_clock(
            std::time::Duration::from_millis(100),
            Arc::clone(&clock_arc),
        );
        let pressure_rx = pressure_monitor.pressure_rx.clone();
        let ct_pressure = spawner.cancel_token();
        let metrics_sink_for_pressure = Arc::clone(&metrics_sink_container);
        spawner.spawn(async move {
            pressure_monitor
                .run_with_metrics_sink(ct_pressure, || 0, || 0, 0, Some(metrics_sink_for_pressure))
                .await;
        });

        let staged_ssts = Arc::new(crate::lsm::ops::cutover::StagedSsts::default());
        let catalog_mutex = Arc::new(crate::lsm::lock_order::OrderedMutex::new(
            crate::lsm::lock_order::RANK_CATALOG_MUTEX,
            (),
        ));
        let rewrite_gate = Arc::new(crate::lsm::lock_order::OrderedRwLock::new(
            crate::lsm::lock_order::RANK_REWRITE_GATE,
            (),
        ));
        let mut compaction_engine_builder = CompactionEngine::new(
            config.compaction.clone(),
            Arc::clone(&snapshot_registry),
            Arc::clone(&block_cache),
            key_manager.clone(),
            Arc::clone(&resource_tracker),
            Some(manifest.clone()),
        )
        .with_catalog_mutex(Arc::clone(&catalog_mutex))
        .with_rewrite_gate(Arc::clone(&rewrite_gate))
        .with_spawner(lifetime.spawner())
        .with_pressure_rx(pressure_rx.clone())
        .with_vfs(Arc::clone(&vfs))
        .with_clock(Arc::clone(&clock_arc))
        .with_deadline_clock(manifest.deadline_clock())
        .with_erase_filter(
            Arc::clone(erasure.gate_ref()),
            erasure.global_collapse_handle(),
        )
        .with_pending_delete(Arc::clone(erasure.pending_ref()))
        .with_staged_ssts(Arc::clone(&staged_ssts));

        if let Some(mo) = merge_operator {
            compaction_engine_builder = compaction_engine_builder.with_merge_operator(mo);
        }
        let compaction_engine = Arc::new(compaction_engine_builder);
        // Vor dem Start der Verdichtung: Ohne den Stand bliebe eine abgelöste Generation in
        // einer ungestempelten Ausgabe liegen (`B-599`).
        crate::lsm::catalog_state::sync_active_generations(
            compaction_engine.active_generations(),
            initial_state.active_generations(),
        );

        let compaction_engine_for_loop = Arc::clone(&compaction_engine);
        let compaction_sstables = Arc::clone(&sstables);
        let compaction_path = config.path.clone();
        let ct_clone = spawner.cancel_token();
        spawner.spawn(async move {
            compaction_engine_for_loop
                .run_loop(compaction_sstables, compaction_path, ct_clone)
                .await;
        });

        let flush_notify = Arc::new(tokio::sync::Notify::new());
        let state = Arc::new(crate::lsm::lock_order::OrderedRwLock::new(
            crate::lsm::lock_order::RANK_STATE_RWLOCK,
            LsmState {
                memtable: Arc::new(replay_memtable),
                immutable_memtables: Vec::new(),
            },
        ));
        let flush_mutex = Arc::new(crate::lsm::lock_order::OrderedMutex::new(
            crate::lsm::lock_order::RANK_FLUSH_MUTEX,
            (),
        ));
        let mut initial_sealed_wal_paths = Vec::new();
        let (
            active_seg_id,
            active_seg_path,
            active_seg_offset,
            active_header_written,
            initial_prev_tag,
        ) = match last_seg_info {
            Some((seg_id, seg_path, _valid_end_offset, last_tag, true)) => {
                // `B-304`: Verschlüsseltes Altsegment ohne Flag `0x02` (roher Store-DEK) als
                // versiegelt behandeln und den Writer auf `seg_id + 1` starten, damit keine
                // gemischten Schlüssel in einem Segment entstehen.
                let next_seg_id = seg_id.checked_add(1).ok_or_else(|| {
                    ContextraError::limit_exceeded(u32::MAX as usize, "WAL segment id overflow")
                })?;
                let next_seg_path = config.path.join(format!("wal_{:06}.wal", next_seg_id));
                initial_sealed_wal_paths.push(seg_path);
                (next_seg_id, next_seg_path, 0, false, last_tag)
            }
            Some((seg_id, seg_path, valid_end_offset, last_tag, false)) => {
                (seg_id, seg_path, valid_end_offset, true, last_tag)
            }
            None => {
                let seg_id = min_replay_seg_id.max(1);
                let seg_path = config.path.join(format!("wal_{:06}.wal", seg_id));
                (seg_id, seg_path, 0, false, current_tag)
            }
        };
        let sealed_wal_paths = Arc::new(tokio::sync::Mutex::new(initial_sealed_wal_paths));

        let max_segment_bytes = u64::try_from(config.memtable_size_limit)
            .unwrap_or(64 * 1024 * 1024)
            .max(64 * 1024);

        let reserve = Arc::new(crate::lsm::reserve::EraseReserve::new(
            store_io.clone(),
            config.path.clone(),
            config.erase_reserve_bytes,
        ));
        let pipeline = Mfw5PipelineHandle::spawn(ActorInit {
            reserve: Arc::clone(&reserve),
            data_dir: config.path.clone(),
            durability_mode: config.durability_mode,
            max_segment_bytes,
            key_manager: key_manager.clone(),
            clock: Arc::clone(&clock_arc),
            entropy: Arc::clone(&env.entropy),
            applier,
            state: Arc::clone(&state),
            snapshots: Arc::clone(&snapshot_registry),
            budget: Arc::clone(&budget_ledger),
            initial_seq: highest_seq,
            initial_time_index: time_index,
            persisted_time_entries,
            deadline_clock: manifest.deadline_clock(),
            active_seg_id,
            active_seg_path,
            active_seg_offset,
            active_header_written,
            initial_prev_tag,
            confirmed_wal: manifest.confirmed_wal(),
            initial_catalog_state: initial_state,
            active_generations: Arc::clone(compaction_engine.active_generations()),
            write_deadline: WRITE_DEADLINE,
            spawner: lifetime.spawner(),
            gate: Arc::clone(erasure.gate_ref()),
            io: store_io.clone(),
            sealed_since_genesis,
            flush_trigger: Some(super::actor::FlushTrigger {
                notify: Arc::clone(&flush_notify),
                // `SB-32`: spätestens bei halbem Schreibanteil flushen, sonst läuft das Budget
                // voll, bevor die Schwelle erreicht wird.
                limit_bytes: config.memtable_size_limit.min(
                    usize::try_from(budget_ledger.write_share_bytes() / 2).unwrap_or(usize::MAX),
                ),
                max_wal_bytes: config.wal_checkpoint_max_bytes,
            }),
            #[cfg(feature = "fault-injection")]
            faults: crate::wal::WalFaults::default(),
        })?;

        let tx_buffer = TxBuffer::new_with_clock_and_config(
            Arc::clone(&clock_arc),
            16,
            crate::txn::buffer::TxBufferConfig {
                tx_timeout: config.tx_timeout,
                ..Default::default()
            },
        );
        let wal_anchor = Arc::new(parking_lot::Mutex::new((
            min_replay_seg_id,
            wal_checkpoint.map_or([0u8; 16], |cp| cp.anchor_tag),
        )));

        let store_deps = crate::erasure::purge_lsm::StoreDeps {
            rewrite_gate,
            data_dir: config.path.clone(),
            io: store_io.clone(),
            key_manager: key_manager.clone(),
            key_registry: key_registry.clone(),
            state: Arc::clone(&state),
            sstables: Arc::clone(&sstables),
            pipeline: pipeline.clone(),
            snapshot_registry: Arc::clone(&snapshot_registry),
            manifest: manifest.clone(),
            block_cache: Arc::clone(&block_cache),
            budget: Arc::clone(&resource_tracker),
            flush_mutex: Arc::clone(&flush_mutex),
            catalog_mutex: Arc::clone(&catalog_mutex),
            sealed_wal_paths: Arc::clone(&sealed_wal_paths),
            wal_anchor: Arc::clone(&wal_anchor),
            segment_counter: Arc::clone(&segment_counter),
            quarantine_retention: config.quarantine_retention,
            staged_ssts,
            spawner: lifetime.spawner(),
        };
        erasure.attach_deps(store_deps.clone());
        if derived_rebuild_needed {
            health.set_derived_rebuild_needed(true);
        }
        let flush_ctx = super::ops::compaction::FlushCtx {
            deps: store_deps,
            erasure: Arc::clone(&erasure),
            health: Arc::clone(&health),
            merge: Arc::new(super::ops::segment_merge::MergeJob::new(
                config.compaction.max_io_bytes_per_second.unwrap_or(0),
                Arc::clone(&clock_lock),
            )),
        };

        let storage = Self {
            config,
            state,
            sstables,
            tx_buffer,
            budget: resource_tracker,
            pipeline,
            open_report,
            lost_vector_segments,
            snapshot_registry,
            pins,
            compaction_engine,
            manifest,
            flush_notify,
            health,
            lifetime,
            closed: std::sync::atomic::AtomicBool::new(false),
            close_outcome: tokio::sync::OnceCell::new(),
            pressure_rx,
            clock: clock_lock,
            metrics_sink: metrics_sink_container,
            erasure,
            erasure_boot_report,
            flush_ctx,
            key_registry,
        };

        storage
            .erasure
            .finalize_boot_gates(highest_seq.as_u64())
            .await
            .map_err(|e| {
                ContextraError::Storage(
                    format!("Failed to finalize erasure boot gates: {e}").into(),
                )
            })?;

        // ST-18: Auto-Flush erst nach vollständigem Boot starten.
        let spawner = storage.lifetime.spawner();
        spawner.spawn(super::flush::run_flush_loop(
            storage.flush_ctx.clone(),
            Arc::clone(&storage.flush_notify),
            Arc::clone(&storage.health),
            spawner.cancel_token(),
        ));
        // `B-593`: Frist auch bei ruhendem Store.
        spawner.spawn(super::flush::run_deadline_loop(
            storage.flush_ctx.clone(),
            storage.config.compaction.check_interval,
            storage.config.compaction.tombstone_deadline,
            spawner.cancel_token(),
        ));
        // `D-98`: Reserve anlegen. Fehlt der Platz, öffnet der Store lesend statt zu scheitern.
        let filling = Arc::clone(&reserve);
        let filled = tokio::task::spawn_blocking(move || filling.refill())
            .await
            .map_err(|e| ContextraError::Storage(format!("RESERVE-Task: {e}").into()))?;
        if let Err(error) = filled {
            if !crate::lsm::ops::compaction::is_enospc_error(&error) {
                return Err(error);
            }
            tracing::warn!(%error, "Kein Platz für RESERVE, Store öffnet ReadOnlyDegraded");
            storage.pipeline.set_read_only_degraded(true).await;
        }

        // `SB-33`, `INV-ENOSPC-1`: Neuschreib-Reserve plus eine volle MemTable müssen wieder passen.
        let reserve_bytes = resolve_reserve_fallback(reserve.bytes(), storage.config.profile);
        let required_free = reserve_bytes
            .saturating_add(u64::try_from(storage.config.memtable_size_limit).unwrap_or(u64::MAX));
        spawner.spawn(super::flush::run_space_recovery(
            storage.pipeline.clone(),
            Arc::clone(&storage.config.env.free_space),
            storage.config.path.clone(),
            required_free,
            reserve,
            Arc::clone(&storage.flush_notify),
            spawner.cancel_token(),
        ));
        spawner.spawn(super::ops::segment_merge::run_merge_loop(
            storage.flush_ctx.clone(),
            spawner.cancel_token(),
        ));

        Ok(storage)
    }
}

/// Baut Katalog und Zeitindex aus den SSTables. Was ein laufender Löschauftrag verwerfen darf,
/// gilt als verworfen, auch wenn seine Bereinigung noch aussteht.
fn load_catalog_rows(
    ssts: &[Arc<SstableReader>],
    gate: &crate::erasure::gate::StoreGate,
) -> Result<(super::catalog_state::CatalogState, TimeIndex)> {
    let mut catalog = super::catalog_state::CatalogState::default();
    let mut time_index = TimeIndex::new();
    super::catalog_kv::for_each_row(
        ssts,
        |key, seq| may_drop(gate, key, seq),
        |row| match row {
            super::catalog_kv::CatalogRow::TimeIndex(entries) => entries
                .into_iter()
                .try_for_each(|(unix_ms, seq)| time_index.record(unix_ms, seq)),
            row => catalog.insert_row(row),
        },
    )?;
    Ok((catalog, time_index))
}

fn may_drop(gate: &crate::erasure::gate::StoreGate, key: &[u8], seq: u64) -> bool {
    gate.is_active()
        && gate.discard_rule(key, contextra_types::Seq(seq))
            == contextra_ports::gate::DiscardRule::MayDrop
}

const ORPHAN_OPEN_GEN_FILE: &str = ".open_gen";
const ORPHAN_RETENTION_OPENS: u64 = 2;

/// `B-579` (`#A8`): Prüft vor dem Entfernen einer verwaisten/überholten Datei auf externe
/// Hardlinks (`link_count > 1`) und persistiert den Fund in `pending-delete.list`.
async fn record_hardlink_if_any(
    io: &crate::io_seam::StoreIo,
    pending: &crate::erasure::pending::PendingDelete,
    path: &std::path::Path,
) -> Result<()> {
    match io.link_count(path).await {
        Ok(Some(links)) if links > 1 => {
            pending
                .record_external_hardlink(1)
                .await
                .map_err(ContextraError::from)?;
        }
        Ok(_) => {}
        Err(e) => {
            tracing::debug!(path = ?path, error = %e, "Open-Aufräumen: Namenszahl nicht lesbar");
        }
    }
    Ok(())
}

/// S-01: Konservative Open-Inventur für unbekannte abgeleitete Dateien.
///
/// Unbekannte Dateien werden nach `<data_dir>/orphan/g{gen:020}-{name}` verschoben statt
/// sofort gelöscht, und erst nach `ORPHAN_RETENTION_OPENS` weiteren sauberen Öffnungen entfernt.
async fn handle_orphan_derived_inventory(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    keep: &std::collections::BTreeSet<String>,
    pending: &crate::erasure::pending::PendingDelete,
) -> Result<(u64, u64)> {
    let orphan_dir = data_dir.join("orphan");
    let gen_path = orphan_dir.join(ORPHAN_OPEN_GEN_FILE);
    let prev_gen: u64 = match io.read(&gen_path).await {
        Ok(bytes) => match std::str::from_utf8(&bytes) {
            Ok(s) => match s.trim().parse::<u64>() {
                Ok(n) => n,
                Err(err) => {
                    tracing::warn!(error = %err, "S-01: orphan/.open_gen unlesbar, starte bei 0");
                    0
                }
            },
            Err(err) => {
                tracing::warn!(error = %err, "S-01: orphan/.open_gen kein UTF-8, starte bei 0");
                0
            }
        },
        Err(ContextraError::NotFound(_)) => 0,
        Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => 0,
        Err(e) => return Err(e),
    };
    let current_gen = prev_gen.saturating_add(1);

    let mut unknown = Vec::new();
    for path in io.read_dir(data_dir).await? {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if super::ops::compaction::is_derived_file(name) && !keep.contains(name) {
            unknown.push(name.to_owned());
        }
    }

    let orphan_exists = io.exists(&orphan_dir).await?;
    if unknown.is_empty() && !orphan_exists {
        return Ok((0, 0));
    }

    if !orphan_exists {
        io.create_dir_all(&orphan_dir).await?;
    }

    let mut quarantined = 0u64;
    for name in &unknown {
        let src = data_dir.join(name);
        let dst = orphan_dir.join(format!("g{current_gen:020}-{name}"));
        io.rename(&src, &dst).await?;
        quarantined = quarantined.saturating_add(1);
    }

    io.write_atomic(&gen_path, current_gen.to_string().into_bytes())
        .await?;

    let mut deleted = 0u64;
    for entry in io.read_dir(&orphan_dir).await? {
        let Some(name) = entry.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == ORPHAN_OPEN_GEN_FILE {
            continue;
        }
        if let Some((digits, _)) = name.strip_prefix('g').and_then(|rest| rest.split_once('-')) {
            if let Ok(born) = digits.parse::<u64>() {
                if current_gen.saturating_sub(born) >= ORPHAN_RETENTION_OPENS {
                    let orphan_path = orphan_dir.join(name);
                    record_hardlink_if_any(io, pending, &orphan_path).await?;
                    io.remove_file(&orphan_path).await?;
                    deleted = deleted.saturating_add(1);
                }
            }
        }
    }

    if quarantined > 0 || deleted > 0 {
        io.sync_dir(&orphan_dir).await?;
    }
    if quarantined > 0 {
        io.sync_dir(data_dir).await?;
    }
    Ok((quarantined, deleted))
}

/// Bestimmt die Soll-Reservegröße für `run_space_recovery` (`INV-ENOSPC-1`):
/// Ist `reserve_bytes == 0`, greift der profilabhängige Mindestwert aus `segments.rs`,
/// ohne Profil der bisherige Standardwert [`DEFAULT_ERASE_RESERVE_BYTES`].
///
/// [`DEFAULT_ERASE_RESERVE_BYTES`]: crate::segments::DEFAULT_ERASE_RESERVE_BYTES
pub(crate) const fn resolve_reserve_fallback(
    reserve_bytes: u64,
    profile: Option<contextra_types::DeploymentProfile>,
) -> u64 {
    if reserve_bytes != 0 {
        return reserve_bytes;
    }
    match profile {
        Some(p) => crate::segments::erase_reserve_min_bytes(p),
        None => crate::segments::DEFAULT_ERASE_RESERVE_BYTES,
    }
}

#[cfg(test)]
mod tests {
    use super::resolve_reserve_fallback;
    use contextra_types::{
        DeploymentProfile, ERASE_RESERVE_MIN_BASE, ERASE_RESERVE_MIN_EDGE, ERASE_RESERVE_MIN_MICRO,
    };

    #[test]
    fn reserve_fallback_folgt_dem_profil() {
        assert_eq!(
            resolve_reserve_fallback(0, Some(DeploymentProfile::Micro)),
            ERASE_RESERVE_MIN_MICRO
        );
        assert_eq!(
            resolve_reserve_fallback(0, Some(DeploymentProfile::Edge)),
            ERASE_RESERVE_MIN_EDGE
        );
        assert_eq!(
            resolve_reserve_fallback(0, Some(DeploymentProfile::Standard)),
            ERASE_RESERVE_MIN_BASE
        );
        assert_eq!(
            resolve_reserve_fallback(0, Some(DeploymentProfile::Regulated)),
            ERASE_RESERVE_MIN_BASE
        );
        assert_eq!(
            resolve_reserve_fallback(0, None),
            crate::segments::DEFAULT_ERASE_RESERVE_BYTES
        );
        assert_eq!(
            resolve_reserve_fallback(4096, Some(DeploymentProfile::Micro)),
            4096
        );
    }
}
