//! Physisches Entfernen im LSM-Store: MemTable-Retain, Erase-Compaction, WAL-Schnitt,
//! PrivilegedRead und Store-Scanner (§7).

use crate::compaction::retain_key_versions_with_horizon;
use crate::erasure::filter::{CollapseMap, Decision, EraseFilter};
use crate::erasure::gate::{scope_contains, StoreGate};
use crate::erasure::journal::JournalRecord;
use crate::erasure::pending::PendingDelete;
use crate::io_seam::StoreIo;
use crate::lsm::guard::LsmState;
use crate::manifest::{Manifest, ManifestEntry};
use crate::sstable::{BlockCache, SstableBuilder, SstableReader};
use crate::txn::SnapshotRegistry;
use crate::wal::KeyManager;
use bytes::Bytes;
use contextra_ports::erasure::{
    IoClass, KeyPattern, KeyScope, PrivilegedRead, PurgeCx, ResolvedScope, Verdict,
};
use contextra_ports::scanner::{LayerScanner, ScanSession, WitnessLayer};
use contextra_ports::{BoxFuture, ResourceTracker};
use contextra_types::{
    ContextraError, Cursor, ErasureError, ErasureId, LayerErrorKind, RequestContext, TOMBSTONE_BIT,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Gemeinsame, zyklenfreie Abhängigkeiten des Erasure-Kernels auf die Store-Interna.
#[derive(Clone)]
pub(crate) struct StoreDeps {
    pub data_dir: PathBuf,
    pub io: StoreIo,
    pub key_manager: Option<Arc<KeyManager>>,
    pub state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    pub sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    pub pipeline: crate::lsm::actor::Mfw5PipelineHandle,
    pub snapshot_registry: Arc<SnapshotRegistry>,
    pub manifest: Arc<Manifest>,
    pub block_cache: Arc<BlockCache>,
    pub budget: Arc<ResourceTracker>,
    pub flush_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    pub catalog_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    pub sealed_wal_paths: Arc<Mutex<Vec<PathBuf>>>,
    pub wal_anchor: Arc<parking_lot::Mutex<(u32, [u8; 16])>>,
    pub segment_counter: Arc<std::sync::atomic::AtomicU64>,
    pub quarantine_retention: std::time::Duration,
    /// Gestagete SSTs eines laufenden Generationswechsels (WPS-10).
    pub staged_ssts: Arc<crate::lsm::ops::cutover::StagedSsts>,
    /// Spawner für abbruchsichere Commit-Abschnitte.
    pub spawner: crate::lsm::lifetime::StoreSpawner,
}

/// Wartet auf einen abbruchsicheren Commit-Abschnitt.
pub(crate) async fn finish<T>(
    handle: tokio::task::JoinHandle<Result<T, ErasureError>>,
) -> Result<T, ErasureError> {
    handle
        .await
        .map_err(|e| ErasureError::Io(format!("erasure commit task failed: {e}")))?
}

/// Ersetzt (`Some`) bzw. entfernt (`None`) `old` in Manifest und Reader-Liste und entsorgt
/// die alte Datei. `false`, wenn `old` inzwischen nicht mehr aktiv ist.
///
/// `catalog_mutex` wird bis nach der Entsorgung gehalten: Ein nachfolgender Tick sieht den
/// Tausch damit erst, wenn die alte Datei gelöscht oder in der Pending-Liste vermerkt ist.
pub(crate) async fn commit_swap(
    deps: StoreDeps,
    pending: Arc<PendingDelete>,
    old: Arc<SstableReader>,
    replacement: Option<(PathBuf, Arc<SstableReader>)>,
) -> Result<bool, ErasureError> {
    let _catalog = deps.catalog_mutex.lock().await;
    let Some(pos) = deps
        .sstables
        .read()
        .await
        .iter()
        .position(|current| Arc::ptr_eq(current, &old))
    else {
        return Ok(false);
    };
    let old_path = old.file_path().to_path_buf();
    let entry = match &replacement {
        Some((added, _)) => ManifestEntry::Replace {
            removed: vec![old_path.clone()],
            added: added.clone(),
            added_max_tx: old.metadata().max_tx_id,
        },
        None => ManifestEntry::Remove {
            path: old_path.clone(),
        },
    };
    deps.manifest
        .append(&entry)
        .await
        .map_err(|e| ErasureError::Io(e.to_string()))?;
    {
        let mut ssts = deps.sstables.write().await;
        match replacement {
            Some((_, reader)) => {
                if let Some(slot) = ssts.get_mut(pos) {
                    *slot = reader;
                }
            }
            None => {
                ssts.remove(pos);
            }
        }
    }
    deps.block_cache.evict_file(old.file_id());
    let uuid_sidecar = PathBuf::from(format!("{}.uuid", old_path.display()));
    pending
        .remove_after_commit(&[old_path, uuid_sidecar])
        .await?;
    Ok(true)
}

/// Entfernt alle vom `EraseFilter` verworfenen Versionen aus der aktiven und allen
/// unveränderlichen MemTables und gibt das Speicherbudget frei (§7.1).
pub(crate) async fn purge_memtables(deps: &StoreDeps, filter: &EraseFilter) -> (u64, u64) {
    let (active, immutables) = {
        let st = deps.state.read().await;
        (Arc::clone(&st.memtable), st.immutable_memtables.clone())
    };

    let mut total_dropped = 0u64;
    let mut total_freed = 0u64;

    let (d, f) =
        active.retain(|k, raw_seq, tomb| filter.decide(k, raw_seq, tomb) == Decision::Drop);
    total_dropped = total_dropped.saturating_add(d);
    total_freed = total_freed.saturating_add(f);

    for mt in &immutables {
        let (d, f) =
            mt.retain(|k, raw_seq, tomb| filter.decide(k, raw_seq, tomb) == Decision::Drop);
        total_dropped = total_dropped.saturating_add(d);
        total_freed = total_freed.saturating_add(f);
    }

    if total_freed > 0 {
        deps.budget.release_memory(total_freed);
        // `SB-32`: `retain` verkleinert die MemTable, der spätere Flush gibt nur den Rest frei.
        deps.pipeline.budget().release_memtable_bytes(total_freed);
    }

    (total_dropped, total_freed)
}

fn sstable_overlaps_filter(
    sst: &SstableReader,
    scope: &ResolvedScope,
    collapse: &CollapseMap,
) -> bool {
    let first = sst.first_key().as_ref();
    let last = sst.last_key().as_ref();
    if crate::erasure::gate::scope_touches_sstable(&scope.keys, sst) {
        return true;
    }
    collapse
        .range::<[u8], _>((
            std::ops::Bound::Included(first),
            std::ops::Bound::Included(last),
        ))
        .next()
        .is_some()
}

/// Job-Parameter eines Erase-Compaction-Ticks (gebündelt, `clippy::too_many_arguments`).
#[derive(Clone, Copy)]
pub(crate) struct CompactTickJob<'a> {
    pub id: ErasureId,
    pub scope: &'a ResolvedScope,
    pub filter: &'a EraseFilter,
    pub collapse: &'a CollapseMap,
    pub reserve_bytes: u64,
    pub attempt: u32,
}

