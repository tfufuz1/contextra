//! `contextra mcp`: Provider-Fabrik (`D-48`) und Start des Stdio-Servers.

use std::collections::BTreeMap;
use std::error::Error;
use std::sync::Arc;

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

/// Fingerprint-Bytes, die beim Anlegen einer Collection gebunden werden (`D-48`).
///
/// Anbieter, Modell und Dimension; ein Wechsel eines Teils ergibt andere Bytes, und die
/// Engine weist die Neubindung mit `ModelMismatch` ab.
fn fingerprint_bytes(dialect: Dialect, model: &str, dim: usize) -> Vec<u8> {
    let provider = match dialect {
        Dialect::Ollama => "ollama",
        Dialect::OpenAi => "openai",
    };
    format!("{provider}:{model}:{dim}").into_bytes()
}

/// Baut den Embedder und ermittelt die Dimension per Probe-Aufruf.
async fn connect(
    setting: EmbedderSetting,
) -> Result<(Arc<dyn EmbeddingProvider>, Vec<u8>), String> {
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
    let fingerprint = fingerprint_bytes(config.dialect, &config.model, dim);
    let embedder = OllamaEmbedder::with_config(config).with_expected_dimension(dim);
    Ok((Arc::new(embedder), fingerprint))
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

    // Die Dimension bindet jede Collection beim Anlegen selbst (`D-141`); die Instanz
    // wird deshalb in beiden Modi gleich geöffnet. Ein Abgleich gegen bereits gebundene
    // Fingerprints beim Start fehlt, bis die Engine ihn offenlegt (`FA-02`).
    let db = Arc::new(contextra::open(&args.data_dir).await?);
    let server = match connected {
        Some((embedder, fingerprint)) => {
            McpServer::with_write_permission(db, embedder, args.allow_write)?
                .with_embedding_fingerprint(fingerprint)
        }
        None => McpServer::with_write_permission(db, NoEmbedder::shared(), args.allow_write)?,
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

    #[test]
    fn fingerprint_distinguishes_provider_model_and_dimension() {
        let base = fingerprint_bytes(Dialect::Ollama, "nomic", 768);
        assert_eq!(base, b"ollama:nomic:768".to_vec());
        assert_ne!(base, fingerprint_bytes(Dialect::OpenAi, "nomic", 768));
        assert_ne!(base, fingerprint_bytes(Dialect::Ollama, "bge", 768));
        assert_ne!(base, fingerprint_bytes(Dialect::Ollama, "nomic", 384));
    }
}
