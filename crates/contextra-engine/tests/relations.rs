//! Relationen, Hyperkanten, Zeitfilter, PathRAG und Kaskaden auf dem echten Store.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod support;

use std::collections::BTreeSet;

use contextra_engine::{
    ChunkRelations, CollectionHandle, DocumentWrite, ExpectedVersion, PathQuery, Relation,
    RelationHit, ScopeOpts, TimeScope,
};
use contextra_types::{AwaitLevel, ContextraError, TenantId};
use support::*;

fn doc(name: &str, rel: &ChunkRelations, expected: ExpectedVersion) -> DocumentWrite {
    let mut w = write(name, name, 1, expected);
    for chunk in &mut w.chunks {
        rel.attach(chunk).unwrap();
    }
    w
}

fn edge(a: &str, b: &str) -> ChunkRelations {
    ChunkRelations::default().with_relation(Relation::new("nah", [a, b]))
}

fn of(col: &CollectionHandle, entity: &str) -> Vec<RelationHit> {
    col.relations_of(
        entity,
        &principal(),
        ScopeOpts::default(),
        &TimeScope::default(),
    )
    .unwrap()
}

async fn insert(col: &CollectionHandle, name: &str, rel: &ChunkRelations) {
    col.insert(doc(name, rel, ExpectedVersion::Absent))
        .await
        .unwrap();
}

#[tokio::test]
async fn hyperkante_ist_von_jedem_mitglied_auffindbar() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    let rel = ChunkRelations::default()
        .with_relation(Relation::new("montage", ["arm", "greifer", "bolzen"]));
    insert(&col, "a", &rel).await;
    for m in ["arm", "greifer", "bolzen"] {
        let hits = of(&col, m);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].doc_key, key("a"));
    }
    assert!(of(&col, "rad").is_empty());
}

#[tokio::test]
async fn ungueltige_relation_wird_vor_dem_commit_abgelehnt() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    let mut w = write("a", "a", 1, ExpectedVersion::Absent);
    w.chunks[0].metadata.insert(
        contextra_engine::RELATIONS_KEY.to_string(),
        contextra_engine::MetadataScalar::Str(
            r#"{"relations":[{"label":"x","members":["nur-eins"]}]}"#.into(),
        ),
    );
    assert!(matches!(
        col.insert(w).await,
        Err(ContextraError::InvalidInput(_))
    ));
}

#[tokio::test]
async fn gueltigkeits_und_kenntniszeit_filtern_unabhaengig() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    let mut r = Relation::new("steht_in", ["palette", "zelle"]);
    r.valid_from_ms = Some(100);
    r.valid_to_ms = Some(200);
    r.recorded_at_ms = Some(150);
    r.invalidated_at_ms = Some(300);
    insert(&col, "a", &ChunkRelations::default().with_relation(r)).await;
    let count = |valid, known| {
        let time = TimeScope {
            valid_at_ms: valid,
            known_at_ms: known,
        };
        col.relations_of("palette", &principal(), ScopeOpts::default(), &time)
            .unwrap()
            .len()
    };
    assert_eq!(count(None, None), 1);
    assert_eq!(count(Some(100), None), 1);
    assert_eq!(count(Some(200), None), 0);
    assert_eq!(count(Some(150), Some(149)), 0);
    assert_eq!(count(Some(150), Some(150)), 1);
    assert_eq!(count(Some(150), Some(300)), 0);
}

#[tokio::test]
async fn acl_verbirgt_relationen() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    let mut w = doc("a", &edge("x", "y"), ExpectedVersion::Absent);
    w.acl_labels.insert("geheim".into());
    col.insert(w).await.unwrap();
    assert!(of(&col, "x").is_empty());
    let mut p = principal();
    p.labels.insert("geheim".into());
    let hits = col
        .relations_of("x", &p, ScopeOpts::default(), &TimeScope::default())
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(p.tenant, TenantId::SYSTEM);
}

#[tokio::test]
async fn upsert_ersetzt_und_delete_entfernt_relationen() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    insert(&col, "a", &edge("x", "y")).await;
    col.upsert(doc("a", &edge("x", "z"), ExpectedVersion::Any))
        .await
        .unwrap();
    assert!(of(&col, "y").is_empty());
    assert_eq!(of(&col, "z").len(), 1);
    col.delete(&key("a"), ExpectedVersion::Any).await.unwrap();
    assert!(of(&col, "x").is_empty());
}

#[tokio::test]
async fn relationen_ueberstehen_neustart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (e, col) = open_with(disk_cfg(dir.path())).await;
        insert(&col, "a", &edge("x", "y")).await;
        insert(&col, "b", &edge("x", "alt")).await;
        col.delete(&key("b"), ExpectedVersion::Any).await.unwrap();
        drop(col);
        e.close().await.unwrap();
    }
    let (_e, col) = reopen(disk_cfg(dir.path())).await;
    assert_eq!(of(&col, "x").len(), 1);
    assert!(of(&col, "alt").is_empty());
}

