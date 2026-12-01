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
    let db = Contextra::open_with_config(dir.path(), fast_erasure_config()).await?;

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

    // 2. Drop collection through the erasure pipeline and wait until the job is Completed.
    //    D-06: the name is reusable only after `ErasureState::Completed`.
    let handle = db
        .drop_collection_with_erasure("drop_col", tenant_1)
        .await?;
    wait_for_completed(&db, handle.id).await?;

    // 3. Requesting collection again returns a fresh, empty handle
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

// ANCHOR[contextra-engine:TST35-003]
/// D-06: Vor `ErasureState::Completed` ist der Collection-Name gesperrt. `collection_for_tenant`
/// liefert `Err(ContextraError::Erased)`; der Store-Schreibgate weist die Anlage ab.
#[tokio::test]
async fn test_tenant_drop_name_locked_until_completed() -> contextra_types::Result<()> {
    let dir = tempdir().unwrap();
    let db = Contextra::open_with_config(dir.path(), ContextraConfig::default()).await?;
    let tenant_1 = TenantId::try_new(304).unwrap();

    let col1 = db.collection_for_tenant("locked_col", tenant_1).await?;
    col1.insert("doc_locked", &vec![0.3f32; 768], None).await?;

    let handle = db
        .drop_collection_with_erasure("locked_col", tenant_1)
        .await?;
    let status = db.erase_status(handle.id).await?;
    assert_ne!(
        status.state,
        contextra_types::ErasureState::Completed,
        "Vorbedingung verletzt: Auftrag ist bereits Completed, die Sperre ist nicht prüfbar"
    );

    let res = db.collection_for_tenant("locked_col", tenant_1).await;
    assert!(
        matches!(res, Err(contextra_types::ContextraError::Erased)),
        "D-06: Name muss vor Completed mit Erased gesperrt sein"
    );

    db.close().await?;
    Ok(())
}

// ANCHOR[contextra-engine:TST35-004]
/// Fehlerfall zu D-06: Nach `ErasureState::Completed` ist der Name wieder frei, Schreiben gelingt.
#[tokio::test]
async fn test_tenant_drop_name_reusable_after_completed() -> contextra_types::Result<()> {
    let dir = tempdir().unwrap();
    let db = Contextra::open_with_config(dir.path(), fast_erasure_config()).await?;
    let tenant_1 = TenantId::try_new(305).unwrap();

    let col1 = db.collection_for_tenant("reuse_col", tenant_1).await?;
    col1.insert("doc_old", &vec![0.4f32; 768], None).await?;

    let handle = db
        .drop_collection_with_erasure("reuse_col", tenant_1)
        .await?;
    wait_for_completed(&db, handle.id).await?;

    let col2 = db.collection_for_tenant("reuse_col", tenant_1).await?;
    col2.insert("doc_new", &vec![0.5f32; 768], None).await?;
    assert!(
        col2.get("doc_new").await?.is_some(),
        "Nach Completed muss der Name wieder beschreibbar sein"
    );

    db.close().await?;
    Ok(())
}

/// Konfiguration mit verkürztem Coalescing-Fenster, damit der G3-Worker den Auftrag im Test
/// zügig fährt. Der Default (5 min) würde den Job in `Gated` belassen. `test_tenant_drop_name_locked_until_completed`
/// bleibt bewusst auf dem Default, damit die Vorbedingung „noch nicht Completed“ deterministisch gilt.
fn fast_erasure_config() -> ContextraConfig {
    ContextraConfig {
        erasure: contextra_engine::erasure::ErasureConfig {
            coalesce_window: std::time::Duration::ZERO,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Wartet öffentlich, bis ein Löschauftrag `Completed` erreicht. Bricht bei Quarantäne oder
/// nach 60 s mit dem letzten beobachteten Zustand ab, statt zu hängen.
async fn wait_for_completed(
    db: &Contextra,
    id: contextra_types::ErasureId,
) -> contextra_types::Result<()> {
    let poll = async {
        loop {
            let status = db.erase_status(id).await?;
            match status.state {
                contextra_types::ErasureState::Completed => return Ok(()),
                contextra_types::ErasureState::Quarantined { .. } => {
                    return Err(contextra_types::ContextraError::Internal(format!(
                        "erasure job quarantined: {:?}",
                        status.state
                    )));
                }
                _ => {}
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
    };
    match tokio::time::timeout(std::time::Duration::from_secs(60), poll).await {
        Ok(res) => res,
        Err(_elapsed) => {
            let last = db
                .erase_status(id)
                .await
                .map(|s| format!("{:?}", s.state))
                .unwrap_or_else(|e| format!("status unavailable: {e}"));
            Err(contextra_types::ContextraError::Internal(format!(
                "erasure job not Completed within 60s, last state: {last}"
            )))
        }
    }
}
