//! Ausführung der CLI-Unterbefehle `ingest`, `search` und `delete`.
//!
//! Jeder Befehl öffnet die Fassade, führt genau eine Operation aus und ruft immer
//! `close().await` auf, bevor ein Ergebnis gemeldet wird.

use std::collections::BTreeMap;
use std::path::Path;

use contextra::builder::DeploymentProfile;
use contextra::{
    CollectionName, Contextra, ContextraError, DoctorReport, EraseOptions, EraseStage,
    ErasureEvidence, ErasureException, ProviderStatus, PurgeDeadline, PurgeSchedule,
    SourceEraseOptions,
};
use contextra_mcp::key_source;

use crate::config;
use crate::error::{exit_code, exit_code_for, CliError, EXIT_POLICY, EXIT_PROOF_INVALID};
use crate::output;
use crate::{
    DeleteArgs, DoctorArgs, EmbedderArgs, EraseArgs, EraseStageArg, IngestArgs, PurgeArgs,
    ReembedArgs, SearchArgs, VerifyErasedArgs, VerifyProofArgs, VerifyTarget, WalInspectArgs,
    WalRepairArgs,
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

/// Schreibt eine `--report`-Datei; ein vorgelagerter Abschlussfehler bleibt im Log erhalten,
/// falls das Schreiben selbst scheitert.
fn write_report_file(
    report_path: &Path,
    content: String,
    close_err: Option<&CliError>,
) -> Result<(), CliError> {
    std::fs::write(report_path, content).map_err(|e| {
        if let Some(close) = close_err {
            tracing::error!(
                error = %close.message(),
                "Abschluss vor fehlgeschlagenem Bericht ebenfalls gescheitert"
            );
        }
        CliError::internal(
            format!("Bericht nicht schreibbar ({}): {e}", report_path.display()),
            "Zielpfad und Schreibrechte prüfen".into(),
        )
    })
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
    let db = open_db(data_dir, None, profile, env).await?;
    let options = SourceEraseOptions {
        soft: true,
        derived: args.derived,
        ..SourceEraseOptions::default()
    };
    let result = db.delete_source(&collection, &args.source, options).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db, profile).await;
    let (report, close_err) = finish_db_preserving(db, result).await?;

    if let Some(report_path) = &args.report {
        let timestamp = contextra::unix_timestamp_s();
        let content = output::format_delete_report(&report, timestamp)?;
        write_report_file(report_path, content, close_err.as_ref())?;
    }

    let out = output::format_delete(&report, json)?;

    match report.stage {
        Some(EraseStage::Retired) => {
            if let Some(err) = close_err {
                return Err(err.with_stdout(out));
            }
            Ok(out)
        }
        Some(EraseStage::Restricted) => {
            if let Some(close) = &close_err {
                tracing::error!(
                    error = %close.message(),
                    "Abschluss nach Policy-Sperre ebenfalls gescheitert"
                );
            }
            Err(CliError::finding(
                EXIT_POLICY,
                "Quelle unterliegt einer Sperre (Restricted)".into(),
                "Aufbewahrungs- oder Sperrrichtlinie (LegalHold) prüfen".into(),
            )
            .with_stdout(out))
        }
        other => {
            if let Some(close) = &close_err {
                tracing::error!(
                    error = %close.message(),
                    "Abschluss nach unvollständigem Ausblenden ebenfalls gescheitert"
                );
            }
            Err(CliError::finding(
                EXIT_FINDING,
                format!("Ausblenden nicht abgeschlossen: Stufe {other:?}"),
                "Stand mit doctor oder verify-erased prüfen".into(),
            )
            .with_stdout(out))
        }
    }
}

