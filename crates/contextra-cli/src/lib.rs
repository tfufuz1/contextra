//! Argumentbehandlung des Binaries `contextra`.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::PathBuf;

pub mod commands;
pub mod config;
pub mod error;
pub mod mcp;
pub mod output;

/// Standard-Collection, wenn `--collection` fehlt.
pub const DEFAULT_COLLECTION: &str = "default";
/// Standard-Trefferanzahl bei `search`, wenn `-k` fehlt.
pub const DEFAULT_SEARCH_K: usize = 10;

/// Aufrufhilfe.
pub const USAGE: &str = "\
Nutzung:
  contextra ingest <ORDNER|DATEI> [--data-dir <PFAD>] [--collection <NAME>] [--json] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]
  contextra search <FRAGE> [--data-dir <PFAD>] [--collection <NAME>] [-k <N>] [--json] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]
  contextra erase <QUELLE>... [--stage purged|retired] [--data-dir <PFAD>] [--collection <NAME>] [--report <DATEI.json>] [--json]
  contextra delete <QUELLE> [--data-dir <PFAD>] [--collection <NAME>] [--report <DATEI.json>] [--json]
  contextra verify-erased <QUELLE-ODER-BYTEFOLGE> [--data-dir <PFAD>] [--json]
  contextra doctor [--data-dir <PFAD>] [--json] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]
  contextra wal inspect [--data-dir <PFAD>] [--json]
  contextra wal repair [--data-dir <PFAD>] [--confirm]
  contextra reembed [--data-dir <PFAD>] [--collection <NAME>] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]
  contextra mcp [--data-dir <PFAD>] [--allow-write] [--allow-erase] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]

Exit-Codes von doctor und wal inspect: 0 gesund, 6 Embedder nicht erreichbar (degradiert),
7 WAL-Befund (Fehler oder auffälliger Tail). wal repair und reembed sind noch nicht
verfügbar (B-39, B-26) und enden mit Exit 1, ohne Daten zu verändern.

Hinweis zum Löschen:
  erase entfernt physisch (--stage purged, Standard) oder blendet nur aus (--stage retired:
  die Bytes bleiben auf der Platte). delete ist die 0.x-Schreibweise für
  `erase --stage purged` mit einer Quelle und wird vor 1.0 umgestellt.
  Garantie gilt für die Dateien im data_dir, nicht für Sicherungen oder Dateisystem-Snapshots.";

/// Gemeinsame Embedding-Optionen für `mcp`, `ingest` und `search`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EmbedderArgs {
    /// `ollama`, `openai` oder `none`.
    pub embedder: Option<String>,
    /// Basis-URL des Embedding-Endpunkts.
    pub embed_url: Option<String>,
    /// Modellname.
    pub embed_model: Option<String>,
}

/// Argumente von `contextra mcp`.
#[derive(Debug, PartialEq, Eq)]
pub struct McpArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Schreibende Werkzeuge zulassen.
    pub allow_write: bool,
    /// Löschwerkzeuge zulassen (nur wirksam zusammen mit `--allow-write`).
    pub allow_erase: bool,
    /// Embedding-Optionen.
    pub embed: EmbedderArgs,
}

/// Argumente von `contextra ingest`.
#[derive(Debug, PartialEq, Eq)]
pub struct IngestArgs {
    /// Ordner oder Datei zum Einlesen.
    pub path: PathBuf,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ziel-Collection.
    pub collection: String,
    /// Ausgabe als JSON.
    pub json: bool,
    /// Embedding-Optionen.
    pub embed: EmbedderArgs,
}

/// Argumente von `contextra search`.
#[derive(Debug, PartialEq, Eq)]
pub struct SearchArgs {
    /// Suchfrage.
    pub query: String,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ziel-Collection.
    pub collection: String,
    /// Maximale Trefferzahl (>= 1).
    pub k: usize,
    /// Ausgabe als JSON.
    pub json: bool,
    /// Embedding-Optionen.
    pub embed: EmbedderArgs,
}

