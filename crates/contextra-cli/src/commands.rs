//! Ausführung der CLI-Unterbefehle `ingest`, `search` und `delete`.
//!
//! Jeder Befehl öffnet die Fassade, führt genau eine Operation aus und ruft immer
//! `close().await` auf, bevor ein Ergebnis gemeldet wird.

use std::collections::BTreeMap;
use std::path::Path;

use contextra::{
    CollectionName, Contextra, ContextraError, EraseOptions, EraseStage, ErasureEvidence,
    ProviderStatus, PurgeDeadline, PurgeSchedule, SourceEraseOptions,
};
use contextra_mcp::key_source;

use crate::config;
use crate::error::{exit_code, CliError};
use crate::output;
use crate::{
    DeleteArgs, DoctorArgs, EmbedderArgs, EraseArgs, EraseStageArg, IngestArgs, PurgeArgs,
    ReembedArgs, SearchArgs, VerifyErasedArgs, VerifyTarget, WalInspectArgs, WalRepairArgs,
};

async fn open_db(
    data_dir: &Path,
    embed: Option<&EmbedderArgs>,
    env: &BTreeMap<String, String>,
) -> Result<Contextra, CliError> {
    let builder = contextra::builder(data_dir).with_erase_reserve(true);
    let mut builder =
        key_source::with_key_source(builder, env).map_err(|e| CliError::from_contextra(&e))?;
    if let Some(embed) = embed {
        let provider = config::resolve_provider(embed, env)?;
        builder = builder.with_provider(provider);
    }
    let db = builder
        .build()
        .await
        .map_err(|e| CliError::from_contextra(&key_source::explain_open_error(e, env)))?;
    if let ProviderStatus::Unreachable(why) = db.provider() {
        tracing::warn!(error = %why, "Embedder nicht erreichbar, Betrieb im degradierten Modus");
    }
    Ok(db)
}

/// Holt eine überschrittene Löschfrist nach (`INV-DELETE-5`): Kurzlebige Aufrufe haben keinen
/// Taktgeber. Ein Fehlschlag steht im Log; der nächste Aufruf versucht es wieder.
async fn enforce_deadline(db: &Contextra) {
    // Profil `Regulated` ist noch an keinem Binary wählbar (`B-812`).
    match PurgeSchedule::new(PurgeDeadline::Base).run_if_due(db).await {
        Ok(None) => {}
        Ok(Some(report)) if report.stage == Some(EraseStage::Purged) => {}
        Ok(Some(report)) => tracing::error!(
            stage = ?report.stage,
            residue_hits = report.occurrences,
            "Löschfrist überschritten: Bereinigung unvollständig"
        ),
        Err(e) => {
            tracing::error!(error = %e, "Löschfrist überschritten: Bereinigung gescheitert")
        }
    }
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
    let json = args.json;
    let db = open_db(data_dir, Some(&args.embed), env).await?;
    let result = db.ingest_path(&collection, &args.path).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db).await;
    let report = finish_db(db, result).await?;

    output::format_ingest(&report, json)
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
    let json = args.json;
    let db = open_db(data_dir, Some(&args.embed), env).await?;
    let result = db.search_text(&collection, &args.query, args.k).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db).await;
    let response = finish_db(db, result).await?;

    output::format_search(&response, json)
}

/// Führt `contextra delete` aus.
///
/// # Errors
/// Exit 3 (`NotFound`), wenn Collection oder Quelle unbekannt sind.
pub async fn delete(
    data_dir: &Path,
    args: DeleteArgs,
    env: &BTreeMap<String, String>,
) -> Result<String, CliError> {
    let collection = collection_name(&args.collection)?;
    let json = args.json;
    let db = open_db(data_dir, None, env).await?;
    let options = SourceEraseOptions {
        derived: args.derived,
        ..SourceEraseOptions::default()
    };
    let result = db.delete_source(&collection, &args.source, options).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db).await;
    let report = finish_db(db, result).await?;

    if let Some(report_path) = &args.report {
        let timestamp = contextra::unix_timestamp_s();
        let content = output::format_delete_report(&report, timestamp)?;
        std::fs::write(report_path, content).map_err(|e| {
            CliError::internal(
                format!("Bericht nicht schreibbar ({}): {e}", report_path.display()),
                "Zielpfad und Schreibrechte prüfen".into(),
            )
        })?;
    }

    if report.occurrences > 0 {
        return Err(CliError::from_contextra(
            &ContextraError::DurabilityOutcomeUnknown {
                reason: format!(
                    "Nach dem Löschen wurden noch {} Resttreffer in {} Dateien gefunden",
                    report.occurrences, report.files_scanned
                )
                .into(),
            },
        ));
    }

    output::format_delete(&report, json)
}

