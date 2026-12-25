//! `ContextraBuilder::with_tenant`: Collections eines Mandanten sind für einen anderen im
//! selben Datenverzeichnis nicht sichtbar.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

use contextra::{CollectionName, ContextraBuilder, ContextraError, TenantId};

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn mandanten_sehen_fremde_collections_nicht() {
    let data = tempfile::tempdir().unwrap();
    let docs = tempfile::tempdir().unwrap();
    std::fs::write(
        docs.path().join("a.txt"),
        "Mandantenkanarie vom ersten Mandanten.",
    )
    .unwrap();
    let name = CollectionName::try_new("default".to_string()).unwrap();

    let erster = ContextraBuilder::new(data.path()).build().await.unwrap();
    erster.ingest_path(&name, docs.path()).await.unwrap();
    erster.close().await.unwrap();

    let zweiter = ContextraBuilder::new(data.path())
        .with_tenant(TenantId(7))
        .build()
        .await
        .unwrap();
    assert_eq!(zweiter.tenant(), TenantId(7));
    assert!(zweiter.collections().await.unwrap().is_empty());
    let fehlt = zweiter.search_text(&name, "Mandantenkanarie", 5).await;
    assert!(
        matches!(fehlt, Err(ContextraError::NotFound(_))),
        "{fehlt:?}"
    );
    zweiter.close().await.unwrap();

    // Gegenprobe: Der erste Mandant findet seinen Bestand weiterhin.
    let erster = contextra::open(data.path()).await.unwrap();
    let treffer = erster
        .search_text(&name, "Mandantenkanarie", 5)
        .await
        .unwrap();
    assert!(!treffer.hits.is_empty());
    erster.close().await.unwrap();
}
