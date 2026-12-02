//! Injizierte Umgebungs-Quelle des Prompt-Injection-Guards (P28).
//! Keine Dateisystem-Schreibzugriffe; nur gesetzt / ungesetzt / ungültig.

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
    let guard = PromptInjectionGuard::from_source(&env_of(&[]));
    assert_eq!(guard.policy(), QuarantinePolicy::Strict);
    assert_eq!(
        guard.patterns(),
        PromptInjectionGuard::default_patterns().as_slice()
    );
}

#[test]
fn guard_env_policy_flag_only_is_applied() {
    let env = env_of(&[("CONTEXTRA_MCP_QUARANTINE_POLICY", "flag_only")]);
    let guard = PromptInjectionGuard::from_source(&env);
    assert_eq!(guard.policy(), QuarantinePolicy::FlagOnly);
}

#[test]
fn guard_env_missing_injection_config_file_falls_back_to_defaults() {
    let env = env_of(&[(
        "CONTEXTRA_MCP_INJECTION_CONFIG",
        "/nonexistent/contextra-injection-config-does-not-exist.json",
    )]);
    let guard = PromptInjectionGuard::from_source(&env);
    assert_eq!(
        guard.patterns(),
        PromptInjectionGuard::default_patterns().as_slice()
    );
}

#[test]
fn guard_env_missing_patterns_file_is_ignored() {
    let env = env_of(&[(
        "CONTEXTRA_MCP_PATTERNS_FILE",
        "/nonexistent/contextra-patterns-do-not-exist.json",
    )]);
    let guard = PromptInjectionGuard::from_source(&env);
    assert_eq!(
        guard.patterns(),
        PromptInjectionGuard::default_patterns().as_slice()
    );
}