/// Führt `contextra erase` aus: mehrere Quellen in einem Löschauftrag (`--stage purged`) oder
/// nur logisch (`--stage retired`). Liefert Text und Exit-Code: `7`, wenn der Plattenscan Reste
/// findet (bei `--resume` auch bei offener Löschung, ausstehender Datei oder Hardlink), sonst der
/// Code der ersten gescheiterten Quelle, sonst `0`. Ein nicht möglicher
/// Plattenscan ist kein Löschfehler: Der Nachweis steht in `stage`, der Grund in `disk_check`.
///
/// # Errors
/// Wenn der Store oder die Collection nicht geöffnet werden kann, der Löschauftrag scheitert
/// oder der Bericht nicht geschrieben werden kann.
pub async fn erase(
    data_dir: &Path,
    args: EraseArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    // Vor dem Öffnen: Eine nicht erfüllbare Stufe darf nichts verändern.
    let soft = match args.stage {
        EraseStageArg::Retired => true,
        EraseStageArg::Purged => false,
        EraseStageArg::CryptoErased => {
            return Err(CliError::from_contextra(
                &ContextraError::capability_unsupported(
                    "cli.erase_crypto",
                    "Kryptolöschung ist noch nicht umgesetzt",
                ),
            ))
        }
    };
    if args.resume {
        let db = open_db(data_dir, None, env).await?;
        let result = db.resume_erasures().await;
        let backlog = finish_db(db, result).await?;
        let hardlinked = contextra::hardlinked_files(data_dir)
            .map_err(|e| CliError::from_contextra(&e))?
            .len();
        let out = output::format_backlog(&backlog, hardlinked, args.json)?;
        let done = backlog.is_empty() && hardlinked == 0;
        return Ok((out, if done { 0 } else { EXIT_FINDING }));
    }
    let collection = collection_name(&args.collection)?;
    let db = open_db(data_dir, None, env).await?;
    if args.dry_run {
        let options = EraseOptions {
            reason: args.reason,
            derived: args.derived,
            ..EraseOptions::default()
        };
        let result = match db.collection(&collection).await {
            Ok(col) => contextra::erase_preview(&col, &args.sources, &options).await,
            Err(e) => Err(e),
        };
        let previews = finish_db(db, result).await?;
        return Ok((output::format_preview(&previews, args.json)?, 0));
    }
    let options = SourceEraseOptions {
        soft,
        reason: args.reason,
        derived: args.derived,
        ..SourceEraseOptions::default()
    };
    let result = db.erase_batch(&collection, args.sources, options).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db).await;
    let batch = finish_db(db, result).await?;
    let timestamp = contextra::unix_timestamp_s();

    if let Some(report_path) = &args.report {
        let content = output::format_erase_batch(&batch, true, false, timestamp)?;
        std::fs::write(report_path, content).map_err(|e| {
            CliError::internal(
                format!("Bericht nicht schreibbar ({}): {e}", report_path.display()),
                "Zielpfad und Schreibrechte prüfen".into(),
            )
        })?;
    }

    let residue = batch.report.occurrences > 0;
    let failed = batch
        .sources
        .iter()
        .find_map(|s| s.outcome.as_ref().err())
        .map(|e| exit_code(e.class()));
    // Ein Rest wiegt schwerer als eine unbekannte oder abgewiesene Quelle.
    let code = if residue {
        EXIT_FINDING
    } else {
        failed.unwrap_or(0)
    };
    let out = output::format_erase_batch(&batch, args.json, true, timestamp)?;
    Ok((out, code))
}

/// Führt `contextra purge` aus: entfernt alle zurückgezogenen Quellen und überschriebenen
/// Fassungen aller Collections physisch. Exit `7`, wenn der Plattenscan Reste findet.
///
/// # Errors
/// `NotFound` ohne Datenverzeichnis, sonst Store-Fehler.
pub async fn purge(
    data_dir: &Path,
    args: PurgeArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    require_data_dir(data_dir)?;
    let db = open_db(data_dir, None, env).await?;
    let result = db.purge().await;
    let report = finish_db(db, result).await?;
    // Direkt statt über `PurgeSchedule`: Ein ausdrücklicher Aufruf wartet keine Frist ab.
    let code = if report.stage != Some(EraseStage::Purged) {
        EXIT_FINDING
    } else {
        0
    };
    Ok((output::format_delete(&report, args.json)?, code))
}

/// Befehle, die nur Bestehendes prüfen oder bereinigen, legen keinen Store an.
fn require_data_dir(data_dir: &Path) -> Result<(), CliError> {
    if data_dir.is_dir() {
        return Ok(());
    }
    Err(CliError::from_contextra(&ContextraError::NotFound(
        format!("Datenverzeichnis fehlt: {}", data_dir.display()).into(),
    )))
}