/// Führt einen wiederaufnehmbaren Tick der Erase-Compaction über die SSTables aus (§7.3).
///
/// Liefert `(next_cursor, units_committed, bytes_freed)`.
/// `next_cursor == None` bedeutet, dass alle SSTable-Kandidaten für diesen Tick-Durchlauf fertig sind.
pub(crate) async fn erase_compact_tick(
    deps: &StoreDeps,
    job: CompactTickJob<'_>,
    cx: &PurgeCx<'_>,
    pending: &Arc<PendingDelete>,
    journal: &crate::lsm::lock_order::OrderedMutex<crate::erasure::KernelState>,
) -> Result<(Option<Cursor>, u64, u64), ErasureError> {
    crate::lsm::lock_order::operation(async move {
        let CompactTickJob {
            id,
            scope,
            filter,
            collapse,
            reserve_bytes,
            attempt,
        } = job;
        // Unter `catalog_mutex`: wartet einen noch laufenden Tausch eines abgebrochenen Ticks ab.
        let all_ssts = {
            let _catalog = deps.catalog_mutex.lock().await;
            deps.sstables.read().await.clone()
        };
        let mut candidates: Vec<Arc<SstableReader>> = all_ssts
            .into_iter()
            .filter(|sst| sstable_overlaps_filter(sst, scope, collapse))
            .collect();

        // Deterministische Sortierung nach Dateipfad (bzw. .uuid-Name) für Cursor-Wiederaufnahme (§7.3.2).
        candidates.sort_by(|a, b| a.file_path().cmp(b.file_path()));

        // Ungültiger Cursor: Purge beginnt von vorn; das ist idempotent und damit sicher.
        #[expect(clippy::disallowed_methods, reason = "D-93/none-is-meaning: kein lesbarer Cursor heißt Neustart des idempotenten Purge")]
        let resume_after = cx
            .cursor
            .as_ref()
            .and_then(|c| std::str::from_utf8(c.as_bytes()).ok())
            .map(str::to_string);

        if let Some(ref after_name) = resume_after {
            candidates.retain(|sst| {
                let name = sst
                    .file_path()
                    .file_name()
                    .map_or(std::borrow::Cow::Borrowed(""), |n| n.to_string_lossy());
                name.as_ref() > after_name.as_str()
            });
        }

        if candidates.is_empty() {
            return Ok((None, 0, 0));
        }

        // Platz-Preflight vor dem ersten Tick (§7.3.6).
        if cx.cursor.is_none() {
            let total_candidate_bytes: u64 =
                candidates.iter().map(|s| s.metadata().file_size).sum();
            let required = total_candidate_bytes.saturating_add(reserve_bytes);
            if let Ok(avail) = contextra_sys::available_space(&deps.data_dir) {
                if avail < required {
                    return Err(ErasureError::InsufficientSpace {
                        needed: required,
                        available: avail,
                    });
                }
            }
        }

        let max_units = cx.max_units.max(1);
        let mut units_committed = 0u64;
        let mut bytes_freed = 0u64;
        let mut last_cursor_name: Option<String> = None;

        for (idx, sst) in candidates.iter().enumerate() {
            if idx >= max_units {
                break;
            }
            if cx.cancel.is_cancelled() {
                return Err(ErasureError::Cancelled);
            }

            let old_path = sst.file_path().to_path_buf();
            let old_size = sst.metadata().file_size;
            let old_name = old_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| "sst".to_string());

            cx.budget.acquire(IoClass::Erase, old_size).await?;

            // Der Ersatzname trägt die Purge-Folge nicht weiter (sonst wächst er je Durchlauf
            // um ~18 Bytes bis `ENAMETOOLONG`, scale-100k Erase). Kollisionen nach einem
            // Neustart (Zähler beginnt bei 0) werden durch Weiterzählen vermieden.
            let pending_names = pending.snapshot_entries().await?;
            let final_path = loop {
                let count = deps.segment_counter.fetch_add(1, Ordering::Relaxed);
                let name = erase_replacement_name(&old_name, count);
                let path = deps.data_dir.join(&name);
                if !pending_names.contains(&name)
                    && !deps
                        .io
                        .exists(&path)
                        .await
                        .map_err(|e| ErasureError::Io(e.to_string()))?
                {
                    break path;
                }
            };
            let final_name = final_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .ok_or_else(|| ErasureError::Io("Ersatz-SSTable ohne Dateinamen".to_string()))?;
            let tmp_name = crate::sstable::temp_file_name(&final_name);
            let tmp_path = deps.data_dir.join(&tmp_name);

            // Journal: TempFile vor Erstellung (§7.3.3.2)
            {
                let mut ks = journal.lock().await;
                ks.journal
                    .append_batch(&[JournalRecord::TempFile {
                        id,
                        path: tmp_name.clone(),
                    }])
                    .await?;
            }

            let mut builder = SstableBuilder::create_with_vfs(
                &final_path,
                deps.key_manager.clone(),
                Arc::clone(deps.io.vfs()),
            )
            .await
            .map_err(|e| ErasureError::Io(e.to_string()))?
            .with_max_seq_override(sst.metadata().max_seq)
            .with_max_tx_override(sst.metadata().max_tx_id);

            let mut stream = sst
                .stream()
                .await
                .map_err(|e| ErasureError::Io(e.to_string()))?;
            let mut kept_count = 0u64;
            let mut dropped_count = 0u64;

            while let Some((k, v, seq, tx)) = stream
                .next_entry()
                .await
                .map_err(|e| ErasureError::Io(e.to_string()))?
            {
                let raw_seq = seq & !TOMBSTONE_BIT;
                let tomb = (seq & TOMBSTONE_BIT) != 0;
                if filter.decide(k.as_ref(), raw_seq, tomb) == Decision::Drop {
                    dropped_count = dropped_count.saturating_add(1);
                } else {
                    builder
                        .add(k.as_ref(), v.as_ref(), seq, tx)
                        .await
                        .map_err(|e| ErasureError::Io(e.to_string()))?;
                    kept_count = kept_count.saturating_add(1);
                }
            }

            if dropped_count == 0 {
                // Keine Änderung: Ausgabe verwerfen, F gilt als sauber (§7.3.3.4).
                drop(builder);
                let _rm = deps.io.remove_file(&tmp_path).await;
                last_cursor_name = Some(old_name);
                continue;
            }

            if kept_count == 0 {
                // Leeres Ergebnis: Ausgabe verwerfen, Manifest Remove{F} (§7.3.3.5).
                drop(builder);
                let _rm = deps.io.remove_file(&tmp_path).await;

                let committed = finish(deps.spawner.run_to_completion(commit_swap(
                    deps.clone(),
                    Arc::clone(pending),
                    Arc::clone(sst),
                    None,
                )))
                .await?;
                if committed {
                    units_committed = units_committed.saturating_add(1);
                    bytes_freed = bytes_freed.saturating_add(old_size);
                }
                last_cursor_name = Some(old_name);
                continue;
            }

            // Regulärer 1:1-Ersatz (§7.3.3.6 - 3.7).
            // `SstableBuilder::finish()` benennt atomar nach `final_path` um (inkl. File-Key-Bindung).
            let meta = builder
                .finish()
                .await
                .map_err(|e| ErasureError::Io(e.to_string()))?;
            let _rm_tmp = deps.io.remove_file(&tmp_path).await;

            let new_reader = Arc::new(
                SstableReader::open_with_vfs(
                    &final_path,
                    Arc::clone(&deps.block_cache),
                    deps.key_manager.clone(),
                    Arc::clone(deps.io.vfs()))
                .await
                .map_err(|e| ErasureError::Io(e.to_string()))?,
            );
            // ST-00b: Der 1:1-Ersatz verwirft keine Versionen, erbt aber den Horizont.
            new_reader.raise_history_floor(sst.history_floor());

            let committed = finish(deps.spawner.run_to_completion(commit_swap(
                deps.clone(),
                Arc::clone(pending),
                Arc::clone(sst),
                Some((final_path.clone(), new_reader)),
            )))
            .await?;

            if !committed {
                // Konkurrenz mit regulärer Compaction (R3): Ausgabe löschen, nächster Durchlauf.
                // Über die dauerhafte Liste: Bliebe die Kopie liegen, sähe sie kein Scanner und
                // eine spätere Löschung ihrer Datensätze wäre unvollständig.
                pending
                    .remove_after_commit(std::slice::from_ref(&final_path))
                    .await?;
                last_cursor_name = Some(old_name);
                continue;
            }

            units_committed = units_committed.saturating_add(1);
            bytes_freed = bytes_freed.saturating_add(old_size.saturating_sub(meta.file_size));

            // StoreProgress nur nach erfolgreichem Manifest-Commit (§7.3.3.9).
            let cursor_bytes = old_name.as_bytes().to_vec();
            if cursor_bytes.len() <= Cursor::MAX_LEN {
                let mut ks = journal.lock().await;
                ks.journal
                    .append_batch(&[JournalRecord::StoreProgress {
                        id,
                        phase: 2,
                        cursor: cursor_bytes,
                        units_done: units_committed,
                        bytes_freed,
                        attempt,
                    }])
                    .await?;
            }

            last_cursor_name = Some(old_name);
        }

        let more_remaining = candidates.len() > max_units;
        let next_cursor = if more_remaining {
            match last_cursor_name {
                Some(name) => Some(Cursor::new(name.into_bytes())?),
                None => None,
            }
        } else {
            None
        };

        Ok((next_cursor, units_committed, bytes_freed))
    })
    .await
}

