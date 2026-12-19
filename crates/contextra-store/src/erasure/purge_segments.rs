//! WPS-06: Löschschichten für Segmente (G3-Neuschreiben und Rest-Erkennung).
//!
//! Vektor- und Text-Segmente tragen Nutzdaten je `ChunkSlot`. Ein Slot gehört zum Löschauftrag,
//! wenn sein Datensatzschlüssel (`record_key`) im Scope liegt. Das Neuschreiben ersetzt jedes
//! betroffene Segment durch eine Kopie ohne diese Nutzdaten (Vektor: Nullzeile, Text: keine
//! Postings und keine Dokumentlänge; `D-99`), verwirft den HNSW-Snapshot der Collection
//! (`D-98`, Suche fällt auf flach zurück) und entsorgt die alten Dateien erst nach dem durablen
//! Manifest. Vis-Segmente tragen nur Sequenzen und sind keine Restschicht.
//!
//! Erkennung und Neuschreiben nutzen denselben Dekoder wie der Produktionsleser (`D-102`).

use crate::csg2::{
    decode_csg2_text, decode_csg2_text_with_fp, decode_csg2_vector, encode_csg2_text_with_fp,
    Csg2Kind,
};
use crate::erasure::gate::GateSnapshot;
use crate::erasure::pending::PendingDelete;
use crate::erasure::purge_lsm::StoreDeps;
use crate::manifest::{FusedFlushArtifacts, SegmentRef};
use crate::wal::KeyManager;
use bytes::Bytes;
use contextra_ports::erasure::{ErasureError, KeyScope};
use contextra_ports::gate::DiscardRule;
use contextra_types::{ChunkSlot, Result, Seq};
use std::collections::BTreeSet;
use std::path::PathBuf;
#[cfg(test)]
use std::sync::atomic::Ordering;
use std::sync::Arc;

/// Schicht eines Segments im Nachweis; `None` für Vis-Segmente (keine Nutzdaten).
pub(crate) fn payload_kind_matches(kind: Csg2Kind, want: Csg2Kind) -> bool {
    kind == want && kind != Csg2Kind::Vis
}

/// Slots eines dekodierten Segments, die Nutzdaten tragen, mit ihrem Datensatzschlüssel.
/// Liefert `(slot, key)` in Slot-Reihenfolge; Vis-Segmente liefern nichts.
pub(crate) fn payload_slots(
    seg: &SegmentRef,
    bytes: Bytes,
    km: Option<&KeyManager>,
) -> Result<Vec<(ChunkSlot, Bytes)>> {
    let mut slots: BTreeSet<ChunkSlot> = BTreeSet::new();
    match seg.kind {
        Csg2Kind::Vector => {
            let (_, v) = decode_csg2_vector(bytes, &seg.file, km)?;
            // Nullzeilen (`D-99`) tragen keine Nutzdaten mehr.
            slots.extend(
                v.into_iter()
                    .filter(|(_, _, values)| !values.is_empty())
                    .map(|(s, _, _)| s),
            );
        }
        Csg2Kind::Text => {
            let (_, dl, postings) = decode_csg2_text(bytes, &seg.file, km)?;
            slots.extend(dl.into_iter().map(|(s, _)| s));
            for (_, list) in postings {
                slots.extend(list.into_iter().map(|(s, _)| s));
            }
        }
        Csg2Kind::Vis => {}
    }
    Ok(slots
        .into_iter()
        .map(|s| {
            (
                s,
                crate::record::record_key(seg.tenant, seg.col, seg.gen, s),
            )
        })
        .collect())
}

/// Slots mit Nutzdaten, deren Datensatzschlüssel `erase` trifft.
fn residual_slots(
    seg: &SegmentRef,
    bytes: Bytes,
    km: Option<&KeyManager>,
    erase: &Eraser<'_>,
) -> Result<BTreeSet<ChunkSlot>> {
    Ok(payload_slots(seg, bytes, km)?
        .into_iter()
        .filter(|(_, key)| erase.hits(key))
        .map(|(s, _)| s)
        .collect())
}

/// Was ein Neuschreiben entfernt: der eigene Scope und, gebündelt nach `D-99` Nr. 2, die
/// Schlüssel aller anderen Jobs, deren Purge schon begonnen hat (`GatePhase::Erased`).
/// `Restricted`-Jobs sind noch abbrechbar; `discard_rule` hält ihre Daten (`Keep`).
pub(crate) struct Eraser<'a> {
    keys: &'a KeyScope,
    gate: &'a GateSnapshot,
    /// Obere Schranke der Einfüge-Seq aller Slots der Kette (Seq des letzten `FusedFlush`).
    chain_seq: Seq,
}

