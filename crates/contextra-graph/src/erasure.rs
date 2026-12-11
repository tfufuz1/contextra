//! Schlanke, deterministische Erasure-Schicht für den CSR-Graphen (`D-34` Rev. 6, `E-34`).

use std::collections::BTreeSet;
use std::sync::Arc;

use contextra_ports::{
    erasure::{DocScope, ErasureLayer, PurgeCx, PurgeOutcome, ResolvedScope},
    scanner::{LayerScanner, ScanSession, WitnessLayer},
    BoxFuture, LayerError,
};
use contextra_types::{DocId, EntityId, LayerErrorKind, LayerProgress, RequestContext, Result};

use crate::csr::graph_persist::{delete_edge_op, entity_key, EdgeIdentity, GraphKvOp};
use crate::csr::{CsrGraph, GraphInner};

/// Scanner für den CSR-Graphen zur Verifikation vollständiger Dokumenten- und Collection-Löschung.
#[derive(Clone)]
pub struct GraphScanner {
    graph: Arc<CsrGraph>,
    /// Treffer-Prädikat `(Dokument, breiter Scope, Ziel-Dokumente)`; Scan und
    /// Positivkontrolle nutzen dasselbe (KA-01).
    detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool,
}

fn default_detect(doc: DocId, broad: bool, targets: &BTreeSet<DocId>) -> bool {
    broad || targets.contains(&doc)
}

impl GraphScanner {
    /// Erzeugt einen neuen [`GraphScanner`].
    pub fn new(graph: Arc<CsrGraph>) -> Self {
        Self {
            graph,
            detect: default_detect,
        }
    }

    /// Testhilfe: ersetzt das Treffer-Prädikat, z. B. durch einen blinden Scanner.
    #[cfg(test)]
    pub(crate) fn with_detector(
        mut self,
        detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool,
    ) -> Self {
        self.detect = detect;
        self
    }

    fn scan_positive_control(&self, session: &mut ScanSession) -> Result<()> {
        let canary = CsrGraph::new();
        // Literal passt zu beiden `DocId`-Breiten (u64 und `docid-128`).
        let canary_doc = DocId::new(0xFFFF_FFFE);
        canary.insert_edge_direct_with_validity(
            EntityId::new(1),
            EntityId::new(2),
            1.0,
            None,
            None,
            Some(canary_doc),
        )?;
        // KA-01: Dieselbe Scan-Routine wie im Ziel-Scan muss das Kanarien-Dokument finden.
        let mut hits = 0u64;
        Self::scan_graph(
            &canary,
            false,
            &BTreeSet::from([canary_doc]),
            self.detect,
            &mut |_| hits = hits.saturating_add(1),
        );
        if hits > 0 {
            let hash = *blake3::hash(b"graph_canary_positive_control").as_bytes();
            session.record_unit(hash, false);
            session.record_control_match();
        }
        Ok(())
    }

    fn scan_residuals(&self, session: &mut ScanSession, scope: &ResolvedScope) -> Result<()> {
        let (broad, target_docs) = extract_scope_docs(scope);
        Self::scan_graph(&self.graph, broad, &target_docs, self.detect, &mut |hash| {
            session.record_unit(hash, true);
        });
        Ok(())
    }

    /// Meldet jede Spur eines Ziel-Dokuments als Rest an `sink`.
    fn scan_graph(
        graph: &CsrGraph,
        broad: bool,
        target_docs: &BTreeSet<DocId>,
        detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool,
        sink: &mut dyn FnMut([u8; 32]),
    ) {
        let matches = |doc: DocId| detect(doc, broad, target_docs);
        let inner = graph.inner_read();

        for (&doc_id, edges) in inner.doc_to_edges.iter() {
            if matches(doc_id) {
                for &(from, to) in edges {
                    let key = format!(
                        "doc_to_edges:{}:{}:{}",
                        doc_id.inner(),
                        from.inner(),
                        to.inner()
                    );
                    sink(*blake3::hash(key.as_bytes()).as_bytes());
                }
            }
        }

        let node_count = inner.offsets.len().saturating_sub(1);
        for f_idx in 0..node_count {
            let start = inner.offsets.get(f_idx).copied().unwrap_or(0);
            let end = inner.offsets.get(f_idx + 1).copied().unwrap_or(0);
            for j in start..end {
                if let Some(doc_id) = inner.source_doc_id_at(j) {
                    if matches(doc_id) {
                        let key = format!("csr_edge:{f_idx}:{j}:{}", doc_id.inner());
                        sink(*blake3::hash(key.as_bytes()).as_bytes());
                    }
                }
            }
        }

        for (from_idx, edges) in inner.pending_edges.iter() {
            for (pos, edge) in edges.iter().enumerate() {
                if let Some(doc_id) = edge.source_doc_id {
                    if matches(doc_id) {
                        let key = format!("pending_edge:{from_idx}:{pos}:{}", doc_id.inner());
                        sink(*blake3::hash(key.as_bytes()).as_bytes());
                    }
                }
            }
        }
    }
}

