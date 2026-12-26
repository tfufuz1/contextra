//! Alle 7 Messungen (je Lauf eigener Prozess, 3 Wiederholungen, Median + min/max).
#![allow(
    clippy::disallowed_methods,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use std::collections::BTreeSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use contextra_types::ContextraError;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

use crate::backend::contextra_backend::ContextraBackend;
use crate::backend::sqlite_backend::SqliteBackend;
use crate::backend::{Backend, BackendKind, ChunkInput};
use crate::corpus::{
    brute_force_bm25_reference, generate_chunk, generate_gold_set, QualityMetrics,
    DEFAULT_VECTOR_DIM,
};

/// Momentaufnahme der Messhygiene (`D-207 §5.2`, `B-1071`, `WP-D`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HygieneSnapshot {
    pub pswpin: u64,
    pub pswpout: u64,
    pub governor: Option<String>,
    pub max_temp_millic: Option<i64>,
    pub filesystem: String,
}

impl HygieneSnapshot {
    pub fn capture(filesystem: &str) -> Self {
        let vmstat = std::fs::read_to_string("/proc/vmstat").unwrap_or_default();
        let mut pswpin = 0u64;
        let mut pswpout = 0u64;
        for line in vmstat.lines() {
            let mut parts = line.split_whitespace();
            match (
                parts.next(),
                parts.next().and_then(|v| v.parse::<u64>().ok()),
            ) {
                (Some("pswpin"), Some(v)) => pswpin = v,
                (Some("pswpout"), Some(v)) => pswpout = v,
                _ => {}
            }
        }
        let governor =
            std::fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty());
        let mut max_temp_millic: Option<i64> = None;
        if let Ok(entries) = std::fs::read_dir("/sys/class/thermal") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if !name.starts_with("thermal_zone") {
                    continue;
                }
                if let Ok(raw) = std::fs::read_to_string(entry.path().join("temp")) {
                    if let Ok(t) = raw.trim().parse::<i64>() {
                        max_temp_millic = Some(max_temp_millic.map_or(t, |cur| cur.max(t)));
                    }
                }
            }
        }
        Self {
            pswpin,
            pswpout,
            governor,
            max_temp_millic,
            filesystem: filesystem.to_string(),
        }
    }
}

/// Auswertung der Messhygiene (`valid == false` → `INVALID`, `D-207 §5.2`, `WP-D`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HygieneReport {
    pub valid: bool,
    pub swap_in_delta: u64,
    pub swap_out_delta: u64,
    pub governor_before: Option<String>,
    pub governor_after: Option<String>,
    pub max_temp_millic: Option<i64>,
    pub filesystem: String,
    pub invalid_reasons: Vec<String>,
}

const MAX_THERMAL_MILLIC: i64 = 85_000;

/// `true`, wenn `cpu.max` (cgroup v2) eine Quote setzt.
fn cpu_max_limited(cpu_max: &str) -> bool {
    cpu_max
        .split_whitespace()
        .next()
        .is_some_and(|q| q != "max")
}

/// Nice-Wert aus `/proc/<pid>/stat`: 19. Feld, gezählt ab dem Ende des Prozessnamens.
fn parse_nice(stat: &str) -> Option<i64> {
    let (_, rest) = stat.rsplit_once(')')?;
    let Ok(nice) = rest.split_whitespace().nth(16)?.parse() else {
        return None;
    };
    Some(nice)
}

/// Umstände, unter denen Zeit- und Speicherwerte nicht belastbar sind: CPU-Quote auf einer
/// cgroup bis zur Wurzel, `nice` > 0 (beides setzt `tools/cc/iso.sh`) oder unlesbare
/// Swap-Zähler. Was nicht prüfbar ist, gilt als Grund, nicht als Entwarnung.
pub fn environment_reasons() -> Vec<String> {
    let mut reasons = Vec::new();
    match std::fs::read_to_string("/proc/vmstat") {
        Ok(v) if v.contains("pswpin ") && v.contains("pswpout ") => {}
        Ok(_) => reasons.push("/proc/vmstat ohne pswpin/pswpout".to_string()),
        Err(e) => reasons.push(format!("/proc/vmstat: {e}")),
    }
    match std::fs::read_to_string("/proc/self/stat").map(|s| parse_nice(&s)) {
        Ok(Some(n)) if n <= 0 => {}
        Ok(Some(n)) => reasons.push(format!("gedrosselt: nice={n}")),
        Ok(None) => reasons.push("/proc/self/stat ohne Nice-Wert".to_string()),
        Err(e) => reasons.push(format!("/proc/self/stat: {e}")),
    }
    let cgroup = match std::fs::read_to_string("/proc/self/cgroup") {
        Ok(c) => c,
        Err(e) => {
            reasons.push(format!("/proc/self/cgroup: {e}"));
            return reasons;
        }
    };
    let root = Path::new("/sys/fs/cgroup");
    let Some(rel) = cgroup.lines().find_map(|l| l.strip_prefix("0::")) else {
        reasons.push("cgroup v2 fehlt: CPU-Quote nicht pruefbar".to_string());
        return reasons;
    };
    let own = root.join(rel.trim_start_matches('/'));
    for dir in own.ancestors().take_while(|d| d.starts_with(root)) {
        match std::fs::read_to_string(dir.join("cpu.max")) {
            Ok(v) if cpu_max_limited(&v) => reasons.push(format!(
                "gedrosselt: cpu.max `{}` in {}",
                v.trim(),
                dir.display()
            )),
            Ok(_) => {}
            // Ohne CPU-Controller gibt es die Datei nicht, dann auch keine Quote.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => reasons.push(format!("{}/cpu.max: {e}", dir.display())),
        }
    }
    reasons
}

impl HygieneReport {
    /// Fügt weitere Ungültigkeitsgründe hinzu.
    pub fn reject(&mut self, reasons: impl IntoIterator<Item = String>) {
        self.invalid_reasons.extend(reasons);
        self.valid = self.invalid_reasons.is_empty();
    }

    pub fn evaluate(before: &HygieneSnapshot, after: &HygieneSnapshot) -> Self {
        let swap_in_delta = after.pswpin.saturating_sub(before.pswpin);
        let swap_out_delta = after.pswpout.saturating_sub(before.pswpout);
        let max_temp_millic = match (before.max_temp_millic, after.max_temp_millic) {
            (Some(a), Some(b)) => Some(a.max(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        };
        let mut invalid_reasons = Vec::new();
        if swap_in_delta > 0 || swap_out_delta > 0 {
            invalid_reasons.push(format!(
                "Swap-Aktivität während Messung (pswpin+{swap_in_delta}, pswpout+{swap_out_delta})"
            ));
        }
        if after.filesystem == "tmpfs" || before.filesystem == "tmpfs" {
            invalid_reasons.push("Dateisystem ist tmpfs (echtes fsync erforderlich)".to_string());
        }
        if let Some(temp) = max_temp_millic {
            if temp > MAX_THERMAL_MILLIC {
                invalid_reasons.push(format!(
                    "Temperatur überschritten ({} m°C > {MAX_THERMAL_MILLIC} m°C)",
                    temp
                ));
            }
        }
        if before.governor != after.governor {
            invalid_reasons.push(format!(
                "CPU-Governor wechselte ({:?} -> {:?})",
                before.governor, after.governor
            ));
        }
        Self {
            valid: invalid_reasons.is_empty(),
            swap_in_delta,
            swap_out_delta,
            governor_before: before.governor.clone(),
            governor_after: after.governor.clone(),
            max_temp_millic,
            filesystem: after.filesystem.clone(),
            invalid_reasons,
        }
    }
}

/// Leert den Seiten-Cache für alle regulären Dateien unter `dir` via `POSIX_FADV_DONTNEED`.
/// Versucht zusätzlich `/proc/sys/vm/drop_caches`, falls der Prozess Schreibrechte (root) hat.
pub fn evict_dir_page_cache(dir: &Path) -> Result<usize, ContextraError> {
    fn walk(path: &Path, count: &mut usize) -> Result<(), ContextraError> {
        let entries = std::fs::read_dir(path)?;
        for entry in entries {
            let entry = entry?;
            let p = entry.path();
            if p.is_dir() {
                walk(&p, count)?;
            } else if p.is_file() {
                let f = File::open(&p)?;
                // Schmutzige Seiten verwirft DONTNEED nicht: erst zurückschreiben.
                f.sync_all()?;
                contextra_sys::fadvise_dontneed(&f, 0, 0)?;
                *count += 1;
            }
        }
        Ok(())
    }
    let mut count = 0usize;
    if dir.exists() {
        walk(dir, &mut count)?;
    }
    drop_caches(Path::new("/proc/sys/vm/drop_caches"))?;
    Ok(count)
}

/// Ohne Root reicht `DONTNEED`: fehlende Rechte oder ein fehlendes bzw. schreibgeschütztes
/// `/proc` sind kein Fehler. Jeder andere Fehler bricht ab, sonst gälte ein warmer Lauf als kalt.
fn drop_caches(control: &Path) -> Result<(), ContextraError> {
    use std::io::ErrorKind::{NotFound, PermissionDenied, ReadOnlyFilesystem};
    match std::fs::OpenOptions::new().write(true).open(control) {
        Ok(mut dc) => Ok(dc.write_all(b"3\n")?),
        Err(e) if matches!(e.kind(), NotFound | PermissionDenied | ReadOnlyFilesystem) => Ok(()),
        Err(e) => Err(e.into()),
    }
}

/// Zusammengefasste Statistik über Wiederholungen.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SummaryStats {
    pub median: f64,
    pub min: f64,
    pub max: f64,
    pub samples: Vec<f64>,
}

impl SummaryStats {
    pub fn from_samples(mut samples: Vec<f64>) -> Self {
        if samples.is_empty() {
            return Self {
                median: 0.0,
                min: 0.0,
                max: 0.0,
                samples,
            };
        }
        samples.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let min = samples.first().copied().unwrap_or(0.0);
        let max = samples.last().copied().unwrap_or(0.0);
        let mid = samples.len() / 2;
        let median = if samples.len() % 2 == 1 {
            samples.get(mid).copied().unwrap_or(0.0)
        } else {
            let a = samples.get(mid.saturating_sub(1)).copied().unwrap_or(0.0);
            let b = samples.get(mid).copied().unwrap_or(0.0);
            (a + b) * 0.5
        };
        Self {
            median,
            min,
            max,
            samples,
        }
    }
}

/// Speicher der eigenen cgroup inklusive Seitencache (`memory.current`, `memory.stat`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CgroupMemory {
    pub current_bytes: u64,
    pub anon_bytes: u64,
    pub file_bytes: u64,
}

