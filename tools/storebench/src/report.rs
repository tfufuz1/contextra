//! Auswertung, `results.json` und mechanische Anwendung der Entscheidungsregel in `ENTSCHEIDUNG.md`.
#![allow(clippy::disallowed_methods)]

use std::path::Path;
use std::process::Command;

use contextra_types::ContextraError;
use serde::{Deserialize, Serialize};

use crate::corpus::QualityMetrics;
use crate::measure::{BackendResults, CgroupStats, HygieneReport, Measured, SummaryStats};

/// Systeminformationen für `results.json` und `ENTSCHEIDUNG.md`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvironmentInfo {
    pub kernel: String,
    pub cpu_model: String,
    pub cpu_cores: usize,
    pub ram_total_mib: u64,
    pub filesystem: String,
    pub rust_version: String,
}

impl EnvironmentInfo {
    pub fn collect(work_dir: &Path) -> Self {
        let kernel = Command::new("uname")
            .arg("-srvm")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "unbekannt".to_string());

        let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
        let cpu_model = cpuinfo
            .lines()
            .find_map(|l| l.strip_prefix("model name"))
            .and_then(|l| l.split_once(':'))
            .map(|(_, v)| v.trim().to_string())
            .unwrap_or_else(|| "unbekannt".to_string());
        let cpu_cores = cpuinfo
            .lines()
            .filter(|l| l.starts_with("processor"))
            .count()
            .max(1);

        let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let ram_kib = meminfo
            .lines()
            .find_map(|l| l.strip_prefix("MemTotal:"))
            .and_then(|r| r.split_whitespace().next())
            .and_then(|n| n.parse::<u64>().ok())
            .unwrap_or(0);

        let filesystem = Command::new("df")
            .args(["-T", &work_dir.display().to_string()])
            .output()
            .ok()
            .and_then(|o| {
                let s = String::from_utf8_lossy(&o.stdout);
                s.lines()
                    .nth(1)
                    .and_then(|line| line.split_whitespace().nth(1))
                    .map(str::to_string)
            })
            .unwrap_or_else(|| "unbekannt".to_string());

        let rust_version = Command::new("rustc")
            .arg("--version")
            .output()
            .ok()
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "unbekannt".to_string());

        Self {
            kernel,
            cpu_model,
            cpu_cores,
            ram_total_mib: ram_kib / 1024,
            filesystem,
            rust_version,
        }
    }
}

/// Mindestanzahl an Wiederholungen für eine gültige Regelauswertung (WP-D / D-207 §5.2).
pub const MIN_DECISIVE_REPEATS: usize = 5;
/// Mindestanzahl an Absturzzyklen, ab der „kein Verlust“ eine Entscheidung tragen darf.
pub const MIN_DECISIVE_CRASH_CYCLES: usize = 1000;

/// Rote Befunde eines Backends: Löschreste, Verlust nach Abbruch oder eine der beiden
/// Prüfungen ohne Ergebnis. Unabhängig davon, ob der Lauf entscheidungsfähig ist.
pub fn red_findings(r: &BackendResults) -> Vec<String> {
    let mut out = Vec::new();
    match &r.erasure_hits {
        Measured::Ok { data } if data.max > 0.0 => out.push(format!(
            "{}: bis zu {:.0} Byte-Treffer nach der Loeschung",
            r.backend, data.max
        )),
        Measured::Ok { .. } => {}
        Measured::NichtGemessen { reason, .. } => out.push(format!(
            "{}: Loeschnachweis ohne Ergebnis ({reason})",
            r.backend
        )),
    }
    match &r.crash {
        Measured::Ok { data }
            if data.lost_acked_writes + data.partial_states + data.open_failures > 0 =>
        {
            out.push(format!(
                "{}: Absturztest lost={} partial={} open_failures={}",
                r.backend, data.lost_acked_writes, data.partial_states, data.open_failures
            ));
        }
        Measured::Ok { .. } => {}
        Measured::NichtGemessen { reason, .. } => out.push(format!(
            "{}: Absturztest ohne Ergebnis ({reason})",
            r.backend
        )),
    }
    out
}

