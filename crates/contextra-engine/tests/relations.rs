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
    ChunkRelations, CollectionHandle, DerivedPolicy, DocumentWrite, EraseOptions, ErasureEvidence,
    ExpectedVersion, PathQuery, Relation, RelationHit, RelationScope, ScopeOpts, SearchQuery,
    TimeScope,
};
use contextra_ports::StorageEngine;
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

/// `B-723`: Eine nur ausgeblendete Ableitung enthält die Quelle noch und zählt mit.
#[tokio::test]
async fn reject_und_keep_sehen_ausgeblendete_ableitungen() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    insert(&col, "roh", &edge("x", "y")).await;
    // Vor der Ableitung prüfen: Der spätere Aufruf muss den neuen Datensatz nachlesen.
    assert!(col
        .derived_documents(&key("roh"), true)
        .await
        .unwrap()
        .is_empty());
    insert(
        &col,
        "kopie",
        &ChunkRelations::default().with_source(&key("roh")),
    )
    .await;
    col.delete(&key("kopie"), ExpectedVersion::Any)
        .await
        .unwrap();

    let erase = |derived| {
        let options = EraseOptions {
            derived,
            ..EraseOptions::default()
        };
        let col = col.clone();
        async move {
            col.erase_batch_with_options(vec![key("roh")], AwaitLevel::Purged, &options)
                .await
                .unwrap()
                .remove(0)
                .outcome
        }
    };
    let rejected = erase(DerivedPolicy::Reject).await;
    assert!(
        matches!(rejected, Err(ContextraError::InvalidInput(_))),
        "{rejected:?}"
    );
    // `D-219`: Ausgeblendet und mit Verweis auf die Quelle bleibt sie nicht liegen.
    assert_eq!(erase(DerivedPolicy::Keep).await.unwrap().derived_kept, 0);
    for doc in ["kopie", "roh"] {
        let evidence = col.erasure_evidence(&key(doc)).await.unwrap();
        // Abgeschlossen, aber ohne Plattenscan (`B-747`).
        assert_eq!(evidence, ErasureEvidence::Unscanned, "{doc}");
    }
}

/// Dateien, in denen `doc` als Ableitungsquelle steht (JSON-Form des Dokumentschlüssels).
fn dateien_mit_quelle(dir: &std::path::Path, doc: &str) -> Vec<std::path::PathBuf> {
    let needle = serde_json::to_vec(&key(doc)).unwrap();
    let mut open = vec![dir.to_path_buf()];
    let mut found = Vec::new();
    while let Some(dir) = open.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                open.push(path);
            } else if contextra_testkit::canary::read_file(&path)
                .unwrap()
                .windows(needle.len())
                .any(|w| w == needle)
            {
                found.push(path);
            }
        }
    }
    found
}

/// Quelle `personalakte-mueller` aus `archiv`, davon `kopie`.
async fn quelle_mit_ableitung(col: &CollectionHandle) {
    insert(col, "archiv", &ChunkRelations::default()).await;
    insert(
        col,
        "personalakte-mueller",
        &ChunkRelations::default().with_source(&key("archiv")),
    )
    .await;
    insert(
        col,
        "kopie",
        &edge("x", "y").with_source(&key("personalakte-mueller")),
    )
    .await;
}

fn keep() -> EraseOptions {
    EraseOptions {
        derived: DerivedPolicy::Keep,
        ..EraseOptions::default()
    }
}

/// `B-728`, `D-219`: Nach `Purged` mit `Keep` nennt nichts auf der Platte mehr die Quelle; die
/// Ableitung bleibt mit Text, Vektor und Relationen auffindbar und erbt deren Quelle.
#[tokio::test]
async fn purged_mit_keep_entfernt_den_quellschluessel_aus_der_ableitung() {
    for verdichten in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let (e, col) = open_with(disk_cfg(dir.path())).await;
        quelle_mit_ableitung(&col).await;
        e.storage().flush().await.unwrap();
        if verdichten {
            assert!(col.compact_now().await.unwrap());
        }
        // Positivkontrolle: Ohne Löschung findet die Suche den Schlüssel.
        assert!(!dateien_mit_quelle(dir.path(), "personalakte-mueller").is_empty());

        let mut items = col
            .erase_batch_with_options(
                vec![key("personalakte-mueller")],
                AwaitLevel::Purged,
                &keep(),
            )
            .await
            .unwrap();
        assert_eq!(items.remove(0).outcome.unwrap().derived_kept, 1);

        let pruefe = |col: CollectionHandle| async move {
            assert_eq!(
                texts(&col, "kopie").await,
                Some(vec!["kopie 0".to_string()])
            );
            assert!(vector_hits(&col).await.contains(&key("kopie")));
            assert_eq!(of(&col, "x").len(), 1);
            let erben = col.derived_documents(&key("archiv"), true).await.unwrap();
            assert_eq!(erben, [key("kopie")]);
            assert!(col
                .derived_documents(&key("personalakte-mueller"), true)
                .await
                .unwrap()
                .is_empty());
        };
        assert_eq!(
            dateien_mit_quelle(dir.path(), "personalakte-mueller"),
            Vec::<std::path::PathBuf>::new(),
            "verdichtet: {verdichten}"
        );
        pruefe(col.clone()).await;
        drop(col);
        e.close().await.unwrap();

        let (_e, col) = reopen(disk_cfg(dir.path())).await;
        assert!(dateien_mit_quelle(dir.path(), "personalakte-mueller").is_empty());
        pruefe(col).await;
    }
}

