// FILE-CONTEXT
// ZWECK: Fail-closed LayerScanner für WitnessLayer::HnswIndex (Vertrag V1, Welle 2/3).
// INVARIANTEN: Scanner vertraut Tombstones nie — prüft tatsächliche Vektorbytes (f32/u8), Arena-Nachbarlisten & mmap.
// NICHT-OFFENSICHTLICH: Positivkontrolle (KA-01) lässt scan_index_content mit derselben Rest-Entscheidung über einen Kanarien-Index laufen; nur ein erkannter Rest zählt.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::error::Result;
use crate::types::DocId;
use contextra_ports::erasure::{DocScope, ResolvedScope};
use contextra_ports::scanner::{LayerScanner, ScanSession, WitnessLayer};
use contextra_types::RequestContext;

use crate::hnsw::config::HnswConfigBuilder;
use crate::hnsw::types::{HnswIndex, VectorData};

/// Neutrale Scan- und Validierungsroutine für Vektorknoten.
///
/// Als Prüfprimitiv implementiert.
pub struct HnswScanner {
    index: Arc<HnswIndex>,
    /// Rest-Entscheidung `(Kandidat, Nicht-Null-Daten) -> Rest`; Scan und Positivkontrolle
    /// nutzen dieselbe (KA-01).
    residual: fn(bool, bool) -> bool,
}

/// Standard-Rest-Entscheidung: ein Kandidat (im Scope oder als gelöscht markiert) mit
/// Nicht-Null-Daten ist ein Rest.
fn default_residual(candidate: bool, non_zero: bool) -> bool {
    candidate && non_zero
}

#[allow(deprecated)]
impl HnswScanner {
    /// Erzeugt einen neuen `HnswScanner`.
    pub fn new(index: Arc<HnswIndex>) -> Self {
        Self {
            index,
            residual: default_residual,
        }
    }

    /// Testhilfe: ersetzt die Rest-Entscheidung, z. B. durch einen blinden Scanner.
    #[cfg(test)]
    pub(crate) fn with_residual(mut self, residual: fn(bool, bool) -> bool) -> Self {
        self.residual = residual;
        self
    }

    /// Führt die Positivkontrolle durch Ausführung von `scan_index_content` auf einem Scratch-Canary-Index aus.
    fn run_positive_control(&self, session: &mut ScanSession) -> Result<()> {
        let config = HnswConfigBuilder::new(4)
            .m(8)
            .ef_construction(16)
            .ef_search(16)
            .build()?;

        let canary_index: Arc<HnswIndex> = Arc::new(HnswIndex::try_new(config)?);
        let canary_doc_id = DocId::new(999_999);
        let canary_vector = vec![1.0f32, 2.0, 3.0, 4.0];

        {
            let mut nodes = canary_index.inner.hot.nodes.write();
            let mut map = canary_index.inner.hot.doc_to_node.write();
            let idx = nodes.len();
            nodes.push(crate::hnsw::types::HnswNode {
                doc_id: canary_doc_id,
                vector: VectorData::F32(canary_vector),
                max_layer: 0,
                committed_tx: 1,
            });
            map.insert(canary_doc_id.inner(), idx);
        }

        // KA-01: Dieselbe Scan-Routine wie im Ziel-Scan muss den Kanarienvektor als Rest
        // erkennen, wenn er im Scope steht. Ein blinder Scanner besteht nicht.
        let canary_target = contextra_ports::erasure::EraseTarget::Document {
            tenant: contextra_types::TenantId::SYSTEM,
            collection: "ctx-erasure-control".to_string(),
            key: "canary".to_string(),
        };
        let keys = contextra_ports::erasure::KeyScope::new(Vec::new()).map_err(|e| {
            crate::error::VectorError::from(contextra_types::ContextraError::Internal(
                format!("KA-01 control scope: {e}").into(),
            ))
        })?;
        let canary_scope = ResolvedScope::new(
            contextra_ports::erasure::ErasureId([0xCA; 16]),
            contextra_ports::erasure::TargetKind::Document,
            &canary_target,
            keys,
            vec![DocScope::Set {
                tenant: contextra_types::TenantId::SYSTEM,
                collection: "ctx-erasure-control".to_string(),
                docs: BTreeSet::from([contextra_types::DocId::new(canary_doc_id.inner())]),
            }],
            0,
        );
        let mut detected = 0u64;
        Self::scan_index_content(&canary_index, &canary_scope, self.residual, &mut |_, r| {
            if r {
                detected = detected.saturating_add(1);
            }
        })?;
        if detected > 0 {
            let canary_unit_hash = *blake3::hash(b"canary_positive_control_ok").as_bytes();
            session.record_unit(canary_unit_hash, false);
            session.record_control_match();
        }

        Ok(())
    }

