//! Authentische Engine-Kern-Benchmarks für Physical-AI-Pfade (`SPEC §6.1`, `§7.1`, `§8.1`).
//!
//! Misst gegen den echten plattenbasierten Store (`LsmStorage` + `Engine`):
//! 1. `engine_relations_pathrag`: `CollectionHandle::find_paths` (voll) und
//!    `find_paths_stoppable` (Naht 2, kooperativer Abbruch nach `DEADLINE_CHECK_STRIDE`).
//! 2. `engine_relations_of`: Entity-Lookup über den gepinnten `QueryScope` (`RoaringBitmap`).
//! 3. `engine_relations_erasure`: `RelationIndex`-Scan + Digest-Berechnung (Naht 3).
//!
//! Alle plattenbasierten Messungen laufen ausschließlich auf `BENCH_DATA_DIR` bzw.
//! `target/bench-fsync-probe` nach erfolgreicher `require_real_fsync_in`-Prüfung (`B-1066`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::disallowed_methods
)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};

use contextra_engine::relations::{
    doc_id_for_key, ChunkRelations, PathQuery, Relation, RelationIndex, TimeScope,
};
use contextra_engine::{
    DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk, ManifestSource, Principal,
    RecordFlags, ScopeOpts,
};
use contextra_store::LsmConfig;
use contextra_types::{ChunkSlot, CollectionName, DocId, DocKey, TenantId};
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use tempfile::TempDir;

fn bench_tempdir() -> TempDir {
    static VERIFIED_BASE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    let base = VERIFIED_BASE.get_or_init(|| {
        let base = contextra_testkit::bench_support::bench_data_dir()
            .expect("BENCH_DATA_DIR / target nicht auflösbar");
        contextra_testkit::bench_support::require_real_fsync_in(&base)
            .expect("engine_core_bench benötigt ein echtes Blockmedium mit wirksamem fsync");
        base
    });
    TempDir::new_in(base).expect("TempDir im Messmedium")
}

fn bench_relations_erasure_scan(c: &mut Criterion) {
    let mut index = RelationIndex::default();
    let mut targets = BTreeSet::new();
    for i in 0..1_000u32 {
        let key = DocKey::try_new(format!("doc:{i}").into_bytes()).expect("doc_key");
        if i % 10 == 0 {
            targets.insert(DocId::new(u64::from(i)));
        }
        index.insert_relations(
            ChunkSlot(i),
            key,
            0,
            ChunkRelations::default().with_relation(Relation::new(
                "OBSERVES",
                [format!("robot_{}", i % 8), format!("obj_{i}")],
            )),
        );
    }

    let mut group = c.benchmark_group("engine_relations_erasure");
    group.bench_function("slots_matching_1k_10pct_scope", |b| {
        b.iter(|| {
            let matched = index.slots_matching(|k| targets.contains(&doc_id_for_key(k)));
            black_box(matched.len())
        })
    });
    group.bench_function("digest_matching_1k_full", |b| {
        b.iter(|| black_box(index.digest_matching(|_| true)))
    });
    group.finish();
}

fn bench_relations_pathrag(c: &mut Criterion) {
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("tokio runtime");

    let dir = bench_tempdir();
    let (engine, col) = rt.block_on(async {
        let cfg = EngineConfig::new(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        });
        let engine = Engine::open(cfg).await.expect("open engine");
        let name = CollectionName::try_new("bench_rel".to_string()).expect("col name");
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 0, b"bench_fp")
            .await
            .expect("create collection");

        // 2-Hop-Beziehungsgraph: root -> hub_0..hub_15 -> leaf_{h}_{l} (144 Kanten)
        for h in 0..16usize {
            let hub = format!("hub_{h:02}");
            let mut chunk = IngestChunk {
                chunk_index: 0,
                section_id: String::new(),
                text: format!("Beobachtung fuer {hub}"),
                vector: None,
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            };
            let mut rels = ChunkRelations::default()
                .with_relation(Relation::new("CONNECTS", ["root", hub.as_str()]));
            for l in 0..8usize {
                rels = rels.with_relation(Relation::new(
                    "OBSERVES",
                    [hub.as_str(), &format!("leaf_{h:02}_{l:02}")],
                ));
            }
            rels.attach(&mut chunk).expect("attach rels");
            let write = DocumentWrite {
                collection: name.clone(),
                doc_key: DocKey::try_new(format!("doc_hub_{h:02}").into_bytes()).expect("doc_key"),
                chunks: vec![chunk],
                source: ManifestSource {
                    uri: format!("bench://{hub}"),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: BTreeSet::new(),
                expected_version: ExpectedVersion::Any,
                embedding_fingerprint: b"bench_fp".to_vec(),
                ingested_at_ms: 1_700_000_000_000,
            };
            col.upsert(write).await.expect("upsert hub");
        }
        (engine, col)
    });

    let starts = BTreeSet::from(["root".to_string()]);
    let query = PathQuery {
        max_hops: 2,
        top_k: 20,
        ..PathQuery::default()
    };
    let principal = Principal {
        tenant: TenantId::SYSTEM,
        labels: BTreeSet::new(),
    };
    let opts = ScopeOpts::default();
    let time = TimeScope::default();

    let mut group = c.benchmark_group("engine_relations_pathrag");

    group.bench_function("relations_of_hub", |b| {
        b.iter(|| {
            let hits = col
                .relations_of(black_box("hub_00"), &principal, opts, &time)
                .expect("relations_of");
            black_box(hits.len())
        })
    });

    group.bench_function("find_paths_2hop_full", |b| {
        b.iter(|| {
            let paths = col
                .find_paths(
                    black_box(&starts),
                    black_box(&query),
                    &principal,
                    opts,
                    &time,
                )
                .expect("find_paths");
            black_box(paths.len())
        })
    });

    group.bench_function("find_paths_stoppable_deadline_stride", |b| {
        b.iter(|| {
            let calls = AtomicUsize::new(0);
            let (paths, hit) = col
                .find_paths_stoppable(
                    black_box(&starts),
                    black_box(&query),
                    &principal,
                    opts,
                    &time,
                    &|| calls.fetch_add(1, Ordering::Relaxed) >= 2,
                )
                .expect("find_paths_stoppable");
            black_box((paths.len(), hit))
        })
    });

    group.finish();

    rt.block_on(async {
        drop(col);
        engine.close().await.expect("close engine");
    });
}

criterion_group!(
    benches,
    bench_relations_erasure_scan,
    bench_relations_pathrag
);
criterion_main!(benches);
