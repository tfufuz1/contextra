// FILE-CONTEXT
// STAND:       2026-09-10T19:25:24Z (SESSION: ae8c2fb9)
// ZWECK:       Binary Entry Point for Contextra MCP Stdio JSON-RPC Server
// INVARIANTEN: Logs exclusively to stderr; stdout strictly reserved for JSON-RPC transport
// HOTSPOTS:    main()
// SIEHE AUCH:  ADR-010, crates/contextra-mcp/src/lib.rs

use contextra_mcp::{key_source, EmbeddingConfig, McpServer, NoEmbedder};
use contextra_types::ContextraError;
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

/// Exit-Code bei nicht belegter Löschung bzw. verbliebenen Resten (`SPEC §9.3`).
const EXIT_FINDING: u8 = 7;

/// Zeitlimit für den geordneten Abbau der periodischen Bereinigungsaufgabe (`B-806`).
const PURGE_SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

/// Name des Datenverzeichnisses im Standardpfad (wie `contextra` CLI, `B-811`).
const APP_DIR: &str = "contextra";

/// Veraltetes Vorgabeverzeichnis früherer Versionen im Arbeitsverzeichnis (`B-811`).
const LEGACY_DIR: &str = "contextra_data";

/// Umgebungsvariable für das Datenverzeichnis (wie `contextra` CLI, `B-811`).
const DATA_DIR_VAR: &str = "CONTEXTRA_DATA_DIR";

