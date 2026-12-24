//! # Segmentketten-Zusammenführung als Hintergrund-Job (Ring 1, `Q8`, `WPS-04`)
//!
//! Der Flush hängt nur das Delta an die Segmentkette an. Wird eine Kette zu lang
//! ([`MAX_SEGMENT_CHAIN`]), führt dieser Job benachbarte Segmente zusammen. Er läuft nie im
//! Flush-Pfad (`I-STO-7`: Flush-Latenz bleibt proportional zum Delta) und schreibt gedrosselt
//! über denselben Token-Bucket wie die Compaction (`io_budget`).
//!
//! Ablauf je Fenster:
//! 1. **Ohne Sperre** lesen, zusammensetzen und das neue Segment durabel schreiben (`write_atomic`).
//! 2. **Unter `flush_mutex`** prüfen, dass das Fenster in der aktuellen Kette noch unverändert
//!    ist (ein Flush hängt nur an; ein Erase-Rewrite benennt Dateien um) und kein Löschauftrag
//!    sperrt (`D-99`). Dann ersetzt `replace_artifacts_entries` die Kette unter ihrem bisherigen
//!    Segmentstand; ein Flush-Eintrag wird nicht angefasst. Sonst wird die neue Datei verworfen.
//! 3. Alte Segmente entfernt `PendingDelete` erst nach dem durablen Manifest.
//!
//! Absturz vor Schritt 2: das neue Segment ist ein Waise für die Open-Inventur (`I-STO-7`).

use super::compaction::FlushCtx;
use contextra_ports::gate::ReadGate;
use contextra_types::{ContextraError, Result};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

/// Höchstzahl Segmente je Collection-Generation und Art, bevor zusammengeführt wird
/// (WPS-04, Startwert ohne Messung, `D-117`).
pub(crate) const MAX_SEGMENT_CHAIN: usize = 8;
/// Anzahl benachbarter Segmente, die ein Zusammenführen zu einem verschmilzt (Startwert).
pub(crate) const SEGMENT_MERGE_FACTOR: usize = 4;

/// Zustand des Merge-Jobs, geteilt zwischen Flush (Auslöser), Job-Schleife und Tests.
pub(crate) struct MergeJob {
    /// Weckt die Job-Schleife nach einem Flush.
    notify: tokio::sync::Notify,
    /// Test-Naht: pausiert die Schleife (der Flush-Pfad bleibt dabei unverändert).
    paused: AtomicBool,
    /// Zusammengeführte Fenster (erfolgreich im Manifest).
    merged_windows: AtomicU64,
    /// Fehlgeschlagene Läufe; der nächste Flush löst einen neuen Versuch aus.
    failed_passes: AtomicU64,
    /// Obergrenze Bytes/s (`0` = unbegrenzt), wie `max_io_bytes_per_second` der Compaction.
    max_bps: u64,
    clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
}

impl MergeJob {
    pub(crate) fn new(
        max_bps: u64,
        clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
    ) -> Self {
        Self {
            notify: tokio::sync::Notify::new(),
            paused: AtomicBool::new(false),
            merged_windows: AtomicU64::new(0),
            failed_passes: AtomicU64::new(0),
            max_bps,
            clock,
        }
    }

    /// Fordert einen Lauf an (nach jedem erfolgreichen Flush; billig, wenn nichts zu tun ist).
    pub(crate) fn request(&self) {
        self.notify.notify_one();
    }

    pub(crate) fn set_paused(&self, paused: bool) {
        self.paused.store(paused, Ordering::SeqCst);
    }

    pub(crate) fn merged_windows(&self) -> u64 {
        self.merged_windows.load(Ordering::SeqCst)
    }

    pub(crate) fn failed_passes(&self) -> u64 {
        self.failed_passes.load(Ordering::SeqCst)
    }
}

