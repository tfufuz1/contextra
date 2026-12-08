#![allow(
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
//! Gezielte Übernahme der 4 Defektklassen aus `ad9f3cd99:crates/contextra-db/tests/` (`D-87` `D7`):
//! 1. `drop_collection`-Reste
//! 2. Dimensions-Mismatch
//! 3. Snapshot-Isolation (inkl. Cross-Signal `A-01` Rot-Test)
//! 4. Orphan-Recovery

use contextra::{open, open_with_config, ContextraConfig, ContextraError, DistanceMetric};
use contextra_ports::StorageEngine;
use contextra_types::{TenantId, TxId};
use serde_json::json;
use tempfile::TempDir;

async fn setup_db(dim: usize) -> (contextra::Contextra, TempDir) {
    let tmp = TempDir::new().expect("temp dir");
    let mut config = ContextraConfig {
        dimension: dim,
        max_elements: 1_000,
        distance_metric: DistanceMetric::Cosine,
        consolidation_enabled: false,
        ..Default::default()
    };
    config.erasure.coalesce_window = std::time::Duration::from_millis(50);
    config.erasure.recheck_interval = std::time::Duration::from_millis(25);
    let db = open_with_config(tmp.path(), config).await.expect("open db");
    (db, tmp)
}

// ============================================================================
// Klasse 1: drop_collection-Reste (aus sprint2_acid_tests.rs)
// ============================================================================

#[tokio::test]
async fn d7_drop_collection_clears_data_and_rejects_default() {
    let (db, _tmp) = setup_db(3).await;
    let tenant_id = TenantId::try_new(1).unwrap();

    let name = "to_drop";
    let col = db
        .collection_for_tenant(name, tenant_id)
        .await
        .expect("create col");
    col.insert("doc1", &[1.0, 0.0, 0.0], Some(json!({"data": "important"})))
        .await
        .expect("insert doc1");
    col.insert("doc2", &[0.0, 1.0, 0.0], Some(json!({"data": "critical"})))
        .await
        .expect("insert doc2");
    assert_eq!(col.len().await, 2);

    let handle = db
        .drop_collection_with_erasure(name, tenant_id)
        .await
        .expect("drop collection");

    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let status = db.erase_status(handle.id).await.expect("erase_status");
        if status.state == contextra::ErasureState::Completed {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "drop_collection erasure did not complete in time: {:?}",
            status.state
        );
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    let list = db
        .list_collections_for_tenant(tenant_id)
        .await
        .expect("list_collections_for_tenant");
    assert!(
        !list.contains(&name.to_string()),
        "list_collections_for_tenant must not contain dropped collection name, got {list:?}"
    );

    let col_new = db
        .collection_for_tenant(name, tenant_id)
        .await
        .expect("reopen col");
    assert_eq!(col_new.len().await, 0, "reopened collection must be empty");
    assert!(
        col_new.get("doc1").await.expect("get").is_none(),
        "doc1 must not survive drop_collection"
    );

    let default_drop = db.drop_collection("default", tenant_id).await;
    assert!(
        default_drop.is_err(),
        "dropping default collection must be rejected"
    );

    db.close().await.expect("close");
}

// ============================================================================
// Klasse 2: Dimensions-Mismatch (aus dimension_validation.rs & embedding_dimension_switch.rs)
// ============================================================================

#[tokio::test]
async fn d7_dimension_validation_zero_large_and_reopen_mismatch() {
    let dir_zero = TempDir::new().unwrap();
    let res_zero = open_with_config(
        dir_zero.path(),
        ContextraConfig {
            dimension: 0,
            ..Default::default()
        },
    )
    .await;
    assert!(
        res_zero
            .err()
            .is_some_and(|e| e.to_string().contains("dimension must be greater than 0")),
        "dimension=0 must be rejected"
    );

    let dir_large = TempDir::new().unwrap();
    let res_large = open_with_config(
        dir_large.path(),
        ContextraConfig {
            dimension: 100_000,
            ..Default::default()
        },
    )
    .await;
    assert!(
        res_large
            .err()
            .is_some_and(|e| e.to_string().contains("dimension exceeds maximum")),
        "dimension=100_000 must be rejected"
    );

    let dir_reopen = TempDir::new().unwrap();
    let db = open_with_config(
        dir_reopen.path(),
        ContextraConfig {
            dimension: 768,
            ..Default::default()
        },
    )
    .await
    .unwrap();
    db.close().await.unwrap();

    let res_mismatch = open_with_config(
        dir_reopen.path(),
        ContextraConfig {
            dimension: 1536,
            ..Default::default()
        },
    )
    .await;
    assert!(
        res_mismatch
            .err()
            .is_some_and(|e| e.to_string().contains("Dimension mismatch")),
        "reopen with changed dimension must fail with Dimension mismatch"
    );
}

