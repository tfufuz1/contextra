// FILE-CONTEXT
// STAND: 2026-09-30
// ZWECK: Skalierungs-Benchmark fuer 100.000 Dokumente zur Messung von Einfügerat, Suchlatenz und RSS-Speicher

#![forbid(unsafe_code)]

use contextra_bench::engine_harness::BenchStore;
use contextra_bench::r1::{
    dir_total_bytes, percentile, proc_smaps_rollup, proc_status_bytes, HostGuard, HostInfo,
};
use contextra_bench::write_counters::WriteCounters;
use contextra_engine::MAX_BATCH_DOCS;
use contextra_types::AwaitLevel;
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
    /// Hybrid-Suche (Text und Vektor) p50/p99.
    #[serde(default)]
    pub hybrid_p50_ns: u64,
    #[serde(default)]
    pub hybrid_p99_ns: u64,
    pub rss_bytes: u64,
    /// M4 Speicheraufschlüsselung: anonymer PSS-Anteil (Heap ohne File-Cache) in Bytes.
    #[serde(default)]
    pub pss_anon_bytes: u64,
    /// M1 Schreibverstärkung über die bisher eingefügten Dokumente (`write_bytes / payload_bytes`).
    #[serde(default)]
    pub write_amplification: f64,
    /// M1 laut Blockgerät bzw. `io.stat` der cgroup (`None`: nicht messbar).
    #[serde(default)]
    pub write_amplification_device: Option<f64>,
    #[serde(default)]
    pub write_amplification_cgroup: Option<f64>,
    /// Wartezeit bis der Hintergrund-HNSW-Aufbau die Suchlatenz stabilisiert hat (Sekunden).
    #[serde(default)]
    pub settle_secs: f64,
    /// Latenz hat sich innerhalb der Wartezeit stabilisiert (sonst ist p50 nicht belastbar).
    #[serde(default)]
    pub settled: bool,
    /// Recall@10 gegen exakten Kosinus-Scan über alle bisher eingefügten Vektoren.
    #[serde(default)]
    pub recall_at_10: f64,
}

fn cosine_dist(a: &[f32], b: &[f32]) -> f64 {
    let (mut d, mut na, mut nb) = (0f64, 0f64, 0f64);
    for (x, y) in a.iter().zip(b) {
        d += f64::from(*x) * f64::from(*y);
        na += f64::from(*x) * f64::from(*x);
        nb += f64::from(*y) * f64::from(*y);
    }
    1.0 - d / (na.sqrt() * nb.sqrt()).max(1e-12)
}

/// Messwerte nach Schließen und Wiederöffnen des Stores.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReopenResult {
    pub open_ms: f64,
    /// B-1063: davon `Engine::open` (WAL-Replay, Schlüssel, Manifeste, Indexladen).
    #[serde(default)]
    pub open_engine_ms: f64,
    /// B-1063: davon `Engine::collection`.
    #[serde(default)]
    pub open_collection_ms: f64,
    #[serde(default)]
    pub frames_replayed: u64,
    #[serde(default)]
    pub segments_loaded: u64,
    pub first_query_ms: f64,
    pub hits: usize,
    pub recall_at_10: f64,
}

/// Messwerte der Lösch-Phase (`erase(.., Purged)`) auf dem vollen Bestand (B-712).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EraseResult {
    pub docs_erased: u64,
    pub rss_before_bytes: u64,
    pub rss_peak_bytes: u64,
    pub rss_after_bytes: u64,
    pub total_ms: f64,
    pub per_doc_p50_ms: f64,
    pub per_doc_p99_ms: f64,
    /// Größe des Datenverzeichnisses unmittelbar vor der ersten Löschung.
    #[serde(default)]
    pub disk_bytes_before: u64,
    /// `AB-6`: während der Löschungen geschriebene Bytes je Byte `disk_bytes_before`.
    #[serde(default)]
    pub written_per_disk_byte: f64,
    #[serde(default)]
    pub written_per_disk_byte_device: Option<f64>,
    #[serde(default)]
    pub written_per_disk_byte_cgroup: Option<f64>,
    /// Positivkontrolle: zu löschende Dokumente, die die Suche vorher fand.
    #[serde(default)]
    pub found_before: u64,
    /// Gelöschte Dokumente, die die Suche danach noch liefert (muss 0 sein).
    #[serde(default)]
    pub found_after: u64,
}

