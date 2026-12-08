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
use crate::io_seam::RealFs;
use crate::manifest::{Manifest, ManifestEntry, StoreOpenKind, STORE_FORMAT_V5};
use crate::memtable::MemTable;
use crate::record::{decode_catalog_key, decode_manifest_key, decode_record_key, DocumentManifest};
use crate::sstable::{create_block_cache_with_shards, SstableReader};
use crate::time_index::TimeIndex;
use crate::txn::{SnapshotRegistry, TxBuffer};
use crate::wal::mfw5::{list_mfw5_segments, OpenReport};
use crate::wal::KeyManager;
use contextra_ports::gate::ReadGate;
use contextra_ports::{
    CommitApplier, NoopCommitApplier, ResourceBudget, ResourceTracker, SeededRng, Vfs, WalOp,
};
use contextra_sys::{classify_filesystem, SysFsClass};
use contextra_types::{
    CatalogColId, CommitSeq, ContextraError, FsClass, GenerationId, Result, TenantId, TOMBSTONE_BIT,
};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

pub(crate) use crate::util::next_temp_file_counter;

fn map_fs_class(sys: SysFsClass) -> FsClass {
    match sys {
        SysFsClass::Local => FsClass::Local,
        SysFsClass::CowWithHint => FsClass::CowWithHint,
        SysFsClass::Network => FsClass::Network,
        SysFsClass::Fuse => FsClass::Fuse,
        SysFsClass::CloudSync => FsClass::CloudSync,
        SysFsClass::FatExfat => FsClass::FatExfat,
        SysFsClass::Unknown => FsClass::Unknown,
    }
}

pub(crate) fn generate_crypto_salt_with_source(
    key_source: &dyn crate::key_source::KeyMaterialSource,
) -> Result<[u8; 32]> {
    let mut buf = [0u8; 32];
    key_source.fill_key_bytes(&mut buf)?;
    Ok(buf)
}

pub(crate) fn generate_crypto_salt() -> Result<[u8; 32]> {
    let source = crate::key_source::OsKeyMaterialSource;
    generate_crypto_salt_with_source(&source)
}

