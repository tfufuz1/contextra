//! # Reservierte Metadaten-Schlüssel (`metadata`)
//!
//! Schlüssel mit dem Präfix `_ctx.` gehören Contextra selbst (`D-195`, `D-188`).
//! Allgemeine Schreibwege lehnen sie ab; die Konstante ist die einzige Quelle
//! für das Präfix.

/// Reserviertes Präfix für Metadaten-Schlüssel, die Contextra selbst gehören (`D-195`).
///
/// Allgemeine Schreibwege lehnen Schlüssel mit diesem Präfix ab (`B-702` in `contextra-engine`).
/// Diese Konstante ist die einzige Quelle des Präfixes.
pub const RESERVED_METADATA_PREFIX: &str = "_ctx.";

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
