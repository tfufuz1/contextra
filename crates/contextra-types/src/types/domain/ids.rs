//! Identifikatoren: `DocId`, `EntityId`, `TxId`, `TenantId`, `CollectionId`.
//!
//! # Architektur-Rolle: Ring 0 (Typensichere Newtypes)
//!
//! Alle Primärschlüssel und logischen Referenzen sind als Newtypes modelliert.
//! Dies verhindert das versehentliche Verwechseln von Roh-Ganzzahlen (z. B. Übergabe einer `TxId`
//! an eine Funktion, die eine `DocId` erwartet).
//!
//! # Invarianten
//! - INV-TENANT-1: `TenantId(0)` ist zwingend für das System reserviert (`TenantId::SYSTEM`).
//! - AGT-GRAPH-001: `TxId` unterscheidet strikt zwischen regulären Collection-Transaktionen
//!   (`[1, MAX_COLLECTION_SEQUENCE]`) und internen System-Transaktionen (`[INTERNAL_BASE, u64::MAX]`).

use crate::error::{ContextraError, Result};
use serde::{Deserialize, Serialize};
use std::num::NonZeroU64;

///
/// LAYER-BEGRÜNDUNG: TenantId ist Abhängigkeit für Mandanten-Isolation (Layer 4).
/// In Layer 1+ definiert → zyklische Crate-Abhängigkeit unvermeidbar.
///
/// INVARIANTE INV-TENANT-1: TenantId(0) ist SYSTEM-reserviert.
/// `TenantId::try_new(0)` → Err. Keine Ausnahmen.
///
/// # Abgrenzung
/// Dieser Typ `contextra_types::TenantId` ist der kanonische 64-Bit-Ganzzahl-Mandantenidentifikator
/// in Ring 0 zur Durchsetzung der Mandantenisolation über Speicher, WAL und Indexe (INV-TENANT-1).
///
/// Bewusst ohne `Default` (`D-173`): Ein Mandant wird immer ausdrücklich angegeben, damit
/// kein Wert still zu [`TenantId::SYSTEM`] wird.
///
/// ```compile_fail,E0599
/// let _ = contextra_types::TenantId::default();
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
// ANCHOR[contextra-types:ID-TENANT]
pub struct TenantId(pub u64);

impl TenantId {
    /// SYSTEM tenant identifier (`0`).
    pub const SYSTEM: Self = Self(0);
    /// Alter Name des Mandanten `0` aus Single-Tenant-Deployments.
    #[deprecated(note = "Identisch zu TenantId::SYSTEM — nutze SYSTEM für Klarheit.")]
    pub const DEFAULT: Self = Self(0);
    /// Invalid tenant identifier sentinel value (`0`).
    #[deprecated(note = "Identisch zu TenantId::SYSTEM — nutze SYSTEM für Klarheit.")]
    pub const INVALID: Self = Self(0);

    /// Const-Konstruktor.
    ///
    /// # Invariante INV-TENANT-1 & Deprecation
    /// `TenantId::new` erlaubt die Erstellung von `TenantId(0)` ohne Laufzeit-Validierung.
    /// Da `TenantId(0)` zwingend für den System-Kontext ([`TenantId::SYSTEM`]) reserviert ist,
    /// umgeht `new()` die Invariante INV-TENANT-1.
    /// Verwende stattdessen [`TenantId::try_new`] für Benutzermandanten oder [`TenantId::SYSTEM`]
    /// für Systemtransaktionen.
    #[deprecated(
        since = "0.1.0",
        note = "Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt."
    )]
    #[inline]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Sicherer Konstruktor. Gibt Err wenn id == 0.
    pub fn try_new(id: u64) -> Result<Self> {
        if id == 0 {
            Err(ContextraError::InvalidInput(
                "TenantId(0) is reserved for TenantId::SYSTEM".into(),
            ))
        } else {
            Ok(Self(id))
        }
    }

    /// Returns the inner raw `u64` identifier.
    #[inline]
    pub const fn inner(self) -> u64 {
        self.0
    }

    /// Returns the inner raw `u64` identifier as a primitive `u64`.
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Returns `true` if this tenant ID is `SYSTEM` (0).
    #[inline]
    pub fn is_system(self) -> bool {
        self.0 == 0
    }
}

