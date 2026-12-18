//! B-502 (`D-197`): Der Löschkern lehnt Aufträge ab, die den Manifestschlüssel einer aktiven
//! Quelle entfernen würden (`InvalidTarget` / `InvalidInput`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use bytes::Bytes;
use contextra_ports::erasure::{
    EraseRequest, EraseTarget, ErasureError, ErasureKernel, ErasurePolicy, ErasureReason,
    KeyPattern, KeyScope, ResolvedScope, TargetKind, Verdict,
};
use contextra_ports::{CommitOutcome, CommitRequest, StagedOp};
use contextra_store::lsm::{LsmConfig, LsmStorage, SourceState};
use contextra_store::record::{manifest_key, ChunkSlotRef, ManifestSource, StagedDocumentManifest};
use contextra_types::{CatalogColId, CollectionName, ContextraError, DocKey, ErasureId, TenantId};
use tempfile::TempDir;

fn tenant() -> TenantId {
    TenantId::try_new(1).unwrap()
}

fn doc() -> DocKey {
    DocKey::try_new(b"lebendes-dok".to_vec()).unwrap()
}

fn scope_for_manifest(key: Vec<u8>, id_byte: u8) -> (EraseRequest, ResolvedScope) {
    let id = ErasureId([id_byte; 16]);
    let keys = KeyScope::new(vec![(KeyPattern::Exact(key), Verdict::In)]).unwrap();
    let plan = ResolvedScope {
        id,
        target_kind: TargetKind::Tenant,
        keys,
        docs: Vec::new(),
        plan_hash: [id_byte; 32],
        expected_layers: Vec::new(),
        unprovenanced: 0,
    };
    let req = EraseRequest {
        id,
        target: EraseTarget::Tenant { tenant: tenant() },
        reason: ErasureReason::UserRequest,
        policy: ErasurePolicy::default(),
    };
    (req, plan)
}

#[tokio::test]
async fn accept_lehnt_manifestschluessel_einer_aktiven_quelle_ab() {
    let dir = TempDir::new().unwrap();
    let storage = LsmStorage::open(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .unwrap();

    let created = storage
        .submit_commit(CommitRequest::CreateCollection {
            tenant: tenant(),
            name: CollectionName::try_new("docs").unwrap(),
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(
        matches!(created, CommitOutcome::Committed(_)),
        "{created:?}"
    );
    let col = CatalogColId(1);

    let manifest = StagedDocumentManifest {
        content_hash: [3; 32],
        chunk_slots: vec![ChunkSlotRef::New(0)],
        source: ManifestSource {
            uri: "file:///live".to_owned(),
            mime: "text/plain".to_owned(),
            pages: 1,
        },
        acl_labels: Default::default(),
        embedding_fingerprint: Vec::new(),
        ingested_at_ms: 0,
        version: 1,
    };
    let out = storage
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![
                StagedOp::PutChunk {
                    tenant: tenant(),
                    col,
                    record_bytes: Bytes::from_static(b"chunk"),
                    vector: None,
                },
                StagedOp::PutManifest {
                    tenant: tenant(),
                    col,
                    expected_version: None,
                    doc_key: doc(),
                    manifest_bytes: Bytes::from(manifest.encode().unwrap()),
                },
            ],
        })
        .await;
    assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");

    let rec = storage
        .source_record(tenant(), col, &doc())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(rec.state, SourceState::Active);

    let mk = manifest_key(tenant(), col, &doc()).to_vec();
    let (req, plan) = scope_for_manifest(mk.clone(), 0xB2);
    let kernel = storage.erasure_kernel();

    // Rot vor B-502: accept akzeptiert den Auftrag für die aktive Quelle.
    let err = kernel
        .accept(&req, &plan)
        .await
        .expect_err("Manifestschlüssel einer aktiven Quelle muss abgelehnt werden");
    assert!(
        matches!(err, ErasureError::InvalidTarget(_)),
        "erwartet InvalidTarget, erhalten: {err:?}"
    );
    let mapped: ContextraError = err.into();
    assert!(
        matches!(mapped, ContextraError::InvalidInput(_)),
        "erwartet InvalidInput, erhalten: {mapped:?}"
    );

    // Nach Retire + DeleteManifest (Retired) ist der Löschauftrag zulässig.
    let mut del_ops: Vec<StagedOp> = rec
        .slots
        .iter()
        .map(|slot| StagedOp::Retire {
            tenant: tenant(),
            col,
            gen: rec.gen,
            slot: *slot,
        })
        .collect();
    del_ops.push(StagedOp::DeleteManifest {
        tenant: tenant(),
        col,
        expected_version: 1,
        doc_key: doc(),
    });
    let del_out = storage
        .submit_commit(CommitRequest::SubmitBatch { ops: del_ops })
        .await;
    assert!(
        matches!(del_out, CommitOutcome::Committed(_)),
        "{del_out:?}"
    );

    let (req2, plan2) = scope_for_manifest(mk, 0xC3);
    kernel
        .accept(&req2, &plan2)
        .await
        .expect("Retired-Quelle darf gelöscht werden");
}
