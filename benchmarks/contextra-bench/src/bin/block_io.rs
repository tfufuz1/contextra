//! `block-io`: Schreibverstärkung des Speicherkerns auf Blockebene (`B-1060`).
//!
//! ```text
//! cargo build --release --locked -p contextra-bench --bin block-io
//! sudo systemd-run --scope -p IOAccounting=yes --uid="$USER" \
//!     target/release/block-io --data-dir <Pfad> [--docs N]
//! ```
//!
//! Ohne Root, nur Gerätezähler (Obergrenze, siehe `block_io_geraet`):
//!
//! ```text
//! target/release/block-io --nur-geraet --data-dir <Pfad> [--docs N] [--last dokumente|kv] \
//!     [--variante format8|sst-only] [--wiederholungen 3..5] [--ruhe-s 6] [--out <json>]
//! ```
//!
//! Schreibanteile je Dateiart zählen (`B-584`, unabhängig von Fremdlast):
//!
//! ```text
//! target/release/block-io --anteile --data-dir <Pfad> [--docs N] [--last dokumente|kv]
//! ```

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use contextra_bench::block_io::{preflight, run, DEFAULT_DOCS, GROUPS, VALUE_SIZES};
use contextra_bench::block_io_geraet::{
    run_case, Case, Device, Load, Variant, DEFAULT_QUIET_WINDOW_S, SMALL_DOCS,
};

struct Args {
    data_dir: PathBuf,
    docs: Option<u64>,
    nur_geraet: bool,
    anteile: bool,
    load: Load,
    variant: Variant,
    repeats: u32,
    window_s: u64,
    out: Option<PathBuf>,
}

fn number<T: std::str::FromStr>(flag: &str, value: &str) -> Result<T, String>
where
    T::Err: std::fmt::Display,
{
    value.parse().map_err(|e| format!("{flag} {value}: {e}"))
}

fn parse_args() -> Result<Args, String> {
    let mut args = std::env::args().skip(1);
    let mut data_dir = None;
    let mut parsed = Args {
        data_dir: PathBuf::new(),
        docs: None,
        nur_geraet: false,
        anteile: false,
        load: Load::Dokumente,
        variant: Variant::Format8,
        repeats: 3,
        window_s: DEFAULT_QUIET_WINDOW_S,
        out: None,
    };
    let mut device_only_flags = Vec::new();
    while let Some(flag) = args.next() {
        if flag == "--nur-geraet" {
            parsed.nur_geraet = true;
            continue;
        }
        if flag == "--anteile" {
            parsed.anteile = true;
            continue;
        }
        let value = args.next().ok_or_else(|| format!("Wert fehlt: {flag}"))?;
        match flag.as_str() {
            "--data-dir" => data_dir = Some(PathBuf::from(value)),
            "--docs" => parsed.docs = Some(number(&flag, &value)?),
            "--last" => {
                parsed.load = match value.as_str() {
                    "dokumente" => Load::Dokumente,
                    "kv" => Load::Kv,
                    _ => return Err(format!("--last {value}: dokumente oder kv")),
                };
            }
            "--variante" => {
                parsed.variant = match value.as_str() {
                    "format8" => Variant::Format8,
                    "sst-only" => Variant::SstOnly,
                    _ => return Err(format!("--variante {value}: format8 oder sst-only")),
                };
            }
            "--wiederholungen" => parsed.repeats = number(&flag, &value)?,
            "--ruhe-s" => parsed.window_s = number(&flag, &value)?,
            "--out" => parsed.out = Some(PathBuf::from(value)),
            _ => return Err(format!("unbekannt: {flag}")),
        }
        if matches!(
            flag.as_str(),
            "--last" | "--variante" | "--wiederholungen" | "--ruhe-s" | "--out"
        ) {
            device_only_flags.push(flag);
        }
    }
    if parsed.anteile && parsed.nur_geraet {
        return Err("--anteile und --nur-geraet schließen sich aus".into());
    }
    let rejected = device_only_flags.iter().find(|flag| {
        !(parsed.nur_geraet || parsed.anteile && matches!(flag.as_str(), "--last" | "--out"))
    });
    if let Some(flag) = rejected {
        return Err(format!("{flag} gilt nicht in diesem Modus"));
    }
    if parsed.docs == Some(0) {
        return Err("--docs muss größer 0 sein".into());
    }
    if !(3..=5).contains(&parsed.repeats) {
        return Err("--wiederholungen: 3 bis 5".into());
    }
    if parsed.window_s == 0 {
        return Err("--ruhe-s muss größer 0 sein".into());
    }
    parsed.data_dir = data_dir.ok_or("--data-dir <Pfad> fehlt")?;
    Ok(parsed)
}

