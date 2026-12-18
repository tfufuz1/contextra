//! Fassaden-Test `compact_now`. Der Speicherwachstumstest `PS-F01` steht in
//! `ps_speicher_alloc.rs` (eigenes Binary, deterministische Heap-Zählung, `B-752`).
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra::{
    CollectionName, Contextra, DocKey, DocumentWrite, ExpectedVersion, IngestChunk, ManifestSource,
    RecordFlags,
};

/// 10 kB Text; die Version macht jeden Stand unterscheidbar.
fn text(version: u32) -> String {
    let mut text = format!("Stand {version}. ");
    let mut i = 0u32;
    while text.len() < 10_000 {
        text.push_str(&format!("Vertrag{} regelt die Kündigungsfrist. ", i % 97));
        i += 1;
    }
    text
}

fn write(version: u32) -> DocumentWrite {
    DocumentWrite {
        collection: CollectionName::try_new("c".to_string()).unwrap(),
        doc_key: DocKey::try_new(b"doc".to_vec()).unwrap(),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s0".to_string(),
            text: text(version),
            vector: None,
            metadata: Default::default(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: "mem://doc".to_string(),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    }
}

async fn open(path: &std::path::Path) -> Contextra {
    contextra::open(path).await.unwrap()
}

#[tokio::test]
async fn compact_now_verdichtet_an_der_fassade() {
    let dir = tempfile::tempdir().unwrap();
    let db = open(dir.path()).await;
    let name = CollectionName::try_new("c".to_string()).unwrap();
    db.create_collection(name.clone(), 0, b"").await.unwrap();
    let col = db.collection(&name).await.unwrap();
    for v in 1..=3 {
        col.upsert(write(v)).await.unwrap();
    }
    assert!(db.compact_now(&name).await.unwrap());
    db.close().await.unwrap();
}
