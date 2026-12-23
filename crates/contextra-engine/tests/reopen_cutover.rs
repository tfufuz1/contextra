//! `B-758`: Ein Cutover, der nach dem letzten Checkpoint nur im WAL steht, darf beim
//! Wiedereinspielen nichts verlieren.

#![allow(clippy::unwrap_used, clippy::panic)]

mod support;

use std::path::Path;

use contextra_engine::{CollectionHandle, Engine, ExpectedVersion, SearchQuery};
use contextra_ports::StorageEngine;
use contextra_store::record::MetadataScalar;
use contextra_types::{FilterExpr, TenantId};

/// Dokument mit eigenem Wort, Metadatum `art` und, für `boese`, Taint.
async fn insert(col: &CollectionHandle, doc: &str) {
    let mut write = support::write(doc, &format!("gemeinsam {doc}"), 1, ExpectedVersion::Any);
    for chunk in &mut write.chunks {
        chunk
            .metadata
            .insert("art".into(), MetadataScalar::Str("akte".into()));
        chunk.flags.tainted = doc == "boese";
    }
    col.insert(write).await.unwrap();
}

/// Text, Vektor, Metadatenfilter und Taint sehen genau `live`.
async fn check(col: &CollectionHandle, live: &[&str], when: &str) {
    let mut want: Vec<_> = live.iter().map(|d| support::key(d)).collect();
    want.sort();
    // Verdächtige Chunks sieht nur, wer sie ausdrücklich zulässt.
    let mut base = SearchQuery::new(TenantId::SYSTEM, 10);
    base.scope_opts.exclude_tainted = false;
    let mut text = base.clone();
    text.text = Some("gemeinsam".into());
    let mut vector = base;
    vector.vector = Some(vec![1.0, 0.0]);
    let mut filtered = vector.clone();
    filtered.filter = Some(FilterExpr::Eq {
        field: "art".into(),
        value: "akte".into(),
    });
    for (signal, query) in [("Text", text), ("Vektor", vector), ("Filter", filtered)] {
        let hits = col.search(query).await.unwrap().hits;
        let mut got: Vec<_> = hits.iter().map(|h| h.doc_key.clone()).collect();
        got.sort();
        assert_eq!(got, want, "{when}: {signal}");
        for hit in hits {
            assert_eq!(
                hit.taint,
                hit.doc_key == support::key("boese"),
                "{when}: Taint"
            );
        }
    }
}

async fn create(dir: &Path) -> (Engine, CollectionHandle) {
    support::open_with(support::disk_cfg(dir)).await
}

/// Öffnet und wartet auf den Textnachzug.
async fn reopen(dir: &Path) -> (Engine, CollectionHandle) {
    let (engine, col) = support::reopen(support::disk_cfg(dir)).await;
    engine
        .quiesce(std::time::Duration::from_secs(30))
        .await
        .unwrap();
    (engine, col)
}

/// Prozessende ohne Flush: kein `close`.
fn kill(engine: Engine, col: CollectionHandle) {
    drop(col);
    drop(engine);
}

async fn close(engine: Engine, col: CollectionHandle) {
    drop(col);
    engine.close().await.unwrap();
}

/// Checkpoint mit `before`, dann Schreiben von `after`, Cutover und Prozessende.
async fn cutover_after_checkpoint(dir: &Path, before: &[&str], after: &[&str]) {
    let (engine, col) = create(dir).await;
    for doc in before {
        insert(&col, doc).await;
    }
    insert(&col, "weg").await;
    col.delete(&support::key("weg"), ExpectedVersion::Any)
        .await
        .unwrap();
    engine.storage().flush().await.unwrap();
    close(engine, col).await;

    let (engine, col) = reopen(dir).await;
    for doc in after {
        insert(&col, doc).await;
    }
    assert!(col.compact_now().await.unwrap());
    let mut live = [before, after].concat();
    live.sort_unstable();
    check(&col, &live, "vor dem Prozessende").await;
    kill(engine, col);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cutover_im_wal_nach_checkpoint_verliert_nichts() {
    let dir = tempfile::tempdir().unwrap();
    cutover_after_checkpoint(dir.path(), &["a", "boese"], &[]).await;
    let (engine, col) = reopen(dir.path()).await;
    check(&col, &["a", "boese"], "nach dem Neustart").await;
    close(engine, col).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dokumente_vor_und_nach_dem_checkpoint_bleiben() {
    let dir = tempfile::tempdir().unwrap();
    cutover_after_checkpoint(dir.path(), &["a", "boese"], &["b"]).await;
    let (engine, col) = reopen(dir.path()).await;
    check(&col, &["a", "b", "boese"], "nach dem Neustart").await;
    close(engine, col).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nach_dem_cutover_geloeschtes_bleibt_unsichtbar() {
    let dir = tempfile::tempdir().unwrap();
    cutover_after_checkpoint(dir.path(), &["a", "boese"], &[]).await;
    let (engine, col) = reopen(dir.path()).await;
    insert(&col, "c").await;
    col.delete(&support::key("a"), ExpectedVersion::Any)
        .await
        .unwrap();
    kill(engine, col);
    let (engine, col) = reopen(dir.path()).await;
    check(&col, &["boese", "c"], "nach dem zweiten Neustart").await;
    close(engine, col).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn eingefrorene_luecke_heilt_beim_naechsten_oeffnen() {
    let dir = tempfile::tempdir().unwrap();
    cutover_after_checkpoint(dir.path(), &["a", "boese"], &[]).await;
    let (engine, col) = reopen(dir.path()).await;
    // Ohne neuen Eintrag schriebe der Flush nichts; so friert er die Sicht ein.
    insert(&col, "d").await;
    engine.storage().flush().await.unwrap();
    close(engine, col).await;
    let (engine, col) = reopen(dir.path()).await;
    check(&col, &["a", "boese", "d"], "nach Flush und Neustart").await;
    close(engine, col).await;
}
