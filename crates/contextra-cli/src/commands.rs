//! Ausführung der CLI-Unterbefehle `ingest`, `search` und `delete`.
//!
//! Jeder Befehl öffnet die Fassade, führt genau eine Operation aus und ruft immer
//! `close().await` auf, bevor ein Ergebnis gemeldet wird.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use contextra::builder::DeploymentProfile;
use contextra::{
    AwaitLevel, CollectionName, Contextra, ContextraError, DoctorReport, EraseOptions, EraseStage,
    ErasureEvidence, ErasureException, ProviderStatus, PurgeDeadline, PurgeSchedule,
    SourceEraseOptions,
};
use contextra_mcp::key_source;

use crate::config;
use crate::error::{exit_code, exit_code_for, CliError, EXIT_POLICY, EXIT_PROOF_INVALID};
use crate::output;
use crate::{
    DeleteArgs, DoctorArgs, DropCollectionArgs, EmbedderArgs, EraseArgs, EraseStageArg,
    EraseTenantArgs, IngestArgs, PurgeArgs, ReembedArgs, SearchArgs, VerifyErasedArgs,
    VerifyProofArgs, VerifyTarget, WalInspectArgs, WalRepairArgs,
};

async fn open_db(
    data_dir: &Path,
    embed: Option<&EmbedderArgs>,
    profile: DeploymentProfile,
    env: &BTreeMap<String, String>,
) -> Result<Contextra, CliError> {
    let builder = contextra::builder(data_dir)
        .with_erase_reserve(true)
        .with_profile(profile);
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
async fn enforce_deadline(db: &Contextra, profile: DeploymentProfile) {
    let deadline = PurgeDeadline::for_profile(profile);
    match PurgeSchedule::new(deadline).run_if_due(db).await {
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

/// Schließt die Datenbank nach einem Auftrag und behält das Ergebnis auch bei einem
/// Abschlussfehler (`B-859`), damit Berichte und Ausgabe vor dem Fehler geschrieben werden.
async fn finish_db_preserving<T>(
    db: Contextra,
    result: Result<T, ContextraError>,
) -> Result<(T, Option<CliError>), CliError> {
    let close_res = db.close().await;
    match (result, close_res) {
        (Ok(val), Ok(())) => Ok((val, None)),
        (Ok(val), Err(e)) => Ok((val, Some(close_failure(&e)))),
        (Err(e), close_res) => {
            if let Err(close) = close_res {
                tracing::error!(error = %close, "Abschluss nach Fehler ebenfalls gescheitert");
            }
            Err(CliError::from_contextra(&e))
        }
    }
}

/// Kombiniert die erzeugte Ausgabe und den fachlichen Exit-Code mit einem möglichen Fehler
/// beim Schließen (`B-859`). Ein Abschlussfehler (z. B. Exit 7 bei Resten nach `SPEC §9.3`)
/// hat Vorrang und nimmt die Ausgabe für `stdout` mit.
fn apply_close_error(
    out: String,
    code: u8,
    close_err: Option<CliError>,
) -> Result<(String, u8), CliError> {
    if let Some(err) = close_err {
        return Err(err.with_stdout(out));
    }
    Ok((out, code))
}

/// Prüft ein Ausgabeziel **vor** dem Löschauftrag: Eine Datei im Datenverzeichnis verhindert
/// das Siegel oder überschreibt den Store, ein Ziel auf der Schlüsseldatei zerstört ihn.
fn check_output_path(
    flag: &str,
    path: &Path,
    data_dir: &Path,
    env: &BTreeMap<String, String>,
) -> Result<(), CliError> {
    let refuse = |why: String| {
        CliError::input(
            format!("{flag} `{}` unzulässig: {why}", path.display()),
            "Ziel außerhalb des Datenverzeichnisses in einem vorhandenen Ordner wählen".into(),
        )
    };
    let target = match std::fs::metadata(path) {
        Ok(meta) if meta.is_dir() => return Err(refuse("ist ein Verzeichnis".into())),
        // Geräte und Pipes (`/dev/stdout`) liegen nicht im Datenverzeichnis.
        Ok(meta) if !meta.is_file() => return Ok(()),
        Ok(_) => std::fs::canonicalize(path).map_err(|e| refuse(e.to_string()))?,
        Err(_) if std::fs::symlink_metadata(path).is_ok() => {
            return Err(refuse("Verweis ohne Ziel".into()))
        }
        Err(_) => {
            let name = path
                .file_name()
                .ok_or_else(|| refuse("kein Dateiname".into()))?;
            std::fs::canonicalize(parent_of(path))
                .map_err(|e| refuse(e.to_string()))?
                .join(name)
        }
    };
    let store = std::fs::canonicalize(data_dir).map_err(|e| refuse(e.to_string()))?;
    if target.starts_with(&store) {
        return Err(refuse("liegt im Datenverzeichnis".into()));
    }
    if let Some(key) = env.get(key_source::KEY_FILE_VAR) {
        // Eine nicht auflösbare Schlüsseldatei meldet das Öffnen des Stores.
        if std::fs::canonicalize(key).is_ok_and(|key| key == target) {
            return Err(refuse("ist die Schlüsseldatei".into()));
        }
    }
    Ok(())
}

fn parent_of(path: &Path) -> &Path {
    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    }
}

/// Schreibt eine Datei dauerhaft: erst vollständig daneben, dann umbenennen. So steht nach
/// einem Abbruch nie ein halber Bericht oder Beleg unter dem Zielnamen.
fn write_durably(path: &Path, content: &[u8]) -> std::io::Result<()> {
    let target = match std::fs::metadata(path) {
        Ok(meta) if !meta.is_file() => return std::fs::write(path, content),
        Ok(_) => std::fs::canonicalize(path)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => path.to_path_buf(),
        Err(e) => return Err(e),
    };
    let mut temp = target.clone().into_os_string();
    temp.push(format!(".tmp-{}", std::process::id()));
    let temp = PathBuf::from(temp);
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    let written = file
        .write_all(content)
        .and_then(|()| contextra_sys::durable::sync_file_all(&file))
        .and_then(|()| std::fs::rename(&temp, &target));
    if let Err(e) = written {
        if let Err(cleanup) = std::fs::remove_file(&temp) {
            tracing::warn!(error = %cleanup, "Zwischendatei bleibt liegen");
        }
        return Err(e);
    }
    #[cfg(unix)]
    contextra_sys::sync_dir(parent_of(&target))?;
    Ok(())
}

fn write_output(what: &str, path: &Path, content: &[u8]) -> Result<(), CliError> {
    write_durably(path, content).map_err(|e| {
        CliError::internal(
            format!("{what} nicht schreibbar ({}): {e}", path.display()),
            "Zielpfad und Schreibrechte prüfen".into(),
        )
    })
}

/// Führt Ergebnis, Abschlussfehler und das Schreiben von Bericht oder Beleg zusammen. Die
/// Ausgabe geht nie verloren, und ein fachlicher Code (7, 10) wird nicht durch den
/// Schreibfehler verdeckt.
fn settle(
    out: String,
    code: u8,
    close_err: Option<CliError>,
    written: Result<(), CliError>,
) -> Result<(String, u8), CliError> {
    let Err(failed) = written else {
        return apply_close_error(out, code, close_err);
    };
    if let Some(close) = close_err {
        tracing::error!(error = %failed.message(), "Schreiben ebenfalls gescheitert");
        return Err(close.with_stdout(out));
    }
    if code == 0 {
        return Err(failed.with_stdout(out));
    }
    Err(CliError::finding(code, failed.message().into(), failed.hint().into()).with_stdout(out))
}

/// Fehler beim Schließen nach gelungenem Auftrag. `Conflict` heißt hier: Das Geschriebene ist
/// dauerhaft, aber gelöschte Daten liegen noch auf der Platte (`L-4`). Das ist eine nicht
/// belegte Löschung (Exit 7, `SPEC §9.3`), kein fremder Prozess.
pub(crate) fn close_failure(error: &ContextraError) -> CliError {
    if !matches!(error, ContextraError::Conflict(_)) {
        return CliError::from_contextra(error);
    }
    CliError::finding(
        EXIT_FINDING,
        format!(
            "Geschriebenes ist dauerhaft, aber gelöschte Daten liegen noch auf der Platte: {error}"
        ),
        "Dateirechte und laufende Sicherungen prüfen, der nächste Befehl holt das Entfernen nach; \
         Stand mit doctor oder verify-erased prüfen"
            .into(),
    )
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
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    let collection = collection_name(&args.collection)?;
    let json = args.json;
    let db = open_db(data_dir, Some(&args.embed), profile, env).await?;
    let result = db.ingest_path(&collection, &args.path).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db, profile).await;
    let (report, close_err) = finish_db_preserving(db, result).await?;
    let out = output::format_ingest(&report, json)?;
    if let Some(err) = close_err {
        return Err(err.with_stdout(out));
    }
    Ok(out)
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
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    let collection = collection_name(&args.collection)?;
    let json = args.json;
    let db = open_db(data_dir, Some(&args.embed), profile, env).await?;
    let result = db.search_text(&collection, &args.query, args.k).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db, profile).await;
    let (response, close_err) = finish_db_preserving(db, result).await?;
    let out = output::format_search(&response, json)?;
    if let Some(err) = close_err {
        return Err(err.with_stdout(out));
    }
    Ok(out)
}

