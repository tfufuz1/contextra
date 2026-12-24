//! WPS-10: Generationswechsel mit Phase A (Stage-SST) und `CompactCutover`-Frame.
//!
//! Geprüfte Eigenschaften (SPEC §5.4): Nach `Committed` liegen alle von Manifesten
//! referenzierten Datensätze dicht unter `g + 1` und überleben den Neustart mit und ohne
//! Flush. Scheitert der Frame, bleibt `g` aktiv; die Stage-SST verschwindet beim Öffnen.
//! Ein Cutover auf veraltetem Stand wird abgewiesen.

use bytes::Bytes;
use contextra_ports::{CommitOutcome, CommitRequest, StagedOp, StorageEngine};
use contextra_store::record::{
    decode_vector_into, manifest_key, record_key, vector_key, ChunkSlotRef, DocumentManifest,
    ManifestSource, StagedDocumentManifest,
};
use contextra_store::wal::{Action, TxMatch};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DocKey, GenerationId,
    TenantId,
};
use std::collections::BTreeSet;

const COL: CatalogColId = CatalogColId(1);

fn tenant() -> TenantId {
    TenantId::try_new(1).unwrap()
}

fn cfg(path: &std::path::Path) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        ..Default::default()
    }
}

fn doc() -> DocKey {
    DocKey::try_new(b"d".to_vec()).unwrap()
}

async fn committed(s: &LsmStorage, req: CommitRequest) {
    let o = s.submit_commit(req).await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
}

/// Collection mit Chunks `a`, `b`, `c` in Generation 0; das Manifest referenziert `a` und `c`.
async fn seed(s: &LsmStorage) {
    committed(
        s,
        CommitRequest::CreateCollection {
            tenant: tenant(),
            name: CollectionName::try_new("docs").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        },
    )
    .await;
    committed(
        s,
        CommitRequest::BindFingerprint {
            tenant: tenant(),
            col: COL,
            dim: 1,
            fingerprint_bytes: Bytes::from_static(b"fp-1d"),
        },
    )
    .await;
    let chunk = |rec: &'static [u8]| StagedOp::PutChunk {
        tenant: tenant(),
        col: COL,
        record_bytes: Bytes::from_static(rec),
        vector: Some((1, vec![f32::from(rec[0])])),
    };
    let manifest = StagedDocumentManifest {
        content_hash: [7; 32],
        chunk_slots: vec![ChunkSlotRef::New(0), ChunkSlotRef::New(2)],
        source: ManifestSource {
            uri: "file:///d".to_owned(),
            mime: "text/plain".to_owned(),
            pages: 1,
        },
        acl_labels: Default::default(),
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
        version: 1,
    };
    let ops = vec![
        chunk(b"a"),
        chunk(b"b"),
        chunk(b"c"),
        StagedOp::PutManifest {
            tenant: tenant(),
            col: COL,
            expected_version: None,
            doc_key: doc(),
            manifest_bytes: Bytes::from(manifest.encode().unwrap()),
        },
    ];
    committed(s, CommitRequest::SubmitBatch { ops }).await;
}

async fn manifest(s: &LsmStorage) -> DocumentManifest {
    let bytes = s
        .get(&manifest_key(tenant(), COL, &doc()))
        .await
        .unwrap()
        .expect("manifest");
    DocumentManifest::decode(&bytes).unwrap()
}

async fn record(s: &LsmStorage, gen: u64, slot: u32) -> Option<Vec<u8>> {
    s.get(&record_key(
        tenant(),
        COL,
        GenerationId(gen),
        ChunkSlot(slot),
    ))
    .await
    .unwrap()
    .map(|v| v.to_vec())
}

async fn vector(s: &LsmStorage, gen: u64, slot: u32) -> Option<Vec<f32>> {
    let key = vector_key(tenant(), COL, GenerationId(gen), ChunkSlot(slot));
    s.get(&key).await.unwrap().map(|v| {
        let mut out = Vec::new();
        decode_vector_into(&v, &mut out).unwrap();
        out
    })
}

/// Liest das Manifest und folgt ihm zu den Datensätzen, wie es die Engine tut.
async fn resolved(s: &LsmStorage) -> (GenerationId, Vec<Option<Vec<u8>>>) {
    let m = manifest(s).await;
    let mut recs = Vec::new();
    for slot in &m.chunk_slots {
        recs.push(record(s, m.gen.as_u64(), slot.0).await);
    }
    (m.gen, recs)
}

fn sst_files(dir: &std::path::Path) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".sst"))
        .collect()
}

/// Das `MANIFEST` nennt genau die vorhandenen SSTables.
fn assert_no_orphans(dir: &std::path::Path) {
    let manifest = crate::manifest_v3::ManifestFile::read(dir);
    assert_eq!(manifest.sst_names(), sst_files(dir));
}

fn expected_after_cutover() -> (GenerationId, Vec<Option<Vec<u8>>>) {
    (
        GenerationId(1),
        vec![Some(b"a".to_vec()), Some(b"c".to_vec())],
    )
}