/// Führt den WAL-Schnitt aus: Memtable-Retain, erzwungene Rotation / gefilterter Flush,
/// Entfernen aller versiegelten WAL-Segmente über `PendingDelete` (§7.4).
///
/// `erased` nennt den bereinigten Bereich, dessen ausgeblendete Quellen der Katalog vergisst.
/// Ohne ihn ist es der Schnitt vor der Bereinigung: Er schreibt nur den Stand fest.
pub(crate) async fn erase_wal_cut(
    deps: &StoreDeps,
    gate: &Arc<StoreGate>,
    filter: &EraseFilter,
    erased: Option<&KeyScope>,
    pending: &Arc<PendingDelete>,
) -> Result<(u64, u64), ErasureError> {
    // Als Ganzes abbruchsicher: Rotation, Flush, Manifest-`Add` und Entsorgung ändern
    // Platte und Speicher gemeinsam.
    let owned = deps.clone();
    let gate = Arc::clone(gate);
    let filter = filter.clone();
    let erased = erased.cloned();
    let pending = Arc::clone(pending);
    finish(deps.spawner.run_to_completion(async move {
        erase_wal_cut_inner(&owned, &gate, &filter, erased, &pending).await
    }))
    .await
}

async fn erase_wal_cut_inner(
    deps: &StoreDeps,
    gate: &StoreGate,
    filter: &EraseFilter,
    erased: Option<KeyScope>,
    pending: &PendingDelete,
) -> Result<(u64, u64), ErasureError> {
    crate::lsm::lock_order::operation(async move {
        let (dropped, freed) = purge_memtables(deps, filter).await;

        let _flush_lock = deps.flush_mutex.lock().await;
        // Q2: Der Schnitt entfernt WAL-Segmente bis `cut_seq`. Die Sichten dieses Bereichs
        // müssen deshalb wie bei einem normalen Flush in Segmente (Delta seit dem letzten
        // Segmentstand); gesperrte Slots ohne Nutzdaten (`D-99`). Ohne das fehlten sie nach einem
        // Absturz vor dem nächsten Flush still (`I-STO-8`).
        let chain_base =
            crate::lsm::ops::compaction::ChainBase::from_manifest(&deps.manifest).await;
        let views = chain_base.view_freeze();
        let barrier = match erased {
            Some(erased) => deps.pipeline.flush_barrier_erasing(views, erased).await,
            None => deps.pipeline.flush_barrier(views).await,
        }
        .map_err(|e| ErasureError::Io(e.to_string()))?;

        if let Some(ref sealed) = barrier.sealed_wal_path {
            deps.sealed_wal_paths.lock().await.push(sealed.clone());
        }

        let to_flush = {
            let st = deps.state.read().await;
            st.immutable_memtables.clone()
        };

        let mut manifest_entries = Vec::new();
        let mut written_sst: Option<(PathBuf, Arc<SstableReader>)> = None;

        if !to_flush.is_empty() {
            let floor_seq = deps.snapshot_registry.min_active_seqno();
            let mut key_map: BTreeMap<Bytes, Vec<(Bytes, u64, u64)>> = BTreeMap::new();
            for mt in &to_flush {
                for (k, v, seq, tx) in mt.iter() {
                    let raw_seq = seq & !TOMBSTONE_BIT;
                    let tomb = (seq & TOMBSTONE_BIT) != 0;
                    if filter.decide(k.as_ref(), raw_seq, tomb) == Decision::Keep {
                        key_map.entry(k).or_default().push((v, seq, tx));
                    }
                }
            }

            if !key_map.is_empty() {
                let pending_names = pending.snapshot_entries().await?;
                let sst_path = loop {
                    let count = deps.segment_counter.fetch_add(1, Ordering::Relaxed);
                    let name = format!(
                        "sst-{:020}-{:06}.sst",
                        barrier.cut_seq.as_u64(),
                        count % 1_000_000
                    );
                    let path = deps.data_dir.join(&name);
                    if !pending_names.contains(&name)
                        && !deps
                            .io
                            .exists(&path)
                            .await
                            .map_err(|e| ErasureError::Io(e.to_string()))?
                    {
                        break path;
                    }
                };

                let mut builder = SstableBuilder::create_with_vfs(
                    &sst_path,
                    deps.key_manager.clone(),
                    Arc::clone(deps.io.vfs()),
                )
                .await
                .map_err(|e| ErasureError::Io(e.to_string()))?
                .with_max_seq_override(barrier.cut_seq.as_u64());

                let mut history_floor = 0u64;
                for (k, mut versions) in key_map {
                    versions.reverse();
                    versions.sort_by(|a, b| (b.1 & !TOMBSTONE_BIT).cmp(&(a.1 & !TOMBSTONE_BIT)));
                    let (retained, dropped) =
                        retain_key_versions_with_horizon(versions, |(_, s, _)| *s, floor_seq);
                    history_floor = history_floor.max(dropped);
                    for (v, s, tx) in retained {
                        builder
                            .add(&k, &v, s, tx)
                            .await
                            .map_err(|e| ErasureError::Io(e.to_string()))?;
                    }
                }

                builder
                    .finish()
                    .await
                    .map_err(|e| ErasureError::Io(e.to_string()))?;

                let reader = SstableReader::open_with_vfs(
                    &sst_path,
                    Arc::clone(&deps.block_cache),
                    deps.key_manager.clone(),
                    Arc::clone(deps.io.vfs()),
                )
                .await
                .map_err(|e| ErasureError::Io(e.to_string()))?;
                reader.raise_history_floor(history_floor);

                manifest_entries.push(ManifestEntry::Add {
                    path: sst_path.clone(),
                    max_tx: barrier.cut_seq.as_u64(),
                });
                written_sst = Some((sst_path, Arc::new(reader)));
            }
        }

        let artifacts = crate::lsm::ops::compaction::write_fused_artifacts(
            deps,
            gate,
            pending,
            barrier.cut_seq,
            &barrier.time_index_bytes,
            &barrier.actor_state_bytes,
            &barrier.frozen_views,
            &chain_base,
        )
        .await
        .map_err(|e| ErasureError::Io(e.to_string()))?;

        let sst_files: Vec<PathBuf> = written_sst.iter().map(|(p, _)| p.clone()).collect();
        manifest_entries.push(ManifestEntry::WalCheckpointV5(barrier.wal_checkpoint));
        manifest_entries.push(ManifestEntry::FusedFlush {
            applied_seq: barrier.cut_seq,
            sst_files,
            artifacts,
        });

        {
            let _catalog = deps.catalog_mutex.lock().await;
            deps.manifest
                .append_batch(&manifest_entries)
                .await
                .map_err(|e| ErasureError::Io(e.to_string()))?;

            *deps.wal_anchor.lock() = (
                barrier.wal_checkpoint.min_replay_seg_id,
                barrier.wal_checkpoint.anchor_tag,
            );

            let mut st = deps.state.write().await;
            let mut ssts = deps.sstables.write().await;
            st.immutable_memtables
                .retain(|mt| !to_flush.iter().any(|tf| Arc::ptr_eq(mt, tf)));
            if let Some((_, reader)) = written_sst {
                ssts.push(reader);
                ssts.sort_by_key(|s| s.metadata().max_seq & !TOMBSTONE_BIT);
            }
        }

        let paths_to_delete: Vec<PathBuf> = deps.sealed_wal_paths.lock().await.drain(..).collect();
        if !paths_to_delete.is_empty() {
            pending.remove_after_commit(&paths_to_delete).await?;
        }

        let bytes_freed: u64 = to_flush.iter().map(|mt| mt.size() as u64).sum();
        deps.budget.release_memory(bytes_freed);
        deps.pipeline.budget().release_memtable_bytes(bytes_freed);

        // `B-571`: Ältere Katalog- und Zeitindex-Stände tragen noch gelöschte Schlüssel.
        let keep = crate::lsm::ops::compaction::derived_artifact_names(
            deps.manifest.state_snapshot().await.latest_artifacts(),
        );
        crate::lsm::ops::compaction::cleanup_obsolete_artifacts(
            &deps.io,
            &deps.data_dir,
            &keep,
            barrier.wal_checkpoint.min_replay_seg_id,
            pending,
        )
        .await
        .map_err(|e| ErasureError::Io(e.to_string()))?;

        Ok((dropped, freed))
    })
    .await
}

