//! Abnahmetests der Kernfehler (PS §4: F-02, F-04…F-07, F-14) über die öffentliche API.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use contextra::{
    CollectionName, ContextraError, DocKey, DocumentWrite, ExpectedVersion, IngestChunk,
    ManifestSource, Principal, RecordFlags, ScopeOpts, WriteOutcome,
};
use std::collections::{BTreeMap, BTreeSet};

fn name(s: &str) -> CollectionName {
    CollectionName::try_new(s.to_string()).unwrap()
}

fn key(s: &str) -> DocKey {
    DocKey::try_new(s.as_bytes().to_vec()).unwrap()
}

fn write(col: &str, doc: &str, text: &str, vector: Option<Vec<f32>>, fp: &[u8]) -> DocumentWrite {
    DocumentWrite {
        collection: name(col),
        doc_key: key(doc),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: text.to_string(),
            vector,
            metadata: BTreeMap::new(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: format!("mem://{doc}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: fp.to_vec(),
        ingested_at_ms: 0,
    }
}

fn vec4() -> Option<Vec<f32>> {
    Some(vec![1.0, 0.0, 0.0, 0.0])
}

#[tokio::test]
async fn f02_abweichender_fingerprint_wird_abgelehnt() {
    let dir = tempfile::tempdir().unwrap();
    let db = contextra::open(dir.path()).await.unwrap();
    let col = db.create_collection(name("c"), 4, b"fp").await.unwrap();
    let err = col
        .upsert(write("c", "a", "x", vec4(), b"ANDERES-MODELL"))
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::ModelMismatch(_)), "{err:?}");
    assert_eq!(format!("{:?}", err.class()), "Input");
    col.upsert(write("c", "b", "ohne Vektor", None, b"ANDERES-MODELL"))
        .await
        .unwrap();
    col.upsert(write("c", "a", "x", vec4(), b"fp"))
        .await
        .unwrap();
    db.close().await.unwrap();
}

#[tokio::test]
async fn f04_open_legt_fehlendes_verzeichnis_an() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a/b/c");
    contextra::open(&path).await.unwrap().close().await.unwrap();
    contextra::open(&path).await.unwrap().close().await.unwrap();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 8)]
async fn f05_any_ist_last_writer_wins() {
    let dir = tempfile::tempdir().unwrap();
    let db = contextra::open(dir.path()).await.unwrap();
    let col = db.create_collection(name("c"), 0, b"").await.unwrap();
    col.upsert(write("c", "a", "start", None, b""))
        .await
        .unwrap();
    let tasks: Vec<_> = (0..32)
        .map(|i| {
            let col = col.clone();
            tokio::spawn(async move {
                col.upsert(write("c", "a", &format!("{i}"), None, b""))
                    .await
            })
        })
        .collect();
    for task in tasks {
        let out = task.await.unwrap();
        assert!(matches!(out, Ok(WriteOutcome::Committed { .. })), "{out:?}");
    }
    let doc = col
        .get(
            &key("a"),
            &Principal::for_tenant(db.tenant()),
            ScopeOpts::default(),
        )
        .await
        .unwrap();
    assert_eq!((doc.version, doc.chunks.len()), (33, 1));

    let tasks: Vec<_> = (0..8)
        .map(|i| {
            let col = col.clone();
            tokio::spawn(async move {
                let mut w = write("c", "a", &format!("e{i}"), None, b"");
                w.expected_version =
                    ExpectedVersion::Exactly(contextra::KeyVersion::try_new(33).unwrap());
                col.upsert(w).await
            })
        })
        .collect();
    let mut ok = 0;
    for task in tasks {
        match task.await.unwrap() {
            Ok(_) => ok += 1,
            Err(e) => assert!(matches!(e, ContextraError::Conflict(_)), "{e:?}"),
        }
    }
    assert_eq!(ok, 1);
    db.close().await.unwrap();
}

#[tokio::test]
async fn f06_close_gibt_sperre_frei_und_handles_melden_closed() {
    let dir = tempfile::tempdir().unwrap();
    let db = contextra::open(dir.path()).await.unwrap();
    let col = db.create_collection(name("c"), 0, b"").await.unwrap();
    db.close().await.unwrap();
    let db = contextra::open(dir.path()).await.unwrap();

    let principal = Principal::for_tenant(db.tenant());
    let err = col
        .upsert(write("c", "a", "x", None, b""))
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::Closed), "{err:?}");
    let err = col
        .get(&key("a"), &principal, ScopeOpts::default())
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::Closed), "{err:?}");
    let err = col
        .delete(&key("a"), ExpectedVersion::Any)
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::Closed), "{err:?}");
    db.close().await.unwrap();
}

