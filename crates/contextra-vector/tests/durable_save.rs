#![cfg(feature = "ports-compat")]
// Integration test: unwrap/expect/indexing permitted
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
// FILE-CONTEXT
// ZWECK: Durability-Verhalten des HNSW-Save-Pfads (WP-2 / WP-5.2).
// Invariante: INV-VEC-ATOMIC-1, INV-VEC-FSYNC-1 (Poisoning, keine Temp-Kollision, Sweep beim Laden).

use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};
use std::path::Path;
use std::sync::Arc;

async fn populated(n: u64) -> HnswIndex {
    let index = HnswIndex::try_new(HnswConfig {
        dimension: 4,
        ..Default::default()
    })
    .unwrap();
    for i in 1..=n {
        let tx = TxId::new(i);
        let f = i as f32;
        index
            .insert(tx, DocId::from(i), &[f, 1.0, 0.5, 0.25])
            .await
            .unwrap();
        index.commit(tx).await.unwrap();
    }
    index
}

fn tmp_count(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .unwrap()
        .filter(|e| {
            e.as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".tmp")
        })
        .count()
}

#[tokio::test]
async fn save_leaves_no_tmp_and_is_loadable() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.hnsw");
    let index = populated(20).await;
    index.save(&path).unwrap();
    assert_eq!(tmp_count(dir.path()), 0);

    let reloaded = HnswIndex::try_new(HnswConfig {
        dimension: 4,
        ..Default::default()
    })
    .unwrap();
    reloaded.load_mmap(&path).unwrap();
}

#[tokio::test]
async fn load_sweeps_stale_tmp_of_same_target_only() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.hnsw");
    let index = populated(5).await;
    index.save(&path).unwrap();
    std::fs::write(dir.path().join(".a.hnsw.99.0.deadbeef.tmp"), b"junk").unwrap();
    std::fs::write(dir.path().join(".b.hnsw.99.0.deadbeef.tmp"), b"junk").unwrap();

    let reloaded = HnswIndex::try_new(HnswConfig {
        dimension: 4,
        ..Default::default()
    })
    .unwrap();
    reloaded.load_mmap(&path).unwrap();
    assert!(!dir.path().join(".a.hnsw.99.0.deadbeef.tmp").exists());
    assert!(dir.path().join(".b.hnsw.99.0.deadbeef.tmp").exists());
}

#[tokio::test]
async fn parallel_saves_to_same_target_do_not_collide() {
    let dir = tempfile::tempdir().unwrap();
    let path = Arc::new(dir.path().join("p.hnsw"));
    let index = Arc::new(populated(30).await);
    let handles: Vec<_> = (0..6)
        .map(|_| {
            let (i, p) = (index.clone(), path.clone());
            std::thread::spawn(move || {
                for _ in 0..10 {
                    i.save(&*p).unwrap();
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    assert_eq!(tmp_count(dir.path()), 0);
    let reloaded = HnswIndex::try_new(HnswConfig {
        dimension: 4,
        ..Default::default()
    })
    .unwrap();
    reloaded.load_mmap(&*path).unwrap();
}

#[tokio::test]
async fn rename_failure_poisons_until_reload() {
    let dir = tempfile::tempdir().unwrap();
    let good = dir.path().join("good.hnsw");
    let index = populated(10).await;
    index.save(&good).unwrap();

    // Ziel ist ein nicht-leeres Verzeichnis: rename(file -> dir) schlägt fehl.
    let bad = dir.path().join("bad.hnsw");
    std::fs::create_dir(&bad).unwrap();
    std::fs::write(bad.join("occupied"), b"x").unwrap();
    let err = index
        .save(&bad)
        .expect_err("rename onto non-empty dir must fail");
    assert!(
        err.to_string().contains("durable HNSW commit failed"),
        "{err}"
    );
    assert_eq!(
        tmp_count(dir.path()),
        0,
        "temp file must be removed after failed rename"
    );

    // Poisoned: auch ein Save auf einen gültigen Pfad wird verweigert (kein stiller Retry).
    let err = index
        .save(&good)
        .expect_err("poisoned index must refuse saves");
    assert!(err.to_string().contains("durability poisoned"), "{err}");

    // Neuladen hebt die Vergiftung auf.
    index.load_mmap(&good).unwrap();
    index.save(&good).unwrap();
}

#[tokio::test]
async fn erase_and_persist_removes_erased_vector_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("erased.hnsw");
    let index = populated(20).await;
    let erased_vector = [1.0f32, 1.0, 0.5, 0.25];
    let erased_bytes: Vec<u8> = erased_vector
        .iter()
        .flat_map(|value| value.to_le_bytes())
        .collect();

    let receipt = index
        .erase_and_persist(contextra_vector::DocId::new(1), &path)
        .unwrap();
    assert!(receipt.ram_zeroized);
    assert!(receipt.on_disk_rewritten);

    let bytes = std::fs::read(&path).unwrap();
    assert!(
        !bytes
            .windows(erased_bytes.len())
            .any(|window| window == erased_bytes.as_slice()),
        "erased vector bytes must not remain in the rewritten snapshot"
    );
}