/// Argumente von `contextra delete`.
#[derive(Debug, PartialEq, Eq)]
pub struct DeleteArgs {
    /// Quelle (Pfad wie beim Einlesen).
    pub source: String,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ziel-Collection.
    pub collection: String,
    /// Optionaler Pfad für den JSON-Löschbericht (ohne Klartext).
    pub report: Option<PathBuf>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Stufe von `contextra erase`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EraseStageArg {
    /// Nur logisch ausblenden.
    Retired,
    /// Physisch entfernen.
    Purged,
}

/// Argumente von `contextra erase`.
#[derive(Debug, PartialEq, Eq)]
pub struct EraseArgs {
    /// Quellen (Pfade wie beim Einlesen), mindestens eine.
    pub sources: Vec<String>,
    /// Zielstufe.
    pub stage: EraseStageArg,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ziel-Collection.
    pub collection: String,
    /// Optionaler Pfad für den JSON-Löschbericht (ohne Klartext).
    pub report: Option<PathBuf>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra verify-erased`.
#[derive(Debug, PartialEq, Eq)]
pub struct VerifyErasedArgs {
    /// Quelle (Dateipfad) oder gesuchte Bytefolge.
    pub target: String,
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra doctor`.
#[derive(Debug, PartialEq, Eq)]
pub struct DoctorArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ausgabe als JSON.
    pub json: bool,
    /// Embedding-Optionen (Erreichbarkeitsprüfung).
    pub embed: EmbedderArgs,
}

/// Argumente von `contextra wal inspect`.
#[derive(Debug, PartialEq, Eq)]
pub struct WalInspectArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ausgabe als JSON.
    pub json: bool,
}

/// Argumente von `contextra wal repair`.
#[derive(Debug, PartialEq, Eq)]
pub struct WalRepairArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ausdrückliche Bestätigung; ohne sie gilt Dry-run.
    pub confirm: bool,
}

/// Argumente von `contextra reembed`.
#[derive(Debug, PartialEq, Eq)]
pub struct ReembedArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Ziel-Collection.
    pub collection: String,
    /// Embedding-Optionen.
    pub embed: EmbedderArgs,
}

/// Unterbefehl samt Argumenten.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// `contextra mcp`.
    Mcp(McpArgs),
    /// `contextra ingest`.
    Ingest(IngestArgs),
    /// `contextra search`.
    Search(SearchArgs),
    /// `contextra delete`.
    Delete(DeleteArgs),
    /// `contextra erase`.
    Erase(EraseArgs),
    /// `contextra verify-erased`.
    VerifyErased(VerifyErasedArgs),
    /// `contextra doctor`.
    Doctor(DoctorArgs),
    /// `contextra wal inspect`.
    WalInspect(WalInspectArgs),
    /// `contextra wal repair`.
    WalRepair(WalRepairArgs),
    /// `contextra reembed`.
    Reembed(ReembedArgs),
    /// `contextra --help` (stdout, Exit 0).
    Help,
    /// `contextra --version` (stdout, Exit 0).
    Version,
}

/// Liest die Argumente ohne Programmnamen.
///
/// # Errors
/// [`USAGE`] bei unbekannten oder unvollständigen Argumenten.
pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Command, &'static str> {
    match args.next().as_deref().and_then(|a| a.to_str()) {
        None | Some("--help" | "-h") => Ok(Command::Help),
        Some("--version" | "-V") => Ok(Command::Version),
        Some("mcp") => parse_mcp(args).map(Command::Mcp),
        Some("ingest") => parse_ingest(args).map(Command::Ingest),
        Some("search") => parse_search(args).map(Command::Search),
        Some("delete") => parse_delete(args).map(Command::Delete),
        Some("erase") => parse_erase(args).map(Command::Erase),
        Some("verify-erased") => parse_verify_erased(args).map(Command::VerifyErased),
        Some("doctor") => parse_doctor(args).map(Command::Doctor),
        Some("wal") => parse_wal(args),
        Some("reembed") => parse_reembed(args).map(Command::Reembed),
        _ => Err(USAGE),
    }
}

fn parse_doctor(mut args: impl Iterator<Item = OsString>) -> Result<DoctorArgs, &'static str> {
    let mut parsed = DoctorArgs {
        data_dir: None,
        json: false,
        embed: EmbedderArgs::default(),
    };
    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut parsed.embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => parsed.json = true,
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
}

fn parse_wal(mut args: impl Iterator<Item = OsString>) -> Result<Command, &'static str> {
    let sub = args.next().ok_or(USAGE)?;
    let mut data_dir: Option<PathBuf> = None;
    match sub.to_str() {
        Some("inspect") => {
            let mut json = false;
            while let Some(arg) = args.next() {
                match arg.to_str() {
                    Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
                    Some("--json") => json = true,
                    _ => return Err(USAGE),
                }
            }
            Ok(Command::WalInspect(WalInspectArgs { data_dir, json }))
        }
        Some("repair") => {
            let mut confirm = false;
            while let Some(arg) = args.next() {
                match arg.to_str() {
                    Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
                    Some("--confirm") => confirm = true,
                    _ => return Err(USAGE),
                }
            }
            Ok(Command::WalRepair(WalRepairArgs { data_dir, confirm }))
        }
        _ => Err(USAGE),
    }
}