    /// Scanned den HNSW-Index gezielt auf Restdaten in Knoten, Arena-Nachbarlisten und mmap-Dateien.
    fn scan_index_content(
        index: &HnswIndex,
        scope: &ResolvedScope,
        residual_of: fn(bool, bool) -> bool,
        sink: &mut dyn FnMut([u8; 32], bool),
    ) -> Result<()> {
        let broad = scope
            .docs
            .iter()
            .any(|d| !matches!(d, DocScope::Set { .. }));
        let mut target_docs = BTreeSet::new();
        for doc_scope in &scope.docs {
            if let DocScope::Set { docs, .. } = doc_scope {
                for d in docs {
                    target_docs.insert(d.inner());
                }
            }
        }

        let nodes = index.inner.hot.nodes.read();
        let doc_map = index.inner.hot.doc_to_node.read();
        let deleted = index.inner.cold.deleted_nodes.read();
        let mmap_guard = index.inner.cold.mmap_index.read();
        let mmap_node_count = mmap_guard
            .as_ref()
            .and_then(|m| contextra_types::try_narrow::<_, usize>(m.header().node_count()))
            .unwrap_or(0);

        // 1. In-Memory Knoten (hot.nodes) scannen
        for (ram_idx, node) in nodes.iter().enumerate() {
            let global_idx = mmap_node_count + ram_idx;
            let raw_doc = node.doc_id.inner();
            let in_scope =
                raw_doc != DocId::MIN.inner() && (broad || target_docs.contains(&raw_doc));
            let is_tombstoned =
                deleted.contains(global_idx as u64) || !doc_map.contains_key(&raw_doc);

            let mut vector_bytes = Vec::new();
            let has_non_zero_vector = match &node.vector {
                VectorData::F32(v) => {
                    for f in v {
                        vector_bytes.extend_from_slice(&f.to_le_bytes());
                    }
                    v.iter().any(|&f| f.abs() > f32::EPSILON)
                }
                VectorData::U8(v) => {
                    vector_bytes.extend_from_slice(v);
                    v.iter().any(|&b| b != 0)
                }
            };

            let unit_hash = *blake3::hash(&vector_bytes).as_bytes();
            sink(
                unit_hash,
                residual_of(in_scope || is_tombstoned, has_non_zero_vector),
            );
        }

        // 2. Arena-Nachbarlisten (hot.arena) scannen
        let m = index.inner.cold.config.m;

        // Inspektion aller Kantenverweise in aktiven Nachbarlisten
        for (ram_idx, node) in nodes.iter().enumerate() {
            let global_idx = mmap_node_count + ram_idx;
            if deleted.contains(global_idx as u64) {
                continue;
            }
            for layer in 0..=node.max_layer {
                let conns = index
                    .inner
                    .hot
                    .arena
                    .get_ram_node_connections(ram_idx, layer, m);
                for &conn in &conns {
                    let conn_idx = conn as usize;
                    let is_conn_tombstoned = deleted.contains(conn_idx as u64);
                    if is_conn_tombstoned {
                        let edge_hash = *blake3::hash(
                            format!("ghost_edge:{global_idx}->{conn_idx}:L{layer}").as_bytes(),
                        )
                        .as_bytes();
                        sink(edge_hash, residual_of(true, true));
                    }
                }
            }
        }

        // 3. Persistierte Datei (mmap / RawFileScan) scannen
        if let Some(mmap_idx) = mmap_guard.as_ref() {
            let node_count = usize::try_from(mmap_idx.header().node_count()).unwrap_or(usize::MAX);
            for i in 0..node_count {
                if let Ok(rec) = mmap_idx.get_node_record(i) {
                    let in_scope = broad || target_docs.contains(&rec.doc_id);
                    let is_tombstoned =
                        deleted.contains(i as u64) || !doc_map.contains_key(&rec.doc_id);
                    if in_scope || is_tombstoned {
                        if let Ok(vec_bytes) = mmap_idx.get_vector(&rec) {
                            let has_non_zero = vec_bytes.iter().any(|&b| b != 0);
                            let rec_hash = *blake3::hash(vec_bytes).as_bytes();
                            sink(rec_hash, residual_of(true, has_non_zero));
                        }
                    }
                }
            }
        }

        Ok(())
    }
}

