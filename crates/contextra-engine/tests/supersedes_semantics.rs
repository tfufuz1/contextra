//! `SUPERSEDES`-Semantik nach SPEC §8.7 (`E-53`): Ersetzung ist eine Eigenschaft des Korpus,
//! nicht der Treffermenge.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_engine::{ChunkWrite, Collection, Contextra, ContextraConfig};
use contextra_ports::StorageEngine;
use contextra_types::domain::LinkRelation;
use contextra_types::DocId;
use serde_json::{json, Map};

async fn open(dir: &std::path::Path) -> Contextra {
    let config = ContextraConfig {
        dimension: 4,
        ..ContextraConfig::default()
    };
    Contextra::open_with_config(dir, config).await.unwrap()
}

async fn put(col: &Collection, id: &str, text: &str) {
    let write = ChunkWrite {
        id: id.to_string(),
        embedding: None,
        metadata: Map::from_iter([("text".to_string(), json!(text))]),
    };
    col.replace_document(id, &[write]).await.unwrap();
}

async fn supersede(col: &Collection, new: &str, old: &str) {
    col.link_memories(
        DocId::from_key(new).unwrap(),
        DocId::from_key(old).unwrap(),
        LinkRelation::Supersedes,
    )
    .await
    .unwrap();
}

async fn search(col: &Collection, text: &str, k: usize) -> Vec<String> {
    let hits = col.query().text(text).k(k).execute().await.unwrap();
    hits.into_iter().map(|h| h.id.to_string()).collect()
}

#[tokio::test]
async fn superseded_doc_is_hidden_when_successor_does_not_match() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    put(&col, "old", "bekassine").await;
    put(&col, "new", "kiebitz").await;
    supersede(&col, "new", "old").await;

    assert_eq!(search(&col, "bekassine", 5).await, Vec::<String>::new());
}

#[tokio::test]
async fn deleting_the_successor_does_not_revive_the_old_version() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    put(&col, "old", "kiebitz").await;
    put(&col, "new", "kiebitz neu").await;
    supersede(&col, "new", "old").await;
    col.delete_document("new").await.unwrap();

    assert_eq!(search(&col, "kiebitz", 5).await, Vec::<String>::new());
}

#[tokio::test]
async fn superseded_docs_do_not_occupy_candidate_slots() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    // Die neue Fassung ist selbst Treffer; so prüft der Test nur das Kandidatenfenster.
    put(&col, "new", "kiebitz kiebitz kiebitz").await;
    // Mehr als 3k kurze (höher rangierende) ersetzte Fassungen vor dem einzigen gültigen Treffer.
    for i in 0..10 {
        let id = format!("old{i}");
        put(&col, &id, "kiebitz").await;
        supersede(&col, "new", &id).await;
    }
    put(&col, "rest", "kiebitz mit sehr viel weiterem text dahinter").await;

    assert_eq!(search(&col, "kiebitz", 2).await, vec!["new", "rest"]);
}

async fn unlink(col: &Collection, new: &str, old: &str) {
    col.unlink_memories(
        DocId::from_key(new).unwrap(),
        DocId::from_key(old).unwrap(),
        LinkRelation::Supersedes,
    )
    .await
    .unwrap();
}

fn entry_key(target: &str, source: &str) -> Vec<u8> {
    let mut key = b"__sup:".to_vec();
    key.extend_from_slice(&DocId::from_key(target).unwrap().inner().to_le_bytes());
    key.extend_from_slice(&DocId::from_key(source).unwrap().inner().to_le_bytes());
    key
}

#[tokio::test]
async fn only_unlink_revives_the_old_version_even_without_the_source() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    put(&col, "old", "kiebitz").await;
    put(&col, "new", "uhu").await;
    supersede(&col, "new", "old").await;
    // Neuschreiben beider Fassungen hebt nichts auf.
    put(&col, "new", "uhu zwei").await;
    put(&col, "old", "kiebitz zwei").await;
    assert!(search(&col, "kiebitz", 5).await.is_empty());
    assert!(col.get("old").await.unwrap().is_some());

    col.delete_document("new").await.unwrap();
    unlink(&col, "new", "old").await;
    assert_eq!(search(&col, "kiebitz", 5).await, vec!["old"]);
}

#[tokio::test]
async fn include_superseded_and_target_delete() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    put(&col, "old", "kiebitz").await;
    put(&col, "new", "uhu").await;
    supersede(&col, "new", "old").await;
    let all = col
        .query()
        .text("kiebitz")
        .include_superseded(true)
        .execute()
        .await
        .unwrap();
    assert_eq!(all.len(), 1);

    col.delete_document("old").await.unwrap();
    // Ein neu angelegtes Dokument gleicher ID ist nicht mehr verdrängt.
    put(&col, "old", "kiebitz").await;
    assert_eq!(search(&col, "kiebitz", 5).await, vec!["old"]);
}

