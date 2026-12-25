//! Versiegelter Bestand (`D-229` Teilschritt 4). Einen produktiven Schreiber gibt es noch nicht;
//! [`write_sealed`] versiegelt den vorbereiteten Commit so, wie Teilschritt 5 es tun wird.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::path::Path;
use std::time::Duration;

use bytes::Bytes;
use contextra_ports::{CommitApplier, CommitOutcome, CommitRequest, DurableBatch, StagedOp, WalOp};
use contextra_store::record::{record_key, ChunkRecord, ManifestSource, RecordFlags};
use contextra_store::LsmConfig;
use contextra_types::{
    AwaitLevel, CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DocKey,
    GenerationId, TenantId, TxId,
};

use super::{is_sealed, unless_gated};
use crate::apply::EngineApplier;
use crate::collection::{CollectionHandle, SearchQuery};
use crate::commit::prepare::{prepare_write, WriteTarget};
use crate::commit::{DocumentWrite, ExpectedVersion, IngestChunk};
use crate::engine::{Engine, EngineConfig};
use crate::erasure::EraseTarget;
use crate::search::{Principal, ScopeOpts};

fn name() -> CollectionName {
    CollectionName::try_new("default".to_string()).unwrap()
}

fn key(s: &str) -> DocKey {
    DocKey::try_new(s.as_bytes().to_vec()).unwrap()
}

fn cfg(dir: &Path) -> EngineConfig {
    EngineConfig::new(LsmConfig {
        path: dir.to_path_buf(),
        ..LsmConfig::default()
    })
    .with_passphrase("test-passphrase".to_string())
}

async fn create(dir: &Path) -> (Engine, CollectionHandle) {
    let engine = Engine::open(cfg(dir)).await.unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name(), 2, b"fp-v1")
        .await
        .unwrap();
    (engine, col)
}

/// Öffnet und wartet auf den Textnachzug.
async fn reopen(dir: &Path) -> (Engine, CollectionHandle) {
    let engine = Engine::open(cfg(dir)).await.unwrap();
    let col = engine.collection(TenantId::SYSTEM, &name()).await.unwrap();
    engine.quiesce(Duration::from_secs(30)).await.unwrap();
    (engine, col)
}

async fn close(engine: Engine, col: CollectionHandle) {
    drop(col);
    engine.close().await.unwrap();
}

