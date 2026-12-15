// FILE-CONTEXT
// ZWECK: B-34/B-43a R1-Messharness (100k × 384 d, deutscher Prüfkorpus): RSS nach Öffnen,
//        Ingest und Abfragen, Kaltstart bis erste Suche, BM25-Latenz p50/p95, Top-1-Nutzlast,
//        Trefferquote. Zielwerte laut SPEC §7.
// PHASEN: `build` (Korpus schreiben, Sidecar `r1_build.json`), `measure` (frischer Prozess:
//         WAL-Rest zählen, öffnen, messen), `all` (Standard: build, danach measure, je als
//         eigener Kindprozess). `--mit-wal-rest` lässt den Build ohne close() enden.

use contextra_bench::engine_harness::BenchStore;
use contextra_bench::r1::{
    doc_key, doc_text, median, percentile, proc_status_bytes, questions, wal_bytes, BuildInfo,
    Direction, HostInfo, Metric, R1Report, SplitMix, BUILD_INFO_FILE, QUESTION_COUNT,
    UNCHECKED_ON_R1,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

const COLLECTION: &str = "r1_col";
const MIB: f64 = 1024.0 * 1024.0;

type BoxErr = Box<dyn std::error::Error>;

struct Args {
    docs: u64,
    dim: usize,
    seed: u64,
    queries: usize,
    data_dir: Option<PathBuf>,
    out: PathBuf,
    phase: String,
    r1_confirmed: bool,
    mit_wal_rest: bool,
}

const HELP: &str = "r1-measure — B-34/B-43a R1-Messharness\n\n\
OPTIONEN:\n  --docs <N>       Chunks (Standard 100000)\n  --dim <N>        Dimension (Standard 384)\n  \
--seed <N>       Seed (Standard 42)\n  --queries <N>    Latenzproben, danach RSS-Messung (Standard 1000)\n  \
--data-dir <P>   Datenverzeichnis (Standard: temporär; für R1 ein ext4-Pfad)\n  \
--out <PFAD>     JSON-Bericht (Standard target/reports/r1_measure.json)\n  \
--phase <P>      all | build | measure (Standard all)\n  \
--mit-wal-rest   Build endet ohne close(): der Start der Messung hat WAL-Reste\n  \
--r1-bestaetigt  Der Lauf findet auf R1 statt (wird gegen /proc gegengeprüft)\n";

fn parse() -> Result<Option<Args>, String> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|a| a == "--help" || a == "-h") {
        print!("{HELP}");
        return Ok(None);
    }
    let mut a = Args {
        docs: 100_000,
        dim: 384,
        seed: 42,
        queries: 1000,
        data_dir: None,
        out: PathBuf::from("target/reports/r1_measure.json"),
        phase: "all".into(),
        r1_confirmed: false,
        mit_wal_rest: false,
    };
    let mut it = argv.iter();
    while let Some(flag) = it.next() {
        if flag == "--r1-bestaetigt" {
            a.r1_confirmed = true;
            continue;
        }
        if flag == "--mit-wal-rest" {
            a.mit_wal_rest = true;
            continue;
        }
        let v = it.next().ok_or_else(|| format!("{flag}: Wert fehlt"))?;
        let bad = |_: &dyn std::fmt::Debug| format!("{flag}: ungültiger Wert '{v}'");
        match flag.as_str() {
            "--docs" => a.docs = v.parse().map_err(|e| bad(&e))?,
            "--dim" => a.dim = v.parse().map_err(|e| bad(&e))?,
            "--seed" => a.seed = v.parse().map_err(|e| bad(&e))?,
            "--queries" => a.queries = v.parse::<usize>().map_err(|e| bad(&e))?.max(1),
            "--data-dir" => a.data_dir = Some(PathBuf::from(v)),
            "--out" => a.out = PathBuf::from(v),
            "--phase" => a.phase.clone_from(v),
            _ => return Err(format!("unbekannte Option '{flag}'")),
        }
    }
    Ok(Some(a))
}