impl Eraser<'_> {
    fn hits(&self, key: &[u8]) -> bool {
        self.keys.contains(key)
            || self.gate.discard_rule(key, self.chain_seq) == DiscardRule::MayDrop
    }
}

/// Dateiname der neu geschriebenen Kopie: alter Stamm ohne frühere `-x…`-Endung plus Zähler.
fn rewritten_name(old: &str, n: u64) -> String {
    let stem = old.strip_suffix(".csg").unwrap_or(old);
    let stem = match stem.rfind("-x") {
        Some(pos)
            if stem
                .get(pos.saturating_add(2)..)
                .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())) =>
        {
            stem.get(..pos).unwrap_or(stem)
        }
        _ => stem,
    };
    format!("{stem}-x{n:06}.csg")
}

/// Wählt einen neuen Dateinamen, der nach einem Neustart nie mit `old` kollidiert.
#[cfg(test)]
fn next_rewritten_name(old: &str, counter: &std::sync::atomic::AtomicU64) -> String {
    loop {
        let n = counter.fetch_add(1, Ordering::Relaxed) % 1_000_000;
        let candidate = rewritten_name(old, n);
        if candidate != old {
            return candidate;
        }
    }
}

/// Kodiert ein Segment ohne die Nutzdaten von `erased` neu.
fn rewrite_bytes(
    seg: &SegmentRef,
    bytes: Bytes,
    km: Option<&KeyManager>,
    erased: &BTreeSet<ChunkSlot>,
) -> Result<(Vec<u8>, [u8; 8])> {
    let (out, prefix) = match seg.kind {
        Csg2Kind::Vector => {
            let (_, v) = decode_csg2_vector(bytes, &seg.file, km)?;
            let (b, _, p) =
                crate::csg2::encode_csg2_vector(seg.tenant, seg.col, seg.gen, &v, erased, km)?;
            (b, p)
        }
        Csg2Kind::Text => {
            let (_, fp, dl, postings) = decode_csg2_text_with_fp(bytes, &seg.file, km)?;
            let (b, _, p) = encode_csg2_text_with_fp(
                seg.tenant, seg.col, seg.gen, &dl, &postings, erased, km, fp,
            )?;
            (b, p)
        }
        Csg2Kind::Vis => {
            return Err(contextra_types::ContextraError::Internal(
                "Vis-Segmente werden nicht neu geschrieben".into(),
            ))
        }
    };
    Ok((out, prefix))
}

/// Geplantes Neuschreiben eines Segments.
struct Rewrite {
    index: usize,
    erased: BTreeSet<ChunkSlot>,
    bytes: Bytes,
}

/// Ermittelt die betroffenen Segmente des aktuellen Manifest-Stands.
async fn plan(
    deps: &StoreDeps,
    artifacts: &FusedFlushArtifacts,
    erase: &Eraser<'_>,
) -> std::result::Result<Vec<Rewrite>, ErasureError> {
    let km = deps.key_manager.as_deref();
    let mut out = Vec::new();
    for (index, seg) in artifacts.segments.iter().enumerate() {
        if seg.kind == Csg2Kind::Vis {
            continue;
        }
        let bytes = crate::csg2::read_checked_segment(&deps.io, &deps.data_dir, seg)
            .await
            .map_err(|e| ErasureError::from((contextra_types::ErasureIoStage::Scan, &e)))?;
        let erased = residual_slots(seg, bytes.clone(), km, erase)
            .map_err(|e| ErasureError::from((contextra_types::ErasureIoStage::Scan, &e)))?;
        if !erased.is_empty() {
            out.push(Rewrite {
                index,
                erased,
                bytes,
            });
        }
    }
    Ok(out)
}

/// Bytes, die das Neuschreiben beim aktuellen Stand lesen und schreiben würde (Budget, Reserve).
pub(crate) async fn erase_segments_cost(
    deps: &StoreDeps,
    keys: &KeyScope,
    gate: &GateSnapshot,
) -> std::result::Result<u64, ErasureError> {
    crate::lsm::lock_order::operation(async move {
        // Synchronisiert gegen `segment_merge` und `flush`, damit keine zwischenzeitlich
        // abgelösten Segmente doppelt oder fehlend geplant werden (`B-56b`).
        let _flush_lock = deps.flush_mutex.lock().await;
        let state = deps.manifest.state_snapshot().await;
        let artifacts = state.latest_artifacts().clone();
        let erase = Eraser {
            keys,
            gate,
            chain_seq: Seq(state.artifacts_seq().as_u64()),
        };
        let planned = plan(deps, &artifacts, &erase).await?;
        Ok(planned
            .iter()
            .filter_map(|r| artifacts.segments.get(r.index))
            .map(|s| s.len)
            .sum())
    })
    .await
}

