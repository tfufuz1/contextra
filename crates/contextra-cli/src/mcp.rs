//! `contextra mcp`: Provider-Fabrik (`D-48`) und Start des Stdio-Servers.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;
use std::sync::Arc;

use contextra::{Contextra, ContextraConfig, EmbeddingFingerprint};
use contextra_infer_http::{Dialect, OllamaClient, OllamaConfig, OllamaEmbedder};
use contextra_mcp::{McpServer, NoEmbedder};
use contextra_ports::EmbeddingProvider;

use crate::McpArgs;

/// Aus Argumenten und Umgebung aufgelöste Embedder-Einstellung.
#[derive(Debug, PartialEq, Eq)]
struct EmbedderSetting {
    dialect: Dialect,
    base_url: Option<String>,
    model: Option<String>,
}

/// Argument vor `CONTEXTRA_EMBEDDER` vor `CONTEXTRA_EMBEDDING_PROVIDER`; `None` = degradiert.
fn resolve(
    args: &McpArgs,
    env: &BTreeMap<String, String>,
) -> Result<Option<EmbedderSetting>, String> {
    let var = |name: &str| env.get(name).filter(|v| !v.trim().is_empty()).cloned();
    let name = args
        .embedder
        .clone()
        .or_else(|| var("CONTEXTRA_EMBEDDER"))
        .or_else(|| var("CONTEXTRA_EMBEDDING_PROVIDER"));
    let dialect = match name.as_deref().map(str::trim) {
        None | Some("none") => return Ok(None),
        Some("ollama") => Dialect::Ollama,
        Some("openai") => Dialect::OpenAi,
        Some(other) => {
            return Err(format!(
                "Unbekannter Embedder '{other}' (ollama | openai | none)"
            ))
        }
    };
    Ok(Some(EmbedderSetting {
        dialect,
        base_url: args
            .embed_url
            .clone()
            .or_else(|| var("CONTEXTRA_EMBEDDING_BASE_URL")),
        model: args
            .embed_model
            .clone()
            .or_else(|| var("CONTEXTRA_EMBEDDING_MODEL")),
    }))
}

/// Baut den Embedder und ermittelt die Dimension per Probe-Aufruf.
async fn connect(
    setting: EmbedderSetting,
) -> Result<(Arc<dyn EmbeddingProvider>, EmbeddingFingerprint), String> {
    let mut config = OllamaConfig {
        dialect: setting.dialect,
        // D-48: 10 s je Batch, höchstens eine Wiederholung.
        request_timeout: std::time::Duration::from_secs(10),
        max_retries: 2,
        ..OllamaConfig::default()
    };
    if let Some(url) = setting.base_url {
        config.base_url = url;
    }
    if let Some(model) = setting.model {
        config.model = model;
    }
    let probe = OllamaClient::with_config(config.clone())
        .embed(&config.model, "contextra startup probe")
        .await
        .map_err(|e| e.to_string())?;
    let dim = probe.len();
    if !probe.iter().any(|x| *x != 0.0) || !probe.iter().all(|x| x.is_finite()) {
        return Err("Probe-Vektor ist leer, null oder nicht endlich".into());
    }
    let fingerprint = EmbeddingFingerprint {
        provider: match config.dialect {
            Dialect::Ollama => "ollama",
            Dialect::OpenAi => "openai",
        }
        .to_string(),
        model: config.model.clone(),
        dim,
        normalize: false,
        model_digest: None,
    };
    let embedder = OllamaEmbedder::with_config(config).with_expected_dimension(dim);
    Ok((Arc::new(embedder), fingerprint))
}

/// Öffnet ohne Dimensionsvorgabe, prüft jede Collection und schließt wieder.
async fn verify_stored(
    data_dir: &Path,
    fingerprint: &EmbeddingFingerprint,
) -> Result<(), Box<dyn Error>> {
    let config = ContextraConfig {
        dimension: fingerprint.dim,
        ..ContextraConfig::default()
    };
    let db = Contextra::open_text_only(data_dir, config).await?;
    for name in db.list_collections().await? {
        db.collection(&name)
            .await?
            .check_fingerprint(fingerprint)
            .await?;
    }
    db.close().await?;
    Ok(())
}

/// Startet den Server und blockiert bis zum Ende von stdin.
///
/// # Errors
/// Bei unbekanntem Embedder-Namen oder wenn Datenbank bzw. Transport scheitern.
pub async fn serve(args: McpArgs, env: BTreeMap<String, String>) -> Result<(), Box<dyn Error>> {
    let connected = match resolve(&args, &env)? {
        Some(setting) => match connect(setting).await {
            Ok(connected) => Some(connected),
            Err(e) => {
                tracing::warn!(error = %e, "Embedder nicht erreichbar, Start im degradierten Modus");
                None
            }
        },
        None => None,
    };

    let server = match connected {
        Some((embedder, fingerprint)) => {
            // Erst gegen den Bestand prüfen: Abweichung ⇒ ModelMismatch statt Dimensionsfehler.
            verify_stored(&args.data_dir, &fingerprint).await?;
            let config = ContextraConfig {
                dimension: fingerprint.dim,
                ..ContextraConfig::default()
            };
            let db = Contextra::open_with_config(&args.data_dir, config).await?;
            McpServer::with_write_permission(Arc::new(db), embedder, args.allow_write)?
                .with_embedding_fingerprint(fingerprint)
        }
        None => {
            let db = Contextra::open_text_only(&args.data_dir, ContextraConfig::default()).await?;
            McpServer::with_write_permission(Arc::new(db), NoEmbedder::shared(), args.allow_write)?
        }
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
    server.run_stdio().await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(embedder: Option<&str>) -> McpArgs {
        McpArgs {
            data_dir: "/d".into(),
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
        let dialect = |a: &McpArgs| resolve(a, &env).map(|s| s.map(|s| s.dialect));
        assert_eq!(dialect(&args(None)), Ok(Some(Dialect::Ollama)));
        assert_eq!(dialect(&args(Some("openai"))), Ok(Some(Dialect::OpenAi)));
        assert_eq!(dialect(&args(Some("none"))), Ok(None));
        assert!(dialect(&args(Some("onxx"))).is_err());
        assert_eq!(resolve(&args(None), &BTreeMap::new()), Ok(None));
    }
}
