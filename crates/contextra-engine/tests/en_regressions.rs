//! Regressionstests der Engine-Befunde `EN-1`, `EN-2`, `EN-4` und `EN-6` (PLAN.md §3, §7).
//!
//! - `EN-1`: `EraseTarget::Slots` hat keine dauerhafte Sperre und wird abgelehnt.
//! - `EN-2` / `I-ENG-9`: Ein `Principal` mit fremdem Mandanten sieht nichts.
//! - `EN-4` / `I-ENG-11`: Zu großes `k` liefert `InvalidInput` statt Panic.
//! - `EN-6`: Falsche Anfragedimension liefert `InvalidInput` statt stiller 0 Treffer.

use std::collections::BTreeMap;

use contextra_engine::{
    CollectionHandle, DocumentWrite, Engine, EngineConfig, EraseTarget, ExpectedVersion,
    IngestChunk, Principal, RecallOptions, ScopeOpts, SearchQuery,
};
use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{ChunkSlot, CollectionName, ContextraError, DocKey, TenantId, MAX_SEARCH_K};

fn doc_key(s: &str) -> DocKey {
    DocKey::try_new(s.as_bytes().to_vec()).unwrap()
}

fn write(col: &CollectionName, key: &str, text: &str, vector: Vec<f32>) -> DocumentWrite {
    DocumentWrite {
        collection: col.clone(),
        doc_key: doc_key(key),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "sec-0".to_string(),
            text: text.to_string(),
            vector: Some(vector),
            metadata: BTreeMap::new(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: format!("mem://{key}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Absent,
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    }
}

/// Öffnet eine Engine mit einer Collection (`dim = 2`) und einem Dokument `d1`.
async fn setup(dir: &std::path::Path) -> (Engine, CollectionHandle) {
    let cfg = LsmConfig {
        path: dir.to_path_buf(),
        ..LsmConfig::default()
    };
    let engine = Engine::open(EngineConfig::new(cfg)).await.unwrap();
    let name = CollectionName::try_new("en".to_string()).unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 2, b"fp-v1")
        .await
        .unwrap();
    col.insert(write(&name, "d1", "contextra regression", vec![1.0, 0.0]))
        .await
        .unwrap();
    (engine, col)
}

#[tokio::test]
async fn erase_slots_is_rejected_without_durable_gate() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = setup(dir.path()).await;
    let res = col
        .erase(EraseTarget::Slots {
            slots: vec![ChunkSlot(0)],
        })
        .await;
    assert!(
        matches!(res, Err(ContextraError::CapabilityUnsupported(_))),
        "{res:?}"
    );
    // Die Ablehnung darf nichts sperren.
    let got = col
        .get(
            &doc_key("d1"),
            &Principal::for_tenant(TenantId::SYSTEM),
            ScopeOpts::default(),
        )
        .await;
    assert!(got.is_ok(), "{got:?}");
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test]
async fn foreign_principal_sees_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = setup(dir.path()).await;
    let foreign = Principal::for_tenant(TenantId::try_new(7).unwrap());

    let got = col
        .get(&doc_key("d1"), &foreign, ScopeOpts::default())
        .await;
    assert!(matches!(got, Err(ContextraError::NotFound(_))), "{got:?}");

    let explained = col.explain(&doc_key("d1"), &foreign, ScopeOpts::default());
    assert!(
        matches!(explained, Err(ContextraError::NotFound(_))),
        "{explained:?}"
    );

    let mut q = SearchQuery::new(TenantId::SYSTEM, 5);
    q.principal = foreign;
    q.text = Some("contextra".to_string());
    let res = col.search(q).await;
    assert!(matches!(res, Err(ContextraError::NotFound(_))), "{res:?}");
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test]
async fn search_with_huge_k_is_rejected_not_panicking() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = setup(dir.path()).await;
    for k in [0, MAX_SEARCH_K + 1, usize::MAX / 2, usize::MAX] {
        let mut q = SearchQuery::new(TenantId::SYSTEM, k);
        q.vector = Some(vec![1.0, 0.0]);
        let res = col.search(q.clone()).await;
        assert!(
            matches!(res, Err(ContextraError::InvalidInput(_))),
            "k={k}: {res:?}"
        );
        let opts = RecallOptions {
            candidate_k: k,
            ..RecallOptions::default()
        };
        let res = col.recall(q, opts).await;
        assert!(
            matches!(res, Err(ContextraError::InvalidInput(_))),
            "recall k={k}: {res:?}"
        );
    }
    let mut q = SearchQuery::new(TenantId::SYSTEM, MAX_SEARCH_K);
    q.vector = Some(vec![1.0, 0.0]);
    assert_eq!(col.search(q).await.unwrap().hits.len(), 1);
    drop(col);
    engine.close().await.unwrap();
}

#[tokio::test]
async fn search_wrong_dim_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let (engine, col) = setup(dir.path()).await;
    for v in [vec![1.0, 0.0, 0.0], vec![1.0], Vec::new()] {
        let mut q = SearchQuery::new(TenantId::SYSTEM, 5);
        q.vector = Some(v.clone());
        let res = col.search(q).await;
        assert!(
            matches!(res, Err(ContextraError::InvalidInput(_))),
            "dim={}: {res:?}",
            v.len()
        );
    }
    drop(col);
    engine.close().await.unwrap();
}

/// `EN-3` / `I-ENG-4`: Taint wirkt vor Top-k, auch nach einem Neustart.
///
/// `t1` (tainted) liegt näher an der Anfrage als `c1`. Greift der Filter erst nach
/// Top-k, liefert `k = 1` keinen Treffer statt `c1`.
#[tokio::test]
async fn taint_excluded_before_topk_after_reopen() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    };
    let name = CollectionName::try_new("en".to_string()).unwrap();

    async fn top1(col: &CollectionHandle) -> Vec<DocKey> {
        let mut q = SearchQuery::new(TenantId::SYSTEM, 1);
        q.vector = Some(vec![1.0, 0.0]);
        let res = col.search(q).await.unwrap();
        res.hits.into_iter().map(|h| h.doc_key).collect()
    }

    {
        let engine = Engine::open(EngineConfig::new(cfg.clone())).await.unwrap();
        let col = engine
            .create_collection(TenantId::SYSTEM, name.clone(), 2, b"fp-v1")
            .await
            .unwrap();
        let mut tainted = write(&name, "t1", "tainted chunk", vec![1.0, 0.0]);
        if let Some(c) = tainted.chunks.first_mut() {
            c.flags = RecordFlags::new(true, 1);
        }
        col.insert(tainted).await.unwrap();
        col.insert(write(&name, "c1", "clean chunk", vec![0.8, 0.6]))
            .await
            .unwrap();
        assert_eq!(top1(&col).await, vec![doc_key("c1")], "vor Neustart");
        drop(col);
        engine.close().await.unwrap();
    }

    let engine = Engine::open(EngineConfig::new(cfg)).await.unwrap();
    let col = engine.collection(TenantId::SYSTEM, &name).await.unwrap();
    assert_eq!(top1(&col).await, vec![doc_key("c1")], "nach Neustart");
    drop(col);
    engine.close().await.unwrap();
}
