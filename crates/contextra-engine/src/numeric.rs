//! # Modul: numeric.rs (crate-intern)
//!
//! **Zweck:** Explizite, dokumentierte Zahlenkonvertierungen an Stellen, an denen `as`
//! sonst still abschneidet oder das Vorzeichen verliert. Jede Funktion ist wertgleich
//! zum bisherigen `as`-Verhalten; es ändert sich ausschließlich die Lesbarkeit der Absicht.
//!
//! **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3), nicht öffentlich.

use std::time::Duration;

/// Wandelt `f64` nach `usize` mit der Semantik von `as`: NaN und Werte `<= 0` ergeben `0`,
/// Werte oberhalb von `usize::MAX` sättigen auf `usize::MAX`.
///
/// `f64` besitzt keine `TryFrom`-Konvertierung; die Bereichsprüfung steht daher vor dem Cast.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "f64 hat kein TryFrom; der Bereich wird vor dem Cast explizit geprüft und gesättigt"
)]
pub(crate) fn f64_to_usize_saturating(value: f64) -> usize {
    if value.is_nan() || value <= 0.0 {
        0
    } else if value >= usize::MAX as f64 {
        usize::MAX
    } else {
        value as usize
    }
}

/// Rundet `f64` auf `f32` (IEEE-754, nächster Wert). Präzisionsverlust ist für die
/// verwendeten Statistik- und Gewichtungswerte beabsichtigt; Überlauf ergibt `±inf` wie bisher.
#[expect(
    clippy::cast_possible_truncation,
    reason = "Präzisionsverlust f64->f32 ist für Statistik-/Gewichtungswerte beabsichtigt"
)]
pub(crate) fn f64_to_f32_rounded(value: f64) -> f32 {
    value as f32
}

/// Nanosekunden einer `Duration` als `u64`; Werte oberhalb von `u64::MAX` (ca. 584 Jahre) sättigen.
pub(crate) fn duration_nanos_u64(duration: Duration) -> u64 {
    u64::try_from(duration.as_nanos()).unwrap_or(u64::MAX)
}

/// Millisekunden einer `Duration` als `u64`; Werte oberhalb von `u64::MAX` sättigen.
pub(crate) fn duration_millis_u64(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}