/// Führt `contextra verify-erased` aus. Exit-Code für eine Quelle: `0` nur mit Löschbeleg, `3`
/// wenn nichts über sie bekannt ist, sonst `7`. Für `--bytes`: `0` ohne Treffer, sonst `7`.
///
/// # Errors
/// `NotFound` ohne Datenverzeichnis, `InvalidInput` bei leerem Ziel, sonst I/O- und Store-Fehler.
pub async fn verify_erased(
    data_dir: &Path,
    args: VerifyErasedArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    let source = match args.target {
        VerifyTarget::Bytes(marker) => {
            let report = contextra::scan_bytes(data_dir, &marker)
                .map_err(|e| CliError::from_contextra(&e))?;
            let clean = report.hits == 0 && !report.encrypted;
            let out = output::format_byte_scan(&report, args.json)?;
            return Ok((out, if clean { 0 } else { EXIT_FINDING }));
        }
        VerifyTarget::Source(source) if source.is_empty() => {
            return Err(CliError::from_contextra(&ContextraError::InvalidInput(
                "Quelle darf nicht leer sein".into(),
            )));
        }
        VerifyTarget::Source(source) => source,
    };
    require_data_dir(data_dir)?;
    let collection = args
        .collection
        .as_deref()
        .map(collection_name)
        .transpose()?;
    let db = open_db(data_dir, None, env).await?;
    let result = db.verify_erased(collection.as_ref(), &source).await;
    let report = finish_db(db, result).await?;
    let out = output::format_verify_erased(&report, args.json)?;
    let code = match report.evidence {
        ErasureEvidence::Purged { .. } => 0,
        ErasureEvidence::Unknown => exit_code(contextra::ErrorClass::NotFound),
        _ => EXIT_FINDING,
    };
    Ok((out, code))
}

/// Exit-Code bei degradiertem Embedder (`ErrorClass::Degraded`).
pub const EXIT_DEGRADED: u8 = 6;
/// Exit-Code bei Befund an WAL oder Löschung (`ErrorClass::Integrity`).
pub const EXIT_FINDING: u8 = 7;

/// Führt `contextra doctor` aus (`B-32`): öffnet den Store (prüft damit Format und
/// Schlüsselkopf), danach rein lesende Diagnose. Liefert Text und Exit-Code
/// (0 gesund, 6 Embedder nicht erreichbar oder Vektoren verloren, 7 WAL-Befund oder offene
/// Löschungen).
///
/// # Errors
/// Wenn der Store nicht geöffnet werden kann oder die Prüfung selbst scheitert.
pub async fn doctor(
    data_dir: &Path,
    args: DoctorArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    let db = open_db(data_dir, Some(&args.embed), env).await?;
    let result = db.doctor().await;
    let report = finish_db(db, result).await?;
    let out = output::format_doctor(&report, args.json)?;
    let code = if output::wal_has_findings(&report.wal) || !report.erasures.is_empty() {
        EXIT_FINDING
    } else if report.provider_unreachable || report.lost_vector_segments > 0 {
        EXIT_DEGRADED
    } else {
        0
    };
    Ok((out, code))
}

/// Führt `contextra wal inspect` aus: rein lesend, ohne Schlüssel, ohne Klartext.
/// Exit 0 ohne Befund, 7 bei Fehler oder auffälligem Tail.
///
/// # Errors
/// `NotFound`, wenn das Datenverzeichnis fehlt.
pub fn wal_inspect(data_dir: &Path, args: &WalInspectArgs) -> Result<(String, u8), CliError> {
    let segments = contextra::wal_inspect(data_dir).map_err(|e| CliError::from_contextra(&e))?;
    let out = output::format_wal_inspect(&segments, args.json)?;
    let code = if output::wal_has_findings(&segments) {
        EXIT_FINDING
    } else {
        0
    };
    Ok((out, code))
}

/// `contextra wal repair`: Die Fassade bietet noch keine Reparatur unter Verzeichnissperre
/// (`B-39`). Es wird nichts verändert und nie Erfolg gemeldet.
///
/// # Errors
/// Immer, bis `B-39` umgesetzt ist (Exit 1).
pub fn wal_repair(_data_dir: &Path, args: &WalRepairArgs) -> Result<String, CliError> {
    let modus = if args.confirm {
        "bestätigt"
    } else {
        "Dry-run"
    };
    Err(CliError::internal(
        format!("wal repair ({modus}) nicht verfügbar: öffentliche Reparatur-API fehlt (B-39); es wurde nichts verändert"),
        "wal inspect zur Diagnose nutzen; Reparatur erst nach B-39 (Sperre, Quarantäne-Protokoll)".into(),
    ))
}

/// `contextra reembed`: wartet auf den Modellwechsel-Ablauf der Engine (`B-26(2)`).
/// Es wird nichts verändert und nie Erfolg gemeldet.
///
/// # Errors
/// Immer, bis `B-26(2)` und die Fassade vorliegen (Exit 1).
pub fn reembed(_data_dir: &Path, _args: &ReembedArgs) -> Result<String, CliError> {
    Err(CliError::internal(
        "reembed nicht verfügbar: Modellwechsel-Ablauf fehlt (B-26(2)); es wurde nichts verändert"
            .into(),
        "Bis dahin Collection mit dem bisherigen Modell weiter nutzen".into(),
    ))
}