fn parse_memory_stat(current: &str, stat: &str) -> Option<CgroupMemory> {
    let field = |name: &str| {
        stat.lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(' '))
            .and_then(|v| v.trim().parse::<u64>().ok())
    };
    Some(CgroupMemory {
        current_bytes: current.trim().parse().ok()?,
        anon_bytes: field("anon")?,
        file_bytes: field("file")?,
    })
}

/// `None`, wenn die cgroup weitere Prozesse enthält: Der Wert wäre dann nicht diesem
/// Backend zuzuordnen.
fn read_own_cgroup_memory() -> Option<CgroupMemory> {
    let entry = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let rel = entry.lines().find_map(|l| l.strip_prefix("0::"))?;
    let dir = Path::new("/sys/fs/cgroup").join(rel.trim_start_matches('/'));
    let procs = std::fs::read_to_string(dir.join("cgroup.procs")).ok()?;
    let own = std::process::id().to_string();
    if procs.lines().any(|p| p != own) {
        return None;
    }
    parse_memory_stat(
        &std::fs::read_to_string(dir.join("memory.current")).ok()?,
        &std::fs::read_to_string(dir.join("memory.stat")).ok()?,
    )
}

/// Einzelmessung RSS/HWM und Aufbau-Instrumentierung.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RssSample {
    pub vm_rss_bytes: u64,
    pub vm_hwm_bytes: u64,
    #[serde(default)]
    pub build_secs: f64,
    #[serde(default)]
    pub commits: usize,
    #[serde(default)]
    pub commits_per_sec: f64,
    #[serde(default)]
    pub cgroup: Option<CgroupMemory>,
}

/// Aufbau-Statistik (Commits/s, Aufbauzeit).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildStats {
    pub docs: usize,
    pub commits: usize,
    pub elapsed_secs: f64,
    pub commits_per_sec: f64,
    pub note: String,
}

/// Einzelmessung Kaltstart.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColdStartSample {
    pub open_ms: f64,
    pub first_search_ms: f64,
    pub total_ms: f64,
    pub hits: usize,
}

/// Einzelmessung Physical-AI-Latenz unter gleichzeitigem Schreiben (offene Last + Coordinated Omission).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoadSearchSample {
    /// Die Suche hielt die Soll-Rate nicht. Die Warteschlange wächst dann mit der
    /// Laufzeit, Perzentile wären beliebig und fehlen deshalb.
    pub overloaded: bool,
    pub p50_ms: Option<f64>,
    pub p95_ms: Option<f64>,
    pub p99_ms: Option<f64>,
    pub p99_9_ms: Option<f64>,
    pub max_ms: f64,
    /// Reine Bedienzeit ohne Wartezeit.
    pub service_p50_ms: f64,
    pub service_p99_ms: f64,
    pub over_30ms: usize,
    pub queries: usize,
    pub write_rate_target_docs_per_sec: f64,
    /// Während der Suche tatsächlich bestätigte Schreibrate.
    pub write_rate_docs_per_sec: f64,
    pub docs_written: usize,
    pub query_rate_qps: f64,
    pub coordinated_omission_corrected: bool,
    pub page_cache_status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchSample {
    pub p50_1t_ms: f64,
    pub p95_1t_ms: f64,
    pub p99_1t_ms: f64,
    pub p50_8t_ms: f64,
    pub p95_8t_ms: f64,
    pub p99_8t_ms: f64,
    pub recall_at_10: f64,
    pub mrr: f64,
    pub queries: usize,
    /// Speicher nach den Suchen, Seitencache der Datenbank inbegriffen.
    #[serde(default)]
    pub cgroup: Option<CgroupMemory>,
}

/// Einzelmessung Schreibdurchsatz.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WriteSample {
    pub docs: usize,
    pub elapsed_secs: f64,
    pub docs_per_sec: f64,
    #[serde(default)]
    pub commits: usize,
    #[serde(default)]
    pub commits_per_sec: f64,
}

/// Einzelmessung Löschnachweis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ErasureSample {
    /// Dateien-Treffer aller Schreibweisen der gelöschten Marke.
    pub hits: usize,
    /// Treffer der nicht gelöschten Marke. Null heißt: Der Scan kann nichts belegen.
    pub control_hits: usize,
    pub files_scanned: usize,
    pub search_hits_after_restart: usize,
}

/// Ergebnis der Crash-Prüfung (1.000 Zyklen).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrashResult {
    pub cycles: usize,
    pub total_acked_writes: usize,
    pub lost_acked_writes: usize,
    pub partial_states: usize,
    pub open_failures: usize,
    /// Fehlertext des ersten gescheiterten Öffnens oder Prüfens.
    #[serde(default)]
    pub first_open_failure: Option<String>,
    /// Kleinste Zahl quittierter Schreibvorgänge eines Zyklus.
    #[serde(default)]
    pub min_acked_per_cycle: usize,
}

/// Ein Zyklus ohne genügend quittierte Schreibvorgänge prüft nichts: Der Lauf ist dann
/// ungültig, auch wenn kein Verlust gefunden wurde.
fn check_crash_coverage(
    acked_per_cycle: &[usize],
    cycles: usize,
    min_acks: usize,
) -> Result<usize, String> {
    let min = acked_per_cycle.iter().copied().min().unwrap_or(0);
    let short = acked_per_cycle.iter().filter(|&&n| n < min_acks).count();
    if cycles == 0 || min_acks == 0 || acked_per_cycle.len() != cycles || short > 0 {
        return Err(format!(
            "INVALID: {short} von {} Zyklen (geplant {cycles}) mit weniger als {min_acks} quittierten Schreibvorgängen (Minimum {min})",
            acked_per_cycle.len()
        ));
    }
    Ok(min)
}

/// Optionale Messgröße mit Grund und optionalem Beweisordner bei Auslassung.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Measured<T> {
    Ok {
        data: T,
    },
    NichtGemessen {
        reason: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        evidence_dir: Option<String>,
    },
}

impl<T> Measured<T> {
    pub fn failed(err: &MeasureFailure) -> Self {
        Self::NichtGemessen {
            reason: err.reason.clone(),
            evidence_dir: err.evidence_dir.clone(),
        }
    }

    pub fn from_reason(reason: impl Into<String>) -> Self {
        Self::NichtGemessen {
            reason: reason.into(),
            evidence_dir: None,
        }
    }
}

/// Fehler einer Metrikgruppe inklusive optionalem Beweisordner.
#[derive(Debug, Clone)]
pub struct MeasureFailure {
    pub reason: String,
    pub evidence_dir: Option<String>,
}

impl std::fmt::Display for MeasureFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.reason)
    }
}

impl From<ContextraError> for MeasureFailure {
    fn from(e: ContextraError) -> Self {
        Self {
            reason: e.to_string(),
            evidence_dir: None,
        }
    }
}

impl From<std::io::Error> for MeasureFailure {
    fn from(e: std::io::Error) -> Self {
        Self {
            reason: e.to_string(),
            evidence_dir: None,
        }
    }
}

/// Sichert ein fehlerhaftes Arbeitsverzeichnis unter `target/reports/storebench-fail-<metrik>-<zeit>/`.
pub fn preserve_evidence_dir(metric: &str, src_dir: &Path, detail: &str) -> Option<String> {
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let safe_metric: String = metric
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let dst = PathBuf::from(format!("target/reports/storebench-fail-{safe_metric}-{ts}"));
    if copy_dir_reflink(src_dir, &dst).is_err() {
        return None;
    }
    let note = format!(
        "Metrik: {metric}\nZeitstempel: {ts}\nFehler: {detail}\nverify_manifest_files: nicht verfuegbar (Prompt 1 offen)\n"
    );
    let _ = std::fs::write(dst.join("error.txt"), note);
    Some(dst.display().to_string())
}

/// Aggregierte Ergebnisse eines Backends.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendResults {
    pub backend: String,
    pub rss_10k_mib: Measured<SummaryStats>,
    pub hwm_10k_mib: Measured<SummaryStats>,
    pub rss_50k_mib: Measured<SummaryStats>,
    pub hwm_50k_mib: Measured<SummaryStats>,
    pub rss_100k_mib: Measured<SummaryStats>,
    pub hwm_100k_mib: Measured<SummaryStats>,
    pub cold_start_total_ms: Measured<SummaryStats>,
    pub cold_start_open_ms: Measured<SummaryStats>,
    pub search_1t_p50_ms: Measured<SummaryStats>,
    pub search_1t_p95_ms: Measured<SummaryStats>,
    pub search_1t_p99_ms: Measured<SummaryStats>,
    pub search_8t_p50_ms: Measured<SummaryStats>,
    pub search_8t_p95_ms: Measured<SummaryStats>,
    pub search_8t_p99_ms: Measured<SummaryStats>,
    pub recall_at_10: Measured<SummaryStats>,
    pub mrr: Measured<SummaryStats>,
    pub write_docs_per_sec: Measured<SummaryStats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build_stats: Option<BuildStats>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_under_load: Option<Measured<LoadSearchSample>>,
    pub erasure_hits: Measured<SummaryStats>,
    pub erasure_files_scanned: Measured<SummaryStats>,
    pub crash: Measured<CrashResult>,
    /// `memory.current` nach Aufbau (größte gemessene Stufe) und nach den Suchen.
    #[serde(default)]
    pub cgroup_build: Option<Measured<CgroupStats>>,
    #[serde(default)]
    pub cgroup_search: Option<Measured<CgroupStats>>,
    pub loc_rust: usize,
    pub test_runtime_note: String,
}

/// Liest `MemAvailable` in MiB aus `/proc/meminfo`.
pub fn read_mem_available_mib() -> Option<f64> {
    let content = std::fs::read_to_string("/proc/meminfo").ok()?;
    let kib = content
        .lines()
        .find_map(|l| l.strip_prefix("MemAvailable:"))
        .and_then(parse_kib)?;
    Some((kib as f64) / 1024.0)
}

/// Prüft die 100k-Speicherschranke: `MemAvailable >= HWM@50k * 2.2`.
pub fn check_100k_memory_gate(
    mem_avail_mib: Option<f64>,
    hwm_50k_mib: Option<f64>,
) -> Result<(), String> {
    let (Some(avail), Some(hwm)) = (mem_avail_mib, hwm_50k_mib) else {
        return Ok(());
    };
    let required = hwm * 2.2;
    if avail < required {
        Err(format!(
            "Speicher: MemAvailable {avail:.1} MiB < 2.2 * HWM@50k ({required:.1} MiB)"
        ))
    } else {
        Ok(())
    }
}

