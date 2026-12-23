//! Abnahme `B-717`: Kein Vektor geht verloren, wenn Flush und WAL-Schnitt, Neustart und
//! Verdichtung vergangen sind.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod support;

use std::path::Path;

use contextra_engine::{CollectionHandle, DocumentWrite, Engine, ExpectedVersion, SearchQuery};
use contextra_ports::StorageEngine;
use contextra_types::{DocKey, TenantId};

const DIM: usize = 16;
const DOCS: u64 = 200;
const QUERIES: u64 = 20;
const K: usize = 10;
/// Heutiger Stand: unter der HNSW-Schwelle exakt. Erlaubte Abweichung 0,01.
const MIN_RECALL: f64 = 0.99;

/// SplitMix64: fester Seed, ohne Zufallsquelle.
fn vector(seed: u64) -> Vec<f32> {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xB717;
    (0..DIM)
        .map(|_| {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            let unit = u16::try_from(z >> 48).unwrap();
            f32::from(unit) / f32::from(u16::MAX) - 0.5
        })
        .collect()
}

fn doc(i: u64) -> DocKey {
    support::key(&format!("v{i:04}"))
}

fn write(i: u64) -> DocumentWrite {
    let mut write = support::write(&format!("v{i:04}"), "text", 1, ExpectedVersion::Any);
    for chunk in &mut write.chunks {
        chunk.vector = Some(vector(i));
    }
    write
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b).map(|(x, y)| x * y).sum();
    let norm = |v: &[f32]| v.iter().map(|x| x * x).sum::<f32>().sqrt();
    dot / (norm(a) * norm(b))
}

/// Recall@10 gegen die vollständige Rechnung über die lebenden Dokumente.
async fn recall(col: &CollectionHandle, live: &[u64]) -> f64 {
    let mut found = 0usize;
    for q in 0..QUERIES {
        let query = vector(10_000 + q);
        let mut exact: Vec<(f32, u64)> = live
            .iter()
            .map(|&i| (cosine(&query, &vector(i)), i))
            .collect();
        exact.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut search = SearchQuery::new(TenantId::SYSTEM, K);
        search.vector = Some(query);
        let hits = col.search(search).await.unwrap().hits;
        found += exact
            .iter()
            .take(K)
            .filter(|(_, i)| hits.iter().any(|h| h.doc_key == doc(*i)))
            .count();
    }
    let wanted = u32::try_from(QUERIES).unwrap() * u32::try_from(K).unwrap();
    f64::from(u32::try_from(found).unwrap()) / f64::from(wanted)
}

async fn create(dir: &Path) -> (Engine, CollectionHandle) {
    let engine = Engine::open(support::disk_cfg(dir)).await.unwrap();
    let col = engine
        .create_collection(
            TenantId::SYSTEM,
            support::name(),
            u32::try_from(DIM).unwrap(),
            b"fp-v1",
        )
        .await
        .unwrap();
    (engine, col)
}

/// Flush mit WAL-Schnitt, dann sauberes Ende.
async fn flush_and_close(engine: Engine, col: CollectionHandle, dir: &Path) {
    engine.storage().flush().await.unwrap();
    assert!(!dir.join("wal_000001.wal").exists(), "WAL nicht gekürzt");
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn vektoren_ueberleben_flush_neustart_und_verdichtung() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = create(dir.path()).await;
    for i in 0..DOCS {
        col.insert(write(i)).await.unwrap();
    }
    let mut live: Vec<u64> = (0..DOCS).collect();
    let before = recall(&col, &live).await;
    assert!(before >= MIN_RECALL, "vor dem Flush: {before}");
    flush_and_close(engine, col, dir.path()).await;

    let (engine, col) = support::reopen(support::disk_cfg(dir.path())).await;
    let reopened = recall(&col, &live).await;
    assert!(reopened >= MIN_RECALL, "nach dem Neustart: {reopened}");
    for i in 0..DOCS / 4 {
        col.delete(&doc(i), ExpectedVersion::Any).await.unwrap();
    }
    live.retain(|&i| i >= DOCS / 4);
    assert!(col.compact_now().await.unwrap());
    flush_and_close(engine, col, dir.path()).await;

    let (engine, col) = support::reopen(support::disk_cfg(dir.path())).await;
    let compacted = recall(&col, &live).await;
    assert!(compacted >= MIN_RECALL, "nach der Verdichtung: {compacted}");
    drop(col);
    engine.close().await.unwrap();
}

/// `B-717`: Fehlen die Vektorsegmente, kommen die Vektoren aus dem Store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn beschaedigte_vektorsegmente_kosten_keinen_vektor() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = create(dir.path()).await;
    for i in 0..DOCS {
        col.insert(write(i)).await.unwrap();
    }
    flush_and_close(engine, col, dir.path()).await;
    let mut damaged = 0;
    for entry in std::fs::read_dir(dir.path()).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if name.starts_with("vec-") && name.ends_with(".csg") {
            std::fs::write(&path, b"kaputt").unwrap();
            damaged += 1;
        }
    }
    assert!(damaged > 0, "kein Vektorsegment geschrieben");

    let (engine, col) = support::reopen(support::disk_cfg(dir.path())).await;
    let live: Vec<u64> = (0..DOCS).collect();
    let found = recall(&col, &live).await;
    assert!(found >= MIN_RECALL, "{found}");
    drop(col);
    engine.close().await.unwrap();
}
