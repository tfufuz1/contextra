//! WPS-10/SB-24: Generationswechsel über den echten Store mit `EngineApplier`.
//!
//! `LsmStorage::compact_collection` schreibt einen `CompactCutover`-Frame; der Applier muss
//! daraus die Sicht in `g + 1` ableiten, live und beim WAL-Replay nach dem Öffnen.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use super::EngineApplier;
use bytes::Bytes;
use contextra_ports::{CommitApplier, CommitOutcome, CommitRequest, StagedOp};
use contextra_store::record::{ChunkSlotRef, ManifestSource, StagedDocumentManifest};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{CatalogColId, ChunkSlot, CollectionName, DocKey, GenerationId, TenantId};
use std::sync::atomic::Ordering;
use std::sync::Arc;

const COL: CatalogColId = CatalogColId(1);

fn tenant() -> TenantId {
    TenantId::try_new(1).unwrap()
}

async fn open(path: &std::path::Path) -> (LsmStorage, Arc<EngineApplier>) {
    let applier = Arc::new(EngineApplier::new());
    let cfg = LsmConfig {
        path: path.to_path_buf(),
        ..Default::default()
    };
    let s = LsmStorage::open_with_applier(cfg, Arc::clone(&applier) as Arc<dyn CommitApplier>)
        .await
        .unwrap();
    (s, applier)
}

async fn committed(s: &LsmStorage, req: CommitRequest) {
    let o = s.submit_commit(req).await;
    assert!(matches!(o, CommitOutcome::Committed(_)), "{o:?}");
}

/// Chunks 0, 1, 2 in `g0`; das Manifest referenziert 0 und 2.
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
    let chunk = || StagedOp::PutChunk {
        tenant: tenant(),
        col: COL,
        record_bytes: super::test_record_bytes(),
        vector: None,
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
        chunk(),
        chunk(),
        chunk(),
        StagedOp::PutManifest {
            tenant: tenant(),
            col: COL,
            expected_version: None,
            doc_key: DocKey::try_new(b"d".to_vec()).unwrap(),
            manifest_bytes: Bytes::from(manifest.encode().unwrap()),
        },
    ];
    committed(s, CommitRequest::SubmitBatch { ops }).await;
}

fn assert_rekeyed(a: &EngineApplier) {
    let v = a.view(tenant(), COL).expect("Sicht");
    assert_eq!(v.gen, GenerationId(1));
    assert_eq!(v.next_slot.load(Ordering::Acquire), 2);
    let seq = a.applied_seq();
    assert!(v.vis.visible(ChunkSlot(0), seq));
    assert!(v.vis.visible(ChunkSlot(1), seq));
    let st = v.state.read();
    let m = st.manifests.values().next().expect("Manifest");
    assert_eq!(m.gen, GenerationId(1));
    assert_eq!(m.chunk_slots, vec![ChunkSlot(0), ChunkSlot(1)]);
}

#[tokio::test]
async fn compact_collection_rekeys_engine_view_live_and_after_replay() {
    let dir = tempfile::tempdir().unwrap();
    {
        let (s, a) = open(dir.path()).await;
        seed(&s).await;
        s.compact_collection(tenant(), COL).await.unwrap();
        assert_rekeyed(&a);
    }
    let (_s, a) = open(dir.path()).await;
    assert_rekeyed(&a);
}
