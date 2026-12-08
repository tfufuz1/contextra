//! Schlanke, deterministische Erasure-Schicht für den CSR-Graphen (`D-34` Rev. 6, `E-34`).

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use contextra_ports::{
    erasure::{DocScope, ErasureLayer, PurgeCx, PurgeOutcome, ResolvedScope},
    scanner::{LayerScanner, ScanSession, WitnessLayer},
    BoxFuture, LayerError,
};
use contextra_types::{DocId, EntityId, LayerErrorKind, LayerProgress, RequestContext, Result};
use parking_lot::RwLock;

use crate::csr::CsrGraph;
use crate::hyperedge::HyperEdgeId;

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
        {
            let mut inner = canary.inner_write();
            let idx_a = inner.get_or_create_index(EntityId::new(1));
            let idx_b = inner.get_or_create_index(EntityId::new(2));
            Arc::make_mut(&mut inner.doc_to_edges)
                .entry(canary_doc)
                .or_default()
                .insert((EntityId::new(1), EntityId::new(2)));
            inner.pending_edges.push_edge(
                idx_a,
                crate::csr::types::EdgePayload {
                    target: idx_b,
                    weight: 1.0,
                    tx_valid_from: None,
                    tx_valid_to: None,
                    business_valid_from: None,
                    business_valid_to: None,
                    source_doc_id: Some(canary_doc),
                },
            );
            inner.pending_edge_count += 1;
            inner.is_dirty = true;
        }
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

        for ((tx_id, from_ent), edges) in inner.staged_edges.iter() {
            for (pos, edge) in edges.iter().enumerate() {
                if let Some(doc_id) = edge.source_doc_id {
                    if matches(doc_id) {
                        let key = format!(
                            "staged_edge:{}:{}:{pos}:{}",
                            tx_id.inner(),
                            from_ent.inner(),
                            doc_id.inner()
                        );
                        sink(*blake3::hash(key.as_bytes()).as_bytes());
                    }
                }
            }
        }

        for (&he_id, he) in inner.hyperedges.iter() {
            if let Some(doc_id) = he.source_doc_id {
                if matches(doc_id) {
                    let key = format!("hyperedge:{}:{}", he_id.inner(), doc_id.inner());
                    sink(*blake3::hash(key.as_bytes()).as_bytes());
                }
            }
        }

        for (&doc_id, he_ids) in inner.doc_to_hyperedges.iter() {
            if matches(doc_id) && !he_ids.is_empty() {
                let key = format!("doc_to_hyperedges:{}:{}", doc_id.inner(), he_ids.len());
                sink(*blake3::hash(key.as_bytes()).as_bytes());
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

/// Erasure-Layer-Implementierung für [`CsrGraph`] (`tombstone` + `compact` + Hyperedge-Purge).
pub struct GraphErasure {
    graph: Arc<CsrGraph>,
    scanner: GraphScanner,
    gated_docs: Arc<RwLock<BTreeSet<DocId>>>,
    gated_all: Arc<AtomicBool>,
}

impl GraphErasure {
    /// Erzeugt eine neue [`GraphErasure`]-Instanz für den gegebenen Graphen.
    pub fn new(graph: Arc<CsrGraph>) -> Self {
        let scanner = GraphScanner::new(Arc::clone(&graph));
        Self {
            graph,
            scanner,
            gated_docs: Arc::new(RwLock::new(BTreeSet::new())),
            gated_all: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Prüft, ob ein Dokument aktuell über G1 im RAM als gelöscht markiert ist.
    #[cfg(test)]
    pub(crate) fn is_doc_gated(&self, doc_id: DocId) -> bool {
        self.gated_all.load(Ordering::Acquire) || self.gated_docs.read().contains(&doc_id)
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

        let mut units_committed = 0u64;
        let mut bytes_freed = 0u64;

        {
            let mut inner = self.graph.inner_write();

            // 1. doc_to_edges bereinigen & zugehörige Kanten für CSR-Tombstoning vormerken
            let matching_docs: Vec<DocId> = inner
                .doc_to_edges
                .keys()
                .copied()
                .filter(|d| matches(*d))
                .collect();
            let mut tombstoned_pairs: Vec<(EntityId, EntityId)> = Vec::new();
            if !matching_docs.is_empty() {
                let d2e = Arc::make_mut(&mut inner.doc_to_edges);
                for doc_id in matching_docs {
                    if let Some(pairs) = d2e.remove(&doc_id) {
                        tombstoned_pairs.extend(pairs);
                    }
                }
            }
            for (from, to) in tombstoned_pairs {
                if let (Some(&f_idx), Some(&t_idx)) =
                    (inner.id_map.get(&from), inner.id_map.get(&to))
                {
                    if Arc::make_mut(&mut inner.tombstoned_edges).insert((f_idx, t_idx)) {
                        units_committed = units_committed.saturating_add(1);
                        bytes_freed = bytes_freed.saturating_add(edge_bytes);
                        inner.is_dirty = true;
                    }
                }
            }

            // 2. Direkte CSR-Kanten mit passender source_doc_id tombstonen
            let mut csr_tombstones = Vec::new();
            let node_count = inner.offsets.len().saturating_sub(1);
            for f_idx in 0..node_count {
                let start = inner.offsets.get(f_idx).copied().unwrap_or(0);
                let end = inner.offsets.get(f_idx + 1).copied().unwrap_or(0);
                for j in start..end {
                    if let Some(doc_id) = inner.source_doc_id_at(j) {
                        if matches(doc_id) {
                            if let Some(&t_idx) = inner.targets.get(j) {
                                csr_tombstones.push((f_idx, t_idx));
                            }
                        }
                    }
                }
            }
            if !csr_tombstones.is_empty() {
                let mut inserted = 0u64;
                {
                    let tombstones = Arc::make_mut(&mut inner.tombstoned_edges);
                    for pair in csr_tombstones {
                        if tombstones.insert(pair) {
                            inserted = inserted.saturating_add(1);
                        }
                    }
                }
                if inserted > 0 {
                    units_committed = units_committed.saturating_add(inserted);
                    bytes_freed = bytes_freed.saturating_add(inserted.saturating_mul(edge_bytes));
                    inner.is_dirty = true;
                }
            }

            // 3. Unkompaktierte pending_edges bereinigen
            let pending_nodes: Vec<usize> = inner
                .pending_edges
                .iter()
                .filter_map(|(from_idx, edges)| {
                    if edges.iter().any(|e| e.source_doc_id.is_some_and(matches)) {
                        Some(from_idx)
                    } else {
                        None
                    }
                })
                .collect();
            for from_idx in pending_nodes {
                if let Some(edges) = inner.pending_edges.get_mut_list(from_idx) {
                    let before = edges.len();
                    edges.retain(|e| !e.source_doc_id.is_some_and(matches));
                    let removed_edges = before.saturating_sub(edges.len());
                    let removed = removed_edges as u64;
                    if removed > 0 {
                        units_committed = units_committed.saturating_add(removed);
                        bytes_freed =
                            bytes_freed.saturating_add(removed.saturating_mul(edge_bytes));
                        inner.pending_edge_count =
                            inner.pending_edge_count.saturating_sub(removed_edges);
                        inner.is_dirty = true;
                    }
                }
            }

            // 4. Gestagede edges bereinigen
            let staged_keys: Vec<(contextra_types::TxId, EntityId)> = inner
                .staged_edges
                .iter()
                .filter_map(|(&k, edges)| {
                    if edges.iter().any(|e| e.source_doc_id.is_some_and(matches)) {
                        Some(k)
                    } else {
                        None
                    }
                })
                .collect();
            if !staged_keys.is_empty() {
                let staged = Arc::make_mut(&mut inner.staged_edges);
                for key in staged_keys {
                    if let Some(edges) = staged.get_mut(&key) {
                        let before = edges.len();
                        edges.retain(|e| !e.source_doc_id.is_some_and(matches));
                        let removed = before.saturating_sub(edges.len()) as u64;
                        if removed > 0 {
                            units_committed = units_committed.saturating_add(removed);
                            bytes_freed =
                                bytes_freed.saturating_add(removed.saturating_mul(edge_bytes));
                        }
                        if edges.is_empty() {
                            staged.remove(&key);
                        }
                    }
                }
            }

            // 5. Hyperkanten & Index-Einträge bereinigen
            let mut matching_hyperedges: BTreeSet<HyperEdgeId> = BTreeSet::new();
            for (&he_id, he) in inner.hyperedges.iter() {
                if he.source_doc_id.is_some_and(matches) {
                    matching_hyperedges.insert(he_id);
                }
            }
            for (&doc_id, he_ids) in inner.doc_to_hyperedges.iter() {
                if matches(doc_id) {
                    matching_hyperedges.extend(he_ids.iter().copied());
                }
            }
            for he_id in matching_hyperedges {
                let removed = inner.hyperedges.remove(&he_id);
                if let Some(he) = removed {
                    units_committed = units_committed.saturating_add(1);
                    let approx = (he.participants.len().saturating_add(1) * 32) as u64;
                    bytes_freed = bytes_freed.saturating_add(approx);
                    inner.unindex_hyperedge(&he);
                }
            }

            let d2h_docs: Vec<DocId> = inner
                .doc_to_hyperedges
                .keys()
                .copied()
                .filter(|d| matches(*d))
                .collect();
            for doc_id in d2h_docs {
                inner.doc_to_hyperedges.remove_key(&doc_id);
            }

            // 6. Kompaktierung entfernt physisch getombstonete Kanten aus den CSR-Arrays
            inner.compact();
        }

        if broad {
            self.gated_all.store(false, Ordering::Release);
            self.gated_docs.write().clear();
        } else if !target_docs.is_empty() {
            let mut gated = self.gated_docs.write();
            for doc in &target_docs {
                gated.remove(doc);
            }
        }

        (units_committed, bytes_freed)
    }
}

impl ErasureLayer for GraphErasure {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::CsrGraph
    }

    fn on_gate<'a>(
        &'a self,
        scope: &'a ResolvedScope,
    ) -> BoxFuture<'a, std::result::Result<(), LayerError>> {
        Box::pin(async move {
            let (broad, target_docs) = extract_scope_docs(scope);
            if broad {
                self.gated_all.store(true, Ordering::Release);
            }
            if !target_docs.is_empty() {
                self.gated_docs.write().extend(target_docs);
            }
            Ok(())
        })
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
        GraphIndex, SystemClock,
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

    #[tokio::test]
    async fn graph_erasure_removes_edges_hyperedges_and_passes_scanner() {
        let graph = Arc::new(CsrGraph::new());
        let tx = TxId::new(1);
        let doc1 = DocId::new(42);
        let doc2 = DocId::new(99);
        let e1 = EntityId::new(1);
        let e2 = EntityId::new(2);
        let e3 = EntityId::new(3);

        graph
            .add_entity(tx, contextra_types::Entity::new(e1, "A", "T"))
            .await
            .expect("e1");
        graph
            .add_entity(tx, contextra_types::Entity::new(e2, "B", "T"))
            .await
            .expect("e2");
        graph
            .add_entity(tx, contextra_types::Entity::new(e3, "C", "T"))
            .await
            .expect("e3");

        let mut edge1 = contextra_types::Edge::new(e1, e2, "rel");
        edge1.source_doc_id = Some(doc1);
        <CsrGraph as GraphIndex>::add_edge(&graph, tx, edge1)
            .await
            .expect("edge1");

        let mut edge2 = contextra_types::Edge::new(e2, e3, "rel");
        edge2.source_doc_id = Some(doc2);
        <CsrGraph as GraphIndex>::add_edge(&graph, tx, edge2)
            .await
            .expect("edge2");
        graph.commit(tx).await.expect("commit");
        graph.compact();

        let role = crate::hyperedge::RoleId::new(1);
        graph.insert_hyperedge_direct(
            crate::hyperedge::HyperEdge::new(
                HyperEdgeId::new(7),
                crate::csr::types::EdgeType::Default,
                vec![
                    crate::hyperedge::RoleBinding::new(role, e1),
                    crate::hyperedge::RoleBinding::new(role, e2),
                ],
                1.0,
            )
            .with_source_doc_id(Some(doc1)),
        );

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
        assert!(layer.is_doc_gated(doc1));
        assert!(!layer.is_doc_gated(doc2));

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
        assert!(outcome.units_committed >= 2);
        assert!(outcome.bytes_freed > 0);
        assert!(!layer.is_doc_gated(doc1));

        let after = layer
            .scanner()
            .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
            .expect("scan after");
        assert!(after.scanned() > 0);
        assert_eq!(after.remaining(), 0);
        assert!(graph.edges_for_doc(doc1).is_empty());
        assert_eq!(graph.edges_for_doc(doc2).len(), 1);
    }
}