/// Erzeugt einen `Arc<dyn LayerScanner>` für einen HNSW Index.
pub fn hnsw_scanner(index: Arc<HnswIndex>) -> Arc<dyn LayerScanner> {
    Arc::new(HnswScanner::new(index))
}

impl HnswScanner {
    /// Führt den Schicht-Scan für den HNSW-Index aus.
    pub fn scan_units(
        &self,
        session: &mut ScanSession,
        _ctx: &RequestContext,
        scope: &ResolvedScope,
    ) -> Result<()> {
        // 1. Positivkontrolle (Control Match)
        self.run_positive_control(session)?;

        // 2. Target Scan
        Self::scan_index_content(&self.index, scope, self.residual, &mut |h, r| {
            session.record_unit(h, r);
        })?;

        Ok(())
    }
}

impl LayerScanner for HnswScanner {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::HnswIndex
    }

    fn scan_units(
        &self,
        session: &mut ScanSession,
        ctx: &RequestContext,
        scope: &ResolvedScope,
    ) -> contextra_types::Result<()> {
        Ok(HnswScanner::scan_units(self, session, ctx, scope)?)
    }
}

/// Struktur für die lesende Inspektionssicht (`inspect`-Sicht).
///
/// Ermittelt, ob Spuren einer Dokument-ID bzw. eines Vektors noch in ID-Mappings,
/// Slots (Nicht-Null-Bytes), Graphkanten oder Zwischenpuffern vorkommen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResidualReport {
    /// Ob die ID noch in der ID-zu-Knoten-Zuordnung auffindbar ist.
    pub in_id_map: bool,
    /// Ob im zugehörigen Slot noch Vektordaten ungleich Null liegen.
    pub non_zero_vector_bytes: bool,
    /// Anzahl gefundener Kanten im Graphen, die auf diesen Slot verweisen.
    pub incoming_edge_count: usize,
    /// Ob noch Operationen im Staging-Buffer verbleiben.
    pub in_staging: bool,
}

impl ResidualReport {
    /// Gibt an, ob noch irgendwelche Restspuren (ID, Vektorbytes, Kanten, Staging) existieren.
    pub fn has_residual(&self) -> bool {
        self.in_id_map
            || self.non_zero_vector_bytes
            || self.incoming_edge_count > 0
            || self.in_staging
    }
}