pub(crate) async fn write_salt_atomically_with_io(
    store_io: &crate::io_seam::StoreIo,
    salt_path: &std::path::Path,
    buf: &[u8; 32],
) -> Result<()> {
    store_io
        .write_atomic(salt_path, buf.to_vec())
        .await
        .map_err(|e| ContextraError::Storage(format!("Failed to write SALT file: {e}").into()))?;
    if let Some(parent) = salt_path.parent() {
        store_io.sync_dir(parent).await?;
    }
    Ok(())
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

fn absorb_recovered_kv(
    key: &[u8],
    val: &[u8],
    is_tombstone: bool,
    state: &mut super::actor::ActorCatalogSnapshot,
) {
    if let Some((tenant, name)) = decode_catalog_key(key) {
        if is_tombstone {
            state.catalog.remove(&(tenant, name));
        } else if let Ok(arr) = <[u8; 4]>::try_from(val) {
            state
                .catalog
                .insert((tenant, name), CatalogColId(u32::from_le_bytes(arr)));
        }
        return;
    }
    if let Some((tenant, col, slot)) = decode_record_key(key) {
        let gen = state
            .active_generations
            .get(&(tenant, col))
            .copied()
            .unwrap_or(GenerationId::INITIAL);
        let entry = state.next_slots.entry((tenant, col, gen)).or_insert(0);
        let next = slot.as_u32().saturating_add(1);
        if next > *entry {
            *entry = next;
        }
        return;
    }
    if let Some((tenant, col, doc_key)) = decode_manifest_key(key) {
        if is_tombstone {
            let prev = state
                .manifest_versions
                .get(&(tenant, col, doc_key.clone()))
                .map_or(0, |&(_, v)| v);
            state
                .manifest_versions
                .insert((tenant, col, doc_key), (false, prev));
        } else if let Ok(dm) = DocumentManifest::decode(val) {
            state
                .manifest_versions
                .insert((tenant, col, doc_key), (true, dm.version));
        }
        return;
    }
    if let Ok(s) = std::str::from_utf8(key) {
        if let Some(rest) = s.strip_prefix("t:") {
            if let Some((t_str, rest2)) = rest.split_once(":c:") {
                if let Some(c_str) = rest2.strip_suffix(":fp") {
                    if let (Ok(t_id), Ok(c_id)) = (t_str.parse::<u64>(), c_str.parse::<u32>()) {
                        let k = (TenantId(t_id), CatalogColId(c_id));
                        if is_tombstone {
                            state.fingerprints.remove(&k);
                        } else if val.len() >= 4 {
                            if let Some(&dim_arr) = val.first_chunk::<4>() {
                                let dim = u32::from_le_bytes(dim_arr).max(1);
                                let fp_bytes = val.get(4..).unwrap_or(&[]).to_vec();
                                state.fingerprints.insert(k, (dim, fp_bytes));
                            }
                        }
                    }
                } else if let Some(c_str) = rest2.strip_suffix(":gen") {
                    if let (Ok(t_id), Ok(c_id)) = (t_str.parse::<u64>(), c_str.parse::<u32>()) {
                        if !is_tombstone {
                            if let Ok(arr) = <[u8; 8]>::try_from(val) {
                                state.active_generations.insert(
                                    (TenantId(t_id), CatalogColId(c_id)),
                                    GenerationId(u64::from_le_bytes(arr)),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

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
        config: LsmConfig,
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

        // F1.3: Dateisystemklasse vor jedem Schreibzugriff prüfen (`SPEC §9.3`, `D-57`).
        let fs_class = map_fs_class(classify_filesystem(&config.path));
        if fs_class.is_rejected() {
            return Err(ContextraError::UnsupportedFilesystem { class: fs_class });
        }

        let vfs: Arc<dyn Vfs> = config
            .vfs
            .clone()
            .map(|s| s.vfs().clone())
            .unwrap_or_else(|| Arc::new(RealFs));

        let store_io = config
            .vfs
            .clone()
            .unwrap_or_else(|| crate::io_seam::StoreIo::new(Arc::clone(&vfs)));

        // Prüfpflicht vor jeder Mutation: Falls das Verzeichnis bereits existiert, darf kein
        // Store ohne `SALT` geöffnet werden (auch rein lesend vor D-92 Format-Check).
        let salt_path = config.path.join("SALT");
        match vfs.exists(&salt_path) {
            Ok(false) => {
                if vfs.exists(&config.path).unwrap_or(false)
                    && !directory_is_pristine(&store_io, &config.path).await?
                {
                    return Err(ContextraError::Storage(
                        "SALT file missing in non-pristine database directory".into(),
                    ));
                }
            }
            Ok(true) => {}
            Err(e) => {
                return Err(ContextraError::Storage(
                    format!("SALT nicht lesbar: {e}").into(),
                ));
            }
        }

        // D-92: Bestehendes Verzeichnis rein lesend auf `store_format = 5` prüfen BEVOR irgendein
        // Schreiben (`SALT`, `MANIFEST`, Lock, Journal) stattfindet!
        let open_kind = Manifest::inspect_store_format_v5(&config.path, &store_io).await?;

        vfs.create_dir_all(&config.path)?;
        if let Some(parent) = config.path.parent() {
            vfs.sync_dir(parent)?;
        }

        let lock_clock = contextra_ports::SystemClock::new();
        let dir_lock = super::lifetime::acquire_dir_lock(
            &config.path,
            config.durability_mode,
            config.dir_lock_wait,
            &lock_clock,
        )
        .await?;
        let lifetime = super::lifetime::StoreLifetime::new(dir_lock);

        let salt_path = config.path.join("SALT");
        let salt = match vfs.read(&salt_path) {
            Ok(buf) => {
                if buf.len() != 32 {
                    return Err(ContextraError::Storage(
                        format!("Invalid SALT length: expected 32, got {}", buf.len()).into(),
                    ));
                }
                buf
            }
            Err(ContextraError::NotFound(_)) => {
                if !directory_is_pristine(&store_io, &config.path).await? {
                    return Err(ContextraError::Storage(
                        "SALT file missing in non-pristine database directory".into(),
                    ));
                }
                let buf = generate_crypto_salt()?;
                write_salt_atomically_with_io(&store_io, &salt_path, &buf).await?;
                buf.to_vec()
            }
            Err(e) => {
                return Err(ContextraError::Storage(
                    format!("SALT nicht lesbar: {e}").into(),
                ));
            }
        };

        let key_manager = config
            .encryption_passphrase
            .as_ref()
            .map(|p| KeyManager::try_new(p, &salt).map(Arc::new))
            .transpose()?;

        let health = Arc::new(parking_lot::RwLock::new(StorageHealth::Healthy));
        let clock_arc: Arc<dyn contextra_ports::Clock> =
            Arc::new(contextra_ports::SystemClock::new());
        let clock_lock = Arc::new(parking_lot::RwLock::new(Arc::clone(&clock_arc)));
        let metrics_sink_container = Arc::new(parking_lot::RwLock::new(Arc::new(
            contextra_ports::NoopMetricsSink,
        )
            as Arc<dyn contextra_ports::MetricsSink>));

        let erasure_cfg = crate::erasure::StoreErasureConfig::for_data_dir(&config.path);
        let key_source = crate::key_source::OsKeyMaterialSource;
        let (erasure_kernel, mut erasure_boot_report) =
            crate::erasure::StoreErasureKernel::open_early(
                erasure_cfg,
                config.path.clone(),
                store_io.clone(),
                Arc::clone(&health),
                Arc::clone(&clock_lock),
                &key_source,
            )
            .await
            .map_err(|e| {
                ContextraError::Storage(format!("Erasure kernel open failed: {e}").into())
            })?;
        let erasure = Arc::new(erasure_kernel);

        let manifest_path = config.path.join("MANIFEST");
        let manifest = Arc::new(Manifest::open_with_io(&manifest_path, store_io.clone()).await?);
        if open_kind == StoreOpenKind::Fresh {
            manifest
                .append(&ManifestEntry::StoreFormat {
                    version: STORE_FORMAT_V5,
                })
                .await?;
        }

        let (
            valid_manifest_sstables,
            dead_manifest_sstables,
            wal_checkpoint_v5,
            manifest_applied_seq,
            latest_artifacts,
        ) = {
            let state = manifest.state_snapshot().await;
            let valid_set: Option<std::collections::BTreeSet<std::path::PathBuf>> =
                if matches!(open_kind, StoreOpenKind::ExistingV5 { .. }) {
                    Some(state.live().keys().map(|name| name.to_path_buf()).collect())
                } else {
                    None
                };
            let dead_set: Option<std::collections::BTreeSet<std::path::PathBuf>> =
                if matches!(open_kind, StoreOpenKind::ExistingV5 { .. }) {
                    Some(state.dead().iter().map(|name| name.to_path_buf()).collect())
                } else {
                    None
                };
            (
                valid_set,
                dead_set,
                state.wal_checkpoint_v5(),
                state.applied_seq(),
                state.latest_artifacts().clone(),
            )
        };

        let mut sst_files = Vec::new();
        let mut adopted_entries = std::collections::BTreeSet::new();
        let mut reported_orphans = Vec::new();
        let dir_entries = store_io
            .read_dir(&config.path)
            .await
            .map_err(|e| ContextraError::Storage(format!("Failed to read data dir: {e}").into()))?;

        for path in dir_entries {
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if file_name.ends_with(".tmp")
                || file_name.ends_with(".uuid")
                || path.extension().is_some_and(|ext| ext == "tmp")
                || file_name.starts_with("SALT.tmp.")
                || file_name.starts_with("MANIFEST.new.")
                || crate::io_seam::is_legacy_temp_name(file_name)
            {
                #[expect(
                    clippy::let_underscore_must_use,
                    reason = "D-93/none-is-meaning: Müll aus abgebrochenem Lauf; bleibt er liegen, wird er beim nächsten Öffnen erneut entfernt"
                )]
                let _ = store_io.remove_file(&path).await;
            } else if path.extension().is_some_and(|ext| ext == "sst") {
                if let Some(ref valid_set) = valid_manifest_sstables {
                    let path_key = std::path::Path::new(file_name);
                    if valid_set.contains(path_key) {
                        sst_files.push(path);
                    } else if dead_manifest_sstables
                        .as_ref()
                        .is_some_and(|dead_set| dead_set.contains(path_key))
                        || file_name.contains(".erase.")
                    {
                        #[expect(
                            clippy::let_underscore_must_use,
                            reason = "D-93/none-is-meaning: Müll aus abgebrochenem Lauf; bleibt er liegen, wird er beim nächsten Öffnen erneut entfernt"
                        )]
                        let _ = store_io.remove_file(&path).await;
                    } else {
                        match recovery_policy {
                            super::config::RecoveryPolicy::Fail => {
                                return Err(ContextraError::Storage(
                                    format!("UnmanifestedSstable: {:?}", path).into(),
                                ));
                            }
                            super::config::RecoveryPolicy::Adopt => {
                                adopted_entries.insert(path.clone());
                                reported_orphans.push(path.clone());
                                sst_files.push(path);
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
                } else {
                    reported_orphans.push(path.clone());
                    sst_files.push(path);
                }
            }
        }
        erasure_boot_report.orphans = reported_orphans;

        if let Some(ref valid_set) = valid_manifest_sstables {
            let present: std::collections::BTreeSet<&std::ffi::OsStr> = sst_files
                .iter()
                .filter_map(|path| path.file_name())
                .collect();
            let missing: Vec<&std::path::PathBuf> = valid_set
                .iter()
                .filter(|name| !present.contains(name.as_os_str()))
                .collect();
            if !missing.is_empty() {
                return Err(ContextraError::Storage(
                    format!(
                        "MissingSstable: MANIFEST lists {missing:?} but the files do not exist"
                    )
                    .into(),
                ));
            }
        }

        sst_files.sort();
        let block_cache = create_block_cache_with_shards(64, config.block_cache_shards);
        let mut sstables_vec = Vec::new();
        let mut max_sst_seq = 0u64;
        let mut initial_state = super::actor::ActorCatalogSnapshot::default();
        let mut adopt_batch = Vec::new();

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

            if adopted_entries.contains(&path) {
                adopt_batch.push(ManifestEntry::Add {
                    path: path.clone(),
                    max_tx: reader.metadata().max_tx_id,
                });
            }

            let raw_sst_max_seq = reader.metadata().max_seq & !TOMBSTONE_BIT;
            if raw_sst_max_seq > max_sst_seq {
                max_sst_seq = raw_sst_max_seq;
            }
            sstables_vec.push(Arc::new(reader));
        }

        sstables_vec.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);
        if !adopt_batch.is_empty() {
            manifest.append_batch(&adopt_batch).await?;
        }

        // Lade persistierten Aktor-Zustand aus dem Manifest (O(1) ohne SSTable-Volllesung).
        if let Some(ref actor_file) = latest_artifacts.actor_state_file {
            let actor_path = config.path.join(actor_file);
            let bytes = store_io.read(&actor_path).await?;
            initial_state = super::actor::ActorCatalogSnapshot::decode(&bytes)?;
        }

        let max_ram_bytes = config
            .max_ram_mb
            .saturating_mul(1024 * 1024)
            .max(256 * 1024);
        let budget_ledger = Arc::new(BudgetLedger::new(max_ram_bytes));
        let budget_config = ResourceBudget {
            memory_limit: max_ram_bytes,
        };
        let resource_tracker = Arc::new(ResourceTracker::new(budget_config));
        let replay_flush_threshold = budget_ledger.write_share_bytes().max(64 * 1024);

        // Lade persistierten TimeIndex (aus Manifest-Eintrag oder time_index.bin); Fehler nie still verwerfen.
        let mut time_index = TimeIndex::new();
        let ti_path = match latest_artifacts.time_index_file {
            Some(ref fname) => Some(config.path.join(fname)),
            None => {
                let legacy_ti = config.path.join("time_index.bin");
                if store_io.exists(&legacy_ti).await? {
                    Some(legacy_ti)
                } else {
                    None
                }
            }
        };
        if let Some(path) = ti_path {
            let ti_bytes = store_io.read(&path).await?;
            let pairs = TimeIndex::decode_raw(&ti_bytes)?;
            let decoded = pairs
                .into_iter()
                .map(|(ts, seq)| (ts, crate::manifest::wire_seq_to_commit(seq)))
                .collect();
            time_index = TimeIndex::from_decoded(decoded)?;
        }

        let wal_segments = list_mfw5_segments(&config.path)?;
        let min_replay_seg_id = wal_checkpoint_v5.map_or(0, |cp| cp.min_replay_seg_id);
        let mut current_tag = wal_checkpoint_v5.map_or([0u8; 16], |cp| cp.anchor_tag);
        let sst_hwm = crate::manifest::wire_seq_to_commit(max_sst_seq);
        let base_checkpoint_seq = wal_checkpoint_v5
            .map_or(CommitSeq::ZERO, |cp| cp.retired_hwm_seq)
            .max(manifest_applied_seq);
        let mut next_expected_seq = base_checkpoint_seq.next().unwrap_or(base_checkpoint_seq);
        let mut highest_seq = manifest_applied_seq.max(sst_hwm);

        let mut open_report = OpenReport::default();
        let mut replay_memtable = MemTable::new();
        let segment_counter = Arc::new(AtomicU64::new(0));
        let snapshot_registry = Arc::new(SnapshotRegistry::new());
        let replay_quarantine_dir = config.path.join("wal.quarantine");
        let gate = erasure.gate_ref();
        let gate_active = gate.is_active();

        let mut last_seg_info: Option<(u32, std::path::PathBuf, u64, [u8; 16])> = None;

        let effective_tail_policy =
            if matches!(recovery_policy, super::config::RecoveryPolicy::Fail) {
                crate::wal::mfw5::WalTailPolicy::Fail
            } else {
                config.wal_tail_policy
            };

        for (seg_id, seg_path) in &wal_segments {
            if *seg_id < min_replay_seg_id {
                continue;
            }
            // ST-25: Ein Absturz zwischen Anlegen des neuen Segments und dem ersten Schreiben
            // hinterlässt ein letztes Segment ohne vollständigen Header. Bestätigt wird erst
            // nach fsync von Header und Frames, also ging nichts verloren: Datei dauerhaft
            // entfernen, der Writer legt sie neu an. Nur am Ende; davor bleibt es Korruption.
            let is_last = wal_segments.last().map(|(id, _)| id) == Some(seg_id);
            if is_last && vfs.len(seg_path)? < crate::wal::mfw5::MFW5_HEADER_LEN as u64 {
                vfs.remove_file(seg_path)?;
                vfs.sync_dir(&config.path)?;
                break;
            }
            let mut reader = crate::wal::mfw5::Mfw5SegmentReader::open(
                seg_path,
                &replay_quarantine_dir,
                key_manager.as_ref(),
                effective_tail_policy,
                config.durability_mode,
                next_expected_seq,
                current_tag,
            )?;

            while let Some(batch) = reader.next_batch()? {
                // D-92: Alt-Keys im Replay strikt verweigern.
                for op in &batch.ops {
                    match op {
                        WalOp::KvPut { key, value } => {
                            if key.as_ref().starts_with(b"__tx_intent:") {
                                return Err(ContextraError::UnsupportedStoreVersion {
                                    found: "legacy __tx_intent key in WAL".into(),
                                });
                            }
                            absorb_recovered_kv(
                                key.as_ref(),
                                value.as_ref(),
                                false,
                                &mut initial_state,
                            );
                        }
                        WalOp::KvDelete { key } => {
                            if key.as_ref().starts_with(b"__tx_intent:") {
                                return Err(ContextraError::UnsupportedStoreVersion {
                                    found: "legacy __tx_intent key in WAL".into(),
                                });
                            }
                            absorb_recovered_kv(key.as_ref(), &[], true, &mut initial_state);
                        }
                        WalOp::PutRecord {
                            tenant,
                            col,
                            slot,
                            record_bytes,
                        } => {
                            let k = crate::record::record_key(*tenant, *col, *slot);
                            absorb_recovered_kv(
                                k.as_ref(),
                                record_bytes.as_ref(),
                                false,
                                &mut initial_state,
                            );
                        }
                        WalOp::PutManifest {
                            tenant,
                            col,
                            doc_key,
                            manifest_bytes,
                            ..
                        } => {
                            let k = crate::record::manifest_key(*tenant, *col, doc_key);
                            absorb_recovered_kv(
                                k.as_ref(),
                                manifest_bytes.as_ref(),
                                false,
                                &mut initial_state,
                            );
                        }
                        WalOp::PutVector { .. } | WalOp::Retire { .. } => {}
                    }
                }

                // T-APPLY-2 (`D-90`): Deterministische Invariantenverletzung stoppt Open fail-closed.
                if let Err(violation) = applier.apply_batch(&batch) {
                    return Err(ContextraError::WalApplyFailed {
                        seq: violation.seq.as_u64(),
                    });
                }

                if batch.commit_seq > base_checkpoint_seq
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
                    for op in &batch.ops {
                        match op {
                            WalOp::KvPut { key, value } => {
                                if gate.discard_rule(key.as_ref(), contextra_types::Seq(seq_val))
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
                                if gate.discard_rule(key.as_ref(), contextra_types::Seq(seq_val))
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
                            _ => apply_batch_to_memtable(
                                &replay_memtable,
                                &contextra_ports::DurableBatch {
                                    commit_seq: batch.commit_seq,
                                    commit_unix_ms: batch.commit_unix_ms,
                                    ops: vec![op.clone()],
                                    applied_bytes: 0,
                                },
                            ),
                        }
                    }
                } else {
                    apply_batch_to_memtable(&replay_memtable, &batch);
                }

                // T-APPLY-1 (`D-90`): Inkrementeller SSTable-Flush bei Budgetüberschreitung während WAL-Replay.
                if replay_memtable.size() as u64 >= replay_flush_threshold {
                    let count = segment_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let sst_path = config.path.join(format!(
                        "sst-{:020}-{:06}.sst",
                        batch.commit_seq.as_u64(),
                        count % 1_000_000
                    ));
                    let mut builder = SstableBuilder::create_with_vfs(
                        &sst_path,
                        key_manager.clone(),
                        Arc::clone(&vfs),
                    )
                    .await?
                    .with_max_seq_override(batch.commit_seq.as_u64());
                    for (k, v, seq, tx) in replay_memtable.iter() {
                        builder.add(&k, &v, seq, tx).await?;
                    }
                    builder.finish().await?;
                    let reader = SstableReader::open_with_vfs(
                        &sst_path,
                        Arc::clone(&block_cache),
                        key_manager.clone(),
                        Arc::clone(&vfs),
                    )
                    .await?;
                    manifest
                        .append(&ManifestEntry::Add {
                            path: sst_path,
                            max_tx: batch.commit_seq.as_u64(),
                        })
                        .await?;
                    sstables_vec.push(Arc::new(reader));
                    replay_memtable = MemTable::new();
                }
            }

            let (_hdr, seg_rep) = reader.finish();
            open_report.frames_replayed = open_report
                .frames_replayed
                .saturating_add(seg_rep.frames_replayed);
            open_report.wal_torn_tail_total = open_report
                .wal_torn_tail_total
                .saturating_add(seg_rep.wal_torn_tail_total);
            if seg_rep.recovered_with_loss {
                open_report.recovered_with_loss = true;
            }
            if seg_rep.wal_tail_loss.is_some() {
                open_report.wal_tail_loss = seg_rep.wal_tail_loss;
            }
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
            ));
        }

        // I-12: Replay-Ende unter retired_hwm_seq ist immer fail-stop (`WalTruncationDetected`).
        if let Some(cp) = wal_checkpoint_v5 {
            if highest_seq < cp.retired_hwm_seq {
                let mut expected = [0u8; 32];
                expected[0..8].copy_from_slice(&cp.retired_hwm_seq.as_u64().to_le_bytes());
                let mut observed = [0u8; 32];
                observed[0..8].copy_from_slice(&highest_seq.as_u64().to_le_bytes());
                return Err(ContextraError::wal_truncation_detected(expected, observed));
            }
        }

        sstables_vec.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);
        open_report.visible_seq = highest_seq;

        let remaining_mem_bytes = replay_memtable.size() as u64;
        if remaining_mem_bytes > 0 {
            budget_ledger.add_memtable_bytes(remaining_mem_bytes);
            // Replay-Daten liegen schon im RAM und dürfen nicht verworfen werden;
            // eine Budgetüberschreitung wird sichtbar gemacht statt verschluckt.
            if let Err(e) = resource_tracker.consume_memory(remaining_mem_bytes) {
                tracing::warn!(error = %e, bytes = remaining_mem_bytes, "Replay-MemTable überschreitet das Speicherbudget");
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

        let catalog_mutex = Arc::new(crate::lsm::lock_order::OrderedMutex::new(
            crate::lsm::lock_order::RANK_CATALOG_MUTEX,
            (),
        ));
        let mut compaction_engine_builder = CompactionEngine::new(
            config.compaction.clone(),
            Arc::clone(&snapshot_registry),
            Arc::clone(&block_cache),
            key_manager.clone(),
            Arc::clone(&resource_tracker),
            Some(Arc::clone(&manifest)),
        )
        .with_catalog_mutex(Arc::clone(&catalog_mutex))
        .with_spawner(lifetime.spawner())
        .with_pressure_rx(pressure_rx.clone())
        .with_vfs(Arc::clone(&vfs))
        .with_erase_filter(
            Arc::clone(erasure.gate_ref()),
            erasure.global_collapse_handle(),
        )
        .with_pending_delete(Arc::clone(erasure.pending_ref()));

        if let Some(mo) = merge_operator {
            compaction_engine_builder = compaction_engine_builder.with_merge_operator(mo);
        }
        let compaction_engine = Arc::new(compaction_engine_builder);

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
        let sealed_wal_paths = Arc::new(tokio::sync::Mutex::new(Vec::new()));

        let (
            active_seg_id,
            active_seg_path,
            active_seg_offset,
            active_header_written,
            initial_prev_tag,
        ) = match last_seg_info {
            Some((seg_id, seg_path, valid_end_offset, last_tag)) => {
                (seg_id, seg_path, valid_end_offset, true, last_tag)
            }
            None => {
                let seg_id = min_replay_seg_id.max(1);
                let seg_path = config.path.join(format!("wal_{:06}.wal", seg_id));
                (seg_id, seg_path, 0, false, current_tag)
            }
        };

        let max_segment_bytes = u64::try_from(config.memtable_size_limit)
            .unwrap_or(64 * 1024 * 1024)
            .max(64 * 1024);

        let pipeline = Mfw5PipelineHandle::spawn(ActorInit {
            data_dir: config.path.clone(),
            durability_mode: config.durability_mode,
            max_segment_bytes,
            key_manager: key_manager.clone(),
            clock: Arc::clone(&clock_arc),
            rng: Arc::new(SeededRng::from_entropy()),
            applier,
            state: Arc::clone(&state),
            snapshots: Arc::clone(&snapshot_registry),
            budget: Arc::clone(&budget_ledger),
            initial_seq: highest_seq,
            initial_time_index: time_index,
            active_seg_id,
            active_seg_path,
            active_seg_offset,
            active_header_written,
            initial_prev_tag,
            initial_catalog: initial_state.catalog,
            initial_fingerprints: initial_state.fingerprints,
            initial_manifest_versions: initial_state.manifest_versions,
            initial_next_slots: initial_state.next_slots,
            initial_active_generations: initial_state.active_generations,
            spawner: lifetime.spawner(),
            #[cfg(feature = "fault-injection")]
            faults: crate::wal::WalFaults::default(),
        })?;

        let tx_buffer = TxBuffer::new_with_config(16, config.tx_timeout);
        let wal_anchor = Arc::new(parking_lot::Mutex::new((
            min_replay_seg_id,
            wal_checkpoint_v5.map_or([0u8; 16], |cp| cp.anchor_tag),
        )));

        erasure.attach_deps(crate::erasure::purge_lsm::StoreDeps {
            data_dir: config.path.clone(),
            io: store_io.clone(),
            key_manager: key_manager.clone(),
            state: Arc::clone(&state),
            sstables: Arc::clone(&sstables),
            pipeline: pipeline.clone(),
            snapshot_registry: Arc::clone(&snapshot_registry),
            manifest: Arc::clone(&manifest),
            block_cache: Arc::clone(&block_cache),
            budget: Arc::clone(&resource_tracker),
            flush_mutex: Arc::clone(&flush_mutex),
            catalog_mutex: Arc::clone(&catalog_mutex),
            sealed_wal_paths: Arc::clone(&sealed_wal_paths),
            wal_anchor: Arc::clone(&wal_anchor),
            segment_counter: Arc::clone(&segment_counter),
            quarantine_retention: config.quarantine_retention,
            spawner: lifetime.spawner(),
        });

        let storage = Self {
            config,
            key_manager,
            state,
            sstables,
            tx_buffer,
            budget: resource_tracker,
            block_cache,
            pipeline,
            open_report,
            snapshot_registry,
            pins,
            compaction_engine,
            manifest,
            flush_notify,
            health,
            flush_mutex,
            catalog_mutex,
            sealed_wal_paths,
            wal_anchor,
            lifetime,
            closed: std::sync::atomic::AtomicBool::new(false),
            close_outcome: tokio::sync::OnceCell::new(),
            segment_counter,
            pressure_rx,
            clock: clock_lock,
            metrics_sink: metrics_sink_container,
            erasure,
            erasure_boot_report,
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

        Ok(storage)
    }
}
