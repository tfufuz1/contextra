//! # Flush- und Compaction-Anbindung (Ring 1)
//!
//! Verschmolzener Flush (`V4`, `I-12`, `F1.4` ENOSPC) über [`FlushBarrier`].

use super::super::guard::LsmState;
use super::super::{MemTable, SstableBuilder, SstableReader};
use crate::compaction::deadline::Staleness;
use crate::compaction::{retain_key_versions_with_horizon, OutputGuard};
use crate::erasure::pending::PendingDelete;
use crate::lsm::actor::ViewFreeze;
use crate::manifest::ManifestEdit;
use crate::wal::mfw5::WalCheckpoint;
use bytes::Bytes;
use contextra_ports::gate::ReadGate;
use contextra_ports::ResourceTracker;
use contextra_types::{CommitSeq, ContextraError, Result, TOMBSTONE_BIT};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

pub(crate) use crate::io_seam::{is_enospc_error, is_enospc_io};
use tokio::sync::{Mutex, OwnedMutexGuard};

/// Alles, was ein Flush braucht, als Bündel geteilter Handles (ST-18).
///
/// `LsmStorage` ist kein `Arc`; ein Hintergrund-Task kann ihn daher nicht halten. Der Kontext
/// besteht nur aus `Arc`s bzw. klonbaren Handles, die der Store ohnehin teilt, und kann so
/// ohne Lebensdauer-Zyklus an die Flush-Schleife gegeben werden.
#[derive(Clone)]
pub(crate) struct FlushCtx {
    pub(crate) deps: crate::erasure::purge_lsm::StoreDeps,
    pub(crate) erasure: Arc<crate::erasure::StoreErasureKernel>,
    pub(crate) health: Arc<crate::lsm::health::HealthState>,
    /// Hintergrund-Job für die Segmentketten (`Q8`); der Flush löst ihn nur aus.
    pub(crate) merge: Arc<super::segment_merge::MergeJob>,
}

/// Führt eine `FlushBarrier` durch WAL-Writer -> Applier aus und schreibt die eingefrorene
/// MemTable atomar als SSTable samt `WalCheckpointV5` und `FusedFlush` (`V4`, `I-12`).
pub(crate) async fn flush(ctx: &FlushCtx) -> Result<()> {
    let res = flush_inner(ctx).await;
    if res.is_ok() {
        // `Q8`: Zusammenführen ist Sache des Jobs, nicht des Flush-Pfads.
        ctx.merge.request();
    }
    res
}

async fn flush_inner(ctx: &FlushCtx) -> Result<()> {
    let storage = &ctx.deps;
    crate::lsm::lock_order::operation(async move {
        storage.pipeline.ensure_unpoisoned()?;
        let flush_lock = Arc::clone(&storage.flush_mutex).lock_owned().await;
        // Poison kann während des Wartens auf die Sperre eingetreten sein (ST-06).
        storage.pipeline.ensure_unpoisoned()?;

        let is_empty = {
            let state = storage.state.read().await;
            let sealed = storage.sealed_wal_paths.lock().await;
            state.memtable.is_empty() && state.immutable_memtables.is_empty() && sealed.is_empty()
        };
        if is_empty {
            return Ok(());
        }

        // WPS-04: Liegt ein vollständiger Segmentstand `S` vor, friert der Applier nur `(S, cut]`
        // ein und die neuen Segmente werden an die Kette gehängt. Sonst beginnt eine neue Kette
        // mit dem Vollstand (erster Flush, oder ein Purge hat `applied_seq` vorgeschoben).
        let chain_base = ChainBase::from_manifest(&storage.manifest);
        let barrier = storage
            .pipeline
            .flush_barrier(chain_base.view_freeze())
            .await?;
        if let Some(ref sealed_path) = barrier.sealed_wal_path {
            storage
                .sealed_wal_paths
                .lock()
                .await
                .push(sealed_path.clone());
        }

        let to_flush = {
            let state = storage.state.read().await;
            state.immutable_memtables.clone()
        };

        let cut_seq = barrier.cut_seq;
        let wal_checkpoint = barrier.wal_checkpoint;
        let frozen_views = barrier.frozen_views;

        if to_flush.is_empty() {
            let artifacts = write_fused_artifacts(
                &ctx.deps,
                ctx.erasure.gate_ref(),
                ctx.erasure.pending_ref(),
                cut_seq,
                &frozen_views,
                &chain_base,
            )
            .await?;
            let _catalog_lock = storage.catalog_mutex.lock().await;
            let edit = ManifestEdit::default()
                .checkpoint(wal_checkpoint)
                .artifacts(cut_seq, &artifacts)?;
            storage.manifest.publish(edit).await?;
            *storage.wal_anchor.lock() =
                (wal_checkpoint.min_replay_seg_id, wal_checkpoint.anchor_tag);
            cleanup_sealed_wals(&storage.sealed_wal_paths, ctx.erasure.pending_ref()).await;
            return Ok(());
        }

        let sst_path = storage.manifest.allocate_sst().await?;

        let phase3_res: Result<()> = build_and_commit_flush_sstable(
            ctx,
            flush_lock,
            to_flush,
            sst_path,
            cut_seq,
            wal_checkpoint,
            frozen_views,
            chain_base,
        )
        .await;

        if let Err(ref err) = phase3_res {
            if is_enospc_error(err) {
                storage.pipeline.set_read_only_degraded(true).await;
                return Err(ContextraError::ReadOnlyDegraded);
            }
            tracing::warn!(
                "Flush failed; frozen memtables retained in memory and WAL intact: {err}"
            );
        }

        phase3_res
    })
    .await
}

