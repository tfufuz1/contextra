//! # In-Memory-Graphindex für Tests (`in_memory_graph`)
//!
//! Dieses Modul stellt mit [`InMemoryGraphIndex`] eine deterministische
//! Referenzimplementierung des [`contextra_ports::GraphIndex`]-Ports bereit.
//!
//! ## Ring & Architektur-Einordnung
//! - **Ring:** Werkzeug / Tooling
//! - **Port:** Implementiert [`contextra_ports::GraphIndex`].
//! - **Graphmodell:** Gerichteter Graph aus Entitäten ([`contextra_types::Entity`], [`contextra_types::EntityId`])
//!   und gewichteten Kanten ([`contextra_types::Edge`]).
//! - **Traversierung:** Breitensuche (BFS) mit exponentiellem Dämpfungsfaktor (`* 0.8 * edge.weight`).
//! - **Transaktionales Staging:** Isolierung unbestätigter Graph-Operationen über `TxId`.

use contextra_ports::{AllSources, GraphIndex, GraphIndexStats, SourceScope};
use contextra_types::{Edge, Entity, EntityId, PprConfig, Result, TxId};
use parking_lot::RwLock;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

// ANCHOR[contextra-testkit:STAGED-GRAPH-OP-ENUM-001]
/// Unbestätigte Graph-Operation innerhalb einer Transaktion.
#[derive(Debug, Clone)]
enum StagedGraphOp {
    /// Hinzufügen oder Aktualisieren einer Entität (Knoten).
    AddEntity(Entity),
    /// Hinzufügen einer gerichteten Kante.
    AddEdge(Edge),
    /// Entfernen einer Kante zwischen zwei Entitäten.
    RemoveEdge { from: EntityId, to: EntityId },
}

/// Knotenbestand: Entitäts-ID -> Entität.
type EntityMap = BTreeMap<EntityId, Entity>;
/// Kantenbestand: (Von, Nach) -> Kante.
type EdgeMap = BTreeMap<(EntityId, EntityId), Edge>;
/// Staging-Puffer: Transaktions-ID -> Liste von Graph-Operationen.
type StagedGraphTxMap = BTreeMap<TxId, Vec<StagedGraphOp>>;

// ANCHOR[contextra-testkit:IN-MEM-GRAPH-STRUCT-001]
/// Thread-sichere In-Memory-Referenzimplementierung von [`GraphIndex`] für Tests.
///
/// **Zweck:** Ermöglicht Wissensgraph- und Beziehungstests ohne externe Graphdatenbanken.
///
/// **Datenhaltung:**
/// Speichert Knoten in einer `BTreeMap<EntityId, Entity>` und gerichtete Kanten
/// in einer `BTreeMap<(EntityId, EntityId), Edge>`, geschützt über `parking_lot::RwLock`.
#[derive(Debug, Clone)]
pub struct InMemoryGraphIndex {
    entities: Arc<RwLock<EntityMap>>,
    edges: Arc<RwLock<EdgeMap>>,
    staged: Arc<RwLock<StagedGraphTxMap>>,
    last_tx: Arc<RwLock<TxId>>,
}

impl Default for InMemoryGraphIndex {
    fn default() -> Self {
        Self {
            entities: Arc::new(RwLock::new(BTreeMap::new())),
            edges: Arc::new(RwLock::new(BTreeMap::new())),
            staged: Arc::new(RwLock::new(BTreeMap::new())),
            last_tx: Arc::new(RwLock::new(TxId::new(0))),
        }
    }
}

impl InMemoryGraphIndex {
    // ANCHOR[contextra-testkit:IN-MEM-GRAPH-NEW-001]
    /// Erstellt einen neuen, leeren `InMemoryGraphIndex`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Baut einen bestätigten Graphen aus Entitäten und Kanten (Transaktion 1).
    pub fn from_parts(entities: &[Entity], edges: &[Edge]) -> Self {
        let graph = Self::new();
        let tx = TxId::new(1);
        for e in entities {
            graph.add_entity(tx, e.clone());
        }
        for e in edges {
            graph.add_edge(tx, e.clone());
        }
        graph.commit(tx);
        graph
    }