/// Job-Schleife: wartet auf `request`, führt Ketten zusammen, endet mit dem Abbruch-Token.
/// Ein laufendes Fenster wird zu Ende geführt; nur Warten und die Pause zwischen Fenstern sind
/// abbrechbar. Fehler werden gezählt und protokolliert; der nächste Flush löst den Retry aus.
pub(crate) async fn run_merge_loop(ctx: FlushCtx, cancel: tokio_util::sync::CancellationToken) {
    loop {
        tokio::select! {
            () = cancel.cancelled() => return,
            () = ctx.merge.notify.notified() => {}
        }
        if let Err(err) = merge_pass(&ctx, &cancel).await {
            ctx.merge.failed_passes.fetch_add(1, Ordering::SeqCst);
            tracing::warn!(error = %err, "Q8: Segment-Zusammenführung fehlgeschlagen, nächster Flush versucht es erneut");
        }
    }
}

/// Führt Fenster zusammen, bis keine Kette mehr über [`MAX_SEGMENT_CHAIN`] liegt.
/// Liefert die Zahl der in diesem Lauf ersetzten Fenster. Auch für Tests (`force_segment_merge`).
pub(crate) async fn merge_pass(
    ctx: &FlushCtx,
    cancel: &tokio_util::sync::CancellationToken,
) -> Result<u64> {
    let res = merge_windows(ctx, cancel).await;
    if let Err(err) = &res {
        ctx.health.set_merge_failing(true);
        // R-10: ENOSPC bei Compaction ⇒ `ReadOnlyDegraded`.
        if super::compaction::is_enospc_error(err) {
            ctx.deps.pipeline.set_read_only_degraded(true).await;
        }
    }
    res
}

async fn merge_windows(
    ctx: &FlushCtx,
    cancel: &tokio_util::sync::CancellationToken,
) -> Result<u64> {
    let deps = &ctx.deps;
    let mut done = 0u64;
    let mut bucket =
        crate::io_budget::TokenBucket::new(ctx.merge.max_bps, ctx.merge.clock.read().clone());
    while !cancel.is_cancelled() && !ctx.merge.paused.load(Ordering::SeqCst) {
        deps.pipeline.ensure_unpoisoned()?;
        // Während ein Löschauftrag sperrt, wird nicht zusammengeführt: Das Umschreiben kopierte
        // sonst Nutzbytes gesperrter Slots in neue Dateien (`D-99`). Die Kette wartet.
        if ctx.erasure.gate_ref().is_active() {
            break;
        }
        // Die Ausgabe liegt bis zur Veröffentlichung in `staging/` (`B-595`).
        let rewrite = deps.rewrite_gate.read().await;
        let state = deps.manifest.state();
        let segments = &state.latest_artifacts().segments;
        let Some(window) =
            pick_merge_window(segments, crate::segments::DEFAULT_MAX_REWRITE_FILE_BYTES)
        else {
            // Keine Kette ist mehr zu lang; ein Abbruch durch Sperre oder Pause zählt nicht.
            ctx.health.set_merge_failing(false);
            break;
        };
        let inputs: Vec<crate::manifest::SegmentRef> = window
            .iter()
            .filter_map(|&i| segments.get(i).cloned())
            .collect();
        let n = deps.segment_counter.fetch_add(1, Ordering::Relaxed);
        let merged = merge_window(
            &deps.io,
            &deps.data_dir,
            state.artifacts_seq().as_u64(),
            u32::try_from(n % 1_000_000).unwrap_or(0),
            deps.key_manager.as_deref(),
            &inputs,
        )
        .await?;
        let io_bytes = inputs
            .iter()
            .fold(merged.segment.len, |a, s| a.saturating_add(s.len));
        let committed = commit_window(ctx, &inputs, merged).await?;
        drop(rewrite);
        if committed {
            done = done.saturating_add(1);
        }
        if let Some(delay) = bucket.charge_step(io_bytes) {
            tokio::time::sleep(delay).await;
            bucket.on_sleep_complete();
        }
    }
    Ok(done)
}

