// FILE-CONTEXT
// STAND:       2026-09-10T19:25:24Z (SESSION: ae8c2fb9)
// ZWECK:       Binary Entry Point for Contextra MCP Stdio JSON-RPC Server
// INVARIANTEN: Logs exclusively to stderr; stdout strictly reserved for JSON-RPC transport
// HOTSPOTS:    main()
// SIEHE AUCH:  ADR-010, crates/contextra-mcp/src/lib.rs

use contextra_mcp::{key_source, EmbeddingConfig, McpServer, NoEmbedder};
use contextra_types::ContextraError;
use std::io::Write;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

/// Exit-Code bei nicht belegter Löschung bzw. verbliebenen Resten (`SPEC §9.3`).
const EXIT_FINDING: u8 = 7;

/// Zeitlimit für den geordneten Abbau der periodischen Bereinigungsaufgabe (`B-806`).
const PURGE_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

struct ServerExit {
    code: u8,
    message: String,
}

impl ServerExit {
    fn failure(message: impl Into<String>) -> Self {
        Self {
            code: 1,
            message: message.into(),
        }
    }

    fn from_display(error: impl std::fmt::Display) -> Self {
        Self::failure(error.to_string())
    }

    fn close_failure(error: &ContextraError) -> Self {
        if matches!(error, ContextraError::Conflict(_)) {
            Self {
                code: EXIT_FINDING,
                message: format!(
                    "Geschriebenes ist dauerhaft, aber gelöschte Daten liegen noch auf der Platte: {error}"
                ),
            }
        } else {
            Self::failure(format!("Abschluss fehlgeschlagen: {error}"))
        }
    }
}

fn write_stderr_line(message: &str) {
    let mut stderr = std::io::stderr().lock();
    if writeln!(stderr, "contextra-mcp-server: {message}").is_err() {
        // stderr ist selbst nicht beschreibbar; es bleibt nur der Exit-Code.
    }
}

// Runtime explizit statt `#[tokio::main]`: das Makro erzeugt `allow(clippy::expect_used)`,
// das mit dem Zero-Panic-Gate (`-F`) kollidiert.
fn main() -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            write_stderr_line(&format!("Laufzeit nicht startbar: {e}"));
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(ServerExit { code, message }) => {
            write_stderr_line(&message);
            ExitCode::from(code)
        }
    }
}

async fn run() -> Result<(), ServerExit> {
    // MCP-Protokoll: stdout ist für JSON-RPC reserviert — Logs ausschließlich nach stderr.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    let args: Vec<String> = std::env::args().collect();
    let db_path = args
        .iter()
        .position(|a| a == "--db-path")
        .and_then(|i| args.get(i + 1))
        .cloned()
        .unwrap_or_else(|| "./contextra_data".to_string());

    let mut config = EmbeddingConfig::from_env();

    if let Some(i) = args.iter().position(|a| a == "--provider") {
        if let Some(val) = args.get(i + 1) {
            config.provider = val.clone();
        }
    }

    let allow_write = if args.iter().any(|a| a == "--read-only") {
        false
    } else if args.iter().any(|a| a == "--allow-write") {
        true
    } else {
        contextra_mcp::is_write_allowed_by_env()
    };

    let mut key_env = key_source::process_key_env().map_err(ServerExit::from_display)?;
    if let Some(i) = args.iter().position(|a| a == "--key-file") {
        let path = args
            .get(i + 1)
            .ok_or_else(|| ServerExit::failure("--key-file braucht einen Pfad"))?;
        key_source::apply_key_file_arg(&mut key_env, path.into())
            .map_err(ServerExit::from_display)?;
    }
    key_source::create_data_dir(std::path::Path::new(&db_path))
        .map_err(ServerExit::from_display)?;
    let db = key_source::with_key_source(contextra::builder(&db_path), &key_env)
        .map_err(ServerExit::from_display)?
        .build()
        .await
        .map_err(|e| ServerExit::from_display(key_source::explain_open_error(e, &key_env)))?;

    // D-48: ohne Provider degradiert starten; ein unbekannter Name bleibt ein Fehler.
    let embedder = if config.provider_opt().is_some() {
        config.build_provider().map_err(ServerExit::from_display)?
    } else {
        tracing::warn!("Kein Embedding-Provider konfiguriert, degradierter Modus (BM25)");
        NoEmbedder::shared()
    };
    let db = Arc::new(db);
    let server = Arc::new(
        McpServer::with_write_permission(db, embedder, allow_write)
            .map_err(ServerExit::from_display)?,
    );

    let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
    let mut purge_task = tokio::spawn(Arc::clone(&server).run_purge_schedule_until(stop_rx));

    tracing::info!(
        db_path,
        allow_write,
        provider = %config.provider,
        "Contextra MCP-Server gestartet (stdio transport)"
    );
    let stdio_res = Arc::clone(&server).run_stdio().await;

    // Bereinigungsaufgabe immer vor `close()` beenden, damit alle `Arc`-Referenzen frei sind.
    let _ = stop_tx.send_replace(true);
    match tokio::time::timeout(PURGE_SHUTDOWN_TIMEOUT, &mut purge_task).await {
        Ok(Ok(())) => {}
        Ok(Err(join_err)) => {
            tracing::warn!(error = %join_err, "Bereinigungsaufgabe beim Beenden gescheitert");
        }
        Err(_elapsed) => {
            tracing::warn!(
                timeout_s = PURGE_SHUTDOWN_TIMEOUT.as_secs(),
                "Bereinigungsaufgabe beim Beenden zeitüberschritten, wird abgebrochen"
            );
            purge_task.abort();
            if let Err(join_err) = purge_task.await {
                if !join_err.is_cancelled() {
                    tracing::warn!(
                        error = %join_err,
                        "Bereinigungsaufgabe nach Abbruch gescheitert"
                    );
                }
            }
        }
    }

    let close_res = match Arc::try_unwrap(server) {
        Ok(server) => match Arc::try_unwrap(server.into_db()) {
            Ok(db) => db.close().await,
            Err(shared_db) => Err(ContextraError::Internal(
                format!(
                    "Datenbank beim Beenden noch {}x referenziert; close() nicht möglich",
                    Arc::strong_count(&shared_db)
                )
                .into(),
            )),
        },
        Err(shared_server) => Err(ContextraError::Internal(
            format!(
                "MCP-Server beim Beenden noch {}x referenziert; close() nicht möglich",
                Arc::strong_count(&shared_server)
            )
            .into(),
        )),
    };

    match (stdio_res, close_res) {
        (Ok(()), Ok(())) => Ok(()),
        (Ok(()), Err(close_err)) => Err(ServerExit::close_failure(&close_err)),
        (Err(io_err), close_res) => {
            if let Err(close_err) = close_res {
                tracing::error!(
                    error = %close_err,
                    "Abschluss nach Transportfehler ebenfalls gescheitert"
                );
            }
            Err(ServerExit::failure(format!(
                "Transport abgebrochen: {io_err}"
            )))
        }
    }
}