    /// Merkt das Hinzufügen einer Entität für die Transaktion `tx` vor.
    pub fn add_entity(&self, tx: TxId, entity: Entity) {
        self.stage(tx, StagedGraphOp::AddEntity(entity));
    }

    /// Merkt das Hinzufügen einer gerichteten Kante für die Transaktion `tx` vor.
    pub fn add_edge(&self, tx: TxId, edge: Edge) {
        self.stage(tx, StagedGraphOp::AddEdge(edge));
    }

    /// Merkt das Entfernen einer Kante für die Transaktion `tx` vor.
    pub fn remove_edge(&self, tx: TxId, from: EntityId, to: EntityId) {
        self.stage(tx, StagedGraphOp::RemoveEdge { from, to });
    }

    fn stage(&self, tx: TxId, op: StagedGraphOp) {
        self.staged.write().entry(tx).or_default().push(op);
    }

    /// Wendet die vorgemerkten Operationen von `tx` deterministisch an.
    pub fn commit(&self, tx: TxId) {
        let Some(ops) = self.staged.write().remove(&tx) else {
            return;
        };
        let mut entities = self.entities.write();
        let mut edges = self.edges.write();
        for op in ops {
            match op {
                StagedGraphOp::AddEntity(e) => {
                    entities.insert(e.id, e);
                }
                StagedGraphOp::AddEdge(e) => {
                    edges.insert((e.from, e.to), e);
                }
                StagedGraphOp::RemoveEdge { from, to } => {
                    edges.remove(&(from, to));
                }
            }
        }
        *self.last_tx.write() = tx;
    }

    /// Verwirft die vorgemerkten Operationen von `tx`.
    pub fn rollback(&self, tx: TxId) {
        self.staged.write().remove(&tx);
    }

    /// Letzte bestätigte Transaktion.
    pub fn last_tx_id(&self) -> TxId {
        *self.last_tx.read()
    }

    /// Anzahl bestätigter Entitäten.
    pub fn len(&self) -> usize {
        self.entities.read().len()
    }

    /// `true`, wenn keine Entität bestätigt ist.
    pub fn is_empty(&self) -> bool {
        self.entities.read().is_empty()
    }

    // ANCHOR[contextra-testkit:IN-MEM-GRAPH-NEIGHBORS-001]
    /// Alle ausgehenden Nachbarn eines Knotens, aufsteigend sortiert.
    pub fn neighbors(&self, start_node: EntityId) -> Vec<EntityId> {
        let edges = self.edges.read();
        let result: BTreeSet<EntityId> = edges
            .keys()
            .filter(|(from, _)| *from == start_node)
            .map(|(_, to)| *to)
            .collect();
        result.into_iter().collect()
    }

    // ANCHOR[contextra-testkit:IN-MEM-GRAPH-TRAVERSE-001]
    /// Gewichtete Breitensuche ab `start_node` über höchstens `max_hops` Kanten.
    ///
    /// Folgescore `score * 0.8 * edge.weight`; je Knoten zählt das Maximum; Ergebnis
    /// absteigend nach Score.
    pub fn traverse(&self, start_node: EntityId, max_hops: usize) -> Vec<(EntityId, f32)> {
        self.traverse_scoped(start_node, max_hops, &AllSources)
    }

    /// Wie [`Self::traverse`], aber nur über Kanten, deren Herkunft `scope` erlaubt (`D-150`).
    fn traverse_scoped(
        &self,
        start_node: EntityId,
        max_hops: usize,
        scope: &dyn SourceScope,
    ) -> Vec<(EntityId, f32)> {
        let edges = self.edges.read();
        let mut visited: BTreeMap<EntityId, f32> = BTreeMap::new();
        let mut frontier = vec![(start_node, 1.0f32)];
        for _hop in 0..max_hops {
            let mut next = Vec::new();
            for (curr, score) in frontier {
                for ((from, to), edge) in edges.iter() {
                    if *from != curr || !scope.allows(edge.source_doc_id) {
                        continue;
                    }
                    let next_score = score * 0.8 * edge.weight;
                    if visited.get(to).is_none_or(|old| *old < next_score) {
                        visited.insert(*to, next_score);
                        next.push((*to, next_score));
                    }
                }
            }
            if next.is_empty() {
                break;
            }
            frontier = next;
        }
        let mut results: Vec<(EntityId, f32)> = visited.into_iter().collect();
        results.sort_by(|a, b| b.1.total_cmp(&a.1));
        results
    }