/// T-CUT-2: `Committed`, Drop ohne Flush, Öffnen → `g + 1` mit dichten Slots lesbar;
/// der nächste Chunk erhält den ersten freien Slot. T-CUT-3: nach Flush und Öffnen ebenso.
#[tokio::test]
async fn cutover_moves_referenced_records_and_survives_reopen() {
    let dir = tempfile::tempdir().unwrap();
    {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        seed(&s).await;
        let report = s.compact_collection(tenant(), COL).await.unwrap();
        assert_eq!(
            (report.new_gen, report.records, report.manifests),
            (GenerationId(1), 2, 1)
        );
        assert_eq!(resolved(&s).await, expected_after_cutover());
        assert_eq!(
            manifest(&s).await.chunk_slots,
            vec![ChunkSlot(0), ChunkSlot(1)]
        );
        // Nicht referenziertes `b` wandert nicht mit.
        assert_eq!(record(&s, 1, 2).await, None);
    }
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    assert_eq!(resolved(&s).await, expected_after_cutover());
    // Die Vektoren wandern mit ihren Datensätzen (`B-545`).
    assert_eq!(vector(&s, 1, 0).await, Some(vec![97.0]));
    assert_eq!(vector(&s, 1, 1).await, Some(vec![99.0]));
    assert_eq!(vector(&s, 1, 2).await, None);
    // Nicht geflushte Commits vor dem Cutover kommen aus dem WAL; die Stage-SST darf den
    // Replay-Stand nicht anheben (ST-01).
    assert_eq!(record(&s, 0, 1).await, Some(b"b".to_vec()));
    committed(
        &s,
        CommitRequest::SubmitBatch {
            ops: vec![StagedOp::PutChunk {
                tenant: tenant(),
                col: COL,
                record_bytes: Bytes::from_static(b"neu"),
                vector: None,
            }],
        },
    )
    .await;
    assert_eq!(record(&s, 1, 2).await, Some(b"neu".to_vec()));
    s.flush().await.unwrap();
    drop(s);
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    assert_eq!(resolved(&s).await, expected_after_cutover());
    assert_eq!(record(&s, 1, 2).await, Some(b"neu".to_vec()));
    assert_no_orphans(dir.path());
}

/// T-CUT-1: Der Cutover-Frame scheitert vor dem ersten Byte. Nach dem Öffnen gilt `g`
/// unverändert, und die Stage-SST ist aus Manifest und Verzeichnis verschwunden.
#[tokio::test]
async fn failed_cutover_frame_leaves_old_generation_and_removes_stage() {
    let dir = tempfile::tempdir().unwrap();
    let before = {
        let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
        seed(&s).await;
        let before = sst_files(dir.path());
        let _fail = s
            .faults()
            .arm(TxMatch::Any, Action::Fail(std::io::ErrorKind::Other));
        let err = s.compact_collection(tenant(), COL).await.unwrap_err();
        assert!(
            matches!(
                err,
                ContextraError::DurabilityOutcomeUnknown { .. } | ContextraError::Poisoned { .. }
            ),
            "{err:?}"
        );
        let staged = sst_files(dir.path()).difference(&before).count();
        assert_eq!(staged, 1, "Stage-SST vor dem Neustart");
        before
    };
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    assert_eq!(
        resolved(&s).await,
        (
            GenerationId(0),
            vec![Some(b"a".to_vec()), Some(b"c".to_vec())]
        )
    );
    assert_eq!(record(&s, 1, 0).await, None, "Waise ausgetragen");
    assert_eq!(vector(&s, 1, 0).await, None, "Waise ausgetragen");
    assert_eq!(sst_files(dir.path()), before, "Stage-SST entfernt");
    assert_no_orphans(dir.path());
    // Der nächste Versuch gelingt und vergibt dieselbe Generation.
    let report = s.compact_collection(tenant(), COL).await.unwrap();
    assert_eq!(report.new_gen, GenerationId(1));
    assert_eq!(resolved(&s).await, expected_after_cutover());
}

/// Ein Cutover, dessen Stage auf einem älteren Stand beruht, wird abgewiesen.
#[tokio::test]
async fn stale_cutover_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let s = LsmStorage::open(cfg(dir.path())).await.unwrap();
    seed(&s).await;
    let o = s
        .submit_commit(CommitRequest::CompactCutover {
            tenant: tenant(),
            col: COL,
            new_gen: GenerationId(1),
            new_next_slot: 0,
            rewritten_manifests: Vec::new(),
            expected_mutation: CommitSeq::from_wire(0),
        })
        .await;
    assert!(
        matches!(o, CommitOutcome::Rejected(ContextraError::Conflict(_))),
        "{o:?}"
    );
    assert_eq!(manifest(&s).await.gen, GenerationId(0));
    // Der Treiber kennt den aktuellen Stand und kommt durch.
    s.compact_collection(tenant(), COL).await.unwrap();
    assert_eq!(resolved(&s).await, expected_after_cutover());
}