/// Gate-umgehender Leser für aktive Layer-Purger, strikt auf den Scope beschränkt (§7.7).
pub(crate) struct StorePrivilegedReader {
    deps: StoreDeps,
    scope: Arc<ResolvedScope>,
    sealed: Arc<AtomicBool>,
}

impl StorePrivilegedReader {
    pub fn new(deps: StoreDeps, scope: Arc<ResolvedScope>, sealed: Arc<AtomicBool>) -> Self {
        Self {
            deps,
            scope,
            sealed,
        }
    }

    fn scope_err() -> ErasureError {
        ErasureError::Layer {
            layer: "store".to_string(),
            kind: LayerErrorKind::ScopeViolation,
        }
    }

    fn check_prefix_in_scope(&self, prefix: &[u8]) -> bool {
        self.scope.keys.rules().iter().any(|(pat, verdict)| {
            *verdict == Verdict::In
                && match pat {
                    KeyPattern::Prefix(p) => prefix.starts_with(p.as_slice()),
                    KeyPattern::Exact(e) => e.as_slice() == prefix,
                }
        })
    }
}

impl PrivilegedRead for StorePrivilegedReader {
    fn get<'a>(&'a self, raw_key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>, ErasureError>> {
        Box::pin(async move {
            if self.sealed.load(Ordering::Acquire) {
                return Err(Self::scope_err());
            }
            if !scope_contains(&self.scope.keys, raw_key) {
                return Err(Self::scope_err());
            }

            let seq_no = self.deps.pipeline.visible_seq_u64();
            let snapshot_tx = seq_no;

            let (memtable, immutables) = {
                let st = self.deps.state.read().await;
                (Arc::clone(&st.memtable), st.immutable_memtables.clone())
            };

            if let Some((val, seq, _tx)) = memtable.get_at_seq(raw_key, seq_no, snapshot_tx) {
                return Ok(if (seq & TOMBSTONE_BIT) != 0 {
                    None
                } else {
                    Some(val)
                });
            }
            for mt in immutables.iter().rev() {
                if let Some((val, seq, _tx)) = mt.get_at_seq(raw_key, seq_no, snapshot_tx) {
                    return Ok(if (seq & TOMBSTONE_BIT) != 0 {
                        None
                    } else {
                        Some(val)
                    });
                }
            }

            let ssts = self.deps.sstables.read().await.clone();
            for sst in ssts.iter().rev() {
                if let Some((val, seq, _tx)) = sst
                    .get_at(raw_key, seq_no, snapshot_tx)
                    .await
                    .map_err(|e| ErasureError::Io(e.to_string()))?
                {
                    return Ok(if (seq & TOMBSTONE_BIT) != 0 {
                        None
                    } else {
                        Some(val)
                    });
                }
            }

            Ok(None)
        })
    }