/// Schreibt die Neben-Artefakte eines Flushs und liefert die neue Segmentkette (WPS-04).
///
/// `frozen_views` ist das Delta seit `chain_base` (bzw. der Vollstand, wenn `chain_base` leer
/// ist). Die neuen Segmente werden an die Kette angehängt; zu lange Ketten führt der Job
/// [`super::segment_merge::run_merge_loop`] später zusammen (nie im Flush, `Q8`). Alle Dateien sind vor dem Manifest-Eintrag
/// durabel (`write_atomic`); stürzt der Prozess davor ab, sind sie Waisen für die Open-Inventur.
/// Segmentstand, an den ein Flush anknüpft (WPS-04).
#[derive(Default)]
pub(crate) struct ChainBase {
    /// Artefakte des letzten `FusedFlush` (leer bei neuer Kette).
    artifacts: crate::manifest::FusedFlushArtifacts,
    /// `Some(S)`: Die Kette bildet den vollständigen Stand bis `S` ab; der Flush schreibt nur
    /// `(S, cut]` und hängt an. `None`: neue Kette aus dem Vollstand.
    since: Option<CommitSeq>,
}

impl ChainBase {
    /// Segmentstand des Manifests, an den der nächste Flush anknüpft.
    pub(crate) fn from_manifest(manifest: &crate::manifest::Manifest) -> Self {
        let st = manifest.state();
        match st.restorable_views_seq() {
            Some(s) => Self {
                artifacts: st.latest_artifacts().clone(),
                since: Some(s),
            },
            None => Self::default(),
        }
    }

    /// Freeze-Art für die `FlushBarrier`: Delta seit `S` oder Vollstand bei neuer Kette.
    pub(crate) fn view_freeze(&self) -> ViewFreeze {
        self.since.map_or(ViewFreeze::Full, ViewFreeze::DeltaSince)
    }
}

/// Schreibt die Segmente eines Flushs. Auch der
/// Purge-Flush (`erase_wal_cut`) nutzt das: Er schneidet das WAL, also müssen die Sichten bis
/// `cut_seq` in Segmenten liegen, sonst fehlen sie nach einem Absturz (Q2, `I-STO-8`).
#[allow(clippy::too_many_arguments)]
pub(crate) async fn write_fused_artifacts(
    storage: &crate::erasure::purge_lsm::StoreDeps,
    gate: &crate::erasure::gate::StoreGate,
    pending_delete: &PendingDelete,
    cut_seq: CommitSeq,
    frozen_views: &contextra_ports::FrozenViews,
    chain_base: &ChainBase,
) -> Result<crate::manifest::FusedFlushArtifacts> {
    let io = storage.io.clone();
    let seq_val = cut_seq.as_u64();
    let mut artifacts = crate::manifest::FusedFlushArtifacts {
        segments: chain_base.artifacts.segments.clone(),
        hnsw_snapshots: chain_base.artifacts.hnsw_snapshots.clone(),
    };
    let mut manifest_names = artifacts.file_names();
    let pending_names = pending_delete
        .snapshot_entries()
        .await
        .map_err(|e| ContextraError::Storage(e.to_string().into()))?;

    let max_part = crate::segments::DEFAULT_MAX_REWRITE_FILE_BYTES;
    let km = storage.key_manager.as_deref();
    for full_or_delta in &frozen_views.collections {
        let restricted = chain_base
            .since
            .map(|s| restrict_to_delta(full_or_delta, s, cut_seq));
        let col = restricted.as_ref().unwrap_or(full_or_delta);
        let gated_slots = gated_slots_at_freeze(gate, col);
        for (lo, hi) in segment_slot_ranges(col, max_part) {
            write_collection_segments(
                &io,
                &storage.data_dir,
                &storage.segment_counter,
                &mut manifest_names,
                &pending_names,
                seq_val,
                col,
                (lo, hi),
                &gated_slots,
                km,
                &mut artifacts.segments,
            )
            .await?;
        }

        if let Some((covered, ref hnsw_bytes)) = col.hnsw_snapshot {
            let prefix = format!(
                "hnsw-t{}-c{}-g{}-",
                col.tenant.as_u64(),
                col.col.as_u32(),
                col.gen.as_u64()
            );
            let name = format!("{prefix}s{seq_val:020}.bin");
            let payload =
                encode_hnsw_snapshot(km, col.tenant, col.col, col.gen, covered, &name, hnsw_bytes)?;
            io.write_atomic(&storage.data_dir.join(&name), payload)
                .await?;
            // Ein neuer Snapshot ersetzt den älteren derselben Collection-Generation.
            artifacts
                .hnsw_snapshots
                .retain(|(_, f)| !f.starts_with(&prefix));
            artifacts.hnsw_snapshots.push((covered, name));
        }
    }

    Ok(artifacts)
}

