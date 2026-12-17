//! Konformanzsuite `c1`–`c7` + `k1`–`k2` für `RelationIndex` / `RelationErasureLayer` (`SPEC §7.1`, `B-708`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use contextra_engine::relations::{
    doc_id_for_key, ChunkRelations, Relation, RelationErasureLayer, RelationIndex, RelationScanner,
    RELATION_LAYER_NAME,
};
use contextra_ports::erasure::{DocScope, PrivilegedRead, ResolvedScope};
use contextra_ports::gate::ReadGate;
use contextra_ports::scanner::WitnessLayer;
use contextra_ports::{KeyPattern, KeyScope, Verdict};
use contextra_testkit::assert_layer_conformance;
use contextra_testkit::conformance::erasure_layer::{FaultSpec, LayerFixture};
use contextra_testkit::crash_vfs::CrashVfs;
use contextra_testkit::erasure_mocks::MockPrivilegedRead;
use contextra_testkit::gates::AlwaysRestrictedGate;
use contextra_types::{ChunkSlot, DocId, DocKey, ErasureId, TargetKind, TenantId, TxId};
use parking_lot::RwLock;

struct RelationLayerFixture {
    index: Arc<RwLock<RelationIndex>>,
    layer: RelationErasureLayer,
    scope_docs: RwLock<Vec<DocId>>,
    neighbor_docs: RwLock<Vec<DocId>>,
    direct_reads: AtomicU64,
}

impl RelationLayerFixture {
    fn doc_key(id: DocId) -> DocKey {
        DocKey::try_new(format!("doc:{}", id.inner()).into_bytes()).unwrap()
    }

    fn key_scope() -> KeyScope {
        KeyScope::new(vec![(
            KeyPattern::Prefix(b"rel/scope/".to_vec()),
            Verdict::In,
        )])
        .unwrap()
    }
}

impl LayerFixture for RelationLayerFixture {
    type Layer = RelationErasureLayer;

    fn new(_vfs: CrashVfs) -> Self {
        let index = Arc::new(RwLock::new(RelationIndex::default()));
        let layer = RelationErasureLayer::new(Arc::clone(&index));
        Self {
            index,
            layer,
            scope_docs: RwLock::new(Vec::new()),
            neighbor_docs: RwLock::new(Vec::new()),
            direct_reads: AtomicU64::new(0),
        }
    }

    fn layer(&self) -> &Self::Layer {
        &self.layer
    }

    fn seed(&self, n_scope: usize, n_neighbor: usize) {
        let mut idx = self.index.write();
        let mut sdocs = self.scope_docs.write();
        let mut ndocs = self.neighbor_docs.write();
        let mut slot = 0u32;

        for i in 0..n_scope {
            let doc = DocId::new(100 + i as u64);
            let key = Self::doc_key(doc);
            idx.insert_relations(
                ChunkSlot(slot),
                key,
                0,
                ChunkRelations::default().with_relation(Relation::new(
                    "scope_rel",
                    [format!("s_{i}"), format!("t_{i}")],
                )),
            );
            sdocs.push(doc);
            slot += 1;
        }
        for i in 0..n_neighbor {
            let doc = DocId::new(10_000 + i as u64);
            let key = Self::doc_key(doc);
            idx.insert_relations(
                ChunkSlot(slot),
                key,
                0,
                ChunkRelations::default().with_relation(Relation::new(
                    "neighbor_rel",
                    [format!("n_{i}"), format!("m_{i}")],
                )),
            );
            ndocs.push(doc);
            slot += 1;
        }
    }

    fn scope(&self) -> ResolvedScope {
        let docs: BTreeSet<DocId> = self.scope_docs.read().iter().copied().collect();
        ResolvedScope {
            id: ErasureId::from_u128(42),
            target_kind: TargetKind::Document,
            keys: Self::key_scope(),
            docs: vec![DocScope::Set {
                tenant: TenantId::SYSTEM,
                collection: "relations".to_string(),
                docs,
            }],
            plan_hash: [0u8; 32],
            unprovenanced: 0,
            expected_layers: vec![WitnessLayer::Custom(RELATION_LAYER_NAME.to_string())],
        }
    }

    fn neighbor_docs(&self) -> Vec<DocId> {
        self.neighbor_docs.read().clone()
    }

    fn neighbor_digest(&self) -> [u8; 32] {
        let neighbors: BTreeSet<DocId> = self.neighbor_docs.read().iter().copied().collect();
        self.index
            .read()
            .digest_matching(|key| neighbors.contains(&doc_id_for_key(key)))
    }

    fn state_digest(&self) -> [u8; 32] {
        self.index.read().digest_matching(|_| true)
    }

    fn plant_residue(&self) {
        if let Some(&doc) = self.scope_docs.read().first() {
            let key = Self::doc_key(doc);
            self.index.write().insert_relations(
                ChunkSlot(99_999),
                key,
                0,
                ChunkRelations::default().with_relation(Relation::new("residue", ["r_a", "r_b"])),
            );
        }
    }

    fn inject_fault(&self, f: FaultSpec) {
        if f == FaultSpec::BrokenScanner {
            self.layer.set_scanner_broken(true);
        } else {
            let (kind, detail) = f.expected_error();
            self.layer.set_next_fault(Some((kind, detail)));
        }
    }

    fn reader(&self) -> Arc<dyn PrivilegedRead> {
        let reader = MockPrivilegedRead::new(Self::key_scope());
        reader.insert(self.foreign_key(), bytes::Bytes::from_static(b"foreign"));
        Arc::new(reader)
    }

    fn foreign_key(&self) -> Vec<u8> {
        b"other/1".to_vec()
    }

    fn gate(&self) -> Arc<dyn ReadGate> {
        Arc::new(AlwaysRestrictedGate)
    }

    fn is_visible(&self, doc: DocId) -> bool {
        if self.layer.is_gated(doc) {
            return false;
        }
        let idx = self.index.read();
        !idx.slots_matching(|k| doc_id_for_key(k) == doc).is_empty()
    }

    fn direct_blocked_reads(&self) -> u64 {
        self.direct_reads.load(Ordering::Acquire)
    }
}

assert_layer_conformance!(RelationLayerFixture);

#[test]
fn blind_relation_scanner_fails_positive_control() {
    use contextra_ports::scanner::{LayerScanner, ScanTechnique};
    use contextra_testkit::ManualClock;

    let index = Arc::new(RwLock::new(RelationIndex::default()));
    let blind = RelationScanner::new(index).with_detector(|_, _, _| false);
    let scope = ResolvedScope {
        id: ErasureId::from_u128(1),
        target_kind: TargetKind::Document,
        keys: RelationLayerFixture::key_scope(),
        docs: vec![DocScope::Set {
            tenant: TenantId::SYSTEM,
            collection: "relations".to_string(),
            docs: BTreeSet::from([DocId::new(1)]),
        }],
        plan_hash: [0u8; 32],
        unprovenanced: 0,
        expected_layers: vec![WitnessLayer::Custom(RELATION_LAYER_NAME.to_string())],
    };
    let ctx = contextra_types::RequestContext::new(TenantId::SYSTEM, TxId::new(1));
    let clock = ManualClock::new(1);
    let err = blind.scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock);
    assert!(
        err.is_err(),
        "blinder RelationScanner muss an der KA-01-Positivkontrolle scheitern"
    );
}
