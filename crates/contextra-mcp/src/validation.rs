use crate::env_source::{process_env_snapshot, EnvSource};
use crate::protocol::McpError;

/// Checks whether database write access is explicitly enabled via environment variable `CONTEXTRA_MCP_ALLOW_WRITE`.
pub fn is_write_allowed_by_env() -> bool {
    write_allowed_from_source(&process_env_snapshot())
}

/// Entscheidet die Schreib-Freigabe anhand einer injizierten Umgebungs-Quelle.
pub(crate) fn write_allowed_from_source(env: &dyn EnvSource) -> bool {
    env.var("CONTEXTRA_MCP_ALLOW_WRITE")
        .map(|v| {
            let s = v.trim().to_lowercase();
            s == "1" || s == "true" || s == "yes"
        })
        .unwrap_or(false)
}

/// MCP-Server mit stdio-Transport (JSON-RPC 2.0).
///
/// stdout ist dem Protokoll vorbehalten — Logs gehen ausschließlich nach stderr.
pub fn validate_collection_name(name: &str) -> Result<(), McpError> {
    if name.trim().is_empty() || name.len() > 256 {
        return Err(McpError::invalid_params(format!(
            "Invalid collection name length: {}",
            name.len()
        )));
    }
    if name.contains('\0') || name.contains(':') || name.contains('/') {
        return Err(McpError::invalid_params(format!(
            "Collection name '{name}' contains forbidden characters"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod write_env_tests {
    use super::write_allowed_from_source;
    use std::collections::BTreeMap;

    fn env_of(value: Option<&str>) -> BTreeMap<String, String> {
        value
            .map(|v| ("CONTEXTRA_MCP_ALLOW_WRITE".to_string(), v.to_string()))
            .into_iter()
            .collect()
    }

    #[test]
    fn write_env_set_truthy_values_enable_write() {
        assert!(write_allowed_from_source(&env_of(Some("1"))));
        assert!(write_allowed_from_source(&env_of(Some(" TRUE "))));
        assert!(write_allowed_from_source(&env_of(Some("yes"))));
    }

    #[test]
    fn write_env_unset_disables_write() {
        assert!(!write_allowed_from_source(&env_of(None)));
    }

    #[test]
    fn write_env_invalid_value_fails_closed() {
        assert!(!write_allowed_from_source(&env_of(Some("maybe"))));
        assert!(!write_allowed_from_source(&env_of(Some("0"))));
    }
}
