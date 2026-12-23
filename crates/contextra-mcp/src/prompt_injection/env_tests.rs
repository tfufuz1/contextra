//! Injizierte Umgebungs-Quelle des Prompt-Injection-Guards (P28).
//! Gesetzt / ungesetzt / ungültig. Eine benannte, aber unbrauchbare Datei ist ein Fehler (B-805).
#![allow(clippy::expect_used)]

use super::guard::PromptInjectionGuard;
use super::policy::QuarantinePolicy;
use std::collections::BTreeMap;

fn env_of(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

#[test]
fn guard_env_unset_uses_strict_policy_and_default_patterns() {
    let guard = PromptInjectionGuard::from_source(&env_of(&[])).expect("ohne Variablen");
    assert_eq!(guard.policy(), QuarantinePolicy::Strict);
    assert_eq!(
        guard.patterns(),
        PromptInjectionGuard::default_patterns().as_slice()
    );
}

#[test]
fn guard_env_policy_flag_only_is_applied() {
    let env = env_of(&[("CONTEXTRA_MCP_QUARANTINE_POLICY", "flag_only")]);
    let guard = PromptInjectionGuard::from_source(&env).expect("nur Policy");
    assert_eq!(guard.policy(), QuarantinePolicy::FlagOnly);
}

fn file_with(content: &str) -> tempfile::NamedTempFile {
    let file = tempfile::NamedTempFile::new().expect("Testdatei");
    std::fs::write(file.path(), content).expect("Testdatei schreiben");
    file
}

fn assert_rejected(variable: &str, path: &str) {
    let result = PromptInjectionGuard::from_source(&env_of(&[(variable, path)]));
    let error = result.expect_err("Start mit Standardmustern wäre eine stille Abschwächung");
    assert!(
        error.contains(path),
        "Fehler nennt die Datei nicht: {error}"
    );
}

#[test]
fn guard_env_unreadable_or_invalid_config_is_an_error() {
    let variable = "CONTEXTRA_MCP_INJECTION_CONFIG";
    assert_rejected(variable, "/nonexistent/contextra-injection.json");
    for content in ["{kein json", r#"{"custom_pattern": ["tippfehler"]}"#] {
        let file = file_with(content);
        assert_rejected(variable, &file.path().to_string_lossy());
    }
}

#[test]
fn guard_env_unreadable_or_invalid_patterns_file_is_an_error() {
    let variable = "CONTEXTRA_MCP_PATTERNS_FILE";
    assert_rejected(variable, "/nonexistent/contextra-patterns.json");
    let file = file_with(r#"{"keine": "liste"}"#);
    assert_rejected(variable, &file.path().to_string_lossy());
}

#[test]
fn guard_env_patterns_file_also_applies_with_config_file() {
    let config = file_with(r#"{"policy": "flag_only", "custom_patterns": ["aus konfig"]}"#);
    let patterns = file_with(r#"["aus musterdatei"]"#);
    let env = env_of(&[
        (
            "CONTEXTRA_MCP_INJECTION_CONFIG",
            &config.path().to_string_lossy(),
        ),
        (
            "CONTEXTRA_MCP_PATTERNS_FILE",
            &patterns.path().to_string_lossy(),
        ),
    ]);
    let guard = PromptInjectionGuard::from_source(&env).expect("beide Dateien gültig");
    assert_eq!(guard.policy(), QuarantinePolicy::FlagOnly);
    for pattern in ["aus konfig", "aus musterdatei"] {
        assert!(
            guard.patterns().iter().any(|p| p == pattern),
            "{pattern} fehlt"
        );
    }
}
