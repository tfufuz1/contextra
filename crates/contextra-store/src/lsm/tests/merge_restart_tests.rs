//! # Reproduktion: Manifest referenziert fehlendes Merge-Segment nach Neustart (`B-40`)
//!
//! Befund aus `storebench` (100.000 Dokumente): Nach Aufbau und Neustart verweist das Manifest
//! auf eine `-m`-Segmentdatei, die auf der Platte fehlt. Diese Tests bauen mit laufendem
//! Merge-Job lange Segmentketten, schließen sofort (wie `--settle-secs 0`) und öffnen erneut.
//! Nach jedem Zyklus muss jede vom Manifest referenzierte Datei existieren.

use super::segment_merge_tests::{put_slot, setup_collection, MiniApplier};
use super::*;
use tempfile::TempDir;

/// Prüft jede abgeleitete Datei aus `latest_artifacts` und jede `live()`-SSTable auf Existenz.
async fn missing_referenced_files(store: &LsmStorage, dir: &std::path::Path) -> Vec<String> {
    let snap = store.flush_ctx.deps.manifest.state_snapshot().await;
    let mut names = crate::lsm::ops::compaction::derived_artifact_names(snap.latest_artifacts());
    for name in snap.live().keys() {
        names.insert(name.to_path_buf().to_string_lossy().into_owned());
    }
    names
        .into_iter()
        .filter(|n| !dir.join(n).exists())
        .collect()
}

async fn run_cycles(seed: u64) {
    let dir = TempDir::new().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let mut next_slot = 0u32;
    for cycle in 0..4u32 {
        let applier = Arc::new(MiniApplier::default());
        let store = LsmStorage::open_with_applier(cfg.clone(), applier)
            .await
            .unwrap();
        let missing = missing_referenced_files(&store, dir.path()).await;
        assert!(
            missing.is_empty(),
            "seed {seed}, Zyklus {cycle}: nach Öffnen fehlen referenzierte Dateien: {missing:?}"
        );
        if cycle == 0 {
            setup_collection(&store).await;
        }
        // Schwankende Flush-Größen (fester Seed) erzeugen verschiedene Merge-Fenster.
        let mut x = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(cycle as u64 + 1);
        for _ in 0..24 {
            x = x
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let count = 1 + (x >> 60) as u32 % 4;
            for _ in 0..count {
                put_slot(&store, next_slot).await;
                next_slot += 1;
            }
            store.force_flush().await.unwrap();
        }
        // Sofort schließen, der Merge-Job kann noch laufen.
        store.close().await.unwrap();
    }
    let applier = Arc::new(MiniApplier::default());
    let store = LsmStorage::open_with_applier(cfg, applier).await.unwrap();
    let missing = missing_referenced_files(&store, dir.path()).await;
    assert!(
        missing.is_empty(),
        "seed {seed}, letzter Zyklus: fehlende referenzierte Dateien: {missing:?}"
    );
    store.close().await.unwrap();
}

/// Variante A, kurz für den normalen Lauf: drei feste Seeds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
async fn b40_reopen_after_close_during_merge_keeps_referenced_files() {
    for seed in 0..3u64 {
        run_cycles(seed).await;
    }
}

/// Variante A, 20 feste Seeds (Debug rund 320 s, Spitze rund 1,7 GiB). Befehl in `BACKLOG.md`.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "Laufzeit rund 5 Minuten; B-40, Befehl im Crate-Backlog"]
async fn b40_reopen_after_close_during_merge_keeps_referenced_files_20_seeds() {
    for seed in 0..20u64 {
        run_cycles(seed).await;
    }
}
