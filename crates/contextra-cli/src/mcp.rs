//! `contextra mcp`: Provider-Konfiguration auflösen und Stdio-Server starten.
//!
//! Die Provider-Fabrik (`D-48`, `D-138`) ruft die Fassade auf; die CLI liefert nur die
//! Konfiguration aus Argumenten und Umgebung (I-FAS-1, keine Kante zu `infer-http`).

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::config;
use crate::error::CliError;
use crate::McpArgs;

use contextra::ProviderStatus;
use contextra_mcp::{key_source, McpServer, NoEmbedder};

/// Startet den Server und blockiert bis zum Ende von stdin.
///
/// # Errors
/// Bei ungültiger Provider-Konfiguration oder wenn Datenbank bzw. Transport scheitern.
pub async fn serve(
    data_dir: &std::path::Path,
    args: McpArgs,
    env: BTreeMap<String, String>,
) -> Result<(), CliError> {
    let provider = config::resolve_provider(&args.embed, &env)?;
    // Die Dimension bindet jede Collection beim Anlegen selbst (`D-141`). Ein Abgleich
    // gegen bereits gebundene Fingerprints beim Start fehlt, bis die Engine ihn
    // offenlegt (`FA-02`).
    let builder = contextra::builder(data_dir).with_erase_reserve(true);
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
    let server = match ready {
        Some((embedder, fingerprint)) => {
            McpServer::with_write_permission(db, embedder, args.allow_write)
                .map_err(|e| CliError::from_contextra(&e))?
                .with_embedding_fingerprint(fingerprint)
                .with_erase_enabled(allow_erase)
        }
        None => McpServer::with_write_permission(db, NoEmbedder::shared(), args.allow_write)
            .map_err(|e| CliError::from_contextra(&e))?
            .with_erase_enabled(allow_erase),
    };
    let server = Arc::new(server);

    tokio::spawn(Arc::clone(&server).run_purge_schedule());

    if args.allow_write {
        let worker = Arc::clone(&server);
        tokio::spawn(async move {
            match worker.backfill_pending().await {
                Ok(0) => {}
                Ok(chunks) => tracing::info!(chunks, "pending-Embeddings nachgeholt"),
                Err(e) => tracing::warn!(error = %e, "Nachholen abgebrochen"),
            }
        });
    }
    server.run_stdio().await.map_err(|e| {
        CliError::internal(
            format!("Transport abgebrochen: {e}"),
            "Pipe und Prozess prüfen; das Protokoll läuft über stdin/stdout".into(),
        )
    })?;
    Ok(())
}