/// Ergebnis von `merge_window` in `<data_dir>/staging/` vor der Publikation unter `flush_mutex`.
pub(crate) struct StagedMergeSegment {
    pub(crate) staged_path: std::path::PathBuf,
    pub(crate) segment: crate::manifest::SegmentRef,
}

async fn remove_best_effort(io: &crate::io_seam::StoreIo, path: &std::path::Path, what: &str) {
    if let Err(e) = io.remove_file(path).await {
        tracing::warn!(error = %e, path = %path.display(), "Q8: {what} nicht entfernt, Inventur räumt auf");
    }
}

/// Schritt 2 und 3 (siehe Moduldoku). `false`: Das Fenster hat sich geändert oder ein
/// Löschauftrag sperrt; die neue Datei wurde verworfen, der Aufrufer plant neu.
pub(crate) async fn commit_window(
    ctx: &FlushCtx,
    inputs: &[crate::manifest::SegmentRef],
    staged: StagedMergeSegment,
) -> Result<bool> {
    let deps = &ctx.deps;
    let staged_path = staged.staged_path;
    let mut merged = staged.segment;
    let replaced = crate::lsm::lock_order::operation(async {
        let _flush_lock = deps.flush_mutex.lock().await;
        // Erst unter dem Lock lesen: Ein Name, der während des Wartens vorgemerkt
        // wurde, darf nicht neu vergeben werden (B-511).
        let pending_names = ctx
            .erasure
            .pending_ref()
            .snapshot_entries()
            .await
            .map_err(|e| ContextraError::Storage(e.to_string().into()))?;
        let state = deps.manifest.state();
        let current = &state.latest_artifacts().segments;
        let positions: Option<Vec<usize>> = inputs
            .iter()
            .map(|i| current.iter().position(|c| c == i))
            .collect();
        let unchanged = positions
            .as_ref()
            .is_some_and(|p| p.windows(2).all(|w| matches!(w, [a, b] if a < b)));
        let (Some(positions), true, false) =
            (positions, unchanged, ctx.erasure.gate_ref().is_active())
        else {
            return Ok::<_, ContextraError>(false);
        };

        let tag = match merged.kind {
            crate::csg2::Csg2Kind::Vector => "vec",
            crate::csg2::Csg2Kind::Text => "txt",
            crate::csg2::Csg2Kind::Vis => "vis",
        };
        let seq_val = state.artifacts_seq().as_u64();
        let manifest_names = state.latest_artifacts().file_names();
        let final_name = crate::segments::choose_unique_segment_name(
            &deps.io,
            &deps.data_dir,
            &deps.segment_counter,
            &manifest_names,
            &pending_names,
            |n| {
                format!(
                    "{tag}-t{}-c{}-g{}-s{seq_val:020}-l{:010}-m{n:04}.csg",
                    merged.tenant.as_u64(),
                    merged.col.as_u32(),
                    merged.gen.as_u64(),
                    merged.slot_lo,
                )
            },
        )
        .await?;
        let final_path = deps.data_dir.join(&final_name);
        if let Err(e) = deps.io.rename(&staged_path, &final_path).await {
            remove_best_effort(&deps.io, &staged_path, "gestagetes Segment").await;
            return Err(e);
        }
        if let Err(e) = deps.io.sync_dir(&deps.data_dir).await {
            remove_best_effort(&deps.io, &final_path, "umbenanntes Segment").await;
            return Err(e);
        }
        // S-01: Portable Verzeichnisdauerhaftigkeit nach verzeichnisübergreifendem Rename.
        let staging_dir = deps.data_dir.join("staging");
        if let Err(e) = deps.io.sync_dir(&staging_dir).await {
            if !matches!(&e, ContextraError::NotFound(_))
                && !matches!(&e, ContextraError::Io(io) if io.kind() == std::io::ErrorKind::NotFound)
            {
                tracing::warn!(error = %e, "S-01: sync_dir(staging) nach Rename fehlgeschlagen");
            }
        }
        deps.io
            .write_stats()
            .record_write(crate::io_seam::IoWriteCategory::Csg2Merge, merged.len);
        merged.file = final_name;

        let first = positions.first().copied().unwrap_or(0);
        let mut artifacts = state.latest_artifacts().clone();
        artifacts.segments = current
            .iter()
            .enumerate()
            .filter_map(|(i, seg)| {
                if i == first {
                    Some(merged.clone())
                } else {
                    (!positions.contains(&i)).then(|| seg.clone())
                }
            })
            .collect();
        let edit = crate::manifest::ManifestEdit::default()
            .artifacts(state.artifacts_seq(), &artifacts)?;
        let was_poisoned = deps.manifest.poison_cause().is_some();
        let append_res = {
            let _catalog = deps.catalog_mutex.lock().await;
            deps.manifest.publish(edit).await
        };
        if let Err(e) = append_res {
            // B-511: Vergiftete `publish`-Fehler können das Segment bereits durabel
            // im Manifest referenziert haben; wie `OutputGuard::commit_via` erhalten.
            if was_poisoned || deps.manifest.poison_cause().is_none() {
                remove_best_effort(&deps.io, &final_path, "uncommitted Segment").await;
            }
            return Err(e);
        }
        Ok(true)
    })
    .await?;
    if replaced {
        ctx.merge.merged_windows.fetch_add(1, Ordering::SeqCst);
        let old: Vec<std::path::PathBuf> =
            inputs.iter().map(|s| deps.data_dir.join(&s.file)).collect();
        // Das Manifest ist durabel; ein Rest wird vom nächsten Flush über die Inventur entfernt.
        if let Err(e) = ctx.erasure.pending_ref().remove_after_commit(&old).await {
            tracing::warn!(error = %e, "Q8: alte Segmente nicht entfernt, nächster Flush räumt auf");
        }
    } else {
        // Nie referenziert: sofort aus `staging/` verwerfen.
        remove_best_effort(&deps.io, &staged_path, "verworfenes Staging-Segment").await;
    }
    Ok(replaced)
}