/// Führt `contextra erase` aus: mehrere Quellen in einem Löschauftrag (`--stage purged`) oder
/// nur logisch (`--stage retired`). Liefert Text und Exit-Code: siehe [`erase_exit`]; bei
/// `--resume` `7` bei offener Löschung, ausstehender Datei oder Hardlink. Ein nicht möglicher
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
    let profile = config::resolve_profile(args.profile.as_deref(), env)?;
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
        ..SourceEraseOptions::default()
    };
    let result = db.erase_batch(&collection, args.sources, options).await;
    // Erst danach: Sonst wäre eine überfällige Quelle vor ihrem eigenen Auftrag fort.
    enforce_deadline(&db, profile).await;
    let (batch, close_err) = finish_db_preserving(db, result).await?;
    let timestamp = contextra::unix_timestamp_s();

    if let Some(report_path) = &args.report {
        let content = output::format_erase_batch(&batch, true, false, timestamp)?;
        write_report_file(report_path, content, close_err.as_ref())?;
    }

    let failed: Vec<u8> = batch
        .sources
        .iter()
        .filter_map(|s| s.outcome.as_ref().err())
        .map(exit_code_for)
        .collect();
    let target = if soft {
        EraseStage::Retired
    } else {
        EraseStage::Purged
    };
    let code = erase_exit(
        batch.report.occurrences > 0 || external_copy(&batch.report.exceptions),
        &failed,
        batch.report.stage,
        target,
    );
    let out = output::format_erase_batch(&batch, args.json, true, timestamp)?;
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
/// Fassungen aller Collections physisch. Exit `7`, wenn der Plattenscan Reste findet.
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
    let code = if report.stage != Some(EraseStage::Purged) || external_copy(&report.exceptions) {
        EXIT_FINDING
    } else {
        0
    };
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
/// Kopie unter zweitem Dateinamen, `3` wenn nichts über sie bekannt ist, sonst `7`. Für `--bytes`: `0` ohne Treffer, sonst `7`.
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
    let db = open_db(data_dir, None, profile, env).await?;
    let want_proof = args.proof_out.is_some();
    let result = async {
        let report = db.verify_erased(collection.as_ref(), &source).await?;
        let proof_bytes = if want_proof {
            let cols = match &collection {
                Some(name) => vec![name.clone()],
                None => db.collections().await?,
            };
            let mut found = None;
            for name in cols {
                if let Some(bytes) = contextra::deletion_proof(&db, &name, &source).await? {
                    found = Some(bytes);
                    break;
                }
            }
            found
        } else {
            None
        };
        Ok::<_, ContextraError>((report, proof_bytes))
    }
    .await;
    let ((report, proof_bytes), close_err) = finish_db_preserving(db, result).await?;
    if let Some(proof_path) = &args.proof_out {
        let Some(bytes) = proof_bytes else {
            if let Some(close) = &close_err {
                tracing::error!(
                    error = %close.message(),
                    "Abschluss vor fehlendem Beleg-Export ebenfalls gescheitert"
                );
            }
            return Err(CliError::from_contextra(&ContextraError::NotFound(
                "Kein signierter Löschnachweis (DeletionProofV4) für diese Quelle vorhanden".into(),
            )));
        };
        std::fs::write(proof_path, bytes).map_err(|e| {
            if let Some(close) = &close_err {
                tracing::error!(
                    error = %close.message(),
                    "Abschluss vor fehlgeschlagenem Beleg-Export ebenfalls gescheitert"
                );
            }
            CliError::internal(
                format!(
                    "Löschnachweis nicht schreibbar ({}): {e}",
                    proof_path.display()
                ),
                "Zielpfad und Schreibrechte prüfen".into(),
            )
        })?;
    }
    let out = output::format_verify_erased(&report, args.json)?;
    let external = !report.hardlinked_files.is_empty()
        || report.exceptions.as_deref().is_some_and(external_copy);
    let code = match report.evidence {
        ErasureEvidence::Purged { .. } if !external => 0,
        ErasureEvidence::Unknown => exit_code(contextra::ErrorClass::NotFound),
        _ => EXIT_FINDING,
    };
    apply_close_error(out, code, close_err)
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

fn load_pubkey(spec: &str) -> Result<[u8; 32], CliError> {
    let trimmed = spec.trim();
    if let Some(key) = decode_hex_fixed::<32>(trimmed) {
        return Ok(key);
    }
    let raw = std::fs::read(spec).map_err(|e| {
        CliError::input(
            format!("Prüfschlüssel weder gültiger 64-Hex-Wert noch lesbare Datei ({spec}): {e}"),
            "64 Hex-Zeichen oder Pfad zu einer Datei mit 32 Rohbytes bzw. 64 Hex-Zeichen angeben"
                .into(),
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
    let bytes = std::fs::read(&args.proof_file).map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            CliError::from_contextra(&ContextraError::NotFound(
                format!("Beleg-Datei nicht gefunden: {}", args.proof_file.display()).into(),
            ))
        } else {
            CliError::from_contextra(&ContextraError::from(e))
        }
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
    let out = output::format_doctor(&report, args.json)?;
    let code = doctor_exit(&report, profile, contextra::unix_timestamp_s());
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