    fn scan_prefix<'a>(
        &'a self,
        prefix: &'a [u8],
        after: Option<&'a [u8]>,
        limit: usize,
    ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>, ErasureError>> {
        Box::pin(async move {
            if self.sealed.load(Ordering::Acquire) {
                return Err(Self::scope_err());
            }
            if !self.check_prefix_in_scope(prefix) {
                return Err(Self::scope_err());
            }
            let capped = limit.min(1024);
            if capped == 0 {
                return Ok(Vec::new());
            }

            let snapshot_tx = self.deps.pipeline.visible_seq_u64();
            let mut merged: BTreeMap<Bytes, (Bytes, u64)> = BTreeMap::new();

            let ssts = self.deps.sstables.read().await.clone();
            for sst in &ssts {
                let entries = sst
                    .scan_prefix(prefix)
                    .await
                    .map_err(|e| ErasureError::Io(e.to_string()))?;
                for (k, v, seq, tx) in entries {
                    if tx <= snapshot_tx || tx >= contextra_types::TxId::INTERNAL_BASE {
                        let raw_seq = seq & !TOMBSTONE_BIT;
                        let entry = merged.entry(k).or_insert_with(|| (v.clone(), seq));
                        if raw_seq > (entry.1 & !TOMBSTONE_BIT) {
                            *entry = (v, seq);
                        }
                    }
                }
            }

            let (active, immutables) = {
                let st = self.deps.state.read().await;
                (Arc::clone(&st.memtable), st.immutable_memtables.clone())
            };
            for mt in immutables.iter().chain(std::iter::once(&active)) {
                mt.scan_prefix_into(
                    prefix,
                    snapshot_tx,
                    contextra_types::TxId::new(snapshot_tx),
                    &mut merged,
                );
            }

            let mut out = Vec::new();
            for (k, (v, seq)) in merged {
                if (seq & TOMBSTONE_BIT) != 0 {
                    continue;
                }
                if let Some(after_k) = after {
                    if k.as_ref() <= after_k {
                        continue;
                    }
                }
                if !scope_contains(&self.scope.keys, k.as_ref()) {
                    continue;
                }
                out.push((k, v));
                if out.len() >= capped {
                    break;
                }
            }
            Ok(out)
        })
    }
}

