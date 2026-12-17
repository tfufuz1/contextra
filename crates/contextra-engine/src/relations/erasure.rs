//! Erasure-Schicht und Verifikationsscanner für [`RelationIndex`] (`SPEC §7.1`, `B-708`).
//!
//! Bindet den Engine-nativen Relationsindex an Naht 3 (`ErasureLayer` + `LayerScanner`),
//! damit `RelationIndex` dieselbe `c1`–`c7`-Konformanzsuite wie Text- und Graph-Layer erfüllt.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use contextra_ports::erasure::{
    DocScope, ErasureLayer, IoClass, LayerError, PurgeCx, PurgeOutcome, ResolvedScope,
};
use contextra_ports::scanner::{LayerScanner, ScanSession, WitnessLayer};
use contextra_ports::BoxFuture;
use contextra_types::{
    ChunkSlot, Cursor, DocId, DocKey, LayerErrorKind, LayerProgress, RequestContext, Result,
};
use parking_lot::RwLock;

use super::index::RelationIndex;
use super::{ChunkRelations, Relation};

/// Kanonischer Name der Relationsschicht im [`WitnessLayer`].
pub const RELATION_LAYER_NAME: &str = "RelationIndex";

/// Deterministische Abbildung von [`DocKey`] auf [`DocId`].
///
/// Schlüssel im Format `doc:<u64>` werden exakt zurückgewonnen; alle übrigen Schlüssel
/// erhalten die ersten 8 Bytes ihres BLAKE3-Digests (Little-Endian).
#[must_use]
pub fn doc_id_for_key(key: &DocKey) -> DocId {
    if let Ok(s) = std::str::from_utf8(key.as_bytes()) {
        if let Some(rest) = s.strip_prefix("doc:") {
            if let Ok(id) = rest.parse::<u64>() {
                return DocId::new(id);
            }
        }
    }
    let digest = blake3::hash(key.as_bytes());
    let bytes = digest.as_bytes();
    let arr = [
        bytes.first().copied().unwrap_or(0),
        bytes.get(1).copied().unwrap_or(0),
        bytes.get(2).copied().unwrap_or(0),
        bytes.get(3).copied().unwrap_or(0),
        bytes.get(4).copied().unwrap_or(0),
        bytes.get(5).copied().unwrap_or(0),
        bytes.get(6).copied().unwrap_or(0),
        bytes.get(7).copied().unwrap_or(0),
    ];
    DocId::new(u64::from_le_bytes(arr))
}

fn extract_scope_docs(scope: &ResolvedScope) -> (bool, BTreeSet<DocId>) {
    let mut broad = false;
    let mut docs = BTreeSet::new();
    for entry in &scope.docs {
        match entry {
            DocScope::Set { docs: set, .. } => docs.extend(set.iter().copied()),
            DocScope::Collection { .. } | DocScope::Tenant { .. } => broad = true,
        }
    }
    (broad, docs)
}

fn default_detect(doc: DocId, broad: bool, targets: &BTreeSet<DocId>) -> bool {
    broad || targets.contains(&doc)
}

/// Verifikationsscanner für [`RelationIndex`] mit KA-01-Positivkontrolle.
#[derive(Clone)]
pub struct RelationScanner {
    index: Arc<RwLock<RelationIndex>>,
    detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool,
    broken: Arc<AtomicBool>,
}