/// Führt `contextra delete` aus: logisches Ausblenden (`Retired`, `B-851`, `SPEC §9.3`).
///
/// Für physische Entfernung `contextra erase --stage purged` oder `contextra purge` verwenden.
///
/// # Errors
/// Exit 3 (`NotFound`), wenn Collection oder Quelle unbekannt sind; Exit 10 (`EXIT_POLICY`)
/// bei `Restricted`; Exit 7 (`EXIT_FINDING`) bei nicht erreichter Stufe `Retired` oder
/// Abschluss-Restfehler.
pub async fn delete(
    data_dir: &Path,
    args: DeleteArgs,
    env: &BTreeMap<String, String>,
) -> Result<String, CliError> {
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    let collection = collection_name(&args.collection)?;
    let json = args.json;
    require_data_dir(data_dir)?;
    if let Some(path) = &args.report {
        check_output_path("--report", path, data_dir, env)?;
    }
    let db = open_db(data_dir, None, profile, env).await?;
    let options = SourceEraseOptions {
        soft: true,
        derived: args.derived,
        confirm_keep_derived: args.confirm_keep_derived,
        ..SourceEraseOptions::default()
    };
    let result = db.delete_source(&collection, &args.source, options).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db, profile).await;
    let (report, close_err) = finish_db_preserving(db, result).await?;

    let out = output::format_delete(&report, json)?;
    let written = match &args.report {
        Some(path) => output::format_delete_report(&report, contextra::unix_timestamp_s())
            .and_then(|content| write_output("Bericht", path, content.as_bytes())),
        None => Ok(()),
    };

    let verdict = match report.stage {
        Some(EraseStage::Retired) => return settle(out, 0, close_err, written).map(|(o, _)| o),
        Some(EraseStage::Restricted) => CliError::finding(
            EXIT_POLICY,
            "Quelle unterliegt einer Sperre (Restricted)".into(),
            "Aufbewahrungs- oder Sperrrichtlinie (LegalHold) prüfen".into(),
        ),
        other => CliError::finding(
            EXIT_FINDING,
            format!("Ausblenden nicht abgeschlossen: Stufe {other:?}"),
            "Stand mit doctor oder verify-erased prüfen".into(),
        ),
    };
    for failed in close_err.iter().chain(written.as_ref().err()) {
        tracing::error!(error = %failed.message(), "Folgefehler nach unvollständigem Ausblenden");
    }
    Err(verdict.with_stdout(out))
}