/// Store-interner Verifikations-Scanner für `StoreErasureKernel::store_scanners()` (§7.8, K-51).
pub(crate) struct KernelStoreScanner {
    layer: WitnessLayer,
    deps: StoreDeps,
    /// Treffer-Prädikat; Scan und Positivkontrolle nutzen dasselbe (KA-01).
    detect: fn(&contextra_ports::erasure::KeyScope, &[u8]) -> bool,
}

impl KernelStoreScanner {
    pub fn new(layer: WitnessLayer, deps: StoreDeps) -> Self {
        Self {
            layer,
            deps,
            detect: scope_contains,
        }
    }

    /// Testhilfe: ersetzt das Treffer-Prädikat, z. B. durch einen blinden Scanner.
    #[cfg(test)]
    pub(crate) fn with_detector(
        mut self,
        detect: fn(&contextra_ports::erasure::KeyScope, &[u8]) -> bool,
    ) -> Self {
        self.detect = detect;
        self
    }

    /// Positivkontrolle (KA-01): Dasselbe Treffer-Prädikat wie im Scan muss einen bekannten
    /// Schlüssel erkennen, wenn er im Scope steht. Bevorzugt ein im Scan wirklich besuchter
    /// Schlüssel (prüft Iteration und Prädikat); ist die Schicht leer, ein fester Kontrollschlüssel.
    /// Ein blinder Scanner besteht nicht, also entsteht kein Nachweis (`control_matches == 0`).
    fn positive_control(
        &self,
        session: &mut ScanSession,
        probe: Option<Vec<u8>>,
    ) -> contextra_types::Result<()> {
        let key = probe.unwrap_or_else(|| b"ctx-erasure-control-probe".to_vec());
        let probe_scope = contextra_ports::erasure::KeyScope::new(vec![(
            contextra_ports::erasure::KeyPattern::Exact(key.clone()),
            contextra_ports::erasure::Verdict::In,
        )])
        .map_err(|e| ContextraError::Internal(format!("KA-01 control scope: {e}").into()))?;
        // Die Kontrolle selbst ist eine geprüfte Einheit (leere Schicht: `scanned >= 1`).
        session.record_unit(
            *blake3::hash(b"ctx-erasure-control-probe").as_bytes(),
            false,
        );
        if (self.detect)(&probe_scope, &key) {
            session.record_control_match();
        }
        Ok(())
    }

