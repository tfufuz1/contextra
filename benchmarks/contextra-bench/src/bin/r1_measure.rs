// FILE-CONTEXT
// ZWECK: B-34/B-43a R1-Messharness (100k × 384 d, deutscher Prüfkorpus): RSS nach Öffnen,
//        Ingest und Abfragen, Kaltstart bis erste Suche, BM25-Latenz p50/p95, Top-1-Nutzlast,
//        Trefferquote. Zielwerte laut SPEC §7.
// PHASEN: `build` (Korpus schreiben, Sidecar `r1_build.json`), `measure` (frischer Prozess:
//         WAL-Rest zählen, öffnen, messen), `all` (Standard: build, danach measure, je als
//         eigener Kindprozess). `--mit-wal-rest` lässt den Build ohne close() enden.

#![forbid(unsafe_code)]

use contextra_bench::engine_harness::BenchStore;
use contextra_bench::r1::{
    dir_total_bytes, doc_key, doc_text, drop_page_cache_dir, median, percentile, proc_io_stats,
    proc_smaps_rollup, proc_status_bytes, questions, require_real_fsync_in, wal_bytes, BuildInfo,
    Direction, HostGuard, HostInfo, Metric, R1Report, SplitMix, BUILD_INFO_FILE, QUESTION_COUNT,
    UNCHECKED_ON_R1,
};
use contextra_bench::write_counters::WriteCounters;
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
    stufen: bool,
}