#[derive(Debug)]
struct ServerExit {
    code: u8,
    message: String,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct CliOptions {
    data_dir: Option<PathBuf>,
    provider: Option<String>,
    key_file: Option<PathBuf>,
    allow_write: bool,
    read_only: bool,
    allow_erase: bool,
}

#[derive(Debug, PartialEq, Eq)]
struct EffectivePermissions {
    allow_write: bool,
    allow_erase: bool,
    ignored_erase: bool,
}

fn set_data_dir(slot: &mut Option<PathBuf>, value: &str) -> Result<(), ServerExit> {
    if value.is_empty() {
        return Err(ServerExit::failure(
            "--data-dir / --db-path darf nicht leer sein",
        ));
    }
    if slot.is_some() {
        return Err(ServerExit::failure(
            "Datenverzeichnis nur einmal angeben (--data-dir oder --db-path)",
        ));
    }
    *slot = Some(PathBuf::from(value));
    Ok(())
}

fn parse_cli_args(args: &[String]) -> Result<CliOptions, ServerExit> {
    let mut opts = CliOptions::default();
    let mut iter = args.iter().skip(1);
    while let Some(arg) = iter.next() {
        if arg == "--data-dir" || arg == "--db-path" {
            let val = iter
                .next()
                .ok_or_else(|| ServerExit::failure(format!("{arg} braucht einen Pfad")))?;
            set_data_dir(&mut opts.data_dir, val)?;
        } else if let Some(val) = arg
            .strip_prefix("--data-dir=")
            .or_else(|| arg.strip_prefix("--db-path="))
        {
            set_data_dir(&mut opts.data_dir, val)?;
        } else if arg == "--provider" {
            let val = iter
                .next()
                .ok_or_else(|| ServerExit::failure("--provider braucht einen Wert"))?;
            opts.provider = Some(val.clone());
        } else if let Some(val) = arg.strip_prefix("--provider=") {
            opts.provider = Some(val.to_string());
        } else if arg == "--key-file" {
            let val = iter
                .next()
                .ok_or_else(|| ServerExit::failure("--key-file braucht einen Pfad"))?;
            opts.key_file = Some(PathBuf::from(val));
        } else if let Some(val) = arg.strip_prefix("--key-file=") {
            opts.key_file = Some(PathBuf::from(val));
        } else if arg == "--allow-write" {
            opts.allow_write = true;
        } else if arg == "--read-only" {
            opts.read_only = true;
        } else if arg == "--allow-erase" {
            opts.allow_erase = true;
        } else {
            // Ein Tippfehler bei `--read-only` oder `--data-dir` darf nicht still zu
            // Schreibrechten oder zum Standardverzeichnis führen.
            return Err(ServerExit::failure(format!(
                "unbekanntes Argument `{arg}`; erlaubt: --data-dir, --db-path, --provider, \
                 --key-file, --allow-write, --read-only, --allow-erase"
            )));
        }
    }
    Ok(opts)
}

fn resolve_permissions(opts: &CliOptions, write_allowed_by_env: bool) -> EffectivePermissions {
    let allow_write = if opts.read_only {
        false
    } else if opts.allow_write {
        true
    } else {
        write_allowed_by_env
    };
    let allow_erase = allow_write && opts.allow_erase;
    let ignored_erase = opts.allow_erase && !allow_write;
    EffectivePermissions {
        allow_write,
        allow_erase,
        ignored_erase,
    }
}

/// Liest die für die Datenverzeichnis-Auflösung relevanten Umgebungsvariablen.
///
/// Ein nicht-UTF-8-Wert in `CONTEXTRA_DATA_DIR` bricht ab, statt still auszuweichen.
fn path_env() -> Result<BTreeMap<String, String>, ServerExit> {
    path_env_from(std::env::vars_os())
}

fn path_env_from(
    vars: impl Iterator<Item = (OsString, OsString)>,
) -> Result<BTreeMap<String, String>, ServerExit> {
    let mut found = BTreeMap::new();
    for (name, value) in vars {
        if name.as_os_str() == DATA_DIR_VAR {
            let text = value.into_string().map_err(|_| {
                ServerExit::failure(format!("{DATA_DIR_VAR} ist kein gültiges UTF-8"))
            })?;
            found.insert(DATA_DIR_VAR.to_string(), text);
            continue;
        }
        for key in ["XDG_DATA_HOME", "HOME", "LOCALAPPDATA"] {
            if name.as_os_str() == key {
                if let Ok(text) = value.into_string() {
                    found.insert(key.to_string(), text);
                }
                break;
            }
        }
    }
    Ok(found)
}

fn default_data_dir(env: &BTreeMap<String, String>) -> Result<PathBuf, ServerExit> {
    let non_empty = |key: &str| env.get(key).filter(|v| !v.is_empty());
    let missing = |var: &str| {
        ServerExit::failure(format!(
            "Standard-Datenverzeichnis nicht bestimmbar: `{var}` fehlt \
             (--data-dir <PFAD> angeben oder {DATA_DIR_VAR} setzen)"
        ))
    };
    #[cfg(target_os = "windows")]
    let base = PathBuf::from(non_empty("LOCALAPPDATA").ok_or_else(|| missing("LOCALAPPDATA"))?);
    #[cfg(target_os = "macos")]
    let base = PathBuf::from(non_empty("HOME").ok_or_else(|| missing("HOME"))?)
        .join("Library/Application Support");
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = match non_empty("XDG_DATA_HOME").filter(|v| v.starts_with('/')) {
        Some(xdg) => PathBuf::from(xdg),
        None => {
            PathBuf::from(non_empty("HOME").ok_or_else(|| missing("HOME"))?).join(".local/share")
        }
    };
    Ok(base.join(APP_DIR))
}

/// Löst das Datenverzeichnis wie die CLI auf: `--data-dir`/`--db-path` vor
/// `CONTEXTRA_DATA_DIR` vor Plattform-Standardpfad (`B-811`).
fn resolve_data_dir(
    arg: Option<PathBuf>,
    env: &BTreeMap<String, String>,
    cwd: &Path,
) -> Result<PathBuf, ServerExit> {
    let path = match arg {
        Some(path) => path,
        None => match env.get(DATA_DIR_VAR).filter(|v| !v.is_empty()) {
            Some(value) => PathBuf::from(value),
            None => {
                if cwd.join(LEGACY_DIR).exists() {
                    return Err(ServerExit::failure(format!(
                        "altes Datenverzeichnis `{LEGACY_DIR}` im Arbeitsverzeichnis gefunden; \
                         mit --data-dir {LEGACY_DIR} weiter verwenden oder verschieben"
                    )));
                }
                default_data_dir(env)?
            }
        },
    };
    std::path::absolute(&path).map_err(|e| {
        ServerExit::failure(format!(
            "Datenverzeichnis `{}` nicht auflösbar: {e}",
            path.display()
        ))
    })
}

impl ServerExit {
    fn failure(message: impl Into<String>) -> Self {
        Self {
            code: 1,
            message: message.into(),
        }
    }

