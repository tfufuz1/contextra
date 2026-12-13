//! Ausführung der CLI-Unterbefehle `ingest`, `search` und `delete`.
//!
//! Jeder Befehl öffnet die Fassade, führt genau eine Operation aus und ruft immer
//! `close().await` auf, bevor ein Ergebnis gemeldet wird.

use std::collections::BTreeMap;
use std::path::Path;

use contextra::{CollectionName, Contextra, ContextraError, ProviderStatus};

use crate::config;
use crate::error::CliError;
use crate::{DeleteArgs, EmbedderArgs, IngestArgs, SearchArgs};

async fn open_db(
    data_dir: &Path,
    embed: Option<&EmbedderArgs>,
    env: &BTreeMap<String, String>,
) -> Result<Contextra, CliError> {
    let mut builder = contextra::builder(data_dir);
    if let Some(embed) = embed {
        let provider = config::resolve_provider(embed, env)?;
        builder = builder.with_provider(provider);
    }
    let db = builder
        .build()
        .await
        .map_err(|e| CliError::from_contextra(&e))?;
    if let ProviderStatus::Unreachable(why) = db.provider() {
        tracing::warn!(error = %why, "Embedder nicht erreichbar, Betrieb im degradierten Modus");
    }
    Ok(db)
}

async fn finish_db<T>(db: Contextra, result: Result<T, ContextraError>) -> Result<T, CliError> {
    let close_res = db.close().await;
    match (result, close_res) {
        (Ok(val), Ok(())) => Ok(val),
        (Err(e), _) => Err(CliError::from_contextra(&e)),
        (Ok(_), Err(e)) => Err(CliError::from_contextra(&e)),
    }
}

fn collection_name(name: &str) -> Result<CollectionName, CliError> {
    CollectionName::try_new(name.to_string()).map_err(|e| CliError::from_contextra(&e))
}

/// Führt `contextra ingest` aus.
///
/// # Errors
/// Bei ungültigem Collection-Namen, Provider-Konfiguration, I/O- oder Store-Fehlern.
pub async fn ingest(
    data_dir: &Path,
    args: IngestArgs,
    env: &BTreeMap<String, String>,
) -> Result<String, CliError> {
    let collection = collection_name(&args.collection)?;
    let db = open_db(data_dir, Some(&args.embed), env).await?;
    let result = db.ingest_path(&collection, &args.path).await;
    let report = finish_db(db, result).await?;

    Ok(format!(
        "added={} updated={} unchanged={} removed={} skipped={}",
        report.added,
        report.updated,
        report.unchanged,
        report.removed,
        report.skipped.len()
    ))
}

/// Führt `contextra search` aus.
///
/// # Errors
/// Bei fehlender Collection, ungültiger Provider-Konfiguration oder Suchfehlern.
pub async fn search(
    data_dir: &Path,
    args: SearchArgs,
    env: &BTreeMap<String, String>,
) -> Result<String, CliError> {
    let collection = collection_name(&args.collection)?;
    let db = open_db(data_dir, Some(&args.embed), env).await?;
    let result = db.search_text(&collection, &args.query, args.k).await;
    let response = finish_db(db, result).await?;

    let mut out = String::new();
    for hit in &response.hits {
        out.push_str(&format!(
            "[{}] {} (chunk {}, score {:.4})\n{}\n\n",
            hit.chunk_index, hit.source, hit.chunk_index, hit.score, hit.text
        ));
    }
    Ok(out)
}

/// Führt `contextra delete` aus.
///
/// # Errors
/// Exit 3 (`NotFound`), wenn Collection oder Quelle unbekannt sind.
pub async fn delete(
    data_dir: &Path,
    args: DeleteArgs,
    _env: &BTreeMap<String, String>,
) -> Result<String, CliError> {
    let collection = collection_name(&args.collection)?;
    let db = open_db(data_dir, None, _env).await?;
    let result = db.delete_source(&collection, &args.source, false).await;
    let report = finish_db(db, result).await?;

    Ok(format!(
        "stage={:?} chunks={} files_scanned={} occurrences={}",
        report.stage, report.chunks, report.files_scanned, report.occurrences
    ))
}