impl LayerScanner for GraphScanner {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::CsrGraph
    }

    fn scan_units(
        &self,
        session: &mut ScanSession,
        _ctx: &RequestContext,
        scope: &ResolvedScope,
    ) -> Result<()> {
        self.scan_positive_control(session)?;
        self.scan_residuals(session, scope)?;
        Ok(())
    }
}

/// Erasure-Layer für [`CsrGraph`] (`D-34`, `D-150`).
///
/// Garantiegrenze (PLAN §8): Der Graph entfernt nur seine eigene Sicht im RAM und liefert
/// mit [`GraphErasure::erase_ops`] die Löschschlüssel; physisch aus Dateien entfernt allein
/// der Store (`erase`). Sperren (`gated`) setzt der Aufrufer über den `SourceScope` durch
/// (§5.5, `GX-14`); der Graph führt dafür keinen eigenen Zustand.
pub struct GraphErasure {
    graph: Arc<CsrGraph>,
    scanner: GraphScanner,
}

/// Was eine Löschung im Graphen entfernt.
struct ErasePlan {
    /// Kanten mit passender Herkunft.
    edges: Vec<EdgeIdentity>,
    /// Entitäten, die danach keine Kante mehr haben (Namen können personenbezogen sein).
    orphans: Vec<EntityId>,
}

impl ErasePlan {
    fn of(inner: &GraphInner, matches: impl Fn(DocId) -> bool) -> Self {
        let mut edges = Vec::new();
        let mut touched = BTreeSet::new();
        let mut alive = BTreeSet::new();
        let id_at = |idx: usize| inner.reverse_map.get(idx).copied();
        for from_idx in 0..inner.reverse_map.len() {
            for edge in inner.node_edges(from_idx) {
                if edge.source_doc_id.is_some_and(&matches) {
                    if let (Some(from), Some(to)) = (id_at(from_idx), id_at(edge.target)) {
                        edges.push((from, to, edge.source_doc_id));
                    }
                    touched.extend([from_idx, edge.target]);
                } else {
                    alive.extend([from_idx, edge.target]);
                }
            }
        }
        let orphans = touched
            .difference(&alive)
            .filter_map(|&idx| id_at(idx))
            .filter(|id| inner.id_map.get(id).is_some())
            .collect();
        Self { edges, orphans }
    }
}

impl GraphErasure {
    /// Erzeugt eine neue [`GraphErasure`]-Instanz für den gegebenen Graphen.
    pub fn new(graph: Arc<CsrGraph>) -> Self {
        let scanner = GraphScanner::new(Arc::clone(&graph));
        Self { graph, scanner }
    }

    /// Löschoperationen für `scope` auf dem aktuellen Stand: alle Kanten der Ziel-Dokumente
    /// und die Entitäten, die dadurch kantenlos werden. Der Aufrufer schreibt sie in seinen
    /// Commit, **bevor** er [`ErasureLayer::purge`] aufruft; nach dem Purge sind die Kanten
    /// im RAM nicht mehr auffindbar (`I-GRA-9`).
    pub fn erase_ops(&self, scope: &ResolvedScope) -> Vec<GraphKvOp> {
        let (broad, target_docs) = extract_scope_docs(scope);
        let plan = ErasePlan::of(&self.graph.inner_read(), |d| {
            broad || target_docs.contains(&d)
        });
        let entities = plan.orphans.into_iter().map(|id| GraphKvOp::Delete {
            key: entity_key(id),
        });
        plan.edges
            .into_iter()
            .map(delete_edge_op)
            .chain(entities)
            .collect()
    }