    fn is_canary_key(key: &[u8]) -> bool {
        key.starts_with(b"t:canary:")
            || key
                .windows(b":scratch_canary_pctl:".len())
                .any(|w| w == b":scratch_canary_pctl:")
    }
}

impl LayerScanner for KernelStoreScanner {
    fn layer(&self) -> WitnessLayer {
        self.layer.clone()
    }

    fn scan_units(
        &self,
        session: &mut ScanSession,
        _ctx: &RequestContext,
        scope: &ResolvedScope,
    ) -> contextra_types::Result<()> {
        let detect = self.detect;
        let residual = |key: &[u8]| !Self::is_canary_key(key) && detect(&scope.keys, key);
        // Positivkontrolle (KA-01): erster tatsächlich besuchter Schlüssel der Schicht.
        let mut probe: Option<Vec<u8>> = None;
        let mut note = |key: &[u8]| {
            if probe.is_none() {
                probe = Some(key.to_vec());
            }
        };

        match self.layer {
            WitnessLayer::LsmMemtable => {
                let (active, immutables) = match self.deps.state.try_read() {
                    Ok(st) => (Arc::clone(&st.memtable), st.immutable_memtables.clone()),
                    Err(_) => {
                        return Err(ContextraError::Storage(
                            "memtable state locked during synchronous scan".into(),
                        ))
                    }
                };
                for mt in immutables.iter().chain(std::iter::once(&active)) {
                    for (k, _v, seq, _tx) in mt.iter() {
                        let mut hasher = blake3::Hasher::new();
                        hasher.update(k.as_ref());
                        hasher.update(&seq.to_le_bytes());
                        let hash = *hasher.finalize().as_bytes();
                        note(k.as_ref());
                        session.record_unit(hash, residual(k.as_ref()));
                    }
                }
            }
            WitnessLayer::SsTableAllLevels => {
                let ssts = match self.deps.sstables.try_read() {
                    Ok(g) => g.clone(),
                    Err(_) => {
                        return Err(ContextraError::Storage(
                            "sstables locked during synchronous scan".into(),
                        ))
                    }
                };
                for sst in &ssts {
                    let maybe_overlaps =
                        crate::erasure::gate::scope_touches_sstable(&scope.keys, sst);
                    let mut hasher = blake3::Hasher::new();
                    hasher.update(sst.file_path().to_string_lossy().as_bytes());
                    hasher.update(&sst.metadata().max_seq.to_le_bytes());
                    if !maybe_overlaps {
                        session.record_unit(*hasher.finalize().as_bytes(), false);
                        continue;
                    }
                    let mut found = false;
                    sst.scan_keys_sync(|key_bytes, seq_no| {
                        hasher.update(key_bytes);
                        hasher.update(&seq_no.to_le_bytes());
                        note(key_bytes);
                        if residual(key_bytes) {
                            found = true;
                        }
                        Ok(true)
                    })?;
                    session.record_unit(*hasher.finalize().as_bytes(), found);
                }
            }
            WitnessLayer::WalAllSegments => {
                let segments =
                    crate::wal::mfw5::list_mfw5_segments(&self.deps.io, &self.deps.data_dir)?;
                let (anchor_seg_id, mut prev_tag) = *self.deps.wal_anchor.lock();
                for (seg_id, wal_path) in segments {
                    if seg_id < anchor_seg_id {
                        continue;
                    }
                    prev_tag = crate::wal::mfw5::scan_segment_readonly(
                        &self.deps.io,
                        &wal_path,
                        self.deps.key_manager.as_ref(),
                        prev_tag,
                        |batch| {
                            let seq = batch.commit_seq.as_u64();
                            for (_, op_key) in crate::record::frame_keys(&batch.ops) {
                                let Some(key_owned) = op_key else {
                                    continue;
                                };
                                let key = key_owned.as_ref();
                                let mut hasher = blake3::Hasher::new();
                                hasher.update(key);
                                hasher.update(&seq.to_le_bytes());
                                note(key);
                                session.record_unit(*hasher.finalize().as_bytes(), residual(key));
                            }
                            Ok(true)
                        },
                    )?;
                }
            }
            WitnessLayer::VectorSegments | WitnessLayer::TextSegments => {
                let kind = if self.layer == WitnessLayer::VectorSegments {
                    crate::csg2::Csg2Kind::Vector
                } else {
                    crate::csg2::Csg2Kind::Text
                };
                crate::erasure::purge_segments::scan_segments_sync(&self.deps, kind, |h, key| {
                    note(key);
                    session.record_unit(h, residual(key));
                })?;
            }
            _ => return Ok(()),
        }
        self.positive_control(session, probe)
    }
}