#[tokio::test]
async fn d7_embedding_dimension_switch_rejects_mismatched_insert_cleanly() {
    let (db, _tmp) = setup_db(16).await;
    let col = db.collection("dim_switch").await.unwrap();

    col.insert("doc1", &[0.1f32; 16], Some(json!({"title": "Doc 1"})))
        .await
        .unwrap();
    assert_eq!(col.len().await, 1);

    let err = col
        .insert(
            "doc2_mismatched",
            &[0.2f32; 8],
            Some(json!({"title": "Mismatch"})),
        )
        .await
        .expect_err("mismatched vector insert must fail");
    assert!(
        matches!(err, ContextraError::InvalidInput(_)),
        "expected InvalidInput, got {err:?}"
    );
    assert_eq!(col.len().await, 1);

    db.close().await.unwrap();
}

// ============================================================================
// Klasse 3: Snapshot-Isolation (aus snapshot_api.rs, snapshot_recovery.rs, cross_signal_isolation_test.rs)
// ============================================================================

#[tokio::test]
async fn d7_snapshot_isolation_across_update_and_delete() {
    let (db, _tmp) = setup_db(4).await;
    let col = db.collection("default").await.unwrap();

    let s0 = db.create_snapshot().await.unwrap();
    col.insert("doc-1", &[1.0, 0.0, 0.0, 0.0], Some(json!({"version": 1})))
        .await
        .unwrap();
    let s1 = db.create_snapshot().await.unwrap();
    assert!(s1 >= s0);

    col.update("doc-1", &[0.0, 1.0, 0.0, 0.0], Some(json!({"version": 2})))
        .await
        .unwrap();
    let s2 = db.create_snapshot().await.unwrap();
    assert!(s2 >= s1);

    let current = col.get("doc-1").await.unwrap().unwrap();
    assert_eq!(current.metadata.unwrap()["version"].as_i64(), Some(2));
    let hist = col.get_at_snapshot("doc-1", s1).await.unwrap().unwrap();
    assert_eq!(hist.metadata.unwrap()["version"].as_i64(), Some(1));

    col.delete("doc-1").await.unwrap();
    assert!(col.get("doc-1").await.unwrap().is_none());
    let still_at_s1 = col.get_at_snapshot("doc-1", s1).await.unwrap().unwrap();
    assert_eq!(still_at_s1.metadata.unwrap()["version"].as_i64(), Some(1));

    let seq = db.last_committed_seq().await.unwrap();
    assert!(s2 <= seq);

    db.close().await.unwrap();
}

/// `D7` / `A-01` Rot-Test (aus `cross_signal_isolation_test.rs` & `snapshot_recovery.rs`):
/// Ein nach `seq1` gelöschtes Dokument (`doc-1`) muss bei einer mit `seq1` gepinnten Vektor-/Hybrid-Suche
/// weiterhin gefunden werden (`ins_seq <= seq1 < ret_seq`), statt im un-versionierten HNSW zu verschwinden.
#[tokio::test]
#[ignore = "V1: S-0 Rot-Test — D7/A-01 gepinnte Suche bei seq1 verliert nach seq1 gelöschtes Dokument im HNSW"]
async fn v0_red_d7_cross_signal_snapshot_isolation_hnsw_loses_deleted_doc() {
    let (db, _tmp) = setup_db(4).await;
    let col = db.collection("cross_sig").await.unwrap();

    col.insert(
        "doc-1",
        &[1.0, 0.0, 0.0, 0.0],
        Some(json!({"text": "rust memory safety"})),
    )
    .await
    .unwrap();
    let seq1 = col.snapshot_seq().await.unwrap();

    // Nach seq1 gelöscht: am Snapshot seq1 existiert doc-1 noch.
    col.delete("doc-1").await.unwrap();
    assert!(col.get_at_snapshot("doc-1", seq1).await.unwrap().is_some());

    let res = col
        .query()
        .embedding([1.0, 0.0, 0.0, 0.0])
        .seq(seq1)
        .k(5)
        .execute()
        .await
        .unwrap();
    assert_eq!(
        res.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
        vec!["doc-1"],
        "D7/A-01: pinned search at seq1={seq1} lost doc-1 because HNSW delete mutated live index state"
    );

    db.close().await.unwrap();
}