/// Szenario `upsert_batch`: derselbe Bestand in gebündelten Commits, eigener Store.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpsertBatchResult {
    pub docs: u64,
    pub batch_size: u64,
    pub docs_per_sec: f64,
    pub write_amplification: f64,
    pub write_amplification_device: Option<f64>,
    pub write_amplification_cgroup: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScaleBenchmarkOutput {
    pub disclaimer: String,
    pub total_docs_requested: u64,
    pub step_size: u64,
    pub dimension: usize,
    pub seed: u64,
    /// Vektorverteilung: `zufall` oder `cluster`.
    #[serde(default)]
    pub vektoren: String,
    #[serde(default)]
    pub upsert_batch: Option<UpsertBatchResult>,
    /// Dateisystemtyp des Datenverzeichnisses (aus `/proc/mounts`, z. B. `ext4`).
    #[serde(default)]
    pub data_fs_type: Option<String>,
    pub aborted_at_docs: Option<u64>,
    pub error: Option<String>,
    pub intervals: Vec<IntervalResult>,
    #[serde(default)]
    pub reopen: Option<ReopenResult>,
    #[serde(default)]
    pub erase: Option<EraseResult>,
    /// Gründe, aus denen Zeit- und Speicherwerte nicht belastbar sind (leer: kein Einwand).
    #[serde(default)]
    pub invalid_reasons: Vec<String>,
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

/// Streuung um das Clusterzentrum relativ zu dessen Länge.
const CLUSTER_NOISE: f32 = 0.35;

/// Erzeugt Bestands- und Anfragevektoren derselben Verteilung.
struct VectorSource {
    dim: usize,
    /// Leer: gleichverteilte Zufallsvektoren.
    centers: Vec<Vec<f32>>,
}

impl VectorSource {
    fn new(clustered: bool, dim: usize, docs: u64, seed: u64) -> Self {
        let mut prng = SimplePrng::new(seed ^ 0xc1a5);
        let count = if clustered {
            (docs / 500).clamp(16, 256)
        } else {
            0
        };
        Self {
            dim,
            centers: (0..count).map(|_| prng.next_vector(dim)).collect(),
        }
    }

    fn sample(&self, prng: &mut SimplePrng) -> Vec<f32> {
        if self.centers.is_empty() {
            return prng.next_vector(self.dim);
        }
        #[allow(clippy::cast_possible_truncation)] // Rest ist kleiner als die Clusterzahl
        let pick = (prng.next_u64() % self.centers.len() as u64) as usize;
        let noise = prng.next_vector(self.dim);
        let mut v: Vec<f32> = match self.centers.get(pick) {
            Some(center) => center
                .iter()
                .zip(&noise)
                .map(|(c, n)| c + CLUSTER_NOISE * n)
                .collect(),
            None => noise,
        };
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        v.iter_mut().for_each(|x| *x /= norm);
        v
    }
}

async fn run_upsert_batch(
    source: &VectorSource,
    docs: u64,
    batch: u64,
    seed: u64,
) -> Result<UpsertBatchResult, Box<dyn std::error::Error>> {
    let dir = create_bench_tempdir()?;
    let col = BenchStore::open(dir.path(), "upsert_batch_col", u32::try_from(source.dim)?).await?;
    let mut prng = SimplePrng::new(seed);
    let vec_bytes = u64::try_from(source.dim)?.saturating_mul(4);
    let mut payload = 0u64;
    let before = WriteCounters::read(dir.path())?;
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let start = Instant::now();
    let mut next = 1u64;
    while next <= docs {
        let end = next.saturating_add(batch - 1).min(docs);
        let mut writes = Vec::with_capacity(usize::try_from(end - next + 1)?);
        for n in next..=end {
            let key = format!("doc_{n}");
            let text = format!("Document {n}\nSynthetic text body for document number {n}");
            payload = payload
                .saturating_add(u64::try_from(key.len() + text.len())?)
                .saturating_add(vec_bytes);
            writes.push((key, source.sample(&mut prng), text));
        }
        col.insert_batch(&writes).await?;
        next = end + 1;
    }
    let docs_per_sec = docs as f64 / start.elapsed().as_secs_f64().max(1e-9);
    col.close().await?;
    let wa = WriteCounters::read(dir.path())?.amplification_since(&before, payload);
    Ok(UpsertBatchResult {
        docs,
        batch_size: batch,
        docs_per_sec,
        write_amplification: wa.proc,
        write_amplification_device: wa.device,
        write_amplification_cgroup: wa.cgroup,
    })
}

/// Zahl der Dokumente `doc_1..=doc_{n}`, die eine Suche mit ihrem Text und Vektor liefert.
async fn count_found(
    col: &BenchStore,
    all_vecs: &[Vec<f32>],
    n: u64,
) -> Result<u64, Box<dyn std::error::Error>> {
    let mut found = 0u64;
    for (i, vector) in (1..=n).zip(all_vecs) {
        let text = format!("document number {i}");
        let hits = col.search(Some(&text), Some(vector), 10).await?;
        found += u64::from(hits.contains(&format!("doc_{i}")));
    }
    Ok(found)
}

/// Liest den Zahlenwert hinter `flag`; ein fehlender oder ungültiger Wert ist ein Fehler.
fn num_value<T: std::str::FromStr>(args: &[String], i: usize, flag: &str) -> Result<T, String> {
    let raw = args
        .get(i + 1)
        .ok_or_else(|| format!("{flag}: Wert fehlt"))?;
    raw.parse()
        .map_err(|_| format!("{flag}: ungültiger Wert '{raw}'"))
}

#[derive(Debug, Clone)]
struct CliArgs {
    docs: u64,
    step: u64,
    dim: usize,
    seed: u64,
    queries: usize,
    out: PathBuf,
    /// `zufall`, `cluster` oder `beide`.
    vektoren: String,
    /// Batchgröße des Szenarios `upsert_batch`; 0 lässt es aus.
    batch: u64,
}

fn parse_cli_args() -> Result<Option<CliArgs>, String> {
    parse_args_from(&std::env::args().collect::<Vec<_>>())
}

fn parse_args_from(args: &[String]) -> Result<Option<CliArgs>, String> {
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
             --vektoren <V> zufall | cluster | beide (Standard: zufall)\n  \
             --batch <N>    Batchgroesse fuer upsert_batch, 0 = aus (Standard und Maximum: 64)\n  \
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
    let mut vektoren = "zufall".to_string();
    let mut batch = MAX_BATCH_DOCS as u64;

    let mut i = 1;
    while i < args.len() {
        let Some(flag) = args.get(i).map(String::as_str) else {
            break;
        };
        match flag {
            "--docs" => {
                docs = num_value(args, i, flag)?;
                i += 1;
            }
            "--step" => {
                step = num_value(args, i, flag)?;
                i += 1;
            }
            "--dim" => {
                dim = num_value(args, i, flag)?;
                i += 1;
            }
            "--queries" => {
                queries = num_value::<usize>(args, i, flag)?.max(1);
                i += 1;
            }
            "--seed" => {
                seed = num_value(args, i, flag)?;
                i += 1;
            }
            "--batch" => {
                batch = num_value(args, i, flag)?;
                if batch > MAX_BATCH_DOCS as u64 {
                    return Err(format!(
                        "--batch {batch} überschreitet MAX_BATCH_DOCS ({MAX_BATCH_DOCS})"
                    ));
                }
                i += 1;
            }
            "--vektoren" => {
                match args.get(i + 1).map(String::as_str) {
                    Some(v @ ("zufall" | "cluster" | "beide")) => vektoren = v.to_string(),
                    other => return Err(format!("--vektoren: ungültiger Wert {other:?}")),
                }
                i += 1;
            }
            "--out" => {
                let p = args.get(i + 1).ok_or("--out: Wert fehlt")?;
                out_path = PathBuf::from(p);
                i += 1;
            }
            other => return Err(format!("unbekanntes Argument '{other}'")),
        }
        i += 1;
    }

    Ok(Some(CliArgs {
        docs,
        step,
        dim,
        seed,
        queries,
        out: out_path,
        vektoren,
        batch,
    }))
}

#[allow(clippy::disallowed_methods)] // CLI-Rand: Datenverzeichnis kommt aus der Umgebung
fn create_bench_tempdir() -> std::io::Result<TempDir> {
    let base = match std::env::var("BENCH_DATA_DIR") {
        Ok(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
        _ => PathBuf::from("target/bench-fsync-probe"),
    };
    fs::create_dir_all(&base)?;
    TempDir::new_in(base)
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

/// Exakte Top-10 per Kosinus-Scan; `all_vecs[i]` gehört zu `doc_{i+1}`.
fn exact_top10(
    q: &[f32],
    all_vecs: &[Vec<f32>],
    erased: u64,
) -> std::collections::BTreeSet<String> {
    let mut exact: Vec<(f64, usize)> = all_vecs
        .iter()
        .enumerate()
        .map(|(i, v)| (cosine_dist(q, v), i + 1))
        .filter(|(_, id)| u64::try_from(*id).is_ok_and(|id| id > erased))
        .collect();
    exact.sort_by(|a, b| a.0.total_cmp(&b.0));
    exact
        .iter()
        .take(10)
        .map(|(_, i)| format!("doc_{i}"))
        .collect()
}

/// Recall@10 gegen exakten Kosinus-Scan über `all_vecs` (20 Anfragen); die gelöschten
/// `doc_1..=doc_{erased}` gehören nicht zur Wahrheit.
async fn measure_recall(
    col: &BenchStore,
    all_vecs: &[Vec<f32>],
    seed: u64,
    source: &VectorSource,
    erased: u64,
) -> Result<f64, Box<dyn std::error::Error>> {
    let mut rec_prng = SimplePrng::new(seed ^ 0x7ec0);
    let (mut hit, mut tot) = (0usize, 0usize);
    for _ in 0..20 {
        let q = source.sample(&mut rec_prng);
        let truth = exact_top10(&q, all_vecs, erased);
        let got = col.search(None, Some(&q), 10).await?;
        hit += got.iter().filter(|k| truth.contains(*k)).count();
        tot += truth.len();
    }
    Ok(if tot == 0 {
        0.0
    } else {
        hit as f64 / tot as f64
    })
}

async fn run_benchmark() -> Result<(), Box<dyn std::error::Error>> {
    let Some(args) = parse_cli_args()? else {
        return Ok(());
    };
    if args.vektoren != "beide" {
        return run_distribution(&args, args.vektoren == "cluster", args.out.clone()).await;
    }
    run_distribution(&args, false, args.out.clone()).await?;
    let stem = args
        .out
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("scale");
    let clustered = args.out.with_file_name(format!("{stem}_cluster.json"));
    run_distribution(&args, true, clustered).await
}

async fn run_distribution(
    args: &CliArgs,
    clustered: bool,
    out_path: PathBuf,
) -> Result<(), Box<dyn std::error::Error>> {
    let CliArgs {
        docs: total_docs,
        step: step_size,
        dim,
        seed,
        queries: num_queries,
        batch,
        ..
    } = *args;
    let source = VectorSource::new(clustered, dim, total_docs, seed);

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
        vektoren: if clustered { "cluster" } else { "zufall" }.to_string(),
        upsert_batch: None,
        data_fs_type: None,
        aborted_at_docs: None,
        error: None,
        intervals: Vec::new(),
        reopen: None,
        erase: None,
        invalid_reasons: Vec::new(),
    };

    let guard = HostGuard::start()?;
    let mut prng = SimplePrng::new(seed);
    let temp_dir = create_bench_tempdir()?;
    output.data_fs_type = HostInfo::detect(&temp_dir.path().to_string_lossy())?.data_fs_type;
    let written_start = WriteCounters::read(temp_dir.path())?;
    let mut logical_payload_bytes = 0u64;
    let vec_bytes = u64::try_from(dim)?.saturating_mul(4);

    let dim_u32 = u32::try_from(dim)?;
    let col = match BenchStore::open(temp_dir.path(), "scale_100k_col", dim_u32).await {
        Ok(col) => col,
        Err(e) => {
            output.error = Some(format!("Failed to open Contextra store: {}", e));
            write_output(&output, &out_path)?;
            return Err(e.into());
        }
    };

    let mut current_docs = 0u64;
    let mut all_vecs: Vec<Vec<f32>> = Vec::new();

    while current_docs < total_docs {
        let target_docs = (current_docs + step_size).min(total_docs);
        let docs_to_insert = target_docs - current_docs;

        #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
        let insert_start = Instant::now();
        let mut insert_err = None;

        for i in 0..docs_to_insert {
            let doc_num = current_docs + i + 1;
            let doc_id = format!("doc_{}", doc_num);
            let vec = source.sample(&mut prng);
            all_vecs.push(vec.clone());
            let text =
                format!("Document {doc_num}\nSynthetic text body for document number {doc_num}");
            logical_payload_bytes = logical_payload_bytes
                .saturating_add(u64::try_from(doc_id.len())?)
                .saturating_add(u64::try_from(text.len())?)
                .saturating_add(vec_bytes);

            if let Err(e) = col.insert(&doc_id, &vec, text).await {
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

        // Einschwingen: der HNSW-Aufbau läuft im Hintergrund und wird von der Suche angestoßen.
        // Gemessen wird erst, wenn die Engine meldet: kein Aufbau läuft oder ist fällig.
        #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
        let settle_start = Instant::now();
        let mut settled = false;
        let mut probe_prng = SimplePrng::new(seed ^ 0x005e_771e);
        while settle_start.elapsed().as_secs() < 600 {
            let q = source.sample(&mut probe_prng);
            col.search(None, Some(&q), 10).await?;
            if col.vector_index_idle() {
                settled = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        }
        let settle_secs = settle_start.elapsed().as_secs_f64();

        // Measure search latencies over configured query iterations
        let mut query_latencies_ns = Vec::with_capacity(num_queries);
        let mut query_prng = SimplePrng::new(seed.wrapping_add(current_docs));

        let mut search_err = None;
        for _ in 0..num_queries {
            let q_vec = source.sample(&mut query_prng);
            #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
            let q_start = Instant::now();
            let res = col.search(None, Some(&q_vec), 10).await;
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
        let p50_ns = percentile(&query_latencies_ns, 500);
        let p95_ns = percentile(&query_latencies_ns, 950);
        let p99_ns = percentile(&query_latencies_ns, 990);
        let rss = proc_status_bytes("VmRSS")?;
        let pss_anon_bytes = proc_smaps_rollup()?.pss_anon_bytes;
        if !settled {
            output.invalid_reasons.push(format!(
                "{current_docs} Dokumente: Index nicht eingeschwungen"
            ));
        }
        let wa = WriteCounters::read(temp_dir.path())?
            .amplification_since(&written_start, logical_payload_bytes);

        // Hybrid-Latenz (Text und Vektor).
        let mut hybrid_ns = Vec::with_capacity(num_queries);
        let mut hybrid_prng = SimplePrng::new(seed.wrapping_add(current_docs) ^ 0x4879);
        for _ in 0..num_queries {
            let q_vec = source.sample(&mut hybrid_prng);
            let n = hybrid_prng.next_u64() % current_docs.max(1) + 1;
            let text = format!("document number {n}");
            #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
            let q_start = Instant::now();
            col.search(Some(&text), Some(&q_vec), 10).await?;
            hybrid_ns.push(u64::try_from(q_start.elapsed().as_nanos().max(1)).unwrap_or(u64::MAX));
        }
        hybrid_ns.sort_unstable();
        let hybrid_p50_ns = percentile(&hybrid_ns, 500);
        let hybrid_p99_ns = percentile(&hybrid_ns, 990);

        let recall_at_10 = measure_recall(&col, &all_vecs, seed, &source, 0).await?;

        output.intervals.push(IntervalResult {
            docs_inserted: current_docs,
            insert_rate_docs_per_sec: insert_rate,
            search_p50_ns: p50_ns,
            search_p95_ns: p95_ns,
            search_p99_ns: p99_ns,
            hybrid_p50_ns,
            hybrid_p99_ns,
            rss_bytes: rss,
            pss_anon_bytes,
            write_amplification: wa.proc,
            write_amplification_device: wa.device,
            write_amplification_cgroup: wa.cgroup,
            settle_secs,
            settled,
            recall_at_10,
        });
        write_output(&output, &out_path)?;

        println!(
            "[{}/{} docs] Insert: {:.1} docs/s | Search p50: {} ns, p95: {} ns, p99: {} ns | RSS: {} MB | settle {:.0}s ({}) | hybrid p50: {} ns, p99: {} ns | recall@10 {:.3}",
            current_docs,
            total_docs,
            insert_rate,
            p50_ns,
            p95_ns,
            p99_ns,
            rss / (1024 * 1024),
            settle_secs,
            if settled { "ok" } else { "NICHT stabil" },
            hybrid_p50_ns,
            hybrid_p99_ns,
            recall_at_10
        );
    }

    // Lösch-Phase: bis zu 100 Dokumente physisch löschen (Purged), RSS-Spitze und Dauer je Aufruf.
    let erase_n = (current_docs / 100).clamp(1, 100);
    let found_before = count_found(&col, &all_vecs, erase_n).await?;
    if found_before < erase_n {
        output.invalid_reasons.push(format!(
            "Loeschphase: Positivkontrolle fand nur {found_before} von {erase_n} Dokumenten"
        ));
    }
    let disk_bytes_before = dir_total_bytes(temp_dir.path())?;
    let erase_counters = WriteCounters::read(temp_dir.path())?;
    let rss_before_bytes = proc_status_bytes("VmRSS")?;
    let mut rss_peak_bytes = rss_before_bytes;
    let mut erase_ms: Vec<f64> = Vec::new();
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let erase_start = Instant::now();
    for n in 1..=erase_n {
        #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
        let t = Instant::now();
        col.erase(&format!("doc_{n}"), AwaitLevel::Purged).await?;
        erase_ms.push(t.elapsed().as_secs_f64() * 1000.0);
        rss_peak_bytes = rss_peak_bytes.max(proc_status_bytes("VmRSS")?);
    }
    let total_ms = erase_start.elapsed().as_secs_f64() * 1000.0;
    erase_ms.sort_by(|a, b| a.total_cmp(b));
    // Nearest-Rank: bei wenigen Aufrufen ist p99 das Maximum, nicht der zweitgrößte Wert.
    let pct = |per_mille: usize| -> f64 {
        let rank = (erase_ms.len() * per_mille).div_ceil(1000).max(1);
        erase_ms.get(rank - 1).copied().unwrap_or(0.0)
    };
    let written = WriteCounters::read(temp_dir.path())?
        .amplification_since(&erase_counters, disk_bytes_before);
    let rss_after_bytes = proc_status_bytes("VmRSS")?;
    let found_after = count_found(&col, &all_vecs, erase_n).await?;
    println!(
        "Erase AB-6: geschrieben je Bestandsbyte proc {:.2}, Geraet {:?} | auffindbar vorher {found_before}, nachher {found_after}",
        written.proc, written.device
    );
    println!(
        "Erase: {erase_n} Dokumente | gesamt {total_ms:.0} ms | p50 {:.1} ms | p99 {:.1} ms | RSS {} -> Spitze {} -> {} MiB",
        pct(500),
        pct(990),
        rss_before_bytes / (1024 * 1024),
        rss_peak_bytes / (1024 * 1024),
        rss_after_bytes / (1024 * 1024)
    );
    output.erase = Some(EraseResult {
        docs_erased: erase_n,
        rss_before_bytes,
        rss_peak_bytes,
        rss_after_bytes,
        total_ms,
        per_doc_p50_ms: pct(500),
        per_doc_p99_ms: pct(990),
        disk_bytes_before,
        written_per_disk_byte: written.proc,
        written_per_disk_byte_device: written.device,
        written_per_disk_byte_cgroup: written.cgroup,
        found_before,
        found_after,
    });
    if found_after > 0 {
        let error = format!("{found_after} geloeschte Dokumente sind noch auffindbar");
        output.error = Some(error.clone());
        write_output(&output, &out_path)?;
        return Err(error.into());
    }

    // Schließen und Wiederöffnen: Öffnungszeit, erste Anfrage, Treffer und Recall.
    col.close().await?;
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let open_start = Instant::now();
    let (col, open_t) = BenchStore::reopen_timed(temp_dir.path(), "scale_100k_col").await?;
    let open_ms = open_start.elapsed().as_secs_f64() * 1000.0;
    let mut reopen_prng = SimplePrng::new(seed ^ 0x0ea9);
    let q = source.sample(&mut reopen_prng);
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let fq_start = Instant::now();
    let hits = col.search(None, Some(&q), 10).await?.len();
    let first_query_ms = fq_start.elapsed().as_secs_f64() * 1000.0;
    let recall_at_10 = measure_recall(&col, &all_vecs, seed, &source, erase_n).await?;
    println!(
        "Reopen: open {open_ms:.1} ms (Engine::open {:.1}, collection {:.1}; {} Frames, {} Segmente) | erste Anfrage {first_query_ms:.1} ms | {hits} Treffer | recall@10 {recall_at_10:.3}",
        open_t.engine_open_ms, open_t.collection_ms, open_t.frames_replayed, open_t.segments_loaded
    );
    output.reopen = Some(ReopenResult {
        open_ms,
        open_engine_ms: open_t.engine_open_ms,
        open_collection_ms: open_t.collection_ms,
        frames_replayed: open_t.frames_replayed,
        segments_loaded: open_t.segments_loaded,
        first_query_ms,
        hits,
        recall_at_10,
    });
    col.close().await?;

    if batch > 0 {
        let result = run_upsert_batch(&source, total_docs, batch, seed).await?;
        println!(
            "upsert_batch({batch}): {:.1} docs/s | WA proc {:.2}, Gerät {:?}",
            result.docs_per_sec, result.write_amplification, result.write_amplification_device
        );
        output.upsert_batch = Some(result);
    }

    output.invalid_reasons.extend(guard.invalid_reasons()?);
    for reason in &output.invalid_reasons {
        println!("UNGUELTIG: {reason}");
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

#[cfg(test)]
mod tests {
    use super::*;

    /// Mittlerer Abstand zum jeweils nächsten von 200 Vektoren.
    fn mean_nearest(clustered: bool) -> f64 {
        let source = VectorSource::new(clustered, 64, 1_000, 7);
        let mut prng = SimplePrng::new(11);
        let docs: Vec<Vec<f32>> = (0..200).map(|_| source.sample(&mut prng)).collect();
        let sum: f64 = (0..20)
            .map(|_| {
                let q = source.sample(&mut prng);
                docs.iter()
                    .map(|d| cosine_dist(&q, d))
                    .fold(f64::MAX, f64::min)
            })
            .sum();
        sum / 20.0
    }

    #[test]
    fn geloeschte_dokumente_zaehlen_nicht_zur_wahrheit() {
        let vecs = vec![vec![1.0_f32, 0.0]; 12];
        let truth = exact_top10(&[1.0, 0.0], &vecs, 2);
        assert!(
            !truth.contains("doc_1") && !truth.contains("doc_2"),
            "{truth:?}"
        );
        assert_eq!(truth.len(), 10);
    }

    #[test]
    fn unbekannte_oder_wertlose_argumente_sind_fehler() {
        let parse =
            |a: &[&str]| parse_args_from(&a.iter().map(ToString::to_string).collect::<Vec<_>>());
        assert!(parse(&["x", "--quieries", "5"]).is_err());
        assert!(parse(&["x", "--out"]).is_err());
        assert!(parse(&["x", "--queries", "5"]).is_ok());
    }

    #[test]
    fn cluster_vektoren_haben_nahe_nachbarn() {
        assert!(mean_nearest(true) < 0.3, "{}", mean_nearest(true));
        assert!(mean_nearest(false) > 0.5, "{}", mean_nearest(false));
    }
}