/// Indizes (aufsteigend) des zu verschmelzenden Fensters oder `None`.
pub(crate) fn pick_merge_window(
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

/// Liest die Segmente des Fensters, setzt sie slotweise zusammen und schreibt sie nach
/// `<data_dir>/staging/` (P1 Stufe 1). Den endgültigen Namen vergibt `commit_window` unter
/// `flush_mutex`.
pub(crate) async fn merge_window(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    seq_val: u64,
    merge_no: u32,
    km: Option<&contextra_crypto::KeyManager>,
    parts: &[crate::manifest::SegmentRef],
) -> Result<StagedMergeSegment> {
    use crate::csg2::Csg2Kind;
    let Some(head) = parts.first() else {
        return Err(ContextraError::Internal("leeres Merge-Fenster".into()));
    };
    let mut acc = crate::csg2::ViewAccumulator::default();
    for seg in parts {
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
            let (b, _, p) = crate::csg2::encode_csg2_text_with_fp(
                tenant,
                col,
                gen,
                &acc.doc_lengths(),
                &acc.postings(),
                &none,
                km,
                acc.text_analyzer_fp().unwrap_or(0),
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
    let staging_dir = data_dir.join("staging");
    io.create_dir_all(&staging_dir).await?;
    let staged_name = format!(
        "{tag}-t{}-c{}-g{}-s{seq_val:020}-l{slot_lo:010}-m{merge_no:04}.csg",
        tenant.as_u64(),
        col.as_u32(),
        gen.as_u64()
    );
    let staged_path = staging_dir.join(&staged_name);
    let len = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
    io.write_atomic(&staged_path, bytes).await?;
    Ok(StagedMergeSegment {
        staged_path,
        segment: crate::manifest::SegmentRef {
            kind: head.kind,
            tenant,
            col,
            gen,
            slot_lo,
            slot_hi,
            file: staged_name,
            blake3_prefix,
            len,
        },
    })
}