    fn from_display(error: impl std::fmt::Display) -> Self {
        Self::failure(error.to_string())
    }

    fn close_failure(error: &ContextraError) -> Self {
        if matches!(error, ContextraError::Conflict(_)) {
            Self {
                code: EXIT_FINDING,
                message: format!(
                    "Geschriebenes ist dauerhaft, aber gelöschte Daten liegen noch auf der Platte: {error}"
                ),
            }
        } else {
            Self::failure(format!("Abschluss fehlgeschlagen: {error}"))
        }
    }
}

fn write_stderr_line(message: &str) {
    let mut stderr = std::io::stderr().lock();
    if writeln!(stderr, "contextra-mcp-server: {message}").is_err() {
        // stderr ist selbst nicht beschreibbar; es bleibt nur der Exit-Code.
    }
}

/// `SIGTERM` und `SIGINT` beenden den Server wie EOF: mit `close()`. Die Handler werden
/// sofort registriert, damit ein Fehlschlag den Start abbricht.
#[cfg(unix)]
fn shutdown_signal() -> Result<impl std::future::Future<Output = ()>, ServerExit> {
    use tokio::signal::unix::{signal, SignalKind};
    let register = |kind| {
        signal(kind)
            .map_err(|e| ServerExit::failure(format!("Signalbehandlung nicht einrichtbar: {e}")))
    };
    let mut terminate = register(SignalKind::terminate())?;
    let mut interrupt = register(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
        tracing::info!("Abbruchsignal erhalten, Server schließt");
    })
}

#[cfg(not(unix))]
fn shutdown_signal() -> Result<impl std::future::Future<Output = ()>, ServerExit> {
    Ok(async {
        if let Err(e) = tokio::signal::ctrl_c().await {
            tracing::error!(error = %e, "Signalbehandlung ausgefallen");
            std::future::pending::<()>().await;
        }
    })
}

// Runtime explizit statt `#[tokio::main]`: das Makro erzeugt `allow(clippy::expect_used)`,
// das mit dem Zero-Panic-Gate (`-F`) kollidiert.
fn main() -> ExitCode {
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(e) => {
            write_stderr_line(&format!("Laufzeit nicht startbar: {e}"));
            return ExitCode::FAILURE;
        }
    };
    let result = runtime.block_on(run());
    // Nach einem Signal hängt der Lesethread von stdin noch im `read`; ein normales
    // Freigeben der Laufzeit wartete auf ihn.
    runtime.shutdown_background();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(ServerExit { code, message }) => {
            write_stderr_line(&message);
            ExitCode::from(code)
        }
    }
}

