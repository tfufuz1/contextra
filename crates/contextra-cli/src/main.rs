//! Binary `contextra` (`D-48`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::{IsTerminal, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use contextra_cli::error::{CliError, EXIT_POLICY};
use contextra_cli::{commands, config, mcp, parse, take_key_file, Command, USAGE};
use contextra_mcp::key_source;
use tracing_subscriber::EnvFilter;

/// Umgebung ohne Nicht-UTF-8-Einträge. `std::env::vars()` würde dort paniken (CL-4).
fn environment() -> BTreeMap<String, String> {
    std::env::vars_os()
        .filter_map(|(k, v)| match (k.into_string(), v.into_string()) {
            (Ok(k), Ok(v)) => Some((k, v)),
            _ => None,
        })
        .collect()
}

/// Logging einmal für alle Befehle: stderr, Filter aus `CONTEXTRA_LOG` oder `RUST_LOG`,
/// Standardstufe `warn`, ANSI nur bei Terminal (CL-12).
fn init_logging(env: &BTreeMap<String, String>) {
    let spec = env
        .get("CONTEXTRA_LOG")
        .or_else(|| env.get("RUST_LOG"))
        .map_or("warn", String::as_str);
    let filter = EnvFilter::try_new(spec).unwrap_or_else(|e| {
        complain(&format!(
            "contextra: Logfilter `{spec}` ungültig ({e}), es gilt `warn`"
        ));
        EnvFilter::new("warn")
    });
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();
}

fn build_runtime() -> Result<tokio::runtime::Runtime, CliError> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| {
            CliError::internal(
                format!("Laufzeit nicht startbar: {e}"),
                "Ressourcen prüfen".into(),
            )
        })
}

/// Löst das Datenverzeichnis auf und legt es an.
fn resolve_and_ensure_data_dir(
    arg: Option<PathBuf>,
    env: &BTreeMap<String, String>,
) -> Result<PathBuf, CliError> {
    let cwd = std::env::current_dir().map_err(|e| {
        CliError::internal(
            format!("Arbeitsverzeichnis unbekannt: {e}"),
            "Prozess aus einem existierenden Verzeichnis starten".into(),
        )
    })?;
    let dir = config::resolve_data_dir(arg, env, config::Platform::current(), &cwd)?;
    config::ensure_data_dir(&dir)?;
    Ok(dir)
}

/// Löst das Datenverzeichnis auf, ohne es anzulegen (rein lesende Befehle).
fn resolve_existing_data_dir(
    arg: Option<PathBuf>,
    env: &BTreeMap<String, String>,
) -> Result<PathBuf, CliError> {
    let cwd = std::env::current_dir().map_err(|e| {
        CliError::internal(
            format!("Arbeitsverzeichnis unbekannt: {e}"),
            "Prozess aus einem existierenden Verzeichnis starten".into(),
        )
    })?;
    config::resolve_data_dir(arg, env, config::Platform::current(), &cwd)
}

/// Schreibt die Ausgabe nach stdout. `println!` würde bei geschlossener Pipe oder vollem Ziel
/// paniken.
fn emit(out: &str) -> Result<(), CliError> {
    let mut stdout = std::io::stdout().lock();
    let newline: &[u8] = if out.ends_with('\n') { b"" } else { b"\n" };
    stdout
        .write_all(out.as_bytes())
        .and_then(|()| stdout.write_all(newline))
        .and_then(|()| stdout.flush())
        .map_err(|e| {
            CliError::internal(
                format!("Ausgabe nicht schreibbar: {e}"),
                "Ziel von stdout prüfen; der Auftrag selbst wurde ausgeführt".into(),
            )
        })
}

/// Gibt aus und endet mit dem fachlichen Befund; er geht einem Ausgabefehler vor.
fn emit_with_code(out: &str, code: u8, message: &str) -> Result<(), CliError> {
    let written = emit(out);
    finding_exit(code, message)?;
    written
}

/// Übersetzt einen Befund-Exit-Code (6 degradiert, 7 WAL) in einen Fehler.
fn finding_exit(code: u8, message: &str) -> Result<(), CliError> {
    if code == 0 {
        return Ok(());
    }
    let hint = if code == EXIT_POLICY {
        "Aufbewahrungs- oder Sperrrichtlinie (LegalHold) prüfen"
    } else if code == commands::EXIT_DEGRADED {
        "Embedder prüfen oder --embedder none"
    } else {
        "Ausgabe prüfen; offene Löschungen mit erase --resume fortsetzen, überfällige Daten mit purge entfernen, WAL mit wal inspect --json"
    };
    Err(CliError::finding(code, message.into(), hint.into()))
}