/// Führt `contextra erase` aus: mehrere Quellen in einem Löschauftrag (`--stage purged`),
/// Kryptolöschung (`--stage crypto-erased`) oder nur logisch (`--stage retired`). Liefert
/// Text und Exit-Code: siehe [`erase_exit`]; bei `--resume` `7` bei offener Löschung,
/// ausstehender Datei oder Hardlink. Ein nicht möglicher Plattenscan ist kein Löschfehler:
/// Der Nachweis steht in `stage`, der Grund in `disk_check`.
///
/// # Errors
/// Wenn der Store oder die Collection nicht geöffnet werden kann, der Löschauftrag scheitert
/// oder der Bericht nicht geschrieben werden kann.
pub async fn erase(
    data_dir: &Path,
    args: EraseArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    let (soft, await_level, target) = match args.stage {
        EraseStageArg::Retired => (true, AwaitLevel::Purged, EraseStage::Retired),
        EraseStageArg::CryptoErased => (false, AwaitLevel::CryptoErased, EraseStage::CryptoErased),
        EraseStageArg::Purged => (false, AwaitLevel::Purged, EraseStage::Purged),
    };
    require_data_dir(data_dir)?;
    if let Some(path) = &args.report {
        check_output_path("--report", path, data_dir, env)?;
    }
    if args.resume {
        let db = open_db(data_dir, None, profile, env).await?;
        let result = db.resume_erasures().await;
        let (backlog, close_err) = finish_db_preserving(db, result).await?;
        let hardlinked = contextra::hardlinked_files(data_dir)
            .map_err(|e| CliError::from_contextra(&e))?
            .len();
        let out = output::format_backlog(&backlog, hardlinked, args.json)?;
        let done = backlog.is_empty() && hardlinked == 0;
        return apply_close_error(out, if done { 0 } else { EXIT_FINDING }, close_err);
    }
    let collection = collection_name(&args.collection)?;
    let db = open_db(data_dir, None, profile, env).await?;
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
        let (previews, close_err) = finish_db_preserving(db, result).await?;
        let out = output::format_preview(&previews, args.json)?;
        return apply_close_error(out, 0, close_err);
    }
    let options = SourceEraseOptions {
        soft,
        reason: args.reason,
        derived: args.derived,
        confirm_keep_derived: args.confirm_keep_derived,
        await_level,
        ..SourceEraseOptions::default()
    };
    let result = db.erase_batch(&collection, args.sources, options).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db, profile).await;
    let (batch, close_err) = finish_db_preserving(db, result).await?;
    let timestamp = contextra::unix_timestamp_s();

    let failed: Vec<u8> = batch
        .sources
        .iter()
        .filter_map(|s| s.outcome.as_ref().err())
        .map(exit_code_for)
        .collect();
    let code = erase_exit(
        batch.report.occurrences > 0 || external_copy(&batch.report.exceptions),
        &failed,
        held_stage(batch.report.stage, &batch.report.exceptions),
        target,
    );
    let out = output::format_erase_batch(&batch, args.json, true, timestamp)?;
    let written = match &args.report {
        Some(path) => output::format_erase_batch(&batch, true, false, timestamp)
            .and_then(|content| write_output("Bericht", path, content.as_bytes())),
        None => Ok(()),
    };
    settle(out, code, close_err, written)
}

