//! Injizierbare Umgebungs-Quelle (P28: Umgebungsvariablen nicht in Kernlogik).
//!
//! Konfigurations- und Entscheidungslogik erhält eine [`EnvSource`] als Parameter
//! und liest nie selbst. [`process_env_snapshot`] ist der einzige Lesepunkt des
//! Prozesses; er übernimmt nur UTF-8-Einträge, genau wie `std::env::var` es tat.

use std::collections::BTreeMap;
use std::ffi::OsString;

/// Abstrakte Quelle für Umgebungsvariablen. Test-Implementierung: `BTreeMap<String, String>`.
pub(crate) trait EnvSource {
    /// Liefert den Wert einer Variable; `None` bei fehlender oder nicht-UTF-8-Variable.
    fn var(&self, key: &str) -> Option<String>;
}

impl EnvSource for BTreeMap<String, String> {
    fn var(&self, key: &str) -> Option<String> {
        self.get(key).cloned()
    }
}

/// Deterministischer Snapshot des Prozess-Environments (nur UTF-8-Einträge).
#[expect(
    clippy::disallowed_methods,
    reason = "D-93/none-is-meaning: Fehler bzw. leerer Kanal bedeutet hier fachlich „kein Wert“"
)]
pub(crate) fn process_env_snapshot() -> BTreeMap<String, String> {
    std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .collect()
}

/// Eine gesetzte `CONTEXTRA_MCP_*`-Variable mit ungültigem UTF-8 gälte sonst als nicht
/// gesetzt, und der Server liefe mit schwächeren Vorgaben (`B-825`).
///
/// # Errors
/// Name der ersten betroffenen Variablen.
pub(crate) fn check_mcp_vars_utf8(
    mut vars: impl Iterator<Item = (OsString, OsString)>,
) -> Result<(), String> {
    match vars.find(|(key, value)| {
        key.to_string_lossy().starts_with("CONTEXTRA_MCP_") && value.to_str().is_none()
    }) {
        Some((key, _)) => Err(format!("{} ist kein gültiges UTF-8", key.to_string_lossy())),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[cfg(unix)]
    #[test]
    fn b825_nicht_utf8_wert_ist_ein_fehler() {
        use std::os::unix::ffi::OsStringExt;
        let kaputt = || OsString::from_vec(vec![0xff]);
        let eigen = [(OsString::from("CONTEXTRA_MCP_SECURITY_LOG"), kaputt())];
        let fremd = [(OsString::from("LANG"), kaputt())];
        assert!(check_mcp_vars_utf8(eigen.into_iter()).is_err());
        assert!(check_mcp_vars_utf8(fremd.into_iter()).is_ok());
    }

    #[test]
    fn btreemap_source_returns_set_value() {
        let env = map(&[("CONTEXTRA_X", "wert")]);
        assert_eq!(env.var("CONTEXTRA_X"), Some("wert".to_string()));
    }

    #[test]
    fn btreemap_source_returns_none_when_unset() {
        let env = map(&[]);
        assert_eq!(env.var("CONTEXTRA_X"), None);
    }
}