    fn layer_error(kind: LayerErrorKind, detail: &'static str) -> LayerError {
        LayerError {
            kind,
            layer: WitnessLayer::CsrGraph,
            detail,
        }
    }

    fn purge_sync(&self, scope: &ResolvedScope) -> (u64, u64) {
        let (broad, target_docs) = extract_scope_docs(scope);
        let matches = |doc: DocId| broad || target_docs.contains(&doc);
        let edge_bytes = std::mem::size_of::<(u32, u32, f32)>() as u64;

        let mut inner = self.graph.inner_write();
        let orphans = ErasePlan::of(&inner, matches).orphans;

        // 1. Herkunftsindex bereinigen.
        let matching_docs: Vec<DocId> = inner
            .doc_to_edges
            .keys()
            .copied()
            .filter(|d| matches(*d))
            .collect();
        if !matching_docs.is_empty() {
            let d2e = Arc::make_mut(&mut inner.doc_to_edges);
            for doc_id in matching_docs {
                d2e.remove(&doc_id);
            }
        }

        // 2. Kanten mit passender Herkunft physisch entfernen (CSR und Pending, `D-150`).
        let removed = inner.retain_edges(|_, e| !e.source_doc_id.is_some_and(matches)) as u64;

        // 3. Kantenlos gewordene Entitäten vergessen (PLAN §8).
        for id in orphans {
            inner.forget_entity(id);
        }
        inner.publish();

        (removed, removed.saturating_mul(edge_bytes))
    }
}

impl ErasureLayer for GraphErasure {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::CsrGraph
    }

    /// Kein eigener Zustand: Gesperrte Dokumente nimmt der Aufrufer aus dem `SourceScope`
    /// (`QueryScope.allowed`, §5.5, `GX-14`).
    fn on_gate<'a>(
        &'a self,
        _scope: &'a ResolvedScope,
    ) -> BoxFuture<'a, std::result::Result<(), LayerError>> {
        Box::pin(async { Ok(()) })
    }

    fn purge<'a>(
        &'a self,
        scope: &'a ResolvedScope,
        cx: &'a PurgeCx<'a>,
    ) -> BoxFuture<'a, std::result::Result<PurgeOutcome, LayerError>> {
        Box::pin(async move {
            if cx.cancel.is_cancelled() {
                return Err(Self::layer_error(LayerErrorKind::Cancelled, "cancelled"));
            }

            let (units_committed, bytes_freed) = self.purge_sync(scope);
            let progress = LayerProgress {
                cursor: None,
                units_done: units_committed,
                bytes_freed,
            };
            let layer = WitnessLayer::CsrGraph;
            cx.progress.record(&layer, &progress).await.map_err(|_| {
                Self::layer_error(LayerErrorKind::Retryable, "progress_record_failed")
            })?;

            Ok(PurgeOutcome {
                progress,
                units_committed,
                bytes_freed,
            })
        })
    }

    fn scanner(&self) -> &dyn LayerScanner {
        &self.scanner
    }
}