#[tokio::test]
async fn f07_create_collection_bindet_nicht_um() {
    let dir = tempfile::tempdir().unwrap();
    let db = contextra::open(dir.path()).await.unwrap();
    db.create_collection(name("text"), 0, b"").await.unwrap();
    db.create_collection(name("vec"), 4, b"fp").await.unwrap();
    db.create_collection(name("text"), 0, b"").await.unwrap();
    db.create_collection(name("vec"), 4, b"fp").await.unwrap();
    for (col, dim, fp) in [
        ("text", 4, &b"fp"[..]),
        ("vec", 8, b"fp"),
        ("vec", 4, b"anders"),
        ("vec", 0, b""),
    ] {
        let res = db.create_collection(name(col), dim, fp).await;
        assert!(
            matches!(res, Err(ContextraError::ModelMismatch(_))),
            "{col} {dim}"
        );
    }
    db.close().await.unwrap();
}

#[tokio::test]
async fn f14_nul_wird_abgelehnt() {
    let dir = tempfile::tempdir().unwrap();
    let db = contextra::open(dir.path()).await.unwrap();
    let col = db.create_collection(name("c"), 0, b"").await.unwrap();
    let err = col
        .upsert(write("c", "a", "vor\0nach", None, b""))
        .await
        .unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
    db.close().await.unwrap();
}

/// `PS-F03`: die fünf Pflichtbegriffe aus PS §4.3 finden das Beispieldokument.
#[tokio::test]
async fn f03_deutsche_suche_findet_varianten() {
    let dir = tempfile::tempdir().unwrap();
    let db = contextra::open(dir.path()).await.unwrap();
    let col = db.create_collection(name("c"), 0, b"").await.unwrap();
    let text =
        "Die Kündigungsfrist im Haftpflichtversicherungsvertrag steht in der Müllerstraße 5.";
    col.upsert(write("c", "a", text, None, b"")).await.unwrap();
    col.upsert(write("c", "b", "Die Heizung wird gewartet.", None, b""))
        .await
        .unwrap();
    db.close().await.unwrap();
    // Nach Neustart: Der Index wird aus dem Rohtext neu aufgebaut.
    let db = contextra::open(dir.path()).await.unwrap();
    let col = db.collection(&name("c")).await.unwrap();
    for begriff in [
        "Müllerstrasse",
        "Muellerstrasse",
        "Haftpflicht",
        "Versicherungsvertrag",
        "Kündigungsfristen",
    ] {
        let mut q = contextra::SearchQuery::new(db.tenant(), 5);
        q.text = Some(begriff.to_string());
        let hits = col.search(q).await.unwrap().hits;
        let docs: Vec<_> = hits.iter().map(|h| h.doc_key.clone()).collect();
        assert_eq!(docs, vec![key("a")], "{begriff}");
    }
    db.close().await.unwrap();
}

/// `PS-F08`: Treffer und `recall` nennen Quelle und Seite.
#[tokio::test]
async fn f08_treffer_und_recall_tragen_quelle_und_seite() {
    let dir = tempfile::tempdir().unwrap();
    let db = contextra::open(dir.path()).await.unwrap();
    let col = db.create_collection(name("c"), 0, b"").await.unwrap();
    let mut w = write("c", "a", "Die Frist beträgt drei Monate.", None, b"");
    w.chunks[0]
        .metadata
        .insert("page".into(), contextra::MetadataScalar::Int(7));
    col.upsert(w).await.unwrap();

    let mut q = contextra::SearchQuery::new(db.tenant(), 5);
    q.text = Some("Frist".to_string());
    let hit = col.search(q.clone()).await.unwrap().hits.remove(0);
    assert_eq!((hit.source.as_str(), hit.page), ("mem://a", Some(7)));

    let ev = col
        .recall(q, contextra::RecallOptions::default())
        .await
        .unwrap()
        .evidence
        .remove(0);
    assert_eq!((ev.source.as_str(), ev.page), ("mem://a", Some(7)));
    db.close().await.unwrap();
}
