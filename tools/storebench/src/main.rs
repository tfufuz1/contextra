//! CLI-Einstiegspunkt für `storebench`.

#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use contextra_types::ContextraError;
use storebench::backend::BackendKind;
use storebench::corpus::{DEFAULT_NUM_CHUNKS, GOLD_SET_SIZE};
use storebench::measure::{
    bench_tempdir, check_100k_memory_gate, check_db_consistency, count_rust_lines, default_dim,
    environment_reasons, measure_coldstart, measure_crash, measure_erasure, measure_rss_scale,
    measure_search, measure_search_under_load, measure_write_throughput, preserve_evidence_dir,
    read_mem_available_mib, run_prepare_db, run_recall_validation, worker_coldstart,
    worker_consistency_check, worker_crash_writer, worker_erasure, worker_quiesce, worker_rss,
    worker_search, worker_search_under_load, worker_write, BackendResults, HygieneReport,
    HygieneSnapshot, Measured,
};
use storebench::report::{
    evaluate_rule, red_findings, write_entscheidung_md, EnvironmentInfo, FullReport, StageReport,
};

/// 30 s bei 50 Anfragen je Sekunde; p99,9 braucht mehr als 1.000 Werte.
const LOAD_QUERIES: usize = 1500;

struct CliArgs {
    cmd: String,
    seed: u64,
    out: PathBuf,
    entscheidung: PathBuf,
    backend: Option<BackendKind>,
    dir: Option<PathBuf>,
    count: usize,
    dim: usize,
    repeats: usize,
    settle_secs: u64,
    crash_cycles: usize,
    crash_acks: usize,
    crash_min_acks: usize,
    write_docs: usize,
    rep: usize,
    start_seq: usize,
    stages: bool,
    cold_cache: bool,
}

fn parse_args() -> Result<CliArgs, ContextraError> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_else(|| "help".to_string());
    let mut cfg = CliArgs {
        cmd,
        seed: 42,
        out: PathBuf::from("results.json"),
        entscheidung: PathBuf::from("ENTSCHEIDUNG.md"),
        backend: None,
        dir: None,
        count: DEFAULT_NUM_CHUNKS,
        dim: default_dim(),
        repeats: 5,
        settle_secs: 300,
        crash_cycles: 1000,
        crash_acks: 20,
        crash_min_acks: 5,
        write_docs: 2000,
        rep: 0,
        start_seq: 0,
        stages: false,
        cold_cache: true,
    };

    while let Some(flag) = args.next() {
        if flag == "--stages" || flag == "--stufen" {
            cfg.stages = true;
            continue;
        }
        if flag == "--warm-cache" {
            cfg.cold_cache = false;
            continue;
        }
        if flag == "--cold-cache" {
            cfg.cold_cache = true;
            continue;
        }
        let val = args.next().ok_or_else(|| {
            ContextraError::InvalidInput(format!("fehlender Wert fuer {flag}").into())
        })?;
        match flag.as_str() {
            "--seed" => {
                cfg.seed = val
                    .parse()
                    .map_err(|_| ContextraError::InvalidInput("ungueltiger --seed".into()))?;
            }
            "--out" => cfg.out = PathBuf::from(val),
            "--entscheidung" => cfg.entscheidung = PathBuf::from(val),
            "--backend" => cfg.backend = Some(BackendKind::parse(&val)?),
            "--dir" => cfg.dir = Some(PathBuf::from(val)),
            "--count" => {
                cfg.count = val
                    .parse()
                    .map_err(|_| ContextraError::InvalidInput("ungueltiger --count".into()))?;
            }
            "--dim" => {
                cfg.dim = val
                    .parse()
                    .map_err(|_| ContextraError::InvalidInput("ungueltiger --dim".into()))?;
            }
            "--repeats" | "--repeat" => {
                let n: usize = val
                    .parse()
                    .map_err(|_| ContextraError::InvalidInput("ungueltiger --repeats".into()))?;
                if n == 0 {
                    return Err(ContextraError::InvalidInput("ungueltiger --repeats".into()));
                }
                cfg.repeats = n;
            }
            "--settle-secs" => {
                cfg.settle_secs = val.parse().map_err(|_| {
                    ContextraError::InvalidInput("ungueltiger --settle-secs".into())
                })?;
            }
            "--crash-cycles" => {
                cfg.crash_cycles = val.parse().map_err(|_| {
                    ContextraError::InvalidInput("ungueltiger --crash-cycles".into())
                })?;
            }
            "--crash-acks" => {
                cfg.crash_acks = val
                    .parse()
                    .map_err(|_| ContextraError::InvalidInput("ungueltiger --crash-acks".into()))?;
            }
            "--crash-min-acks" => {
                cfg.crash_min_acks = val.parse().map_err(|_| {
                    ContextraError::InvalidInput("ungueltiger --crash-min-acks".into())
                })?;
            }
            "--write-docs" => {
                cfg.write_docs = val
                    .parse()
                    .map_err(|_| ContextraError::InvalidInput("ungueltiger --write-docs".into()))?;
            }
            "--rep" => {
                cfg.rep = val
                    .parse()
                    .map_err(|_| ContextraError::InvalidInput("ungueltiger --rep".into()))?;
            }
            "--start-seq" => {
                cfg.start_seq = val
                    .parse()
                    .map_err(|_| ContextraError::InvalidInput("ungueltiger --start-seq".into()))?;
            }
            other => {
                return Err(ContextraError::InvalidInput(
                    format!("unbekanntes Flag: {other}").into(),
                ));
            }
        }
    }
    Ok(cfg)
}