fn extract_scope_docs(scope: &ResolvedScope) -> (bool, BTreeSet<DocId>) {
    let broad = scope
        .docs
        .iter()
        .any(|d| !matches!(d, DocScope::Set { .. }));
    let mut docs = BTreeSet::new();
    for doc_scope in &scope.docs {
        if let DocScope::Set { docs: scoped, .. } = doc_scope {
            docs.extend(scoped.iter().copied());
        }
    }
    (broad, docs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use contextra_ports::{
        erasure::{
            Cancel, DocScope, ErasureLayer, IoBudget, IoClass, KeyScope, PressureHint,
            PrivilegedRead, ProgressSink, PurgeCx, ResolvedScope,
        },
        scanner::ScanTechnique,
        SystemClock,
    };
    use contextra_types::{EraseTarget, ErasureError, ErasureId, TargetKind, TenantId, TxId};

    struct NoCancel;
    impl Cancel for NoCancel {
        fn is_cancelled(&self) -> bool {
            false
        }
        fn cancelled(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send>> {
            Box::pin(std::future::pending())
        }
    }

    struct NoBudget;
    impl IoBudget for NoBudget {
        fn acquire<'a>(
            &'a self,
            _class: IoClass,
            _bytes: u64,
        ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
            Box::pin(async { Ok(()) })
        }
        fn pressure(&self) -> PressureHint {
            PressureHint::Normal
        }
    }

    struct NoReader;
    impl PrivilegedRead for NoReader {
        fn get<'a>(
            &'a self,
            _raw_key: &'a [u8],
        ) -> BoxFuture<'a, std::result::Result<Option<contextra_ports::erasure::Bytes>, ErasureError>>
        {
            Box::pin(async { Ok(None) })
        }
        fn scan_prefix<'a>(
            &'a self,
            _prefix: &'a [u8],
            _after: Option<&'a [u8]>,
            _limit: usize,
        ) -> BoxFuture<
            'a,
            std::result::Result<
                Vec<(
                    contextra_ports::erasure::Bytes,
                    contextra_ports::erasure::Bytes,
                )>,
                ErasureError,
            >,
        > {
            Box::pin(async { Ok(Vec::new()) })
        }
    }

    struct NoProgress;
    impl ProgressSink for NoProgress {
        fn record<'a>(
            &'a self,
            _layer: &'a WitnessLayer,
            _p: &'a LayerProgress,
        ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
            Box::pin(async { Ok(()) })
        }
    }

    fn doc_scope(doc: DocId) -> ResolvedScope {
        let tenant = TenantId::SYSTEM;
        let target = EraseTarget::Document {
            tenant,
            collection: "default".to_string(),
            key: doc.inner().to_string(),
        };
        ResolvedScope::new(
            ErasureId([0x42; 16]),
            TargetKind::Document,
            &target,
            KeyScope::default(),
            vec![DocScope::Set {
                tenant,
                collection: "default".to_string(),
                docs: BTreeSet::from([doc]),
            }],
            0,
        )
    }

    /// KA-01: Ein blinder Graph-Scanner (Prädikat schlägt nie an) darf keinen Nachweis erzeugen.
    #[test]
    fn blind_graph_scanner_never_mints_witness() {
        let graph = Arc::new(CsrGraph::new());
        let scope = doc_scope(DocId::new(42));
        let clock = SystemClock::new();
        let ctx = RequestContext::new(TenantId::SYSTEM, TxId::new(2));
        let seeing = GraphScanner::new(Arc::clone(&graph));
        assert!(seeing
            .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
            .is_ok());
        let blind = GraphScanner::new(graph).with_detector(|_, _, _| false);
        assert!(
            blind
                .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
                .is_err(),
            "blinder Graph-Scanner darf keinen Nachweis liefern"
        );
    }

    #[test]
    fn graph_erasure_removes_edges_and_passes_scanner() {
        crate::test_doubles::block_on(graph_erasure_removes_edges_and_passes_scanner_body())
    }

    async fn graph_erasure_removes_edges_and_passes_scanner_body() {
        let graph = Arc::new(CsrGraph::new());
        let doc1 = DocId::new(42);
        let doc2 = DocId::new(99);
        let e1 = EntityId::new(1);
        let e2 = EntityId::new(2);
        let e3 = EntityId::new(3);

        graph
            .add_entity(contextra_types::Entity::new(e1, "A", "T"))
            .expect("e1");
        graph
            .add_entity(contextra_types::Entity::new(e2, "B", "T"))
            .expect("e2");
        graph
            .add_entity(contextra_types::Entity::new(e3, "C", "T"))
            .expect("e3");

        let mut edge1 = contextra_types::Edge::new(e1, e2, "rel");
        edge1.source_doc_id = Some(doc1);
        graph.add_edge(edge1).expect("edge1");

        let mut edge2 = contextra_types::Edge::new(e2, e3, "rel");
        edge2.source_doc_id = Some(doc2);
        graph.add_edge(edge2).expect("edge2");
        graph.compact();

        let layer = GraphErasure::new(Arc::clone(&graph));
        let scope = doc_scope(doc1);
        let clock = SystemClock::new();
        let ctx = RequestContext::new(TenantId::SYSTEM, TxId::new(2));

        let before = layer
            .scanner()
            .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
            .expect("scan before");
        assert!(before.scanned() > 0);
        assert!(before.remaining() > 0);

        layer.on_gate(&scope).await.expect("on_gate");

        let cancel = NoCancel;
        let budget = NoBudget;
        let reader = NoReader;
        let progress = NoProgress;
        let cx = PurgeCx {
            erasure_id: scope.id,
            clock: &clock,
            cancel: &cancel,
            budget: &budget,
            reader: &reader,
            progress: &progress,
            cursor: None,
            max_units: 128,
        };
        let outcome = layer.purge(&scope, &cx).await.expect("purge");
        assert!(outcome.units_committed >= 1);
        assert!(outcome.bytes_freed > 0);

        let after = layer
            .scanner()
            .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
            .expect("scan after");
        assert!(after.scanned() > 0);
        assert_eq!(after.remaining(), 0);
        assert!(graph.edges_for_doc(doc1).is_empty());
        assert_eq!(graph.edges_for_doc(doc2).len(), 1);
        // D-150: physisch entfernt, nicht nur ausgeblendet.
        assert_eq!(
            graph.edge_count(),
            1,
            "nur die Kante von doc2 bleibt physisch"
        );
        assert!(graph.neighbors(e1).is_empty());
        assert_eq!(graph.neighbors(e2), vec![e3]);
    }

    /// `I-GRA-9`: Nach `erase_ops` → Commit → `purge` liefert ein Neuladen keine Kante des
    /// Dokuments, und eine dadurch kantenlose Entität ist weder im RAM noch auf der Platte.
    #[test]
    fn purge_then_reload_has_no_edges() {
        crate::test_doubles::block_on(purge_then_reload_has_no_edges_body())
    }

    async fn purge_then_reload_has_no_edges_body() {
        use crate::test_doubles::InMemoryStorageEngine;
        use contextra_ports::StorageEngine;

        let storage = InMemoryStorageEngine::new();
        let graph = Arc::new(CsrGraph::new());
        let (doc1, doc2) = (DocId::new(42), DocId::new(99));
        let [e1, e2, e3] = [1, 2, 3].map(EntityId::new);
        let mut batch = crate::GraphBatch::new();
        for id in [e1, e2, e3] {
            batch.upsert_entity(contextra_types::Entity::new(id, "X", "T"));
        }
        for (from, to, doc) in [(e1, e2, doc1), (e2, e3, doc2)] {
            let mut edge = contextra_types::Edge::new(from, to, "rel");
            edge.source_doc_id = Some(doc);
            batch.add_edge(edge);
        }
        storage
            .commit_batch(&graph, TxId::new(1), batch)
            .await
            .expect("commit_batch");

        let layer = GraphErasure::new(Arc::clone(&graph));
        let scope = doc_scope(doc1);
        let tx = TxId::new(2);
        for op in layer.erase_ops(&scope) {
            match op {
                GraphKvOp::Delete { key } => storage.delete(tx, &key).await.expect("delete"),
                GraphKvOp::Put { .. } => panic!("Löschung darf nichts schreiben"),
            }
        }
        storage.commit(tx).await.expect("commit");

        let clock = SystemClock::new();
        let (cancel, budget, reader, progress) = (NoCancel, NoBudget, NoReader, NoProgress);
        let cx = PurgeCx {
            erasure_id: scope.id,
            clock: &clock,
            cancel: &cancel,
            budget: &budget,
            reader: &reader,
            progress: &progress,
            cursor: None,
            max_units: 128,
        };
        layer.purge(&scope, &cx).await.expect("purge");

        let loaded = CsrGraph::load_from_storage(&storage).await.expect("reload");
        for g in [graph.as_ref(), &loaded] {
            assert!(g.edges_for_doc(doc1).is_empty());
            assert_eq!(g.edges_for_doc(doc2).len(), 1);
            assert_eq!(g.edge_count(), 1);
            assert!(
                !g.entity_exists(e1),
                "kantenlose Entität bleibt nicht zurück"
            );
            assert!(g.entity_exists(e2) && g.entity_exists(e3));
        }
    }
}