#[tokio::test]
async fn relationen_ueberstehen_kompaktierung_mit_neuen_slots() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    insert(&col, "weg", &edge("x", "alt")).await;
    insert(&col, "a", &edge("x", "y")).await;
    col.delete(&key("weg"), ExpectedVersion::Any).await.unwrap();
    col.compact_now().await.unwrap();
    let hits = of(&col, "x");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].doc_key, key("a"));
}

#[tokio::test]
async fn pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    insert(&col, "a", &edge("kamera", "greifer")).await;
    let mut r = Relation::new("hält", ["greifer", "bauteil"]);
    r.directed = true;
    insert(&col, "b", &ChunkRelations::default().with_relation(r)).await;
    let paths = |from: &str, to: &str| {
        let q = PathQuery {
            targets: BTreeSet::from([to.to_string()]),
            ..PathQuery::default()
        };
        col.find_paths(
            &BTreeSet::from([from.to_string()]),
            &q,
            &principal(),
            ScopeOpts::default(),
            &TimeScope::default(),
        )
        .unwrap()
    };
    let hin = paths("kamera", "bauteil");
    assert_eq!(hin.len(), 1);
    assert_eq!(hin[0].entities, ["kamera", "greifer", "bauteil"]);
    let belege: Vec<_> = hin[0].steps.iter().map(|s| s.doc_key.clone()).collect();
    assert_eq!(belege, [key("a"), key("b")]);
    assert!(paths("bauteil", "kamera").is_empty());

    let none = col
        .find_paths(
            &BTreeSet::from(["kamera".to_string()]),
            &PathQuery {
                max_expansions: 0,
                ..PathQuery::default()
            },
            &principal(),
            ScopeOpts::default(),
            &TimeScope::default(),
        )
        .unwrap();
    assert!(none.is_empty());
}

#[tokio::test]
async fn delete_cascade_ist_transitiv_und_laesst_unbeteiligte() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    insert(&col, "roh", &edge("x", "y")).await;
    insert(
        &col,
        "zusammenfassung",
        &ChunkRelations::default().with_source(&key("roh")),
    )
    .await;
    insert(
        &col,
        "bericht",
        &ChunkRelations::default().with_source(&key("zusammenfassung")),
    )
    .await;
    insert(&col, "fremd", &edge("p", "q")).await;
    let out = col.delete_cascade(&key("roh")).await.unwrap();
    assert_eq!(
        out.documents,
        [key("bericht"), key("zusammenfassung"), key("roh")]
    );
    for d in ["roh", "zusammenfassung", "bericht"] {
        assert!(matches!(
            col.get(&key(d), &principal(), ScopeOpts::default()).await,
            Err(ContextraError::NotFound(_))
        ));
    }
    assert_eq!(of(&col, "p").len(), 1);
}

#[tokio::test]
async fn erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (e, col) = open_with(disk_cfg(dir.path())).await;
        insert(&col, "roh", &edge("x", "y")).await;
        let rel = edge("x", "abgeleitet").with_source(&key("roh"));
        insert(&col, "kopie", &rel).await;
        let out = col
            .erase_cascade(&key("roh"), AwaitLevel::Purged)
            .await
            .unwrap();
        assert_eq!(out.documents, [key("kopie"), key("roh")]);
        assert!(of(&col, "x").is_empty());
        drop(col);
        e.close().await.unwrap();
    }
    let (_e, col) = reopen(disk_cfg(dir.path())).await;
    assert!(of(&col, "x").is_empty());
    assert!(of(&col, "abgeleitet").is_empty());
}

#[tokio::test]
async fn erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    insert(&col, "roh", &ChunkRelations::default()).await;
    insert(
        &col,
        "kopie",
        &ChunkRelations::default().with_source(&key("roh")),
    )
    .await;
    col.delete(&key("kopie"), ExpectedVersion::Any)
        .await
        .unwrap();
    let out = col
        .erase_cascade(&key("roh"), AwaitLevel::Purged)
        .await
        .unwrap();
    assert_eq!(out.documents, [key("kopie"), key("roh")]);
}

#[tokio::test]
async fn erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (e, col) = open_with(disk_cfg(dir.path())).await;
        insert(&col, "roh", &ChunkRelations::default()).await;
        insert(
            &col,
            "kopie",
            &ChunkRelations::default().with_source(&key("roh")),
        )
        .await;
        col.delete(&key("kopie"), ExpectedVersion::Any)
            .await
            .unwrap();
        drop(col);
        e.close().await.unwrap();
    }
    let (_e, col) = reopen(disk_cfg(dir.path())).await;
    let out = col
        .erase_cascade(&key("roh"), AwaitLevel::Purged)
        .await
        .unwrap();
    assert_eq!(out.documents, [key("kopie"), key("roh")]);
}