/// Schneidet eine eingefrorene Sicht auf die Änderungen in `(since, cut]` zu (WPS-04).
///
/// Maßgeblich sind die Sequenzen der Sichtbarkeitseinträge: Ein Slot gehört zum Delta, wenn er
/// in `(since, cut]` eingefügt oder zurückgezogen wurde; Nutzdaten (Vektor, Text) nur bei
/// Einfügung im Delta. So bleibt die Platten-I/O auch dann proportional zum Delta, wenn der
/// Applier statt [`CommitApplier::freeze_delta`] den Vollstand liefert (Port-Standard).
///
/// [`CommitApplier::freeze_delta`]: contextra_ports::CommitApplier::freeze_delta
fn restrict_to_delta(
    col: &contextra_ports::FrozenCollectionView,
    since: CommitSeq,
    cut: CommitSeq,
) -> contextra_ports::FrozenCollectionView {
    use contextra_types::ChunkSlot;
    let changed = |s: CommitSeq| s > since && s <= cut;
    let mut new_slots: std::collections::BTreeSet<ChunkSlot> = std::collections::BTreeSet::new();
    let vis_entries = col
        .vis_entries
        .iter()
        .filter(|(slot, ins, ret)| {
            if changed(*ins) {
                new_slots.insert(*slot);
                true
            } else {
                ret.is_some_and(changed)
            }
        })
        .copied()
        .collect();
    let text_postings = col
        .text_postings
        .iter()
        .filter_map(|(term, list)| {
            let l: Vec<_> = list
                .iter()
                .filter(|(s, _)| new_slots.contains(s))
                .copied()
                .collect();
            (!l.is_empty()).then(|| (term.clone(), l))
        })
        .collect();
    contextra_ports::FrozenCollectionView {
        tenant: col.tenant,
        col: col.col,
        gen: col.gen,
        next_slot: col.next_slot,
        vectors: col
            .vectors
            .iter()
            .filter(|(s, _, _)| new_slots.contains(s))
            .cloned()
            .collect(),
        text_postings,
        doc_lengths: col
            .doc_lengths
            .iter()
            .filter(|(s, _)| new_slots.contains(s))
            .copied()
            .collect(),
        vis_entries,
        hnsw_snapshot: col.hnsw_snapshot.clone(),
        text_analyzer_fp: col.text_analyzer_fp,
    }
}

/// Geschätzte Bytes je Slot über alle Segmentarten (Grundlage der Dateiaufteilung, `D-98`).
fn slot_costs(col: &contextra_ports::FrozenCollectionView) -> std::collections::BTreeMap<u32, u64> {
    let mut cost: std::collections::BTreeMap<u32, u64> = std::collections::BTreeMap::new();
    let mut add = |slot: contextra_types::ChunkSlot, bytes: usize| {
        let e = cost.entry(slot.as_u32()).or_default();
        *e = e.saturating_add(u64::try_from(bytes).unwrap_or(u64::MAX));
    };
    for (slot, _, values) in &col.vectors {
        add(
            *slot,
            12usize.saturating_add(values.len().saturating_mul(4)),
        );
    }
    for (slot, _) in &col.doc_lengths {
        add(*slot, 8);
    }
    for (term, postings) in &col.text_postings {
        for (slot, _) in postings {
            add(*slot, 8usize.saturating_add(term.len()));
        }
    }
    for (slot, _, _) in &col.vis_entries {
        add(*slot, 21);
    }
    cost
}

/// Teilt den Slot-Raum einer Collection gierig in Bereiche `[lo, hi)`, deren geschätzte
/// Größe `max_part` nicht übersteigt (ein einzelner Slot kann eine Ausnahme bilden).
/// Liefert keinen Bereich, wenn die Collection keine Daten hat.
fn segment_slot_ranges(
    col: &contextra_ports::FrozenCollectionView,
    max_part: u64,
) -> Vec<(u32, u32)> {
    let costs = slot_costs(col);
    let mut ranges = Vec::new();
    let mut lo: Option<u32> = None;
    let mut acc = 0u64;
    let mut last = 0u32;
    for (&slot, &c) in &costs {
        match lo {
            None => {
                lo = Some(slot);
                acc = c;
            }
            Some(l) if acc.saturating_add(c) > max_part => {
                ranges.push((l, slot));
                lo = Some(slot);
                acc = c;
            }
            Some(_) => acc = acc.saturating_add(c),
        }
        last = slot;
    }
    if let Some(l) = lo {
        ranges.push((l, last.saturating_add(1)));
    }
    ranges
}