/// Liest `VmRSS` und `VmHWM` aus `/proc/self/status` in Bytes.
pub fn read_proc_self_memory() -> Result<RssSample, ContextraError> {
    parse_proc_status(&std::fs::read_to_string("/proc/self/status")?)
}

/// Fehlt `VmRSS` oder `VmHWM`, ist das ein Fehler: 0 MiB gewänne jedes Speicherkriterium.
fn parse_proc_status(content: &str) -> Result<RssSample, ContextraError> {
    let mut vm_rss_kib = None;
    let mut vm_hwm_kib = None;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            vm_rss_kib = parse_kib(rest);
        } else if let Some(rest) = line.strip_prefix("VmHWM:") {
            vm_hwm_kib = parse_kib(rest);
        }
    }
    let (Some(rss), Some(hwm)) = (vm_rss_kib, vm_hwm_kib) else {
        return Err(ContextraError::Internal(
            "/proc/self/status ohne VmRSS/VmHWM".into(),
        ));
    };
    Ok(RssSample {
        vm_rss_bytes: rss.saturating_mul(1024),
        vm_hwm_bytes: hwm.saturating_mul(1024),
        build_secs: 0.0,
        commits: 0,
        commits_per_sec: 0.0,
        cgroup: None,
    })
}

/// Erzeugt ein temporäres Arbeitsverzeichnis auf der realen Platte (`target/storebench-tmp`),
/// um `/tmp` (`tmpfs`) nicht zu füllen und reale `ext4`/`fsync`-Kosten zu messen.
pub fn bench_tempdir() -> Result<tempfile::TempDir, ContextraError> {
    let base = Path::new("target/storebench-tmp");
    std::fs::create_dir_all(base)?;
    Ok(tempfile::tempdir_in(base)?)
}
fn parse_kib(s: &str) -> Option<u64> {
    s.split_whitespace().next()?.parse::<u64>().ok()
}

fn percentile_ms(sorted_ns: &[u64], pct: f64) -> f64 {
    if sorted_ns.is_empty() {
        return 0.0;
    }
    let idx = ((sorted_ns.len().saturating_sub(1)) as f64 * pct).round() as usize;
    let ns = sorted_ns
        .get(idx.min(sorted_ns.len().saturating_sub(1)))
        .copied()
        .unwrap_or(0);
    (ns as f64) / 1_000_000.0
}

fn open_backend_dyn(
    kind: BackendKind,
    dir: &Path,
    dim: u32,
) -> Result<Box<dyn DynBackend>, ContextraError> {
    match kind {
        BackendKind::Contextra => Ok(Box::new(ContextraBackend::open(dir, dim)?)),
        BackendKind::Sqlite => Ok(Box::new(SqliteBackend::open(dir, dim)?)),
    }
}

/// Objektsichere Hilfsschnittstelle über `Backend`.
pub trait DynBackend: Send + Sync {
    fn insert_doc_dyn(&self, doc_key: &str, chunks: &[ChunkInput]) -> Result<(), ContextraError>;
    fn search_dyn(
        &self,
        text: Option<&str>,
        vector: Option<&[f32]>,
        k: usize,
    ) -> Result<Vec<crate::backend::SearchHit>, ContextraError>;
    fn delete_doc_dyn(&mut self, doc_key: &str) -> Result<(), ContextraError>;
    fn close_dyn(self: Box<Self>) -> Result<(), ContextraError>;
    fn doctor_check_dyn(&self) -> Result<String, ContextraError>;
}

impl<T: Backend + Sync + 'static> DynBackend for T {
    fn insert_doc_dyn(&self, doc_key: &str, chunks: &[ChunkInput]) -> Result<(), ContextraError> {
        self.insert_doc(doc_key, chunks)
    }

    fn search_dyn(
        &self,
        text: Option<&str>,
        vector: Option<&[f32]>,
        k: usize,
    ) -> Result<Vec<crate::backend::SearchHit>, ContextraError> {
        self.search(text, vector, k)
    }

    fn delete_doc_dyn(&mut self, doc_key: &str) -> Result<(), ContextraError> {
        self.delete_doc(doc_key)
    }

    fn close_dyn(self: Box<Self>) -> Result<(), ContextraError> {
        (*self).close()
    }

    fn doctor_check_dyn(&self) -> Result<String, ContextraError> {
        self.doctor_check()
    }
}

fn populate_corpus(
    be: &dyn DynBackend,
    seed: u64,
    count: usize,
    dim: usize,
) -> Result<(), ContextraError> {
    for idx in 0..count {
        let chunk = generate_chunk(seed, idx, count, dim);
        let input = ChunkInput {
            text: chunk.text,
            vector: if dim > 0 { Some(chunk.vector) } else { None },
        };
        be.insert_doc_dyn(&chunk.doc_key, &[input])?;
    }
    Ok(())
}

// ---------------- Worker-Funktionen (laufen jeweils im eigenen Kindprozess) ----------------

pub fn worker_rss(
    kind: BackendKind,
    dir: &Path,
    count: usize,
    seed: u64,
    dim: usize,
    settle_secs: u64,
) -> Result<RssSample, ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let be = open_backend_dyn(kind, dir, dim_u32)?;
    let t0 = Instant::now();
    populate_corpus(be.as_ref(), seed, count, dim)?;
    let build_secs = t0.elapsed().as_secs_f64().max(1e-9);
    if settle_secs > 0 {
        std::thread::sleep(Duration::from_secs(settle_secs));
    }
    let mut sample = read_proc_self_memory()?;
    sample.build_secs = build_secs;
    sample.commits = count;
    sample.commits_per_sec = (count as f64) / build_secs;
    sample.cgroup = read_own_cgroup_memory();
    be.close_dyn()?;
    Ok(sample)
}

pub fn worker_coldstart(
    kind: BackendKind,
    dir: &Path,
    dim: usize,
    cold_cache: bool,
) -> Result<ColdStartSample, ContextraError> {
    if cold_cache {
        let _ = evict_dir_page_cache(dir)?;
    }
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let t0 = Instant::now();
    let be = open_backend_dyn(kind, dir, dim_u32)?;
    let open_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let t1 = Instant::now();
    let hits = be.search_dyn(Some("Foerderung von Waerme Pumpen"), None, 10)?;
    let first_search_ms = t1.elapsed().as_secs_f64() * 1000.0;
    let total_ms = t0.elapsed().as_secs_f64() * 1000.0;
    be.close_dyn()?;
    // Eine leere oder kaputte Datenbank öffnet besonders schnell.
    if hits.is_empty() {
        return Err(ContextraError::Internal(
            "Kaltstart: erste Suche ohne Treffer".into(),
        ));
    }
    Ok(ColdStartSample {
        open_ms,
        first_search_ms,
        total_ms,
        hits: hits.len(),
    })
}

pub fn worker_search(
    kind: BackendKind,
    dir: &Path,
    dim: usize,
    seed: u64,
    total_chunks: usize,
) -> Result<SearchSample, ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    evict_dir_page_cache(dir)?;
    let be: Arc<Box<dyn DynBackend>> = Arc::new(open_backend_dyn(kind, dir, dim_u32)?);
    let gold = generate_gold_set(seed, total_chunks);

    // Warmup
    for q in gold.iter().take(5) {
        let _ = be.search_dyn(Some(&q.query), None, 10)?;
    }

    // 1-Thread-Messung + Recall@10 / MRR
    let mut lat_1t = Vec::with_capacity(gold.len());
    let mut hits_at_10 = 0usize;
    let mut rr_sum = 0.0_f64;

    for q in &gold {
        let t0 = Instant::now();
        let hits = be.search_dyn(Some(&q.query), None, 10)?;
        let elapsed_ns = u64::try_from(t0.elapsed().as_nanos()).unwrap_or(u64::MAX);
        lat_1t.push(elapsed_ns);
        if let Some((pos, _)) = hits
            .iter()
            .enumerate()
            .find(|(_, h)| h.doc_key == q.expected_doc_key)
        {
            hits_at_10 += 1;
            rr_sum += 1.0 / ((pos + 1) as f64);
        }
    }
    lat_1t.sort_unstable();

    // 8-Thread-Messung
    let gold_arc = Arc::new(gold);
    let mut handles = Vec::with_capacity(8);
    for tid in 0..8usize {
        let be_ref = Arc::clone(&be);
        let q_ref = Arc::clone(&gold_arc);
        handles.push(std::thread::spawn(
            move || -> Result<Vec<u64>, ContextraError> {
                let mut lats = Vec::with_capacity(q_ref.len());
                for i in 0..q_ref.len() {
                    let idx = (i + tid * 40) % q_ref.len();
                    if let Some(q) = q_ref.get(idx) {
                        let t0 = Instant::now();
                        let _ = be_ref.search_dyn(Some(&q.query), None, 10)?;
                        let ns = u64::try_from(t0.elapsed().as_nanos()).unwrap_or(u64::MAX);
                        lats.push(ns);
                    }
                }
                Ok(lats)
            },
        ));
    }

    let mut lat_8t = Vec::with_capacity(gold_arc.len() * 8);
    for h in handles {
        let part = h
            .join()
            .map_err(|_| ContextraError::Internal("search worker thread panicked".into()))??;
        lat_8t.extend(part);
    }
    lat_8t.sort_unstable();

    let q_count = gold_arc.len().max(1) as f64;
    let cgroup = read_own_cgroup_memory();
    if let Ok(owned) = Arc::try_unwrap(be) {
        owned.close_dyn()?;
    }

    Ok(SearchSample {
        p50_1t_ms: percentile_ms(&lat_1t, 0.50),
        p95_1t_ms: percentile_ms(&lat_1t, 0.95),
        p99_1t_ms: percentile_ms(&lat_1t, 0.99),
        p50_8t_ms: percentile_ms(&lat_8t, 0.50),
        p95_8t_ms: percentile_ms(&lat_8t, 0.95),
        p99_8t_ms: percentile_ms(&lat_8t, 0.99),
        recall_at_10: (hits_at_10 as f64) / q_count,
        mrr: rr_sum / q_count,
        queries: gold_arc.len(),
        cgroup,
    })
}

/// Ein Dokument alle 40 ms (25 Dokumente je Sekunde).
const LOAD_WRITE_INTERVAL: Duration = Duration::from_millis(40);
/// Eine Anfrage alle 20 ms (50 je Sekunde).
const LOAD_QUERY_INTERVAL: Duration = Duration::from_millis(20);