fn require_backend(cfg: &CliArgs) -> Result<BackendKind, ContextraError> {
    cfg.backend
        .ok_or_else(|| ContextraError::InvalidInput("--backend fehlt".into()))
}

fn require_dir(cfg: &CliArgs) -> Result<&Path, ContextraError> {
    cfg.dir
        .as_deref()
        .ok_or_else(|| ContextraError::InvalidInput("--dir fehlt".into()))
}

fn measure_backend(kind: BackendKind, cfg: &CliArgs) -> BackendResults {
    eprintln!(
        "[storebench] Starte Messreihe fuer Backend `{}` ...",
        kind.as_str()
    );

    let mut cgroup_build = None;
    let (rss_10k_mib, hwm_10k_mib) = if cfg.count >= 10_000 {
        match measure_rss_scale(
            kind,
            10_000,
            cfg.seed,
            cfg.dim,
            cfg.repeats,
            cfg.settle_secs,
        ) {
            Ok((r, h, c)) => {
                cgroup_build = Some(c);
                (Measured::Ok { data: r }, Measured::Ok { data: h })
            }
            Err(e) => (Measured::failed(&e), Measured::failed(&e)),
        }
    } else {
        let r = Measured::from_reason(format!("Korpus hat nur {} Eintraege (< 10000)", cfg.count));
        (r.clone(), r)
    };

    let (rss_50k_mib, hwm_50k_mib) = if cfg.count >= 50_000 {
        match measure_rss_scale(
            kind,
            50_000,
            cfg.seed,
            cfg.dim,
            cfg.repeats,
            cfg.settle_secs,
        ) {
            Ok((r, h, c)) => {
                cgroup_build = Some(c);
                (Measured::Ok { data: r }, Measured::Ok { data: h })
            }
            Err(e) => (Measured::failed(&e), Measured::failed(&e)),
        }
    } else {
        let r = Measured::from_reason(format!("Korpus hat nur {} Eintraege (< 50000)", cfg.count));
        (r.clone(), r)
    };

    if cfg.count < 10_000 {
        cgroup_build = Some(
            match measure_rss_scale(
                kind,
                cfg.count,
                cfg.seed,
                cfg.dim,
                cfg.repeats,
                cfg.settle_secs,
            ) {
                Ok((_, _, c)) => c,
                Err(e) => Measured::failed(&e),
            },
        );
    }

    let hwm_50k_median = match &hwm_50k_mib {
        Measured::Ok { data } => Some(data.median),
        Measured::NichtGemessen { .. } => None,
    };
    let mem_gate_100k = if cfg.count >= 100_000 {
        check_100k_memory_gate(read_mem_available_mib(), hwm_50k_median)
    } else {
        Ok(())
    };

    let (rss_100k_mib, hwm_100k_mib) = if cfg.count < 100_000 {
        let r = Measured::from_reason(format!("Korpus hat nur {} Eintraege (< 100000)", cfg.count));
        (r.clone(), r)
    } else {
        match &mem_gate_100k {
            Err(reason) => (
                Measured::from_reason(reason.clone()),
                Measured::from_reason(reason.clone()),
            ),
            Ok(()) => match measure_rss_scale(
                kind,
                cfg.count,
                cfg.seed,
                cfg.dim,
                cfg.repeats,
                cfg.settle_secs,
            ) {
                Ok((r, h, c)) => {
                    cgroup_build = Some(c);
                    (Measured::Ok { data: r }, Measured::Ok { data: h })
                }
                Err(e) => (Measured::failed(&e), Measured::failed(&e)),
            },
        }
    };

    // Einmaliger Aufbau der DB für Kaltstart und Suche, gefolgt von Fail-fast-Konsistenzprüfung
    let prep_tmp = bench_tempdir();
    let mut cgroup_search = None;
    let (
        build_stats,
        cold_start_total_ms,
        cold_start_open_ms,
        search_1t_p50_ms,
        search_1t_p95_ms,
        search_1t_p99_ms,
        search_8t_p50_ms,
        search_8t_p95_ms,
        search_8t_p99_ms,
        recall_at_10,
        mrr,
        search_under_load,
    ) = match &mem_gate_100k {
        Err(reason) => {
            let r = Measured::from_reason(reason.clone());
            (
                None,
                r.clone(),
                r.clone(),
                r.clone(),
                r.clone(),
                r.clone(),
                r.clone(),
                r.clone(),
                r.clone(),
                r.clone(),
                r.clone(),
                Some(Measured::from_reason(reason.clone())),
            )
        }
        Ok(()) => match prep_tmp {
            Ok(dir) => match run_prepare_db(kind, dir.path(), cfg.count, cfg.seed, cfg.dim) {
                Ok(bstats) => match check_db_consistency(kind, dir.path(), cfg.dim) {
                    Ok(()) => {
                        let (cst, cso) = match measure_coldstart(
                            kind,
                            dir.path(),
                            cfg.dim,
                            cfg.repeats,
                            cfg.cold_cache,
                        ) {
                            Ok((t, o)) => (Measured::Ok { data: t }, Measured::Ok { data: o }),
                            Err(e) => (Measured::failed(&e), Measured::failed(&e)),
                        };
                        let load_res = match measure_search_under_load(
                            kind,
                            dir.path(),
                            cfg.dim,
                            cfg.seed,
                            cfg.count,
                            LOAD_QUERIES,
                        ) {
                            Ok(s) => Some(Measured::Ok { data: s }),
                            Err(e) => Some(Measured::failed(&e)),
                        };
                        match measure_search(
                            kind,
                            dir.path(),
                            cfg.dim,
                            cfg.seed,
                            cfg.count,
                            cfg.repeats,
                        ) {
                            Ok(sb) => {
                                cgroup_search = Some(sb.cgroup);
                                (
                                    Some(bstats),
                                    cst,
                                    cso,
                                    Measured::Ok { data: sb.p50_1t },
                                    Measured::Ok { data: sb.p95_1t },
                                    Measured::Ok { data: sb.p99_1t },
                                    Measured::Ok { data: sb.p50_8t },
                                    Measured::Ok { data: sb.p95_8t },
                                    Measured::Ok { data: sb.p99_8t },
                                    Measured::Ok {
                                        data: sb.recall_at_10,
                                    },
                                    Measured::Ok { data: sb.mrr },
                                    load_res,
                                )
                            }
                            Err(e) => {
                                let r = Measured::failed(&e);
                                (
                                    Some(bstats),
                                    cst,
                                    cso,
                                    r.clone(),
                                    r.clone(),
                                    r.clone(),
                                    r.clone(),
                                    r.clone(),
                                    r.clone(),
                                    r.clone(),
                                    r,
                                    load_res,
                                )
                            }
                        }
                    }
                    Err(e) => {
                        let r = Measured::failed(&e);
                        (
                            Some(bstats),
                            r.clone(),
                            r.clone(),
                            r.clone(),
                            r.clone(),
                            r.clone(),
                            r.clone(),
                            r.clone(),
                            r.clone(),
                            r.clone(),
                            r,
                            Some(Measured::failed(&e)),
                        )
                    }
                },
                Err(e) => {
                    let reason = format!("Aufbau inkonsistent: {e}");
                    let evidence_dir = preserve_evidence_dir("prepare", dir.path(), &reason);
                    let r = Measured::NichtGemessen {
                        reason: reason.clone(),
                        evidence_dir: evidence_dir.clone(),
                    };
                    (
                        None,
                        r.clone(),
                        r.clone(),
                        r.clone(),
                        r.clone(),
                        r.clone(),
                        r.clone(),
                        r.clone(),
                        r.clone(),
                        r.clone(),
                        r,
                        Some(Measured::NichtGemessen {
                            reason,
                            evidence_dir,
                        }),
                    )
                }
            },
            Err(e) => {
                let r = Measured::from_reason(e.to_string());
                (
                    None,
                    r.clone(),
                    r.clone(),
                    r.clone(),
                    r.clone(),
                    r.clone(),
                    r.clone(),
                    r.clone(),
                    r.clone(),
                    r.clone(),
                    r,
                    Some(Measured::from_reason(e.to_string())),
                )
            }
        },
    };

    let write_docs_per_sec =
        match measure_write_throughput(kind, cfg.dim, cfg.seed, cfg.write_docs, cfg.repeats) {
            Ok(w) => Measured::Ok { data: w },
            Err(e) => Measured::failed(&e),
        };

    let (erasure_hits, erasure_files_scanned) =
        match measure_erasure(kind, cfg.dim, cfg.seed, cfg.repeats) {
            Ok((h, f)) => (Measured::Ok { data: h }, Measured::Ok { data: f }),
            Err(e) => (Measured::failed(&e), Measured::failed(&e)),
        };

    let crash = match measure_crash(
        kind,
        cfg.dim,
        cfg.seed,
        cfg.crash_cycles,
        cfg.crash_min_acks,
        cfg.crash_acks,
    ) {
        Ok(c) => Measured::Ok { data: c },
        Err(e) => Measured::failed(&e),
    };

    let (loc_rust, test_runtime_note) = match kind {
        BackendKind::Contextra => (
            count_rust_lines(Path::new("crates/contextra-store/src")),
            "262+ Unit-Tests (Eigenbau LSM/WAL/MVCC)".to_string(),
        ),
        BackendKind::Sqlite => (
            count_rust_lines(Path::new("tools/storebench/src/backend/sqlite_backend.rs")),
            "rusqlite bundled (C-Kern extern, Adapter lokal)".to_string(),
        ),
    };

    BackendResults {
        backend: kind.as_str().to_string(),
        rss_10k_mib,
        hwm_10k_mib,
        rss_50k_mib,
        hwm_50k_mib,
        rss_100k_mib,
        hwm_100k_mib,
        cold_start_total_ms,
        cold_start_open_ms,
        search_1t_p50_ms,
        search_1t_p95_ms,
        search_1t_p99_ms,
        search_8t_p50_ms,
        search_8t_p95_ms,
        search_8t_p99_ms,
        recall_at_10,
        mrr,
        write_docs_per_sec,
        build_stats,
        search_under_load,
        erasure_hits,
        erasure_files_scanned,
        crash,
        cgroup_build,
        cgroup_search,
        loc_rust,
        test_runtime_note,
    }
}

