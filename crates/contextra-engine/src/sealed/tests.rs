//! Versiegelter Bestand (`D-229` Teilschritt 4). Einen produktiven Schreiber gibt es noch nicht;
//! [`write_sealed`] versiegelt den vorbereiteten Commit so, wie Teilschritt 5 es tun wird.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use contextra_crypto::{
    KeyContext, KeyKind, KeyManager, RecordContext, RecordHeader, SecretString, SubjectKeyStore,
};
use contextra_ports::{CommitApplier, CommitOutcome, CommitRequest, DurableBatch, StagedOp, WalOp};
use contextra_store::record::{
    decode_sealed_value, decode_vector_into, manifest_key, record_key, vector_key, ChunkRecord,
    ManifestSource, RecordFlags, SealedDocumentManifest,
};
use contextra_store::sstable::{BlockCache, SstableReader};
use contextra_store::wal::mfw5::{encode_batch_payload, scan_segment_readonly};
use contextra_store::{LsmConfig, StoreEnv};
use contextra_types::{
    AwaitLevel, CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError,
    DeploymentProfile, DocKey, GenerationId, TenantId, TxId,
};

use super::{is_sealed, is_sealed_manifest, unless_gated, unless_gated_vector};
use crate::apply::EngineApplier;
use crate::collection::{CollectionHandle, SearchQuery};
use crate::commit::prepare::{compute_content_hash, prepare_write, WriteTarget};
use crate::commit::{DocumentWrite, ExpectedVersion, IngestChunk, WriteOutcome};
use crate::engine::{Engine, EngineConfig};
use crate::erasure::{DerivedPolicy, EraseOptions, EraseTarget};
use crate::relations::ChunkRelations;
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

    let failed_vec = || Err(contextra_crypto::CryptoError::IntegrityViolation.into());
    assert!(matches!(unless_gated_vector(failed_vec(), true), Ok(None)));
    assert!(unless_gated_vector(failed_vec(), false).is_err());
}

#[test]
fn sealed_vektor_und_manifest_ohne_klartext_brechen_anwenden_ab() {
    let applier = EngineApplier::new();
    let vec_batch = DurableBatch {
        commit_seq: CommitSeq::from_wire(1),
        commit_unix_ms: 0,
        ops: vec![WalOp::PutSealedVector {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            slot: ChunkSlot(0),
            dim: 2,
            sealed_bytes: Bytes::from_static(b"\x81umschlag"),
        }],
        applied_bytes: 0,
    };
    assert!(applier.apply_batch(&vec_batch).is_err());

    let sm = SealedDocumentManifest {
        content_hash: [0x42; 32],
        chunk_slots: vec![ChunkSlot(0)],
        gen: GenerationId(0),
        sealed_source: b"sealed-src".to_vec(),
        pages: 1,
        acl_labels: BTreeSet::new(),
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 0,
        version: 1,
    };
    let manifest_batch = DurableBatch {
        commit_seq: CommitSeq::from_wire(1),
        commit_unix_ms: 0,
        ops: vec![WalOp::PutManifest {
            tenant: TenantId::SYSTEM,
            col: CatalogColId(1),
            expected_version: None,
            doc_key: key("m"),
            manifest_bytes: Bytes::from(sm.encode().unwrap()),
        }],
        applied_bytes: 0,
    };
    assert!(applier.apply_batch(&manifest_batch).is_err());
}

fn sealed_cfg(dir: &Path) -> EngineConfig {
    EngineConfig::new(LsmConfig {
        path: dir.to_path_buf(),
        profile: Some(DeploymentProfile::Micro),
        seal_documents_internal: true,
        ..LsmConfig::default()
    })
    .with_passphrase("test-passphrase".to_string())
}

fn copy_dir_recursive(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let ty = entry.file_type().unwrap();
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target);
        } else if ty.is_file() {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

fn doc_id_hash(store_id: &[u8; 16], tenant: TenantId, col: CatalogColId, doc: &DocKey) -> [u8; 16] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(b"CTX-DOC-DEK-V1");
    hasher.update(store_id);
    hasher.update(&tenant.as_u64().to_le_bytes());
    hasher.update(&col.as_u32().to_le_bytes());
    hasher.update(doc.as_bytes());
    let mut out = [0u8; 16];
    hasher.finalize_xof().fill(&mut out);
    out
}