// ============================================================================
// Klasse 4: Orphan-Recovery (aus instance_orphan_registry_test.rs & fault_injection_2pc.rs)
// ============================================================================

#[tokio::test]
async fn d7_orphan_registry_persisted_and_clean_reopen() {
    let tmp1 = TempDir::new().unwrap();
    let tmp2 = TempDir::new().unwrap();

    {
        let db1 = open(tmp1.path()).await.unwrap();
        let db2 = open(tmp2.path()).await.unwrap();

        db1.orphan_registry().persist_sync().unwrap();
        db2.orphan_registry().persist_sync().unwrap();

        assert!(tmp1.path().join(".orphan_registry.json").exists());
        assert!(tmp2.path().join(".orphan_registry.json").exists());
        assert!(db1.orphan_registry().get_orphan_pins().is_empty());
        assert!(db2.orphan_registry().get_orphaned_checkpoints().is_empty());

        db1.close().await.unwrap();
        db2.close().await.unwrap();
    }

    // Reopen ohne Phantom-Dokumente.
    let db1_reopen = open(tmp1.path()).await.unwrap();
    let col = db1_reopen.collection("default").await.unwrap();
    assert_eq!(col.len().await, 0);
    db1_reopen.close().await.unwrap();
}

/// Ein-Commit-Modell (SPEC §6.9, `D-82`, `D-92`, ST-28/ST-31): Intent-Marker gibt es nicht mehr.
/// Ein Altbestand mit `__tx_intent`-Schlüssel wird beim Öffnen fail-closed mit
/// `UnsupportedStoreVersion` abgelehnt, nie still bereinigt oder als Daten gelesen.
#[tokio::test]
async fn d7_legacy_pending_intent_rejected_on_reopen() {
    let tmp = TempDir::new().unwrap();
    {
        let db = open(tmp.path()).await.unwrap();
        let tx = TxId::new(9_001);
        let pending = br#"{"Pending":{"doc_ids":[9001],"has_text":true,"has_graph":false,"stages_completed":0}}"#;
        db.inner_storage()
            .put(tx, b"__tx_intent:9001", pending)
            .await
            .unwrap();
        db.inner_storage().commit(tx).await.unwrap();
        db.close().await.unwrap();
    }

    match open(tmp.path()).await {
        Err(contextra_types::ContextraError::UnsupportedStoreVersion { found }) => {
            assert!(found.contains("__tx_intent"), "unerwarteter Grund: {found}");
        }
        Err(other) => panic!("erwartet UnsupportedStoreVersion, erhalten {other:?}"),
        Ok(_) => panic!("Altbestand mit Intent-Schlüssel darf nicht geöffnet werden"),
    }
}

