use crate::io::{read_line_bounded, MAX_RPC_BYTES};
use crate::prompt_injection::PromptInjectionGuard;
use crate::protocol::JsonRpcResponse;
use crate::sandbox::{McpSandbox, SandboxPolicy};
use crate::validation::is_write_allowed_by_env;
use contextra::{Contextra, EraseStage, PurgeDeadline, PurgeSchedule};
use contextra_ports::{Clock, EmbeddingProvider, SystemClock};
use contextra_types::{ContextraError, TenantId};
use serde_json::Value;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncWriteExt, BufReader};

/// Größter Abstand, in dem der Server nachsieht, ob die Bereinigung fällig ist. Kürzer als
/// die halbe Löschfrist, weil die monotone Uhr im Ruhezustand des Geräts steht.
const PURGE_CHECK: Duration = Duration::from_secs(3600);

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
    pub(crate) purge_deadline: PurgeDeadline,
    pub(crate) backfill_state: tokio::sync::Mutex<crate::degraded::BackfillState>,
    /// Grund, aus dem der letzte Bereinigungslauf nicht vollständig war.
    pub(crate) purge_failure: tokio::sync::Mutex<Option<String>>,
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
            purge_deadline: PurgeDeadline::Base,
            backfill_state: tokio::sync::Mutex::new(crate::degraded::BackfillState::default()),
            purge_failure: tokio::sync::Mutex::new(None),
        }
    }

    /// Überschreibt die Uhr (u. a. für deterministische Backoff-Tests).
    #[must_use]
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = clock;
        self
    }

    /// Setzt die Löschfrist für den periodischen Bereinigungslauf (`B-812`, `INV-DELETE-5`).
    #[must_use]
    pub fn with_purge_deadline(mut self, deadline: PurgeDeadline) -> Self {
        self.purge_deadline = deadline;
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

    /// Gibt den Datenbank-Handle frei, damit der Aufrufer nach dem Beenden aller
    /// Hintergrundaufgaben `Contextra::close()` ausführen kann (`B-806`).
    #[must_use]
    pub fn into_db(self) -> Arc<Contextra> {
        self.db
    }

    /// Hält die Löschfrist (`INV-DELETE-5`), solange der Server läuft: Er hält die
    /// Verzeichnissperre, also kann nur er bereinigen, auch ohne Schreibfreigabe. Läuft bis
    /// zum Abbruch der Aufgabe.
    pub async fn run_purge_schedule(self: Arc<Self>) {
        let mut schedule = PurgeSchedule::with_clock(self.purge_deadline, self.clock.clone());
        let pause = schedule.interval().min(PURGE_CHECK);
        loop {
            self.purge_tick(&mut schedule).await;
            tokio::time::sleep(pause).await;
        }
    }

    /// Wie [`Self::run_purge_schedule`], endet aber geordnet, sobald `stop` auf `true` steht
    /// oder alle Sender geschlossen sind (`B-806`).
    pub async fn run_purge_schedule_until(
        self: Arc<Self>,
        mut stop: tokio::sync::watch::Receiver<bool>,
    ) {
        let mut schedule = PurgeSchedule::with_clock(self.purge_deadline, self.clock.clone());
        let pause = schedule.interval().min(PURGE_CHECK);
        loop {
            if *stop.borrow_and_update() {
                break;
            }
            self.purge_tick(&mut schedule).await;
            if *stop.borrow_and_update() {
                break;
            }
            tokio::select! {
                biased;
                res = stop.changed() => {
                    if res.is_err() || *stop.borrow_and_update() {
                        break;
                    }
                }
                () = tokio::time::sleep(pause) => {}
            }
        }
    }

    /// Ein Schritt von [`Self::run_purge_schedule`]. Ein Fehlschlag steht im Log und in
    /// `contextra_erase_status` (`purge_error`); der Lauf bleibt fällig.
    pub(crate) async fn purge_tick(&self, schedule: &mut PurgeSchedule) {
        let failure = match schedule.run_if_due(&self.db).await {
            Ok(None) => return,
            Ok(Some(report)) if report.stage == Some(EraseStage::Purged) => None,
            Ok(Some(report)) => Some(format!(
                "Bereinigung unvollständig: stage={:?} residue_hits={}",
                report.stage, report.occurrences
            )),
            Err(e) => Some(e.to_string()),
        };
        if let Some(why) = &failure {
            tracing::error!(error = %why, "Löschfrist: Bereinigung gescheitert");
        }
        *self.purge_failure.lock().await = failure;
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

    /// Wie [`Self::run_stdio`], endet aber geordnet, sobald `stop` fertig wird. Geprüft wird
    /// nur zwischen zwei Nachrichten: Ein laufender Auftrag wird zu Ende geführt und
    /// beantwortet.
    pub async fn run_stdio_until<S>(
        self: Arc<Self>,
        stop: S,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        S: std::future::Future<Output = ()>,
    {
        let reader = BufReader::new(tokio::io::stdin());
        self.run_io_until(reader, tokio::io::stdout(), stop).await
    }

    /// Lese-/Schreibschleife über beliebige Ströme; `run_stdio` ruft sie mit stdin/stdout auf.
    pub(crate) async fn run_io<R, W>(
        self: Arc<Self>,
        reader: R,
        stdout: W,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        R: tokio::io::AsyncBufRead + Unpin,
        W: tokio::io::AsyncWrite + Unpin,
    {
        self.run_io_until(reader, stdout, std::future::pending())
            .await
    }

    pub(crate) async fn run_io_until<R, W, S>(
        self: Arc<Self>,
        mut reader: R,
        mut stdout: W,
        stop: S,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>
    where
        R: tokio::io::AsyncBufRead + Unpin,
        W: tokio::io::AsyncWrite + Unpin,
        S: std::future::Future<Output = ()>,
    {
        let mut line_buf = String::new();
        let mut stop = std::pin::pin!(stop);

        loop {
            // Kein Leerlauf-Timeout (MC-1): ein stiller Client beendet den Server nicht.
            // Das Ende kommt nur über EOF oder einen Lesefehler.
            // Eine beim Stopp halb gelesene Zeile verfällt; sie wurde nie ausgeführt.
            let read_line_res = tokio::select! {
                biased;
                () = &mut stop => break,
                res = read_line_bounded(&mut reader, &mut line_buf, MAX_RPC_BYTES) => res,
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
#[allow(clippy::unwrap_used)]
mod server_tests {
    use super::*;
    use crate::NoEmbedder;

    /// `B-825`: Der Stopp beendet auch eine Schleife, die auf Eingabe wartet.
    #[tokio::test]
    async fn b825_stopp_beendet_die_wartende_schleife() {
        let dir = tempfile::tempdir().unwrap();
        let db = Arc::new(contextra::open(dir.path()).await.unwrap());
        let server =
            Arc::new(McpServer::with_write_permission(db, NoEmbedder::shared(), false).unwrap());
        let (_client, stumm) = tokio::io::duplex(64);
        let (tx, rx) = tokio::sync::oneshot::channel::<()>();
        let task = tokio::spawn(server.run_io_until(
            BufReader::new(stumm),
            tokio::io::sink(),
            async move {
                // Auch ein fallengelassener Sender zählt als Stopp.
                if rx.await.is_err() {
                    tracing::debug!("Stopp-Sender geschlossen");
                }
            },
        ));
        tx.send(()).unwrap();
        task.await.unwrap().unwrap();
    }

    #[tokio::test]
    async fn b812_with_purge_deadline_sets_regulated_24h() {
        let dir = tempfile::tempdir().unwrap();
        let db = Arc::new(contextra::open(dir.path()).await.unwrap());
        let server =
            McpServer::with_write_permission(Arc::clone(&db), NoEmbedder::shared(), false).unwrap();
        assert_eq!(server.purge_deadline, PurgeDeadline::Base);

        let regulated = server.with_purge_deadline(PurgeDeadline::Regulated);
        assert_eq!(regulated.purge_deadline, PurgeDeadline::Regulated);
        drop(regulated);
        Arc::try_unwrap(db)
            .map_err(|_| "db still referenced")
            .unwrap()
            .close()
            .await
            .unwrap();
    }
}
