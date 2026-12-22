//! # Modul: erasure
//!
//! **Zweck:** Engine-seitige Löschkette (AP-13): G1-Sperr-Bitmap (`ErasureGate`),
//! `EraseTarget`-Auflösung über das Manifest und `stage`-Markierung in Antworten (`D-101`).

pub(crate) mod kernel;

use std::collections::BTreeMap;

use contextra_types::{CatalogColId, ChunkSlot, DocKey, GenerationId, TenantId};
use parking_lot::RwLock;
use roaring::RoaringBitmap;
use serde::{Deserialize, Serialize};

/// Konfiguration der Löschkette auf Engine-Seite.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErasureConfig {
    /// Schwellwert für den Anteil retired Slots, ab dem `compact()` ausgelöst wird (`D-95`).
    pub compact_retired_ratio: f64,
}

impl Default for ErasureConfig {
    fn default() -> Self {
        Self {
            compact_retired_ratio: 0.25,
        }
    }
}

/// Ziel einer Löschoperation auf Engine-Seite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EraseTarget {
    /// Löscht alle Chunks eines Dokuments (aufgelöst über das Manifest).
    Document { doc_key: DocKey },
    /// Löscht explizit benannte Chunk-Slots. Höchstens bis `Gated`; für `Purged` fehlt im
    /// Löschkern ein Slot-Ziel (`EraseTarget` der Ports kennt nur Dokument, Collection,
    /// Mandant).
    Slots { slots: Vec<ChunkSlot> },
}

/// Erreichte Stufe einer Löschoperation (`D-101`, SPEC §5.5 Nr. 6). Jede Stufe ist
/// dauerhaft, bevor sie gemeldet wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EraseStage {
    /// `Retire` (und bei Dokumenten `DeleteManifest`) ist dauerhaft committed: ab der
    /// `CommitSeq` unsichtbar, die Bytes liegen noch auf der Platte.
    Retired,
    /// Für alle Lesewege unsichtbar, auch für ältere Snapshots und nach einem Neustart.
    Gated,
    /// Store-Auftrag versiegelt, aber noch nicht in allen Schichten ohne Rest.
    Purging,
    /// Aus allen aktiven Dateien entfernt, belegt durch Scanner-Nachweise (`D-102`).
    Purged,
    /// `LegalHold`: Daten bleiben unter `Hold-DEK` erhalten, sind aber für reguläre
    /// Lesewege gesperrt (`D-203`). Keine Löschung, daher kein `Purged`.
    Restricted,
}

/// Ergebnis einer Löschoperation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct EraseOutcome {
    /// Erreichte Löschstufe (`D-101`).
    pub stage: EraseStage,
    /// Anzahl der gesperrten bzw. entfernten Chunk-Slots.
    pub affected_slots: usize,
}

/// Ergebnis eines Dokuments in einem Stapel-Löschauftrag
/// ([`CollectionHandle::erase_batch`](crate::CollectionHandle::erase_batch)).
#[derive(Debug)]
#[non_exhaustive]
pub struct BatchEraseItem {
    /// Dokumentschlüssel.
    pub doc_key: DocKey,
    /// Ergebnis dieses Dokuments; `NotFound` für ein unbekanntes Dokument.
    pub outcome: contextra_types::Result<EraseOutcome>,
}

/// G1-Sperr-Gate: hält je `(TenantId, CatalogColId, GenerationId)` die sofort unsichtbaren
/// Slots.
///
/// Ein über `block_slots` gesperrter Slot wird bei jedem `QueryScope::build` aus
/// `allowed` ausgeschlossen — auch für Snapshots mit älterem `CommitSeq`. Die Compaction
/// nummeriert Slots je Generation neu und übernimmt retirte Slots nicht; eine Sperre gilt
/// deshalb nur für die Generation, in der sie gesetzt wurde (`EX-03`).
#[derive(Debug, Default)]
pub struct ErasureGate {
    blocked: RwLock<BTreeMap<GateKey, RoaringBitmap>>,
}

type GateKey = (TenantId, CatalogColId, GenerationId);

impl ErasureGate {
    /// Erzeugt ein leeres `ErasureGate`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sperrt die angegebenen Slots sofort für alle Abfragen in dieser Generation.
    pub fn block_slots(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) {
        let mut guard = self.blocked.write();
        let bm = guard.entry((tenant, col, gen)).or_default();
        for &slot in slots {
            bm.insert(slot.0);
        }
    }

    /// Entfernt die Sperre für die angegebenen Slots (z. B. nach abgewiesenem Commit).
    #[cfg(feature = "test-utils")]
    pub fn unblock_slots(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) {
        self.unblock_slots_inner(tenant, col, gen, slots);
    }

    #[cfg(not(feature = "test-utils"))]
    pub(crate) fn unblock_slots(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) {
        self.unblock_slots_inner(tenant, col, gen, slots);
    }

    fn unblock_slots_inner(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slots: &[ChunkSlot],
    ) {
        let mut guard = self.blocked.write();
        if let Some(bm) = guard.get_mut(&(tenant, col, gen)) {
            for &slot in slots {
                bm.remove(slot.0);
            }
        }
    }

    /// Liefert eine Kopie der aktuell gesperrten Slots einer Generation.
    pub fn blocked_bitmap(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
    ) -> RoaringBitmap {
        let guard = self.blocked.read();
        // Kein Eintrag heißt: nichts gesperrt. Das ist kein Fehlerfall.
        guard
            .get(&(tenant, col, gen))
            .map_or_else(RoaringBitmap::new, Clone::clone)
    }

    /// Prüft, ob ein einzelner Slot gesperrt ist.
    pub fn is_blocked(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        gen: GenerationId,
        slot: ChunkSlot,
    ) -> bool {
        let guard = self.blocked.read();
        guard
            .get(&(tenant, col, gen))
            .is_some_and(|bm| bm.contains(slot.0))
    }
}