/// Hilfsfunktion zum Bauen des `EraseFilter` aus dem aktuellen `StoreGate` und `CollapseMap`.
pub(crate) fn build_filter(gate: &StoreGate, collapse: &Arc<CollapseMap>) -> EraseFilter {
    EraseFilter::new(gate.snapshot(), Arc::clone(collapse))
}

/// Hilfsfunktion zur Prüfung auf nicht-relatives `data_dir` für Temp-Dateien.
pub(crate) fn collect_temp_file_paths(data_dir: &Path, records: &[JournalRecord]) -> Vec<PathBuf> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for rec in records {
        if let JournalRecord::TempFile { path, .. } = rec {
            let relative = Path::new(path);
            let safe = !relative.as_os_str().is_empty()
                && !relative.is_absolute()
                && relative
                    .components()
                    .all(|component| matches!(component, std::path::Component::Normal(_)));
            // `.erase.tmp` stammt aus Journalen vor `B-571`.
            let is_temp = path.ends_with(".erase.tmp") || crate::io_seam::is_legacy_temp_name(path);
            if safe && is_temp && seen.insert(path.clone()) {
                out.push(data_dir.join(relative));
            }
        }
    }
    out
}

/// Basisname eines SSTable ohne angehängte Purge-Folge (`<basis>.erase.NNNNNN.sst`).
fn erase_base_name(name: &str) -> &str {
    name.split_once(".erase.").map_or(name, |(base, _)| base)
}

/// Name des 1:1-Ersatzes; Länge bleibt unabhängig von der Zahl früherer Purges beschränkt.
fn erase_replacement_name(old_name: &str, count: u64) -> String {
    format!(
        "{}.erase.{:06}.sst",
        erase_base_name(old_name),
        count % 1_000_000
    )
}

#[cfg(test)]
mod ka01_tests {
    use super::KernelStoreScanner;
    use crate::lsm::{LsmConfig, LsmStorage};
    use contextra_ports::erasure::{
        EraseTarget, KeyPattern, KeyScope, ResolvedScope, TargetKind, Verdict,
    };
    use contextra_ports::scanner::{LayerScanner, ScanTechnique, WitnessLayer};
    use contextra_ports::StorageEngine;
    use contextra_ports::{ErasureId, RequestContext};
    use contextra_types::{TenantId, TxId};

    /// KA-01: Ein blinder Scanner (Prädikat schlägt nie an) darf keinen Nachweis erzeugen,
    /// in keiner Schicht und unabhängig davon, ob die Schicht Daten hält.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn blind_store_scanner_never_mints_witness() {
        let dir = tempfile::tempdir().unwrap();
        let storage = LsmStorage::open(LsmConfig {
            path: dir.path().to_path_buf(),
            ..Default::default()
        })
        .await
        .unwrap();
        let clock = contextra_ports::SystemClock::new();
        let tenant = TenantId::try_new(1).unwrap();
        let ctx = RequestContext::new(tenant, TxId(99));
        let target = EraseTarget::Document {
            tenant,
            collection: "c".to_string(),
            key: "d".to_string(),
        };
        let scope = ResolvedScope::new(
            ErasureId([0x01; 16]),
            TargetKind::Document,
            &target,
            KeyScope::new(vec![(KeyPattern::Exact(b"victim".to_vec()), Verdict::In)]).unwrap(),
            vec![],
            0,
        );
        let layers = [
            WitnessLayer::LsmMemtable,
            WitnessLayer::SsTableAllLevels,
            WitnessLayer::WalAllSegments,
            WitnessLayer::VectorSegments,
            WitnessLayer::TextSegments,
        ];
        let check = |phase: &str| {
            for layer in &layers {
                let deps = storage.store_deps_for_test();
                let seeing = KernelStoreScanner::new(layer.clone(), deps.clone());
                assert!(
                    seeing
                        .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                        .is_ok(),
                    "{phase}: sehender Scanner {layer:?} muss einen Nachweis liefern"
                );
                let blind =
                    KernelStoreScanner::new(layer.clone(), deps).with_detector(|_, _| false);
                assert!(
                    blind
                        .scan(&ctx, &scope, ScanTechnique::Structural, &clock)
                        .is_err(),
                    "{phase}: blinder Scanner {layer:?} darf keinen Nachweis liefern"
                );
            }
        };
        check("leer");
        storage.put(TxId(1), b"other", b"x").await.unwrap();
        storage.commit(TxId(1)).await.unwrap();
        storage.flush().await.unwrap();
        storage.put(TxId(2), b"other2", b"y").await.unwrap();
        storage.commit(TxId(2)).await.unwrap();
        check("befuellt");
    }
    /// Befund scale-100k: Wiederholte Purges dürfen den Dateinamen nicht verlängern.
    #[test]
    fn erase_replacement_name_bleibt_beschraenkt() {
        let mut name = "000004.sst".to_string();
        for n in 0..1000u64 {
            name = super::erase_replacement_name(&name, n);
        }
        assert!(name.len() < 64, "Name wächst: {} Bytes", name.len());
        assert_eq!(super::erase_base_name(&name), "000004.sst");
        assert_eq!(super::erase_base_name("sst-1-2.sst"), "sst-1-2.sst");
    }
}