/// Schreibt die `CSG2`-Segmente (Vektor, Text, Sichtbarkeit) einer Collection für
/// `[lo, hi)` durabel (`write_atomic`) und hängt die Verweise an `out`.
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_arguments)]
async fn write_collection_segments(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    segment_counter: &std::sync::atomic::AtomicU64,
    manifest_names: &mut std::collections::BTreeSet<String>,
    pending_names: &std::collections::BTreeSet<String>,
    seq_val: u64,
    col: &contextra_ports::FrozenCollectionView,
    (lo, hi): (u32, u32),
    gated_slots: &std::collections::BTreeSet<contextra_types::ChunkSlot>,
    km: Option<&contextra_crypto::KeyManager>,
    out: &mut Vec<crate::manifest::SegmentRef>,
) -> Result<()> {
    // Messprobe `B-1060` (KV-Last ohne CSG2). Ein so erzeugter Store taugt nur zum Messen:
    // Ohne Segmente fehlen Vektor- und Textindex nach dem nächsten Öffnen.
    if cfg!(feature = "exp1-sst-only-probe") {
        return Ok(());
    }
    use crate::csg2::Csg2Kind;
    let in_range = |s: &contextra_types::ChunkSlot| (lo..hi).contains(&s.as_u32());

    let vectors: Vec<_> = col
        .vectors
        .iter()
        .filter(|(s, _, _)| in_range(s))
        .cloned()
        .collect();
    let doc_lengths: Vec<_> = col
        .doc_lengths
        .iter()
        .filter(|(s, _)| in_range(s))
        .copied()
        .collect();
    let postings: Vec<_> = col
        .text_postings
        .iter()
        .filter_map(|(term, list)| {
            let l: Vec<_> = list.iter().filter(|(s, _)| in_range(s)).copied().collect();
            (!l.is_empty()).then(|| (term.clone(), l))
        })
        .collect();
    let vis: Vec<_> = col
        .vis_entries
        .iter()
        .filter(|(s, _, _)| in_range(s))
        .copied()
        .collect();

    let mut encoded = Vec::with_capacity(3);
    if !vectors.is_empty() {
        let (b, _, p) = crate::csg2::encode_csg2_vector(
            col.tenant,
            col.col,
            col.gen,
            &vectors,
            gated_slots,
            km,
        )?;
        encoded.push((Csg2Kind::Vector, "vec", b, p));
    }
    if !doc_lengths.is_empty() || !postings.is_empty() {
        let (b, _, p) = crate::csg2::encode_csg2_text_with_fp(
            col.tenant,
            col.col,
            col.gen,
            &doc_lengths,
            &postings,
            gated_slots,
            km,
            col.text_analyzer_fp.unwrap_or(0),
        )?;
        encoded.push((Csg2Kind::Text, "txt", b, p));
    }
    if !vis.is_empty() {
        let (b, _, p) = crate::csg2::encode_csg2_vis(col.tenant, col.col, col.gen, &vis, km)?;
        encoded.push((Csg2Kind::Vis, "vis", b, p));
    }

    for (kind, tag, bytes, blake3_prefix) in encoded {
        let file = crate::segments::choose_unique_segment_name(
            io,
            data_dir,
            segment_counter,
            manifest_names,
            pending_names,
            |n| {
                format!(
                    "{tag}-t{}-c{}-g{}-s{seq_val:020}-l{lo:010}-f{n:04}.csg",
                    col.tenant.as_u64(),
                    col.col.as_u32(),
                    col.gen.as_u64(),
                )
            },
        )
        .await?;
        manifest_names.insert(file.clone());
        let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        io.write_atomic(&data_dir.join(&file), bytes).await?;
        io.write_stats()
            .record_write(crate::io_seam::IoWriteCategory::Csg2Flush, len);
        out.push(crate::manifest::SegmentRef {
            kind,
            tenant: col.tenant,
            col: col.col,
            gen: col.gen,
            slot_lo: lo,
            slot_hi: hi,
            file,
            blake3_prefix,
            len,
        });
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn build_and_commit_flush_sstable(
    ctx: &FlushCtx,
    flush_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    to_flush: Vec<Arc<MemTable>>,
    sst_path: PathBuf,
    cut_seq: CommitSeq,
    wal_checkpoint: WalCheckpoint,
    frozen_views: contextra_ports::FrozenViews,
    chain_base: ChainBase,
) -> Result<()> {
    let storage = &ctx.deps;
    let floor_seq = storage.snapshot_registry.min_active_seqno();
    let mut history_floor = 0u64;
    let mut key_map: BTreeMap<Bytes, Vec<(Bytes, u64, u64)>> = BTreeMap::new();
    for mt in &to_flush {
        for (k, v, seq, tx) in mt.iter() {
            key_map.entry(k).or_default().push((v, seq, tx));
        }
    }

    let output_guard = OutputGuard::new(Arc::clone(storage.io.vfs()), sst_path.clone());

    let mut builder = SstableBuilder::create_with_vfs(
        &sst_path,
        storage.key_manager.clone(),
        Arc::clone(storage.io.vfs()),
    )
    .await?
    .with_max_seq_override(cut_seq.as_u64());

    let gate = ctx.erasure.gate_ref();
    let filter_opt = if gate.is_active() {
        Some(crate::erasure::purge_lsm::build_filter(
            gate,
            &ctx.erasure.collapse_snapshot(),
        ))
    } else {
        None
    };

    let mut staleness = Staleness::new(storage.sstables.read().await.clone());
    for (k, mut versions) in key_map {
        if let Some(ref filter) = filter_opt {
            versions.retain(|(_v, seq, _tx)| {
                filter.decide(
                    k.as_ref(),
                    *seq & !TOMBSTONE_BIT,
                    (*seq & TOMBSTONE_BIT) != 0,
                ) == crate::erasure::filter::Decision::Keep
            });
            if versions.is_empty() {
                continue;
            }
        }
        // Bei gleicher raw_seq (z. B. Put + Delete im selben Batch) zählt der spätere MemTable-Eintrag zuerst.
        versions.reverse();
        versions.sort_by(|a, b| (b.1 & !TOMBSTONE_BIT).cmp(&(a.1 & !TOMBSTONE_BIT)));
        let (retained, dropped) =
            retain_key_versions_with_horizon(versions, |(_, seq, _)| *seq, floor_seq);
        history_floor = history_floor.max(dropped);
        staleness.observe(
            &k,
            retained.len(),
            retained.iter().any(|(_, seq, _)| seq & TOMBSTONE_BIT != 0),
        );
        for (v, seq, tx) in retained {
            builder.add(&k, &v, seq, tx).await?;
        }
    }

    let (_metadata, witness) = builder.finish_durable().inspect_err(|err| {
        if crate::io_seam::is_replaced_sync_open(err) {
            storage.io.write_stats().record_replaced_sync_open();
        }
    })?;

    let reader = SstableReader::open_with_vfs(
        &sst_path,
        Arc::clone(&storage.block_cache),
        storage.key_manager.clone(),
        Arc::clone(storage.io.vfs()),
    )
    .await?;
    reader.raise_history_floor(history_floor);
    let born = to_flush
        .iter()
        .map(|mt| mt.born_ms())
        .filter(|ms| *ms != 0)
        .min();
    let stamp = staleness.stamp(
        born.unwrap_or(0),
        storage.manifest.deadline_clock().now_unix_ms(),
    );
    reader.set_oldest_tombstone_ms(stamp);

    let artifacts = write_fused_artifacts(
        &ctx.deps,
        ctx.erasure.gate_ref(),
        ctx.erasure.pending_ref(),
        cut_seq,
        &frozen_views,
        &chain_base,
    )
    .await?;

    let edit = ManifestEdit::default()
        .add_sst(witness, stamp)
        .checkpoint(wal_checkpoint)
        .artifacts(cut_seq, &artifacts)?;

    let commit = FlushCommit {
        io: storage.io.clone(),
        data_dir: storage.data_dir.clone(),
        _flush_lock: flush_lock,
        catalog_lock: Arc::clone(&storage.catalog_mutex).lock_owned().await,
        manifest: storage.manifest.clone(),
        edit,
        output_guard,
        state: Arc::clone(&storage.state),
        sstables: Arc::clone(&storage.sstables),
        reader: Arc::new(reader),
        sealed_wal_paths: Arc::clone(&storage.sealed_wal_paths),
        wal_anchor: Arc::clone(&storage.wal_anchor),
        wal_anchor_next: (wal_checkpoint.min_replay_seg_id, wal_checkpoint.anchor_tag),
        pending_delete: Arc::clone(ctx.erasure.pending_ref()),
        budget: Arc::clone(&storage.budget),
        budget_ledger: Arc::clone(storage.pipeline.budget()),
        to_flush,
    };

    let bytes_freed = storage
        .spawner
        .run_to_completion(commit.run())
        .await
        .map_err(|e| ContextraError::Storage(format!("Flush commit task failed: {e}").into()))??;

    tracing::info!("Flushed memtable to SSTable: {} bytes", bytes_freed);
    Ok(())
}

async fn cleanup_sealed_wals(
    sealed_wal_paths: &Arc<Mutex<Vec<PathBuf>>>,
    pending_delete: &Arc<PendingDelete>,
) {
    let mut guard = sealed_wal_paths.lock().await;
    if guard.is_empty() {
        return;
    }
    let to_remove: Vec<PathBuf> = guard.drain(..).collect();
    if let Err(e) = pending_delete.remove_after_commit(&to_remove).await {
        tracing::warn!("Pending-delete for sealed MFW5 WALs deferred: {e}");
    }
}

/// Slots einer Collection, die zum Freeze-Zeitpunkt ein Löschauftrag sperrt (`D-99`).
///
/// Geprüft wird der Datensatzschlüssel des Slots mit seiner Einfüge-Sequenz gegen den
/// Gate-Snapshot. Bewusst nicht über `StoreGate::check_version`: Im fail-closed-Zustand sperrt
/// diese jeden Schlüssel, und der Flush schriebe leere Segmente, die beim nächsten Öffnen als
/// Sichtenstand gälten. Gesperrte Slots behalten ihren `vis`-Eintrag (WPS-05).
fn gated_slots_at_freeze(
    gate: &crate::erasure::gate::StoreGate,
    col: &contextra_ports::FrozenCollectionView,
) -> std::collections::BTreeSet<contextra_types::ChunkSlot> {
    if !gate.is_active() {
        return std::collections::BTreeSet::new();
    }
    let snap = gate.snapshot();
    col.vis_entries
        .iter()
        .filter(|(slot, ins, _)| {
            let key = crate::record::record_key(col.tenant, col.col, col.gen, *slot);
            snap.check_version(&key, contextra_types::Seq(ins.as_u64()))
                != contextra_ports::gate::GateDecision::Open
        })
        .map(|(slot, _, _)| *slot)
        .collect()
}

/// Dateiklasse „abgeleitet“ (§3.1): vom Store aus Sichten erzeugt und jederzeit aus Manifest
/// plus WAL ersetzbar. Nur solche Dateien darf die Mengendifferenz löschen.
pub(crate) fn is_derived_file(name: &str) -> bool {
    let hnsw = name.starts_with("hnsw-") && name.ends_with(".bin");
    let segment = name.ends_with(".csg");
    // Altformat (`store_format` 6): kommt nur als Rest eines Abbruchs vor.
    let legacy_segment = name.ends_with(".vseg") || name.ends_with(".tseg");
    hnsw || segment || legacy_segment
}

/// Segment-Id aus `wal_<id>.wal`, sonst `None`.
fn wal_segment_id(name: &str) -> Option<u32> {
    let digits = name.strip_prefix("wal_")?.strip_suffix(".wal")?;
    // Fremde Namen sind keine Fehler, nur keine WAL-Segmente.
    match digits.parse::<u32>() {
        Ok(id) if digits.bytes().all(|b| b.is_ascii_digit()) => Some(id),
        Ok(_) | Err(_) => None,
    }
}

/// Entfernt überholte abgeleitete Dateien (ST-14) und WAL-Segmente unter dem neuen
/// Checkpoint (ST-17, auch Reste früherer Läufe). Nur nach durablem Manifest aufrufen.
///
/// Arbeitet per Verzeichnis-Scan statt über eine Merkliste: Bleibt eine Datei nach einem
/// Fehler liegen (oder stammt sie aus einem Lauf vor einem Absturz), räumt der nächste
/// Flush sie mit ab. Gelöscht wird über `PendingDelete` (Liste, `remove`, `sync_dir`).
pub(crate) async fn cleanup_obsolete_artifacts(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    keep: &std::collections::BTreeSet<String>,
    min_replay_seg_id: u32,
    pending_delete: &PendingDelete,
) -> Result<()> {
    let obsolete: Vec<PathBuf> = io
        .read_dir(data_dir)
        .await?
        .into_iter()
        .filter(|path| {
            path.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|name| {
                    // WPS-05: Mengendifferenz „abgeleitete Dateien − Manifest-Referenzen“.
                    let stale_artifact = is_derived_file(name) && !keep.contains(name);
                    let stale_wal = wal_segment_id(name).is_some_and(|id| id < min_replay_seg_id);
                    stale_artifact || stale_wal
                })
        })
        .map(|path| data_dir.join(path.file_name().unwrap_or_default()))
        .collect();
    pending_delete
        .remove_after_commit(&obsolete)
        .await
        .map_err(|e| ContextraError::Storage(format!("artifact cleanup: {e}").into()))?;
    Ok(())
}

struct FlushCommit {
    io: crate::io_seam::StoreIo,
    data_dir: PathBuf,
    _flush_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    catalog_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    manifest: crate::manifest::Manifest,
    edit: ManifestEdit,
    output_guard: OutputGuard,
    state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    reader: Arc<SstableReader>,
    sealed_wal_paths: Arc<Mutex<Vec<PathBuf>>>,
    wal_anchor: Arc<parking_lot::Mutex<(u32, [u8; 16])>>,
    wal_anchor_next: (u32, [u8; 16]),
    pending_delete: Arc<PendingDelete>,
    budget: Arc<ResourceTracker>,
    budget_ledger: Arc<crate::budget::BudgetLedger>,
    to_flush: Vec<Arc<MemTable>>,
}

impl FlushCommit {
    async fn run(mut self) -> Result<u64> {
        self.output_guard
            .commit_via(&self.manifest, self.edit)
            .await?;
        self.io.write_stats().record_write(
            crate::io_seam::IoWriteCategory::SstFlush,
            self.reader.metadata().file_size,
        );

        *self.wal_anchor.lock() = self.wal_anchor_next;

        let mut state = self.state.write().await;
        let mut sstables = self.sstables.write().await;

        state
            .immutable_memtables
            .retain(|mt| !self.to_flush.iter().any(|tf| Arc::ptr_eq(mt, tf)));

        sstables.push(Arc::clone(&self.reader));
        sstables.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);

        drop(sstables);
        drop(state);
        drop(self.catalog_lock);

        // B-511: Erst aus dem dauerhaften Stand ableiten, was bleibt.
        let keep_artifacts = self.manifest.state().latest_artifacts().file_names();

        cleanup_sealed_wals(&self.sealed_wal_paths, &self.pending_delete).await;
        // Der Flush ist bereits durabel; ein Aufräumfehler darf ihn nicht als
        // fehlgeschlagen melden. Liegengebliebenes räumt der nächste Flush ab.
        if let Err(e) = cleanup_obsolete_artifacts(
            &self.io,
            &self.data_dir,
            &keep_artifacts,
            self.wal_anchor_next.0,
            &self.pending_delete,
        )
        .await
        {
            tracing::error!(error = %e, "ST-14/ST-17: alte Artefakte oder WAL-Segmente nicht entfernt, nächster Flush versucht es erneut");
        }

        let bytes_freed: u64 = self.to_flush.iter().map(|mt| mt.size() as u64).sum();
        self.budget.release_memory(bytes_freed);
        self.budget_ledger.release_memtable_bytes(bytes_freed);
        Ok(bytes_freed)
    }
}