/// Offene Lastmessung mit Coordinated-Omission-Korrektur (Latenz = Ende - Soll-Start)
/// waehrend gleichzeitigem Schreiben mit definierter Rate (BM25 + optional Hybrid).
pub fn worker_search_under_load(
    kind: BackendKind,
    dir: &Path,
    dim: usize,
    seed: u64,
    total_chunks: usize,
    queries: usize,
) -> Result<LoadSearchSample, ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let be = open_backend_dyn(kind, dir, dim_u32)?;
    let sample = run_search_under_load(be.as_ref(), dim, seed, total_chunks, queries)?;
    be.close_dyn()?;
    Ok(sample)
}

/// Schreiber und Sucher teilen sich das Backend ohne gemeinsame Sperre im Werkzeug.
fn run_search_under_load(
    be: &dyn DynBackend,
    dim: usize,
    seed: u64,
    total_chunks: usize,
    queries: usize,
) -> Result<LoadSearchSample, ContextraError> {
    let total = total_chunks.max(10);
    let gold = generate_gold_set(seed, total);
    // Je Anfrage ein eigener Vektor, vor der Messung erzeugt.
    let plan: Vec<(&str, Option<Vec<f32>>)> = gold
        .iter()
        .cycle()
        .take(queries.max(1))
        .enumerate()
        .map(|(i, q)| {
            let vector = (dim > 0).then(|| generate_chunk(seed ^ 0x51ed, i, total, dim).vector);
            (q.query.as_str(), vector)
        })
        .collect();
    let stop = std::sync::atomic::AtomicBool::new(false);

    let (searched, written) = std::thread::scope(|scope| {
        let writer = scope.spawn(|| -> Result<(usize, f64), ContextraError> {
            let t_start = Instant::now();
            let mut idx = 0usize;
            while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                let chunk = generate_chunk(seed ^ 0x9e37, idx, total, dim);
                let input = ChunkInput {
                    text: chunk.text,
                    vector: (dim > 0).then_some(chunk.vector),
                };
                be.insert_doc_dyn(&format!("load-doc-{idx:06}"), &[input])?;
                idx += 1;
                let next = t_start + LOAD_WRITE_INTERVAL * u32::try_from(idx).unwrap_or(u32::MAX);
                std::thread::sleep(next.saturating_duration_since(Instant::now()));
            }
            Ok((idx, t_start.elapsed().as_secs_f64().max(1e-9)))
        });

        let search = || -> Result<(Vec<u64>, Vec<u64>, Duration), ContextraError> {
            let mut lats_ns = Vec::with_capacity(plan.len());
            let mut service_ns = Vec::with_capacity(plan.len());
            let t_start = Instant::now();
            for (i, (text, vector)) in plan.iter().enumerate() {
                let target = t_start + LOAD_QUERY_INTERVAL * u32::try_from(i).unwrap_or(u32::MAX);
                std::thread::sleep(target.saturating_duration_since(Instant::now()));
                let begin = Instant::now();
                be.search_dyn(Some(text), vector.as_deref(), 10)?;
                let end = Instant::now();
                lats_ns.push(u64::try_from((end - target).as_nanos()).unwrap_or(u64::MAX));
                service_ns.push(u64::try_from((end - begin).as_nanos()).unwrap_or(u64::MAX));
            }
            Ok((lats_ns, service_ns, t_start.elapsed()))
        };
        let searched = search();
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        (searched, writer.join())
    });

    let (docs_written, write_secs) = written
        .map_err(|_| ContextraError::Internal("Schreiber unter Last abgestürzt".into()))??;
    let (lats_ns, service_ns, elapsed) = searched?;
    let mut sample = summarize_load(lats_ns, service_ns, elapsed);
    sample.docs_written = docs_written;
    sample.write_rate_docs_per_sec = (docs_written as f64) / write_secs;
    Ok(sample)
}

/// Überlastet ist der Lauf, wenn die mittlere Bedienzeit den Anfrageabstand erreicht
/// oder der Lauf mehr als 10 % länger dauert als geplant.
fn summarize_load(
    mut lats_ns: Vec<u64>,
    mut service_ns: Vec<u64>,
    elapsed: Duration,
) -> LoadSearchSample {
    let queries = lats_ns.len();
    let interval_ns = LOAD_QUERY_INTERVAL.as_nanos() as f64;
    let mean_service = service_ns.iter().map(|&n| n as f64).sum::<f64>() / queries.max(1) as f64;
    // Eine einzelne langsame Anfrage am Ende ist keine Überlast: ein Abstand Spielraum.
    let planned_ns = interval_ns * (queries as f64 * 1.1 + 1.0);
    let overloaded = mean_service >= interval_ns || elapsed.as_nanos() as f64 > planned_ns;
    let over_30ms = lats_ns.iter().filter(|&&n| n > 30_000_000).count();
    lats_ns.sort_unstable();
    service_ns.sort_unstable();
    let pct = |p: f64| (!overloaded).then(|| percentile_ms(&lats_ns, p));
    LoadSearchSample {
        overloaded,
        p50_ms: pct(0.50),
        p95_ms: pct(0.95),
        p99_ms: pct(0.99),
        p99_9_ms: pct(0.999),
        max_ms: percentile_ms(&lats_ns, 1.0),
        service_p50_ms: percentile_ms(&service_ns, 0.50),
        service_p99_ms: percentile_ms(&service_ns, 0.99),
        over_30ms,
        queries,
        write_rate_target_docs_per_sec: 1.0 / LOAD_WRITE_INTERVAL.as_secs_f64(),
        write_rate_docs_per_sec: 0.0,
        docs_written: 0,
        query_rate_qps: 1.0 / LOAD_QUERY_INTERVAL.as_secs_f64(),
        coordinated_omission_corrected: true,
        page_cache_status: "Ungeprueft: Page-Cache warm".to_string(),
    }
}

pub fn measure_search_under_load(
    kind: BackendKind,
    db_dir: &Path,
    dim: usize,
    seed: u64,
    total_chunks: usize,
    queries: usize,
) -> Result<LoadSearchSample, MeasureFailure> {
    let work_tmp = bench_tempdir()?;
    copy_dir_reflink(db_dir, work_tmp.path())?;
    match spawn_worker_json::<LoadSearchSample>(&[
        "worker-search-load".into(),
        "--backend".into(),
        kind.as_str().into(),
        "--dir".into(),
        work_tmp.path().display().to_string(),
        "--dim".into(),
        dim.to_string(),
        "--seed".into(),
        seed.to_string(),
        "--count".into(),
        total_chunks.to_string(),
        "--write-docs".into(),
        queries.to_string(),
    ]) {
        Ok(s) => Ok(s),
        Err(e) => {
            let reason = e.to_string();
            let evidence_dir = preserve_evidence_dir("search_under_load", work_tmp.path(), &reason);
            Err(MeasureFailure {
                reason,
                evidence_dir,
            })
        }
    }
}

pub fn worker_write(
    kind: BackendKind,
    dir: &Path,
    dim: usize,
    seed: u64,
    count: usize,
) -> Result<WriteSample, ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let be = open_backend_dyn(kind, dir, dim_u32)?;
    let t0 = Instant::now();
    populate_corpus(be.as_ref(), seed, count, dim)?;
    let elapsed_secs = t0.elapsed().as_secs_f64().max(1e-9);
    be.close_dyn()?;
    Ok(WriteSample {
        docs: count,
        elapsed_secs,
        docs_per_sec: (count as f64) / elapsed_secs,
        commits: count,
        commits_per_sec: (count as f64) / elapsed_secs,
    })
}

pub fn worker_erasure(
    kind: BackendKind,
    dir: &Path,
    dim: usize,
    seed: u64,
    rep: usize,
) -> Result<ErasureSample, ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let canary = format!("Zq7Xw{seed}k{rep}Vb9Nm");
    let control = format!("Kj4Rt{seed}h{rep}Pf6Gd");
    let doc_key = "canary-doc";
    {
        let mut be = open_backend_dyn(kind, dir, dim_u32)?;
        // Ein paar Hintergrunddokumente + Canary
        populate_corpus(be.as_ref(), seed, 20, dim)?;
        let vec_opt = if dim > 0 {
            Some(vec![0.05_f32; dim])
        } else {
            None
        };
        be.insert_doc_dyn(
            doc_key,
            &[ChunkInput {
                text: format!("Vertraulicher Nachweis mit Marke {canary} fuer Loeschpruefung."),
                vector: vec_opt.clone(),
            }],
        )?;
        be.insert_doc_dyn(
            "control-doc",
            &[ChunkInput {
                text: format!("Bleibender Nachweis mit Marke {control} fuer Loeschpruefung."),
                vector: vec_opt,
            }],
        )?;
        be.delete_doc_dyn(doc_key)?;
        be.close_dyn()?;
    }

    // Neustart
    let search_hits_after_restart = {
        let be = open_backend_dyn(kind, dir, dim_u32)?;
        let hits = be.search_dyn(Some(&canary), None, 10)?;
        let n = hits.len();
        be.close_dyn()?;
        n
    };

    // Byte-Scan aller Dateien im Verzeichnis
    let (files_scanned, hits) = scan_directory_for_marker(dir, &canary)?;
    let (_, control_hits) = scan_directory_for_marker(dir, &control)?;
    Ok(ErasureSample {
        hits,
        control_hits,
        files_scanned,
        search_hits_after_restart,
    })
}

/// Alle Formen, in denen eine Marke auf der Platte stehen kann: Original (Rohtext),
/// Kleinschreibung und die Terme des Analyzers (Index).
fn marker_forms(marker: &str) -> Result<BTreeSet<Vec<u8>>, ContextraError> {
    let cfg = contextra_text::AnalyzerConfig {
        lang: contextra_text::Lang::De,
        ..Default::default()
    };
    let mut analysis = contextra_text::Analysis::default();
    contextra_text::analyze(marker, &cfg, &mut analysis)
        .map_err(|e| ContextraError::Internal(format!("text analyze: {e}").into()))?;
    let mut forms = BTreeSet::from([
        marker.as_bytes().to_vec(),
        marker.to_lowercase().into_bytes(),
    ]);
    // Kurze Teilstücke kämen auch zufällig vor.
    forms.extend(
        analysis
            .terms
            .iter()
            .map(|t| t.as_str().as_bytes().to_vec())
            .filter(|t| t.len() >= 8),
    );
    Ok(forms)
}

fn scan_directory_for_marker(dir: &Path, marker: &str) -> Result<(usize, usize), ContextraError> {
    let mut files = 0usize;
    let mut hits = 0usize;
    for form in marker_forms(marker)? {
        let (f, h) = scan_directory_for_bytes(dir, &form)?;
        files = f;
        hits += h;
    }
    Ok((files, hits))
}

