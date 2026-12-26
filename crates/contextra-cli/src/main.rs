//! Binary `contextra` (`D-48`).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::IsTerminal;
use std::path::PathBuf;
use std::process::ExitCode;

use contextra_cli::error::CliError;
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
        eprintln!("contextra: Logfilter `{spec}` ungültig ({e}), es gilt `warn`");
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

/// Übersetzt einen Befund-Exit-Code (6 degradiert, 7 WAL) in einen Fehler.
fn finding_exit(code: u8, message: &str) -> Result<(), CliError> {
    if code == 0 {
        return Ok(());
    }
    let hint = if code == commands::EXIT_DEGRADED {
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
            build_runtime()?.block_on(mcp::serve(&dir, args, env.clone()))
        }
        Command::Ingest(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            let out = build_runtime()?.block_on(commands::ingest(&dir, args, env))?;
            println!("{out}");
            Ok(())
        }
        Command::Search(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            let out = build_runtime()?.block_on(commands::search(&dir, args, env))?;
            print!("{out}");
            Ok(())
        }
        Command::Delete(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            let out = build_runtime()?.block_on(commands::delete(&dir, args, env))?;
            println!("{out}");
            Ok(())
        }
        Command::Erase(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = build_runtime()?.block_on(commands::erase(&dir, args, env))?;
            println!("{out}");
            finding_exit(code, "erase nicht vollständig (siehe Ausgabe)")
        }
        Command::Purge(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = build_runtime()?.block_on(commands::purge(&dir, args, env))?;
            println!("{out}");
            finding_exit(code, "purge nicht vollständig (siehe Ausgabe)")
        }
        Command::VerifyErased(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) =
                build_runtime()?.block_on(commands::verify_erased(&dir, args, env))?;
            println!("{out}");
            if code == 0 {
                return Ok(());
            }
            Err(CliError::finding(
                code,
                "Löschung nicht belegt (siehe Ausgabe)".into(),
                "Quelle und Collection prüfen; offene Löschungen mit erase --resume fortsetzen"
                    .into(),
            ))
        }
        Command::VerifyProof(args) => {
            let out = commands::verify_proof(&args)?;
            println!("{out}");
            Ok(())
        }
        Command::Doctor(args) => {
            let dir = resolve_and_ensure_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = build_runtime()?.block_on(commands::doctor(&dir, args, env))?;
            println!("{out}");
            finding_exit(code, "doctor meldet Befunde (siehe Ausgabe)")
        }
        Command::WalInspect(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            let (out, code) = commands::wal_inspect(&dir, &args)?;
            println!("{out}");
            finding_exit(code, "WAL-Befunde (siehe Ausgabe)")
        }
        Command::WalRepair(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            println!("{}", commands::wal_repair(&dir, &args)?);
            Ok(())
        }
        Command::Reembed(args) => {
            let dir = resolve_existing_data_dir(args.data_dir.clone(), env)?;
            println!("{}", commands::reembed(&dir, &args)?);
            Ok(())
        }
        Command::Help | Command::Version => Ok(()),
    }
}

/// Schreibt ggf. bereits erzeugte Ausgabe auf stdout, dann Ursache und nächsten Schritt auf
/// stderr, und liefert den Exit-Code.
fn report(e: &CliError) -> ExitCode {
    if let Some(out) = e.stdout() {
        if out.ends_with('\n') {
            print!("{out}");
        } else {
            println!("{out}");
        }
    }
    eprintln!("contextra: {}\nHinweis: {}", e.message(), e.hint());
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

fn main() -> ExitCode {
    let mut env = environment();
    init_logging(&env);
    let parsed = take_key_file(std::env::args_os().skip(1))
        .and_then(|(args, key_file)| Ok((parse(args.into_iter())?, key_file)));
    match parsed {
        Ok((Command::Help, _)) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok((Command::Version, _)) => {
            println!("contextra {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Ok((cmd, key_file)) => {
            match add_key_sources(&mut env, key_file).and_then(|()| run_command(cmd, &env)) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => report(&e),
            }
        }
        Err(usage) => {
            eprintln!("{usage}");
            ExitCode::from(2)
        }
    }
}