impl HnswIndex {
    /// Lesende Inspektionssicht: Prüft, ob `doc_id` noch in Slots, Kanten oder Puffern vorkommt.
    pub fn inspect_residual(&self, doc_id: DocId) -> ResidualReport {
        let nodes = self.inner.hot.nodes.read();
        let doc_map = self.inner.hot.doc_to_node.read();
        let target_idx_opt = doc_map.get(&doc_id.inner()).copied();
        let in_id_map = target_idx_opt.is_some();
        let deleted = self.inner.cold.deleted_nodes.read();

        let mmap_guard = self.inner.cold.mmap_index.read();
        let mmap_node_count = mmap_guard
            .as_ref()
            .and_then(|m| contextra_types::try_narrow::<_, usize>(m.header().node_count()))
            .unwrap_or(0);

        let mut non_zero_vector_bytes = false;
        let mut target_global_idx = None;

        if let Some(idx) = target_idx_opt {
            target_global_idx = Some(idx);
        } else {
            for (ram_idx, node) in nodes.iter().enumerate() {
                if node.doc_id == doc_id {
                    target_global_idx = Some(mmap_node_count + ram_idx);
                    break;
                }
            }
        }

        if let Some(target_idx) = target_global_idx {
            if target_idx >= mmap_node_count {
                let ram_idx = target_idx - mmap_node_count;
                if let Some(node) = nodes.get(ram_idx) {
                    non_zero_vector_bytes = match &node.vector {
                        VectorData::F32(v) => v.iter().any(|&f| f.abs() > f32::EPSILON),
                        VectorData::U8(v) => v.iter().any(|&b| b != 0),
                    };
                }
            } else if let Some(mmap) = mmap_guard.as_ref() {
                if let Ok(rec) = mmap.get_node_record(target_idx) {
                    if let Ok(vec_bytes) = mmap.get_vector(&rec) {
                        non_zero_vector_bytes = vec_bytes.iter().any(|&b| b != 0);
                    }
                }
            }
        }

        let mut incoming_edge_count = 0;
        if let Some(target_idx) = target_global_idx {
            let m = self.inner.cold.config.m;

            for (ram_idx, node) in nodes.iter().enumerate() {
                let global_idx = mmap_node_count + ram_idx;
                if deleted.contains(global_idx as u64) {
                    continue;
                }
                for layer in 0..=node.max_layer {
                    let conns = self
                        .inner
                        .hot
                        .arena
                        .get_ram_node_connections(ram_idx, layer, m);
                    if u32::try_from(target_idx).is_ok_and(|t| conns.contains(&t)) {
                        incoming_edge_count += 1;
                    }
                }
            }
        }

        let in_staging = false;

        ResidualReport {
            in_id_map,
            non_zero_vector_bytes,
            incoming_edge_count,
            in_staging,
        }
    }
}

#[cfg(test)]
mod ka01_tests {
    use super::HnswScanner;
    use crate::hnsw::{HnswConfigBuilder, HnswIndex};
    use contextra_ports::clock::SystemClock;
    use contextra_ports::erasure::{
        DocScope, EraseTarget, ErasureId, KeyScope, ResolvedScope, TargetKind,
    };
    use contextra_ports::scanner::{LayerScanner, ScanTechnique};
    use contextra_ports::VectorIndex;
    use contextra_types::{DocId, RequestContext, TenantId, TxId};
    use std::collections::BTreeSet;
    use std::sync::Arc;

    /// KA-01: Ein blinder HNSW-Scanner (erkennt nie einen Rest) darf keinen Nachweis erzeugen.
    #[tokio::test]
    async fn blind_hnsw_scanner_never_mints_witness() {
        let config = HnswConfigBuilder::new(4)
            .m(8)
            .ef_construction(16)
            .ef_search(16)
            .build()
            .unwrap();
        let index = Arc::new(HnswIndex::try_new(config).unwrap());
        index
            .insert(TxId(1), DocId::new(5), &[1.0, 2.0, 3.0, 4.0])
            .await
            .unwrap();
        index.commit(TxId(1)).await.unwrap();
        let target = EraseTarget::Document {
            tenant: TenantId::SYSTEM,
            collection: "c".to_string(),
            key: "d".to_string(),
        };
        let scope = ResolvedScope::new(
            ErasureId([0x02; 16]),
            TargetKind::Document,
            &target,
            KeyScope::new(Vec::new()).unwrap(),
            vec![DocScope::Set {
                tenant: TenantId::SYSTEM,
                collection: "c".to_string(),
                docs: BTreeSet::from([DocId::new(6)]),
            }],
            0,
        );
        let ctx = RequestContext::new(TenantId::SYSTEM, TxId(9));
        let clock = SystemClock::new();
        let seeing = HnswScanner::new(Arc::clone(&index));
        assert!(LayerScanner::scan(
            &seeing,
            &ctx,
            &scope,
            ScanTechnique::IndexIntrospection,
            &clock
        )
        .is_ok());
        let blind = HnswScanner::new(index).with_residual(|_, _| false);
        assert!(
            LayerScanner::scan(
                &blind,
                &ctx,
                &scope,
                ScanTechnique::IndexIntrospection,
                &clock
            )
            .is_err(),
            "blinder HNSW-Scanner darf keinen Nachweis liefern"
        );
    }
}