fn legal_hold(exceptions: &[ErasureException]) -> bool {
    exceptions
        .iter()
        .any(|e| matches!(e, ErasureException::LegalHold { .. }))
}

/// Eine Sperre in den Ausnahmen ist nie `Purged` (`L-8`), auch wenn die Stufe es behauptet.
fn held_stage(stage: Option<EraseStage>, exceptions: &[ErasureException]) -> Option<EraseStage> {
    if legal_hold(exceptions) {
        Some(EraseStage::Restricted)
    } else {
        stage
    }
}

/// Führt `contextra drop-collection` aus: entfernt eine gesamte Collection (außer `"default"`)
/// dauerhaft und physisch (`AP6`, `SPEC §9.3`).
///
/// # Errors
/// `NotFound` ohne Datenverzeichnis oder bei unbekannter Collection, `InvalidInput` für
/// `"default"`, `PolicyViolation` (Exit `10`) bei `--keep-derived` ohne
/// `--confirm-keep-derived` (`B-765`), sonst Store-Fehler.
pub async fn drop_collection(
    data_dir: &Path,
    args: DropCollectionArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    let collection = collection_name(&args.collection)?;
    require_data_dir(data_dir)?;
    let db = open_db(data_dir, None, profile, env).await?;
    let options = SourceEraseOptions {
        soft: false,
        reason: args.reason,
        derived: args.derived,
        confirm_keep_derived: args.confirm_keep_derived,
        ..SourceEraseOptions::default()
    };
    let result = contextra::drop_collection(&db, &collection, options).await;
    if result.is_ok() {
        enforce_deadline(&db, profile).await;
    }
    let (report, close_err) = finish_db_preserving(db, result).await?;
    let code = erase_exit(
        report.occurrences > 0 || external_copy(&report.exceptions),
        &[],
        held_stage(report.stage, &report.exceptions),
        EraseStage::Purged,
    );
    let out = output::format_delete(&report, args.json)?;
    apply_close_error(out, code, close_err)
}

/// Führt `contextra erase-tenant` aus: entfernt den gesamten Mandanten einschließlich
/// `"default"` dauerhaft und physisch (`AP6`, `SPEC §9.3`).
///
/// # Errors
/// `NotFound` ohne Datenverzeichnis, `PolicyViolation` (Exit `10`) bei `--keep-derived` ohne
/// `--confirm-keep-derived` (`B-765`), sonst Store-Fehler.
pub async fn erase_tenant(
    data_dir: &Path,
    args: EraseTenantArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    require_data_dir(data_dir)?;
    let db = open_db(data_dir, None, profile, env).await?;
    let options = SourceEraseOptions {
        soft: false,
        reason: args.reason,
        derived: args.derived,
        confirm_keep_derived: args.confirm_keep_derived,
        ..SourceEraseOptions::default()
    };
    let result = contextra::erase_tenant(&db, options).await;
    let (report, close_err) = finish_db_preserving(db, result).await?;
    let code = erase_exit(
        report.occurrences > 0 || external_copy(&report.exceptions),
        &[],
        held_stage(report.stage, &report.exceptions),
        EraseStage::Purged,
    );
    let out = output::format_delete(&report, args.json)?;
    apply_close_error(out, code, close_err)
}

/// Entfernter Inhalt besteht unter einem zweiten Dateinamen fort (`D-222` Nr. 6).
fn external_copy(exceptions: &[ErasureException]) -> bool {
    exceptions
        .iter()
        .any(|e| matches!(e, ErasureException::ExternalHardlink { .. }))
}

/// Exit-Code eines Löschauftrags (`D-230`, `SPEC §9.3`). `7` bei Resten, Kopien unter zweitem
/// Namen oder unklarem Ausgang einer Quelle, sonst der Code der ersten gescheiterten Quelle.
/// Ohne Fehler: `10` (`EXIT_POLICY`) bei `Restricted`, unterhalb von `target` (etwa früher
/// gefundener Rest, gescheiterte Ableitung) `7`.
fn erase_exit(residue: bool, failed: &[u8], stage: Option<EraseStage>, target: EraseStage) -> u8 {
    if residue || failed.contains(&EXIT_FINDING) {
        EXIT_FINDING
    } else if let Some(&first) = failed.first() {
        first
    } else if stage == Some(EraseStage::Restricted) {
        EXIT_POLICY
    } else if stage != Some(target) {
        EXIT_FINDING
    } else {
        0
    }
}

