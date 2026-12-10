// ANCHOR[contextra-graph:SRC-CSR-GRAPH-PERSIST-001]
//! Persistenz-Hilfsmethoden für CsrGraph.
//!
//! # Ring-0 Reinheit (R-03)
//! `contextra-graph` besitzt keine eigene Storage-Anbindung oder Dateisystem-I/O.
//! Alle Persistenzinteraktionen erfolgen entkoppelt über den `StorageEngine`-Trait
//! aus `contextra-ports`.

use ahash::AHashSet as HashSet;

use contextra_ports::StorageEngine;
use contextra_types::{ContextraError, Entity, EntityId, Result, SegmentCorruptDetail, TxId};

use crate::codec::{self, CodecError};

use super::graph_index::mutations::{GraphBatch, GraphOp};
use super::graph_write::CsrGraph;
use super::types::{PersistedEdgePayload, GRAPH_EDGE_PREFIX, GRAPH_ENTITY_PREFIX};

/// Lösch-Marker älterer Graph-Stände. Wird nur noch gelesen: Entfernen ist heute physisch
/// (`D-150`), alte Marker dürfen gelöschte Entitäten aber nicht wiederbeleben.
const LEGACY_ENTITY_DELETED_PREFIX: &[u8] = b"graph:entity:deleted:";

impl CsrGraph {
    /// Persistiert eine einzelne Entity in den übergebenen Storage.
    pub(crate) async fn persist_entity<S: StorageEngine + ?Sized>(
        &self,
        storage: &S,
        tx: TxId,
        entity: &Entity,
    ) -> Result<()> {
        let key = [GRAPH_ENTITY_PREFIX, entity.id.as_bytes().as_slice()].concat();
        let value = codec::encode_entity(entity)?;
        storage.put(tx, &key, &value).await
    }

    /// Persistiert eine einzelne Edge in den übergebenen Storage.
    pub(crate) async fn persist_edge<S: StorageEngine + ?Sized>(
        &self,
        storage: &S,
        tx: TxId,
        from: &EntityId,
        to: &EntityId,
        payload: &PersistedEdgePayload,
    ) -> Result<()> {
        let key = [
            GRAPH_EDGE_PREFIX,
            from.as_bytes().as_slice(),
            b":",
            to.as_bytes().as_slice(),
        ]
        .concat();
        let value = codec::encode_edge_payload(payload);
        storage.put(tx, &key, &value).await
    }

    /// Löscht eine einzelne Edge aus dem übergebenen Storage.
    pub(crate) async fn delete_edge_persistence<S: StorageEngine + ?Sized>(
        &self,
        storage: &S,
        tx: TxId,
        from: &EntityId,
        to: &EntityId,
    ) -> Result<()> {
        let key = [
            GRAPH_EDGE_PREFIX,
            from.as_bytes().as_slice(),
            b":",
            to.as_bytes().as_slice(),
        ]
        .concat();
        storage.delete(tx, &key).await
    }

    /// Persistiert `batch` in `tx` und übernimmt ihn danach atomar in den Speicher.
    ///
    /// Reihenfolge: prüfen → schreiben → `apply`. Schlägt das Schreiben fehl, bleibt der
    /// veröffentlichte Graph unverändert; der Aufrufer verwirft dann `tx`. Ab `G7` ersetzt
    /// der `CommitApplier` diesen Adapter (`D-118`).
    ///
    /// # Errors
    /// `InvalidInput` bei ungültigem Kantengewicht; Fehler des Storage.
    pub async fn apply_persisted<S: StorageEngine + ?Sized>(
        &self,
        storage: &S,
        tx: TxId,
        batch: GraphBatch,
    ) -> Result<()> {
        batch.validate()?;
        for (pos, op) in batch.ops.iter().enumerate() {
            match op {
                GraphOp::UpsertEntity(entity) => self.persist_entity(storage, tx, entity).await?,
                GraphOp::AddEdge(edge) => {
                    let payload = PersistedEdgePayload {
                        weight: edge.weight,
                        business_valid_from: edge.business_valid_from,
                        business_valid_to: edge.business_valid_to,
                        source_doc_id: edge.source_doc_id,
                    };
                    self.persist_edge(storage, tx, &edge.from, &edge.to, &payload)
                        .await?;
                }
                GraphOp::RemoveEdge(from, to) => {
                    self.delete_edge_persistence(storage, tx, from, to).await?;
                }
                GraphOp::RemoveEntity(entity) => {
                    let key = [GRAPH_ENTITY_PREFIX, entity.as_bytes().as_slice()].concat();
                    storage.delete(tx, &key).await?;
                    let earlier = batch.ops.get(..pos).unwrap_or_default();
                    for (from, to) in self.incident_edges(*entity, earlier) {
                        self.delete_edge_persistence(storage, tx, &from, &to)
                            .await?;
                    }
                }
            }
        }
        self.apply(batch)
    }