fn run(cfg: CliArgs) -> Result<(), ContextraError> {
    match cfg.cmd.as_str() {
        "worker-rss" => {
            let s = worker_rss(
                require_backend(&cfg)?,
                require_dir(&cfg)?,
                cfg.count,
                cfg.seed,
                cfg.dim,
                cfg.settle_secs,
            )?;
            println!(
                "{}",
                serde_json::to_string(&s)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?
            );
        }
        "worker-quiesce" => {
            worker_quiesce(require_backend(&cfg)?, require_dir(&cfg)?, cfg.dim)?;
            println!("true");
        }
        "worker-check" => {
            let info =
                worker_consistency_check(require_backend(&cfg)?, require_dir(&cfg)?, cfg.dim)?;
            println!(
                "{}",
                serde_json::to_string(&info)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?
            );
        }
        "worker-coldstart" => {
            let s = worker_coldstart(
                require_backend(&cfg)?,
                require_dir(&cfg)?,
                cfg.dim,
                cfg.cold_cache,
            )?;
            println!(
                "{}",
                serde_json::to_string(&s)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?
            );
        }
        "worker-search" => {
            let s = worker_search(
                require_backend(&cfg)?,
                require_dir(&cfg)?,
                cfg.dim,
                cfg.seed,
                cfg.count,
            )?;
            println!(
                "{}",
                serde_json::to_string(&s)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?
            );
        }
        "worker-search-load" => {
            let s = worker_search_under_load(
                require_backend(&cfg)?,
                require_dir(&cfg)?,
                cfg.dim,
                cfg.seed,
                cfg.count,
                cfg.write_docs,
            )?;
            println!(
                "{}",
                serde_json::to_string(&s)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?
            );
        }
        "worker-write" => {
            let s = worker_write(
                require_backend(&cfg)?,
                require_dir(&cfg)?,
                cfg.dim,
                cfg.seed,
                cfg.count,
            )?;
            println!(
                "{}",
                serde_json::to_string(&s)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?
            );
        }
        "worker-erasure" => {
            let s = worker_erasure(
                require_backend(&cfg)?,
                require_dir(&cfg)?,
                cfg.dim,
                cfg.seed,
                cfg.rep,
            )?;
            println!(
                "{}",
                serde_json::to_string(&s)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?
            );
        }
        "worker-crash-writer" => {
            worker_crash_writer(
                require_backend(&cfg)?,
                require_dir(&cfg)?,
                cfg.dim,
                cfg.seed,
                cfg.start_seq,
            )?;
        }
        "validate-recall" => {
            let m = run_recall_validation(cfg.seed)?;
            println!(
                "{}",
                serde_json::to_string_pretty(&m)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?
            );
        }
        "all" => {
            // Sonst gälten nach einem Abbruch die Berichte des Vorlaufs.
            for stale in [&cfg.out, &cfg.entscheidung] {
                match std::fs::remove_file(stale) {
                    Ok(()) => {}
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => return Err(e.into()),
                }
            }
            let env = EnvironmentInfo::collect(Path::new("."));
            let hygiene_before = HygieneSnapshot::capture(&env.filesystem);
            let validation = run_recall_validation(cfg.seed)?;
            let repeat_seeds: Vec<u64> = (0..cfg.repeats)
                .map(|r| cfg.seed.wrapping_add(r as u64))
                .collect();
            let mut stages = Vec::new();
            if cfg.stages {
                for &stage_count in &[10_000usize, 25_000, 50_000, 100_000] {
                    if stage_count > cfg.count {
                        break;
                    }
                    let stage_cfg = CliArgs {
                        cmd: cfg.cmd.clone(),
                        seed: cfg.seed,
                        out: cfg.out.clone(),
                        entscheidung: cfg.entscheidung.clone(),
                        backend: cfg.backend,
                        dir: cfg.dir.clone(),
                        count: stage_count,
                        dim: cfg.dim,
                        repeats: cfg.repeats,
                        settle_secs: cfg.settle_secs,
                        crash_cycles: cfg.crash_cycles,
                        crash_acks: cfg.crash_acks,
                        crash_min_acks: cfg.crash_min_acks,
                        write_docs: cfg.write_docs,
                        rep: cfg.rep,
                        start_seq: cfg.start_seq,
                        stages: false,
                        cold_cache: cfg.cold_cache,
                    };
                    let ctx_s = measure_backend(BackendKind::Contextra, &stage_cfg);
                    let sql_s = measure_backend(BackendKind::Sqlite, &stage_cfg);
                    stages.push(StageReport {
                        count: stage_count,
                        contextra: ctx_s,
                        sqlite: sql_s,
                    });
                }
            }
            let (contextra_res, sqlite_res) = if let Some(last) = stages.last() {
                (last.contextra.clone(), last.sqlite.clone())
            } else {
                (
                    measure_backend(BackendKind::Contextra, &cfg),
                    measure_backend(BackendKind::Sqlite, &cfg),
                )
            };
            let hygiene_after = HygieneSnapshot::capture(&env.filesystem);
            let mut hygiene = HygieneReport::evaluate(&hygiene_before, &hygiene_after);
            hygiene.reject(environment_reasons());
            if !cfg.cold_cache {
                hygiene.reject(["Kaltstart ohne geleerten Seitencache (--warm-cache)".to_string()]);
            }
            if env.filesystem == "unbekannt" {
                hygiene.reject(["Dateisystem unbekannt".to_string()]);
            }
            let rule_eval = evaluate_rule(&contextra_res, &sqlite_res, cfg.repeats, hygiene.valid);
            // Mit `--stages` endet der Lauf an der größten Stufe unter `--count`.
            let corpus_chunks = stages.last().map_or(cfg.count, |s| s.count);
            let red: Vec<String> = stages
                .iter()
                .flat_map(|s| red_findings(&s.contextra))
                .chain(red_findings(&contextra_res))
                .collect();
            let report = FullReport {
                environment: env,
                seed: cfg.seed,
                corpus_chunks,
                vector_dim: cfg.dim,
                gold_set_size: GOLD_SET_SIZE,
                repeats: cfg.repeats,
                cold_cache: cfg.cold_cache,
                repeat_seeds,
                hygiene,
                brute_force_validation_10k: validation,
                contextra: contextra_res,
                sqlite: sqlite_res,
                rule_evaluation: rule_eval,
                stages,
            };
            if let Some(parent) = cfg.out.parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)?;
                }
            }
            let json = serde_json::to_string_pretty(&report)
                .map_err(|e| ContextraError::Internal(e.to_string().into()))?;
            std::fs::write(&cfg.out, json)?;
            write_entscheidung_md(&cfg.entscheidung, &report)?;
            eprintln!(
                "[storebench] Fertig: {} | Empfehlung: {}",
                cfg.out.display(),
                report.rule_evaluation.recommendation
            );
            if !red.is_empty() {
                return Err(ContextraError::Internal(
                    format!("rote Befunde (Bericht geschrieben): {}", red.join("; ")).into(),
                ));
            }
        }
        _ => {
            println!("Verwendung: storebench all --seed 42 --out results.json");
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = if args.first().is_some_and(|c| c.starts_with("canary-")) {
        storebench::canary::main(&args)
    } else {
        parse_args().and_then(run)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("storebench Fehler: {e}");
            ExitCode::FAILURE
        }
    }
}
