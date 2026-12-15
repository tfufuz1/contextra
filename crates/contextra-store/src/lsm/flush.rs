//! # MemTable-Flush-Mechanismus (Ring 1)
//!
//! Schreibt volle MemTables als neue L0-SSTables asynchron auf Platte.

use super::*;
use contextra_types::{ContextraError, Result};
use std::sync::Arc;

impl LsmStorage {
    pub async fn force_flush(&self) -> Result<()> {
        self.flush().await
    }

    /// Führt zu lange Segmentketten sofort zusammen (derselbe Pfad wie der Hintergrund-Job).
    /// Liefert die Zahl ersetzter Fenster. Für Tests und Wartung.
    #[doc(hidden)]
    pub async fn force_segment_merge(&self) -> Result<u64> {
        crate::lsm::ops::segment_merge::merge_pass(
            &self.flush_ctx,
            &self.lifetime.spawner().cancel_token(),
        )
        .await
    }

    /// Pausiert bzw. startet den Merge-Job (Test-Naht für `T-FLUSH-2`).
    #[doc(hidden)]
    pub fn set_segment_merge_paused(&self, paused: bool) {
        self.flush_ctx.merge.set_paused(paused);
    }

    /// Anzahl ersetzter Merge-Fenster seit dem Start (Zähler für `T-FLUSH-2`).
    #[doc(hidden)]
    pub fn merged_segment_windows(&self) -> u64 {
        self.flush_ctx.merge.merged_windows()
    }

    /// Fehlgeschlagene Merge-Läufe seit dem Start (Fehler werden nicht verschluckt, `Q8`).
    #[doc(hidden)]
    pub fn failed_segment_merges(&self) -> u64 {
        self.flush_ctx.merge.failed_passes()
    }

    /// Evaluates whether compaction should run and performs it if needed.
    /// Uses the persistent CompactionEngine instance to maintain a stable counter
    /// across calls, preventing SSTable filename collisions (audit H-3).
    #[doc(hidden)]
    pub async fn maybe_compact(&self) -> Result<bool> {
        // ST-06: nach Poison keine Änderung am Verzeichnis mehr.
        self.pipeline.ensure_unpoisoned()?;
        let res = self
            .compaction_engine
            .maybe_compact(&self.sstables, &self.config.path)
            .await;
        if let Err(ref err) = res {
            if crate::lsm::ops::compaction::is_enospc_error(err) {
                self.pipeline.set_read_only_degraded(true).await;
                return Err(contextra_types::ContextraError::ReadOnlyDegraded);
            }
        }
        res
    }
}

/// Untere und obere Grenze des Backoffs nach einem fehlgeschlagenen Auto-Flush (ST-18).
const FLUSH_BACKOFF_MIN: std::time::Duration = std::time::Duration::from_millis(10);
const FLUSH_BACKOFF_MAX: std::time::Duration = std::time::Duration::from_secs(1);

/// Prüfabstand für die Rückkehr aus `ReadOnlyDegraded` (SPEC §9.1).
const SPACE_CHECK_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5);

/// Hebt `ReadOnlyDegraded` auf, sobald wieder `required_free` Bytes frei sind (`SB-33`).
///
/// Ein fehlgeschlagener Abfrageaufruf lässt den Zustand bestehen. Die Schwelle ist eine
/// Vorhersage: Reicht der Platz doch nicht, setzt der nächste Flush den Zustand erneut.
pub(crate) async fn run_space_recovery(
    pipeline: crate::lsm::actor::Mfw5PipelineHandle,
    free_space: Arc<crate::io_seam::FreeSpaceProbe>,
    data_dir: std::path::PathBuf,
    required_free: u64,
    reserve: Arc<crate::lsm::reserve::EraseReserve>,
    flush_notify: Arc<tokio::sync::Notify>,
    cancel: tokio_util::sync::CancellationToken,
) {
    loop {
        tokio::select! {
            () = cancel.cancelled() => return,
            () = tokio::time::sleep(SPACE_CHECK_INTERVAL) => {}
        }
        if !pipeline.is_read_only_degraded() || pipeline.is_poisoned() {
            continue;
        }
        match free_space(&data_dir) {
            Ok(free) if free >= required_free => {
                // Erst die Reserve wiederherstellen, dann Writes annehmen.
                let filling = Arc::clone(&reserve);
                match tokio::task::spawn_blocking(move || filling.refill()).await {
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => {
                        tracing::warn!(%error, "RESERVE nicht anlegbar, Store bleibt read-only");
                        continue;
                    }
                    Err(error) => {
                        tracing::warn!(%error, "RESERVE-Task abgebrochen");
                        continue;
                    }
                }
                tracing::info!(free, required_free, "Wieder Platz, Store nimmt Writes an");
                pipeline.set_read_only_degraded(false).await;
                flush_notify.notify_one();
            }
            Ok(free) => tracing::debug!(free, required_free, "Store bleibt read-only"),
            Err(error) => tracing::warn!(%error, "Freier Platz nicht abfragbar"),
        }
    }
}

/// Hintergrund-Flush (ST-18): wartet auf das Signal des Appliers und schreibt die MemTable.
///
/// Läuft ausschließlich über den `StoreSpawner` und endet mit dessen `CancellationToken`.
/// Ein laufender Flush wird nie mitten im Schreiben abgebrochen; nur das Warten ist
/// abbrechbar. Fehler werden nicht verschluckt:
/// - `ReadOnlyDegraded` (z. B. ENOSPC) und Poison: der Store nimmt keine Schreiber mehr an,
///   die Schleife endet; der Zustand bleibt über `health()` sichtbar.
/// - sonstige Fehler: `health = FlushFailing`, protokollieren, begrenzter verdoppelnder
///   Backoff, dann neuer Versuch. Erfolg löscht das Flush-Bit in `health`.
pub(crate) async fn run_flush_loop(
    ctx: crate::lsm::ops::compaction::FlushCtx,
    notify: Arc<tokio::sync::Notify>,
    health: Arc<super::health::HealthState>,
    cancel: tokio_util::sync::CancellationToken,
) {
    let mut backoff = FLUSH_BACKOFF_MIN;
    let mut retry_pending = false;
    loop {
        if !retry_pending {
            tokio::select! {
                () = cancel.cancelled() => return,
                () = notify.notified() => {}
            }
        }
        if cancel.is_cancelled() {
            return;
        }
        match crate::lsm::ops::compaction::flush(&ctx).await {
            Ok(()) => {
                health.set_flush_failing(false);
                backoff = FLUSH_BACKOFF_MIN;
                retry_pending = false;
            }
            Err(ContextraError::ReadOnlyDegraded) => {
                tracing::error!("Auto-Flush: Store read-only (Platte voll)");
                // `run_space_recovery` weckt die Schleife, sobald wieder Platz ist.
                retry_pending = false;
            }
            Err(err) if ctx.deps.pipeline.is_poisoned() => {
                tracing::error!(error = %err, "Auto-Flush: Journal vergiftet, Schleife endet");
                return;
            }
            Err(err) => {
                if cancel.is_cancelled() {
                    return;
                }
                health.set_flush_failing(true);
                tracing::error!(error = %err, ?backoff, "Auto-Flush fehlgeschlagen, neuer Versuch");
                tokio::select! {
                    () = cancel.cancelled() => return,
                    () = tokio::time::sleep(backoff) => {}
                }
                backoff = backoff.saturating_mul(2).min(FLUSH_BACKOFF_MAX);
                retry_pending = true;
            }
        }
    }
}
