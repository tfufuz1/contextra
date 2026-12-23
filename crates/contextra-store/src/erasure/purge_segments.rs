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
use crate::erasure::gate::scope_contains;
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
        scope_contains(self.keys, key)
            || self.gate.discard_rule(key, self.chain_seq) == DiscardRule::MayDrop
    }

    /// Billiger Ausschluss ohne Lesen: Alle Nutzdaten eines Segments liegen in
    /// `[slot_lo, slot_hi)` seines Manifest-Verweises. Überlappt kein Scope diesen
    /// Schlüsselbereich, bleibt die Datei unberührt. `false` nur, wenn das sicher ist.
    fn may_touch(&self, seg: &SegmentRef) -> bool {
        if seg.kind == Csg2Kind::Vis {
            return false;
        }
        let Some(last) = seg.slot_hi.checked_sub(1).filter(|l| *l >= seg.slot_lo) else {
            // Leerer oder unbekannter Bereich: nie ausschließen.
            return true;
        };
        let key = |slot| crate::record::record_key(seg.tenant, seg.col, seg.gen, ChunkSlot(slot));
        let (lo, hi) = (key(seg.slot_lo), key(last));
        self.keys.could_overlap_range(&lo, &hi)
            || self.gate.may_drop_in_range(&lo, &hi, self.chain_seq)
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

/// Neu kodiertes Segment ohne die gelöschten Nutzdaten.
struct Rewritten {
    bytes: Vec<u8>,
    blake3_prefix: [u8; 8],
    erased_slots: u64,
}

/// Dekodiert `seg` genau einmal und kodiert es ohne die getroffenen Slots neu;
/// `None`, wenn kein Slot mit Nutzdaten getroffen ist.
fn rewrite_segment(
    seg: &SegmentRef,
    bytes: Bytes,
    km: Option<&KeyManager>,
    erase: &Eraser<'_>,
) -> Result<Option<Rewritten>> {
    let hit = |slot: ChunkSlot| {
        erase.hits(&crate::record::record_key(
            seg.tenant, seg.col, seg.gen, slot,
        ))
    };
    let (erased, bytes, blake3_prefix) = match seg.kind {
        Csg2Kind::Vector => {
            let (_, v) = decode_csg2_vector(bytes, &seg.file, km)?;
            // Nullzeilen (`D-99`) tragen keine Nutzdaten mehr.
            let erased: BTreeSet<ChunkSlot> = v
                .iter()
                .filter(|(s, _, values)| !values.is_empty() && hit(*s))
                .map(|(s, _, _)| *s)
                .collect();
            if erased.is_empty() {
                return Ok(None);
            }
            let (out, _, prefix) =
                crate::csg2::encode_csg2_vector(seg.tenant, seg.col, seg.gen, &v, &erased, km)?;
            (erased, out, prefix)
        }
        Csg2Kind::Text => {
            let (_, fp, dl, postings) = decode_csg2_text_with_fp(bytes, &seg.file, km)?;
            let slots: BTreeSet<ChunkSlot> = dl
                .iter()
                .map(|(s, _)| *s)
                .chain(postings.iter().flat_map(|(_, l)| l.iter().map(|(s, _)| *s)))
                .collect();
            let erased: BTreeSet<ChunkSlot> = slots.into_iter().filter(|s| hit(*s)).collect();
            if erased.is_empty() {
                return Ok(None);
            }
            let (out, _, prefix) = encode_csg2_text_with_fp(
                seg.tenant, seg.col, seg.gen, &dl, &postings, &erased, km, fp,
            )?;
            (erased, out, prefix)
        }
        Csg2Kind::Vis => return Ok(None),
    };
    // TODO(DR1-18, F-04, B-535): O(N)-`CSG2`-Segment-Rewrite durch Lethe/FADE-Compaction
    // (`compaction/fade.rs`, `subject_bloom`, `sstable/fade_footer.rs`) ersetzen und Modul löschen.
    Ok(Some(Rewritten {
        bytes,
        blake3_prefix,
        erased_slots: u64::try_from(erased.len()).unwrap_or(u64::MAX),
    }))
}

/// Obere Schranke der Bytes, die das Neuschreiben lesen und schreiben würde (I/O-Budget).
/// Nutzt nur die Manifest-Verweise, liest also keine Segmentdatei.
pub(crate) async fn erase_segments_cost(
    deps: &StoreDeps,
    keys: &KeyScope,
    gate: &GateSnapshot,
) -> u64 {
    crate::lsm::lock_order::operation(async move {
        // Synchronisiert gegen `segment_merge` und `flush`, damit keine zwischenzeitlich
        // abgelösten Segmente mitgezählt werden (`B-56b`).
        let _flush_lock = deps.flush_mutex.lock().await;
        let state = deps.manifest.state_snapshot().await;
        let erase = Eraser {
            keys,
            gate,
            chain_seq: Seq(state.artifacts_seq().as_u64()),
        };
        state
            .latest_artifacts()
            .segments
            .iter()
            .filter(|s| erase.may_touch(s))
            .map(|s| s.len)
            .fold(0u64, u64::saturating_add)
    })
    .await
}

/// G3-Neuschreiben aller Segmente mit Resten des Scopes. Liefert `(Slots, freigegebene Bytes)`.
///
/// Verarbeitet Segment für Segment: Der Spitzenspeicher ist durch ein Segment begrenzt.
/// Abbruchsicher als Ganzes (`run_to_completion`): Neue Dateien, Manifest und Entsorgung ändern
/// Platte und Speicher gemeinsam. Ein Absturz vor dem Manifest hinterlässt nur unreferenzierte
/// Kopien (Open-Inventur entfernt sie), einer danach nur die alten Dateien (dito); der nächste
/// Lauf findet dann keine Reste mehr bzw. schreibt erneut.
pub(crate) async fn erase_segments(
    deps: &StoreDeps,
    keys: Arc<KeyScope>,
    gate: Arc<GateSnapshot>,
    pending: &Arc<PendingDelete>,
    reserve_bytes: u64,
) -> std::result::Result<(u64, u64), ErasureError> {
    let owned = deps.clone();
    let pending = Arc::clone(pending);
    let handle = deps.spawner.run_to_completion(async move {
        erase_segments_inner(&owned, &keys, &gate, &pending, reserve_bytes).await
    });
    crate::erasure::purge_lsm::finish(handle).await
}

/// Ergebnis des Neuschreibens, noch ohne Manifest-Commit.
#[derive(Default)]
struct Staged {
    /// Neue, noch unreferenzierte Dateien (bei Abbruch vor dem Commit zu entsorgen).
    created: Vec<PathBuf>,
    /// Alte Dateien (nach dem Commit zu entsorgen).
    obsolete: Vec<PathBuf>,
    affected: BTreeSet<(u64, u32, u64)>,
    slots_done: u64,
    freed: u64,
}

/// Schreibt betroffene Segmente nacheinander neu und ersetzt ihre Verweise in `artifacts`.
async fn stage_rewrites(
    deps: &StoreDeps,
    erase: &Eraser<'_>,
    artifacts: &mut FusedFlushArtifacts,
    pending: &PendingDelete,
    reserve_bytes: u64,
    staged: &mut Staged,
) -> std::result::Result<(), ErasureError> {
    let scan_err = |e: contextra_types::ContextraError| {
        ErasureError::from((contextra_types::ErasureIoStage::Scan, &e))
    };
    let rewrite_err = |e: contextra_types::ContextraError| {
        ErasureError::from((contextra_types::ErasureIoStage::Rewrite, &e))
    };
    let km = deps.key_manager.as_deref();
    let mut manifest_names = crate::lsm::ops::compaction::derived_artifact_names(artifacts);
    let pending_names = pending.snapshot_entries().await?;
    for slot in artifacts.segments.iter_mut() {
        if !erase.may_touch(slot) {
            continue;
        }
        let seg = slot.clone();
        let bytes = crate::csg2::read_checked_segment(&deps.io, &deps.data_dir, &seg)
            .await
            .map_err(scan_err)?;
        let Some(new) = rewrite_segment(&seg, bytes, km, erase).map_err(rewrite_err)? else {
            continue;
        };
        let len = u64::try_from(new.bytes.len()).unwrap_or(u64::MAX);
        // Platz-Preflight je Datei (§7.3.6): bereits geschriebene Kopien sind schon abgezogen.
        let needed = len.saturating_add(reserve_bytes);
        if let Ok(available) = contextra_sys::available_space(&deps.data_dir) {
            if available < needed {
                return Err(ErasureError::InsufficientSpace { needed, available });
            }
        }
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
        let path = deps.data_dir.join(&file);
        staged.created.push(path.clone());
        deps.io.write_atomic(&path, new.bytes).await.map_err(|e| {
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
        staged.freed = staged.freed.saturating_add(seg.len.saturating_sub(len));
        staged.slots_done = staged.slots_done.saturating_add(new.erased_slots);
        staged
            .affected
            .insert((seg.tenant.as_u64(), seg.col.as_u32(), seg.gen.as_u64()));
        staged.obsolete.push(deps.data_dir.join(&seg.file));
        *slot = SegmentRef {
            file,
            blake3_prefix: new.blake3_prefix,
            len,
            ..seg
        };
    }
    Ok(())
}

async fn erase_segments_inner(
    deps: &StoreDeps,
    keys: &KeyScope,
    gate: &GateSnapshot,
    pending: &PendingDelete,
    reserve_bytes: u64,
) -> std::result::Result<(u64, u64), ErasureError> {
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
        let mut staged = Staged::default();
        if let Err(e) = stage_rewrites(
            deps,
            &erase,
            &mut artifacts,
            pending,
            reserve_bytes,
            &mut staged,
        )
        .await
        {
            // Vor dem Manifest-Append referenziert nichts die Kopien: Platz sofort freigeben.
            if let Err(cleanup) = pending.remove_after_commit(&staged.created).await {
                tracing::warn!(error = %cleanup, "verworfene Segmentkopien bleiben bis zum nächsten Öffnen");
            }
            return Err(e);
        }
        let Staged {
            mut obsolete,
            affected,
            slots_done,
            freed,
            ..
        } = staged;
        if obsolete.is_empty() {
            return Ok((0, 0));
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
        pending.remove_after_commit(&obsolete).await?;
        // Die alten Dateien tragen noch die Nutzdaten: Phase erst fertig, wenn sie samt
        // `sync_dir` entfernt sind; sonst `PendingUnlink` (unterscheidbar von echtem I/O-Fehler, E-02).
        let outstanding_files = pending.count_outstanding(&obsolete).await?;
        if outstanding_files > 0 {
            return Err(ErasureError::PendingUnlink { outstanding_files });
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