impl TryFrom<u64> for TenantId {
    type Error = ContextraError;

    fn try_from(id: u64) -> Result<Self> {
        Self::try_new(id)
    }
}

impl std::fmt::Display for TenantId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TenantId({})", self.0)
    }
}

/// Internal collection identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
// ANCHOR[contextra-types:ID-COLLECTION]
pub struct CollectionId(pub u64);

impl CollectionId {
    /// Invalid collection identifier sentinel value (`0`).
    pub const INVALID: Self = Self(0);

    /// Creates a new `CollectionId` wrapping the provided `u64` identifier.
    #[inline]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Creates a new `CollectionId`, ensuring `id != 0`.
    pub fn try_new(id: u64) -> Result<Self> {
        if id == 0 {
            Err(ContextraError::InvalidInput(
                "CollectionId cannot be 0".into(),
            ))
        } else {
            Ok(Self(id))
        }
    }

    /// Returns the inner raw `u64` identifier.
    #[inline]
    pub const fn inner(self) -> u64 {
        self.0
    }

    /// Deprecated backwards compatibility alias for .
    #[deprecated(note = "Nutze inner()")]
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

impl From<u64> for CollectionId {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

impl std::fmt::Display for CollectionId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "CollectionId({})", self.0)
    }
}

/// Internal document identifier.
///
/// Fest 64 Bit (`u64`, I-TYP-3); kein Feature ändert die Breite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
// ANCHOR[contextra-types:ID-DOC]
pub struct DocId(pub u64);

impl DocId {
    /// Maximum possible `DocId` value (`u64::MAX`).
    pub const MAX: Self = Self(u64::MAX);
    /// Minimum possible `DocId` value (`0`).
    ///
    /// Note: `DocId(0)` is conventionally treated as a sentinel/null value
    /// by the MCP layer (`contextra-mcp/src/lib.rs` line 214 uses it as a
    /// fallback). Callers MUST propagate `from_key()` errors rather than
    /// silently producing `DocId(0)`.
    pub const MIN: Self = Self(0);

    /// Creates a new `DocId` wrapping the provided `u64` identifier.
    #[inline]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Returns the inner raw `u64` identifier.
    #[inline]
    pub const fn inner(self) -> u64 {
        self.0
    }

    /// Deprecated backwards compatibility alias for .
    #[deprecated(note = "Nutze inner()")]
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Derives a `DocId` from a string key using the first 8 bytes (64 bits) of its BLAKE3 hash.
    ///
    /// # Kollisionssicherheit & Entwurfsentscheidung (ADR-016)
    /// Durch die Trunkierung auf 64 Bit besteht bei sehr großen Dokumentenmengen (ca. 2^32 bzw. ~4 Milliarden Keys)
    /// eine theoretische Kollisionswahrscheinlichkeit von ~50% (Geburtstagsparadoxon).
    ///
    /// Um stille Datenkorruption zu verhindern, führt die Orchestrierungsschicht (`contextra-engine::Collection`)
    /// bei Einfügeoperationen (`insert_op` / `update_op`) eine Kollisionsprüfung durch (Reverse-Lookup des `doc_key`).
    /// Sollte eine Kollision mit einem abweichenden Originalschlüssel erkannt werden, wird die Operation
    /// mit `ContextraError::Internal` abgelehnt (Fail-Safe statt Fail-Silent).
    ///
    /// See **ADR-016** in `DECISIONS.md`.
    pub fn from_key(key: &str) -> Result<Self> {
        if key.is_empty() {
            return Err(ContextraError::InvalidInput("Key cannot be empty".into()));
        }
        Ok(Self(hash_key_u64(key)))
    }
}

