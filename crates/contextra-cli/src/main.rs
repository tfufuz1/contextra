//! Binary `contextra` (`D-48`). Grundgerüst: bisher nur `gui` (`D-65`).
//! Die übrigen Unterbefehle ergänzt WP `F0.4`.

#![forbid(unsafe_code)]

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

const DEFAULT_DATA_DIR: &str = "contextra_data";
const USAGE: &str = "Nutzung: contextra gui [--data-dir <PFAD>] [--demo]";

#[derive(Debug, PartialEq, Eq)]
struct GuiArgs {
    data_dir: PathBuf,
    demo: bool,
}

fn parse(mut args: impl Iterator<Item = OsString>) -> Result<GuiArgs, &'static str> {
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

#[cfg(feature = "gui")]
fn gui(args: GuiArgs) -> ExitCode {
    let options = contextra_gui::GuiOptions {
        data_dir: args.data_dir,
        demo: args.demo,
    };
    match contextra_gui::run(options) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("contextra gui: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(feature = "gui"))]
fn gui(args: GuiArgs) -> ExitCode {
    eprintln!(
        "contextra gui ({}, demo={}): ohne Feature `gui` gebaut",
        args.data_dir.display(),
        args.demo
    );
    ExitCode::from(2)
}

fn main() -> ExitCode {
    match parse(std::env::args_os().skip(1)) {
        Ok(args) => gui(args),
        Err(usage) => {
            eprintln!("{usage}");
            ExitCode::from(2)
        }
    }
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
