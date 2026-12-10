//! # Flush- und Compaction-Anbindung (Ring 1)
//!
//! Verschmolzener Flush (`V4`, `I-12`, `F1.4` ENOSPC) über [`FlushBarrier`].

use super::super::guard::LsmState;
use super::super::{MemTable, SstableBuilder, SstableReader};
use crate::compaction::{retain_key_versions_with_horizon, OutputGuard};
use crate::erasure::pending::PendingDelete;
use crate::lsm::actor::ViewFreeze;
use crate::wal::mfw5::WalCheckpoint;
use bytes::Bytes;
use contextra_ports::gate::ReadGate;
use contextra_ports::ResourceTracker;
use contextra_types::{CommitSeq, ContextraError, Result, TOMBSTONE_BIT};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};

/// Prüft, ob ein Fehler auf erschöpften Plattenspeicher (`ENOSPC` / `StorageFull`) hinweist (`I-8`).
pub(crate) fn is_enospc_error(err: &ContextraError) -> bool {
    match err {
        ContextraError::Io(io_err) => is_enospc_io(io_err),
        ContextraError::Storage(msg) => {
            let lower = msg.to_ascii_lowercase();
            lower.contains("enospc") || lower.contains("no space left on device")
        }
        _ => false,
    }
}

fn is_enospc_io(io_err: &std::io::Error) -> bool {
    if io_err.kind() == std::io::ErrorKind::StorageFull {
        return true;
    }
    matches!(io_err.raw_os_error(), Some(28) | Some(112))
}

/// Alles, was ein Flush braucht, als Bündel geteilter Handles (ST-18).
///
/// `LsmStorage` ist kein `Arc`; ein Hintergrund-Task kann ihn daher nicht halten. Der Kontext
/// besteht nur aus `Arc`s bzw. klonbaren Handles, die der Store ohnehin teilt, und kann so
/// ohne Lebensdauer-Zyklus an die Flush-Schleife gegeben werden.
#[derive(Clone)]
pub(crate) struct FlushCtx {
    pub(crate) deps: crate::erasure::purge_lsm::StoreDeps,
    pub(crate) erasure: Arc<crate::erasure::StoreErasureKernel>,
}