/// Führt `contextra purge` aus: entfernt alle zurückgezogenen Quellen und überschriebenen
/// Fassungen aller Collections physisch. Exit `7`, wenn der Plattenscan Reste findet, `10` bei
/// einer Sperre (`Restricted`).
///
/// # Errors
/// `NotFound` ohne Datenverzeichnis, sonst Store-Fehler.
pub async fn purge(
    data_dir: &Path,
    args: PurgeArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    require_data_dir(data_dir)?;
    let db = open_db(data_dir, None, profile, env).await?;
    let result = db.purge().await;
    let (report, close_err) = finish_db_preserving(db, result).await?;
    // Direkt statt über `PurgeSchedule`: Ein ausdrücklicher Aufruf wartet keine Frist ab.
    let code = erase_exit(
        report.occurrences > 0 || external_copy(&report.exceptions),
        &[],
        held_stage(report.stage, &report.exceptions),
        EraseStage::Purged,
    );
    let out = output::format_delete(&report, args.json)?;
    apply_close_error(out, code, close_err)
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

/// Führt `contextra verify-erased` aus. Exit-Code für eine Quelle: `0` nur mit Löschbeleg ohne
/// Kopie unter zweitem Dateinamen, `10` wenn der Beleg eine Sperre (`LegalHold`) nennt, `3` wenn
/// nichts über sie bekannt ist, sonst `7`. Für `--bytes`: `0` nur, wenn Dateien lesbar geprüft
/// wurden und nichts fanden, sonst `7`. `--proof-out` schreibt nur bei belegter Löschung.
///
/// # Errors
/// `NotFound` ohne Datenverzeichnis, `InvalidInput` bei leerem Ziel, sonst I/O- und Store-Fehler.
pub async fn verify_erased(
    data_dir: &Path,
    args: VerifyErasedArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    let source = match args.target {
        VerifyTarget::Bytes(marker) => {
            require_data_dir(data_dir)?;
            let report = contextra::scan_bytes(data_dir, &marker)
                .map_err(|e| CliError::from_contextra(&e))?;
            // Ohne geprüfte Datei oder mit zweitem Dateinamen belegt „kein Treffer“ nichts.
            let clean = report.hits == 0
                && !report.encrypted
                && report.files_scanned > 0
                && report.hardlinked_files.is_empty();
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
    if let Some(path) = &args.proof_out {
        check_output_path("--proof-out", path, data_dir, env)?;
    }
    let db = open_db(data_dir, None, profile, env).await?;
    let want_proof = args.proof_out.is_some();
    let result = async {
        let report = db.verify_erased(collection.as_ref(), &source).await?;
        let mut proofs = Vec::new();
        if want_proof {
            let cols = match &collection {
                Some(name) => vec![name.clone()],
                None => db.collections().await?,
            };
            for name in cols {
                proofs.extend(contextra::deletion_proof(&db, &name, &source).await?);
            }
        }
        Ok::<_, ContextraError>((report, proofs))
    }
    .await;
    let ((report, proofs), close_err) = finish_db_preserving(db, result).await?;
    let out = output::format_verify_erased(&report, args.json)?;
    let exceptions = report.exceptions.as_deref().unwrap_or_default();
    let external = !report.hardlinked_files.is_empty() || external_copy(exceptions);
    let purged = matches!(report.evidence, ErasureEvidence::Purged { .. });
    let code = match report.evidence {
        ErasureEvidence::Purged { .. } if external => EXIT_FINDING,
        ErasureEvidence::Purged { .. } if legal_hold(exceptions) => EXIT_POLICY,
        ErasureEvidence::Purged { .. } => 0,
        ErasureEvidence::Unknown => exit_code(contextra::ErrorClass::NotFound),
        _ => EXIT_FINDING,
    };
    let written = match &args.proof_out {
        Some(path) => export_proof(path, purged, &proofs),
        None => Ok(()),
    };
    settle(out, code, close_err, written)
}

/// Schreibt den Beleg nur, wenn die Quelle jetzt belegt gelöscht ist: Ein Beleg aus einer
/// früheren Löschung sagt nichts über den heutigen Bestand.
fn export_proof(path: &Path, purged: bool, proofs: &[Vec<u8>]) -> Result<(), CliError> {
    if !purged {
        return Err(CliError::finding(
            EXIT_FINDING,
            "Kein Löschnachweis exportiert: Die Quelle ist nicht belegt gelöscht".into(),
            "Erst erase --stage purged ausführen".into(),
        ));
    }
    match proofs {
        [] => Err(CliError::from_contextra(&ContextraError::NotFound(
            "Kein signierter Löschnachweis (DeletionProofV4) für diese Quelle vorhanden".into(),
        ))),
        [proof] => write_output("Löschnachweis", path, proof),
        _ => Err(CliError::input(
            format!(
                "Löschnachweise in {} Collections; keiner steht für alle",
                proofs.len()
            ),
            "Mit --collection je Collection einen Beleg exportieren".into(),
        )),
    }
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn decode_hex_fixed<const N: usize>(raw: &str) -> Option<[u8; N]> {
    let bytes = raw.as_bytes();
    if bytes.len() != N * 2 {
        return None;
    }
    let mut out = [0u8; N];
    for (dst, pair) in out.iter_mut().zip(bytes.chunks_exact(2)) {
        let &[hi, lo] = pair.first_chunk::<2>()?;
        let hi = hex_nibble(hi)?;
        let lo = hex_nibble(lo)?;
        *dst = (hi << 4) | lo;
    }
    Some(out)
}

/// Größter `DeletionProofV4`: 271 Bytes plus 1 872 Ausnahmen (`D-216`).
const MAX_PROOF_FILE_BYTES: u64 = 64 * 1024;
/// 64 Hex-Zeichen samt Zeilenende mit Reserve.
const MAX_PUBKEY_FILE_BYTES: u64 = 1024;

/// Liest höchstens `max` Bytes; `None`, wenn die Datei größer ist.
fn read_bounded(path: &Path, max: u64) -> std::io::Result<Option<Vec<u8>>> {
    let mut content = Vec::new();
    std::fs::File::open(path)?
        .take(max.saturating_add(1))
        .read_to_end(&mut content)?;
    let fits = u64::try_from(content.len()).is_ok_and(|len| len <= max);
    Ok(fits.then_some(content))
}

fn load_pubkey(spec: &str) -> Result<[u8; 32], CliError> {
    let trimmed = spec.trim();
    if let Some(key) = decode_hex_fixed::<32>(trimmed) {
        return Ok(key);
    }
    let raw = read_bounded(Path::new(spec), MAX_PUBKEY_FILE_BYTES).map_err(|e| {
        CliError::input(
            format!("Prüfschlüssel weder gültiger 64-Hex-Wert noch lesbare Datei ({spec}): {e}"),
            "64 Hex-Zeichen oder Pfad zu einer Datei mit 32 Rohbytes bzw. 64 Hex-Zeichen angeben"
                .into(),
        )
    })?;
    let raw = raw.ok_or_else(|| {
        CliError::input(
            format!("Prüfschlüsseldatei ({spec}) ist zu groß"),
            "Öffentlichen Ed25519-Prüfschlüssel aus `contextra doctor --json` verwenden".into(),
        )
    })?;
    if raw.len() == 32 {
        if let Ok(key) = <[u8; 32]>::try_from(raw.as_slice()) {
            return Ok(key);
        }
    }
    if let Ok(text) = std::str::from_utf8(&raw) {
        if let Some(key) = decode_hex_fixed::<32>(text.trim()) {
            return Ok(key);
        }
    }
    Err(CliError::input(
        format!(
            "Prüfschlüsseldatei ({spec}) hat weder 32 Rohbytes noch 64 Hex-Zeichen ({} Bytes)",
            raw.len()
        ),
        "Öffentlichen Ed25519-Prüfschlüssel aus `contextra doctor --json` verwenden".into(),
    ))
}

/// Führt `contextra verify-proof` offline ohne Datenbank aus (`B-851`, `SPEC §9.3`, `D-230`).
///
/// # Errors
/// Exit `2` bei ungültigen Argumenten (`--pubkey`/`--store-id`), Exit `3` bei fehlender
/// Beleg-Datei, Exit `8` (`EXIT_PROOF_INVALID`) bei Manipulation, falschem Schlüssel, falscher
/// `store_id`, ungültigem TLV-Format oder unbekanntem Algorithmus.
pub fn verify_proof(args: &VerifyProofArgs) -> Result<String, CliError> {
    let pubkey = load_pubkey(&args.pubkey)?;
    let store_id = decode_hex_fixed::<16>(args.store_id.trim()).ok_or_else(|| {
        CliError::input(
            format!(
                "Ungültige --store-id (erwartet 32 Hex-Zeichen): {}",
                args.store_id
            ),
            "Store-ID aus `contextra doctor --json` als 32 Hex-Zeichen übergeben".into(),
        )
    })?;
    let bytes = read_bounded(&args.proof_file, MAX_PROOF_FILE_BYTES).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            CliError::from_contextra(&ContextraError::NotFound(
                format!("Beleg-Datei nicht gefunden: {}", args.proof_file.display()).into(),
            ))
        } else {
            CliError::from_contextra(&ContextraError::from(e))
        }
    })?;
    let bytes = bytes.ok_or_else(|| {
        CliError::finding(
            EXIT_PROOF_INVALID,
            "Löschnachweis ungültig: Datei ist größer als jeder Beleg".into(),
            "Beleg-Datei prüfen".into(),
        )
    })?;
    let proof = contextra::verify_deletion_proof(&bytes, &pubkey, &store_id).map_err(|e| {
        CliError::finding(
            EXIT_PROOF_INVALID,
            format!("Löschnachweis ungültig: {e}"),
            "Beleg-Datei, öffentlichen Schlüssel (--pubkey) und Store-ID (--store-id) prüfen"
                .into(),
        )
    })?;
    output::format_verify_proof(&proof, args.json)
}

/// Exit-Code bei degradiertem Embedder (`ErrorClass::Degraded`).
pub const EXIT_DEGRADED: u8 = 6;
/// Exit-Code bei Befund an WAL oder Löschung (`ErrorClass::Integrity`).
pub const EXIT_FINDING: u8 = 7;

/// Führt `contextra doctor` aus (`B-32`): öffnet den Store (prüft damit Format und
/// Schlüsselkopf), danach rein lesende Diagnose. Liefert Text und Exit-Code
/// (0 gesund, 6 Embedder nicht erreichbar oder Vektoren verloren, 7 WAL-Befund, offene
/// Löschungen oder überfällig Zurückgezogenes).
///
/// # Errors
/// Wenn der Store nicht geöffnet werden kann oder die Prüfung selbst scheitert.
pub async fn doctor(
    data_dir: &Path,
    args: DoctorArgs,
    env: &BTreeMap<String, String>,
) -> Result<(String, u8), CliError> {
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
    let db = open_db(data_dir, Some(&args.embed), profile, env).await?;
    let result = db.doctor().await;
    let (report, close_err) = finish_db_preserving(db, result).await?;
    let code = doctor_exit(&report, profile, contextra::unix_timestamp_s());
    let healthy = report.healthy() && code == 0;
    let out = output::format_doctor_checked(&report, healthy, args.json)?;
    apply_close_error(out, code, close_err)
}

/// Exit-Code von `doctor`. Zurückgezogenes über der Löschfrist ist ein Befund (`D-230`).
fn doctor_exit(report: &DoctorReport, profile: DeploymentProfile, now_s: u64) -> u8 {
    let deadline_s = PurgeDeadline::for_profile(profile).duration().as_secs();
    // Unbekanntes Alter gilt als fällig, ebenso ein Retire nach der jetzigen Wanduhr.
    let overdue = report.retired_records > 0
        && (report.retired_age_unknown > 0
            || report.oldest_retired_at_ms.is_some_and(|ms| {
                now_s
                    .checked_sub(ms / 1000)
                    .is_none_or(|age| age >= deadline_s)
            }));
    if output::wal_has_findings(&report.wal) || !report.erasures.is_empty() || overdue {
        EXIT_FINDING
    } else if report.provider_unreachable || report.lost_vector_segments > 0 {
        EXIT_DEGRADED
    } else {
        0
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn erase_exit_meldet_erfolg_nur_mit_erreichter_stufe() {
        let purged = Some(EraseStage::Purged);
        let target = EraseStage::Purged;
        assert_eq!(erase_exit(false, &[], purged, target), 0);
        let retired = EraseStage::Retired;
        assert_eq!(erase_exit(false, &[], Some(retired), retired), 0);
        let crypto = EraseStage::CryptoErased;
        assert_eq!(erase_exit(false, &[], Some(crypto), crypto), 0);
        // Ohne Fehler je Quelle, aber nicht am Ziel: nie Erfolg; `Restricted` ergibt Policy (10).
        for stage in [None, Some(EraseStage::Purging)] {
            assert_eq!(
                erase_exit(false, &[], stage, target),
                EXIT_FINDING,
                "{stage:?}"
            );
        }
        assert_eq!(
            erase_exit(false, &[], Some(EraseStage::Restricted), target),
            EXIT_POLICY
        );
        assert_eq!(erase_exit(true, &[3], None, target), EXIT_FINDING);
        assert_eq!(erase_exit(false, &[3, 10], None, target), 3);
        assert_eq!(erase_exit(false, &[10], None, target), 10);
        // Ein unklarer Ausgang verschwindet nicht hinter „nicht gefunden“.
        assert_eq!(
            erase_exit(false, &[3, EXIT_FINDING], None, target),
            EXIT_FINDING
        );
    }

    #[test]
    fn doctor_meldet_ueberfaellige_daten() {
        let frist = PurgeDeadline::Base.duration().as_secs();
        let now = 10 * frist;
        let mut report = DoctorReport::default();
        report.retired_records = 1;
        report.oldest_retired_at_ms = Some((now - frist + 1) * 1000);
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Standard, now),
            0,
            "innerhalb der Frist"
        );
        report.oldest_retired_at_ms = Some(now * 1000 + 999);
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Standard, now),
            0,
            "in derselben Sekunde"
        );
        report.oldest_retired_at_ms = Some((now - frist) * 1000);
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Standard, now),
            EXIT_FINDING,
            "Frist erreicht"
        );
        report.oldest_retired_at_ms = Some((now + 1) * 1000);
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Standard, now),
            EXIT_FINDING,
            "Uhr zurückgestellt"
        );
        report.oldest_retired_at_ms = None;
        report.retired_age_unknown = 1;
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Standard, now),
            EXIT_FINDING,
            "Alter unbekannt"
        );
    }

    #[test]
    fn b598_b812_profile_regulated_enforces_24h_deadline() {
        let h24 = PurgeDeadline::Regulated.duration().as_secs();
        let h25 = h24 + 3600;
        let now = 100 * h24;
        let mut report = DoctorReport::default();
        report.retired_records = 1;

        // 23 h 59 m 59 s alt: auch in `Regulated` noch innerhalb der 24-h-Frist.
        report.oldest_retired_at_ms = Some((now - h24 + 1) * 1000);
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Regulated, now),
            0,
            "unter 24 h noch im Rahmen"
        );
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Standard, now),
            0,
            "unter 7 d im Rahmen"
        );

        // 25 h alt: in `Standard` (7 d) ok, in `Regulated` (24 h) überfällig -> Exit 7.
        report.oldest_retired_at_ms = Some((now - h25) * 1000);
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Standard, now),
            0,
            "25 h ist unter 7 d"
        );
        assert_eq!(
            doctor_exit(&report, DeploymentProfile::Regulated, now),
            EXIT_FINDING,
            "25 h überschreitet 24 h in Regulated"
        );
    }
}