impl RelationScanner {
    /// Erzeugt einen neuen [`RelationScanner`].
    #[must_use]
    pub fn new(index: Arc<RwLock<RelationIndex>>) -> Self {
        Self {
            index,
            detect: default_detect,
            broken: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Ersetzt das Treffer-Prädikat (z. B. für Negativ-/Positivkontroll-Tests `FaultSpec::BrokenScanner`).
    #[must_use]
    pub fn with_detector(mut self, detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool) -> Self {
        self.detect = detect;
        self
    }

    /// Schaltet einen simulierten Scanner-Defekt (blind für Positivkontrolle & Reste) ein/aus.
    pub fn set_broken(&self, broken: bool) {
        self.broken.store(broken, Ordering::Release);
    }

    fn scan_index(
        index: &RelationIndex,
        broad: bool,
        targets: &BTreeSet<DocId>,
        detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool,
        sink: &mut dyn FnMut([u8; 32]),
    ) {
        let slots = index.slots_matching(|key| detect(doc_id_for_key(key), broad, targets));
        for slot in slots {
            let tag = format!("relation_slot:{slot}");
            sink(*blake3::hash(tag.as_bytes()).as_bytes());
        }
    }

    fn scan_positive_control(&self, session: &mut ScanSession) -> Result<()> {
        let mut canary = RelationIndex::default();
        let canary_doc = DocId::new(0xFFFF_FFFE);
        let canary_key = DocKey::try_new(format!("doc:{}", canary_doc.inner()).into_bytes())?;
        canary.insert_relations(
            ChunkSlot(0),
            canary_key,
            0,
            ChunkRelations::default().with_relation(Relation::new("canary", ["c_a", "c_b"])),
        );
        // KA-01: Dieselbe Scan-Routine wie beim Ziel-Scan muss das Kanarien-Dokument erkennen.
        let detect: fn(DocId, bool, &BTreeSet<DocId>) -> bool =
            if self.broken.load(Ordering::Acquire) {
                |_, _, _| false
            } else {
                self.detect
            };
        let mut hits = 0u64;
        Self::scan_index(
            &canary,
            false,
            &BTreeSet::from([canary_doc]),
            detect,
            &mut |_| hits = hits.saturating_add(1),
        );
        if hits > 0 {
            let hash = *blake3::hash(b"relation_canary_positive_control").as_bytes();
            session.record_unit(hash, false);
            session.record_control_match();
        }
        Ok(())
    }
}

impl LayerScanner for RelationScanner {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::Custom(RELATION_LAYER_NAME.to_string())
    }

    fn scan_units(
        &self,
        session: &mut ScanSession,
        _ctx: &RequestContext,
        scope: &ResolvedScope,
    ) -> Result<()> {
        self.scan_positive_control(session)?;
        let (broad, targets) = extract_scope_docs(scope);
        let idx = self.index.read();
        Self::scan_index(&idx, broad, &targets, self.detect, &mut |hash| {
            session.record_unit(hash, true);
        });
        Ok(())
    }
}

/// Erasure-Schicht für [`RelationIndex`] (`SPEC §7.1`, `B-708`).
pub struct RelationErasureLayer {
    index: Arc<RwLock<RelationIndex>>,
    gated: Arc<RwLock<BTreeSet<DocId>>>,
    gated_all: Arc<AtomicBool>,
    scanner: RelationScanner,
    /// Optionaler Fehler-Hook für Konformanz-Tests (`c5_fault_injection`).
    fault: Arc<RwLock<Option<(LayerErrorKind, &'static str)>>>,
}

impl RelationErasureLayer {
    /// Bindet eine neue Erasure-Schicht an `index`.
    #[must_use]
    pub fn new(index: Arc<RwLock<RelationIndex>>) -> Self {
        let scanner = RelationScanner::new(Arc::clone(&index));
        Self {
            index,
            gated: Arc::new(RwLock::new(BTreeSet::new())),
            gated_all: Arc::new(AtomicBool::new(false)),
            scanner,
            fault: Arc::new(RwLock::new(None)),
        }
    }

    /// Ersetzt den Scanner (z. B. für Konformanz-Fehlerinjektion `BrokenScanner`).
    #[must_use]
    pub fn with_scanner(mut self, scanner: RelationScanner) -> Self {
        self.scanner = scanner;
        self
    }