/// Mechanische Auswertung der vorab festgeschriebenen Entscheidungsregel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleEvaluation {
    #[serde(default)]
    pub decisive: bool,
    pub no_crash_loss: bool,
    pub criterion_a_rss: bool,
    pub criterion_b_coldstart: bool,
    pub criterion_c_erasure: bool,
    pub criterion_d_recall: bool,
    pub criteria_won: usize,
    pub recommendation: String,
    pub details: Vec<String>,
}

fn median_of(m: &Measured<SummaryStats>) -> Option<f64> {
    match m {
        Measured::Ok { data } => Some(data.median),
        Measured::NichtGemessen { .. } => None,
    }
}

fn max_of(m: &Measured<SummaryStats>) -> Option<f64> {
    match m {
        Measured::Ok { data } => Some(data.max),
        Measured::NichtGemessen { .. } => None,
    }
}

/// Wendet die Entscheidungsregel mechanisch auf die Messergebnisse an.
/// Erst ab [`MIN_DECISIVE_REPEATS`] Wiederholungen und gültiger Messhygiene ist der Bericht
/// entscheidungsfähig (`WP-D`, `B-1071`, `B-1104`).
pub fn evaluate_rule(
    ctx: &BackendResults,
    sql: &BackendResults,
    repeats: usize,
    hygiene_valid: bool,
) -> RuleEvaluation {
    let mut details = Vec::new();
    let measurable = repeats >= MIN_DECISIVE_REPEATS && hygiene_valid;
    if !hygiene_valid {
        details.push(
            "INVALID: Messhygiene verletzt (Swap, tmpfs, Temperatur oder Governor-Wechsel)."
                .to_string(),
        );
    } else if repeats < MIN_DECISIVE_REPEATS {
        details.push(format!(
            "UNGEPRÜFT: nur {repeats} Wiederholung(en) (< {MIN_DECISIVE_REPEATS}); Regel wird nicht angewendet."
        ));
    }

    let no_crash_loss = match &ctx.crash {
        Measured::Ok { data } => {
            let ok =
                data.lost_acked_writes == 0 && data.partial_states == 0 && data.open_failures == 0;
            details.push(format!(
                "Crash-Verlustfreiheit: {} (lost={}, partial={}, open_failures={})",
                if ok { "JA" } else { "NEIN" },
                data.lost_acked_writes,
                data.partial_states,
                data.open_failures
            ));
            ok
        }
        Measured::NichtGemessen { reason, .. } => {
            details.push(format!(
                "Crash-Verlustfreiheit: NEIN (nicht gemessen: {reason})"
            ));
            false
        }
    };

    let criterion_a_rss = match (median_of(&ctx.rss_100k_mib), median_of(&sql.rss_100k_mib)) {
        (Some(c), Some(s)) => {
            let ok = c <= 512.0 && c <= s * 0.70;
            details.push(format!(
                "(a) RSS@100k <= 512 MiB & <= 70% SQLite: {} (contextra={c:.1} MiB, sqlite={s:.1} MiB)",
                if ok { "GEWONNEN" } else { "NICHT GEWONNEN" }
            ));
            ok
        }
        _ => {
            details.push("(a) RSS@100k: NICHT GEWONNEN (nicht gemessen)".to_string());
            false
        }
    };

    for (label, c, s) in [
        ("nach Aufbau", &ctx.cgroup_build, &sql.cgroup_build),
        ("nach Suche", &ctx.cgroup_search, &sql.cgroup_search),
    ] {
        details.push(format!(
            "memory.current {label} inkl. Seitencache (ohne Regelwirkung): contextra={}, sqlite={}",
            fmt_cgroup(c.as_ref()),
            fmt_cgroup(s.as_ref())
        ));
    }

    let criterion_b_coldstart = match (
        median_of(&ctx.cold_start_total_ms),
        median_of(&sql.cold_start_total_ms),
    ) {
        (Some(c), Some(s)) => {
            let ok = c * 2.0 <= s;
            details.push(format!(
                "(b) Kaltstart >= 2x schneller: {} (contextra={c:.2} ms, sqlite={s:.2} ms)",
                if ok { "GEWONNEN" } else { "NICHT GEWONNEN" }
            ));
            ok
        }
        _ => {
            details.push("(b) Kaltstart: NICHT GEWONNEN (nicht gemessen)".to_string());
            false
        }
    };

    // Löschreste zählen im schlechtesten Lauf: Der Median verdeckte 2 von 5 Läufen mit Resten.
    let criterion_c_erasure = match (max_of(&ctx.erasure_hits), max_of(&sql.erasure_hits)) {
        (Some(c), Some(s)) => {
            let ok = c == 0.0 && s > 0.0;
            details.push(format!(
                "(c) Löschnachweis hits==0 vs SQLite>0: {} (contextra={c:.0}, sqlite={s:.0})",
                if ok { "GEWONNEN" } else { "NICHT GEWONNEN" }
            ));
            ok
        }
        _ => {
            details.push("(c) Löschnachweis: NICHT GEWONNEN (nicht gemessen)".to_string());
            false
        }
    };

    let criterion_d_recall = match (
        median_of(&ctx.recall_at_10),
        median_of(&sql.recall_at_10),
        median_of(&ctx.search_1t_p95_ms),
        median_of(&sql.search_1t_p95_ms),
    ) {
        (Some(cr), Some(sr), Some(cp95), Some(sp95)) => {
            let comparable_lat = cp95 <= sp95 * 2.0;
            let ok = cr >= sr + 0.02 && comparable_lat;
            details.push(format!(
                "(d) Recall@10 >= SQLite + 0.02 bei vergleichbarer Latenz (p95 <= 2x): {} (contextra={cr:.4}/{cp95:.2}ms, sqlite={sr:.4}/{sp95:.2}ms)",
                if ok { "GEWONNEN" } else { "NICHT GEWONNEN" }
            ));
            ok
        }
        _ => {
            details.push("(d) Recall@10: NICHT GEWONNEN (nicht gemessen)".to_string());
            false
        }
    };

    let criteria_won = [
        criterion_a_rss,
        criterion_b_coldstart,
        criterion_c_erasure,
        criterion_d_recall,
    ]
    .into_iter()
    .filter(|&x| x)
    .count();

    // Fehlende Messwerte sind weder Gewinn noch Verlust: Könnten sie das Ergebnis kippen,
    // gibt es keine Empfehlung.
    let missing = |a: Option<f64>, b: Option<f64>| usize::from(a.is_none() || b.is_none());
    let unmeasured = missing(median_of(&ctx.rss_100k_mib), median_of(&sql.rss_100k_mib))
        + missing(
            median_of(&ctx.cold_start_total_ms),
            median_of(&sql.cold_start_total_ms),
        )
        + missing(max_of(&ctx.erasure_hits), max_of(&sql.erasure_hits))
        + missing(median_of(&ctx.recall_at_10), median_of(&sql.recall_at_10));
    let crash_missing = matches!(ctx.crash, Measured::NichtGemessen { .. });
    let crash_short =
        matches!(&ctx.crash, Measured::Ok { data } if data.cycles < MIN_DECISIVE_CRASH_CYCLES);
    if crash_short {
        details.push(format!(
            "UNGEPRÜFT: Absturztest mit weniger als {MIN_DECISIVE_CRASH_CYCLES} Zyklen."
        ));
    }
    let open = crash_missing || crash_short || (criteria_won < 2 && criteria_won + unmeasured >= 2);
    let decisive = measurable && !open;

    let recommendation = if !hygiene_valid {
        "INVALID (Messhygiene verletzt)".to_string()
    } else if repeats < MIN_DECISIVE_REPEATS {
        format!("UNGEPRÜFT ({repeats} < {MIN_DECISIVE_REPEATS} Wiederholungen)")
    } else if open {
        "UNGEPRÜFT (entscheidende Messwerte fehlen)".to_string()
    } else if no_crash_loss && criteria_won >= 2 {
        "Eigenbau behalten".to_string()
    } else {
        "Wechsel".to_string()
    };

    RuleEvaluation {
        decisive,
        no_crash_loss,
        criterion_a_rss,
        criterion_b_coldstart,
        criterion_c_erasure,
        criterion_d_recall,
        criteria_won,
        recommendation,
        details,
    }
}