#[cfg(test)]
mod close_failure_tests {
    use super::*;

    #[test]
    fn rest_auf_der_platte_wird_nicht_als_fremder_prozess_gemeldet() {
        let error = ContextraError::Conflict("erasure pending unlink: 1 file(s) still held".into());
        let cli = close_failure(&error);
        assert_eq!(cli.exit_code(), EXIT_FINDING);
        assert!(
            cli.message().starts_with("Geschriebenes ist dauerhaft"),
            "{cli:?}"
        );
        assert!(cli.message().contains("pending unlink"), "{cli:?}");
        assert!(!cli.hint().contains("Anderer Prozess"), "{cli:?}");
    }

    #[test]
    fn andere_fehler_behaupten_keine_dauerhaftigkeit() {
        let error = ContextraError::Storage("flush".into());
        assert_eq!(close_failure(&error), CliError::from_contextra(&error));
    }

    #[test]
    fn apply_close_error_gibt_close_fehler_vorrang_und_behaelt_ausgabe() {
        let err = close_failure(&ContextraError::Conflict("pending unlink".into()));
        for code in [0u8, 3, 6, 7, 10] {
            let res = apply_close_error("{\"k\":1}".into(), code, Some(err.clone()));
            assert_eq!(res, Err(err.clone().with_stdout("{\"k\":1}".into())));
        }
        assert_eq!(
            apply_close_error("ok".into(), 3, None),
            Ok(("ok".into(), 3))
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod output_file_tests {
    use super::*;

    #[test]
    fn settle_behaelt_ausgabe_und_fachlichen_code() {
        let failed = || Err(CliError::internal("Bericht weg".into(), "h".into()));
        let err = settle("out".into(), EXIT_FINDING, None, failed()).unwrap_err();
        assert_eq!((err.exit_code(), err.stdout()), (EXIT_FINDING, Some("out")));
        let err = settle("out".into(), 0, None, failed()).unwrap_err();
        assert_eq!((err.exit_code(), err.stdout()), (1, Some("out")));
        let close = close_failure(&ContextraError::Conflict("pending unlink".into()));
        let err = settle("out".into(), 0, Some(close), failed()).unwrap_err();
        assert_eq!((err.exit_code(), err.stdout()), (EXIT_FINDING, Some("out")));
    }

    #[test]
    fn sperre_in_ausnahmen_ist_nie_purged() {
        let hold = [ErasureException::LegalHold {
            checkpoint: "c".into(),
        }];
        let stage = held_stage(Some(EraseStage::Purged), &hold);
        assert_eq!(
            erase_exit(false, &[], stage, EraseStage::Purged),
            EXIT_POLICY
        );
        assert_eq!(
            held_stage(Some(EraseStage::Purged), &[]),
            Some(EraseStage::Purged)
        );
    }

    #[test]
    fn beleg_nur_bei_belegter_loeschung_und_eindeutig() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("beleg.tlv");
        let one = vec![vec![1u8, 2, 3]];
        assert_eq!(
            export_proof(&path, false, &one).unwrap_err().exit_code(),
            EXIT_FINDING
        );
        assert_eq!(export_proof(&path, true, &[]).unwrap_err().exit_code(), 3);
        let two = vec![vec![1u8], vec![2u8]];
        assert_eq!(export_proof(&path, true, &two).unwrap_err().exit_code(), 2);
        assert!(!path.exists());
        export_proof(&path, true, &one).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), [1, 2, 3]);
        // Keine Zwischendatei bleibt zurück.
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn begrenztes_lesen_lehnt_zu_grosse_dateien_ab() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("f");
        std::fs::write(&path, [0u8; 9]).unwrap();
        assert_eq!(read_bounded(&path, 9).unwrap(), Some(vec![0u8; 9]));
        assert_eq!(read_bounded(&path, 8).unwrap(), None);
    }
}
