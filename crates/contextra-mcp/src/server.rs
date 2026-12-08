use crate::env_source::{process_env_snapshot, EnvSource};
use crate::io::{read_line_bounded, MAX_RPC_BYTES};
use crate::prompt_injection::PromptInjectionGuard;
use crate::protocol::JsonRpcResponse;
use crate::sandbox::{McpSandbox, SandboxPolicy};
use crate::validation::is_write_allowed_by_env;
use contextra::Contextra;
use contextra_ports::EmbeddingProvider;
use contextra_types::{ContextraError, TenantId};
use serde_json::Value;
use std::sync::Arc;
use tokio::io::{AsyncWriteExt, BufReader};

/// Leerlauf-Timeout des stdio-Loops in Sekunden (Default 30) aus injizierter Quelle.
#[expect(
    clippy::disallowed_methods,
    reason = "D-93/none-is-meaning: Fehler bzw. leerer Kanal bedeutet hier fachlich „kein Wert“"
)]
fn idle_timeout_secs(env: &dyn EnvSource) -> u64 {
    env.var("CONTEXTRA_MCP_IDLE_TIMEOUT_SECS")
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(30)
}

pub struct McpServer {
    pub db: Arc<Contextra>,
    pub embedder: Arc<dyn EmbeddingProvider>,
    pub sandbox: Arc<McpSandbox>,
    pub injection_guard: Arc<PromptInjectionGuard>,
    pub tenant_id: Option<TenantId>,
    /// Erase tools are opt-in and default to disabled.
    pub allow_erase: bool,
    pub(crate) fingerprint: Option<contextra::EmbeddingFingerprint>,
}

impl McpServer {
    pub fn new(
        db: Arc<Contextra>,
        embedder: Arc<dyn EmbeddingProvider>,
    ) -> Result<Self, ContextraError> {
        Self::with_write_permission(db, embedder, is_write_allowed_by_env())
    }

    pub fn with_write_permission(
        db: Arc<Contextra>,
        embedder: Arc<dyn EmbeddingProvider>,
        allow_db_writes: bool,
    ) -> Result<Self, ContextraError> {
        let policy = SandboxPolicy {
            allow_db_reads: true,
            allow_db_writes,
            allow_code_execution: false,
            allow_cloud_egress: false,
            max_execution_ms: 5_000,
        };
        // Die Signatur bleibt `Result` (stabile API für `contextra-cli`); der Aufbau selbst
        // ist seit dem Rückbau des Volatile-Speichers (`WP-01`) infallibel.
        Ok(Self::with_sandbox(
            db,
            embedder,
            Arc::new(McpSandbox::new(policy)),
        ))
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "D-93/none-is-meaning: Fehler bzw. leerer Kanal bedeutet hier fachlich „kein Wert“"
    )]
    pub fn with_sandbox(
        db: Arc<Contextra>,
        embedder: Arc<dyn EmbeddingProvider>,
        sandbox: Arc<McpSandbox>,
    ) -> Self {
        let tenant_id = TenantId::try_new(1).ok();
        Self {
            db,
            embedder,
            sandbox,
            injection_guard: Arc::new(PromptInjectionGuard::from_env()),
            tenant_id,
            fingerprint: None,
            allow_erase: false,
        }
    }

    pub fn with_tenant_id(mut self, tenant_id: Option<TenantId>) -> Self {
        self.tenant_id = tenant_id;
        self
    }

    /// Enables the destructive erase tools for this server instance.
    pub fn with_erase_enabled(mut self, enabled: bool) -> Self {
        self.allow_erase = enabled;
        self
    }

    pub fn with_injection_guard(mut self, injection_guard: Arc<PromptInjectionGuard>) -> Self {
        self.injection_guard = injection_guard;
        self
    }

    /// Startet den MCP stdio-Loop.
    ///
    /// Liest zeilenweise von stdin, dispatcht JSON-RPC-Requests und schreibt
    /// Antworten als einzelne JSON-Zeile nach stdout.
    /// Der Loop endet, wenn stdin geschlossen wird (EOF).
    pub async fn run_stdio(self: Arc<Self>) -> Result<(), Box<dyn std::error::Error>> {
        let stdin = tokio::io::stdin();
        let mut stdout = tokio::io::stdout();
        let mut reader = BufReader::new(stdin);
        let mut line_buf = String::new();
        let timeout_secs = idle_timeout_secs(&process_env_snapshot());
        let timeout_duration = std::time::Duration::from_secs(timeout_secs);

        loop {
            let read_res = tokio::time::timeout(
                timeout_duration,
                read_line_bounded(&mut reader, &mut line_buf, MAX_RPC_BYTES),
            )
            .await;

            let read_line_res = match read_res {
                Ok(res) => res,
                Err(_) => {
                    tracing::warn!("stdio read timeout after {timeout_duration:?} inactivity");
                    return Err("stdio idle timeout".into());
                }
            };

            match read_line_res {
                Ok(0) => break, // EOF
                Ok(_) => {
                    let trimmed = line_buf.trim();
                    if trimmed.is_empty() {
                        continue;
                    }

                    let response_opt = match serde_json::from_str::<Value>(trimmed) {
                        Ok(val) => self.handle_value(val).await,
                        Err(e) => Some(crate::server_dispatch::response_value(
                            JsonRpcResponse::err(None, -32700, format!("Parse error: {e}")),
                        )),
                    };

                    if let Some(resp) = response_opt {
                        // MCP-Protokoll: eine JSON-Antwort pro Zeile, abgeschlossen mit '\n'.
                        let mut out = serde_json::to_string(&resp)?;
                        out.push('\n');
                        stdout.write_all(out.as_bytes()).await?;
                        stdout.flush().await?;
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
                    let response = JsonRpcResponse::err(None, -32700, format!("Parse error: {e}"));
                    let mut out = serde_json::to_string(&response)?;
                    out.push('\n');
                    stdout.write_all(out.as_bytes()).await?;
                    stdout.flush().await?;
                }
                Err(e) => return Err(Box::new(e)),
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod idle_timeout_tests {
    use super::idle_timeout_secs;
    use std::collections::BTreeMap;

    fn env_of(value: Option<&str>) -> BTreeMap<String, String> {
        value
            .map(|v| ("CONTEXTRA_MCP_IDLE_TIMEOUT_SECS".to_string(), v.to_string()))
            .into_iter()
            .collect()
    }

    #[test]
    fn idle_timeout_set_is_parsed() {
        assert_eq!(idle_timeout_secs(&env_of(Some(" 5 "))), 5);
    }

    #[test]
    fn idle_timeout_unset_defaults_to_30() {
        assert_eq!(idle_timeout_secs(&env_of(None)), 30);
    }

    #[test]
    fn idle_timeout_invalid_defaults_to_30() {
        assert_eq!(idle_timeout_secs(&env_of(Some("-1"))), 30);
        assert_eq!(idle_timeout_secs(&env_of(Some("abc"))), 30);
    }
}