/// Führt eine `FlushBarrier` durch WAL-Writer -> Applier aus und schreibt die eingefrorene
/// MemTable atomar als SSTable samt `WalCheckpointV5` und `FusedFlush` (`V4`, `I-12`).
pub(crate) async fn flush(ctx: &FlushCtx) -> Result<()> {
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
        let chain_base = ChainBase::from_manifest(&storage.manifest).await;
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
        let time_index_bytes = barrier.time_index_bytes;
        let actor_state_bytes = barrier.actor_state_bytes;
        let frozen_views = barrier.frozen_views;

        if to_flush.is_empty() {
            let artifacts = write_fused_artifacts(
                &ctx.deps,
                ctx.erasure.gate_ref(),
                cut_seq,
                &time_index_bytes,
                &actor_state_bytes,
                &frozen_views,
                &chain_base,
            )
            .await?;
            let _catalog_lock = storage.catalog_mutex.lock().await;
            let manifest_entries = vec![
                crate::manifest::ManifestEntry::WalCheckpointV5(wal_checkpoint),
                crate::manifest::ManifestEntry::FusedFlush {
                    applied_seq: cut_seq,
                    sst_files: Vec::new(),
                    artifacts,
                },
            ];
            storage.manifest.append_batch(&manifest_entries).await?;
            cleanup_sealed_wals(&storage.sealed_wal_paths, ctx.erasure.pending_ref()).await;
            return Ok(());
        }

        let count = storage.segment_counter.fetch_add(1, Ordering::Relaxed);
        let sst_path = storage.data_dir.join(format!(
            "sst-{:020}-{:06}.sst",
            cut_seq.as_u64(),
            count % 1_000_000
        ));

        let phase3_res: Result<()> = build_and_commit_flush_sstable(
            ctx,
            flush_lock,
            to_flush,
            sst_path,
            cut_seq,
            wal_checkpoint,
            time_index_bytes,
            actor_state_bytes,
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
/// ist). Die neuen Segmente werden an die Kette angehängt; danach führt
/// [`merge_segment_chains`] zu lange Ketten zusammen. Alle Dateien sind vor dem Manifest-Eintrag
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
    pub(crate) async fn from_manifest(manifest: &crate::manifest::Manifest) -> Self {
        let st = manifest.state_snapshot().await;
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

/// Schreibt die Neben-Artefakte (Segmente, Zeitindex, Aktorzustand) eines Flushs. Auch der
/// Purge-Flush (`erase_wal_cut`) nutzt das: Er schneidet das WAL, also müssen die Sichten bis
/// `cut_seq` in Segmenten liegen, sonst fehlen sie nach einem Absturz (Q2, `I-STO-8`).
pub(crate) async fn write_fused_artifacts(
    storage: &crate::erasure::purge_lsm::StoreDeps,
    gate: &crate::erasure::gate::StoreGate,
    cut_seq: CommitSeq,
    time_index_bytes: &[u8],
    actor_state_bytes: &[u8],
    frozen_views: &contextra_ports::FrozenViews,
    chain_base: &ChainBase,
) -> Result<crate::manifest::FusedFlushArtifacts> {
    let io = storage.io.clone();
    let seq_val = cut_seq.as_u64();
    let mut artifacts = crate::manifest::FusedFlushArtifacts {
        segments: chain_base.artifacts.segments.clone(),
        hnsw_snapshots: chain_base.artifacts.hnsw_snapshots.clone(),
        ..Default::default()
    };

    if !time_index_bytes.is_empty() {
        let name = format!("time_index-{seq_val:020}.bin");
        let sealed = crate::sealed_blob::seal(
            storage.key_manager.as_deref(),
            crate::sealed_blob::BlobClass::TimeIndex,
            time_index_bytes,
        )?;
        io.write_atomic(&storage.data_dir.join(&name), sealed)
            .await?;
        artifacts.time_index_file = Some(name);
    }

    if !actor_state_bytes.is_empty() {
        let name = format!("actor_state-{seq_val:020}.bin");
        let sealed = crate::sealed_blob::seal(
            storage.key_manager.as_deref(),
            crate::sealed_blob::BlobClass::ActorState,
            actor_state_bytes,
        )?;
        io.write_atomic(&storage.data_dir.join(&name), sealed)
            .await?;
        artifacts.actor_state_file = Some(name);
    }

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
            io.write_atomic(&storage.data_dir.join(&name), hnsw_bytes.to_vec())
                .await?;
            // Ein neuer Snapshot ersetzt den älteren derselben Collection-Generation.
            artifacts
                .hnsw_snapshots
                .retain(|(_, f)| !f.starts_with(&prefix));
            artifacts.hnsw_snapshots.push((covered, name));
        }
    }

    // Während ein Löschauftrag sperrt, wird nicht zusammengeführt: Das Umschreiben kopierte
    // sonst Nutzbytes gesperrter Slots in neue Dateien (`D-99`). Die Kette wartet einen Flush.
    if !gate.is_active() {
        artifacts.segments = merge_segment_chains(
            &io,
            &storage.data_dir,
            seq_val,
            km,
            std::mem::take(&mut artifacts.segments),
            max_part,
        )
        .await?;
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
    }
}

/// Höchstzahl Segmente je Collection-Generation und Art, bevor zusammengeführt wird
/// (WPS-04, Startwert ohne Messung, `D-117`).
pub(crate) const MAX_SEGMENT_CHAIN: usize = 8;
/// Anzahl benachbarter Segmente, die ein Zusammenführen zu einem verschmilzt (Startwert).
pub(crate) const SEGMENT_MERGE_FACTOR: usize = 4;

/// Führt je `(tenant, col, gen, kind)` Ketten über [`MAX_SEGMENT_CHAIN`] zusammen (WPS-04).
///
/// Gewählt wird jeweils das Fenster aus [`SEGMENT_MERGE_FACTOR`] in der Kette benachbarten
/// Segmenten mit der kleinsten Summe, sofern sie `max_part` nicht übersteigt (größengestuft:
/// kleine, junge Deltas verschmelzen zuerst, große Segmente werden selten umgeschrieben).
/// Nur benachbarte Segmente: Sonst änderte sich, welcher Eintrag je Slot zuletzt gilt.
/// Das Ergebnis ersetzt das Fenster an der Position seines ältesten Segments.
async fn merge_segment_chains(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    seq_val: u64,
    km: Option<&contextra_crypto::KeyManager>,
    mut segments: Vec<crate::manifest::SegmentRef>,
    max_part: u64,
) -> Result<Vec<crate::manifest::SegmentRef>> {
    let mut merge_no = 0u32;
    loop {
        let Some(window) = pick_merge_window(&segments, max_part) else {
            return Ok(segments);
        };
        let merged = merge_window(io, data_dir, seq_val, merge_no, km, &segments, &window).await?;
        merge_no = merge_no.saturating_add(1);
        let first = window.first().copied().unwrap_or(0);
        let mut rebuilt = Vec::with_capacity(segments.len());
        for (i, seg) in segments.into_iter().enumerate() {
            if i == first {
                rebuilt.push(merged.clone());
            }
            if !window.contains(&i) {
                rebuilt.push(seg);
            }
        }
        segments = rebuilt;
    }
}

/// Indizes (aufsteigend) des zu verschmelzenden Fensters oder `None`.
fn pick_merge_window(
    segments: &[crate::manifest::SegmentRef],
    max_part: u64,
) -> Option<Vec<usize>> {
    type ChainKey = (u64, u32, u64, u8);
    let mut chains: BTreeMap<ChainKey, Vec<usize>> = BTreeMap::new();
    for (i, s) in segments.iter().enumerate() {
        chains
            .entry((
                s.tenant.as_u64(),
                s.col.as_u32(),
                s.gen.as_u64(),
                s.kind as u8,
            ))
            .or_default()
            .push(i);
    }
    let mut best: Option<(u64, Vec<usize>)> = None;
    for idx in chains.values() {
        if idx.len() <= MAX_SEGMENT_CHAIN {
            continue;
        }
        for w in idx.windows(SEGMENT_MERGE_FACTOR) {
            let sum = w
                .iter()
                .filter_map(|&i| segments.get(i))
                .fold(0u64, |a, s| a.saturating_add(s.len));
            let better = best.as_ref().is_none_or(|(b, _)| sum < *b);
            if sum <= max_part && better {
                best = Some((sum, w.to_vec()));
            }
        }
    }
    best.map(|(_, w)| w)
}

/// Liest die Segmente des Fensters, setzt sie slotweise zusammen und schreibt sie als ein
/// neues Segment derselben Art durabel. Liefert den neuen Verweis.
async fn merge_window(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    seq_val: u64,
    merge_no: u32,
    km: Option<&contextra_crypto::KeyManager>,
    segments: &[crate::manifest::SegmentRef],
    window: &[usize],
) -> Result<crate::manifest::SegmentRef> {
    use crate::csg2::Csg2Kind;
    let parts: Vec<&crate::manifest::SegmentRef> =
        window.iter().filter_map(|&i| segments.get(i)).collect();
    let Some(head) = parts.first().copied() else {
        return Err(ContextraError::Internal("leeres Merge-Fenster".into()));
    };
    let mut acc = crate::csg2::ViewAccumulator::default();
    for seg in &parts {
        let bytes = crate::csg2::read_checked_segment(io, data_dir, seg).await?;
        acc.add_segment(seg.kind, bytes, &seg.file, km)?;
    }
    let none = std::collections::BTreeSet::new();
    let (tenant, col, gen) = (head.tenant, head.col, head.gen);
    let (bytes, tag, blake3_prefix) = match head.kind {
        Csg2Kind::Vector => {
            let (b, _, p) =
                crate::csg2::encode_csg2_vector(tenant, col, gen, &acc.vectors(), &none, km)?;
            (b, "vec", p)
        }
        Csg2Kind::Text => {
            let (b, _, p) = crate::csg2::encode_csg2_text(
                tenant,
                col,
                gen,
                &acc.doc_lengths(),
                &acc.postings(),
                &none,
                km,
            )?;
            (b, "txt", p)
        }
        Csg2Kind::Vis => {
            let (b, _, p) = crate::csg2::encode_csg2_vis(tenant, col, gen, &acc.vis(), km)?;
            (b, "vis", p)
        }
    };
    let slot_lo = parts.iter().map(|s| s.slot_lo).min().unwrap_or(0);
    let slot_hi = parts.iter().map(|s| s.slot_hi).max().unwrap_or(0);
    let file = format!(
        "{tag}-t{}-c{}-g{}-s{seq_val:020}-l{slot_lo:010}-m{merge_no:04}.csg",
        tenant.as_u64(),
        col.as_u32(),
        gen.as_u64()
    );
    let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    io.write_atomic(&data_dir.join(&file), bytes).await?;
    Ok(crate::manifest::SegmentRef {
        kind: head.kind,
        tenant,
        col,
        gen,
        slot_lo,
        slot_hi,
        file,
        blake3_prefix,
        len,
    })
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
async fn write_collection_segments(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    seq_val: u64,
    col: &contextra_ports::FrozenCollectionView,
    (lo, hi): (u32, u32),
    gated_slots: &std::collections::BTreeSet<contextra_types::ChunkSlot>,
    km: Option<&contextra_crypto::KeyManager>,
    out: &mut Vec<crate::manifest::SegmentRef>,
) -> Result<()> {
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
        let (b, _, p) = crate::csg2::encode_csg2_text(
            col.tenant,
            col.col,
            col.gen,
            &doc_lengths,
            &postings,
            gated_slots,
            km,
        )?;
        encoded.push((Csg2Kind::Text, "txt", b, p));
    }
    if !vis.is_empty() {
        let (b, _, p) = crate::csg2::encode_csg2_vis(col.tenant, col.col, col.gen, &vis, km)?;
        encoded.push((Csg2Kind::Vis, "vis", b, p));
    }

    for (kind, tag, bytes, blake3_prefix) in encoded {
        let file = format!(
            "{tag}-t{}-c{}-g{}-s{seq_val:020}-l{lo:010}.csg",
            col.tenant.as_u64(),
            col.col.as_u32(),
            col.gen.as_u64()
        );
        let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        io.write_atomic(&data_dir.join(&file), bytes).await?;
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
    time_index_bytes: Vec<u8>,
    actor_state_bytes: Vec<u8>,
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
        for (v, seq, tx) in retained {
            builder.add(&k, &v, seq, tx).await?;
        }
    }

    builder.finish().await?;

    let reader = SstableReader::open_with_vfs(
        &sst_path,
        Arc::clone(&storage.block_cache),
        storage.key_manager.clone(),
        Arc::clone(storage.io.vfs()),
    )
    .await?;
    reader.raise_history_floor(history_floor);

    let artifacts = write_fused_artifacts(
        &ctx.deps,
        ctx.erasure.gate_ref(),
        cut_seq,
        &time_index_bytes,
        &actor_state_bytes,
        &frozen_views,
        &chain_base,
    )
    .await?;

    let keep_artifacts = derived_artifact_names(&artifacts);
    let manifest_entries = vec![
        crate::manifest::ManifestEntry::Add {
            path: sst_path.clone(),
            max_tx: cut_seq.as_u64(),
        },
        crate::manifest::ManifestEntry::WalCheckpointV5(wal_checkpoint),
        crate::manifest::ManifestEntry::FusedFlush {
            applied_seq: cut_seq,
            sst_files: vec![sst_path],
            artifacts,
        },
    ];

    let commit = FlushCommit {
        io: storage.io.clone(),
        data_dir: storage.data_dir.clone(),
        _flush_lock: flush_lock,
        catalog_lock: Arc::clone(&storage.catalog_mutex).lock_owned().await,
        manifest: Arc::clone(&storage.manifest),
        manifest_entries,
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
        keep_artifacts,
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

/// Präfixe der Einzeldatei-Artefakte, von denen nach einem Flush nur die jüngste gilt (ST-14).
const SINGLETON_ARTIFACT_PREFIXES: [&str; 3] = ["time_index-", "actor_state-", "vis_table-"];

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

/// Alle abgeleiteten Dateien, die das Manifest über `artifacts` referenziert (Keep-Menge, WPS-05).
pub(crate) fn derived_artifact_names(
    artifacts: &crate::manifest::FusedFlushArtifacts,
) -> std::collections::BTreeSet<String> {
    let singletons = [
        &artifacts.time_index_file,
        &artifacts.actor_state_file,
        &artifacts.vis_table_file,
    ]
    .into_iter()
    .flatten()
    .cloned();
    let segments = artifacts.segments.iter().map(|s| s.file.clone());
    let hnsw = artifacts.hnsw_snapshots.iter().map(|(_, f)| f.clone());
    singletons.chain(segments).chain(hnsw).collect()
}

/// Dateiklasse „abgeleitet“ (§3.1): vom Store aus Sichten erzeugt und jederzeit aus Manifest
/// plus WAL ersetzbar. Nur solche Dateien darf die Mengendifferenz löschen.
pub(crate) fn is_derived_file(name: &str) -> bool {
    let singleton = name.ends_with(".bin")
        && (SINGLETON_ARTIFACT_PREFIXES
            .iter()
            .any(|p| name.starts_with(p))
            || name.starts_with("hnsw-"));
    let segment = name.ends_with(".csg");
    // Altformat (`store_format` 6): kommt nur als Rest eines Abbruchs vor.
    let legacy_segment = name.ends_with(".vseg") || name.ends_with(".tseg");
    singleton || segment || legacy_segment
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

/// Entfernt überholte Einzeldatei-Artefakte (ST-14) und WAL-Segmente unter dem neuen
/// Checkpoint (ST-17, auch Reste früherer Läufe). Nur nach durablem Manifest aufrufen.
///
/// Arbeitet per Verzeichnis-Scan statt über eine Merkliste: Bleibt eine Datei nach einem
/// Fehler liegen (oder stammt sie aus einem Lauf vor einem Absturz), räumt der nächste
/// Flush sie mit ab. Gelöscht wird über `PendingDelete` (Liste, `remove`, `sync_dir`).
async fn cleanup_obsolete_artifacts(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    keep: &std::collections::BTreeSet<String>,
    min_replay_seg_id: u32,
    pending_delete: &Arc<PendingDelete>,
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
    keep_artifacts: std::collections::BTreeSet<String>,
    _flush_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    catalog_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    manifest: Arc<crate::manifest::Manifest>,
    manifest_entries: Vec<crate::manifest::ManifestEntry>,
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
            .commit_via(&self.manifest, &self.manifest_entries)
            .await?;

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

        cleanup_sealed_wals(&self.sealed_wal_paths, &self.pending_delete).await;
        // Der Flush ist bereits durabel; ein Aufräumfehler darf ihn nicht als
        // fehlgeschlagen melden. Liegengebliebenes räumt der nächste Flush ab.
        if let Err(e) = cleanup_obsolete_artifacts(
            &self.io,
            &self.data_dir,
            &self.keep_artifacts,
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