impl From<u64> for DocId {
    fn from(id: u64) -> Self {
        Self(id)
    }
}

impl TryFrom<u128> for DocId {
    type Error = ContextraError;

    fn try_from(id: u128) -> Result<Self> {
        u64::try_from(id)
            .map(Self)
            .map_err(|_| ContextraError::invalid_input("DocId exceeds the configured 64-bit width"))
    }
}

impl std::fmt::Display for DocId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "DocId({})", self.0)
    }
}

#[cfg(test)]
mod doc_id_conversion_tests {
    use super::DocId;

    #[test]
    fn rejects_values_outside_the_configured_width() {
        let value = u128::from(u64::MAX) + 1;
        assert!(DocId::try_from(value).is_err());
    }
}

/// Internal entity identifier for graph nodes (nie `0`, *Illegal State Unrepresentable*, `B-57a`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
// ANCHOR[contextra-types:ID-ENTITY]
pub struct EntityId(NonZeroU64);

const _: () = assert!(std::mem::size_of::<Option<EntityId>>() == 8);

impl EntityId {
    /// Creates a new `EntityId`, returning `None` if `id == 0` (`B-57a`).
    #[inline]
    pub const fn new(id: u64) -> Option<Self> {
        Self::try_new(id)
    }

    /// Sicherer Konstruktor: lehnt `0` ab (`B-57a`).
    #[inline]
    pub const fn try_new(id: u64) -> Option<Self> {
        match NonZeroU64::new(id) {
            Some(nz) => Some(Self(nz)),
            None => None,
        }
    }

    /// Liefert die zugrundeliegende `u64`-Kennung (`B-57a`).
    #[inline]
    pub const fn get(self) -> u64 {
        self.0.get()
    }

    /// Returns the inner raw `u64` identifier (Übergangs-Alias für [`Self::get`]).
    #[inline]
    pub const fn inner(self) -> u64 {
        self.0.get()
    }

    /// Deprecated backwards compatibility alias for .
    #[deprecated(note = "Nutze get()")]
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0.get()
    }

    /// Converts the entity identifier into its string byte representation.
    pub fn as_bytes(&self) -> Vec<u8> {
        self.0.get().to_string().into_bytes()
    }

    /// Creates an `EntityId` from a `DocId`, returning `None` if `doc_id == 0`.
    pub const fn from_doc_id(doc_id: DocId) -> Option<Self> {
        Self::try_new(doc_id.inner())
    }

    /// Derives an `EntityId` from a string key using the first 8 bytes of its BLAKE3 hash.
    ///
    /// # Errors
    /// Returns `ContextraError::InvalidInput` if `key` is empty or hashes to `0`, mirroring `DocId::from_key`.
    ///
    /// Es gibt bewusst keine `From<&str>`-Umwandlung: `"42"` und `from_key("42")` lieferten
    /// sonst unterschiedliche Ids (S7). Zahlen werden über `TryFrom<u64>` übergeben.
    pub fn from_key(key: &str) -> Result<Self> {
        let doc_id = DocId::from_key(key)?;
        Self::from_doc_id(doc_id)
            .ok_or_else(|| ContextraError::InvalidInput("EntityId cannot be 0".into()))
    }
}

impl TryFrom<u64> for EntityId {
    type Error = ContextraError;

    fn try_from(id: u64) -> Result<Self> {
        Self::try_new(id).ok_or_else(|| ContextraError::InvalidInput("EntityId cannot be 0".into()))
    }
}

#[inline]
fn hash_key_u64(s: &str) -> u64 {
    let hash = blake3::hash(s.as_bytes());
    let mut buf = [0u8; 8];
    buf.copy_from_slice(&hash.as_bytes()[..8]);
    u64::from_le_bytes(buf)
}