const HELP: &str = "r1-measure — B-34/B-43a R1-Messharness\n\n\
OPTIONEN:\n  --docs <N>       Chunks (Standard 100000)\n  --dim <N>        Dimension (Standard 384)\n  \
--seed <N>       Seed (Standard 42)\n  --queries <N>    Latenzproben, danach RSS-Messung (Standard 1000)\n  \
--data-dir <P>   Datenverzeichnis (Standard: temporär; für R1 ein ext4-Pfad)\n  \
--out <PFAD>     JSON-Bericht (Standard target/reports/r1_measure.json)\n  \
--phase <P>      all | build | measure | check (Standard all)\n  \
--mit-wal-rest   Build endet ohne close(): der Start der Messung hat WAL-Reste\n  \
--stufen         Stufenlauf 10k -> 25k -> 50k -> 100k (bis --docs)\n  \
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
        stufen: false,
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
        if flag == "--stufen" {
            a.stufen = true;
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
    let io_before = proc_io_stats()?;
    let written_before = WriteCounters::read(dir)?;
    let mut logical_payload_bytes = 0u64;
    let vec_bytes = u64::try_from(a.dim)?.saturating_mul(4);
    let mut rng = SplitMix::new(a.seed);
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let t = Instant::now();
    for n in 1..=a.docs {
        let key = doc_key(n);
        let text = doc_text(n, a.seed, anchors.get(&key).map(String::as_str));
        logical_payload_bytes = logical_payload_bytes
            .saturating_add(u64::try_from(key.len())?)
            .saturating_add(u64::try_from(text.len())?)
            .saturating_add(vec_bytes);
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
    let rss_nach_ingest_bytes = proc_status_bytes("VmRSS")?;
    if a.mit_wal_rest {
        // Bewusst kein close(): der Prozess endet mit WAL-Resten wie nach einem Stromausfall.
        // Der Aufrufer startet die Messung erst nach dem Prozessende (Dateisperren).
        std::mem::forget(store);
    } else {
        store.close().await?;
    }
    let wa = WriteCounters::read(dir)?.amplification_since(&written_before, logical_payload_bytes);
    let io_after = proc_io_stats()?;
    let physical_write_bytes = io_after.write_bytes.saturating_sub(io_before.write_bytes);
    let syscall_write_bytes = io_after.wchar.saturating_sub(io_before.wchar);
    let disk_bytes_after_build = dir_total_bytes(dir)?;
    #[allow(clippy::cast_precision_loss)] // Messwerte < 2^52
    let write_amplification = if logical_payload_bytes > 0 {
        physical_write_bytes as f64 / logical_payload_bytes as f64
    } else {
        0.0
    };
    #[allow(clippy::cast_precision_loss)] // Messwerte < 2^52
    let space_amplification = if logical_payload_bytes > 0 {
        disk_bytes_after_build as f64 / logical_payload_bytes as f64
    } else {
        0.0
    };
    let info = BuildInfo {
        build_secs,
        rss_nach_ingest_bytes,
        mit_wal_rest: a.mit_wal_rest,
        logical_payload_bytes,
        physical_write_bytes,
        syscall_write_bytes,
        disk_bytes_after_build,
        write_amplification,
        space_amplification,
        write_amplification_device: wa.device,
        write_amplification_cgroup: wa.cgroup,
    };
    let p = dir.join(BUILD_INFO_FILE);
    std::fs::write(&p, serde_json::to_string_pretty(&info)?)
        .map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(info)
}

fn read_build_info(dir: &Path) -> Result<BuildInfo, BoxErr> {
    let p = dir.join(BUILD_INFO_FILE);
    let s = std::fs::read_to_string(&p)
        .map_err(|e| format!("{}: {e} (zuerst --phase build)", p.display()))?;
    Ok(serde_json::from_str(&s)?)
}

async fn measure(a: &Args, dir: &Path) -> Result<R1Report, BoxErr> {
    require_real_fsync_in(dir)?;
    let guard = HostGuard::start()?;
    let _advised = drop_page_cache_dir(dir)?;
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

    // Kaltstart (M7): Öffnen (RSS + smaps_rollup danach) und erste BM25-Suche getrennt messen.
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let t0 = Instant::now();
    let (store, open_t) = BenchStore::reopen_timed(dir, COLLECTION).await?;
    let open_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let rss_open = proc_status_bytes("VmRSS")?;
    let smaps_open = match proc_smaps_rollup() {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("WARNUNG: smaps_rollup (open): {e}");
            None
        }
    };
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let t_q0 = Instant::now();
    store.search_payload(Some(&first.text), None, 10).await?;
    let first_query_ms = t_q0.elapsed().as_secs_f64() * 1000.0;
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
    let smaps_end = match proc_smaps_rollup() {
        Ok(v) => Some(v),
        Err(e) => {
            eprintln!("WARNUNG: smaps_rollup (end): {e}");
            None
        }
    };
    store.close().await?;

    #[allow(clippy::cast_precision_loss)] // Messwerte < 2^52
    let ms = |ns: u64| ns as f64 / 1e6;
    #[allow(clippy::cast_precision_loss)]
    let frac = |n: usize| n as f64 / qs.len() as f64;
    #[allow(clippy::cast_precision_loss)]
    let mib = |b: u64| b as f64 / MIB;
    use Direction::{HigherIsBetter as Hi, LowerIsBetter as Lo};
    // Ein gedrosselter oder swappender Lauf bestätigt nichts, auch nicht auf R1.
    let invalid_reasons = guard.invalid_reasons()?;
    for reason in &invalid_reasons {
        eprintln!("UNGÜLTIG: {reason}");
    }
    let r1 = r1 && invalid_reasons.is_empty();
    let m = |n: &str, u: &str, v: f64, p: f64, z: f64, d| Metric::new(n, u, v, p, z, d, r1);
    #[allow(clippy::cast_precision_loss)]
    let payload_median = median(&payloads) as f64;
    let mut metrics = vec![
        m("rss_nach_oeffnen", "MiB", mib(rss_open), 1024.0, 512.0, Lo),
        m(
            "rss_nach_ingest",
            "MiB",
            mib(build_info.rss_nach_ingest_bytes),
            1024.0,
            512.0,
            Lo,
        ),
        m("rss_nach_abfragen", "MiB", mib(rss_end), 1024.0, 512.0, Lo),
        m("rss_spitze_vmhwm", "MiB", mib(rss_peak), 1024.0, 512.0, Lo),
        m("kaltstart_bis_erste_suche", "s", cold_secs, 5.0, 2.0, Lo),
        m("oeffnen_ms", "ms", open_ms, 5000.0, 1500.0, Lo),
        m(
            "oeffnen_engine_ms",
            "ms",
            open_t.engine_open_ms,
            5000.0,
            1500.0,
            Lo,
        ),
        m("erste_suche_ms", "ms", first_query_ms, 100.0, 20.0, Lo),
        m(
            "write_amplification",
            "x",
            build_info.write_amplification,
            6.0,
            3.5,
            Lo,
        ),
        m(
            "space_amplification",
            "x",
            build_info.space_amplification,
            4.0,
            2.5,
            Lo,
        ),
        m("bm25_p50", "ms", ms(percentile(&lat, 500)), 10.0, 10.0, Lo),
        m("bm25_p95", "ms", ms(percentile(&lat, 950)), 30.0, 30.0, Lo),
        m(
            "top1_nutzlast_median",
            "Byte",
            payload_median,
            2048.0,
            2048.0,
            Lo,
        ),
        m("top1_trefferquote", "Anteil", frac(top1), 0.95, 0.95, Hi),
        m("recall_at_10", "Anteil", frac(in10), 0.95, 0.95, Hi),
    ];
    if let Some(sm) = smaps_open {
        metrics.push(m(
            "pss_anon_nach_oeffnen",
            "MiB",
            mib(sm.pss_anon_bytes),
            512.0,
            400.0,
            Lo,
        ));
    }
    Ok(R1Report {
        disclaimer: format!(
            "Messung mit synthetischem deutschem Korpus; {UNCHECKED_ON_R1}, solange r1_confirmed=false. \
             Page-Cache vor dem Öffnen nur per POSIX_FADV_DONTNEED verworfen, Wirkung nicht belegt. Embedding-Inferenz nicht enthalten (Zufallsvektoren). \
             RSS-Ziele aus SPEC §5 gelten für Kaltstart; Ingest- und Abfrage-RSS sind Beobachtungen."
        ),
        r1_confirmed: r1,
        invalid_reasons,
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
        open_ms,
        open_engine_ms: open_t.engine_open_ms,
        open_collection_ms: open_t.collection_ms,
        open_frames_replayed: open_t.frames_replayed,
        open_segments_loaded: open_t.segments_loaded,
        first_query_ms,
        logical_payload_bytes: build_info.logical_payload_bytes,
        physical_write_bytes: build_info.physical_write_bytes,
        disk_bytes_after_build: build_info.disk_bytes_after_build,
        write_amplification: build_info.write_amplification,
        space_amplification: build_info.space_amplification,
        write_amplification_device: build_info.write_amplification_device,
        write_amplification_cgroup: build_info.write_amplification_cgroup,
        smaps_open,
        smaps_end,
        metrics,
    })
}

