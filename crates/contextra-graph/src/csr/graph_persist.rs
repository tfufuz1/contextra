// ANCHOR[contextra-graph:SRC-CSR-GRAPH-PERSIST-001]
//! Schlüsselraum des Graphen: Kodieren von Batches und Laden beim Start.
//!
//! # Ring-0 Reinheit (R-03)
//! Der Graph schreibt nie selbst (§5.2, `GX-11`): [`GraphBatch::encode`] liefert die
//! Operationen, der Aufrufer schreibt sie in seinen Commit. Nur das Laden liest über den
//! `StorageEngine`-Trait aus `contextra-ports`.

use std::collections::BTreeSet;

use contextra_ports::StorageEngine;
use contextra_types::{ContextraError, DocId, EntityId, Result, SegmentCorruptDetail};

use crate::codec::{self, CodecError};

use super::graph_index::mutations::{GraphBatch, GraphOp};
use super::graph_write::CsrGraph;
use super::types::{PersistedEdgePayload, GRAPH_EDGE_PREFIX, GRAPH_ENTITY_PREFIX};

/// Identität einer Kante: `(from, to, source)` (§5.3, `GX-12`).
pub(crate) type EdgeIdentity = (EntityId, EntityId, Option<DocId>);

/// Schlüssel `__graph:edge:{from}:{to}:{source|-}`; IDs dezimal.
pub(crate) fn edge_key((from, to, source): EdgeIdentity) -> Vec<u8> {
    let source = source.map_or_else(|| "-".to_owned(), |d| d.inner().to_string());
    let mut key = GRAPH_EDGE_PREFIX.to_vec();
    key.extend_from_slice(format!("{}:{}:{source}", from.inner(), to.inner()).as_bytes());
    key
}

/// Zerlegt einen Kantenschlüssel streng; Altschlüssel mit zwei Segmenten sind ungültig.
/// Der Fehler nennt den Grund für den `SegmentCorrupt`-Bericht.
fn parse_edge_key(raw_key: &[u8]) -> std::result::Result<EdgeIdentity, Box<str>> {
    let bad = |what: &str| -> Box<str> { format!("ungültiger Kanten-Key: {what}").into() };
    let payload = raw_key
        .get(GRAPH_EDGE_PREFIX.len()..)
        .ok_or_else(|| bad("zu kurz"))?;
    let payload = std::str::from_utf8(payload).map_err(|_| bad("kein UTF-8"))?;
    let mut parts = payload.split(':');
    let mut id = |name: &str| -> std::result::Result<u64, Box<str>> {
        parts
            .next()
            .ok_or_else(|| bad(name))?
            .parse()
            .map_err(|_| bad(name))
    };
    let from = EntityId::new(id("from")?);
    let to = EntityId::new(id("to")?);
    let source = match parts.next() {
        Some("-") => None,
        Some(raw) => Some(DocId::new(raw.parse().map_err(|_| bad("source"))?)),
        None => return Err(bad("source fehlt (Altformat)")),
    };
    if parts.next().is_some() {
        return Err(bad("zu viele Segmente"));
    }
    Ok((from, to, source))
}

/// Eine Schreiboperation auf den Schlüsselraum des Graphen. Der Aufrufer schreibt sie in
/// seinen Commit (ab `G7` der `CommitApplier`); erst danach wird der Batch angewendet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphKvOp {
    /// Schlüssel anlegen oder überschreiben.
    Put {
        /// Vollständiger Schlüssel inkl. `__graph:`-Präfix.
        key: Vec<u8>,
        /// Kodierter Wert (`CGE3` oder `CGP3`).
        value: Vec<u8>,
    },
    /// Schlüssel löschen.
    Delete {
        /// Vollständiger Schlüssel inkl. `__graph:`-Präfix.
        key: Vec<u8>,
    },
}

pub(crate) fn entity_key(id: EntityId) -> Vec<u8> {
    [GRAPH_ENTITY_PREFIX, id.as_bytes().as_slice()].concat()
}

/// Löschoperation für eine Kante.
pub(crate) fn delete_edge_op(identity: EdgeIdentity) -> GraphKvOp {
    GraphKvOp::Delete {
        key: edge_key(identity),
    }
}

impl GraphBatch {
    /// Prüft den Batch und liefert die Schreiboperationen. Ändert den Graphen nicht.
    ///
    /// Reihenfolge beim Aufrufer (§5.2, `GX-11`): `encode` → Commit dauerhaft →
    /// [`CsrGraph::apply`]. Scheitert der Commit, bleibt der Graph unverändert. `view` muss
    /// der Stand sein, auf den der Batch danach angewendet wird (ein Schreiber).
    ///
    /// # Errors
    /// `InvalidInput` bei ungültiger Kante oder Entität; Kodierfehler.
    pub fn encode(&self, view: &CsrGraph) -> Result<Vec<GraphKvOp>> {
        self.validate()?;
        let mut ops = Vec::with_capacity(self.ops.len());
        for (pos, op) in self.ops.iter().enumerate() {
            let earlier = self.ops.get(..pos).unwrap_or_default();
            match op {
                GraphOp::UpsertEntity(entity) => ops.push(GraphKvOp::Put {
                    key: entity_key(entity.id),
                    value: codec::encode_entity(entity)?,
                }),
                GraphOp::AddEdge(edge) => ops.push(GraphKvOp::Put {
                    key: edge_key((edge.from, edge.to, edge.source_doc_id)),
                    value: codec::encode_edge_payload(&PersistedEdgePayload {
                        weight: edge.weight,
                        business_valid_from: edge.business_valid_from,
                        business_valid_to: edge.business_valid_to,
                        source_doc_id: edge.source_doc_id,
                    }),
                }),
                GraphOp::RemoveEdge(from, to) => {
                    let hit = |f: EntityId, t: EntityId| f == *from && t == *to;
                    ops.extend(
                        view.edge_identities(hit, earlier)
                            .into_iter()
                            .map(delete_edge_op),
                    );
                }
                GraphOp::RemoveEntity(entity) => {
                    ops.push(GraphKvOp::Delete {
                        key: entity_key(*entity),
                    });
                    let hit = |f: EntityId, t: EntityId| f == *entity || t == *entity;
                    ops.extend(
                        view.edge_identities(hit, earlier)
                            .into_iter()
                            .map(delete_edge_op),
                    );
                }
            }
        }
        Ok(ops)
    }
}

