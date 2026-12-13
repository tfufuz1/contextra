//! Argumentbehandlung des Binaries `contextra`.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::PathBuf;

pub mod config;
pub mod error;
pub mod mcp;

/// Aufrufhilfe.
pub const USAGE: &str = "Nutzung: contextra mcp [--data-dir <PFAD>] [--allow-write] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]";

/// Argumente von `contextra mcp`.
#[derive(Debug, PartialEq, Eq)]
pub struct McpArgs {
    /// Datenverzeichnis.
    pub data_dir: Option<PathBuf>,
    /// Schreibende Werkzeuge zulassen.
    pub allow_write: bool,
    /// `ollama`, `openai` oder `none`.
    pub embedder: Option<String>,
    /// Basis-URL des Embedding-Endpunkts.
    pub embed_url: Option<String>,
    /// Modellname.
    pub embed_model: Option<String>,
}

/// Unterbefehl samt Argumenten.
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    /// `contextra mcp`.
    Mcp(McpArgs),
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
        _ => Err(USAGE),
    }
}

fn parse_mcp(mut args: impl Iterator<Item = OsString>) -> Result<McpArgs, &'static str> {
    let mut parsed = McpArgs {
        data_dir: None,
        allow_write: false,
        embedder: None,
        embed_url: None,
        embed_model: None,
    };
    while let Some(arg) = args.next() {
        let mut text = || args.next().ok_or(USAGE)?.into_string().map_err(|_| USAGE);
        match arg.to_str() {
            Some("--data-dir") => parsed.data_dir = Some(args.next().ok_or(USAGE)?.into()),
            Some("--allow-write") => parsed.allow_write = true,
            Some("--embedder") => parsed.embedder = Some(text()?),
            Some("--embed-url") => parsed.embed_url = Some(text()?),
            Some("--embed-model") => parsed.embed_model = Some(text()?),
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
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
            run(&["mcp", "--data-dir", "/d", "--allow-write"]),
            Ok(Command::Mcp(McpArgs { data_dir, allow_write: true, .. })) if data_dir == Some(PathBuf::from("/d"))
        ));
        assert_eq!(run(&["mcp", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["gui"]), Err(USAGE));
        assert_eq!(run(&["search"]), Err(USAGE));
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
