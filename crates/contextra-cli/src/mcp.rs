//! `contextra mcp`: Provider-Konfiguration auflösen und Stdio-Server starten.
//!
//! Die Provider-Fabrik (`D-48`, `D-138`) ruft die Fassade auf; die CLI liefert nur die
//! Konfiguration aus Argumenten und Umgebung (I-FAS-1, keine Kante zu `infer-http`).

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::error::CliError;

use contextra::provider::{ProviderConfig, ProviderKind};
use contextra::ProviderStatus;
use contextra_mcp::{McpServer, NoEmbedder};

use crate::McpArgs;

/// Argument vor `CONTEXTRA_EMBEDDER` vor `CONTEXTRA_EMBEDDING_PROVIDER`; `none` = degradiert.
fn resolve(args: &McpArgs, env: &BTreeMap<String, String>) -> Result<ProviderConfig, CliError> {
    let provider_hint =
        "Provider prüfen: --embedder ollama|openai|none oder CONTEXTRA_EMBEDDING_PROVIDER";
    let mut config = ProviderConfig::from_env(env)
        .map_err(|e| CliError::input(e.to_string(), provider_hint.into()))?;
    if let Some(name) = &args.embedder {
        config.kind = name
            .parse::<ProviderKind>()
            .map_err(|e| CliError::input(e.to_string(), provider_hint.into()))?;
    }
    if let Some(url) = &args.embed_url {
        config.base_url = Some(url.clone());
    }
    if let Some(model) = &args.embed_model {
        config.model = Some(model.clone());
    }
    Ok(config)
}

/// Startet den Server und blockiert bis zum Ende von stdin.
///
/// # Errors
/// Bei ungültiger Provider-Konfiguration oder wenn Datenbank bzw. Transport scheitern.
pub async fn serve(
    data_dir: &std::path::Path,
    args: McpArgs,
    env: BTreeMap<String, String>,
) -> Result<(), CliError> {
    let provider = resolve(&args, &env)?;
    // Die Dimension bindet jede Collection beim Anlegen selbst (`D-141`). Ein Abgleich
    // gegen bereits gebundene Fingerprints beim Start fehlt, bis die Engine ihn
    // offenlegt (`FA-02`).
    let db = contextra::builder(data_dir)
        .with_provider(provider)
        .build()
        .await
        .map_err(|e| CliError::from_contextra(&e))?;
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
    let server = match ready {
        Some((embedder, fingerprint)) => {
            McpServer::with_write_permission(db, embedder, args.allow_write)
                .map_err(|e| CliError::from_contextra(&e))?
                .with_embedding_fingerprint(fingerprint)
        }
        None => McpServer::with_write_permission(db, NoEmbedder::shared(), args.allow_write)
            .map_err(|e| CliError::from_contextra(&e))?,
    };
    let server = Arc::new(server);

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

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn args(embedder: Option<&str>) -> McpArgs {
        McpArgs {
            data_dir: Some("/d".into()),
            allow_write: false,
            embedder: embedder.map(str::to_string),
            embed_url: None,
            embed_model: None,
        }
    }

    #[test]
    fn argument_beats_env_and_unknown_is_rejected() {
        let env = BTreeMap::from([(
            "CONTEXTRA_EMBEDDING_PROVIDER".to_string(),
            "ollama".to_string(),
        )]);
        let kind = |a: &McpArgs| resolve(a, &env).map(|c| c.kind);
        assert_eq!(kind(&args(None)), Ok(ProviderKind::Ollama));
        assert_eq!(kind(&args(Some("openai"))), Ok(ProviderKind::OpenAi));
        assert_eq!(kind(&args(Some("none"))), Ok(ProviderKind::None));
        assert!(kind(&args(Some("onxx"))).is_err());
        assert_eq!(
            resolve(&args(None), &BTreeMap::new()).map(|c| c.kind),
            Ok(ProviderKind::None)
        );
    }

    #[test]
    fn url_and_model_arguments_beat_env() {
        let env = BTreeMap::from([
            (
                "CONTEXTRA_EMBEDDING_BASE_URL".to_string(),
                "http://127.0.0.1:1".to_string(),
            ),
            (
                "CONTEXTRA_EMBEDDING_MODEL".to_string(),
                "env-modell".to_string(),
            ),
        ]);
        let mut a = args(Some("ollama"));
        a.embed_model = Some("arg-modell".into());
        let config = resolve(&a, &env).unwrap();
        assert_eq!(config.base_url.as_deref(), Some("http://127.0.0.1:1"));
        assert_eq!(config.model.as_deref(), Some("arg-modell"));
    }
}
