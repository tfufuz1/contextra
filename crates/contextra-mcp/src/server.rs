use crate::io::{read_line_bounded, MAX_RPC_BYTES};
use crate::prompt_injection::PromptInjectionGuard;
use crate::protocol::JsonRpcResponse;
use crate::sandbox::{McpSandbox, SandboxPolicy};
use crate::validation::is_write_allowed_by_env;
use contextra::Contextra;
use contextra_ports::{Clock, EmbeddingProvider, SystemClock};
use contextra_types::{ContextraError, TenantId};
use serde_json::Value;
use std::sync::Arc;
use tokio::io::{AsyncWriteExt, BufReader};

pub struct McpServer {
    pub db: Arc<Contextra>,
    pub embedder: Arc<dyn EmbeddingProvider>,
    pub sandbox: Arc<McpSandbox>,
    pub injection_guard: Arc<PromptInjectionGuard>,
    pub tenant_id: Option<TenantId>,
    /// Erase tools are opt-in and default to disabled.
    pub allow_erase: bool,
    pub(crate) fingerprint: Option<Vec<u8>>,
    pub(crate) clock: Arc<dyn Clock>,
    pub(crate) backfill_state: tokio::sync::Mutex<crate::degraded::BackfillState>,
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
        // Vor dem Aufbau: Eine unbrauchbare Schutzkonfiguration darf den Start nicht überstehen.
        let guard = PromptInjectionGuard::from_env()
            .map_err(|e| ContextraError::InvalidInput(e.into_boxed_str()))?;
        Ok(
            Self::with_sandbox(db, embedder, Arc::new(McpSandbox::new(policy)))
                .with_injection_guard(Arc::new(guard)),
        )
    }

    /// Baut den Server mit den Standardmustern des Injection-Guards; die Umgebung liest
    /// nur [`Self::with_write_permission`].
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
            injection_guard: Arc::new(PromptInjectionGuard::default()),
            tenant_id,
            fingerprint: None,
            allow_erase: false,
            clock: Arc::new(SystemClock::new()),
            backfill_state: tokio::sync::Mutex::new(crate::degraded::BackfillState::default()),
        }
    }

    /// Überschreibt die Uhr (u. a. für deterministische Backoff-Tests).
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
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
    pub async fn run_stdio(
        self: Arc<Self>,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let reader = BufReader::new(tokio::io::stdin());
        self.run_io(reader, tokio::io::stdout()).await
    }

    /// Lese-/Schreibschleife über beliebige Ströme; `run_stdio` ruft sie mit stdin/stdout auf.
    pub(crate) async fn run_io<R, W>(
        self: Arc<Self>,
        mut reader: R,
        mut stdout: W,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        R: tokio::io::AsyncBufRead + Unpin,
        W: tokio::io::AsyncWrite + Unpin,
    {
        let mut line_buf = String::new();

        loop {
            // Kein Leerlauf-Timeout (MC-1): ein stiller Client beendet den Server nicht.
            // Das Ende kommt nur über EOF oder einen Lesefehler.
            let read_line_res = read_line_bounded(&mut reader, &mut line_buf, MAX_RPC_BYTES).await;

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