fn parse_reembed(mut args: impl Iterator<Item = OsString>) -> Result<ReembedArgs, &'static str> {
    let mut parsed = ReembedArgs {
        data_dir: None,
        collection: DEFAULT_COLLECTION.to_string(),
        embed: EmbedderArgs::default(),
    };
    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut parsed.embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => parsed.collection = next_text(&mut args)?,
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
}

fn next_text(args: &mut impl Iterator<Item = OsString>) -> Result<String, &'static str> {
    args.next().ok_or(USAGE)?.into_string().map_err(|_| USAGE)
}

fn try_parse_embedder_flag(
    flag: Option<&str>,
    args: &mut impl Iterator<Item = OsString>,
    embed: &mut EmbedderArgs,
) -> Result<bool, &'static str> {
    match flag {
        Some("--embedder") => {
            embed.embedder = Some(next_text(args)?);
            Ok(true)
        }
        Some("--embed-url") => {
            embed.embed_url = Some(next_text(args)?);
            Ok(true)
        }
        Some("--embed-model") => {
            embed.embed_model = Some(next_text(args)?);
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn is_flag(arg: &OsString) -> bool {
    arg.to_str().is_some_and(|s| s.starts_with('-'))
}

fn parse_mcp(mut args: impl Iterator<Item = OsString>) -> Result<McpArgs, &'static str> {
    let mut parsed = McpArgs {
        data_dir: None,
        allow_write: false,
        allow_erase: false,
        embed: EmbedderArgs::default(),
    };
    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut parsed.embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--allow-write") => parsed.allow_write = true,
            Some("--allow-erase") => parsed.allow_erase = true,
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
}

fn parse_ingest(mut args: impl Iterator<Item = OsString>) -> Result<IngestArgs, &'static str> {
    let mut path: Option<PathBuf> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut collection = DEFAULT_COLLECTION.to_string();
    let mut json = false;
    let mut embed = EmbedderArgs::default();

    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => collection = next_text(&mut args)?,
            Some("--json") => json = true,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if path.is_some() {
                    return Err(USAGE);
                }
                path = Some(arg.into());
            }
        }
    }

    let path = path.ok_or(USAGE)?;
    Ok(IngestArgs {
        path,
        data_dir,
        collection,
        json,
        embed,
    })
}

fn parse_search(mut args: impl Iterator<Item = OsString>) -> Result<SearchArgs, &'static str> {
    let mut query: Option<String> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut collection = DEFAULT_COLLECTION.to_string();
    let mut k = DEFAULT_SEARCH_K;
    let mut json = false;
    let mut embed = EmbedderArgs::default();

    while let Some(arg) = args.next() {
        let flag = arg.to_str();
        if try_parse_embedder_flag(flag, &mut args, &mut embed)? {
            continue;
        }
        match flag {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => collection = next_text(&mut args)?,
            Some("-k") => {
                let raw = next_text(&mut args)?;
                let parsed_k: usize = raw.parse().map_err(|_| USAGE)?;
                if parsed_k == 0 {
                    return Err(USAGE);
                }
                k = parsed_k;
            }
            Some("--json") => json = true,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if query.is_some() {
                    return Err(USAGE);
                }
                query = Some(arg.into_string().map_err(|_| USAGE)?);
            }
        }
    }

    let query = query.ok_or(USAGE)?;
    Ok(SearchArgs {
        query,
        data_dir,
        collection,
        k,
        json,
        embed,
    })
}

fn parse_delete(mut args: impl Iterator<Item = OsString>) -> Result<DeleteArgs, &'static str> {
    let mut source: Option<String> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut collection = DEFAULT_COLLECTION.to_string();
    let mut report: Option<PathBuf> = None;
    let mut json = false;

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => collection = next_text(&mut args)?,
            Some("--report") => report = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => json = true,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if source.is_some() {
                    return Err(USAGE);
                }
                source = Some(arg.into_string().map_err(|_| USAGE)?);
            }
        }
    }

    let source = source.ok_or(USAGE)?;
    Ok(DeleteArgs {
        source,
        data_dir,
        collection,
        report,
        json,
    })
}

