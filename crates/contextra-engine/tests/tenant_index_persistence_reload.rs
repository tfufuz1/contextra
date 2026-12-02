#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
//! # Integrationstest: tenant index persistence reload
//!
//! **Zweck:** Prüft spezifische Garantien, Transaktionskonsistenz und Fehlertoleranz der Engine.
//!
//! Gehört zur Testsuite von `contextra-engine`.

#![cfg(not(loom))]
#![allow(deprecated)]
use contextra_engine::{Contextra, ContextraConfig};
use contextra_types::TenantId;
use tempfile::tempdir;

// ANCHOR[contextra-engine:TST35-001]
/// Testblock zur Überprüfung von `test_tenant_index_persistence_and_vector_search_reload`.
#[tokio::test]
async fn test_tenant_index_persistence_and_vector_search_reload() -> contextra_types::Result<()> {
    let dir = tempdir().unwrap();
    let tenant_1 = TenantId::try_new(301).unwrap();
    let tenant_2 = TenantId::try_new(302).unwrap();

    let vec_query = vec![0.5f32; 768];

    // Phase 1: Open DB, insert document for tenant_1
    {
        let db = Contextra::open_with_config(dir.path(), ContextraConfig::default()).await?;
        let col_t1 = db.collection_for_tenant("persistent_col", tenant_1).await?;
        col_t1
            .insert(
                "doc_t1",
                &vec_query,
                Some(serde_json::json!({"text": "important tenant 1 knowledge"})),
            )
            .await?;

        // Vector search on t1 finds the doc
        let results = col_t1.query().vector(&vec_query).k(5).execute().await?;
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "doc_t1");

        // Close DB & drop all handles
        db.close().await?;
    }

    // Phase 2: Re-open DB on same directory
    {
        let db = Contextra::open_with_config(dir.path(), ContextraConfig::default()).await?;

        // Tenant 1 reloads collection
        let col_t1 = db.collection_for_tenant("persistent_col", tenant_1).await?;
        let results_t1 = col_t1.query().vector(&vec_query).k(5).execute().await?;
        assert_eq!(
            results_t1.len(),
            1,
            "Tenant 1 vector search must find persisted document after reload"
        );
        assert_eq!(results_t1[0].id, "doc_t1");

        // Tenant 2 loads same collection name
        let col_t2 = db.collection_for_tenant("persistent_col", tenant_2).await?;
        let results_t2 = col_t2.query().vector(&vec_query).k(5).execute().await?;
        assert_eq!(
            results_t2.len(),
            0,
            "Tenant 2 must see 0 documents in their isolated partition of persistent_col"
        );

        db.close().await?;
    }

    Ok(())
}

// ANCHOR[contextra-engine:TST35-002]
/// Testblock zur Überprüfung von `test_tenant_drop_collection_invalidates_cache_and_clears_data`.
#[tokio::test]
async fn test_tenant_drop_collection_invalidates_cache_and_clears_data(
) -> contextra_types::Result<()> {
    let dir = tempdir().unwrap();
    let mut cfg = ContextraConfig::default();
    cfg.erasure.coalesce_window = std::time::Duration::from_millis(150);
    cfg.erasure.recheck_interval = std::time::Duration::from_millis(50);
    let db = Contextra::open_with_config(dir.path(), cfg).await?;

    let tenant_1 = TenantId::try_new(303).unwrap();

    // 1. Create collection & insert document
    let col1 = db.collection_for_tenant("drop_col", tenant_1).await?;
    let vec = vec![0.2f32; 768];
    col1.insert(
        "doc_drop",
        &vec,
        Some(serde_json::json!({"text": "to be dropped"})),
    )
    .await?;

    // 2. Drop collection for tenant -> enters G1 (Gated) immediately
    let handle = db
        .drop_collection_with_erasure("drop_col", tenant_1)
        .await?;
    assert!(handle.reached.gated);

    // D-06: While collection erasure is open (!= Completed), reopening returns Err(Erased)
    let reopened_during_erase = db.collection_for_tenant("drop_col", tenant_1).await;
    assert!(
        matches!(
            reopened_during_erase,
            Err(contextra_types::ContextraError::Erased)
        ),
        "D-06 requires Err(ContextraError::Erased) while drop_collection is open"
    );

    // Wait for background erasure worker to complete (G3 + Completed)
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(30);
    loop {
        let status = db.erase_status(handle.id).await?;
        if status.state == contextra_types::ErasureState::Completed {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "drop_collection erasure did not reach Completed in time: {:?}",
            status.state
        );
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }

    // 3. Requesting collection again after Completed returns a fresh, empty handle
    let col2 = db.collection_for_tenant("drop_col", tenant_1).await?;
    assert!(
        !std::sync::Arc::ptr_eq(&col1, &col2),
        "Handle after drop_collection must be a new instance, not the old cached handle"
    );

    let doc = col2.get("doc_drop").await?;
    assert!(
        doc.is_none(),
        "New handle after drop_collection must return no old data"
    );

    db.close().await?;
    Ok(())
}