async fn run() -> Result<(), ServerExit> {
    // MCP-Protokoll: stdout ist für JSON-RPC reserviert — Logs ausschließlich nach stderr.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();

    let args: Vec<String> = std::env::args().collect();
    let cli = parse_cli_args(&args)?;

    let perms = resolve_permissions(&cli, contextra_mcp::is_write_allowed_by_env());
    if perms.ignored_erase {
        tracing::warn!("--allow-erase ohne --allow-write ignoriert; Löschwerkzeuge bleiben aus");
    }

    let cwd = std::env::current_dir()
        .map_err(|e| ServerExit::failure(format!("Arbeitsverzeichnis unbekannt: {e}")))?;
    let path_env = path_env()?;
    let data_dir = resolve_data_dir(cli.data_dir, &path_env, &cwd)?;

    let mut config = EmbeddingConfig::from_env();
    if let Some(val) = cli.provider {
        config.provider = val;
    }

    let mut key_env = key_source::process_key_env().map_err(ServerExit::from_display)?;
    if let Some(path) = cli.key_file {
        key_source::apply_key_file_arg(&mut key_env, path.into_os_string())
            .map_err(ServerExit::from_display)?;
    }
    key_source::create_data_dir(&data_dir).map_err(ServerExit::from_display)?;
    // Wie `contextra mcp`: Platz-Reserve aktivieren (`B-811`, `D-98`, `INV-ENOSPC-1`).
    let builder = contextra::builder(&data_dir).with_erase_reserve(true);
    let db = key_source::with_key_source(builder, &key_env)
        .map_err(ServerExit::from_display)?
        .build()
        .await
        .map_err(|e| ServerExit::from_display(key_source::explain_open_error(e, &key_env)))?;

    // D-48: ohne Provider degradiert starten; ein unbekannter Name bleibt ein Fehler.
    let embedder = if config.provider_opt().is_some() {
        config.build_provider().map_err(ServerExit::from_display)?
    } else {
        tracing::warn!("Kein Embedding-Provider konfiguriert, degradierter Modus (BM25)");
        NoEmbedder::shared()
    };
    let db = Arc::new(db);
    let server = Arc::new(
        McpServer::with_write_permission(db, embedder, perms.allow_write)
            .map_err(ServerExit::from_display)?
            .with_erase_enabled(perms.allow_erase),
    );

    let shutdown = shutdown_signal()?;
    let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
    let mut purge_task = tokio::spawn(Arc::clone(&server).run_purge_schedule_until(stop_rx));

    tracing::info!(
        data_dir = %data_dir.display(),
        allow_write = perms.allow_write,
        allow_erase = perms.allow_erase,
        provider = %config.provider,
        "Contextra MCP-Server gestartet (stdio transport)"
    );
    let stdio_res = Arc::clone(&server).run_stdio_until(shutdown).await;

    // Bereinigungsaufgabe immer vor `close()` beenden, damit alle `Arc`-Referenzen frei sind.
    let _ = stop_tx.send_replace(true);
    match tokio::time::timeout(PURGE_SHUTDOWN_TIMEOUT, &mut purge_task).await {
        Ok(Ok(())) => {}
        Ok(Err(join_err)) => {
            tracing::warn!(error = %join_err, "Bereinigungsaufgabe beim Beenden gescheitert");
        }
        Err(_elapsed) => {
            tracing::warn!(
                timeout_s = PURGE_SHUTDOWN_TIMEOUT.as_secs(),
                "Bereinigungsaufgabe beim Beenden zeitüberschritten, wird abgebrochen"
            );
            purge_task.abort();
            if let Err(join_err) = purge_task.await {
                if !join_err.is_cancelled() {
                    tracing::warn!(
                        error = %join_err,
                        "Bereinigungsaufgabe nach Abbruch gescheitert"
                    );
                }
            }
        }
    }

    let close_res = match Arc::try_unwrap(server) {
        Ok(server) => match Arc::try_unwrap(server.into_db()) {
            Ok(db) => db.close().await,
            Err(shared_db) => Err(ContextraError::Internal(
                format!(
                    "Datenbank beim Beenden noch {}x referenziert; close() nicht möglich",
                    Arc::strong_count(&shared_db)
                )
                .into(),
            )),
        },
        Err(shared_server) => Err(ContextraError::Internal(
            format!(
                "MCP-Server beim Beenden noch {}x referenziert; close() nicht möglich",
                Arc::strong_count(&shared_server)
            )
            .into(),
        )),
    };

    match (stdio_res, close_res) {
        (Ok(()), Ok(())) => Ok(()),
        (Ok(()), Err(close_err)) => Err(ServerExit::close_failure(&close_err)),
        (Err(io_err), close_res) => {
            if let Err(close_err) = close_res {
                tracing::error!(
                    error = %close_err,
                    "Abschluss nach Transportfehler ebenfalls gescheitert"
                );
            }
            Err(ServerExit::failure(format!(
                "Transport abgebrochen: {io_err}"
            )))
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| (*s).to_string()).collect()
    }

    fn env_map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn parse_data_dir_und_flags() {
        let parsed = parse_cli_args(&args(&[
            "contextra-mcp-server",
            "--data-dir",
            "/tmp/ctx-dir",
            "--allow-write",
            "--allow-erase",
            "--provider",
            "mock",
            "--key-file",
            "/etc/ctx.key",
        ]))
        .expect("parse");
        assert_eq!(parsed.data_dir, Some(PathBuf::from("/tmp/ctx-dir")));
        assert_eq!(parsed.provider.as_deref(), Some("mock"));
        assert_eq!(parsed.key_file, Some(PathBuf::from("/etc/ctx.key")));
        assert!(parsed.allow_write);
        assert!(parsed.allow_erase);
        assert!(!parsed.read_only);
    }

    #[test]
    fn parse_lehnt_unbekannte_argumente_ab() {
        for bad in ["--read-olny", "--datadir=/tmp/x", "/tmp/x"] {
            let err = parse_cli_args(&args(&["contextra-mcp-server", bad])).unwrap_err();
            assert!(err.message.contains(bad), "{}", err.message);
        }
    }

    #[test]
    fn parse_db_path_alias_und_konflikt() {
        let alias = parse_cli_args(&args(&["contextra-mcp-server", "--db-path=/tmp/alias-dir"]))
            .expect("db-path alias");
        assert_eq!(alias.data_dir, Some(PathBuf::from("/tmp/alias-dir")));

        let both = parse_cli_args(&args(&[
            "contextra-mcp-server",
            "--data-dir",
            "/tmp/a",
            "--db-path",
            "/tmp/b",
        ]));
        assert!(both.is_err());

        let missing = parse_cli_args(&args(&["contextra-mcp-server", "--data-dir"]));
        assert!(missing.is_err());
    }

    #[test]
    fn allow_erase_erfordert_allow_write_und_read_only_sperrt_beides() {
        let erase_only = parse_cli_args(&args(&["contextra-mcp-server", "--allow-erase"]))
            .expect("parse erase_only");
        let p1 = resolve_permissions(&erase_only, false);
        assert!(!p1.allow_write);
        assert!(!p1.allow_erase);
        assert!(p1.ignored_erase);

        let write_and_erase = parse_cli_args(&args(&[
            "contextra-mcp-server",
            "--allow-write",
            "--allow-erase",
        ]))
        .expect("parse write_and_erase");
        let p2 = resolve_permissions(&write_and_erase, false);
        assert!(p2.allow_write);
        assert!(p2.allow_erase);
        assert!(!p2.ignored_erase);

        let read_only = parse_cli_args(&args(&[
            "contextra-mcp-server",
            "--allow-write",
            "--allow-erase",
            "--read-only",
        ]))
        .expect("parse read_only");
        let p3 = resolve_permissions(&read_only, true);
        assert!(!p3.allow_write);
        assert!(!p3.allow_erase);
        assert!(p3.ignored_erase);

        let via_env =
            parse_cli_args(&args(&["contextra-mcp-server", "--allow-erase"])).expect("parse env");
        let p4 = resolve_permissions(&via_env, true);
        assert!(p4.allow_write);
        assert!(p4.allow_erase);
        assert!(!p4.ignored_erase);
    }

    #[test]
    fn resolve_data_dir_nutzt_arg_vor_env_vor_standard() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let e = env_map(&[("CONTEXTRA_DATA_DIR", "/env/ctx"), ("HOME", "/home/alice")]);

        let from_arg =
            resolve_data_dir(Some(PathBuf::from("/arg/ctx")), &e, tmp.path()).expect("arg");
        assert_eq!(from_arg, PathBuf::from("/arg/ctx"));

        let from_env = resolve_data_dir(None, &e, tmp.path()).expect("env");
        assert_eq!(from_env, PathBuf::from("/env/ctx"));

        let empty_env = env_map(&[("CONTEXTRA_DATA_DIR", ""), ("HOME", "/home/alice")]);
        let from_default = resolve_data_dir(None, &empty_env, tmp.path()).expect("default");
        assert!(from_default.ends_with(APP_DIR), "{from_default:?}");
    }

    #[test]
    fn resolve_data_dir_meldet_legacy_verzeichnis_statt_stillem_wechsel() {
        let tmp = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(tmp.path().join(LEGACY_DIR)).expect("create legacy");
        let e = env_map(&[("HOME", "/home/alice")]);

        let err = resolve_data_dir(None, &e, tmp.path()).unwrap_err();
        assert!(err.message.contains(LEGACY_DIR), "{}", err.message);

        // Explizites Argument darf das Legacy-Verzeichnis weiter nutzen.
        let explicit = resolve_data_dir(Some(tmp.path().join(LEGACY_DIR)), &e, tmp.path());
        assert!(explicit.is_ok());
    }
}