    /// Setzt einen einmaligen Fehler für die nächste `purge`-Ausführung (Test-/Konformanz-Hook).
    pub fn set_next_fault(&self, fault: Option<(LayerErrorKind, &'static str)>) {
        *self.fault.write() = fault;
    }

    /// Schaltet den simulierten Scanner-Defekt für `c4_witness_honesty` ein/aus.
    pub fn set_scanner_broken(&self, broken: bool) {
        self.scanner.set_broken(broken);
    }

    /// Prüft, ob `doc` im RAM-Gate dieser Schicht gesperrt ist (`C7`).
    #[must_use]
    pub fn is_gated(&self, doc: DocId) -> bool {
        self.gated_all.load(Ordering::Acquire) || self.gated.read().contains(&doc)
    }

    fn layer_error(kind: LayerErrorKind, detail: &'static str) -> LayerError {
        LayerError {
            layer: WitnessLayer::Custom(RELATION_LAYER_NAME.to_string()),
            kind,
            detail,
        }
    }
}

impl ErasureLayer for RelationErasureLayer {
    fn layer(&self) -> WitnessLayer {
        WitnessLayer::Custom(RELATION_LAYER_NAME.to_string())
    }

    fn on_gate<'a>(
        &'a self,
        scope: &'a ResolvedScope,
    ) -> BoxFuture<'a, std::result::Result<(), LayerError>> {
        Box::pin(async move {
            let (broad, docs) = extract_scope_docs(scope);
            if broad {
                self.gated_all.store(true, Ordering::Release);
            }
            if !docs.is_empty() {
                self.gated.write().extend(docs);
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
            if let Some((kind, detail)) = self.fault.write().take() {
                return Err(Self::layer_error(kind, detail));
            }
            if cx.cancel.is_cancelled() {
                return Err(Self::layer_error(LayerErrorKind::Cancelled, "cancelled"));
            }
            let (broad, targets) = extract_scope_docs(scope);
            let max_units = cx.max_units.max(1);

            let matching: Vec<u32> = {
                let idx = self.index.read();
                idx.slots_matching(|key| default_detect(doc_id_for_key(key), broad, &targets))
            };

            let total = matching.len();
            let mut committed: u64 = 0;
            let mut bytes_freed: u64 = 0;
            let mut last_slot: Option<u32> = None;

            for slot in matching.iter().take(max_units) {
                if cx.cancel.is_cancelled() {
                    return Err(Self::layer_error(LayerErrorKind::Cancelled, "cancelled"));
                }
                // Kooperatives I/O-Budget vor dem Entfernen anfordern (C6).
                cx.budget.acquire(IoClass::Erase, 64).await.map_err(|_| {
                    Self::layer_error(LayerErrorKind::Cancelled, "budget_cancelled")
                })?;
                let removed = self.index.write().remove_slot(*slot);
                if removed {
                    committed = committed.saturating_add(1);
                    bytes_freed = bytes_freed.saturating_add(64);
                    last_slot = Some(*slot);
                }
            }

            let remaining = total.saturating_sub(matching.len().min(max_units));
            let next_cursor = if remaining > 0 {
                match last_slot {
                    Some(s) => Some(Cursor::new(s.to_le_bytes().to_vec()).map_err(|_| {
                        Self::layer_error(LayerErrorKind::Permanent, "cursor_encode")
                    })?),
                    None => None,
                }
            } else {
                None
            };

            let progress = LayerProgress {
                cursor: next_cursor,
                units_done: committed,
                bytes_freed,
            };
            let layer_id = self.layer();
            cx.progress
                .record(&layer_id, &progress)
                .await
                .map_err(|_| {
                    Self::layer_error(LayerErrorKind::Retryable, "progress_record_failed")
                })?;

            Ok(PurgeOutcome {
                progress,
                units_committed: committed,
                bytes_freed,
            })
        })
    }

    fn scanner(&self) -> &dyn LayerScanner {
        &self.scanner
    }
}
