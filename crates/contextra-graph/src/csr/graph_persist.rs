// ANCHOR[contextra-graph:SRC-CSR-GRAPH-PERSIST-001]
//! Persistenz-Hilfsmethoden für CsrGraph.
//!
//! # Ring-0 Reinheit (R-03)
//! `contextra-graph` besitzt keine eigene Storage-Anbindung oder Dateisystem-I/O.
//! Alle Persistenzinteraktionen erfolgen entkoppelt über den `StorageEngine`-Trait
//! aus `contextra-ports`.

use ahash::AHashSet as HashSet;
use std::sync::atomic::Ordering;

use contextra_ports::StorageEngine;
use contextra_types::{ContextraError, Entity, EntityId, Result, SegmentCorruptDetail, TxId};

use crate::codec::{self, CodecError};

use super::graph_write::CsrGraph;
use super::types::{
    PersistedEdgePayload, GRAPH_EDGE_PREFIX, GRAPH_ENTITY_DELETED_PREFIX, GRAPH_ENTITY_PREFIX,
};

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

    /// Lädt den kompletten Graph-Zustand aus dem Storage (beim Startup).
    pub async fn load_from_storage<S: StorageEngine + ?Sized>(storage: &S) -> Result<Self> {
        let graph = Self::new();

        // 0. Deleted Entities (Tombstones) laden
        let deleted_entries = storage.scan_prefix(GRAPH_ENTITY_DELETED_PREFIX).await?;
        let mut deleted_entity_ids = HashSet::new();
        for (raw_key, _) in deleted_entries {
            if let Some(key_payload) = raw_key.get(GRAPH_ENTITY_DELETED_PREFIX.len()..) {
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
                None,
                None,
                p.business_valid_from,
                p.business_valid_to,
                p.source_doc_id,
            )?;
            edge_count += 1;
        }
        defekt.ergebnis()?;

        // 3. CSR kompaktieren — MUSS nach allen Edges aufgerufen werden
        graph.compact();

        if let Ok(last_tx) = storage.last_tx_id().await {
            graph
                .last_tx_id
                .fetch_max(last_tx.inner(), Ordering::SeqCst);
        }

        // CSR rebuilt from LSM on startup; Supersedes relations are re-evaluated to re-apply edge tombstones.
        let doc_entries = storage.scan_prefix(b"").await?;
        let wal_seq = graph.last_tx_id.load(Ordering::SeqCst);
        for (_raw_key, raw_value) in doc_entries {
            if let Ok(val) = serde_json::from_slice::<serde_json::Value>(&raw_value) {
                let meta_obj = val
                    .get("metadata")
                    .and_then(|m| m.as_object())
                    .or_else(|| val.as_object());
                if let Some(obj) = meta_obj {
                    if let Some(links_val) = obj.get("links") {
                        if let Ok(links) = serde_json::from_value::<Vec<contextra_types::MemoryLink>>(
                            links_val.clone(),
                        ) {
                            for link in links {
                                if link.relation == contextra_types::LinkRelation::Supersedes {
                                    let superseded_doc = link.target;
                                    let edge_ids = graph.edges_for_doc(superseded_doc);
                                    if !edge_ids.is_empty() {
                                        graph.tombstone_edges_direct(
                                            &edge_ids,
                                            TxId::new(wal_seq),
                                        )?;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        tracing::info!(
            entities = entity_count,
            edges = edge_count,
            last_tx = graph.last_tx_id.load(Ordering::SeqCst),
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
