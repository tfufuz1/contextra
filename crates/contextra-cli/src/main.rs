//! Binary `contextra` (`D-48`). Grundgerüst: bisher nur `gui` (`D-65`).
//! Die übrigen Unterbefehle ergänzt WP `F0.4`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use contextra_cli::{parse, GuiArgs};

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
