//! Hilfen für die Unit-Tests dieses Crates.

use std::io::Write;

/// Macht sichtbar, dass `test` den Pfad `path` auf diesem Rechner nicht ausführen konnte.
///
/// Schreibt direkt nach `stderr`: `eprintln!` hält libtest bei grünen Tests zurück, ein nicht
/// geprüfter Kernel sähe dann aus wie ein geprüfter. Steht `path` in der kommagetrennten Liste
/// `CONTEXTRA_SIMD_PFLICHT`, schlägt der Test fehl (für Läufe, die den Pfad prüfen müssen).
pub(crate) fn report_unchecked(test: &str, path: &str) {
    let line = format!("UNGEPRÜFT {test}: {path} (dieser Rechner kann den Pfad nicht ausführen)\n");
    assert!(
        std::io::stderr().write_all(line.as_bytes()).is_ok(),
        "stderr nicht beschreibbar"
    );
    #[allow(
        clippy::disallowed_methods,
        reason = "Testschalter, keine Produktionslogik"
    )]
    let required = std::env::var("CONTEXTRA_SIMD_PFLICHT").unwrap_or_default();
    assert!(
        !required.split(',').any(|p| p.trim() == path),
        "{path} ist Pflicht (CONTEXTRA_SIMD_PFLICHT), {test} konnte ihn nicht ausführen"
    );
}