const HNSW_SNAPSHOT_MAGIC: &[u8; 8] = b"CTXHNSW1";
const HNSW_SNAPSHOT_VERSION: u8 = 1;
const HNSW_SNAPSHOT_FLAG_AEAD: u8 = 1;
const HNSW_SNAPSHOT_HEADER_LEN: usize = 8 + 1 + 1 + 2 + 12 + 16;

fn hnsw_snapshot_aad(
    tenant: contextra_types::TenantId,
    col: contextra_types::CatalogColId,
    gen: contextra_types::GenerationId,
    covered: u32,
    name: &str,
) -> Vec<u8> {
    let mut aad = Vec::with_capacity(8 + 8 + 4 + 8 + 4 + name.len());
    aad.extend_from_slice(HNSW_SNAPSHOT_MAGIC);
    aad.extend_from_slice(&tenant.as_u64().to_le_bytes());
    aad.extend_from_slice(&col.as_u32().to_le_bytes());
    aad.extend_from_slice(&gen.as_u64().to_le_bytes());
    aad.extend_from_slice(&covered.to_le_bytes());
    aad.extend_from_slice(name.as_bytes());
    aad
}

/// Versiegelt einen HNSW-Index-Snapshot unter dem Store-DEK (`B-596`, `AP3-6`).
///
/// Format mit Schlüssel: `b"CTXHNSW1" | ver:u8(1) | flags:u8(1) | rsv:u16(0) | nonce[12] | tag[16] | ct`.
/// Ohne Schlüssel bleiben die Snapshot-Bytes unverändert.
pub(crate) fn encode_hnsw_snapshot(
    km: Option<&contextra_crypto::KeyManager>,
    tenant: contextra_types::TenantId,
    col: contextra_types::CatalogColId,
    gen: contextra_types::GenerationId,
    covered: u32,
    name: &str,
    plain: &[u8],
) -> Result<Vec<u8>> {
    let Some(km) = km else {
        return Ok(plain.to_vec());
    };
    let sub = km.derive_file_key(name.as_bytes())?;
    let aad = hnsw_snapshot_aad(tenant, col, gen, covered, name);
    let (ct, nonce, tag) = sub.encrypt_auto_nonce_with_aad(&aad, plain)?;
    let mut out = Vec::with_capacity(HNSW_SNAPSHOT_HEADER_LEN + ct.len());
    out.extend_from_slice(HNSW_SNAPSHOT_MAGIC);
    out.push(HNSW_SNAPSHOT_VERSION);
    out.push(HNSW_SNAPSHOT_FLAG_AEAD);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&nonce);
    out.extend_from_slice(&tag);
    out.extend_from_slice(&ct);
    Ok(out)
}