async fn write_sealed(col: &CollectionHandle, doc: &str) {
    let write = DocumentWrite {
        collection: name(),
        doc_key: key(doc),
        chunks: vec![IngestChunk {
            chunk_index: 0,
            section_id: "s".to_string(),
            text: format!("gemeinsam {doc}"),
            vector: Some(vec![1.0, 0.0]),
            metadata: BTreeMap::new(),
            flags: RecordFlags::new(false, 0),
        }],
        source: ManifestSource {
            uri: format!("mem://{doc}"),
            mime: "text/plain".to_string(),
            pages: 1,
        },
        acl_labels: Default::default(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    };
    let (tenant, collection) = (col.tenant, col.col);
    let prepared = prepare_write(
        WriteTarget {
            tenant,
            col: collection,
            gen: GenerationId(0),
            name: &col.name,
            dim: col.expected_dim,
        },
        &write,
        None,
        false,
    )
    .unwrap()
    .unwrap();
    let CommitRequest::SubmitBatch { mut ops } = prepared.request else {
        panic!("SubmitBatch erwartet");
    };
    col.storage
        .ensure_document_keys(tenant, collection, &[key(doc)])
        .await
        .unwrap();
    for op in &mut ops {
        if let StagedOp::PutChunk { record_bytes, .. } = op {
            let record = ChunkRecord::decode(record_bytes).unwrap();
            let plain = record.clone();
            let sealed: Bytes = col
                .storage
                .with_document_crypto(move |c| c.seal_record(tenant, collection, &plain))
                .await
                .unwrap();
            col.applier.expect_sealed(sealed.clone(), record);
            *record_bytes = sealed;
        }
    }
    let outcome = col
        .storage
        .submit_commit(CommitRequest::SubmitBatch { ops })
        .await;
    let CommitOutcome::Committed(receipt) = outcome else {
        panic!("Committed erwartet, erhalten: {outcome:?}");
    };
    col.wait_visible(receipt.seq).await.unwrap();
}

async fn texts(col: &CollectionHandle, doc: &str) -> Option<Vec<String>> {
    let principal = Principal::for_tenant(TenantId::SYSTEM);
    match col.get(&key(doc), &principal, ScopeOpts::default()).await {
        Ok(d) => Some(d.chunks.into_iter().map(|c| c.text).collect()),
        Err(ContextraError::NotFound(_)) => None,
        Err(e) => panic!("get({doc}): {e}"),
    }
}

/// `get`, Text- und Vektorsuche (samt Hydration) sehen genau `live`.
async fn check(col: &CollectionHandle, live: &[&str], when: &str) {
    let mut want: Vec<_> = live.iter().map(|d| key(d)).collect();
    want.sort();
    for doc in live {
        assert_eq!(
            texts(col, doc).await,
            Some(vec![format!("gemeinsam {doc}")]),
            "{when}"
        );
    }
    let mut text = SearchQuery::new(TenantId::SYSTEM, 10);
    text.text = Some("gemeinsam".to_string());
    let mut vector = SearchQuery::new(TenantId::SYSTEM, 10);
    vector.vector = Some(vec![1.0, 0.0]);
    for (signal, query) in [("Text", text), ("Vektor", vector)] {
        let hits = col.search(query).await.unwrap().hits;
        let mut got: Vec<_> = hits.iter().map(|h| h.doc_key.clone()).collect();
        got.sort();
        assert_eq!(got, want, "{when}: {signal}");
    }
}

/// Positivkontrolle: Im Store liegt wirklich der versiegelte Wert.
async fn assert_stored_sealed(col: &CollectionHandle, slot: u32) {
    let k = record_key(col.tenant, col.col, GenerationId(0), ChunkSlot(slot));
    let raw = col
        .storage
        .get_tracked(TxId::new(0), &k)
        .await
        .unwrap()
        .unwrap();
    assert!(is_sealed(&raw));
}

#[tokio::test]
async fn sealed_live_und_nach_neustart_lesbar() {
    let tmp = tempfile::tempdir().unwrap();
    let (engine, col) = create(tmp.path()).await;
    write_sealed(&col, "a").await;
    write_sealed(&col, "b").await;
    assert_stored_sealed(&col, 0).await;
    check(&col, &["a", "b"], "live").await;
    close(engine, col).await;

    let (engine, col) = reopen(tmp.path()).await;
    check(&col, &["a", "b"], "Neustart").await;
    close(engine, col).await;
}

#[tokio::test]
async fn sealed_replay_ohne_flush_lesbar() {
    let tmp = tempfile::tempdir().unwrap();
    let (engine, col) = create(tmp.path()).await;
    write_sealed(&col, "a").await;
    // Prozessende ohne Flush: kein `close`.
    drop(col);
    drop(engine);

    let (engine, col) = reopen(tmp.path()).await;
    check(&col, &["a"], "Replay").await;
    close(engine, col).await;

    // Danach stammt der Text aus Segmenten; er muss dort vollständig sein.
    let (engine, col) = reopen(tmp.path()).await;
    check(&col, &["a"], "nach Replay und Flush").await;
    close(engine, col).await;
}

#[tokio::test]
async fn sealed_flush_dann_wal_absturz_laedt_vollstaendig_nach() {
    let tmp = tempfile::tempdir().unwrap();
    let (engine, col) = create(tmp.path()).await;
    write_sealed(&col, "a").await;
    col.storage.force_flush().await.unwrap();
    write_sealed(&col, "b").await;
    // Absturz ohne zweiten Flush: "a" liegt im Segment, "b" nur im WAL (`content_pending`).
    drop(col);
    drop(engine);

    let (engine, col) = reopen(tmp.path()).await;
    check(&col, &["a", "b"], "Flush dann WAL-Absturz").await;
    close(engine, col).await;

    // Danach sind beide Dokumente auch aus den neu geflushten Segmenten lesbar.
    let (engine, col) = reopen(tmp.path()).await;
    check(&col, &["a", "b"], "nach erneutem Flush").await;
    close(engine, col).await;
}

#[tokio::test]
async fn sealed_cutover_und_replay_des_cutovers() {
    let tmp = tempfile::tempdir().unwrap();
    let (engine, col) = create(tmp.path()).await;
    write_sealed(&col, "a").await;
    write_sealed(&col, "weg").await;
    col.delete(&key("weg"), ExpectedVersion::Any).await.unwrap();
    assert!(col.compact_now().await.unwrap());
    check(&col, &["a"], "Cutover").await;
    drop(col);
    drop(engine);

    let (engine, col) = reopen(tmp.path()).await;
    check(&col, &["a"], "Replay des Cutovers").await;
    close(engine, col).await;
}

#[tokio::test]
async fn sealed_purge_entfernt_nur_das_ziel() {
    let tmp = tempfile::tempdir().unwrap();
    let (engine, col) = create(tmp.path()).await;
    write_sealed(&col, "a").await;
    write_sealed(&col, "weg").await;
    col.erase(
        EraseTarget::Document {
            doc_key: key("weg"),
        },
        AwaitLevel::Purged,
    )
    .await
    .unwrap();
    assert_eq!(texts(&col, "weg").await, None);
    check(&col, &["a"], "nach Purge").await;
    close(engine, col).await;
}

#[test]
fn sealed_ohne_klartext_bricht_das_anwenden_ab() {
    let applier = EngineApplier::new();
    let batch = DurableBatch {
        commit_seq: CommitSeq::from_wire(1),
        commit_unix_ms: 0,
        ops: vec![WalOp::PutRecord {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            gen: GenerationId(0),
            slot: ChunkSlot(0),
            record_bytes: Bytes::from_static(b"\x81umschlag"),
        }],
        applied_bytes: 0,
    };
    assert!(applier.apply_batch(&batch).is_err());
}

#[test]
fn sealed_unlesbar_wird_nur_gesperrt_uebersprungen() {
    let failed = || Err(contextra_crypto::CryptoError::IntegrityViolation.into());
    assert!(matches!(unless_gated(failed(), true), Ok(None)));
    assert!(unless_gated(failed(), false).is_err());
    let broken = Err(ContextraError::Serialization("kaputt".into()));
    assert!(unless_gated(broken, true).is_err());
}
