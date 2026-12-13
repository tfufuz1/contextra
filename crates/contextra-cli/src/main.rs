//! Binary `contextra` (`D-48`). Grundgerüst: `mcp`.
//! Die übrigen Unterbefehle ergänzt WP `F0.4`.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::io::IsTerminal;
use std::process::ExitCode;

use contextra_cli::error::CliError;
use contextra_cli::{config, parse, Command, McpArgs, USAGE};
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

fn mcp(args: McpArgs, env: &BTreeMap<String, String>) -> Result<(), CliError> {
    let data_dir = data_dir(&args, env)?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| {
            CliError::internal(
                format!("Laufzeit nicht startbar: {e}"),
                "Ressourcen prüfen".into(),
            )
        })?;
    runtime.block_on(contextra_cli::mcp::serve(&data_dir, args, env.clone()))
}

/// Löst das Datenverzeichnis auf und legt es an.
fn data_dir(
    args: &McpArgs,
    env: &BTreeMap<String, String>,
) -> Result<std::path::PathBuf, CliError> {
    let cwd = std::env::current_dir().map_err(|e| {
        CliError::internal(
            format!("Arbeitsverzeichnis unbekannt: {e}"),
            "Prozess aus einem existierenden Verzeichnis starten".into(),
        )
    })?;
    let dir = config::resolve_data_dir(
        args.data_dir.clone(),
        env,
        config::Platform::current(),
        &cwd,
    )?;
    config::ensure_data_dir(&dir)?;
    Ok(dir)
}

/// Schreibt Ursache und nächsten Schritt auf stderr und liefert den Exit-Code.
fn report(e: &CliError) -> ExitCode {
    eprintln!("contextra: {}\nHinweis: {}", e.message(), e.hint());
    ExitCode::from(e.exit_code())
}

fn main() -> ExitCode {
    let env = environment();
    init_logging(&env);
    match parse(std::env::args_os().skip(1)) {
        Ok(Command::Mcp(args)) => match mcp(args, &env) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => report(&e),
        },
        Ok(Command::Help) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Command::Version) => {
            println!("contextra {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Err(usage) => {
            eprintln!("{usage}");
            ExitCode::from(2)
        }
    }
}