/// Ergebnis einer einzelnen Größe im Stufenlauf (`10k -> 25k -> 50k -> 100k`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StageReport {
    pub count: usize,
    pub contextra: BackendResults,
    pub sqlite: BackendResults,
}

/// Gesamtausgabe für `results.json`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullReport {
    pub environment: EnvironmentInfo,
    pub seed: u64,
    pub corpus_chunks: usize,
    pub vector_dim: usize,
    pub gold_set_size: usize,
    pub repeats: usize,
    #[serde(default)]
    pub cold_cache: bool,
    #[serde(default)]
    pub repeat_seeds: Vec<u64>,
    #[serde(default)]
    pub hygiene: HygieneReport,
    pub brute_force_validation_10k: QualityMetrics,
    pub contextra: BackendResults,
    pub sqlite: BackendResults,
    pub rule_evaluation: RuleEvaluation,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stages: Vec<StageReport>,
}

fn fmt_cgroup(m: Option<&Measured<CgroupStats>>) -> String {
    match m {
        Some(Measured::Ok { data }) => format!(
            "{:.1} MiB (anon {:.1}, file {:.1})",
            data.current_mib.median, data.anon_mib.median, data.file_mib.median
        ),
        Some(Measured::NichtGemessen { reason, .. }) => format!("nicht gemessen ({reason})"),
        None => "nicht gemessen".to_string(),
    }
}