impl CsrGraph {
    /// Identitäten aller Kanten mit `hit(from, to)`: im veröffentlichten Stand und in `earlier`,
    /// sortiert für deterministische Schreibfolgen. Doppelte Löschungen sind harmlos.
    fn edge_identities(
        &self,
        hit: impl Fn(EntityId, EntityId) -> bool,
        earlier: &[GraphOp],
    ) -> BTreeSet<EdgeIdentity> {
        let inner = self.inner_read();
        let mut edges = BTreeSet::new();
        for (i, &from) in inner.reverse_map.iter().enumerate() {
            for edge in inner.node_edges(i) {
                if let Some(&to) = inner.reverse_map.get(edge.target) {
                    if hit(from, to) {
                        edges.insert((from, to, edge.source_doc_id));
                    }
                }
            }
        }
        for op in earlier {
            if let GraphOp::AddEdge(edge) = op {
                if hit(edge.from, edge.to) {
                    edges.insert((edge.from, edge.to, edge.source_doc_id));
                }
            }
        }
        edges
    }

    /// Lädt den kompletten Graph-Zustand aus dem Storage (beim Startup).
    pub async fn load_from_storage<S: StorageEngine + ?Sized>(storage: &S) -> Result<Self> {
        let graph = Self::new();

        // Defekte Datensätze werden gezählt und am Ende als ein Fehler gemeldet, nie ausgelassen.
        let mut defekt = DefektZaehler::default();

        // 1. Entities laden (`CGE3`)
        let entity_entries = storage.scan_prefix(GRAPH_ENTITY_PREFIX).await?;
        let mut entity_count = 0usize;
        for (_, raw_value) in entity_entries {
            let Some(entity) = defekt.pruefe(codec::decode_entity(&raw_value))? else {
                continue;
            };
            graph.load_entity_direct(entity)?;
            entity_count += 1;
        }

        // 2. Edges laden (`CGP3`); Key-Format: "__graph:edge:{from}:{to}:{source|-}"
        let edge_entries = storage.scan_prefix(GRAPH_EDGE_PREFIX).await?;
        let mut edge_count = 0usize;
        for (raw_key, raw_value) in edge_entries {
            let Some(p) = defekt.pruefe(codec::decode_edge_payload(&raw_value))? else {
                continue;
            };
            let (from_id, to_id, source) = match parse_edge_key(&raw_key) {
                Ok(identity) => identity,
                Err(grund) => {
                    defekt.zaehle(grund);
                    continue;
                }
            };
            if source != p.source_doc_id {
                defekt.zaehle("Quelle im Kanten-Key passt nicht zum Payload".into());
                continue;
            }
            graph.load_edge_direct(
                from_id,
                to_id,
                p.weight,
                p.business_valid_from,
                p.business_valid_to,
                p.source_doc_id,
            )?;
            edge_count += 1;
        }
        defekt.ergebnis()?;

        // 3. CSR kompaktieren — MUSS nach allen Edges aufgerufen werden
        graph.compact();

        // Abgelöste Dokumente (`Supersedes`) werden nicht mehr im Graph markiert: Die
        // Kanten bleiben, der Abfrageumfang (`SourceScope`) blendet sie aus (`D-150`, `E-53`).
        tracing::info!(
            entities = entity_count,
            edges = edge_count,
            "Graph aus Storage geladen und kompaktiert"
        );
        Ok(graph)
    }
}

/// Zählt defekte Datensätze; Altformate brechen sofort mit `UnsupportedStoreVersion` ab.
#[derive(Default)]
struct DefektZaehler {
    anzahl: u64,
    erster: Option<Box<str>>,
}

impl DefektZaehler {
    fn pruefe<T>(&mut self, r: std::result::Result<T, CodecError>) -> Result<Option<T>> {
        match r {
            Ok(v) => Ok(Some(v)),
            Err(CodecError::Corrupt(grund)) => {
                self.zaehle(grund);
                Ok(None)
            }
            Err(e @ CodecError::Incompatible(_)) => Err(e.into()),
        }
    }

    fn zaehle(&mut self, grund: Box<str>) {
        self.anzahl = self.anzahl.saturating_add(1);
        self.erster.get_or_insert(grund);
    }

    fn ergebnis(self) -> Result<()> {
        match self.erster {
            None => Ok(()),
            Some(erster) => Err(ContextraError::SegmentCorrupt(Box::new(
                SegmentCorruptDetail {
                    file: "graph".into(),
                    block: 0,
                    reason: format!("{} defekte Datensätze, erster: {erster}", self.anzahl).into(),
                },
            ))),
        }
    }
}
