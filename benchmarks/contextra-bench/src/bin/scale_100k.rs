// FILE-CONTEXT
// STAND: 2026-09-30
// ZWECK: Skalierungs-Benchmark fuer 100.000 Dokumente zur Messung von Einfügerat, Suchlatenz und RSS-Speicher

use contextra_engine::{Contextra, ContextraConfig};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use tempfile::TempDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IntervalResult {
    pub docs_inserted: u64,
    pub insert_rate_docs_per_sec: f64,
    pub search_p50_ns: u64,
    pub search_p95_ns: u64,
    pub search_p99_ns: u64,
    pub rss_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScaleBenchmarkOutput {
    pub disclaimer: String,
    pub total_docs_requested: u64,
    pub step_size: u64,
    pub dimension: usize,
    pub seed: u64,
    pub aborted_at_docs: Option<u64>,
    pub error: Option<String>,
    pub intervals: Vec<IntervalResult>,
}

struct SimplePrng {
    state: u64,
}

impl SimplePrng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }

    #[allow(clippy::cast_possible_truncation)] // u liegt in [0, 1), Rundung auf f32 gewollt
    fn next_f32(&mut self) -> f32 {
        let u = (self.next_u64() >> 11) as f64;
        (u / (1u64 << 53) as f64) as f32
    }

    fn next_vector(&mut self, dim: usize) -> Vec<f32> {
        let mut vec: Vec<f32> = (0..dim).map(|_| self.next_f32() - 0.5).collect();
        let norm_sq: f32 = vec.iter().map(|x| x * x).sum();
        let norm = norm_sq.sqrt();
        if norm > 1e-6 {
            for x in vec.iter_mut() {
                *x /= norm;
            }
        }
        vec
    }
}

fn read_rss_bytes() -> u64 {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if line.starts_with("VmRSS:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if let Some(Ok(kb)) = parts.get(1).map(|p| p.parse::<u64>()) {
                    return kb * 1024;
                }
            }
        }
    }
    0
}

/// Liest den Zahlenwert hinter `flag`; ein fehlender oder ungültiger Wert ist ein Fehler.
fn num_value<T: std::str::FromStr>(args: &[String], i: usize, flag: &str) -> Result<T, String> {
    let raw = args
        .get(i + 1)
        .ok_or_else(|| format!("{flag}: Wert fehlt"))?;
    raw.parse()
        .map_err(|_| format!("{flag}: ungültiger Wert '{raw}'"))
}

/// Geparste Argumente: Dokumente, Schrittweite, Dimension, Seed, Anfragen, Ausgabepfad.
type CliArgs = (u64, u64, usize, u64, usize, PathBuf);

