//! Argumentbehandlung des Binaries `contextra`.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::PathBuf;

pub mod mcp;

const DEFAULT_DATA_DIR: &str = "contextra_data";
/// Aufrufhilfe.
pub const USAGE: &str = "Nutzung: contextra gui [--data-dir <PFAD>] [--demo]
        contextra mcp [--data-dir <PFAD>] [--allow-write] [--embedder ollama|openai|none] [--embed-url <URL>] [--embed-model <NAME>]";

/// Argumente von `contextra gui`.
#[derive(Debug, PartialEq, Eq)]
pub struct GuiArgs {
    /// Datenverzeichnis.
    pub data_dir: PathBuf,
    /// Demo-Backend.
    pub demo: bool,
}

/// Argumente von `contextra mcp`.
#[derive(Debug, PartialEq, Eq)]
pub struct McpArgs {
    /// Datenverzeichnis.
    pub data_dir: PathBuf,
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
    /// `contextra gui`.
    Gui(GuiArgs),
    /// `contextra mcp`.
    Mcp(McpArgs),
}

/// Liest die Argumente ohne Programmnamen.
///
/// # Errors
/// [`USAGE`] bei unbekannten oder unvollständigen Argumenten.
pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<Command, &'static str> {
    match args.next().as_deref().and_then(|a| a.to_str()) {
        Some("gui") => parse_gui(args).map(Command::Gui),
        Some("mcp") => parse_mcp(args).map(Command::Mcp),
        _ => Err(USAGE),
    }
}

fn parse_gui(mut args: impl Iterator<Item = OsString>) -> Result<GuiArgs, &'static str> {
    let mut parsed = GuiArgs {
        data_dir: DEFAULT_DATA_DIR.into(),
        demo: false,
    };
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--data-dir") => parsed.data_dir = args.next().ok_or(USAGE)?.into(),
            Some("--demo") => parsed.demo = true,
            _ => return Err(USAGE),
        }
    }
    Ok(parsed)
}

fn parse_mcp(mut args: impl Iterator<Item = OsString>) -> Result<McpArgs, &'static str> {
    let mut parsed = McpArgs {
        data_dir: DEFAULT_DATA_DIR.into(),
        allow_write: false,
        embedder: None,
        embed_url: None,
        embed_model: None,
    };
    while let Some(arg) = args.next() {
        let mut text = || args.next().and_then(|v| v.into_string().ok()).ok_or(USAGE);
        match arg.to_str() {
            Some("--data-dir") => parsed.data_dir = args.next().ok_or(USAGE)?.into(),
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

    fn run(args: &[&str]) -> Result<GuiArgs, &'static str> {
        match parse(args.iter().map(OsString::from))? {
            Command::Gui(args) => Ok(args),
            Command::Mcp(_) => Err("mcp"),
        }
    }

    #[test]
    fn parses_gui_subcommand() {
        assert_eq!(
            run(&["gui", "--data-dir", "/d", "--demo"]),
            Ok(GuiArgs {
                data_dir: "/d".into(),
                demo: true
            })
        );
        assert_eq!(run(&["gui"]).map(|a| a.demo), Ok(false));
        assert_eq!(run(&["gui", "--data-dir"]), Err(USAGE));
        assert_eq!(run(&["search"]), Err(USAGE));
    }
}