    /// Personalized PageRank per Power-Iteration über die bestätigten Kanten.
    ///
    /// Referenz für Tests, nicht für Leistung: Kantengewichte werden je Quelle normiert,
    /// Masse aus Knoten ohne Ausgangskante fließt an die Seeds zurück.
    fn page_rank(
        &self,
        seeds: &[EntityId],
        config: &PprConfig,
        scope: &dyn SourceScope,
    ) -> Vec<(EntityId, f32)> {
        let guard = self.edges.read();
        let edges: BTreeMap<(EntityId, EntityId), &Edge> = guard
            .iter()
            .filter(|(_, e)| scope.allows(e.source_doc_id))
            .map(|(k, e)| (*k, e))
            .collect();
        let mut knoten: BTreeSet<EntityId> = seeds.iter().copied().collect();
        for (from, to) in edges.keys() {
            knoten.insert(*from);
            knoten.insert(*to);
        }
        if seeds.is_empty() {
            return Vec::new();
        }
        let seed_mass = 1.0 / seeds.len() as f32;
        let mut out_sum: BTreeMap<EntityId, f32> = BTreeMap::new();
        for ((from, _), e) in edges.iter() {
            *out_sum.entry(*from).or_default() += e.weight;
        }
        let d = config.damping_factor;
        let mut rank: BTreeMap<EntityId, f32> = seeds.iter().map(|s| (*s, seed_mass)).collect();
        for _ in 0..config.max_iterations {
            let mut next: BTreeMap<EntityId, f32> = BTreeMap::new();
            let mut dangling = 0.0f32;
            for (id, r) in &rank {
                match out_sum.get(id) {
                    Some(sum) if *sum > 0.0 => {
                        for ((_, to), e) in edges.iter().filter(|((from, _), _)| from == id) {
                            *next.entry(*to).or_default() += d * r * e.weight / sum;
                        }
                    }
                    _ => dangling += d * r,
                }
            }
            for s in seeds {
                *next.entry(*s).or_default() += (1.0 - d + dangling) * seed_mass;
            }
            let delta: f32 = knoten
                .iter()
                .map(|k| {
                    (next.get(k).copied().unwrap_or(0.0) - rank.get(k).copied().unwrap_or(0.0))
                        .abs()
                })
                .sum();
            rank = next;
            if delta < config.convergence_epsilon {
                break;
            }
        }
        let mut results: Vec<(EntityId, f32)> =
            rank.into_iter().filter(|(_, r)| *r > 0.0).collect();
        results.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        results
    }
}

// ANCHOR[contextra-testkit:IN-MEM-GRAPH-TRAIT-IMPL-001]
/// Lesender Port; Sichtbarkeit nur über den Herkunfts-Scope (`D-150`).
impl GraphIndex for InMemoryGraphIndex {
    fn traverse_at(
        &self,
        start_node: EntityId,
        max_hops: usize,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        Ok(self.traverse_scoped(start_node, max_hops, scope))
    }

    fn personalized_page_rank_at(
        &self,
        seed_nodes: &[EntityId],
        config: &PprConfig,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        Ok(self.page_rank(seed_nodes, config, scope))
    }

    fn stats(&self) -> Result<GraphIndexStats> {
        let num_entities = self.entities.read().len();
        let num_edges = self.edges.read().len();
        Ok(GraphIndexStats {
            num_entities,
            num_edges,
            memory_usage_bytes: (num_entities + num_edges) * 64,
        })
    }
}