fn scan_directory_for_bytes(dir: &Path, needle: &[u8]) -> Result<(usize, usize), ContextraError> {
    let mut stack = vec![dir.to_path_buf()];
    let mut files_scanned = 0usize;
    let mut hits = 0usize;

    while let Some(cur) = stack.pop() {
        for entry in std::fs::read_dir(&cur)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.is_file() {
                files_scanned += 1;
                let mut f = File::open(&path)?;
                let mut buf = Vec::new();
                f.read_to_end(&mut buf)?;
                if !needle.is_empty() && buf.len() >= needle.len() {
                    hits += buf.windows(needle.len()).filter(|w| *w == needle).count();
                }
            }
        }
    }
    Ok((files_scanned, hits))
}

/// Zahl der Abschnitte je Crash-Dokument. Ab zwei Abschnitten ist ein halb
/// sichtbarer Commit von einem fehlenden unterscheidbar.
const CRASH_CHUNKS: usize = 2;

fn crash_doc_key(seq: usize) -> String {
    format!("crash-doc-{seq:06}")
}

fn crash_marker(seed: u64, seq: usize, chunk: usize) -> String {
    let tag = if chunk == 0 { 'a' } else { 'b' };
    format!("crashmark{tag}{seq:06}s{seed}")
}

fn crash_chunks(seed: u64, seq: usize, dim: usize) -> Vec<ChunkInput> {
    (0..CRASH_CHUNKS)
        .map(|i| {
            let chunk = generate_chunk(seed, seq, 1000 + i, dim);
            ChunkInput {
                text: format!("{} {}", crash_marker(seed, seq, i), chunk.text),
                vector: if dim > 0 { Some(chunk.vector) } else { None },
            }
        })
        .collect()
}

pub fn worker_crash_writer(
    kind: BackendKind,
    dir: &Path,
    dim: usize,
    seed: u64,
    start_seq: usize,
) -> Result<(), ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let be = open_backend_dyn(kind, dir, dim_u32)?;
    let mut stdout = std::io::stdout().lock();
    let mut seq = start_seq;
    loop {
        be.insert_doc_dyn(&crash_doc_key(seq), &crash_chunks(seed, seq, dim))?;
        writeln!(stdout, "ACK {seq}")?;
        stdout.flush()?;
        seq += 1;
    }
}

/// Befund einer Prüfung nach einem Crash, je Sequenznummer.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct CrashFindings {
    /// Quittiert, aber kein Abschnitt ist sichtbar.
    pub lost: Vec<usize>,
    /// Nur ein Teil der Abschnitte ist sichtbar (auch bei unquittierten Writes verboten).
    pub partial: Vec<usize>,
}

/// Prüft `acked` auf Verlust und `acked` sowie `unacked` auf halbe Zustände.
/// Ein unquittiertes Dokument darf ganz fehlen oder ganz vorhanden sein.
pub fn worker_crash_verify(
    kind: BackendKind,
    dir: &Path,
    dim: usize,
    seed: u64,
    acked: &[usize],
    unacked: &[usize],
) -> Result<CrashFindings, ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let be = open_backend_dyn(kind, dir, dim_u32)?;
    let mut findings = CrashFindings::default();
    let all = acked
        .iter()
        .map(|&s| (s, true))
        .chain(unacked.iter().map(|&s| (s, false)));
    for (seq, is_acked) in all {
        let doc_key = crash_doc_key(seq);
        let mut visible = 0usize;
        for i in 0..CRASH_CHUNKS {
            let hits = be.search_dyn(Some(&crash_marker(seed, seq, i)), None, 10)?;
            if hits
                .iter()
                .any(|h| h.doc_key == doc_key && usize::try_from(h.chunk_index) == Ok(i))
            {
                visible += 1;
            }
        }
        if visible == 0 && is_acked {
            findings.lost.push(seq);
        } else if visible > 0 && visible < CRASH_CHUNKS {
            findings.partial.push(seq);
        }
    }
    be.close_dyn()?;
    Ok(findings)
}

// ---------------- Koordinator über Subprozesse ----------------

/// Eigene cgroup je Worker; ohne Swap, damit kein Lauf durch Auslagern verfälscht wird (`B-1071`).
const SCOPE_ARGS: [&str; 6] = [
    "--user",
    "--scope",
    "--quiet",
    "--collect",
    "-p",
    "MemorySwapMax=0",
];

/// Lässt sich je Worker eine eigene cgroup anlegen? Ohne sie bleiben die
/// cgroup-Werte „nicht gemessen“, alle anderen Messungen laufen unverändert.
fn scope_available() -> bool {
    static AVAILABLE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *AVAILABLE.get_or_init(|| {
        Command::new("systemd-run")
            .args(SCOPE_ARGS)
            .arg("true")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    })
}

fn worker_command(exe: &Path) -> Command {
    build_worker_command(exe, scope_available())
}

fn build_worker_command(exe: &Path, scoped: bool) -> Command {
    if scoped {
        let mut cmd = Command::new("systemd-run");
        cmd.args(SCOPE_ARGS).arg(exe);
        cmd
    } else {
        Command::new(exe)
    }
}

fn spawn_worker_json<T: for<'de> Deserialize<'de>>(args: &[String]) -> Result<T, ContextraError> {
    let exe = std::env::current_exe()?;
    let output = worker_command(&exe)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(ContextraError::Internal(
            format!("worker {:?} failed ({}): {stderr}", args, output.status).into(),
        ));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    let line = stdout
        .lines()
        .last()
        .ok_or_else(|| ContextraError::Internal("worker produced no stdout".into()))?;
    serde_json::from_str(line)
        .map_err(|e| ContextraError::Internal(format!("json parse worker output: {e}").into()))
}

/// Kopiert ein Messverzeichnis per `cp -a --reflink=auto` (Rückfall: rekursives `std::fs::copy`),
/// damit jeder Mess-Worker auf einer unabhängigen Kopie auf derselben ext4-Platte arbeitet.
pub fn copy_dir_reflink(src: &Path, dst: &Path) -> Result<(), ContextraError> {
    std::fs::create_dir_all(dst)?;
    let src_dot = format!("{}/.", src.display());
    let status = Command::new("cp")
        .arg("-a")
        .arg("--reflink=auto")
        .arg(&src_dot)
        .arg(dst)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    if matches!(status, Ok(st) if st.success()) {
        return Ok(());
    }
    copy_dir_recursive(src, dst)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<(), ContextraError> {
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

/// Zweites Öffnen/Schließen als Ersatz für `Contextra::quiesce(timeout)` (`B-750`),
/// damit ausstehende Recovery-/Inventur-Schritte vor dem Kopieren abgeschlossen sind.
pub fn worker_quiesce(kind: BackendKind, dir: &Path, dim: usize) -> Result<(), ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let be = open_backend_dyn(kind, dir, dim_u32)?;
    be.close_dyn()?;
    Ok(())
}

pub fn run_prepare_db(
    kind: BackendKind,
    dir: &Path,
    count: usize,
    seed: u64,
    dim: usize,
) -> Result<BuildStats, ContextraError> {
    let sample: RssSample = spawn_worker_json(&[
        "worker-rss".into(),
        "--backend".into(),
        kind.as_str().into(),
        "--dir".into(),
        dir.display().to_string(),
        "--count".into(),
        count.to_string(),
        "--seed".into(),
        seed.to_string(),
        "--dim".into(),
        dim.to_string(),
        "--settle-secs".into(),
        "0".into(),
    ])?;
    // Ersatz für `quiesce(timeout)` (`B-750`): zweites Öffnen und Schließen in eigenem Prozess.
    let _quiesced: bool = spawn_worker_json(&[
        "worker-quiesce".into(),
        "--backend".into(),
        kind.as_str().into(),
        "--dir".into(),
        dir.display().to_string(),
        "--dim".into(),
        dim.to_string(),
    ])?;
    Ok(BuildStats {
        docs: count,
        commits: sample.commits,
        elapsed_secs: sample.build_secs,
        commits_per_sec: sample.commits_per_sec,
        note: "Einzel-upsert je Dokument; Batch-Pfad offen (B-751)".to_string(),
    })
}

/// Öffnet das Verzeichnis, führt `doctor_check` und eine Rauchsuche aus (Fail-fast vor 6 Prozessen).
pub fn worker_consistency_check(
    kind: BackendKind,
    dir: &Path,
    dim: usize,
) -> Result<String, ContextraError> {
    let dim_u32 =
        u32::try_from(dim).map_err(|_| ContextraError::InvalidInput("dim overflow".into()))?;
    let be = open_backend_dyn(kind, dir, dim_u32)?;
    let doc_info = be.doctor_check_dyn()?;
    let _hits = be.search_dyn(Some("Foerderung von Waerme Pumpen"), None, 5)?;
    be.close_dyn()?;
    Ok(doc_info)
}

/// Fail-fast-Konsistenzprüfung auf einer eigenen Kopie von `db_dir`.
/// Bei Fehler bleibt die Kopie unter `target/reports/storebench-fail-consistency-<zeit>/` erhalten.
pub fn check_db_consistency(
    kind: BackendKind,
    db_dir: &Path,
    dim: usize,
) -> Result<(), MeasureFailure> {
    let work_tmp = bench_tempdir()?;
    copy_dir_reflink(db_dir, work_tmp.path())?;
    match spawn_worker_json::<String>(&[
        "worker-check".into(),
        "--backend".into(),
        kind.as_str().into(),
        "--dir".into(),
        work_tmp.path().display().to_string(),
        "--dim".into(),
        dim.to_string(),
    ]) {
        Ok(_) => Ok(()),
        Err(e) => {
            let reason = format!("Aufbau inkonsistent: {e}");
            let evidence_dir = preserve_evidence_dir("consistency", work_tmp.path(), &reason);
            Err(MeasureFailure {
                reason,
                evidence_dir,
            })
        }
    }
}

pub fn measure_rss_scale(
    kind: BackendKind,
    count: usize,
    seed: u64,
    dim: usize,
    repeats: usize,
    settle_secs: u64,
) -> Result<(SummaryStats, SummaryStats, Measured<CgroupStats>), MeasureFailure> {
    let mut cgroups = Vec::with_capacity(repeats);
    let mut rss_samples = Vec::with_capacity(repeats);
    let mut hwm_samples = Vec::with_capacity(repeats);
    for _ in 0..repeats {
        let tmp = bench_tempdir()?;
        let s: RssSample = match spawn_worker_json(&[
            "worker-rss".into(),
            "--backend".into(),
            kind.as_str().into(),
            "--dir".into(),
            tmp.path().display().to_string(),
            "--count".into(),
            count.to_string(),
            "--seed".into(),
            seed.to_string(),
            "--dim".into(),
            dim.to_string(),
            "--settle-secs".into(),
            settle_secs.to_string(),
        ]) {
            Ok(s) => s,
            Err(e) => {
                let reason = e.to_string();
                let evidence_dir =
                    preserve_evidence_dir(&format!("rss_{count}"), tmp.path(), &reason);
                return Err(MeasureFailure {
                    reason,
                    evidence_dir,
                });
            }
        };
        let mib = 1024.0 * 1024.0;
        rss_samples.push((s.vm_rss_bytes as f64) / mib);
        hwm_samples.push((s.vm_hwm_bytes as f64) / mib);
        cgroups.push(s.cgroup);
    }
    Ok((
        SummaryStats::from_samples(rss_samples),
        SummaryStats::from_samples(hwm_samples),
        cgroup_stats(&cgroups),
    ))
}

/// cgroup-Speicher in MiB über alle Wiederholungen.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CgroupStats {
    pub current_mib: SummaryStats,
    pub anon_mib: SummaryStats,
    pub file_mib: SummaryStats,
}

