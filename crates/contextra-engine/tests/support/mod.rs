//! Gemeinsame Helfer der Nachfolgetests für Klasse C und T (engine `PLAN.md` Schritt 8).
#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use contextra_engine::{
    CollectionHandle, DocumentWrite, Engine, EngineConfig, ExpectedVersion, IngestChunk, Principal,
    ScopeOpts, SearchQuery,
};
use contextra_ports::Vfs;
use contextra_store::record::{ManifestSource, RecordFlags};
use contextra_store::{LsmConfig, StoreEnv, StoreIo};
use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs};
use contextra_types::{CollectionName, ContextraError, DocKey, TenantId};

pub const DIM: u32 = 2;

pub fn name() -> CollectionName {
    CollectionName::try_new("default".to_string()).unwrap()
}

pub fn key(s: &str) -> DocKey {
    DocKey::try_new(s.as_bytes().to_vec()).unwrap()
}

pub fn principal() -> Principal {
    Principal::for_tenant(TenantId::SYSTEM)
}

/// Dokument `doc` mit `n` Chunks `"{tag} {i}"`, jeder mit Vektor `[1, 0]`.
pub fn write(doc: &str, tag: &str, n: u32, expected: ExpectedVersion) -> DocumentWrite {
    DocumentWrite {
        collection: name(),
        doc_key: key(doc),
        chunks: (0..n)
            .map(|i| IngestChunk {
                chunk_index: i,
                section_id: format!("sec-{i}"),
                text: format!("{tag} {i}"),
                vector: Some(vec![1.0, 0.0]),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            })
            .collect(),
        source: ManifestSource {
            uri: format!("mem://{doc}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: expected,
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    }
}

/// Konfiguration auf dem echten Dateisystem.
pub fn disk_cfg(dir: &Path) -> EngineConfig {
    EngineConfig::new(LsmConfig {
        path: dir.to_path_buf(),
        ..LsmConfig::default()
    })
}

/// Konfiguration, deren Store-I/O vollständig über die `CrashVfs` läuft. Die
/// Verzeichnissperre bleibt auf dem echten Temp-Verzeichnis.
pub fn crash_cfg(vfs: &CrashVfs, dir: &Path) -> EngineConfig {
    EngineConfig::new(LsmConfig {
        path: dir.to_path_buf(),
        env: StoreEnv::with_io(StoreIo::new(Arc::new(vfs.clone()))),
        ..LsmConfig::default()
    })
}

/// Frische `CrashVfs` mit dauerhaft angelegtem Datenverzeichnis.
pub fn fresh_vfs(seed: u64) -> (CrashVfs, tempfile::TempDir) {
    let real = tempfile::tempdir().unwrap();
    let vfs = CrashVfs::new(CrashSeed(seed));
    vfs.create_dir_all(real.path()).unwrap();
    vfs.sync_dir(Path::new("/")).unwrap();
    (vfs, real)
}

pub async fn open_with(cfg: EngineConfig) -> (Engine, CollectionHandle) {
    let engine = Engine::open(cfg).await.unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name(), DIM, b"fp-v1")
        .await
        .unwrap();
    (engine, col)
}

/// Öffnet einen bestehenden Store erneut und liefert die Test-Collection.
pub async fn reopen(cfg: EngineConfig) -> (Engine, CollectionHandle) {
    let engine = Engine::open(cfg).await.unwrap();
    let col = engine.collection(TenantId::SYSTEM, &name()).await.unwrap();
    (engine, col)
}

/// Chunk-Texte eines Dokuments; `None`, wenn es nicht sichtbar ist.
pub async fn texts(col: &CollectionHandle, doc: &str) -> Option<Vec<String>> {
    match col.get(&key(doc), &principal(), ScopeOpts::default()).await {
        Ok(d) => Some(d.chunks.into_iter().map(|c| c.text).collect()),
        Err(ContextraError::NotFound(_)) => None,
        Err(e) => panic!("get({doc}): {e}"),
    }
}

/// Dokumente der Treffer einer reinen Text- bzw. Vektorsuche.
pub async fn text_hits(col: &CollectionHandle, text: &str) -> Vec<DocKey> {
    let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
    q.text = Some(text.to_string());
    hits(col, q).await
}

pub async fn vector_hits(col: &CollectionHandle) -> Vec<DocKey> {
    let mut q = SearchQuery::new(TenantId::SYSTEM, 10);
    q.vector = Some(vec![1.0, 0.0]);
    hits(col, q).await
}

async fn hits(col: &CollectionHandle, q: SearchQuery) -> Vec<DocKey> {
    let mut keys: Vec<DocKey> = col
        .search(q)
        .await
        .unwrap()
        .hits
        .into_iter()
        .map(|h| h.doc_key)
        .collect();
    keys.sort();
    keys.dedup();
    keys
}