/// Gegenstück zu [`encode_hnsw_snapshot`] (`B-596`, `AP3-6`).
///
/// Lehnt im verschlüsselten Store Klartext, falsche Version/Flags sowie abweichende AAD
/// (Mandant, Collection, Generation, `covered`, Dateiname) fail-closed ab.
// Wird beim künftigen HNSW-Snapshot-Laden sowie in den Unit-Tests genutzt.
#[allow(dead_code)]
pub(crate) fn decode_hnsw_snapshot(
    km: Option<&contextra_crypto::KeyManager>,
    tenant: contextra_types::TenantId,
    col: contextra_types::CatalogColId,
    gen: contextra_types::GenerationId,
    covered: u32,
    name: &str,
    stored: &[u8],
) -> Result<Vec<u8>> {
    let Some(km) = km else {
        let is_encrypted_envelope = stored.get(..8) == Some(HNSW_SNAPSHOT_MAGIC.as_slice())
            && stored.get(8).copied() == Some(HNSW_SNAPSHOT_VERSION)
            && stored
                .get(9)
                .copied()
                .is_some_and(|flags| (flags & HNSW_SNAPSHOT_FLAG_AEAD) != 0);
        if is_encrypted_envelope {
            return Err(ContextraError::Crypto(
                "HNSW-Snapshot ist verschlüsselt, aber kein Schlüssel vorhanden".into(),
            ));
        }
        return Ok(stored.to_vec());
    };
    let (head, ct) = stored
        .split_at_checked(HNSW_SNAPSHOT_HEADER_LEN)
        .ok_or_else(|| ContextraError::Crypto("HNSW-Snapshot: zu kurz für AEAD-Kopf".into()))?;
    let (magic, rest) = head
        .split_first_chunk::<8>()
        .ok_or_else(|| ContextraError::Crypto("HNSW-Snapshot: Magic fehlt".into()))?;
    let (ver, rest) = rest
        .split_first_chunk::<1>()
        .ok_or_else(|| ContextraError::Crypto("HNSW-Snapshot: Version fehlt".into()))?;
    let (flags, rest) = rest
        .split_first_chunk::<1>()
        .ok_or_else(|| ContextraError::Crypto("HNSW-Snapshot: Flags fehlen".into()))?;
    let (rsv, rest) = rest
        .split_first_chunk::<2>()
        .ok_or_else(|| ContextraError::Crypto("HNSW-Snapshot: Reserve fehlt".into()))?;
    let (nonce, rest) = rest
        .split_first_chunk::<12>()
        .ok_or_else(|| ContextraError::Crypto("HNSW-Snapshot: Nonce fehlt".into()))?;
    let (tag, _tail) = rest
        .split_first_chunk::<16>()
        .ok_or_else(|| ContextraError::Crypto("HNSW-Snapshot: Tag fehlt".into()))?;
    if magic != HNSW_SNAPSHOT_MAGIC
        || ver != &[HNSW_SNAPSHOT_VERSION]
        || flags != &[HNSW_SNAPSHOT_FLAG_AEAD]
        || rsv != &[0u8, 0u8]
    {
        return Err(ContextraError::Crypto(
            "HNSW-Snapshot: ungültiger AEAD-Kopf".into(),
        ));
    }
    let sub = km.derive_file_key(name.as_bytes())?;
    let aad = hnsw_snapshot_aad(tenant, col, gen, covered, name);
    sub.decrypt_with_nonce_and_aad(nonce, &aad, ct, tag)
        .map_err(|_| ContextraError::Crypto("HNSW-Snapshot: AEAD-Prüfung fehlgeschlagen".into()))
}

