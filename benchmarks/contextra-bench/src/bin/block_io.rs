//! `block-io`: Schreibverstärkung des Speicherkerns auf Blockebene (`B-1060`).
//!
//! ```text
//! cargo build --release --locked -p contextra-bench --bin block-io
//! sudo systemd-run --scope -p IOAccounting=yes --uid="$USER" \
//!     target/release/block-io --data-dir <Pfad> [--docs N]
//! ```

use std::path::PathBuf;
use std::process::ExitCode;

use contextra_bench::block_io::{preflight, run, DEFAULT_DOCS, GROUPS, VALUE_SIZES};

fn parse_args() -> Result<(PathBuf, u64), String> {
    let mut args = std::env::args().skip(1);
    let mut data_dir = None;
    let mut docs = DEFAULT_DOCS;
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("Wert fehlt: {flag}"))?;
        match flag.as_str() {
            "--data-dir" => data_dir = Some(PathBuf::from(value)),
            "--docs" => {
                docs = value.parse().map_err(|e| format!("--docs {value}: {e}"))?;
            }
            _ => return Err(format!("unbekannt: {flag}")),
        }
    }
    if docs == 0 {
        return Err("--docs muss größer 0 sein".into());
    }
    Ok((data_dir.ok_or("--data-dir <Pfad> fehlt")?, docs))
}

fn measure() -> Result<(), String> {
    let (data_dir, docs) = parse_args()?;
    let data_dir =
        std::fs::canonicalize(&data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
    preflight(&data_dir)?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Runtime: {e}"))?;
    for value_bytes in VALUE_SIZES {
        for group in GROUPS {
            let result = runtime.block_on(run(&data_dir, docs, value_bytes, group))?;
            let json = serde_json::to_string(&result).map_err(|e| format!("JSON: {e}"))?;
            println!("{json}");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    match measure() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("block-io: {e}");
            ExitCode::FAILURE
        }
    }
}