async fn build(a: &Args, dir: &Path) -> Result<BuildInfo, BoxErr> {
    let qs = questions(a.docs)?;
    let anchors: BTreeMap<String, String> = qs
        .into_iter()
        .map(|q| (q.expected_key, q.compound))
        .collect();
    let store = BenchStore::open(dir, COLLECTION, u32::try_from(a.dim)?).await?;
    let mut rng = SplitMix::new(a.seed);
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let t = Instant::now();
    for n in 1..=a.docs {
        let key = doc_key(n);
        let text = doc_text(n, a.seed, anchors.get(&key).map(String::as_str));
        store.insert(&key, &rng.next_vector(a.dim), text).await?;
        if n % 10_000 == 0 {
            println!("build: {n}/{} Chunks", a.docs);
        }
    }
    // Einschwingen des Vektorindex, damit die Messphase einen stabilen Bestand sieht.
    let mut probe = SplitMix::new(a.seed ^ 0x5e77);
    for _ in 0..600 {
        store
            .search(None, Some(&probe.next_vector(a.dim)), 10)
            .await?;
        if store.vector_index_idle() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
    let build_secs = t.elapsed().as_secs_f64();
    let info = BuildInfo {
        build_secs,
        rss_nach_ingest_bytes: proc_status_bytes("VmRSS")?,
        mit_wal_rest: a.mit_wal_rest,
    };
    let p = dir.join(BUILD_INFO_FILE);
    std::fs::write(&p, serde_json::to_string_pretty(&info)?)
        .map_err(|e| format!("{}: {e}", p.display()))?;
    if a.mit_wal_rest {
        // Bewusst kein close(): der Prozess endet mit WAL-Resten wie nach einem Stromausfall.
        // Der Aufrufer startet die Messung erst nach dem Prozessende (Dateisperren).
        std::mem::forget(store);
    } else {
        store.close().await?;
    }
    Ok(info)
}

fn read_build_info(dir: &Path) -> Result<BuildInfo, BoxErr> {
    let p = dir.join(BUILD_INFO_FILE);
    let s = std::fs::read_to_string(&p)
        .map_err(|e| format!("{}: {e} (zuerst --phase build)", p.display()))?;
    Ok(serde_json::from_str(&s)?)
}

async fn measure(a: &Args, dir: &Path) -> Result<R1Report, BoxErr> {
    let qs = questions(a.docs)?;
    let build_info = read_build_info(dir)?;
    let host = HostInfo::detect(&dir.to_string_lossy())?;
    // Bestätigung zählt nur, wenn /proc sie stützt.
    let r1 = a.r1_confirmed && host.is_r1();
    if a.r1_confirmed && !r1 {
        eprintln!("WARNUNG: --r1-bestaetigt, aber der Host entspricht R1 nicht ({host:?}); Werte bleiben '{UNCHECKED_ON_R1}'.");
    }
    let first = qs.first().ok_or("keine Fragen")?;

    // WAL-Rest vor dem Öffnen: Dateigrößen auf der Platte, kein Schätzwert.
    let wal_rest = wal_bytes(dir)?;

    // Kaltstart: Öffnen (RSS danach) und erste BM25-Suche im frischen Prozess.
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let t0 = Instant::now();
    let store = BenchStore::reopen(dir, COLLECTION).await?;
    let rss_open = proc_status_bytes("VmRSS")?;
    store.search_payload(Some(&first.text), None, 10).await?;
    let cold_secs = t0.elapsed().as_secs_f64();

    // Genauigkeit und Nutzlast (je Frage genau eine Suche, BM25 ohne Vektor).
    let (mut top1, mut in10, mut payloads) = (0usize, 0usize, Vec::new());
    for q in &qs {
        let hits = store.search_payload(Some(&q.text), None, 10).await?;
        if hits.first().is_some_and(|h| h.0 == q.expected_key) {
            top1 += 1;
        }
        if hits.iter().any(|h| h.0 == q.expected_key) {
            in10 += 1;
        }
        if let Some(h) = hits.first() {
            payloads.push(u64::try_from(h.1)?);
        }
    }

    // BM25-Latenz: Aufwärmen, dann Fragen reihum (`--queries` Abfragen, Standard 1000).
    for q in qs.iter().take(20) {
        store.search(Some(&q.text), None, 10).await?;
    }
    let mut lat = Vec::with_capacity(a.queries);
    for i in 0..a.queries {
        let q = qs.get(i % QUESTION_COUNT).ok_or("keine Frage")?;
        #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
        let s = Instant::now();
        store.search(Some(&q.text), None, 10).await?;
        lat.push(u64::try_from(s.elapsed().as_nanos().max(1))?);
    }
    lat.sort_unstable();
    let rss_end = proc_status_bytes("VmRSS")?;
    let rss_peak = proc_status_bytes("VmHWM")?;
    store.close().await?;

    #[allow(clippy::cast_precision_loss)] // Messwerte < 2^52
    let ms = |ns: u64| ns as f64 / 1e6;
    #[allow(clippy::cast_precision_loss)]
    let frac = |n: usize| n as f64 / qs.len() as f64;
    #[allow(clippy::cast_precision_loss)]
    let mib = |b: u64| b as f64 / MIB;
    use Direction::{HigherIsBetter as Hi, LowerIsBetter as Lo};
    let m = |n: &str, u: &str, v: f64, p: f64, z: f64, d| Metric::new(n, u, v, p, z, d, r1);
    #[allow(clippy::cast_precision_loss)]
    let payload_median = median(&payloads) as f64;
    Ok(R1Report {
        disclaimer: format!(
            "Messung mit synthetischem deutschem Korpus; {UNCHECKED_ON_R1}, solange r1_confirmed=false. \
             Kaltstart ohne geleerten Page-Cache. Embedding-Inferenz nicht enthalten (Zufallsvektoren). \
             RSS-Ziele aus SPEC §5 gelten für Kaltstart; Ingest- und Abfrage-RSS sind Beobachtungen."
        ),
        r1_confirmed: r1,
        host,
        docs: a.docs,
        dim: a.dim,
        seed: a.seed,
        questions: qs.len(),
        queries: a.queries,
        build_secs: build_info.build_secs,
        start_mit_wal_rest: build_info.mit_wal_rest,
        wal_rest_bytes: wal_rest,
        page_cache_dropped: false,
        metrics: vec![
            m("rss_nach_oeffnen", "MiB", mib(rss_open), 1024.0, 512.0, Lo),
            m("rss_nach_ingest", "MiB", mib(build_info.rss_nach_ingest_bytes), 1024.0, 512.0, Lo),
            m("rss_nach_abfragen", "MiB", mib(rss_end), 1024.0, 512.0, Lo),
            m("rss_spitze_vmhwm", "MiB", mib(rss_peak), 1024.0, 512.0, Lo),
            m("kaltstart_bis_erste_suche", "s", cold_secs, 5.0, 2.0, Lo),
            m("bm25_p50", "ms", ms(percentile(&lat, 500)), 10.0, 10.0, Lo),
            m("bm25_p95", "ms", ms(percentile(&lat, 950)), 30.0, 30.0, Lo),
            m("top1_nutzlast_median", "Byte", payload_median, 2048.0, 2048.0, Lo),
            m("top1_trefferquote", "Anteil", frac(top1), 0.95, 0.95, Hi),
            m("recall_at_10", "Anteil", frac(in10), 0.95, 0.95, Hi),
        ],
    })
}

fn write_report(r: &R1Report, out: &Path) -> Result<(), BoxErr> {
    if let Some(p) = out.parent() {
        std::fs::create_dir_all(p)?;
    }
    std::fs::write(out, serde_json::to_string_pretty(r)?)?;
    Ok(())
}

/// Startet `r1-measure` als eigenen Prozess für eine Phase (Build und Messung getrennt).
fn child(exe: &Path, a: &Args, phase: &str, dir: &Path) -> Result<(), BoxErr> {
    let mut cmd = Command::new(exe);
    cmd.args(["--phase", phase, "--docs", &a.docs.to_string()])
        .args(["--dim", &a.dim.to_string(), "--seed", &a.seed.to_string()])
        .args(["--queries", &a.queries.to_string()])
        .arg("--data-dir")
        .arg(dir)
        .arg("--out")
        .arg(&a.out);
    if a.r1_confirmed {
        cmd.arg("--r1-bestaetigt");
    }
    if phase == "build" && a.mit_wal_rest {
        cmd.arg("--mit-wal-rest");
    }
    let st = cmd.status()?;
    if !st.success() {
        return Err(format!("Phase '{phase}' fehlgeschlagen: {st}").into());
    }
    Ok(())
}

async fn run() -> Result<(), BoxErr> {
    let Some(a) = parse()? else { return Ok(()) };
    // Datenverzeichnis: bei `all` und ohne Angabe temporär, sonst fest.
    let tmp;
    let dir = if let Some(d) = a.data_dir.clone() {
        std::fs::create_dir_all(&d)?;
        d
    } else if a.phase == "all" {
        tmp = tempfile::TempDir::new()?;
        tmp.path().to_path_buf()
    } else {
        return Err("--data-dir ist für build/measure Pflicht".into());
    };
    match a.phase.as_str() {
        "build" => {
            let info = build(&a, &dir).await?;
            println!(
                "build fertig in {:.1} s, RSS nach Ingest {:.1} MiB, Start mit WAL-Rest: {}",
                info.build_secs,
                info.rss_nach_ingest_bytes as f64 / MIB,
                info.mit_wal_rest
            );
        }
        "measure" => {
            let r = measure(&a, &dir).await?;
            write_report(&r, &a.out)?;
            print_report(&r);
        }
        "all" => {
            // Jede Phase in einem eigenen Prozess: kein Allokator-Erbe im RSS, und ein Build
            // ohne close() gibt die Dateisperren erst mit Prozessende frei.
            let exe = std::env::current_exe()?;
            child(&exe, &a, "build", &dir)?;
            child(&exe, &a, "measure", &dir)?;
        }
        other => return Err(format!("unbekannte Phase '{other}'").into()),
    }
    Ok(())
}

fn print_report(r: &R1Report) {
    println!(
        "R1 bestätigt: {} | Host: {} CPUs, {} KiB RAM, fs {:?}",
        r.r1_confirmed, r.host.logical_cpus, r.host.mem_total_kib, r.host.data_fs_type
    );
    println!(
        "Start mit WAL-Rest: {} ({} Bytes auf der Platte), Abfragen: {}",
        r.start_mit_wal_rest, r.wal_rest_bytes, r.queries
    );
    for m in &r.metrics {
        println!(
            "{:<28} {:>12.3} {:<6} (Pflicht {}, Ziel {}) → {}",
            m.name, m.value, m.unit, m.pflicht, m.ziel, m.status
        );
    }
}

// Runtime explizit statt `#[tokio::main]` (Zero-Panic-Gate, vgl. scale_100k).
fn main() -> Result<(), BoxErr> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(run())
}