fn cgroup_stats(samples: &[Option<CgroupMemory>]) -> Measured<CgroupStats> {
    let Some(all) = samples.iter().copied().collect::<Option<Vec<_>>>() else {
        return Measured::from_reason(
            "keine eigene cgroup je Worker (systemd-run --user --scope nicht verfügbar)",
        );
    };
    let stats = |f: fn(&CgroupMemory) -> u64| {
        SummaryStats::from_samples(
            all.iter()
                .map(|m| (f(m) as f64) / (1024.0 * 1024.0))
                .collect(),
        )
    };
    Measured::Ok {
        data: CgroupStats {
            current_mib: stats(|m| m.current_bytes),
            anon_mib: stats(|m| m.anon_bytes),
            file_mib: stats(|m| m.file_bytes),
        },
    }
}

/// Argumente des Kaltstart-Workers, wie [`measure_coldstart`] sie übergibt.
fn coldstart_args(kind: BackendKind, dir: &Path, dim: usize, cold_cache: bool) -> Vec<String> {
    let mut args = vec![
        "worker-coldstart".into(),
        "--backend".into(),
        kind.as_str().into(),
        "--dir".into(),
        dir.display().to_string(),
        "--dim".into(),
        dim.to_string(),
    ];
    let cache_flag = if cold_cache {
        "--cold-cache"
    } else {
        "--warm-cache"
    };
    args.push(cache_flag.into());
    args
}

pub fn measure_coldstart(
    kind: BackendKind,
    db_dir: &Path,
    dim: usize,
    repeats: usize,
    cold_cache: bool,
) -> Result<(SummaryStats, SummaryStats), MeasureFailure> {
    let mut total_ms = Vec::with_capacity(repeats);
    let mut open_ms = Vec::with_capacity(repeats);
    for _ in 0..repeats {
        let work_tmp = bench_tempdir()?;
        copy_dir_reflink(db_dir, work_tmp.path())?;
        let args = coldstart_args(kind, work_tmp.path(), dim, cold_cache);
        let s: ColdStartSample = match spawn_worker_json(&args) {
            Ok(s) => s,
            Err(e) => {
                let reason = e.to_string();
                let evidence_dir = preserve_evidence_dir("coldstart", work_tmp.path(), &reason);
                return Err(MeasureFailure {
                    reason,
                    evidence_dir,
                });
            }
        };
        total_ms.push(s.total_ms);
        open_ms.push(s.open_ms);
    }
    Ok((
        SummaryStats::from_samples(total_ms),
        SummaryStats::from_samples(open_ms),
    ))
}

pub struct SearchStatsBundle {
    pub p50_1t: SummaryStats,
    pub p95_1t: SummaryStats,
    pub p99_1t: SummaryStats,
    pub p50_8t: SummaryStats,
    pub p95_8t: SummaryStats,
    pub p99_8t: SummaryStats,
    pub recall_at_10: SummaryStats,
    pub mrr: SummaryStats,
    pub cgroup: Measured<CgroupStats>,
}

pub fn measure_search(
    kind: BackendKind,
    db_dir: &Path,
    dim: usize,
    seed: u64,
    total_chunks: usize,
    repeats: usize,
) -> Result<SearchStatsBundle, MeasureFailure> {
    let mut p50_1t = Vec::with_capacity(repeats);
    let mut p95_1t = Vec::with_capacity(repeats);
    let mut p99_1t = Vec::with_capacity(repeats);
    let mut p50_8t = Vec::with_capacity(repeats);
    let mut p95_8t = Vec::with_capacity(repeats);
    let mut p99_8t = Vec::with_capacity(repeats);
    let mut recall = Vec::with_capacity(repeats);
    let mut mrr = Vec::with_capacity(repeats);
    let mut cgroups = Vec::with_capacity(repeats);

    for _ in 0..repeats {
        let work_tmp = bench_tempdir()?;
        copy_dir_reflink(db_dir, work_tmp.path())?;
        let s: SearchSample = match spawn_worker_json(&[
            "worker-search".into(),
            "--backend".into(),
            kind.as_str().into(),
            "--dir".into(),
            work_tmp.path().display().to_string(),
            "--dim".into(),
            dim.to_string(),
            "--seed".into(),
            seed.to_string(),
            "--count".into(),
            total_chunks.to_string(),
        ]) {
            Ok(s) => s,
            Err(e) => {
                let reason = e.to_string();
                let evidence_dir = preserve_evidence_dir("search", work_tmp.path(), &reason);
                return Err(MeasureFailure {
                    reason,
                    evidence_dir,
                });
            }
        };
        p50_1t.push(s.p50_1t_ms);
        p95_1t.push(s.p95_1t_ms);
        p99_1t.push(s.p99_1t_ms);
        p50_8t.push(s.p50_8t_ms);
        p95_8t.push(s.p95_8t_ms);
        p99_8t.push(s.p99_8t_ms);
        recall.push(s.recall_at_10);
        mrr.push(s.mrr);
        cgroups.push(s.cgroup);
    }

    Ok(SearchStatsBundle {
        p50_1t: SummaryStats::from_samples(p50_1t),
        p95_1t: SummaryStats::from_samples(p95_1t),
        p99_1t: SummaryStats::from_samples(p99_1t),
        p50_8t: SummaryStats::from_samples(p50_8t),
        p95_8t: SummaryStats::from_samples(p95_8t),
        p99_8t: SummaryStats::from_samples(p99_8t),
        recall_at_10: SummaryStats::from_samples(recall),
        mrr: SummaryStats::from_samples(mrr),
        cgroup: cgroup_stats(&cgroups),
    })
}

pub fn measure_write_throughput(
    kind: BackendKind,
    dim: usize,
    seed: u64,
    write_docs: usize,
    repeats: usize,
) -> Result<SummaryStats, MeasureFailure> {
    let mut samples = Vec::with_capacity(repeats);
    for _ in 0..repeats {
        let tmp = bench_tempdir()?;
        let s: WriteSample = match spawn_worker_json(&[
            "worker-write".into(),
            "--backend".into(),
            kind.as_str().into(),
            "--dir".into(),
            tmp.path().display().to_string(),
            "--dim".into(),
            dim.to_string(),
            "--seed".into(),
            seed.to_string(),
            "--count".into(),
            write_docs.to_string(),
        ]) {
            Ok(s) => s,
            Err(e) => {
                let reason = e.to_string();
                let evidence_dir = preserve_evidence_dir("write", tmp.path(), &reason);
                return Err(MeasureFailure {
                    reason,
                    evidence_dir,
                });
            }
        };
        samples.push(s.docs_per_sec);
    }
    Ok(SummaryStats::from_samples(samples))
}

pub fn measure_erasure(
    kind: BackendKind,
    dim: usize,
    seed: u64,
    repeats: usize,
) -> Result<(SummaryStats, SummaryStats), MeasureFailure> {
    let mut hits = Vec::with_capacity(repeats);
    let mut files = Vec::with_capacity(repeats);
    for rep in 0..repeats {
        let tmp = bench_tempdir()?;
        let s: ErasureSample = match spawn_worker_json(&[
            "worker-erasure".into(),
            "--backend".into(),
            kind.as_str().into(),
            "--dir".into(),
            tmp.path().display().to_string(),
            "--dim".into(),
            dim.to_string(),
            "--seed".into(),
            seed.to_string(),
            "--rep".into(),
            rep.to_string(),
        ]) {
            Ok(s) => s,
            Err(e) => {
                let reason = e.to_string();
                let evidence_dir = preserve_evidence_dir("erasure", tmp.path(), &reason);
                return Err(MeasureFailure {
                    reason,
                    evidence_dir,
                });
            }
        };
        if s.control_hits == 0 {
            let reason =
                "Positivkontrolle ohne Treffer: Der Byte-Scan findet auch nicht gelöschte \
                          Daten nicht und belegt deshalb keine Löschung"
                    .to_string();
            let evidence_dir = preserve_evidence_dir("erasure", tmp.path(), &reason);
            return Err(MeasureFailure {
                reason,
                evidence_dir,
            });
        }
        if s.search_hits_after_restart > 0 {
            let reason = format!(
                "Gelöschtes Dokument nach Neustart noch auffindbar: {} Treffer",
                s.search_hits_after_restart
            );
            let evidence_dir = preserve_evidence_dir("erasure", tmp.path(), &reason);
            return Err(MeasureFailure {
                reason,
                evidence_dir,
            });
        }
        hits.push(s.hits as f64);
        files.push(s.files_scanned as f64);
    }
    Ok((
        SummaryStats::from_samples(hits),
        SummaryStats::from_samples(files),
    ))
}

/// Liest eine ACK-Zeile. Eine durch SIGKILL abgeschnittene Zeile (ohne `\n`)
/// gilt nicht als Quittung, sonst würde aus `ACK 123` ein `ACK 12`.
fn parse_ack_line(line: &str) -> Option<usize> {
    line.strip_suffix('\n')?.strip_prefix("ACK ")?.parse().ok()
}