#[tokio::test]
async fn superseded_docs_are_excluded_from_the_vector_signal() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    for (id, v) in [
        ("old", [1.0, 0.0, 0.0, 0.0]),
        ("rest", [0.6, 0.8, 0.0, 0.0]),
    ] {
        col.upsert(id, &v, Some(json!({}))).await.unwrap();
    }
    // Der Link kommt direkt mit den Metadaten (Weg von Insert, Upsert und Import).
    let links = json!({"links": [{
        "target": DocId::from_key("old").unwrap(),
        "relation": LinkRelation::Supersedes,
        "created_at_tx": 1
    }]});
    col.upsert("new", &[0.0, 0.0, 1.0, 0.0], Some(links))
        .await
        .unwrap();

    let hits = col
        .query()
        .vector(vec![1.0, 0.0, 0.0, 0.0])
        .k(1)
        .execute()
        .await
        .unwrap();
    assert_eq!(hits.first().map(|h| h.id.as_str()), Some("rest"));
}

/// Format v1 (`__sup:` ‖ Ziel ‖ Quelle -> `[1]`), Neustart und Aufbau für Bestandsdaten.
#[tokio::test]
async fn entry_format_survives_restart_and_is_backfilled() {
    let dir = tempfile::tempdir().unwrap();
    {
        let db = open(dir.path()).await;
        let col = db.collection("default").await.unwrap();
        put(&col, "old", "kiebitz").await;
        put(&col, "new", "uhu").await;
        supersede(&col, "new", "old").await;

        let storage = col.storage();
        let key = entry_key("old", "new");
        assert_eq!(
            storage.get(&key).await.unwrap().as_deref(),
            Some(&[1u8][..])
        );
        // Bestandszustand vor Einführung des Index: Link in den Metadaten, kein Eintrag.
        let tx = contextra_types::TxId::new(1 << 30);
        storage.delete(tx, &key).await.unwrap();
        storage
            .delete(tx, b"__meta:supersedes_backfill_v1")
            .await
            .unwrap();
        storage.commit(tx).await.unwrap();
    }
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    assert!(col
        .storage()
        .get(&entry_key("old", "new"))
        .await
        .unwrap()
        .is_some());
    assert!(search(&col, "kiebitz", 5).await.is_empty());
}

#[tokio::test]
async fn deleted_target_entry_stays_gone_after_restart() {
    let dir = tempfile::tempdir().unwrap();
    {
        let db = open(dir.path()).await;
        let col = db.collection("default").await.unwrap();
        put(&col, "old", "kiebitz").await;
        put(&col, "new", "uhu").await;
        supersede(&col, "new", "old").await;
        col.delete_document("old").await.unwrap();
        put(&col, "old", "kiebitz").await;
    }
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    assert_eq!(search(&col, "kiebitz", 5).await, vec!["old"]);
    supersede(&col, "new", "old").await;
    assert!(search(&col, "kiebitz", 5).await.is_empty());
}

#[tokio::test]
async fn corrupt_entry_fails_the_query() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    put(&col, "old", "kiebitz").await;
    let tx = contextra_types::TxId::new(1 << 30);
    col.storage().put(tx, b"__sup:kaputt", &[1]).await.unwrap();
    col.storage().commit(tx).await.unwrap();

    assert!(col.query().text("kiebitz").execute().await.is_err());
}

/// Differenzialtest: nach jedem Schritt stimmt die Suche mit einem naiven Modell überein.
#[tokio::test]
async fn matches_naive_model_in_a_named_collection() {
    const N: usize = 8;
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("work").await.unwrap();
    let id = |i: usize| format!("d{i}");
    let mut live: std::collections::BTreeSet<usize> = (0..N).collect();
    let mut links = std::collections::BTreeSet::<(usize, usize)>::new();
    for i in 0..N {
        put(&col, &id(i), "kiebitz").await;
    }
    // Fester linearer Kongruenzgenerator: deterministisch, Links nur von höher nach tiefer
    // (zyklenfrei).
    let mut state = 7u64;
    let mut next = |bound: usize| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        usize::try_from(state >> 33).unwrap() % bound
    };
    for step in 0..60 {
        let low = next(N - 1);
        let high = low + 1 + next(N - 1 - low);
        match next(4) {
            0 if live.contains(&high) && live.contains(&low) => {
                supersede(&col, &id(high), &id(low)).await;
                links.insert((high, low));
            }
            1 => {
                unlink(&col, &id(high), &id(low)).await;
                links.remove(&(high, low));
            }
            2 => {
                col.delete_document(&id(low)).await.unwrap();
                live.remove(&low);
                links.retain(|(_, target)| *target != low);
            }
            _ => {
                put(&col, &id(high), "kiebitz").await;
                live.insert(high);
            }
        }
        let mut expected: Vec<String> = (0..N)
            .filter(|i| live.contains(i) && !links.iter().any(|(_, t)| t == i))
            .map(id)
            .collect();
        let mut actual = search(&col, "kiebitz", N).await;
        expected.sort();
        actual.sort();
        assert_eq!(actual, expected, "Schritt {step}");
    }
}

/// Regression: Ein Tombstone aus Löschen oder Neuschreiben verdeckte das neue Posting.
#[tokio::test]
async fn rewritten_documents_stay_searchable() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let col = db.collection("default").await.unwrap();
    put(&col, "a", "kiebitz").await;
    put(&col, "a", "kiebitz").await;
    assert_eq!(search(&col, "kiebitz", 5).await, vec!["a"]);
    put(&col, "a", "uhu").await;
    put(&col, "a", "kiebitz").await;
    assert_eq!(search(&col, "kiebitz", 5).await, vec!["a"]);
    col.delete_document("a").await.unwrap();
    put(&col, "a", "kiebitz").await;
    assert_eq!(search(&col, "kiebitz", 5).await, vec!["a"]);
}
