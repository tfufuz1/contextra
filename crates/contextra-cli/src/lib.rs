//! Argumentbehandlung des Binaries `contextra`.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::PathBuf;

const DEFAULT_DATA_DIR: &str = "contextra_data";
/// Aufrufhilfe.
pub const USAGE: &str = "Nutzung: contextra gui [--data-dir <PFAD>] [--demo]";

/// Argumente von `contextra gui`.
#[derive(Debug, PartialEq, Eq)]
pub struct GuiArgs {
    /// Datenverzeichnis.
    pub data_dir: PathBuf,
    /// Demo-Backend.
    pub demo: bool,
}

/// Liest die Argumente ohne Programmnamen.
///
/// # Errors
/// [`USAGE`] bei unbekannten oder unvollständigen Argumenten.
pub fn parse(mut args: impl Iterator<Item = OsString>) -> Result<GuiArgs, &'static str> {
    if args.next().as_deref() != Some("gui".as_ref()) {
        return Err(USAGE);
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn run(args: &[&str]) -> Result<GuiArgs, &'static str> {
        parse(args.iter().map(OsString::from))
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