/// `min_acks`/`max_acks`: Je Zyklus wird eine zufällige Zahl aus diesem Bereich an Quittungen
/// abgewartet, bevor der Kill-Jitter beginnt. So wächst der Bestand über Flush-,
/// Merge- und Compaction-Grenzen hinweg.
pub fn measure_crash(
    kind: BackendKind,
    dim: usize,
    seed: u64,
    cycles: usize,
    min_acks: usize,
    max_acks: usize,
) -> Result<CrashResult, MeasureFailure> {
    let max_acks = max_acks.max(min_acks);
    let mut acked_per_cycle = Vec::with_capacity(cycles);
    let exe = std::env::current_exe()?;
    let tmp = bench_tempdir()?;
    let mut rng = StdRng::seed_from_u64(seed ^ 0x517c_c1b7_2722_0a95);

    let mut acked: Vec<usize> = Vec::new();
    let mut lost = BTreeSet::new();
    let mut partial = BTreeSet::new();
    let mut open_failures = 0usize;
    let mut first_open_failure: Option<String> = None;
    let mut next_seq = 0usize;

    for cycle in 0..cycles {
        let acked_before = acked.len();
        // stderr in eine Datei außerhalb des Store-Verzeichnisses: eine Pipe
        // könnte volllaufen und den Writer anhalten.
        let stderr_file = tempfile::NamedTempFile::new()?;
        let early_exit = |status: std::process::ExitStatus| -> MeasureFailure {
            let text = match std::fs::read(stderr_file.path()) {
                Ok(bytes) => String::from_utf8_lossy(&bytes).trim().to_string(),
                Err(e) => format!("stderr nicht lesbar: {e}"),
            };
            ContextraError::Internal(
                format!("Crash-Writer endete vor dem Kill (Zyklus {cycle}, {status}): {text}")
                    .into(),
            )
            .into()
        };
        let mut child = Command::new(&exe)
            .args([
                "worker-crash-writer",
                "--backend",
                kind.as_str(),
                "--dir",
                &tmp.path().display().to_string(),
                "--dim",
                &dim.to_string(),
                "--seed",
                &seed.to_string(),
                "--start-seq",
                &next_seq.to_string(),
            ])
            .stdout(Stdio::piped())
            .stderr(Stdio::from(stderr_file.reopen()?))
            .spawn()?;

        if let Some(stdout) = child.stdout.take() {
            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            let wanted = rng.gen_range(min_acks.max(1)..=max_acks.max(1));
            while acked.len() - acked_before < wanted {
                line.clear();
                if reader.read_line(&mut line)? == 0 {
                    return Err(early_exit(child.wait()?));
                }
                if let Some(seq) = parse_ack_line(&line) {
                    acked.push(seq);
                    next_seq = seq + 1;
                }
            }
            // Ein Writer, der von selbst endet, macht alle weiteren Zyklen wertlos.
            if let Some(status) = child.try_wait()? {
                return Err(early_exit(status));
            }
            // Zufällige Verzögerung (1..12 ms), sodass SIGKILL während oder zwischen Writes trifft
            let jitter_ms = rng.gen_range(1..=12);
            std::thread::sleep(Duration::from_millis(jitter_ms));
            let _ = child.kill();
            let _ = child.wait();

            // Eventuell weitere vor SIGKILL geflushte ACK-Zeilen einsammeln
            line.clear();
            while reader.read_line(&mut line).unwrap_or(0) > 0 {
                if let Some(seq) = parse_ack_line(&line) {
                    // Sequenzen steigen streng: alles ab `next_seq` ist neu.
                    if seq >= next_seq {
                        acked.push(seq);
                        next_seq = seq + 1;
                    }
                }
                line.clear();
            }
        } else {
            let _ = child.kill();
            let _ = child.wait();
        }

        acked_per_cycle.push(acked.len() - acked_before);

        // Nach jedem Crash: alle Quittungen dieses Zyklus, die letzten fünf davor
        // und der Write, der beim Kill in Arbeit war. Am Ende folgt die Vollprüfung.
        let from = acked_before.saturating_sub(5);
        let check: Vec<usize> = acked.iter().skip(from).copied().collect();
        match worker_crash_verify(kind, tmp.path(), dim, seed, &check, &[next_seq]) {
            Ok(f) => {
                lost.extend(f.lost);
                partial.extend(f.partial);
            }
            Err(e) => {
                open_failures += 1;
                first_open_failure.get_or_insert_with(|| format!("Zyklus {cycle}: {e}"));
            }
        }
    }

    // Abschließende Vollprüfung aller quittierten Writes
    if !acked.is_empty() {
        match worker_crash_verify(kind, tmp.path(), dim, seed, &acked, &[next_seq]) {
            Ok(f) => {
                lost.extend(f.lost);
                partial.extend(f.partial);
            }
            Err(e) => {
                open_failures += 1;
                first_open_failure.get_or_insert_with(|| format!("Vollprüfung: {e}"));
            }
        }
    }

    let min_acked_per_cycle =
        check_crash_coverage(&acked_per_cycle, cycles, min_acks).map_err(|reason| {
            MeasureFailure {
                reason,
                evidence_dir: None,
            }
        })?;

    Ok(CrashResult {
        min_acked_per_cycle,
        cycles,
        total_acked_writes: acked.len(),
        lost_acked_writes: lost.len(),
        partial_states: partial.len(),
        open_failures,
        first_open_failure,
    })
}

/// Zählt Produkt-Rust-Codezeilen unter einem Verzeichnis oder einer Datei (B-1104).
/// Test- und Benchmark-Verzeichnisse (`tests/`, `benches/`) werden ausgeschlossen.
pub fn count_rust_lines(path: &Path) -> usize {
    if path.is_file() {
        return std::fs::read_to_string(path)
            .map(|s| s.lines().count())
            .unwrap_or(0);
    }
    let mut total = 0usize;
    let mut stack = vec![PathBuf::from(path)];
    while let Some(cur) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&cur) else {
            continue;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                let dir_name = p.file_name().and_then(|n| n.to_str());
                if matches!(dir_name, Some("tests" | "benches")) {
                    continue;
                }
                stack.push(p);
            } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
                total += std::fs::read_to_string(&p)
                    .map(|s| s.lines().count())
                    .unwrap_or(0);
            }
        }
    }
    total
}

/// Führt die Gegenkontrolle (Akzeptanzkriterium 4) auf 10.000 Abschnitten aus.
pub fn run_recall_validation(seed: u64) -> Result<QualityMetrics, ContextraError> {
    let gold = generate_gold_set(seed, 10_000);
    brute_force_bm25_reference(seed, 10_000, &gold)
}