fn fmt_stat(m: &Measured<SummaryStats>, unit: &str, prec: usize) -> String {
    match m {
        Measured::Ok { data } => format!(
            "{:.prec$} {unit} (min {:.prec$}, max {:.prec$})",
            data.median, data.min, data.max
        ),
        Measured::NichtGemessen { reason, .. } => format!("nicht gemessen ({reason})"),
    }
}

/// Schreibt `ENTSCHEIDUNG.md` mit vorab festgeschriebener Regel, Tabelle und Begründung.
pub fn write_entscheidung_md(path: &Path, report: &FullReport) -> Result<(), ContextraError> {
    let mut md = String::new();
    md.push_str("# Entscheidung: `contextra-store` behalten vs. Wechsel zu SQLite\n\n");
    if !report.rule_evaluation.decisive {
        md.push_str(&format!(
            "> **{}:** {} Wiederholung(en) (Minimum {}), Hygiene: {}.\n\n",
            report.rule_evaluation.recommendation,
            report.repeats,
            MIN_DECISIVE_REPEATS,
            if report.hygiene.valid {
                "OK"
            } else {
                "INVALID"
            }
        ));
    }
    md.push_str("## 1. Vorab festgeschriebene Entscheidungsregel\n\n");
    md.push_str("Eigenbau (`contextra-store`) bleibt **NUR**, wenn er mindestens **zwei** der folgenden vier Kriterien deutlich gewinnt **UND** keinen Crash-Verlust (`lost_acked_writes == 0`, `partial_states == 0`, `open_failures == 0`) hat:\n\n");
    md.push_str("- **(a)** `RSS@100k <= 512 MiB` UND `>= 30 %` unter SQLite (`contextra <= 0.70 * sqlite`)\n");
    md.push_str("- **(b)** Kaltstart `>= 2x` schneller (`contextra * 2.0 <= sqlite`)\n");
    md.push_str(
        "- **(c)** Löschnachweis `hits == 0` ohne manuellen Eingriff, während SQLite `> 0` hat\n",
    );
    md.push_str("- **(d)** `Recall@10 >= SQLite + 0.02` bei vergleichbarer Latenz (`p95 <= 2.0 * sqlite_p95`)\n\n");
    md.push_str("Sonst: Empfehlung **Wechsel** mit Migrationsskizze.\n\n");

    md.push_str("## 2. Messumgebung\n\n");
    md.push_str(&format!(
        "- **CPU**: {} ({} logische Kerne)\n",
        report.environment.cpu_model, report.environment.cpu_cores
    ));
    md.push_str(&format!(
        "- **RAM**: {} MiB\n",
        report.environment.ram_total_mib
    ));
    md.push_str(&format!("- **Kernel**: {}\n", report.environment.kernel));
    md.push_str(&format!(
        "- **Dateisystem**: {}\n",
        report.environment.filesystem
    ));
    md.push_str(&format!(
        "- **Rust**: {}\n",
        report.environment.rust_version
    ));
    md.push_str(&format!(
        "- **Korpus**: Seed `{}`, {} Abschnitte (~1,3 KB), Vektordimension `{}`, Gold-Set `{}` Paraphrasen, {} Wiederholungen je Messung, `--cold-cache`: `{}`\n",
        report.seed, report.corpus_chunks, report.vector_dim, report.gold_set_size, report.repeats, report.cold_cache
    ));
    if !report.repeat_seeds.is_empty() {
        md.push_str(&format!(
            "- **Wiederholungs-Seeds**: `{:?}`\n",
            report.repeat_seeds
        ));
    }
    md.push_str(&format!(
        "- **Messhygiene**: `{}` (Swap in `+{}` / out `+{}`)\n\n",
        if report.hygiene.valid {
            "OK"
        } else {
            "INVALID"
        },
        report.hygiene.swap_in_delta,
        report.hygiene.swap_out_delta
    ));

    md.push_str("## 3. Gegenkontrolle (Brute-Force-BM25 auf 10.000 Abschnitten)\n\n");
    md.push_str(&format!(
        "- **Recall@10**: `{:.4}` | **MRR**: `{:.4}` ({} Anfragen)\n\n",
        report.brute_force_validation_10k.recall_at_10,
        report.brute_force_validation_10k.mrr,
        report.brute_force_validation_10k.queries
    ));

    md.push_str("## 4. Messergebnisse (Median, min/max)\n\n");
    md.push_str("| Kennzahl | Backend A: `contextra` | Backend B: `sqlite` |\n");
    md.push_str("| --- | --- | --- |\n");
    let c = &report.contextra;
    let s = &report.sqlite;
    let cold_total_lbl = format!("Kaltstart gesamt @ {}", report.corpus_chunks);
    let cold_open_lbl = format!("Kaltstart open @ {}", report.corpus_chunks);
    let rows = [
        (
            "RSS @ 10k (nach Pause)",
            fmt_stat(&c.rss_10k_mib, "MiB", 1),
            fmt_stat(&s.rss_10k_mib, "MiB", 1),
        ),
        (
            "HWM @ 10k (Spitze)",
            fmt_stat(&c.hwm_10k_mib, "MiB", 1),
            fmt_stat(&s.hwm_10k_mib, "MiB", 1),
        ),
        (
            "RSS @ 50k (nach Pause)",
            fmt_stat(&c.rss_50k_mib, "MiB", 1),
            fmt_stat(&s.rss_50k_mib, "MiB", 1),
        ),
        (
            "HWM @ 50k (Spitze)",
            fmt_stat(&c.hwm_50k_mib, "MiB", 1),
            fmt_stat(&s.hwm_50k_mib, "MiB", 1),
        ),
        (
            "RSS @ 100k (nach Pause)",
            fmt_stat(&c.rss_100k_mib, "MiB", 1),
            fmt_stat(&s.rss_100k_mib, "MiB", 1),
        ),
        (
            "HWM @ 100k (Spitze)",
            fmt_stat(&c.hwm_100k_mib, "MiB", 1),
            fmt_stat(&s.hwm_100k_mib, "MiB", 1),
        ),
        (
            cold_total_lbl.as_str(),
            fmt_stat(&c.cold_start_total_ms, "ms", 2),
            fmt_stat(&s.cold_start_total_ms, "ms", 2),
        ),
        (
            cold_open_lbl.as_str(),
            fmt_stat(&c.cold_start_open_ms, "ms", 2),
            fmt_stat(&s.cold_start_open_ms, "ms", 2),
        ),
        (
            "Suche 1T p50 / p95 / p99",
            format!(
                "{} / {} / {}",
                fmt_stat(&c.search_1t_p50_ms, "ms", 2),
                fmt_stat(&c.search_1t_p95_ms, "ms", 2),
                fmt_stat(&c.search_1t_p99_ms, "ms", 2)
            ),
            format!(
                "{} / {} / {}",
                fmt_stat(&s.search_1t_p50_ms, "ms", 2),
                fmt_stat(&s.search_1t_p95_ms, "ms", 2),
                fmt_stat(&s.search_1t_p99_ms, "ms", 2)
            ),
        ),
        (
            "Suche 8T p50 / p95 / p99",
            format!(
                "{} / {} / {}",
                fmt_stat(&c.search_8t_p50_ms, "ms", 2),
                fmt_stat(&c.search_8t_p95_ms, "ms", 2),
                fmt_stat(&c.search_8t_p99_ms, "ms", 2)
            ),
            format!(
                "{} / {} / {}",
                fmt_stat(&s.search_8t_p50_ms, "ms", 2),
                fmt_stat(&s.search_8t_p95_ms, "ms", 2),
                fmt_stat(&s.search_8t_p99_ms, "ms", 2)
            ),
        ),
        (
            "Recall@10 (Gold-Set)",
            fmt_stat(&c.recall_at_10, "", 4),
            fmt_stat(&s.recall_at_10, "", 4),
        ),
        (
            "MRR (Gold-Set)",
            fmt_stat(&c.mrr, "", 4),
            fmt_stat(&s.mrr, "", 4),
        ),
        (
            "Schreibdurchsatz (durabel)",
            fmt_stat(&c.write_docs_per_sec, "Docs/s", 1),
            fmt_stat(&s.write_docs_per_sec, "Docs/s", 1),
        ),
        (
            "Löschnachweis Byte-Treffer",
            fmt_stat(&c.erasure_hits, "Treffer", 0),
            fmt_stat(&s.erasure_hits, "Treffer", 0),
        ),
        (
            "Wartungslast (Rust-Zeilen)",
            format!("{} Zeilen ({})", c.loc_rust, c.test_runtime_note),
            format!("{} Zeilen ({})", s.loc_rust, s.test_runtime_note),
        ),
    ];
    for (k, vc, vs) in rows {
        md.push_str(&format!("| {k} | {vc} | {vs} |\n"));
    }

    let fmt_crash = |m: &Measured<crate::measure::CrashResult>| match m {
        Measured::Ok { data } => format!(
            "{} Zyklen, {} quittierte Writes, {} verloren, {} Teilzustände, {} Open-Fehler",
            data.cycles,
            data.total_acked_writes,
            data.lost_acked_writes,
            data.partial_states,
            data.open_failures
        ),
        Measured::NichtGemessen { reason, .. } => format!("nicht gemessen ({reason})"),
    };
    md.push_str(&format!(
        "| Crash-Test (SIGKILL) | {} | {} |\n\n",
        fmt_crash(&c.crash),
        fmt_crash(&s.crash)
    ));

    md.push_str("## 5. Mechanische Regelanwendung & Ergebnis\n\n");
    for d in &report.rule_evaluation.details {
        md.push_str(&format!("- {d}\n"));
    }
    md.push_str(&format!(
        "\n**Gewonnene Kriterien:** {} / 4 | **Crash-Verlustfreiheit:** {}\n\n",
        report.rule_evaluation.criteria_won,
        if report.rule_evaluation.no_crash_loss {
            "JA"
        } else {
            "NEIN"
        }
    ));
    md.push_str(&format!(
        "### Regelergebnis: **{}**\n\n",
        report.rule_evaluation.recommendation
    ));

    if report.rule_evaluation.decisive && report.rule_evaluation.recommendation == "Wechsel" {
        md.push_str("## 6. Migrationsskizze (keine Umsetzung)\n\n");
        md.push_str("1. **Port-Implementierung (`crates/contextra-ports`)**: Neue Implementierung der Storage-/Text-Ports auf Basis von `rusqlite` (WAL, `synchronous=FULL`, FTS5 über `contextra-text`-Terme, Vektor-BLOBs + optional HNSW-In-Memory-Index oder `sqlite-vec`).\n");
        md.push_str("2. **Engine-Anbindung (`crates/contextra-engine`)**: `Engine` delegiert Persistenz und Sichtbarkeit an die SQLite-Transaktion statt `MFW5`-WAL/`CSG2`-Segmente; `contextra-text` bleibt als reiner Analyzer unverändert.\n");
        md.push_str("3. **Löschpfad**: `DELETE` + `PRAGMA secure_delete=ON` + `wal_checkpoint(TRUNCATE)` + `VACUUM` (oder `auto_vacuum=FULL` / gezieltes Re-Vacuum) für physische Löschgarantie.\n");
        md.push_str("4. **Datenmigration**: Einmaliges Export/Import-Werkzeug von bestehenden `contextra-store`-Snapshots in das neue SQLite-Schema mit Prüfsummenabgleich.\n\n");
    }

    md.push_str("## 7. Bekannte Verzerrungen und Unsicherheiten\n\n");
    md.push_str("- **Synthetischer Korpus**: Die 100.000 Abschnitte und 320 Paraphrasen sind deterministisch generiert; reale Dokumente haben eine breitere Termverteilung.\n");
    md.push_str("- **Zufällige Vektoren**: Vektoren (Dim 384) dienen als deterministische Speicher- und I/O-Last; Retrieval-Qualität wird fair über Text (denselben `contextra-text`-Analyzer) gemessen.\n");
    md.push_str("- **Vektor-Baseline in SQLite**: Vektoren liegen als BLOB mit Brute-Force-Kosinus (f32, ohne SIMD) vor; `sqlite-vec` wurde wegen fehlender Systempakete/Offline-Build nicht eingebunden.\n");

    std::fs::write(path, md)?;
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::measure::{CrashResult, Measured, SummaryStats};

    fn dummy_stat(v: f64) -> Measured<SummaryStats> {
        Measured::Ok {
            data: SummaryStats {
                samples: vec![v],
                median: v,
                min: v,
                max: v,
            },
        }
    }

    fn dummy_results(
        rss100k: f64,
        cold_ms: f64,
        erasure_hits: f64,
        recall: f64,
        p95: f64,
    ) -> BackendResults {
        BackendResults {
            backend: "test".into(),
            build_stats: None,
            rss_10k_mib: dummy_stat(50.0),
            hwm_10k_mib: dummy_stat(60.0),
            rss_50k_mib: dummy_stat(100.0),
            hwm_50k_mib: dummy_stat(120.0),
            rss_100k_mib: dummy_stat(rss100k),
            hwm_100k_mib: dummy_stat(rss100k + 10.0),
            cold_start_total_ms: dummy_stat(cold_ms),
            cold_start_open_ms: dummy_stat(cold_ms),
            search_1t_p50_ms: dummy_stat(1.0),
            search_1t_p95_ms: dummy_stat(p95),
            search_1t_p99_ms: dummy_stat(p95),
            search_8t_p50_ms: dummy_stat(1.0),
            search_8t_p95_ms: dummy_stat(p95),
            search_8t_p99_ms: dummy_stat(p95),
            recall_at_10: dummy_stat(recall),
            mrr: dummy_stat(recall),
            write_docs_per_sec: dummy_stat(100.0),
            erasure_hits: dummy_stat(erasure_hits),
            erasure_files_scanned: dummy_stat(10.0),
            cgroup_build: None,
            cgroup_search: None,
            crash: Measured::Ok {
                data: CrashResult {
                    cycles: MIN_DECISIVE_CRASH_CYCLES,
                    total_acked_writes: 4000,
                    lost_acked_writes: 0,
                    partial_states: 0,
                    open_failures: 0,
                    min_acked_per_cycle: 5,
                    first_open_failure: None,
                },
            },
            search_under_load: None,
            loc_rust: 100,
            test_runtime_note: String::new(),
        }
    }

    #[test]
    fn wp_d_repeats_and_hygiene_gate() {
        use crate::measure::{HygieneReport, HygieneSnapshot};

        let ctx = dummy_results(200.0, 10.0, 0.0, 0.90, 5.0);
        let sql = dummy_results(400.0, 50.0, 5.0, 0.80, 5.0);

        let eval_low = evaluate_rule(&ctx, &sql, MIN_DECISIVE_REPEATS - 1, true);
        assert!(!eval_low.decisive);
        assert!(eval_low.recommendation.starts_with("UNGEPRÜFT"));

        // Rotlauf (R-12): Hygiene verletzt -> INVALID
        let eval_invalid = evaluate_rule(&ctx, &sql, MIN_DECISIVE_REPEATS, false);
        assert!(!eval_invalid.decisive);
        assert!(eval_invalid.recommendation.starts_with("INVALID"));

        let eval_ok = evaluate_rule(&ctx, &sql, MIN_DECISIVE_REPEATS, true);
        assert!(eval_ok.decisive);
        assert_eq!(eval_ok.recommendation, "Eigenbau behalten");

        // Hygiene-Rotläufe: Swap, tmpfs, Temperatur
        let base = HygieneSnapshot {
            pswpin: 10,
            pswpout: 20,
            governor: Some("performance".into()),
            max_temp_millic: Some(60_000),
            filesystem: "ext4".into(),
        };
        let swap_after = HygieneSnapshot {
            pswpin: 11,
            ..base.clone()
        };
        assert!(!HygieneReport::evaluate(&base, &swap_after).valid);

        let tmpfs_after = HygieneSnapshot {
            filesystem: "tmpfs".into(),
            ..base.clone()
        };
        assert!(!HygieneReport::evaluate(&base, &tmpfs_after).valid);

        let hot_after = HygieneSnapshot {
            max_temp_millic: Some(90_000),
            ..base.clone()
        };
        assert!(!HygieneReport::evaluate(&base, &hot_after).valid);

        assert!(HygieneReport::evaluate(&base, &base).valid);
    }

    #[test]
    fn loeschrest_in_einem_lauf_verliert_und_ist_rot() {
        let mut ctx = dummy_results(200.0, 10.0, 0.0, 0.90, 5.0);
        ctx.erasure_hits = Measured::Ok {
            data: SummaryStats::from_samples(vec![0.0, 0.0, 0.0, 2.0, 2.0]),
        };
        let sql = dummy_results(400.0, 50.0, 5.0, 0.80, 5.0);
        let eval = evaluate_rule(&ctx, &sql, MIN_DECISIVE_REPEATS, true);
        assert!(!eval.criterion_c_erasure);
        assert_eq!(red_findings(&ctx).len(), 1);
        assert!(red_findings(&dummy_results(1.0, 1.0, 0.0, 1.0, 1.0)).is_empty());
        ctx.erasure_hits = Measured::from_reason("blind");
        ctx.crash = Measured::from_reason("Abbruch");
        assert_eq!(red_findings(&ctx).len(), 2);
    }

    #[test]
    fn kurzer_absturztest_entscheidet_nicht() {
        let mut ctx = dummy_results(200.0, 10.0, 0.0, 0.90, 5.0);
        if let Measured::Ok { data } = &mut ctx.crash {
            data.cycles = 1;
        }
        let sql = dummy_results(400.0, 50.0, 5.0, 0.80, 5.0);
        let eval = evaluate_rule(&ctx, &sql, MIN_DECISIVE_REPEATS, true);
        assert!(!eval.decisive);
        assert!(eval.recommendation.starts_with("UNGEPRÜFT"));
    }

    #[test]
    fn nicht_gemessen_ergibt_keine_empfehlung() {
        let leer = Measured::<SummaryStats>::from_reason("Abbruch");
        let sql = dummy_results(400.0, 50.0, 5.0, 0.80, 5.0);
        let mut ctx = dummy_results(200.0, 10.0, 0.0, 0.90, 5.0);
        ctx.rss_100k_mib = leer.clone();
        ctx.cold_start_total_ms = leer.clone();
        ctx.erasure_hits = leer;
        let eval = evaluate_rule(&ctx, &sql, MIN_DECISIVE_REPEATS, true);
        assert!(
            eval.recommendation.starts_with("UNGEPRÜFT"),
            "{}",
            eval.recommendation
        );
        assert!(!eval.decisive);

        let mut ctx = dummy_results(200.0, 10.0, 0.0, 0.90, 5.0);
        ctx.crash = Measured::from_reason("Abbruch");
        let eval = evaluate_rule(&ctx, &sql, MIN_DECISIVE_REPEATS, true);
        assert!(
            eval.recommendation.starts_with("UNGEPRÜFT"),
            "{}",
            eval.recommendation
        );
    }
}
