// FILE-CONTEXT
// STAND: 2026-09-07
// ZWECK: Standalone CLI Tooling für den Vergleich aktueller Benchmark-Ergebnisse mit der Baseline
// INVARIANTEN: Exit-Code 1 bei Regression > Schwellwert, Exit-Code 0 bei Erfolg, klare Human-Readable Logs.

#![forbid(unsafe_code)]

use contextra_bench::compare::compare_metrics_files;
use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_usage() {
    println!("Usage: compare-baseline [OPTIONS]");
    println!("Options:");
    println!("  --current <PATH>    Path to current evaluation metrics JSON (default: benchmarks/results/current_metrics.json)");
    println!("  --baseline <PATH>   Path to baseline metrics JSON (default: benchmarks/contextra-bench/baseline_metrics.json)");
    println!("  --threshold <FLOAT> Relative tolerance threshold (default: 0.05 for 5%)");
    println!("  --help              Display this help message");
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    let mut current_path = PathBuf::from("benchmarks/results/current_metrics.json");
    let mut baseline_path = PathBuf::from("benchmarks/contextra-bench/baseline_metrics.json");
    let mut threshold = 0.05f64;

    let mut i = 1;
    while i < args.len() {
        let flag = args.get(i).map(String::as_str).unwrap_or_default();
        if flag == "--help" || flag == "-h" {
            print_usage();
            return ExitCode::SUCCESS;
        }
        // Ein überlesenes Argument vergliche still die Vorgabedatei.
        let Some(value) = args.get(i + 1) else {
            eprintln!("[ERROR] Unknown argument or missing value: {flag}");
            return ExitCode::FAILURE;
        };
        match flag {
            "--current" => current_path = PathBuf::from(value),
            "--baseline" => baseline_path = PathBuf::from(value),
            "--threshold" => match value.parse::<f64>() {
                Ok(t) => threshold = t,
                Err(e) => {
                    eprintln!("[ERROR] Invalid threshold parameter `{value}`: {e}");
                    return ExitCode::FAILURE;
                }
            },
            _ => {
                eprintln!("[ERROR] Unknown argument: {flag}");
                return ExitCode::FAILURE;
            }
        }
        i += 2;
    }

    println!("=== Retrieval Quality Regression Gate Comparison ===");
    println!("Current Metrics : {}", current_path.display());
    println!("Baseline Metrics: {}", baseline_path.display());
    println!("Tolerance Drop  : {:.2}%\n", threshold * 100.0);

    match compare_metrics_files(&current_path, &baseline_path, threshold) {
        Ok(res) => {
            for pass in &res.pass_messages {
                println!("{}", pass);
            }
            for hint in &res.info_hints {
                println!("{}", hint);
            }

            if res.has_regression {
                eprintln!("\n❌ REGRESSION GATE FAILED!");
                for err in &res.errors {
                    eprintln!("{}", err);
                }
                ExitCode::FAILURE
            } else {
                println!("\n✅ REGRESSION GATE PASSED! All metrics within acceptable threshold.");
                ExitCode::SUCCESS
            }
        }
        Err(e) => {
            eprintln!("[ERROR] Comparison failed: {}", e);
            ExitCode::FAILURE
        }
    }
}