/// `T-RMW-1` (`D-97`, Rev. 11 `V0`):
/// (a) Zwei parallele Tasks binden über zwei `collection(name)`-Handles verschiedene Fingerprints.
/// (b) Zwei parallele Tasks legen dieselbe Collection an.
/// (c) `upsert(A, supersedes B)` parallel zu `upsert(B')` und `delete(B)` über `db.collection`.
#[tokio::test]
async fn v0_t_rmw_1_concurrent_fingerprint_creation_and_supersedes() {
    use contextra::EmbeddingFingerprint;
    use contextra_types::domain::{LinkRelation, MemoryLink};
    use contextra_types::DocId;

    let (db, _tmp) = setup_db(4).await;
    let db = std::sync::Arc::new(db);

    // Fall (b): Gleichzeitiges Anlegen derselben Collection
    let barrier_b = std::sync::Arc::new(tokio::sync::Barrier::new(2));
    let (db1, db2) = (std::sync::Arc::clone(&db), std::sync::Arc::clone(&db));
    let (bb1, bb2) = (
        std::sync::Arc::clone(&barrier_b),
        std::sync::Arc::clone(&barrier_b),
    );
    let t_b1 = tokio::spawn(async move {
        bb1.wait().await;
        db1.collection("rmw_create_race").await
    });
    let t_b2 = tokio::spawn(async move {
        bb2.wait().await;
        db2.collection("rmw_create_race").await
    });
    let (r_b1, r_b2) = tokio::join!(t_b1, t_b2);
    r_b1.unwrap().expect("create 1 must succeed");
    r_b2.unwrap().expect("create 2 must succeed");
    let cols = db.list_collections().await.expect("list_collections");
    assert_eq!(
        cols.iter()
            .filter(|c| c.as_str() == "rmw_create_race")
            .count(),
        1,
        "T-RMW-1 (b): collection must appear exactly once: {cols:?}"
    );

    // Fall (a): Gleichzeitiges Binden zweier verschiedener Fingerprints über zwei Handles
    let col_h1 = db.collection("rmw_fp_race").await.expect("h1");
    let col_h2 = db.collection("rmw_fp_race").await.expect("h2");
    let fp1 = EmbeddingFingerprint {
        provider: "prov".into(),
        model: "m1".into(),
        dim: 4,
        normalize: true,
        model_digest: None,
    };
    let fp2 = EmbeddingFingerprint {
        provider: "prov".into(),
        model: "m2".into(),
        dim: 4,
        normalize: true,
        model_digest: None,
    };
    let barrier_a = std::sync::Arc::new(tokio::sync::Barrier::new(2));
    let (ba1, ba2) = (
        std::sync::Arc::clone(&barrier_a),
        std::sync::Arc::clone(&barrier_a),
    );
    let f1 = tokio::spawn(async move {
        ba1.wait().await;
        col_h1.bind_fingerprint(&fp1).await
    });
    let f2 = tokio::spawn(async move {
        ba2.wait().await;
        col_h2.bind_fingerprint(&fp2).await
    });
    let (rf1, rf2) = tokio::join!(f1, f2);
    let res1 = rf1.unwrap();
    let res2 = rf2.unwrap();
    match (&res1, &res2) {
        (Ok(()), Err(ContextraError::ModelMismatch(_)))
        | (Err(ContextraError::ModelMismatch(_)), Ok(())) => {}
        other => {
            panic!("T-RMW-1 (a): expected exactly one Ok and one ModelMismatch, got {other:?}")
        }
    }

    // Fall (c): upsert(A, supersedes B) parallel zu upsert(B') und delete(B)
    let col = db
        .collection("rmw_supersedes")
        .await
        .expect("supersedes col");
    col.upsert("doc-b", &[1.0, 0.0, 0.0, 0.0], Some(json!({"v": "b0"})))
        .await
        .expect("seed b0");
    let b_id = DocId::from_key("doc-b").expect("doc-b id");
    let links_a = vec![MemoryLink {
        target: b_id,
        relation: LinkRelation::Supersedes,
        created_at_tx: TxId::new(1),
    }];
    let barrier_c = std::sync::Arc::new(tokio::sync::Barrier::new(3));
    let (c1, c2, c3) = (
        std::sync::Arc::clone(&col),
        std::sync::Arc::clone(&col),
        std::sync::Arc::clone(&col),
    );
    let (bc1, bc2, bc3) = (
        std::sync::Arc::clone(&barrier_c),
        std::sync::Arc::clone(&barrier_c),
        std::sync::Arc::clone(&barrier_c),
    );
    let ta = tokio::spawn(async move {
        bc1.wait().await;
        c1.upsert(
            "doc-a",
            &[1.0, 0.0, 0.0, 0.0],
            Some(json!({"links": links_a})),
        )
        .await
    });
    let tb = tokio::spawn(async move {
        bc2.wait().await;
        c2.upsert("doc-b", &[1.0, 0.0, 0.0, 0.0], Some(json!({"v": "b1"})))
            .await
    });
    let td = tokio::spawn(async move {
        bc3.wait().await;
        c3.delete("doc-b").await
    });
    let (ra, rb, rd) = tokio::join!(ta, tb, td);
    let _ = (ra.unwrap(), rb.unwrap(), rd.unwrap());

    // doc-a muss unabhängig von Serialkonflikten auf doc-b intakt bleiben, oder falls SSI konfliktiert
    // sauber abgelehnt worden sein; eine gelungene Einfügung von doc-a darf nie zu unauflösbaren Fehlern führen.
    let _ = col.get("doc-a").await.expect("get doc-a");
    let _ = col.get("doc-b").await.expect("get doc-b");
    let _ = col
        .query()
        .embedding([1.0, 0.0, 0.0, 0.0])
        .k(5)
        .execute()
        .await
        .expect("query after concurrent supersedes");
    drop(col);

    std::sync::Arc::try_unwrap(db)
        .ok()
        .expect("unique db handle")
        .close()
        .await
        .unwrap();
}