fn parse_cli_args() -> Result<Option<CliArgs>, String> {
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|a| a == "--help" || a == "-h") {
        println!(
            "scale-100k — Contextra Skalierungs-Benchmark\n\n\
             VERWENDUNG:\n  scale-100k [OPTIONEN]\n\n\
             OPTIONEN:\n  \
             --docs <N>     Gesamtzahl Dokumente (Standard: 100000)\n  \
             --step <N>     Intervallgroesse (Standard: 10000)\n  \
             --dim <N>      Vektordimension (Standard: 128)\n  \
             --queries <N>  Suchanfragen je Intervall (Standard: 200)\n  \
             --seed <N>     PRNG-Seed (Standard: 42)\n  \
             --out <PFAD>   JSON-Ausgabepfad (Standard: benchmarks/results/scale_100k.json)\n  \
             --help, -h     Diese Hilfe anzeigen"
        );
        return Ok(None);
    }
    let mut docs = 100_000u64;
    let mut step = 10_000u64;
    let mut dim = 128usize;
    let mut seed = 42u64;
    let mut queries = 200usize;
    let mut out_path = PathBuf::from("benchmarks/results/scale_100k.json");

    let mut i = 1;
    while i < args.len() {
        let Some(flag) = args.get(i).map(String::as_str) else {
            break;
        };
        match flag {
            "--docs" => {
                docs = num_value(&args, i, flag)?;
                i += 1;
            }
            "--step" => {
                step = num_value(&args, i, flag)?;
                i += 1;
            }
            "--dim" => {
                dim = num_value(&args, i, flag)?;
                i += 1;
            }
            "--queries" => {
                queries = num_value::<usize>(&args, i, flag)?.max(1);
                i += 1;
            }
            "--seed" => {
                seed = num_value(&args, i, flag)?;
                i += 1;
            }
            "--out" => {
                if let Some(p) = args.get(i + 1) {
                    out_path = PathBuf::from(p);
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    Ok(Some((docs, step, dim, seed, queries, out_path)))
}

#[allow(clippy::disallowed_methods)] // CLI-Rand: Datenverzeichnis kommt aus der Umgebung
fn create_bench_tempdir() -> std::io::Result<TempDir> {
    if let Ok(dir) = std::env::var("BENCH_DATA_DIR") {
        let base = PathBuf::from(dir);
        fs::create_dir_all(&base)?;
        TempDir::new_in(base)
    } else {
        TempDir::new()
    }
}

fn write_output(output: &ScaleBenchmarkOutput, out_path: &PathBuf) -> std::io::Result<()> {
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() && !parent.exists() {
            fs::create_dir_all(parent)?;
        }
    }
    let json = serde_json::to_string_pretty(output)?;
    let tmp_name = format!(
        ".{}.tmp.{}",
        out_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("scale_out.json"),
        std::process::id()
    );
    let tmp_path = out_path.with_file_name(tmp_name);
    fs::write(&tmp_path, json)?;
    fs::rename(&tmp_path, out_path)
}

async fn run_benchmark() -> Result<(), Box<dyn std::error::Error>> {
    let Some((total_docs, step_size, dim, seed, num_queries, out_path)) = parse_cli_args()? else {
        return Ok(());
    };

    let disclaimer = format!(
        "Hinweis: Diese Zahlen messen nur Speicher- und Indexlatenz bzw. Retrieval-Genauigkeit auf dem genannten Testkorpus. Embedding-Inferenz addiert 10 bis 500 ms. Der Testkorpus umfasst {} Chunks; die Zahlen sind nicht auf größere Bestände extrapolierbar.",
        total_docs
    );

    let mut output = ScaleBenchmarkOutput {
        disclaimer,
        total_docs_requested: total_docs,
        step_size,
        dimension: dim,
        seed,
        aborted_at_docs: None,
        error: None,
        intervals: Vec::new(),
    };

    let mut prng = SimplePrng::new(seed);
    let temp_dir = create_bench_tempdir()?;

    let db_cfg = ContextraConfig {
        dimension: dim,
        ..Default::default()
    };

    let db = match Contextra::open_with_config(temp_dir.path(), db_cfg).await {
        Ok(db) => db,
        Err(e) => {
            output.error = Some(format!("Failed to open Contextra DB: {}", e));
            write_output(&output, &out_path)?;
            return Err(e.into());
        }
    };

    let col = match db.collection("scale_100k_col").await {
        Ok(col) => col,
        Err(e) => {
            output.error = Some(format!("Failed to open collection: {}", e));
            write_output(&output, &out_path)?;
            return Err(e.into());
        }
    };

    let mut current_docs = 0u64;

    while current_docs < total_docs {
        let target_docs = (current_docs + step_size).min(total_docs);
        let docs_to_insert = target_docs - current_docs;

        #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
        let insert_start = Instant::now();
        let mut insert_err = None;

        for i in 0..docs_to_insert {
            let doc_num = current_docs + i + 1;
            let doc_id = format!("doc_{}", doc_num);
            let vec = prng.next_vector(dim);
            let metadata = serde_json::json!({
                "title": format!("Document {}", doc_num),
                "text": format!("Synthetic text body for document number {}", doc_num),
            });

            if let Err(e) = col.insert(&doc_id, &vec, Some(metadata)).await {
                insert_err = Some(e);
                break;
            }
        }

        let insert_elapsed = insert_start.elapsed();

        if let Some(err) = insert_err {
            output.aborted_at_docs = Some(current_docs);
            output.error = Some(format!("Error during insertion: {}", err));
            write_output(&output, &out_path)?;
            return Err(err.into());
        }

        current_docs = target_docs;
        let insert_rate = if insert_elapsed.as_secs_f64() > 0.0 {
            docs_to_insert as f64 / insert_elapsed.as_secs_f64()
        } else {
            docs_to_insert as f64
        };

        // Measure search latencies over configured query iterations
        let mut query_latencies_ns = Vec::with_capacity(num_queries);
        let mut query_prng = SimplePrng::new(seed.wrapping_add(current_docs));

        let mut search_err = None;
        for _ in 0..num_queries {
            let q_vec = query_prng.next_vector(dim);
            #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
            let q_start = Instant::now();
            let res = col.query().embedding(&q_vec).k(10).execute().await;
            let q_duration = q_start.elapsed();

            match res {
                Ok(_) => {
                    let ns = u64::try_from(q_duration.as_nanos().max(1)).unwrap_or(u64::MAX);
                    query_latencies_ns.push(ns);
                }
                Err(e) => {
                    search_err = Some(e);
                    break;
                }
            }
        }

        if let Some(err) = search_err {
            output.aborted_at_docs = Some(current_docs);
            output.error = Some(format!("Error during search latency measurement: {}", err));
            write_output(&output, &out_path)?;
            return Err(err.into());
        }

        query_latencies_ns.sort_unstable();
        let p50_ns = query_latencies_ns
            .get(num_queries * 50 / 100)
            .copied()
            .unwrap_or(0);
        let p95_ns = query_latencies_ns
            .get(num_queries * 95 / 100)
            .copied()
            .unwrap_or(0);
        let p99_ns = query_latencies_ns
            .get(num_queries * 99 / 100)
            .copied()
            .unwrap_or(0);
        let rss = read_rss_bytes();

        output.intervals.push(IntervalResult {
            docs_inserted: current_docs,
            insert_rate_docs_per_sec: insert_rate,
            search_p50_ns: p50_ns,
            search_p95_ns: p95_ns,
            search_p99_ns: p99_ns,
            rss_bytes: rss,
        });
        write_output(&output, &out_path)?;

        println!(
            "[{}/{} docs] Insert: {:.1} docs/s | Search p50: {} ns, p95: {} ns, p99: {} ns | RSS: {} MB",
            current_docs,
            total_docs,
            insert_rate,
            p50_ns,
            p95_ns,
            p99_ns,
            rss / (1024 * 1024)
        );
    }

    write_output(&output, &out_path)?;
    println!(
        "Benchmark completed successfully. Output written to `{}`.",
        out_path.display()
    );
    Ok(())
}

// Runtime explizit statt `#[tokio::main]`: das Makro erzeugt `allow(clippy::expect_used)`,
// das mit dem Zero-Panic-Gate (`-F`) kollidiert.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(run_benchmark())
}
