//! `B-703`: Der Löschpfad liest nur die eigenen Datensätze und jede Seite einmal.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::Ordering;

use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{AwaitLevel, CollectionName, DocKey, TenantId};

use super::*;
use crate::{DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk};

fn write(name: &CollectionName, key: &str, chunks: u32) -> DocumentWrite {
    DocumentWrite {
        collection: name.clone(),
        doc_key: DocKey::try_new(key.as_bytes().to_vec()).unwrap(),
        chunks: (0..chunks)
            .map(|i| IngestChunk {
                chunk_index: i,
                section_id: format!("s{i}"),
                text: format!("inhalt {key} {i}"),
                vector: None,
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            })
            .collect(),
        source: ManifestSource {
            uri: format!("mem://{key}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
    }
}

async fn open() -> (tempfile::TempDir, Engine, CollectionHandle, CollectionName) {
    let dir = tempfile::tempdir().unwrap();
    let engine = Engine::open(EngineConfig::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..LsmConfig::default()
    }))
    .await
    .unwrap();
    let name = CollectionName::try_new("default").unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name.clone(), 0, &[])
        .await
        .unwrap();
    (dir, engine, col, name)
}

async fn gelesen_bei_erase(fuell: usize) -> u64 {
    let (_dir, _engine, col, name) = open().await;
    col.insert(write(&name, "ziel", 3)).await.unwrap();
    let writes: Vec<_> = (0..fuell)
        .map(|i| write(&name, &format!("fuell{i}"), 1))
        .collect();
    let out = col.bulk_upsert(writes).await;
    assert!(out.failed.is_empty());
    col.records_read.store(0, Ordering::Relaxed);
    let key = DocKey::try_new(b"ziel".to_vec()).unwrap();
    let (_out, _marks) = col.erase_with_marks(key, AwaitLevel::Purged).await.unwrap();
    col.records_read.load(Ordering::Relaxed)
}

/// Generation 0: Die Kosten hängen nicht von der Zahl fremder Dokumente ab.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn erase_liest_nur_eigene_datensaetze() {
    let klein = gelesen_bei_erase(10).await;
    let gross = gelesen_bei_erase(1_000).await;
    assert_eq!(klein, 3, "nur die drei eigenen Datensätze");
    assert_eq!(klein, gross, "Lesezahl hängt von fremden Dokumenten ab");
}

/// Zwei Dokumente mit zusammen 300 Datensätzen (zwei Seiten zu 256): jede Seite einmal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn older_generations_liest_jede_seite_einmal() {
    let (_dir, engine, col, name) = open().await;
    col.insert(write(&name, "a", 150)).await.unwrap();
    col.insert(write(&name, "b", 150)).await.unwrap();
    engine
        .storage()
        .compact_collection(TenantId::SYSTEM, col.col_id())
        .await
        .unwrap();
    assert_eq!(col.current_gen().0, 1);

    col.records_read.store(0, Ordering::Relaxed);
    let older = col.older_generations(None).await.unwrap();
    assert_eq!(older.len(), 2);
    assert_eq!(col.records_read.load(Ordering::Relaxed), 300);

    let want = BTreeSet::from([DocKey::try_new(b"a".to_vec()).unwrap()]);
    let only_a = col.older_generations(Some(&want)).await.unwrap();
    assert_eq!(only_a.len(), 1);
    let (_, recs) = only_a.into_iter().next().unwrap();
    assert_eq!(recs.keys.len(), 150);
}