#[cfg(test)]
mod hnsw_snapshot_crypto_tests {
    use super::*;
    use contextra_crypto::KeyManager;
    use contextra_types::{CatalogColId, GenerationId, TenantId};

    #[test]
    fn hnsw_snapshot_roundtrip_and_aad_binding() {
        let km = KeyManager::try_new("hnsw-passphrase", &[0x7Au8; 32]).unwrap();
        let wrong_km = KeyManager::try_new("wrong-passphrase", &[0x7Au8; 32]).unwrap();
        let tenant = TenantId::SYSTEM;
        let col = CatalogColId(1);
        let gen = GenerationId(3);
        let covered = 42u32;
        let name = "hnsw-t0-c1-g3-s00000000000000000010.bin";
        let plain = b"GEHEIMER_HNSW_VEKTOR_SNAPSHOT_4711".to_vec();

        let sealed =
            encode_hnsw_snapshot(Some(&km), tenant, col, gen, covered, name, &plain).unwrap();
        assert_eq!(&sealed[..8], HNSW_SNAPSHOT_MAGIC);
        assert_eq!(sealed[8], HNSW_SNAPSHOT_VERSION);
        assert_eq!(sealed[9], HNSW_SNAPSHOT_FLAG_AEAD);
        assert_eq!(&sealed[10..12], &[0, 0]);
        assert!(
            !sealed.windows(plain.len()).any(|w| w == plain.as_slice()),
            "versiegelter Snapshot darf keinen Klartext enthalten"
        );

        // Roundtrip mit passendem Schlüssel und AAD.
        let opened =
            decode_hnsw_snapshot(Some(&km), tenant, col, gen, covered, name, &sealed).unwrap();
        assert_eq!(opened, plain);

        // Falscher Name / geänderte AAD / falscher Schlüssel / fehlender Schlüssel -> fail-closed.
        assert!(decode_hnsw_snapshot(
            Some(&km),
            tenant,
            col,
            gen,
            covered,
            "hnsw-t0-c1-g3-s00000000000000000011.bin",
            &sealed
        )
        .is_err());
        assert!(
            decode_hnsw_snapshot(Some(&km), tenant, col, gen, covered + 1, name, &sealed).is_err()
        );
        assert!(decode_hnsw_snapshot(
            Some(&km),
            TenantId::try_new(9).unwrap(),
            col,
            gen,
            covered,
            name,
            &sealed
        )
        .is_err());
        assert!(
            decode_hnsw_snapshot(Some(&wrong_km), tenant, col, gen, covered, name, &sealed)
                .is_err()
        );
        assert!(decode_hnsw_snapshot(None, tenant, col, gen, covered, name, &sealed).is_err());
        assert!(decode_hnsw_snapshot(Some(&km), tenant, col, gen, covered, name, &plain).is_err());

        // Unverschlüsselter Store bleibt Identität.
        let plain_out =
            encode_hnsw_snapshot(None, tenant, col, gen, covered, name, &plain).unwrap();
        assert_eq!(plain_out, plain);
        assert_eq!(
            decode_hnsw_snapshot(None, tenant, col, gen, covered, name, &plain_out).unwrap(),
            plain
        );
    }
}