/// `D-219`: Auch das Aufräumen ausgeblendeter Dokumente entfernt ihre Schlüssel aus Ableitungen.
#[tokio::test]
async fn purge_retired_entfernt_den_quellschluessel_aus_der_ableitung() {
    let dir = tempfile::tempdir().unwrap();
    let (e, col) = open_with(disk_cfg(dir.path())).await;
    quelle_mit_ableitung(&col).await;
    col.delete(&key("personalakte-mueller"), ExpectedVersion::Any)
        .await
        .unwrap();
    e.storage().flush().await.unwrap();
    assert!(!dateien_mit_quelle(dir.path(), "personalakte-mueller").is_empty());
    col.purge_retired().await.unwrap();
    assert!(dateien_mit_quelle(dir.path(), "personalakte-mueller").is_empty());
    assert_eq!(
        texts(&col, "kopie").await,
        Some(vec!["kopie 0".to_string()])
    );
}

/// `B-709`, `D-202`: Der Filter wirkt vor den Signalen. Bei 1 % Selektivität liegen alle
/// ausgeschlossenen Dokumente näher an der Anfrage als jedes erlaubte; ein Nachfilter der
/// Kandidaten lieferte nichts. Referenz ist die erschöpfende Rangfolge.
#[tokio::test]
async fn pre_scope_verhungert_nicht_bei_einem_prozent_selektivitaet() {
    const DOCS: u32 = 2_000;
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    let selected = |i: u32| i % 100 == 7;
    let vector = |i: u32| {
        let part = f32::from(u16::try_from(i).unwrap()) / 2_000.0;
        let angle = if selected(i) {
            1.0 + part * 0.5
        } else {
            part * 0.5
        };
        vec![angle.cos(), angle.sin()]
    };
    let writes: Vec<DocumentWrite> = (0..DOCS)
        .map(|i| {
            let name = format!("d{i:04}");
            // Text überall gleich: Auch BM25 darf Ausgeschlossene nicht vorziehen.
            let mut w = write(&name, "gleicher text", 1, ExpectedVersion::Absent);
            let chunk = &mut w.chunks[0];
            chunk.vector = Some(vector(i));
            chunk.metadata.insert(
                "auswahl".to_string(),
                contextra_engine::MetadataScalar::Bool(selected(i)),
            );
            let entity = if selected(i) { "gesucht" } else { "fremd" };
            edge(entity, &name).attach(chunk).unwrap();
            // Ein erlaubtes Dokument gehört einem anderen Leserkreis.
            if i == 107 {
                w.acl_labels.insert("geheim".into());
            }
            w
        })
        .collect();
    for batch in writes.chunks(contextra_engine::MAX_BATCH_DOCS) {
        col.upsert_batch(batch.to_vec()).await.unwrap();
    }

    let mut expected: Vec<u32> = (0..DOCS).filter(|&i| selected(i) && i != 107).collect();
    expected.sort_by(|&a, &b| vector(b)[0].total_cmp(&vector(a)[0]));
    expected.truncate(10);
    let expected: Vec<_> = expected.iter().map(|i| key(&format!("d{i:04}"))).collect();

    let mut base = SearchQuery::new(TenantId::SYSTEM, 10);
    base.vector = Some(vec![1.0, 0.0]);
    let mut by_field = base.clone();
    by_field.filter = Some(contextra_types::FilterExpr::Eq {
        field: "auswahl".into(),
        value: serde_json::json!(true),
    });
    let mut by_relation = base.clone();
    by_relation.relation = Some(RelationScope {
        entity: "gesucht".to_string(),
        time: TimeScope::default(),
    });
    for query in [by_field, by_relation] {
        let found: Vec<_> = col
            .search(query.clone())
            .await
            .unwrap()
            .hits
            .into_iter()
            .map(|h| h.doc_key)
            .collect();
        assert_eq!(found, expected);
        let mut text = query;
        text.vector = None;
        text.text = Some("gleicher text".to_string());
        text.k = 100;
        let hits = col.search(text).await.unwrap().hits;
        assert_eq!(
            hits.len(),
            19,
            "19 von 20 erlaubt, eines durch ACL gesperrt"
        );
    }
}

/// Der Relationsbereich beachtet die Gültigkeitszeit und öffnet nichts Verborgenes.
#[tokio::test]
async fn relationsbereich_beachtet_zeit_und_acl() {
    let dir = tempfile::tempdir().unwrap();
    let (_e, col) = open_with(disk_cfg(dir.path())).await;
    let mut alt = Relation::new("steht_in", ["palette", "zelle"]);
    alt.valid_to_ms = Some(100);
    let mut neu = Relation::new("steht_in", ["palette", "rampe"]);
    neu.valid_from_ms = Some(100);
    insert(&col, "alt", &ChunkRelations::default().with_relation(alt)).await;
    insert(&col, "neu", &ChunkRelations::default().with_relation(neu)).await;
    let mut geheim = doc("geheim", &edge("palette", "x"), ExpectedVersion::Absent);
    geheim.acl_labels.insert("geheim".into());
    col.insert(geheim).await.unwrap();

    let search = |entity: &str, valid_at_ms| {
        let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
        q.vector = Some(vec![1.0, 0.0]);
        q.relation = Some(RelationScope {
            entity: entity.to_string(),
            time: TimeScope {
                valid_at_ms,
                known_at_ms: None,
            },
        });
        let col = col.clone();
        async move {
            let mut keys: Vec<_> = col
                .search(q)
                .await
                .unwrap()
                .hits
                .into_iter()
                .map(|h| h.doc_key)
                .collect();
            keys.sort();
            keys
        }
    };
    assert_eq!(search("palette", None).await, [key("alt"), key("neu")]);
    assert_eq!(search("palette", Some(50)).await, [key("alt")]);
    assert_eq!(search("palette", Some(100)).await, [key("neu")]);
    assert!(search("unbekannt", None).await.is_empty());
}