pub fn default_dim() -> usize {
    DEFAULT_VECTOR_DIM
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct FakeBackend {
        fail_search: bool,
        fail_doctor: bool,
        dir: PathBuf,
    }

    impl Backend for FakeBackend {
        fn open(dir: &Path, _dim: u32) -> Result<Self, ContextraError> {
            Ok(Self {
                fail_search: false,
                fail_doctor: false,
                dir: dir.to_path_buf(),
            })
        }

        fn insert_doc(&self, doc_key: &str, _chunks: &[ChunkInput]) -> Result<(), ContextraError> {
            std::fs::write(self.dir.join(format!("{doc_key}.dat")), b"ok")?;
            Ok(())
        }

        fn search(
            &self,
            _text: Option<&str>,
            _vector: Option<&[f32]>,
            _k: usize,
        ) -> Result<Vec<crate::backend::SearchHit>, ContextraError> {
            if self.fail_search {
                return Err(ContextraError::NotFound("fake-missing.csg".into()));
            }
            Ok(vec![crate::backend::SearchHit {
                doc_key: "doc-0".into(),
                chunk_index: 0,
                score: 1.0,
            }])
        }

        fn delete_doc(&mut self, _doc_key: &str) -> Result<(), ContextraError> {
            Ok(())
        }

        fn close(self) -> Result<(), ContextraError> {
            Ok(())
        }

        fn doctor_check(&self) -> Result<String, ContextraError> {
            if self.fail_doctor {
                return Err(ContextraError::Storage("doctor failed".into()));
            }
            Ok("ok".into())
        }
    }

    #[test]
    fn fake_backend_isolates_search_failure_and_creates_evidence_dir() {
        let tmp = bench_tempdir().unwrap();
        let mut fake = FakeBackend::open(tmp.path(), 4).unwrap();
        fake.insert_doc("d1", &[]).unwrap();
        fake.fail_search = true;

        // Fehler in Suche -> NichtGemessen + Beweisordner; andere Metriken bleiben unberuehrt
        let search_err = fake.search(Some("test"), None, 5).unwrap_err();
        let reason = format!("Aufbau inkonsistent: {search_err}");
        let ev = preserve_evidence_dir("test_fake_search", tmp.path(), &reason).unwrap();
        let ev_path = PathBuf::from(&ev);
        assert!(
            ev_path.join("d1.dat").exists(),
            "Beweisordner muss Kopie enthalten"
        );
        assert!(
            ev_path.join("error.txt").exists(),
            "error.txt muss existieren"
        );

        let m_search: Measured<SummaryStats> = Measured::NichtGemessen {
            reason: reason.clone(),
            evidence_dir: Some(ev.clone()),
        };
        let m_write: Measured<SummaryStats> = Measured::Ok {
            data: SummaryStats::from_samples(vec![100.0]),
        };
        assert!(matches!(m_search, Measured::NichtGemessen { .. }));
        assert!(matches!(m_write, Measured::Ok { .. }));

        // Bei Erfolg wird kein Beweisordner angelegt
        fake.fail_search = false;
        assert!(fake.search(Some("test"), None, 5).is_ok());

        let _ = std::fs::remove_dir_all(&ev_path);
    }

    #[test]
    fn copy_per_measurement_leaves_original_dir_untouched() {
        let orig = bench_tempdir().unwrap();
        let be = SqliteBackend::open(orig.path(), 4).unwrap();
        populate_corpus(&be, 42, 10, 4).unwrap();
        be.close().unwrap();

        let snap = |dir: &Path| -> BTreeMap<String, std::time::SystemTime> {
            let mut m = BTreeMap::new();
            for e in std::fs::read_dir(dir).unwrap() {
                let e = e.unwrap();
                let name = e.file_name().to_string_lossy().into_owned();
                let mtime = e.metadata().unwrap().modified().unwrap();
                m.insert(name, mtime);
            }
            m
        };
        let before = snap(orig.path());

        // 3 Wiederholungen jeweils auf eigener Kopie
        for _ in 0..3 {
            let work = bench_tempdir().unwrap();
            copy_dir_reflink(orig.path(), work.path()).unwrap();
            let copy_be = SqliteBackend::open(work.path(), 4).unwrap();
            copy_be
                .insert_doc(
                    "mutated-in-copy",
                    &[ChunkInput {
                        text: "Aenderung nur in Kopie".into(),
                        vector: None,
                    }],
                )
                .unwrap();
            copy_be.close().unwrap();
        }

        let after = snap(orig.path());
        assert_eq!(
            before, after,
            "Originalverzeichnis darf sich ueber 3 Wiederholungen nicht veraendern"
        );
    }

    #[test]
    fn smoke_200_chunks_contextra_and_sqlite() {
        for kind in [BackendKind::Contextra, BackendKind::Sqlite] {
            let orig = bench_tempdir().unwrap();
            let be = open_backend_dyn(kind, orig.path(), 4).unwrap();
            populate_corpus(be.as_ref(), 42, 200, 4).unwrap();
            be.close_dyn().unwrap();

            let work = bench_tempdir().unwrap();
            copy_dir_reflink(orig.path(), work.path()).unwrap();
            let info = worker_consistency_check(kind, work.path(), 4).unwrap();
            assert!(!info.is_empty());

            let load = worker_search_under_load(kind, work.path(), 4, 42, 200, 10).unwrap();
            assert_eq!(load.queries, 10);
            assert!(load.coordinated_omission_corrected);
            assert!(load.docs_written > 0);
        }
    }

    #[test]
    fn warmer_kaltstart_wird_an_den_worker_weitergegeben() {
        // Der Worker leert den Seitencache ohne Angabe; `--warm-cache` muss also ankommen.
        let args = coldstart_args(BackendKind::Sqlite, Path::new("/x"), 4, false);
        assert_eq!(args.last().map(String::as_str), Some("--warm-cache"));
        let args = coldstart_args(BackendKind::Sqlite, Path::new("/x"), 4, true);
        assert_eq!(args.last().map(String::as_str), Some("--cold-cache"));
    }

    #[test]
    fn drop_caches_meldet_schreibfehler_und_duldet_fehlende_rechte() {
        // `/dev/full` lässt sich öffnen, jedes Schreiben scheitert mit ENOSPC.
        assert!(drop_caches(Path::new("/dev/full")).is_err());
        assert!(drop_caches(Path::new("/nicht/vorhanden")).is_ok());
    }

    #[test]
    fn worker_scope_verbietet_swap() {
        let cmd = build_worker_command(Path::new("/x"), true);
        let args: Vec<_> = cmd.get_args().filter_map(|a| a.to_str()).collect();
        assert!(
            args.windows(2).any(|w| w == ["-p", "MemorySwapMax=0"]),
            "{args:?}"
        );
    }

    #[test]
    fn memory_gate_blocks_100k_when_mem_available_too_low() {
        let res = check_100k_memory_gate(Some(1000.0), Some(600.0));
        assert!(res.is_err());
        assert!(res.unwrap_err().contains("Speicher:"));
        assert!(check_100k_memory_gate(Some(2000.0), Some(600.0)).is_ok());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod coverage_tests {
    use super::*;

    #[test]
    fn absturztest_ohne_quittungen_ist_ungueltig() {
        // Befund: 2 Quittungen in 1.000 Zyklen galten als „kein Verlust“.
        let mut per_cycle = vec![0usize; 1000];
        per_cycle[0] = 2;
        let err = check_crash_coverage(&per_cycle, 1000, 5).unwrap_err();
        assert!(err.starts_with("INVALID"), "{err}");
        assert!(check_crash_coverage(&[5, 7], 3, 5).is_err(), "Zyklus fehlt");
        assert_eq!(check_crash_coverage(&[5, 7], 2, 5), Ok(5));
    }

    #[test]
    fn drosselung_wird_erkannt() {
        assert!(cpu_max_limited("200000 100000\n"));
        assert!(!cpu_max_limited("max 100000\n"));
        // Prozessname mit Klammer und Leerzeichen.
        let stat = "7 (a) b) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 20 10 1 0";
        assert_eq!(parse_nice(stat), Some(10));
        assert_eq!(parse_nice("kaputt"), None);
    }

    #[test]
    fn fehlendes_rss_ist_ein_fehler() {
        assert!(parse_proc_status("VmHWM:\t10 kB\n").is_err());
        let s = parse_proc_status("VmRSS:\t2 kB\nVmHWM:\t10 kB\n").unwrap();
        assert_eq!((s.vm_rss_bytes, s.vm_hwm_bytes), (2048, 10240));
    }

    #[test]
    fn zusatzgruende_machen_den_bericht_ungueltig() {
        let mut report = HygieneReport::evaluate(&Default::default(), &Default::default());
        report.reject(Vec::new());
        assert!(report.valid);
        report.reject(["gedrosselt".to_string()]);
        assert!(!report.valid);
    }

    #[test]
    fn memory_stat_zaehlt_seitencache() {
        let m = parse_memory_stat("300\n", "anon 100\nfile 200\nfile_mapped 7\n").unwrap();
        assert_eq!(
            (m.current_bytes, m.anon_bytes, m.file_bytes),
            (300, 100, 200)
        );
    }
}

#[cfg(test)]
mod ack_line_tests {
    use super::parse_ack_line;

    #[test]
    fn abgeschnittene_ack_zeile_zaehlt_nicht() {
        assert_eq!(parse_ack_line("ACK 123\n"), Some(123));
        assert_eq!(parse_ack_line("ACK 12"), None);
        assert_eq!(parse_ack_line("ACK \n"), None);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod crash_verify_tests {
    use super::*;

    fn findings_for(kind: BackendKind) -> CrashFindings {
        let dir = tempfile::tempdir().unwrap();
        let be = open_backend_dyn(kind, dir.path(), 0).unwrap();
        // 0: vollständig, 1: nur Abschnitt 0, 2: fehlt, 3: unquittiert und halb,
        // 4: unquittiert und abwesend
        be.insert_doc_dyn(&crash_doc_key(0), &crash_chunks(7, 0, 0))
            .unwrap();
        for seq in [1, 3] {
            let mut chunks = crash_chunks(7, seq, 0);
            chunks.truncate(1);
            be.insert_doc_dyn(&crash_doc_key(seq), &chunks).unwrap();
        }
        be.close_dyn().unwrap();
        worker_crash_verify(kind, dir.path(), 0, 7, &[0, 1, 2], &[3, 4]).unwrap()
    }

    #[test]
    fn verlust_und_halbe_zustaende_werden_erkannt_sqlite() {
        let f = findings_for(BackendKind::Sqlite);
        assert_eq!(f.lost, vec![2]);
        assert_eq!(f.partial, vec![1, 3]);
    }

    #[test]
    fn verlust_und_halbe_zustaende_werden_erkannt_contextra() {
        let f = findings_for(BackendKind::Contextra);
        assert_eq!(f.lost, vec![2]);
        assert_eq!(f.partial, vec![1, 3]);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod load_and_erasure_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    /// Schreibt langsam und zählt Suchen, die währenddessen ankommen.
    #[derive(Default)]
    struct SlowWriter {
        writing: AtomicBool,
        overlaps: AtomicUsize,
        fail: bool,
    }

    impl DynBackend for SlowWriter {
        fn insert_doc_dyn(&self, _: &str, _: &[ChunkInput]) -> Result<(), ContextraError> {
            if self.fail {
                return Err(ContextraError::Internal("Platte voll".into()));
            }
            self.writing.store(true, Ordering::SeqCst);
            std::thread::sleep(Duration::from_millis(100));
            self.writing.store(false, Ordering::SeqCst);
            Ok(())
        }
        fn search_dyn(
            &self,
            _: Option<&str>,
            _: Option<&[f32]>,
            _: usize,
        ) -> Result<Vec<crate::backend::SearchHit>, ContextraError> {
            if self.writing.load(Ordering::SeqCst) {
                self.overlaps.fetch_add(1, Ordering::SeqCst);
            }
            Ok(Vec::new())
        }
        fn delete_doc_dyn(&mut self, _: &str) -> Result<(), ContextraError> {
            Ok(())
        }
        fn close_dyn(self: Box<Self>) -> Result<(), ContextraError> {
            Ok(())
        }
        fn doctor_check_dyn(&self) -> Result<String, ContextraError> {
            Ok(String::new())
        }
    }

    #[test]
    fn suche_laeuft_waehrend_geschrieben_wird() {
        let be = SlowWriter::default();
        let s = run_search_under_load(&be, 0, 1, 50, 30).unwrap();
        assert!(be.overlaps.load(Ordering::SeqCst) > 0);
        assert!(s.docs_written > 0);
        assert!(
            s.write_rate_docs_per_sec < s.write_rate_target_docs_per_sec,
            "gemeldet wird die erreichte Rate, nicht die gewünschte"
        );
    }

    #[test]
    fn schreibfehler_unter_last_macht_die_messung_ungueltig() {
        let be = SlowWriter {
            fail: true,
            ..SlowWriter::default()
        };
        let err = run_search_under_load(&be, 0, 1, 50, 5).unwrap_err();
        assert!(err.to_string().contains("Platte voll"), "{err}");
    }

    #[test]
    fn ueberlast_meldet_keine_perzentile() {
        let ms = |n: u64| n * 1_000_000;
        let ok = summarize_load(vec![ms(5); 100], vec![ms(5); 100], Duration::from_secs(2));
        assert!(!ok.overloaded);
        assert_eq!(ok.p99_ms, Some(5.0));
        let over = summarize_load(
            vec![ms(900); 100],
            vec![ms(25); 100],
            Duration::from_millis(2500),
        );
        assert!(over.overloaded);
        assert_eq!(over.p99_9_ms, None);
        assert_eq!(over.over_30ms, 100);
    }

    #[test]
    fn loeschscan_findet_auch_die_indexform() {
        let dir = tempfile::tempdir().unwrap();
        let marker = "Zq7Xw42k0Vb9Nm";
        std::fs::write(dir.path().join("index"), b"..zq7xw42k0vb9nm..").unwrap();
        let (files, hits) = scan_directory_for_marker(dir.path(), marker).unwrap();
        assert_eq!(files, 1);
        assert!(hits > 0);
    }

    #[test]
    fn positivkontrolle_findet_bleibende_daten() {
        for kind in [BackendKind::Contextra, BackendKind::Sqlite] {
            let dir = bench_tempdir().unwrap();
            let s = worker_erasure(kind, dir.path(), 4, 42, 0).unwrap();
            assert!(s.control_hits > 0, "{}: Scan ist blind", kind.as_str());
            assert_eq!(s.search_hits_after_restart, 0, "{}", kind.as_str());
            println!(
                "{}: hits={} control={}",
                kind.as_str(),
                s.hits,
                s.control_hits
            );
        }
    }

    #[test]
    fn b1104_count_rust_lines_skips_tests_dir() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("lib.rs"), "fn a() {}\nfn b() {}\n").unwrap();
        let tests_dir = dir.path().join("tests");
        std::fs::create_dir_all(&tests_dir).unwrap();
        std::fs::write(tests_dir.join("big_test.rs"), "line\n".repeat(100)).unwrap();
        let benches_dir = dir.path().join("benches");
        std::fs::create_dir_all(&benches_dir).unwrap();
        std::fs::write(benches_dir.join("bench.rs"), "line\n".repeat(50)).unwrap();
        assert_eq!(count_rust_lines(dir.path()), 2);
    }
}