fn place_aad(tenant: TenantId, col: CatalogColId) -> [u8; 12] {
    let mut out = [0u8; 12];
    out[..8].copy_from_slice(&tenant.as_u64().to_le_bytes());
    out[8..].copy_from_slice(&col.as_u32().to_le_bytes());
    out
}

fn open_subject_store(dir: &Path) -> (SubjectKeyStore, [u8; 16], [u8; 16]) {
    let io = StoreEnv::system().io;
    let vfs = Arc::clone(io.vfs());
    let manifest_bytes = std::fs::read(dir.join("MANIFEST")).unwrap();
    let store_id: [u8; 16] = manifest_bytes[32..48].try_into().unwrap();
    let anchor_tag: [u8; 16] = manifest_bytes[96..112].try_into().unwrap();
    let epoch = u64::from_le_bytes(manifest_bytes[112..120].try_into().unwrap());
    let store = SubjectKeyStore::open(
        vfs,
        dir,
        KeyContext {
            store_id,
            boot_epoch: 0,
            profile: DeploymentProfile::Micro,
        },
        &SecretString::new("test-passphrase".to_string()),
        epoch,
    )
    .unwrap();
    (store, store_id, anchor_tag)
}

#[tokio::test]
async fn sealed_schreiber_versiegelt_text_vektor_uri_und_content_hash() {
    const CANARY_TEXT: &str = "kanarie-text-versiegelt-987654321";
    const CANARY_URI: &str = "mem://kanarie-uri-versiegelt-54321";
    const CANARY_MIME: &str = "application/x-kanarie-mime";
    const CANARY_VEC: [f32; 4] = [0.618_034, 0.754_877, 0.569_840, 0.447_214];
    const SECOND_VEC: [f32; 4] = [0.111_111, 0.222_222, 0.333_333, 0.912_345];

    let tmp = tempfile::tempdir().unwrap();
    let engine = Engine::open(sealed_cfg(tmp.path())).await.unwrap();
    let col = engine
        .create_collection(TenantId::SYSTEM, name(), 4, b"fp-v1")
        .await
        .unwrap();
    let tenant = col.tenant;
    let col_id = col.col;

    let make_canary_write = |doc_name: &str| DocumentWrite {
        collection: name(),
        doc_key: key(doc_name),
        chunks: vec![
            IngestChunk {
                chunk_index: 0,
                section_id: "sec-0".to_string(),
                text: CANARY_TEXT.to_string(),
                vector: Some(CANARY_VEC.to_vec()),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            },
            IngestChunk {
                chunk_index: 1,
                section_id: "sec-1".to_string(),
                text: "zweiter-chunk-fuer-erase-slots".to_string(),
                vector: Some(SECOND_VEC.to_vec()),
                metadata: BTreeMap::new(),
                flags: RecordFlags::new(false, 0),
            },
        ],
        source: ManifestSource {
            uri: CANARY_URI.to_string(),
            mime: CANARY_MIME.to_string(),
            pages: 3,
        },
        acl_labels: BTreeSet::new(),
        expected_version: ExpectedVersion::Any,
        embedding_fingerprint: b"fp-v1".to_vec(),
        ingested_at_ms: 1_700_000_000_000,
    };

    // Ungeschlüsselter BLAKE3-Content-Hash als verbotene Kanarie.
    let plain_encoded: Vec<Vec<u8>> = make_canary_write("doc-kanarie")
        .chunks
        .iter()
        .map(|c| {
            ChunkRecord {
                doc_key: key("doc-kanarie"),
                chunk_index: c.chunk_index,
                section_id: c.section_id.clone(),
                flags: c.flags,
                metadata: c.metadata.clone(),
                text: c.text.clone(),
            }
            .encode()
            .unwrap()
        })
        .collect();
    let unkeyed_content_hash = compute_content_hash(&plain_encoded);

    // 1. Versiegeltes Schreiben via regulärem `upsert` + `upsert_batch`.
    let out = col.upsert(make_canary_write("doc-kanarie")).await.unwrap();
    assert!(matches!(out, WriteOutcome::Committed { .. }));

    // Quelle + Ableitung für `detach_sources`, plus ein Löschkandidat für `compact_now`.
    let mut derived_chunk = IngestChunk {
        chunk_index: 0,
        section_id: "der".to_string(),
        text: "ableitung-text".to_string(),
        vector: Some(CANARY_VEC.to_vec()),
        metadata: BTreeMap::new(),
        flags: RecordFlags::new(false, 0),
    };
    ChunkRelations {
        derived_from: vec![key("quelle-detach")],
        ..ChunkRelations::default()
    }
    .attach(&mut derived_chunk)
    .unwrap();
    let batch_out = col
        .upsert_batch(vec![
            DocumentWrite {
                collection: name(),
                doc_key: key("quelle-detach"),
                chunks: vec![IngestChunk {
                    chunk_index: 0,
                    section_id: "q".to_string(),
                    text: "quelle-text".to_string(),
                    vector: Some(SECOND_VEC.to_vec()),
                    metadata: BTreeMap::new(),
                    flags: RecordFlags::new(false, 0),
                }],
                source: ManifestSource {
                    uri: "mem://quelle".to_string(),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: BTreeSet::new(),
                expected_version: ExpectedVersion::Absent,
                embedding_fingerprint: b"fp-v1".to_vec(),
                ingested_at_ms: 1_700_000_000_000,
            },
            DocumentWrite {
                collection: name(),
                doc_key: key("ableitung-detach"),
                chunks: vec![derived_chunk],
                source: ManifestSource {
                    uri: "mem://ableitung".to_string(),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: BTreeSet::new(),
                expected_version: ExpectedVersion::Absent,
                embedding_fingerprint: b"fp-v1".to_vec(),
                ingested_at_ms: 1_700_000_000_000,
            },
            DocumentWrite {
                collection: name(),
                doc_key: key("doc-weg"),
                chunks: vec![IngestChunk {
                    chunk_index: 0,
                    section_id: "w".to_string(),
                    text: "weg-text".to_string(),
                    vector: Some(SECOND_VEC.to_vec()),
                    metadata: BTreeMap::new(),
                    flags: RecordFlags::new(false, 0),
                }],
                source: ManifestSource {
                    uri: "mem://weg".to_string(),
                    mime: "text/plain".to_string(),
                    pages: 1,
                },
                acl_labels: BTreeSet::new(),
                expected_version: ExpectedVersion::Absent,
                embedding_fingerprint: b"fp-v1".to_vec(),
                ingested_at_ms: 1_700_000_000_000,
            },
        ])
        .await
        .unwrap();
    assert_eq!(batch_out.len(), 3);
    assert!(batch_out
        .iter()
        .all(|o| matches!(o, WriteOutcome::Committed { .. })));

    // Rohprüfung im Store: Record (`0x81`), Vektor (`0x81`) und Manifest (`0x82`) versiegelt.
    let raw_manifest = col
        .storage
        .get_tracked(
            TxId::new(0),
            &manifest_key(tenant, col_id, &key("doc-kanarie")),
        )
        .await
        .unwrap()
        .unwrap();
    assert!(is_sealed_manifest(&raw_manifest));
    let sm = SealedDocumentManifest::decode(&raw_manifest).unwrap();
    assert_ne!(
        sm.content_hash, unkeyed_content_hash,
        "content_hash muss geschlüsselt sein"
    );
    let slot0 = sm.chunk_slots[0];
    let raw_rec = col
        .storage
        .get_tracked(TxId::new(0), &record_key(tenant, col_id, sm.gen, slot0))
        .await
        .unwrap()
        .unwrap();
    assert!(is_sealed(&raw_rec));
    let raw_vec = col
        .storage
        .get_tracked(TxId::new(0), &vector_key(tenant, col_id, sm.gen, slot0))
        .await
        .unwrap()
        .unwrap();
    assert!(is_sealed(&raw_vec));

    // 2. Live: `get` + `search` (Text & Vektor mit StoreRescoreReader).
    let principal = Principal::for_tenant(TenantId::SYSTEM);
    let loaded = col
        .get(&key("doc-kanarie"), &principal, ScopeOpts::default())
        .await
        .unwrap();
    assert_eq!(loaded.chunks.len(), 2);
    assert_eq!(loaded.chunks[0].text, CANARY_TEXT);
    assert_eq!(loaded.manifest.source.uri, CANARY_URI);
    assert_eq!(loaded.manifest.source.mime, CANARY_MIME);

    let mut q_vec = SearchQuery::new(TenantId::SYSTEM, 5);
    q_vec.vector = Some(CANARY_VEC.to_vec());
    let vec_hits = col.search(q_vec.clone()).await.unwrap().hits;
    assert!(vec_hits.iter().any(|h| h.doc_key == key("doc-kanarie")));

    let mut q_txt = SearchQuery::new(TenantId::SYSTEM, 5);
    q_txt.text = Some("kanarie".to_string());
    let txt_hits = col.search(q_txt.clone()).await.unwrap().hits;
    assert!(txt_hits.iter().any(|h| h.doc_key == key("doc-kanarie")));

    // 3. Neustart + `upsert` muss `NoOp` (Unchanged) liefern!
    close(engine, col).await;
    let engine = Engine::open(sealed_cfg(tmp.path())).await.unwrap();
    let col = engine.collection(TenantId::SYSTEM, &name()).await.unwrap();
    engine.quiesce(Duration::from_secs(30)).await.unwrap();

    let noop = col.upsert(make_canary_write("doc-kanarie")).await.unwrap();
    assert!(
        matches!(noop, WriteOutcome::Unchanged { .. }),
        "identisches versiegeltes Dokument nach Neustart muss NoOp sein, erhalten: {noop:?}"
    );
    let vec_hits = col.search(q_vec.clone()).await.unwrap().hits;
    assert!(vec_hits.iter().any(|h| h.doc_key == key("doc-kanarie")));

    // 4. `compact_now` (Cutover auf `0x82`-Manifeste und `0x81`-Records/-Vektoren).
    col.delete(&key("doc-weg"), ExpectedVersion::Any)
        .await
        .unwrap();
    assert!(col.compact_now().await.unwrap());
    let loaded = col
        .get(&key("doc-kanarie"), &principal, ScopeOpts::default())
        .await
        .unwrap();
    assert_eq!(loaded.manifest.source.uri, CANARY_URI);
    assert_eq!(loaded.manifest.source.mime, CANARY_MIME);
    assert!(col
        .search(q_vec.clone())
        .await
        .unwrap()
        .hits
        .iter()
        .any(|h| h.doc_key == key("doc-kanarie")));

    // 5. `detach_sources` (`DerivedPolicy::Keep` schreibt `ableitung-detach` versiegelt neu).
    let detach_res = col
        .erase_batch_with_options(
            vec![key("quelle-detach")],
            AwaitLevel::Purged,
            &EraseOptions {
                derived: DerivedPolicy::Keep,
                ..EraseOptions::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(detach_res.len(), 1);
    assert!(detach_res[0].outcome.is_ok());
    let detached = col
        .get(&key("ableitung-detach"), &principal, ScopeOpts::default())
        .await
        .unwrap();
    assert_eq!(detached.chunks[0].text, "ableitung-text");
    let raw_det_manifest = col
        .storage
        .get_tracked(
            TxId::new(0),
            &manifest_key(tenant, col_id, &key("ableitung-detach")),
        )
        .await
        .unwrap()
        .unwrap();
    assert!(is_sealed_manifest(&raw_det_manifest));

    // 6. `erase_slots` (entfernt Chunk 1 von `doc-kanarie`, Manifest bleibt `0x82`).
    let explained = col
        .explain(&key("doc-kanarie"), &principal, ScopeOpts::default())
        .unwrap();
    assert_eq!(explained.visible_slots.len(), 2);
    col.erase(
        EraseTarget::Slots {
            gen: explained.gen,
            slots: vec![explained.visible_slots[1]],
        },
        AwaitLevel::Gated,
    )
    .await
    .unwrap();
    let after_slot_erase = col
        .get(&key("doc-kanarie"), &principal, ScopeOpts::default())
        .await
        .unwrap();
    assert_eq!(after_slot_erase.chunks.len(), 1);
    assert_eq!(after_slot_erase.chunks[0].text, CANARY_TEXT);
    let raw_after_slot = col
        .storage
        .get_tracked(
            TxId::new(0),
            &manifest_key(tenant, col_id, &key("doc-kanarie")),
        )
        .await
        .unwrap()
        .unwrap();
    assert!(is_sealed_manifest(&raw_after_slot));

    // Flush (SSTables mit `doc-kanarie`) + ein versiegeltes Dokument im aktiven WAL (`doc-kanarie-wal`).
    col.storage.force_flush().await.unwrap();
    let wal_out = col
        .upsert(make_canary_write("doc-kanarie-wal"))
        .await
        .unwrap();
    assert!(matches!(wal_out, WriteOutcome::Committed { .. }));

    // 7. Datenkopie ziehen, bevor wir die Engine schließen (enthält SSTables UND aktives WAL).
    let copy_dir = tempfile::tempdir().unwrap();
    copy_dir_recursive(tmp.path(), copy_dir.path());
    close(engine, col).await;

    // 8. Prüfung auf der Datenkopie: mit Store-DEK alle SSTables und WALs entschlüsseln.
    let (mut subject_store, store_id, anchor_tag) = open_subject_store(copy_dir.path());
    let store_km = Arc::new(subject_store.store_key_manager().unwrap());
    let io = StoreEnv::system().io;
    let vfs = Arc::clone(io.vfs());
    let block_cache = Arc::new(BlockCache::new(1 << 20));

    let canary_vec_bytes: Vec<u8> = CANARY_VEC.iter().flat_map(|v| v.to_le_bytes()).collect();
    let forbidden: [(&str, &[u8]); 5] = [
        ("text", CANARY_TEXT.as_bytes()),
        ("uri", CANARY_URI.as_bytes()),
        ("mime", CANARY_MIME.as_bytes()),
        ("vektor", &canary_vec_bytes),
        ("unkeyed_content_hash", &unkeyed_content_hash),
    ];

    let mut sealed_rec_sample: Option<Bytes> = None;
    let mut sealed_vec_sample: Option<Bytes> = None;
    let mut sealed_manifest_sample: Option<SealedDocumentManifest> = None;
    let mut wal_seen_sealed_vec = false;
    let mut wal_chain_tag = anchor_tag;

    let mut entries: Vec<_> = std::fs::read_dir(copy_dir.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();

    let dm_target = manifest_key(tenant, col_id, &key("doc-kanarie"));
    for path in &entries {
        let name_str = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name_str.ends_with(".sst") {
            let reader = SstableReader::open_with_vfs(
                path,
                Arc::clone(&block_cache),
                Some(Arc::clone(&store_km)),
                Arc::clone(&vfs),
            )
            .await
            .unwrap();
            let pairs = reader.scan_prefix(b"").await.unwrap();
            for (k, v, _, _) in pairs {
                for (label, needle) in forbidden {
                    assert!(
                        !v.windows(needle.len()).any(|w| w == needle),
                        "Kanarie '{label}' im Store-DEK-Klartext einer SSTable ({name_str}) gefunden!"
                    );
                }
                if k.as_ref() == dm_target.as_ref() && is_sealed_manifest(&v) {
                    sealed_manifest_sample = Some(SealedDocumentManifest::decode(&v).unwrap());
                }
            }
        } else if name_str.ends_with(".wal") {
            let raw_wal = std::fs::read(path).unwrap();
            if raw_wal.iter().all(|&b| b == 0) {
                continue;
            }
            let mut decoded_batches = Vec::new();
            let mut scanned = false;
            for start_tag in [wal_chain_tag, anchor_tag, [0u8; 16]] {
                decoded_batches.clear();
                if let Ok(end_tag) =
                    scan_segment_readonly(&io, path, Some(&store_km), start_tag, |batch| {
                        decoded_batches.push(batch.clone());
                        Ok(true)
                    })
                {
                    wal_chain_tag = end_tag;
                    scanned = true;
                    break;
                }
            }
            assert!(scanned, "WAL-Segment {name_str} nicht mit Store-DEK lesbar");
            for batch in &decoded_batches {
                let payload = encode_batch_payload(batch).unwrap();
                for (label, needle) in forbidden {
                    assert!(
                        !payload.windows(needle.len()).any(|w| w == needle),
                        "Kanarie '{label}' im Store-DEK-Klartext des WAL ({name_str}) gefunden!"
                    );
                }
                for op in &batch.ops {
                    match op {
                        WalOp::PutRecord { record_bytes, .. } if is_sealed(record_bytes) => {
                            if sealed_rec_sample.is_none() {
                                sealed_rec_sample = Some(record_bytes.clone());
                            }
                        }
                        WalOp::PutSealedVector { sealed_bytes, .. } => {
                            wal_seen_sealed_vec = true;
                            if sealed_vec_sample.is_none() {
                                sealed_vec_sample = Some(sealed_bytes.clone());
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    assert!(wal_seen_sealed_vec, "WAL muss PutSealedVector enthalten");

    // Probe für `doc-kanarie` aus SSTable (manifest) und `doc-kanarie-wal` aus WAL (record + vector).
    let sm_sample = sealed_manifest_sample.expect("versiegeltes Manifest in SSTable erwartet");
    let rec_sample = sealed_rec_sample.expect("versiegelter Record im WAL erwartet");
    let vec_sample = sealed_vec_sample.expect("versiegelter Vektor im WAL erwartet");

    // 9. Positivkontrolle MIT DEK: Record, Vektor und Manifest-Quelle entschlüsselbar!
    let kanarie_id = doc_id_hash(&store_id, tenant, col_id, &key("doc-kanarie"));
    let kanarie_wal_id = doc_id_hash(&store_id, tenant, col_id, &key("doc-kanarie-wal"));
    let logical = place_aad(tenant, col_id);

    let open_envelope = |store: &SubjectKeyStore,
                         kind: u8,
                         expected_id: [u8; 16],
                         envelope: &[u8]|
     -> Option<Vec<u8>> {
        let dek_id = RecordHeader::parse(envelope).unwrap().dek_id;
        let id = store.id_of(KeyKind::Document, dek_id)?;
        if id != expected_id {
            return None;
        }
        let ctx = RecordContext {
            subject_id_hash: id,
            record_kind: kind,
            logical_key: &logical,
        };
        #[expect(
            clippy::disallowed_methods,
            reason = "D-93/test-only: Negativprobe erwartet Err nach Widerruf"
        )]
        store.with_cipher(dek_id, |c| c.open(&ctx, envelope)).ok()
    };

    let src_plain = open_envelope(&subject_store, 3, kanarie_id, &sm_sample.sealed_source)
        .expect("Positivkontrolle: Manifest-Quelle muss mit DEK öffenbar sein");
    let uri_len = usize::from(u16::from_le_bytes([src_plain[0], src_plain[1]]));
    let uri = std::str::from_utf8(&src_plain[2..2 + uri_len]).unwrap();
    let mime_off = 2 + uri_len;
    let mime_len = usize::from(u16::from_le_bytes([
        src_plain[mime_off],
        src_plain[mime_off + 1],
    ]));
    let mime = std::str::from_utf8(&src_plain[mime_off + 2..mime_off + 2 + mime_len]).unwrap();
    assert_eq!(uri, CANARY_URI);
    assert_eq!(mime, CANARY_MIME);

    let rec_env = decode_sealed_value(&rec_sample).unwrap();
    let rec_plain = open_envelope(&subject_store, 1, kanarie_wal_id, rec_env)
        .expect("Positivkontrolle: Record muss mit DEK öffenbar sein");
    let rec = ChunkRecord::decode(&rec_plain).unwrap();
    assert_eq!(rec.text, CANARY_TEXT);

    let vec_env = decode_sealed_value(&vec_sample).unwrap();
    let vec_plain = open_envelope(&subject_store, 2, kanarie_wal_id, vec_env)
        .expect("Positivkontrolle: Vektor muss mit DEK öffenbar sein");
    let mut vec_vals = Vec::new();
    decode_vector_into(&vec_plain, &mut vec_vals).unwrap();
    assert_eq!(vec_vals, CANARY_VEC);

    // 10. Dokument-DEKs aus `subjects.kdb` widerrufen → danach nicht mehr entschlüsselbar!
    let rotation = subject_store
        .revoke_many(&[
            (KeyKind::Document, kanarie_id),
            (KeyKind::Document, kanarie_wal_id),
        ])
        .unwrap();
    let new_epoch = rotation.epoch_kek_id();
    rotation
        .manifest_written(|_| Ok::<(), contextra_crypto::CryptoError>(()))
        .unwrap()
        .overwrite_previous()
        .unwrap();
    drop(subject_store);

    let after_revoke = SubjectKeyStore::open(
        Arc::clone(&vfs),
        copy_dir.path(),
        KeyContext {
            store_id,
            boot_epoch: 0,
            profile: DeploymentProfile::Micro,
        },
        &SecretString::new("test-passphrase".to_string()),
        new_epoch,
    )
    .unwrap();
    assert!(
        open_envelope(&after_revoke, 3, kanarie_id, &sm_sample.sealed_source).is_none(),
        "Manifest-Quelle darf nach DEK-Widerruf nicht mehr öffenbar sein"
    );
    assert!(
        open_envelope(&after_revoke, 1, kanarie_wal_id, rec_env).is_none(),
        "Record darf nach DEK-Widerruf nicht mehr öffenbar sein"
    );
    assert!(
        open_envelope(&after_revoke, 2, kanarie_wal_id, vec_env).is_none(),
        "Vektor darf nach DEK-Widerruf nicht mehr öffenbar sein"
    );
    // Der Store-DEK öffnet die Dateien weiterhin — die Chiffrate sind physisch noch da,
    // aber ohne Dokument-DEK kryptographisch unlesbar.
    let _still_opens_store: KeyManager = after_revoke.store_key_manager().unwrap();
}