    /// Alle Kanten, die `entity` berühren: im veröffentlichten Stand und in `earlier`.
    fn incident_edges(
        &self,
        entity: EntityId,
        earlier: &[GraphOp],
    ) -> HashSet<(EntityId, EntityId)> {
        let inner = self.inner_read();
        let mut edges = HashSet::new();
        for i in 0..inner.reverse_map.len() {
            let Some(&from) = inner.reverse_map.get(i) else {
                continue;
            };
            for edge in inner.node_edges(i) {
                if let Some(&to) = inner.reverse_map.get(edge.target) {
                    if from == entity || to == entity {
                        edges.insert((from, to));
                    }
                }
            }
        }
        for op in earlier {
            if let GraphOp::AddEdge(edge) = op {
                if edge.from == entity || edge.to == entity {
                    edges.insert((edge.from, edge.to));
                }
            }
        }
        edges
    }

    /// Lädt den kompletten Graph-Zustand aus dem Storage (beim Startup).
    pub async fn load_from_storage<S: StorageEngine + ?Sized>(storage: &S) -> Result<Self> {
        let graph = Self::new();

        // 0. Deleted Entities (Tombstones) laden
        let deleted_entries = storage.scan_prefix(LEGACY_ENTITY_DELETED_PREFIX).await?;
        let mut deleted_entity_ids = HashSet::new();
        for (raw_key, _) in deleted_entries {
            if let Some(key_payload) = raw_key.get(LEGACY_ENTITY_DELETED_PREFIX.len()..) {
                if let Ok(key_str) = std::str::from_utf8(key_payload) {
                    deleted_entity_ids.insert(EntityId::from(key_str));
                }
            }
        }

        // Defekte Datensätze werden gezählt und am Ende als ein Fehler gemeldet, nie ausgelassen.
        let mut defekt = DefektZaehler::default();

        // 1. Entities laden (`CGE3`)
        let entity_entries = storage.scan_prefix(GRAPH_ENTITY_PREFIX).await?;
        let mut entity_count = 0usize;
        for (_, raw_value) in entity_entries {
            let Some(entity) = defekt.pruefe(codec::decode_entity(&raw_value))? else {
                continue;
            };
            if deleted_entity_ids.contains(&entity.id) {
                continue;
            }
            graph.load_entity_direct(entity)?;
            entity_count += 1;
        }

        // 2. Edges laden (`CGP3`); Key-Format: "__graph:edge:{from_id}:{to_id}"
        let edge_entries = storage.scan_prefix(GRAPH_EDGE_PREFIX).await?;
        let mut edge_count = 0usize;
        for (raw_key, raw_value) in edge_entries {
            let Some(p) = defekt.pruefe(codec::decode_edge_payload(&raw_value))? else {
                continue;
            };
            let Some((from_id, to_id)) = parse_edge_key(&raw_key) else {
                defekt.zaehle("ungültiger Kanten-Key".into());
                continue;
            };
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

/// Zerlegt `__graph:edge:{from}:{to}` in zwei `EntityId`.
fn parse_edge_key(raw_key: &[u8]) -> Option<(EntityId, EntityId)> {
    let payload = std::str::from_utf8(raw_key.get(GRAPH_EDGE_PREFIX.len()..)?);
    let (from, to) = match payload {
        Ok(p) => p.split_once(':')?,
        Err(_) => return None,
    };
    Some((EntityId::from(from), EntityId::from(to)))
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
