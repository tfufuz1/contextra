//! Binary `contextra` (`D-48`). Grundgerüst: `gui` (`D-65`) und `mcp`.
//! Die übrigen Unterbefehle ergänzt WP `F0.4`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use contextra_cli::{parse, Command, GuiArgs, McpArgs};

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

fn mcp(args: McpArgs) -> ExitCode {
    // stdout gehört dem JSON-RPC-Transport.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    let env = std::env::vars().collect();
    let result = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(Into::into)
        .and_then(|rt| rt.block_on(contextra_cli::mcp::serve(args, env)));
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("contextra mcp: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    match parse(std::env::args_os().skip(1)) {
        Ok(Command::Gui(args)) => gui(args),
        Ok(Command::Mcp(args)) => mcp(args),
        Err(usage) => {
            eprintln!("{usage}");
            ExitCode::from(2)
        }
    }
}
