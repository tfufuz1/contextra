//! # Reservierte Metadaten-Schlüssel (`metadata`)
//!
//! Schlüssel mit dem Präfix `_ctx.` gehören Contextra selbst (`D-195`, `D-188`).
//! Allgemeine Schreibwege lehnen sie ab; die Konstante ist die einzige Quelle
//! für das Präfix und für alle Feldnamen (`B-47a`).

/// Reserviertes Präfix für Metadaten-Schlüssel, die Contextra selbst gehören (`D-195`).
///
/// Allgemeine Schreibwege lehnen Schlüssel mit diesem Präfix ab (`B-702` in `contextra-engine`).
/// Diese Konstante ist die einzige Quelle des Präfixes.
pub const RESERVED_METADATA_PREFIX: &str = "_ctx.";

/// Art eines Datensatzes; Werte in den `RECORD_KIND_*`-Konstanten.
pub const CTX_RECORD_KIND: &str = "_ctx.record_kind";
/// `Origin::source_kind`.
pub const CTX_SOURCE_KIND: &str = "_ctx.source_kind";
/// `Origin::source_id`.
pub const CTX_SOURCE_ID: &str = "_ctx.source_id";
/// `Origin::trust`.
pub const CTX_TRUST: &str = "_ctx.trust";
/// `Observation::memory_type`.
pub const CTX_MEMORY_TYPE: &str = "_ctx.memory_type";
/// `Observation::place`.
pub const CTX_PLACE: &str = "_ctx.place";
/// `Observation::mission`.
pub const CTX_MISSION: &str = "_ctx.mission";
/// `Observation::pinned` (`RetentionPin`, `D-189`).
pub const CTX_PINNED: &str = "_ctx.pinned";
/// `Origin::clock_id`, 32 Hex-Zeichen.
pub const CTX_CLOCK_ID: &str = "_ctx.clock_id";
/// `Origin::clock_kind`.
pub const CTX_CLOCK_KIND: &str = "_ctx.clock_kind";
/// `Origin::boot_epoch`.
pub const CTX_BOOT_EPOCH: &str = "_ctx.boot_epoch";
/// `Origin::mono_ns`.
pub const CTX_MONO_NS: &str = "_ctx.mono_ns";
/// `Origin::wall_ns`.
pub const CTX_WALL_NS: &str = "_ctx.wall_ns";
/// `Origin::confidence`.
pub const CTX_CONFIDENCE: &str = "_ctx.confidence";
/// Zeitkorrektur eines `clock_offset`-Datensatzes (`D-188` Nr. 6).
pub const CTX_WALL_OFFSET_NS: &str = "_ctx.wall_offset_ns";
/// Ziel eines `attestation`-Datensatzes (`D-188` Nr. 7).
pub const CTX_TARGET_DOC_KEY: &str = "_ctx.target_doc_key";
/// Urheber eines `attestation`-Datensatzes.
pub const CTX_ATTESTED_BY: &str = "_ctx.attested_by";
/// Chunk-gebundene Relationen (`D-202`).
pub const CTX_RELATIONS: &str = "_ctx.relations";

/// Alle reservierten Feldnamen.
pub const CTX_FIELD_NAMES: [&str; 18] = [
    CTX_RECORD_KIND,
    CTX_SOURCE_KIND,
    CTX_SOURCE_ID,
    CTX_TRUST,
    CTX_MEMORY_TYPE,
    CTX_PLACE,
    CTX_MISSION,
    CTX_PINNED,
    CTX_CLOCK_ID,
    CTX_CLOCK_KIND,
    CTX_BOOT_EPOCH,
    CTX_MONO_NS,
    CTX_WALL_NS,
    CTX_CONFIDENCE,
    CTX_WALL_OFFSET_NS,
    CTX_TARGET_DOC_KEY,
    CTX_ATTESTED_BY,
    CTX_RELATIONS,
];

/// `_ctx.record_kind` einer Beobachtung.
pub const RECORD_KIND_OBSERVATION: &str = "observation";
/// `_ctx.record_kind` einer Zeitkorrektur.
pub const RECORD_KIND_CLOCK_OFFSET: &str = "clock_offset";
/// `_ctx.record_kind` einer Bestätigung.
pub const RECORD_KIND_ATTESTATION: &str = "attestation";

/// Prüft, ob ein Metadaten-Schlüssel im reservierten Bereich `_ctx.` liegt.
#[must_use]
pub fn is_reserved_metadata_key(key: &str) -> bool {
    key.starts_with(RESERVED_METADATA_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn praefix_ist_ctx_punkt() {
        assert_eq!(RESERVED_METADATA_PREFIX, "_ctx.");
    }

    #[test]
    fn reservierte_schluessel_werden_erkannt() {
        assert!(is_reserved_metadata_key("_ctx.record_kind"));
        assert!(is_reserved_metadata_key("_ctx."));
    }

    #[test]
    fn andere_schluessel_sind_frei() {
        assert!(!is_reserved_metadata_key("ctx.record_kind"));
        assert!(!is_reserved_metadata_key("_ctx"));
        assert!(!is_reserved_metadata_key("x_ctx.a"));
        assert!(!is_reserved_metadata_key(""));
    }
}
