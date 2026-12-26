//! `contextra mcp`: Provider-Konfiguration auflösen und Stdio-Server starten.
//!
//! Die Provider-Fabrik (`D-48`, `D-138`) ruft die Fassade auf; die CLI liefert nur die
//! Konfiguration aus Argumenten und Umgebung (I-FAS-1, keine Kante zu `infer-http`).

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use crate::config;
use crate::error::CliError;
use crate::McpArgs;

use contextra::{ContextraError, ProviderStatus, PurgeDeadline};
use contextra_mcp::{key_source, McpServer, NoEmbedder};

/// Zeitlimit für den geordneten Abbau der periodischen Bereinigungsaufgabe (`B-806`).
const PURGE_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

/// `SIGTERM` und `SIGINT` beenden den Server wie EOF: mit `close()`.
#[cfg(unix)]
fn shutdown_signal() -> Result<impl std::future::Future<Output = ()>, CliError> {
    use tokio::signal::unix::{signal, SignalKind};
    let register = |kind| {
        signal(kind).map_err(|e| {
            CliError::internal(
                format!("Signalbehandlung nicht einrichtbar: {e}"),
                "Ressourcen prüfen".into(),
            )
        })
    };
    let mut terminate = register(SignalKind::terminate())?;
    let mut interrupt = register(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
        tracing::info!("Abbruchsignal erhalten, Server schließt");
    })
}

#[cfg(not(unix))]
fn shutdown_signal() -> Result<impl std::future::Future<Output = ()>, CliError> {
    Ok(async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %e, "Signalbehandlung ausgefallen");
            std::future::pending::<()>().await;
        }
    })
}

/// Startet den Server und blockiert bis zum Ende von stdin oder einem Abbruchsignal.
///
/// # Errors
/// Bei ungültiger Provider-Konfiguration oder wenn Datenbank bzw. Transport scheitern.
pub async fn serve(
    data_dir: &std::path::Path,
    args: McpArgs,
    env: BTreeMap<String, String>,
) -> Result<(), CliError> {
    let profile = config::resolve_profile(args.profile.as_deref(), &env)?;
    let provider = config::resolve_provider(&args.embed, &env)?;
    // Die Dimension bindet jede Collection beim Anlegen selbst (`D-141`). Ein Abgleich
    // gegen bereits gebundene Fingerprints beim Start fehlt, bis die Engine ihn
    // offenlegt (`FA-02`).
    let builder = contextra::builder(data_dir)
        .with_erase_reserve(true)
        .with_profile(profile);
    let db = key_source::with_key_source(builder, &env)
        .map_err(|e| CliError::from_contextra(&e))?
        .with_provider(provider)
        .build()
        .await
        .map_err(|e| CliError::from_contextra(&key_source::explain_open_error(e, &env)))?;
    let ready = match db.provider() {
        ProviderStatus::Ready {
            embedder,
            fingerprint,
            ..
        } => Some((Arc::clone(embedder), fingerprint.clone())),
        ProviderStatus::Unreachable(why) => {
            tracing::warn!(error = %why, "Embedder nicht erreichbar, Start im degradierten Modus");
            None
        }
        ProviderStatus::Disabled => None,
    };
    let db = Arc::new(db);
    let allow_erase = args.allow_write && args.allow_erase;
    if args.allow_erase && !args.allow_write {
        tracing::warn!("--allow-erase ohne --allow-write ignoriert; Löschwerkzeuge bleiben aus");
    }
    let purge_deadline = PurgeDeadline::for_profile(profile);
    let server = match ready {
        Some((embedder, fingerprint)) => {
            McpServer::with_write_permission(db, embedder, args.allow_write)
                .map_err(|e| CliError::from_contextra(&e))?
                .with_embedding_fingerprint(fingerprint)
                .with_erase_enabled(allow_erase)
                .with_purge_deadline(purge_deadline)
        }
        None => McpServer::with_write_permission(db, NoEmbedder::shared(), args.allow_write)
            .map_err(|e| CliError::from_contextra(&e))?
            .with_erase_enabled(allow_erase)
            .with_purge_deadline(purge_deadline),
    };
    let server = Arc::new(server);
    // Vor den Hintergrundaufgaben: Ein Fehlschlag bricht den Start ab.
    let shutdown = shutdown_signal()?;

    let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
    let mut purge_task = tokio::spawn(Arc::clone(&server).run_purge_schedule_until(stop_rx));

    let backfill_task = if args.allow_write {
        let worker = Arc::clone(&server);
        Some(tokio::spawn(async move {
            match worker.backfill_pending().await {
                Ok(0) => {}
                Ok(chunks) => tracing::info!(chunks, "pending-Embeddings nachgeholt"),
                Err(e) => tracing::warn!(error = %e, "Nachholen abgebrochen"),
            }
        }))
    } else {
        None
    };

    let stdio_res = Arc::clone(&server).run_stdio_until(shutdown).await;

    // Hintergrundaufgaben immer vor `close()` beenden, damit alle `Arc`-Referenzen frei sind.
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
    if let Some(backfill_task) = backfill_task {
        backfill_task.abort();
        if let Err(join_err) = backfill_task.await {
            if !join_err.is_cancelled() {
                tracing::warn!(error = %join_err, "Nachholaufgabe nach Abbruch gescheitert");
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
        (Ok(()), Err(close_err)) => Err(crate::commands::close_failure(&close_err)),
        (Err(io_err), close_res) => {
            if let Err(close_err) = close_res {
                tracing::error!(
                    error = %close_err,
                    "Abschluss nach Transportfehler ebenfalls gescheitert"
                );
            }
            Err(CliError::internal(
                format!("Transport abgebrochen: {io_err}"),
                "Pipe und Prozess prüfen; das Protokoll läuft über stdin/stdout".into(),
            ))
        }
    }
}