/// G3-Neuschreiben aller Segmente mit Resten des Scopes. Liefert `(Slots, freigegebene Bytes)`.
///
/// Abbruchsicher als Ganzes (`run_to_completion`): Neue Dateien, Manifest und Entsorgung ändern
/// Platte und Speicher gemeinsam. Ein Absturz vor dem Manifest hinterlässt nur unreferenzierte
/// Kopien (Open-Inventur entfernt sie), einer danach nur die alten Dateien (dito); der nächste
/// Lauf findet dann keine Reste mehr bzw. schreibt erneut.
pub(crate) async fn erase_segments(
    deps: &StoreDeps,
    keys: Arc<KeyScope>,
    gate: Arc<GateSnapshot>,
    pending: &Arc<PendingDelete>,
) -> std::result::Result<(u64, u64), ErasureError> {
    let owned = deps.clone();
    let pending = Arc::clone(pending);
    let handle = deps.spawner.run_to_completion(async move {
        erase_segments_inner(&owned, &keys, &gate, &pending).await
    });
    crate::erasure::purge_lsm::finish(handle).await
}

async fn erase_segments_inner(
    deps: &StoreDeps,
    keys: &KeyScope,
    gate: &GateSnapshot,
    pending: &PendingDelete,
) -> std::result::Result<(u64, u64), ErasureError> {
    let rewrite_err = |e: contextra_types::ContextraError| {
        ErasureError::from((contextra_types::ErasureIoStage::Rewrite, &e))
    };
    let swap_err = |e: contextra_types::ContextraError| {
        ErasureError::from((contextra_types::ErasureIoStage::Swap, &e))
    };
    crate::lsm::lock_order::operation(async move {
        // Kein Flush darf die Kette zwischen Planung und Manifest ändern.
        let _flush_lock = deps.flush_mutex.lock().await;
        let state = deps.manifest.state_snapshot().await;
        let mut artifacts = state.latest_artifacts().clone();
        let erase = Eraser {
            keys,
            gate,
            chain_seq: Seq(state.artifacts_seq().as_u64()),
        };
        let planned = plan(deps, &artifacts, &erase).await?;
        if planned.is_empty() {
            return Ok((0, 0));
        }

        let km = deps.key_manager.as_deref();
        let mut manifest_names = crate::lsm::ops::compaction::derived_artifact_names(&artifacts);
        let pending_names = pending.snapshot_entries().await;
        let mut obsolete: Vec<PathBuf> = Vec::new();
        let mut affected: BTreeSet<(u64, u32, u64)> = BTreeSet::new();
        let mut slots_done = 0u64;
        let mut freed = 0u64;
        for rw in planned {
            let Some(seg) = artifacts.segments.get(rw.index).cloned() else {
                continue;
            };
            let (bytes, blake3_prefix) =
                rewrite_bytes(&seg, rw.bytes, km, &rw.erased).map_err(rewrite_err)?;
            let file = crate::segments::choose_unique_segment_name(
                &deps.io,
                &deps.data_dir,
                &deps.segment_counter,
                &manifest_names,
                &pending_names,
                |n| rewritten_name(&seg.file, u64::from(n)),
            )
            .await
            .map_err(rewrite_err)?;
            manifest_names.insert(file.clone());
            let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
            deps.io
                .write_atomic(&deps.data_dir.join(&file), bytes)
                .await
                .map_err(|e| {
                    // ENOSPC ist kein Defekt, sondern `Pending { blocker: NoSpace }` (WPS-06).
                    if crate::lsm::ops::compaction::is_enospc_error(&e) {
                        ErasureError::InsufficientSpace {
                            needed: len,
                            available: 0,
                        }
                    } else {
                        rewrite_err(e)
                    }
                })?;
            freed = freed.saturating_add(seg.len.saturating_sub(len));
            slots_done =
                slots_done.saturating_add(u64::try_from(rw.erased.len()).unwrap_or(u64::MAX));
            affected.insert((seg.tenant.as_u64(), seg.col.as_u32(), seg.gen.as_u64()));
            obsolete.push(deps.data_dir.join(&seg.file));
            if let Some(slot) = artifacts.segments.get_mut(rw.index) {
                *slot = SegmentRef {
                    file,
                    blake3_prefix,
                    len,
                    ..seg
                };
            }
        }
        // D-98: HNSW-Snapshots betroffener Collections verwerfen; Suche fällt auf flach zurück.
        artifacts.hnsw_snapshots.retain(|(_, f)| {
            let drop = affected
                .iter()
                .any(|(t, c, g)| f.starts_with(&format!("hnsw-t{t}-c{c}-g{g}-")));
            if drop {
                obsolete.push(deps.data_dir.join(f));
            }
            !drop
        });

        let entries = state.replace_artifacts_entries(artifacts);
        {
            let _catalog = deps.catalog_mutex.lock().await;
            deps.manifest
                .append_batch(&entries)
                .await
                .map_err(swap_err)?;
        }
        pending
            .remove_after_commit(&obsolete)
            .await
            .map_err(|_| ErasureError::IoStage {
                stage: contextra_types::ErasureIoStage::Unlink,
                os_errno: None,
            })?;
        // Die alten Dateien tragen noch die Nutzdaten: Phase erst fertig, wenn sie samt
        // `sync_dir` entfernt sind; sonst wiederholbarer Fehler statt stillem Erfolg.
        if pending.any_outstanding(&obsolete).await {
            return Err(ErasureError::IoStage {
                stage: contextra_types::ErasureIoStage::Unlink,
                os_errno: None,
            });
        }
        Ok((slots_done, freed))
    })
    .await
}