fn measure_strict(
    runtime: &tokio::runtime::Runtime,
    data_dir: &std::path::Path,
    docs: u64,
) -> Result<(), String> {
    preflight(data_dir)?;
    for value_bytes in VALUE_SIZES {
        for group in GROUPS {
            let result = runtime.block_on(run(data_dir, docs, value_bytes, group))?;
            let json = serde_json::to_string(&result).map_err(|e| format!("JSON: {e}"))?;
            println!("{json}");
        }
    }
    Ok(())
}

/// Nur-Gerät-Modus: schreibt den Bericht nach jedem Fall neu, damit ein Abbruch nichts verliert.
fn measure_device_only(
    runtime: &tokio::runtime::Runtime,
    data_dir: &std::path::Path,
    args: &Args,
) -> Result<(), String> {
    let device = Device::of(data_dir)?;
    let docs = args.docs.unwrap_or(SMALL_DOCS);
    let value_sizes: &[usize] = match args.load {
        // 384 d Vektor + Text ergeben die 2806 B der Matrix; 200 B gibt es nur ohne Vektor.
        Load::Dokumente => &[2806],
        Load::Kv => &VALUE_SIZES,
    };
    let (load_name, variant_name) = (
        serde_json::to_value(args.load).map_err(|e| format!("JSON: {e}"))?,
        serde_json::to_value(args.variant).map_err(|e| format!("JSON: {e}"))?,
    );
    let out = args.out.clone().unwrap_or_else(|| {
        PathBuf::from(format!(
            "target/reports/block-io-nur-geraet-{}-{}-{docs}.json",
            variant_name.as_str().unwrap_or("?"),
            load_name.as_str().unwrap_or("?"),
        ))
    });
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let mut cases = Vec::new();
    for &value_bytes in value_sizes {
        for group in GROUPS {
            let case = Case {
                load: args.load,
                variant: args.variant,
                docs,
                value_bytes,
                group,
                window: Duration::from_secs(args.window_s),
            };
            let report = runtime.block_on(run_case(data_dir, &device, case, args.repeats))?;
            let line = serde_json::to_string(&report).map_err(|e| format!("JSON: {e}"))?;
            println!("{line}");
            cases.push(report);
            let json = serde_json::to_string_pretty(&serde_json::json!({
                "modus": "nur-geraet",
                "hinweis": "WA ist eine Obergrenze: fremde Schreiblast eingeschlossen, nicht abgezogen",
                "faelle": cases,
            }))
            .map_err(|e| format!("JSON: {e}"))?;
            std::fs::write(&out, json).map_err(|e| format!("{}: {e}", out.display()))?;
        }
    }
    eprintln!("block-io: Bericht {}", out.display());
    if cases.iter().any(|c| !c.valid) {
        return Err("mindestens ein Fall INVALID (Gründe im Bericht)".into());
    }
    Ok(())
}

/// Zählt Schreibanteile je Dateiart (`B-584`).
fn count_shares(
    runtime: &tokio::runtime::Runtime,
    data_dir: &std::path::Path,
    args: &Args,
) -> Result<(), String> {
    let docs = args.docs.unwrap_or(SMALL_DOCS);
    let reports = runtime.block_on(contextra_bench::block_io_anteile::run(
        data_dir, args.load, docs,
    ))?;
    for report in &reports {
        let line = serde_json::to_string(report).map_err(|e| format!("JSON: {e}"))?;
        println!("{line}");
    }
    let load = serde_json::to_value(args.load).map_err(|e| format!("JSON: {e}"))?;
    let out = args.out.clone().unwrap_or_else(|| {
        PathBuf::from(format!(
            "target/reports/block-io-anteile-{}-{docs}.json",
            load.as_str().unwrap_or("?")
        ))
    });
    if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(&reports).map_err(|e| format!("JSON: {e}"))?;
    std::fs::write(&out, json).map_err(|e| format!("{}: {e}", out.display()))?;
    eprintln!("block-io: Bericht {}", out.display());
    Ok(())
}

fn measure() -> Result<(), String> {
    let args = parse_args()?;
    let data_dir = std::fs::canonicalize(&args.data_dir)
        .map_err(|e| format!("{}: {e}", args.data_dir.display()))?;
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|e| format!("Runtime: {e}"))?;
    if args.anteile {
        count_shares(&runtime, &data_dir, &args)
    } else if args.nur_geraet {
        measure_device_only(&runtime, &data_dir, &args)
    } else {
        measure_strict(&runtime, &data_dir, args.docs.unwrap_or(DEFAULT_DOCS))
    }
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