fn parse_erase(mut args: impl Iterator<Item = OsString>) -> Result<EraseArgs, &'static str> {
    let mut parsed = EraseArgs {
        sources: Vec::new(),
        stage: EraseStageArg::Purged,
        data_dir: None,
        collection: DEFAULT_COLLECTION.to_string(),
        report: None,
        json: false,
    };
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--collection") => parsed.collection = next_text(&mut args)?,
            Some("--report") => parsed.report = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => parsed.json = true,
            Some("--stage") => {
                parsed.stage = match next_text(&mut args)?.as_str() {
                    "purged" => EraseStageArg::Purged,
                    "retired" => EraseStageArg::Retired,
                    _ => return Err(USAGE),
                }
            }
            _ if is_flag(&arg) => return Err(USAGE),
            _ => parsed.sources.push(arg.into_string().map_err(|_| USAGE)?),
        }
    }
    if parsed.sources.is_empty() {
        return Err(USAGE);
    }
    Ok(parsed)
}

fn parse_verify_erased(
    mut args: impl Iterator<Item = OsString>,
) -> Result<VerifyErasedArgs, &'static str> {
    let mut target: Option<String> = None;
    let mut data_dir: Option<PathBuf> = None;
    let mut json = false;

    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--json") => json = true,
            _ if is_flag(&arg) => return Err(USAGE),
            _ => {
                if target.is_some() {
                    return Err(USAGE);
                }
                target = Some(arg.into_string().map_err(|_| USAGE)?);
            }
        }
    }

    let target = target.ok_or(USAGE)?;
    Ok(VerifyErasedArgs {
        target,
        data_dir,
        json,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Result<Command, &'static str> {
        parse(args.iter().map(OsString::from))
    }

    #[test]
    fn parses_mcp_subcommand() {
        assert!(matches!(
            run(&["mcp", "--data-dir", "/d", "--allow-write", "--allow-erase"]),
            Ok(Command::Mcp(McpArgs { data_dir, allow_write: true, allow_erase: true, .. })) if data_dir == Some(PathBuf::from("/d"))
        ));
        assert!(matches!(
            run(&["mcp"]),
            Ok(Command::Mcp(McpArgs {
                allow_write: false,
                allow_erase: false,
                ..
            }))
        ));
        assert_eq!(run(&["mcp", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["gui"]), Err(USAGE));
        assert_eq!(run(&["mcp", "--unknown"]), Err(USAGE));
    }

    #[test]
    fn parses_ingest_subcommand() {
        assert_eq!(
            run(&[
                "ingest",
                "./fixtures",
                "--data-dir",
                "/d",
                "--collection",
                "docs",
                "--json",
                "--embedder",
                "ollama",
                "--embed-url",
                "http://127.0.0.1:11434",
                "--embed-model",
                "nomic-embed-text",
            ]),
            Ok(Command::Ingest(IngestArgs {
                path: PathBuf::from("./fixtures"),
                data_dir: Some(PathBuf::from("/d")),
                collection: "docs".to_string(),
                json: true,
                embed: EmbedderArgs {
                    embedder: Some("ollama".to_string()),
                    embed_url: Some("http://127.0.0.1:11434".to_string()),
                    embed_model: Some("nomic-embed-text".to_string()),
                },
            }))
        );
        // Flags vor dem Pfad funktionieren ebenfalls.
        assert_eq!(
            run(&["ingest", "--data-dir", "/d", "a.txt"]),
            Ok(Command::Ingest(IngestArgs {
                path: PathBuf::from("a.txt"),
                data_dir: Some(PathBuf::from("/d")),
                collection: DEFAULT_COLLECTION.to_string(),
                json: false,
                embed: EmbedderArgs::default(),
            }))
        );
        // Fehlfälle
        assert_eq!(run(&["ingest"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "b"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "--collection"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "--embedder"]), Err(USAGE));
        assert_eq!(run(&["ingest", "a", "--unknown"]), Err(USAGE));
    }

    #[test]
    fn parses_search_subcommand() {
        assert_eq!(
            run(&[
                "search",
                "was steht im vertrag",
                "--json",
                "--data-dir",
                "/d",
                "--collection",
                "docs",
                "-k",
                "5",
            ]),
            Ok(Command::Search(SearchArgs {
                query: "was steht im vertrag".to_string(),
                data_dir: Some(PathBuf::from("/d")),
                collection: "docs".to_string(),
                k: 5,
                json: true,
                embed: EmbedderArgs::default(),
            }))
        );
        assert_eq!(
            run(&["search", "frage"]),
            Ok(Command::Search(SearchArgs {
                query: "frage".to_string(),
                data_dir: None,
                collection: DEFAULT_COLLECTION.to_string(),
                k: DEFAULT_SEARCH_K,
                json: false,
                embed: EmbedderArgs::default(),
            }))
        );
        // Fehlfälle
        assert_eq!(run(&["search"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "b"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "-k"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "-k", "0"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "-k", "abc"]), Err(USAGE));
        assert_eq!(run(&["search", "a", "--unknown"]), Err(USAGE));
    }

    #[test]
    fn parses_delete_subcommand() {
        assert_eq!(
            run(&[
                "delete",
                "docs/a.md",
                "--data-dir",
                "/d",
                "--collection",
                "notes",
                "--report",
                "/tmp/r.json",
                "--json",
            ]),
            Ok(Command::Delete(DeleteArgs {
                source: "docs/a.md".to_string(),
                data_dir: Some(PathBuf::from("/d")),
                collection: "notes".to_string(),
                report: Some(PathBuf::from("/tmp/r.json")),
                json: true,
            }))
        );
        assert_eq!(
            run(&["delete", "a.md"]),
            Ok(Command::Delete(DeleteArgs {
                source: "a.md".to_string(),
                data_dir: None,
                collection: DEFAULT_COLLECTION.to_string(),
                report: None,
                json: false,
            }))
        );
        // Fehlfälle
        assert_eq!(run(&["delete"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "b"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "--collection"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "--report"]), Err(USAGE));
        assert_eq!(run(&["delete", "a", "--unknown"]), Err(USAGE));
    }

    #[test]
    fn parses_doctor_wal_and_reembed() {
        assert!(matches!(
            run(&["doctor", "--json", "--data-dir", "/d", "--embedder", "none"]),
            Ok(Command::Doctor(DoctorArgs { json: true, data_dir, embed, .. }))
                if data_dir == Some(PathBuf::from("/d")) && embed.embedder.as_deref() == Some("none")
        ));
        assert!(matches!(
            run(&["wal", "inspect", "--json"]),
            Ok(Command::WalInspect(WalInspectArgs {
                json: true,
                data_dir: None
            }))
        ));
        assert!(matches!(
            run(&["wal", "repair"]),
            Ok(Command::WalRepair(WalRepairArgs { confirm: false, .. }))
        ));
        assert!(matches!(
            run(&["wal", "repair", "--confirm"]),
            Ok(Command::WalRepair(WalRepairArgs { confirm: true, .. }))
        ));
        assert!(matches!(
            run(&["reembed", "--collection", "c"]),
            Ok(Command::Reembed(ReembedArgs { collection, .. })) if collection == "c"
        ));
        assert_eq!(run(&["wal"]), Err(USAGE));
        assert_eq!(run(&["wal", "x"]), Err(USAGE));
        assert_eq!(run(&["wal", "inspect", "--confirm"]), Err(USAGE));
        assert_eq!(run(&["wal", "repair", "--json"]), Err(USAGE));
        assert_eq!(run(&["doctor", "extra"]), Err(USAGE));
        assert_eq!(run(&["reembed", "--collection"]), Err(USAGE));
    }

    #[test]
    fn parses_erase_subcommand() {
        assert!(matches!(
            run(&["erase", "a", "b", "--stage", "retired"]),
            Ok(Command::Erase(EraseArgs { sources, stage: EraseStageArg::Retired, .. }))
                if sources == ["a", "b"]
        ));
        assert!(matches!(
            run(&["erase", "a"]),
            Ok(Command::Erase(EraseArgs {
                stage: EraseStageArg::Purged,
                ..
            }))
        ));
        assert_eq!(run(&["erase"]), Err(USAGE));
        assert_eq!(run(&["erase", "a", "--stage", "gated"]), Err(USAGE));
    }

    #[test]
    fn parses_verify_erased_subcommand() {
        assert_eq!(
            run(&["verify-erased", "canary-uuid", "--data-dir", "/d", "--json"]),
            Ok(Command::VerifyErased(VerifyErasedArgs {
                target: "canary-uuid".to_string(),
                data_dir: Some(PathBuf::from("/d")),
                json: true,
            }))
        );
        assert_eq!(run(&["verify-erased"]), Err(USAGE));
        assert_eq!(run(&["verify-erased", "a", "b"]), Err(USAGE));
        assert_eq!(run(&["verify-erased", "a", "--data-dir"]), Err(USAGE));
    }

    #[test]
    fn help_and_version_are_commands_not_errors() {
        assert_eq!(run(&["--help"]), Ok(Command::Help));
        assert_eq!(run(&["-h"]), Ok(Command::Help));
        assert_eq!(run(&[]), Ok(Command::Help));
        assert_eq!(run(&["--version"]), Ok(Command::Version));
        assert_eq!(run(&["-V"]), Ok(Command::Version));
    }
}