fn run_command(cmd: Command, env: &BTreeMap<String, String>) -> Result<(), CliError> {
    match cmd {
        Command::Mcp(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            let runtime = build_runtime()?;
            let served = runtime.block_on(mcp::serve(&dir, args, env.clone()));
            // Nach einem Signal hängt der Lesethread von stdin noch im `read`; ein normales
            // Freigeben der Laufzeit wartete auf ihn.
            runtime.shutdown_background();
            served
        }
        Command::Ingest(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            emit(&build_runtime()?.block_on(commands::ingest(&dir, args, env))?)
        }
        Command::Search(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            emit(&build_runtime()?.block_on(commands::search(&dir, args, env))?)
        }
        Command::Delete(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            emit(&build_runtime()?.block_on(commands::delete(&dir, args, env))?)
        }
        Command::Erase(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = build_runtime()?.block_on(commands::erase(&dir, args, env))?;
            emit_with_code(&out, code, "erase nicht vollständig (siehe Ausgabe)")
        }
        Command::DropCollection(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) =
                build_runtime()?.block_on(commands::drop_collection(&dir, args, env))?;
            emit_with_code(
                &out,
                code,
                "drop-collection nicht vollständig (siehe Ausgabe)",
            )
        }
        Command::EraseTenant(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = build_runtime()?.block_on(commands::erase_tenant(&dir, args, env))?;
            emit_with_code(&out, code, "erase-tenant nicht vollständig (siehe Ausgabe)")
        }
        Command::Purge(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = build_runtime()?.block_on(commands::purge(&dir, args, env))?;
            emit_with_code(&out, code, "purge nicht vollständig (siehe Ausgabe)")
        }
        Command::VerifyErased(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) =
                build_runtime()?.block_on(commands::verify_erased(&dir, args, env))?;
            let written = emit(&out);
            if code == 0 {
                return written;
            }
            Err(CliError::finding(
                code,
                "Löschung nicht belegt (siehe Ausgabe)".into(),
                "Quelle und Collection prüfen; offene Löschungen mit erase --resume fortsetzen"
                    .into(),
            ))
        }
        Command::VerifyProof(args) => emit(&commands::verify_proof(&args)?),
        Command::Doctor(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = build_runtime()?.block_on(commands::doctor(&dir, args, env))?;
            emit_with_code(&out, code, "doctor meldet Befunde (siehe Ausgabe)")
        }
        Command::WalInspect(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = commands::wal_inspect(&dir, &args)?;
            emit_with_code(&out, code, "WAL-Befunde (siehe Ausgabe)")
        }
        Command::WalRepair(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            emit(&commands::wal_repair(&dir, &args)?)
        }
        Command::Reembed(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            emit(&commands::reembed(&dir, &args)?)
        }
        Command::Help | Command::Version => Ok(()),
    }
}

/// Meldung auf stderr. Scheitert auch das, bleibt der Exit-Code die Auskunft.
fn complain(message: &str) {
    match writeln!(std::io::stderr(), "{message}") {
        Ok(()) | Err(_) => {}
    }
}

/// Schreibt ggf. bereits erzeugte Ausgabe auf stdout, dann Ursache und nächsten Schritt auf
/// stderr, und liefert den Exit-Code.
fn report(e: &CliError) -> ExitCode {
    if let Some(Err(failed)) = e.stdout().map(emit) {
        complain(failed.message());
    }
    complain(&format!(
        "contextra: {}\nHinweis: {}",
        e.message(),
        e.hint()
    ));
    ExitCode::from(e.exit_code())
}

/// Ergänzt die Schlüsselquellen; ein nicht lesbarer Wert bricht ab, statt still
/// unverschlüsselt zu arbeiten.
fn add_key_sources(
    env: &mut BTreeMap<String, String>,
    key_file: Option<OsString>,
) -> Result<(), CliError> {
    let keys = key_source::process_key_env().map_err(|e| CliError::from_contextra(&e))?;
    env.extend(keys);
    if let Some(path) = key_file {
        key_source::apply_key_file_arg(env, path).map_err(|e| CliError::from_contextra(&e))?;
    }
    Ok(())
}

/// `--help` und `--version`.
fn print_info(text: &str) -> ExitCode {
    match emit(text) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => report(&e),
    }
}

fn main() -> ExitCode {
    let mut env = environment();
    init_logging(&env);
    let parsed = take_key_file(std::env::args_os().skip(1))
        .and_then(|(args, key_file)| Ok((parse(args.into_iter())?, key_file)));
    match parsed {
        Ok((Command::Help, _)) => print_info(USAGE),
        Ok((Command::Version, _)) => print_info(concat!("contextra ", env!("CARGO_PKG_VERSION"))),
        Ok((cmd, key_file)) => {
            match add_key_sources(&mut env, key_file).and_then(|()| run_command(cmd, &env)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => report(&e),
            }
        }
        Err(usage) => {
            complain(usage);
            ExitCode::from(2)
        }
    }
}