/// Synchrone Rest-Erkennung für den Scanner: ruft `visit(unit_hash, key, residual)` je
/// Segment-Slot mit Nutzdaten der Art `kind` auf.
pub(crate) fn scan_segments_sync(
    deps: &StoreDeps,
    kind: Csg2Kind,
    mut visit: impl FnMut([u8; 32], &[u8]),
) -> Result<()> {
    // Der Manifest-Zustand ist nur während eines Commits kurz gesperrt; ein paralleler
    // Schreiber darf den Scan nicht scheitern lassen. Begrenzt wiederholen, erst danach
    // der wiederholbare Fehler (kein stiller Erfolg).
    const SPERR_VERSUCHE: u32 = 20_000;
    let mut artifacts = None;
    for _ in 0..SPERR_VERSUCHE {
        artifacts = deps.manifest.try_latest_artifacts();
        if artifacts.is_some() {
            break;
        }
        std::thread::yield_now();
    }
    let Some(artifacts) = artifacts else {
        return Err(contextra_types::ContextraError::Storage(
            "manifest locked during synchronous segment scan".into(),
        ));
    };
    let km = deps.key_manager.as_deref();
    for seg in artifacts
        .segments
        .iter()
        .filter(|s| payload_kind_matches(s.kind, kind))
    {
        let raw = deps.io.vfs().read(&deps.data_dir.join(&seg.file))?;
        let bytes = Bytes::from(raw);
        crate::csg2::check_segment_ref(seg, &bytes)?;
        for (slot, key) in payload_slots(seg, bytes, km)? {
            let mut h = blake3::Hasher::new();
            h.update(seg.file.as_bytes());
            h.update(&slot.as_u32().to_le_bytes());
            visit(*h.finalize().as_bytes(), key.as_ref());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{next_rewritten_name, rewritten_name};

    #[test]
    fn next_rewritten_name_never_collides_with_existing_suffix() {
        use std::sync::atomic::AtomicU64;
        let counter = AtomicU64::new(1);
        assert_eq!(
            next_rewritten_name("txt-t0-c1-g0-s1-l0-x000001.csg", &counter),
            "txt-t0-c1-g0-s1-l0-x000002.csg"
        );
    }

    #[test]
    fn rewritten_name_replaces_previous_suffix() {
        assert_eq!(
            rewritten_name("vec-t0-c1-g0-s1-l0.csg", 7),
            "vec-t0-c1-g0-s1-l0-x000007.csg"
        );
        assert_eq!(
            rewritten_name("vec-t0-c1-g0-s1-l0-x000007.csg", 9),
            "vec-t0-c1-g0-s1-l0-x000009.csg"
        );
        assert_eq!(rewritten_name("a-xyz.csg", 1), "a-xyz-x000001.csg");
    }
}