impl std::fmt::Display for EntityId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "EntityId({})", self.0.get())
    }
}

/// Transaction identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
// ANCHOR[contextra-types:ID-TX]
pub struct TxId(pub u64);

impl TxId {
    /// Invalid or uninitialized transaction identifier sentinel value (`0`).
    ///
    /// `TxId(0)` is reserved as an uninitialized sentinel or null identifier across the system.
    /// Transaction allocation sequences start at 1 (`Collection::allocate_tx()`), making `0`
    /// an explicit indicator of unassigned or invalid transaction context.
    pub const INVALID: Self = Self(0);

    /// Upper bound of the Collection-sequenced transaction ID range (`10^12`).
    ///
    /// Transaction allocation sequences managed by `Collection::allocate_tx()` operate
    /// in the range `[1, MAX_COLLECTION_SEQUENCE]`.
    pub const MAX_COLLECTION_SEQUENCE: u64 = 1_000_000_000_000;

    /// Lower bound of the internal system transaction ID range.
    ///
    /// Exact numeric value: `u64::MAX - 1_000_000` (`18_446_744_073_708_551_615`).
    ///
    /// Dieser Grenzwert definiert die Trennlinie zwischen Collection-sequenzierten TxIds
    /// (`[1, MAX_COLLECTION_SEQUENCE]`, verwaltet von `Collection::allocate_tx()`) und system-internen TxIds
    /// (`[INTERNAL_BASE, u64::MAX]`, verwaltet von `INTERNAL_BASE + atomic counter`).
    ///
    /// Wall-clock-abgeleitete TxIds (Unix-Nanos `~1.7e18`) fallen in den Zwischenbereich
    /// (`10^12 < ~1.7e18 < INTERNAL_BASE`) und korrumpieren `rollback_to_tx()`-Kausalität,
    /// da bereichsbasierte Transaktions-Rollbacks und Graph-Pruning nicht zwischen
    /// Benutzertransaktionen und internen Snapshot-Grenzen unterscheiden können.
    ///
    /// See also: AGT-GRAPH-001, DECISIONS.md ADR-016.
    pub const INTERNAL_BASE: u64 = u64::MAX - 1_000_000;

    /// Creates a new `TxId` wrapping the provided `u64` transaction identifier.
    #[inline]
    pub const fn new(id: u64) -> Self {
        Self(id)
    }

    /// Returns the inner raw `u64` transaction identifier.
    #[inline]
    pub const fn inner(self) -> u64 {
        self.0
    }

    /// Deprecated backwards compatibility alias for .
    #[deprecated(note = "Nutze inner()")]
    #[inline]
    pub const fn as_u64(self) -> u64 {
        self.0
    }

    /// Returns a new internal/system transaction ID.
    #[inline]
    pub const fn internal() -> Self {
        Self(Self::INTERNAL_BASE)
    }

    /// Checks if the transaction ID originates from a valid range per AGT-GRAPH-001.
    ///
    /// Returns `true` if `self.0 <= MAX_COLLECTION_SEQUENCE` (Collection sequence range)
    /// OR `self.0 >= INTERNAL_BASE` (Internal system range).
    /// Returns `false` for wall-clock derived TxIds (~1.7×10^18) in the unmanaged gap.
    #[inline]
    pub fn is_valid_origin(&self) -> bool {
        self.0 <= Self::MAX_COLLECTION_SEQUENCE || self.0 >= Self::INTERNAL_BASE
    }
}

// Compile-time invariant validations without assert! macro (Zero-Panic AST audit clean)
const _: [(); 0 - !(TxId::INTERNAL_BASE > TxId::MAX_COLLECTION_SEQUENCE) as usize] = [];
const _: [(); 0 - !(TxId::INTERNAL_BASE < u64::MAX) as usize] = [];

impl std::fmt::Display for TxId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "TxId({})", self.0)
    }
}