fn write_report(r: &R1Report, out: &Path) -> Result<(), BoxErr> {
    if let Some(p) = out.parent() {
        std::fs::create_dir_all(p)?;
    }
    std::fs::write(out, serde_json::to_string_pretty(r)?)?;
    Ok(())
}

fn copy_dir_reflink(src: &Path, dst: &Path) -> Result<(), BoxErr> {
    std::fs::create_dir_all(dst)?;
    let src_dot = format!("{}/.", src.display());
    let st = Command::new("cp")
        .args(["-a", "--reflink=auto", &src_dot])
        .arg(dst)
        .status();
    if matches!(st, Ok(s) if s.success()) {
        return Ok(());
    }
    copy_dir_recursive(src, dst)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), BoxErr> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&from, &to)?;
        } else {
            std::fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// Fail-fast-Konsistenzprüfung auf einer Kopie vor der Messung (Öffnen + Rauchsuche).
async fn consistency_check(a: &Args, dir: &Path) -> Result<(), BoxErr> {
    let qs = questions(a.docs)?;
    let first = qs.first().ok_or("keine Fragen")?;
    let store = BenchStore::reopen(dir, COLLECTION)
        .await
        .map_err(|e| format!("Aufbau inkonsistent: {e}"))?;
    store
        .search_payload(Some(&first.text), None, 5)
        .await
        .map_err(|e| format!("Aufbau inkonsistent: {e}"))?;
    store.close().await?;
    Ok(())
}

/// Startet `r1-measure` als eigenen Prozess für eine Phase (Build und Messung getrennt).
fn child(
    exe: &Path,
    a: &Args,
    phase: &str,
    dir: &Path,
    docs: u64,
    out: &Path,
) -> Result<(), BoxErr> {
    let mut cmd = Command::new(exe);
    cmd.args(["--phase", phase, "--docs", &docs.to_string()])
        .args(["--dim", &a.dim.to_string(), "--seed", &a.seed.to_string()])
        .args(["--queries", &a.queries.to_string()])
        .arg("--data-dir")
        .arg(dir)
        .arg("--out")
        .arg(out);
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

fn run_build_check_measure(
    exe: &Path,
    a: &Args,
    base_dir: &Path,
    docs: u64,
    out: &Path,
) -> Result<(), BoxErr> {
    let build_dir = base_dir.join(format!("build_{docs}"));
    std::fs::create_dir_all(&build_dir)?;
    child(exe, a, "build", &build_dir, docs, out)?;

    let check_copy = base_dir.join(format!("check_{docs}"));
    copy_dir_reflink(&build_dir, &check_copy)?;
    child(exe, a, "check", &check_copy, docs, out)?;

    let measure_copy = base_dir.join(format!("measure_{docs}"));
    copy_dir_reflink(&build_dir, &measure_copy)?;
    child(exe, a, "measure", &measure_copy, docs, out)?;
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
        #[allow(clippy::disallowed_methods)]
        // CLI-Rand: Datenverzeichnis aus Umgebung statt /tmp (tmpfs)
        let base = match std::env::var("BENCH_DATA_DIR") {
            Ok(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
            _ => PathBuf::from("target/bench-fsync-probe"),
        };
        std::fs::create_dir_all(&base)?;
        tmp = tempfile::TempDir::new_in(&base)?;
        tmp.path().to_path_buf()
    } else {
        return Err("--data-dir ist für build/measure/check Pflicht".into());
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
        "check" => {
            consistency_check(&a, &dir).await?;
        }
        "measure" => {
            let r = measure(&a, &dir).await?;
            write_report(&r, &a.out)?;
            print_report(&r);
        }
        "all" => {
            // Jede Phase in einem eigenen Prozess auf eigener Kopie: kein Allokator-Erbe im RSS,
            // und das Aufbauverzeichnis bleibt unverändert.
            let exe = std::env::current_exe()?;
            if a.stufen {
                let mut stages: Vec<u64> = [10_000u64, 25_000, 50_000, 100_000]
                    .into_iter()
                    .filter(|&s| s <= a.docs)
                    .collect();
                if stages.is_empty() {
                    stages.push(a.docs);
                }
                for (i, &docs) in stages.iter().enumerate() {
                    let stage_out = if i + 1 == stages.len() {
                        a.out.clone()
                    } else {
                        let stem = a.out.file_stem().and_then(|s| s.to_str()).unwrap_or("r1");
                        let ext = a.out.extension().and_then(|s| s.to_str()).unwrap_or("json");
                        a.out.with_file_name(format!("{stem}_{docs}.{ext}"))
                    };
                    run_build_check_measure(&exe, &a, &dir, docs, &stage_out)?;
                }
            } else {
                run_build_check_measure(&exe, &a, &dir, a.docs, &a.out)?;
            }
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
