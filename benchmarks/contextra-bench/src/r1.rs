//! B-34: Messlogik der R1-Referenzmessung (100k × 384 d, deutscher Prüfkorpus).
//!
//! Reine, deterministische Hilfen: Korpus- und Fragengenerator, Perzentile,
//! Host-Erkennung und Bewertung gegen die Zielwerte aus `SPEC §7`.
//!
//! Ehrlichkeitsregel: Ein Wert gilt nur dann als Ziel-/Pflichtwert-Messung, wenn
//! der Host nachweislich R1 entspricht (`HostInfo::is_r1`) **und** der Aufrufer
//! das ausdrücklich bestätigt. Sonst trägt jeder Wert „Ungeprüft auf R1“ und
//! wird nie als erreicht gemeldet.

use serde::{Deserialize, Serialize};

/// Mindestzahl der Prüffragen (`SPEC §7`: ≥ 50).
pub const QUESTION_COUNT: usize = 60;

/// Kennzeichen für jeden Messwert ohne bestätigten R1-Host.
pub const UNCHECKED_ON_R1: &str = "Ungeprüft auf R1";

const PART_A: [&str; 12] = [
    "Donau", "Käse", "Müller", "Straßen", "Bücher", "Öl", "Fußball", "Hafen", "Äpfel", "Wasser",
    "Schloss", "Gärtner",
];
const PART_B: [&str; 10] = [
    "schiff",
    "bahn",
    "kuchen",
    "regal",
    "verband",
    "steuer",
    "haltestelle",
    "lager",
    "fest",
    "brücke",
];
const PART_C: [&str; 6] = [
    "gesellschaft",
    "ordnung",
    "übung",
    "verwaltung",
    "beauftragte",
    "prüfung",
];
const FILLER: [&str; 40] = [
    "und",
    "die",
    "Auskunft",
    "wurde",
    "gestern",
    "über",
    "den",
    "Antrag",
    "für",
    "größere",
    "Änderungen",
    "erteilt",
    "weil",
    "Mitarbeiter",
    "häufig",
    "nachfragen",
    "Wartungsvertrag",
    "Kaffeemaschine",
    "Rechnung",
    "wird",
    "monatlich",
    "geprüft",
    "während",
    "Übergabe",
    "Kundenservice",
    "zuständig",
    "bleibt",
    "nach",
    "Rücksprache",
    "mit",
    "der",
    "Abteilung",
    "Löschfrist",
    "Aktenordner",
    "Geschäftsjahr",
    "Zähler",
    "ablesen",
    "Fußnote",
    "Büro",
    "Öffnung",
];
const TEMPLATES: [&str; 5] = [
    "Wer ist für die {} zuständig?",
    "Was regelt die {} genau?",
    "Wann ist die {} fällig?",
    "Für wen gilt die {} und wo steht sie?",
    "Welche Änderungen betreffen die {} im Geschäftsjahr?",
];

/// SplitMix64, deterministisch aus dem Seed.
#[derive(Debug, Clone)]
pub struct SplitMix(u64);

impl SplitMix {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Normierter Zufallsvektor der Dimension `dim`.
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // u in [0,1), f32 gewollt
    pub fn next_vector(&mut self, dim: usize) -> Vec<f32> {
        let mut v: Vec<f32> = (0..dim)
            .map(|_| ((self.next_u64() >> 11) as f64 / (1u64 << 53) as f64) as f32 - 0.5)
            .collect();
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 1e-6 {
            for x in &mut v {
                *x /= norm;
            }
        }
        v
    }
}

/// Eine Prüffrage mit dem einzigen richtigen Dokument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Question {
    pub text: String,
    pub expected_key: String,
    pub compound: String,
}

/// Dokumentschlüssel des `n`-ten Dokuments (1-basiert).
pub fn doc_key(n: u64) -> String {
    format!("doc_{n}")
}

fn compound(i: usize) -> String {
    // 11 ist teilerfremd zu 720: alle 60 Komposita sind verschieden.
    let idx = (i * 11) % 720;
    let a = PART_A.get(idx / 60).copied().unwrap_or_default();
    let b = PART_B.get((idx % 60) / 6).copied().unwrap_or_default();
    let c = PART_C.get(idx % 6).copied().unwrap_or_default();
    format!("{a}{b}{c}")
}

/// Erzeugt die Prüffragen; Anker-Dokumente liegen gleichmäßig im Korpus.
///
/// # Errors
///
/// Weniger Dokumente als Fragen.
pub fn questions(total_docs: u64) -> Result<Vec<Question>, String> {
    let n = u64::try_from(QUESTION_COUNT).map_err(|e| e.to_string())?;
    if total_docs < n {
        return Err(format!(
            "mindestens {QUESTION_COUNT} Dokumente nötig, angefordert: {total_docs}"
        ));
    }
    let stride = total_docs / n;
    Ok((0..QUESTION_COUNT)
        .map(|i| {
            let c = compound(i);
            let tpl = TEMPLATES.get(i % TEMPLATES.len()).copied().unwrap_or("{}");
            Question {
                text: tpl.replace("{}", &c),
                expected_key: doc_key(i as u64 * stride + 1),
                compound: c,
            }
        })
        .collect())
}

/// Text des `n`-ten Dokuments; `compound` nur für Anker-Dokumente.
pub fn doc_text(n: u64, seed: u64, compound: Option<&str>) -> String {
    let mut rng = SplitMix::new(seed ^ n.wrapping_mul(0x2545_f491_4f6c_dd1d));
    let mut words: Vec<&str> = (0..36)
        .map(|_| {
            let r = usize::try_from(rng.next_u64() % FILLER.len() as u64).unwrap_or(0);
            FILLER.get(r).copied().unwrap_or("und")
        })
        .collect();
    if let Some(c) = compound {
        words.insert(5, c);
        words.insert(21, c);
    }
    format!("{} Vorgang {n}.", words.join(" "))
}

/// Perzentil nach Nearest-Rank auf einer aufsteigend sortierten Liste (`permille` ∈ 1..=1000).
pub fn percentile(sorted: &[u64], permille: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let rank = (sorted.len() * permille).div_ceil(1000).max(1);
    sorted.get(rank - 1).copied().unwrap_or(0)
}

/// Median einer unsortierten Liste.
pub fn median(values: &[u64]) -> u64 {
    let mut v = values.to_vec();
    v.sort_unstable();
    percentile(&v, 500)
}

/// Host-Merkmale für die R1-Prüfung (`SPEC §7`: 4C/8T, 8–9,6 GiB, ext4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostInfo {
    pub logical_cpus: usize,
    pub mem_total_kib: u64,
    pub data_fs_type: Option<String>,
}

pub fn parse_cpu_count(cpuinfo: &str) -> usize {
    cpuinfo
        .lines()
        .filter(|l| l.starts_with("processor"))
        .count()
}

/// `MemTotal` in KiB; fehlende oder unlesbare Zeile ist ein Fehler.
///
/// # Errors
///
/// Zeile `MemTotal:` fehlt oder enthält keine Zahl.
pub fn parse_mem_total_kib(meminfo: &str) -> Result<u64, String> {
    let raw = meminfo
        .lines()
        .find_map(|l| l.strip_prefix("MemTotal:"))
        .and_then(|r| r.split_whitespace().next())
        .ok_or("MemTotal fehlt in /proc/meminfo")?;
    raw.parse().map_err(|e| format!("MemTotal '{raw}': {e}"))
}

/// Dateisystemtyp des längsten passenden Mountpunkts aus `/proc/mounts`.
pub fn fs_type_for(mounts: &str, path: &str) -> Option<String> {
    mounts
        .lines()
        .filter_map(|l| {
            let mut f = l.split_whitespace();
            let (_dev, mp, ty) = (f.next()?, f.next()?, f.next()?);
            let hit = path == mp || path.starts_with(&format!("{}/", mp.trim_end_matches('/')));
            hit.then(|| (mp.len(), ty.to_string()))
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, ty)| ty)
}

impl HostInfo {
    /// Liest den Host aus `/proc` (Linux).
    ///
    /// # Errors
    ///
    /// `/proc`-Quelle nicht lesbar oder nicht auswertbar (kein stilles Ersatzergebnis).
    pub fn detect(data_dir: &str) -> Result<Self, String> {
        let read = |p: &str| std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
        Ok(Self {
            logical_cpus: parse_cpu_count(&read("/proc/cpuinfo")?),
            mem_total_kib: parse_mem_total_kib(&read("/proc/meminfo")?)?,
            data_fs_type: fs_type_for(&read("/proc/mounts")?, data_dir),
        })
    }

    /// Entspricht der Host R1? `MemTotal` liegt kernelbedingt unter dem Einbau (7,5–9,6 GiB).
    pub fn is_r1(&self) -> bool {
        const GIB_KIB: u64 = 1024 * 1024;
        self.logical_cpus == 8
            && (GIB_KIB * 15 / 2..=GIB_KIB * 96 / 10).contains(&self.mem_total_kib)
            && self.data_fs_type.as_deref() == Some("ext4")
    }
}

/// Verweigert Messmedien ohne echtes `fsync` (`tmpfs`, `ramfs`) (`B-1071`, `B-1066`).
pub fn require_real_fsync_in(dir: &std::path::Path) -> Result<(), String> {
    let mounts =
        std::fs::read_to_string("/proc/mounts").map_err(|e| format!("/proc/mounts: {e}"))?;
    require_real_fsync_with_mounts(dir, &mounts)
}

/// Testbare Variante von [`require_real_fsync_in`].
pub fn require_real_fsync_with_mounts(dir: &std::path::Path, mounts: &str) -> Result<(), String> {
    let fs = fs_type_for(mounts, &dir.to_string_lossy());
    if matches!(fs.as_deref(), Some("tmpfs" | "ramfs")) {
        return Err(format!(
            "Messmedium '{}' ({:?}) hat kein echtes fsync — Benchmark abgelehnt (B-1071)",
            dir.display(),
            fs
        ));
    }
    Ok(())
}

/// Hält den Zustand zu Messbeginn fest und nennt am Ende, warum Zeit- und Speicherwerte nicht
/// belastbar sind: Swap-I/O, `nice` > 0 oder eine CPU-Quote (beides setzt `tools/cc/iso.sh`).
#[derive(Debug, Clone, Copy)]
pub struct HostGuard {
    swap_start: u64,
}

impl HostGuard {
    /// # Errors
    ///
    /// `/proc/vmstat` nicht lesbar.
    pub fn start() -> Result<Self, String> {
        Ok(Self {
            swap_start: crate::block_io_geraet::swap_pages()?,
        })
    }

    /// Leer heißt: kein Einwand.
    ///
    /// # Errors
    ///
    /// `/proc`- oder cgroup-Quelle nicht lesbar; Ungeprüftes gilt nicht als sauber.
    pub fn invalid_reasons(&self) -> Result<Vec<String>, String> {
        let read = |p: &std::path::Path| {
            std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
        };
        let swap = crate::block_io_geraet::swap_pages()?.saturating_sub(self.swap_start);
        let stat = read(std::path::Path::new("/proc/self/stat"))?;
        let nice = parse_nice(&stat).ok_or("/proc/self/stat ohne Nice-Wert")?;
        let cgroup = read(std::path::Path::new("/proc/self/cgroup"))?;
        let rel = cgroup
            .lines()
            .find_map(|l| l.strip_prefix("0::"))
            .ok_or("cgroup v2 fehlt: CPU-Quote nicht pruefbar")?;
        let root = std::path::Path::new("/sys/fs/cgroup");
        let own = root.join(rel.trim_start_matches('/'));
        let mut quotas = Vec::new();
        for dir in own.ancestors().take_while(|d| d.starts_with(root)) {
            match std::fs::read_to_string(dir.join("cpu.max")) {
                Ok(v) => quotas.push(v),
                // Ohne CPU-Controller gibt es die Datei nicht, dann auch keine Quote.
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(format!("{}/cpu.max: {e}", dir.display())),
            }
        }
        Ok(host_reasons(swap, nice, &quotas))
    }
}

/// Nice-Wert aus `/proc/<pid>/stat`: 19. Feld, gezählt ab dem Ende des Prozessnamens.
fn parse_nice(stat: &str) -> Option<i64> {
    let (_, rest) = stat.rsplit_once(')')?;
    let Ok(nice) = rest.split_whitespace().nth(16)?.parse() else {
        return None;
    };
    Some(nice)
}

fn host_reasons(swap_pages: u64, nice: i64, cpu_max: &[String]) -> Vec<String> {
    let mut reasons = Vec::new();
    if swap_pages > 0 {
        reasons.push(format!("Swap-I/O während Messung ({swap_pages} Seiten)"));
    }
    if nice > 0 {
        reasons.push(format!("gedrosselt: nice={nice}"));
    }
    for quota in cpu_max {
        if quota.split_whitespace().next().is_some_and(|q| q != "max") {
            reasons.push(format!("gedrosselt: cpu.max `{}`", quota.trim()));
        }
    }
    reasons
}

/// Verdrängt vor einer Kaltmessung alle regulären Dateien unter `dir` via `POSIX_FADV_DONTNEED`
/// aus dem Page Cache (`B-1071`, `D-208`). Gibt die Anzahl der behandelten Dateien zurück.
pub fn drop_page_cache_dir(dir: &std::path::Path) -> Result<usize, String> {
    if !dir.exists() {
        return Ok(0);
    }
    let mut stack = vec![dir.to_path_buf()];
    let mut advised = 0usize;
    while let Some(cur) = stack.pop() {
        let entries =
            std::fs::read_dir(&cur).map_err(|e| format!("read_dir '{}': {e}", cur.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("dir entry '{}': {e}", cur.display()))?;
            let path = entry.path();
            let meta = std::fs::symlink_metadata(&path)
                .map_err(|e| format!("metadata '{}': {e}", path.display()))?;
            if meta.is_dir() {
                stack.push(path);
            } else if meta.is_file() {
                let len = meta.len();
                let file = std::fs::File::open(&path)
                    .map_err(|e| format!("open '{}': {e}", path.display()))?;
                // Schmutzige Seiten verwirft DONTNEED nicht: erst zurückschreiben.
                contextra_sys::durable::sync_file_all(&file)
                    .map_err(|e| format!("sync '{}': {e}", path.display()))?;
                contextra_sys::fadvise_dontneed(&file, 0, len)
                    .map_err(|e| format!("fadvise_dontneed '{}': {e}", path.display()))?;
                advised = advised.saturating_add(1);
            }
        }
    }
    Ok(advised)
}

/// Liest `memory.current` der aktuellen cgroup v2 in Bytes (`B-1071`).
pub fn cgroup_memory_current_bytes() -> Result<u64, String> {
    let cg = std::fs::read_to_string("/proc/self/cgroup")
        .map_err(|e| format!("/proc/self/cgroup: {e}"))?;
    let rel = cg
        .lines()
        .find_map(|l| l.strip_prefix("0::"))
        .ok_or_else(|| "keine cgroup-v2-Zeile (0::)".to_string())?;
    let p = std::path::PathBuf::from("/sys/fs/cgroup")
        .join(rel.trim_start_matches('/'))
        .join("memory.current");
    let raw = std::fs::read_to_string(&p).map_err(|e| format!("{}: {e}", p.display()))?;
    raw.trim()
        .parse::<u64>()
        .map_err(|e| format!("{} parse: {e}", p.display()))
}

/// Liest einen `kB`-Wert (z. B. `VmRSS`, `VmHWM`) aus `/proc/self/status` in Bytes.
///
/// # Errors
///
/// Datei nicht lesbar, Schlüssel fehlt oder Wert ist keine Zahl.
pub fn proc_status_bytes(key: &str) -> Result<u64, String> {
    let s = std::fs::read_to_string("/proc/self/status")
        .map_err(|e| format!("/proc/self/status: {e}"))?;
    let raw = s
        .lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|r| r.trim_start_matches(':').split_whitespace().next())
        .ok_or_else(|| format!("{key} fehlt in /proc/self/status"))?;
    let kb: u64 = raw.parse().map_err(|e| format!("{key} '{raw}': {e}"))?;
    Ok(kb * 1024)
}

/// Prozess-I/O-Zähler aus `/proc/self/io` (M1 Schreibverstärkung, `D-207` AB-5).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProcIoStats {
    /// Tatsächlich an die Speicherschicht geschriebene Bytes (`write_bytes`).
    pub write_bytes: u64,
    /// Über `write`/`pwrite` geschriebene Bytes inkl. Page-Cache (`wchar`).
    pub wchar: u64,
    /// Anzahl der Schreib-Systemaufrufe (`syscw`).
    pub syscw: u64,
}

/// Parst `/proc/self/io`-Text in [`ProcIoStats`].
///
/// # Errors
///
/// Pflichtfeld fehlt oder ist keine gültige Ganzzahl.
pub fn parse_proc_io(text: &str) -> Result<ProcIoStats, String> {
    let field = |name: &str| -> Result<u64, String> {
        let raw = text
            .lines()
            .find_map(|l| l.strip_prefix(name))
            .and_then(|r| r.trim_start_matches(':').split_whitespace().next())
            .ok_or_else(|| format!("{name} fehlt in /proc/self/io"))?;
        raw.parse::<u64>()
            .map_err(|e| format!("{name} '{raw}': {e}"))
    };
    Ok(ProcIoStats {
        write_bytes: field("write_bytes")?,
        wchar: field("wchar")?,
        syscw: field("syscw")?,
    })
}

/// Liest `/proc/self/io` für M1-Schreibverstärkung.
///
/// # Errors
///
/// Datei nicht lesbar oder ungültig formatiert.
pub fn proc_io_stats() -> Result<ProcIoStats, String> {
    let s = std::fs::read_to_string("/proc/self/io").map_err(|e| format!("/proc/self/io: {e}"))?;
    parse_proc_io(&s)
}

/// Speicheraufschlüsselung aus `/proc/self/smaps_rollup` (M4 RAM-Bilanz, `D-207`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmapsRollup {
    pub rss_bytes: u64,
    pub pss_bytes: u64,
    pub pss_anon_bytes: u64,
    pub pss_file_bytes: u64,
    pub private_dirty_bytes: u64,
    pub swap_pss_bytes: u64,
}

/// Parst `/proc/self/smaps_rollup`-Text in [`SmapsRollup`] (alle Werte in Bytes).
///
/// # Errors
///
/// Pflichtfeld (`Rss`, `Pss`, `Pss_Anon`, `Pss_File`) fehlt oder ist keine Zahl.
pub fn parse_smaps_rollup(text: &str) -> Result<SmapsRollup, String> {
    let kib = |name: &str| -> Result<u64, String> {
        let raw = text
            .lines()
            .find_map(|l| {
                let rest = l.strip_prefix(name)?;
                rest.strip_prefix(':')
            })
            .and_then(|r| r.split_whitespace().next())
            .ok_or_else(|| format!("{name} fehlt in /proc/self/smaps_rollup"))?;
        let kb: u64 = raw.parse().map_err(|e| format!("{name} '{raw}': {e}"))?;
        Ok(kb.saturating_mul(1024))
    };
    Ok(SmapsRollup {
        rss_bytes: kib("Rss")?,
        pss_bytes: kib("Pss")?,
        pss_anon_bytes: kib("Pss_Anon")?,
        pss_file_bytes: kib("Pss_File")?,
        private_dirty_bytes: kib("Private_Dirty").unwrap_or(0),
        swap_pss_bytes: kib("SwapPss").unwrap_or(0),
    })
}

/// Liest `/proc/self/smaps_rollup` für die M4-RAM-Bilanz (Heap/Anon vs. File-Cache).
///
/// # Errors
///
/// Datei nicht lesbar oder ungültig formatiert.
pub fn proc_smaps_rollup() -> Result<SmapsRollup, String> {
    let s = std::fs::read_to_string("/proc/self/smaps_rollup")
        .map_err(|e| format!("/proc/self/smaps_rollup: {e}"))?;
    parse_smaps_rollup(&s)
}

/// Rekursive Gesamtgröße aller regulären Dateien unter `dir` in Bytes (Space Amplification).
///
/// # Errors
///
/// Verzeichnis oder Eintrag nicht lesbar.
pub fn dir_total_bytes(dir: &std::path::Path) -> Result<u64, String> {
    let mut sum = 0u64;
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = entry.path();
        let ty = entry
            .file_type()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if ty.is_dir() {
            sum = sum.saturating_add(dir_total_bytes(&path)?);
        } else if ty.is_file() {
            let len = entry
                .metadata()
                .map_err(|e| format!("{}: {e}", path.display()))?
                .len();
            sum = sum.saturating_add(len);
        }
    }
    Ok(sum)
}

/// Richtung der Bewertung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    LowerIsBetter,
    HigherIsBetter,
}

/// Ein Messwert samt Zielvorgaben und Status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub unit: String,
    pub value: f64,
    pub pflicht: f64,
    pub ziel: f64,
    pub status: String,
}

impl Metric {
    /// Ohne `r1_confirmed` lautet der Status immer [`UNCHECKED_ON_R1`].
    pub fn new(
        name: &str,
        unit: &str,
        value: f64,
        pflicht: f64,
        ziel: f64,
        dir: Direction,
        r1_confirmed: bool,
    ) -> Self {
        let ok = |limit: f64| match dir {
            Direction::LowerIsBetter => value <= limit,
            Direction::HigherIsBetter => value >= limit,
        };
        let status = if !r1_confirmed {
            UNCHECKED_ON_R1
        } else if ok(ziel) {
            "Ziel erreicht (R1)"
        } else if ok(pflicht) {
            "Nur Pflicht erreicht (R1)"
        } else {
            "Pflicht verfehlt (R1)"
        };
        Self {
            name: name.into(),
            unit: unit.into(),
            value,
            pflicht,
            ziel,
            status: status.into(),
        }
    }
}

/// Dateiname des Build-Sidecars im Datenverzeichnis (Build-Prozess → Messprozess).
pub const BUILD_INFO_FILE: &str = "r1_build.json";

/// Ergebnis der Build-Phase; der Messprozess liest es, weil Build und Messung getrennte Prozesse sind.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuildInfo {
    pub build_secs: f64,
    /// `VmRSS` direkt nach Ingest und Einschwingen, im Build-Prozess gemessen.
    pub rss_nach_ingest_bytes: u64,
    /// `true`, wenn der Build ohne `close()` endete und WAL-Reste zurückließ.
    pub mit_wal_rest: bool,
    /// Logische Nutzlast aller geschriebenen Dokumente (Schlüssel + Text + `f32`-Vektor).
    #[serde(default)]
    pub logical_payload_bytes: u64,
    /// Physisch geschriebene Bytes laut `/proc/self/io` (`write_bytes`) während des Builds (M1).
    #[serde(default)]
    pub physical_write_bytes: u64,
    /// Über Syscalls geschriebene Bytes laut `/proc/self/io` (`wchar`).
    #[serde(default)]
    pub syscall_write_bytes: u64,
    /// Gesamtgröße aller Dateien im Datenverzeichnis nach Build (Space Amplification).
    #[serde(default)]
    pub disk_bytes_after_build: u64,
    /// M1 Schreibverstärkung (`physical_write_bytes / logical_payload_bytes`, Ziel < 6× AB-5).
    #[serde(default)]
    pub write_amplification: f64,
    /// Platzverstärkung (`disk_bytes_after_build / logical_payload_bytes`).
    #[serde(default)]
    pub space_amplification: f64,
    /// M1 laut Zähler des Blockgeräts (zählt auch fremde Prozesse).
    #[serde(default)]
    pub write_amplification_device: Option<f64>,
    /// M1 laut `io.stat` der cgroup, falls der I/O-Controller delegiert ist.
    #[serde(default)]
    pub write_amplification_cgroup: Option<f64>,
}

/// Summe der Größen aller `wal_*.wal`-Segmente unter `dir` (rekursiv).
///
/// # Errors
///
/// Verzeichnis oder Eintrag nicht lesbar: kein stilles Ersatzergebnis mit 0.
pub fn wal_bytes(dir: &std::path::Path) -> Result<u64, String> {
    let mut sum = 0u64;
    let entries = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let path = entry.path();
        let ty = entry
            .file_type()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if ty.is_dir() {
            sum = sum.saturating_add(wal_bytes(&path)?);
            continue;
        }
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name.starts_with("wal_") && name.ends_with(".wal") {
            let len = entry
                .metadata()
                .map_err(|e| format!("{}: {e}", path.display()))?
                .len();
            sum = sum.saturating_add(len);
        }
    }
    Ok(sum)
}

/// Ergebnisbericht der Messung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct R1Report {
    pub disclaimer: String,
    pub r1_confirmed: bool,
    /// Gründe, aus denen Zeit- und Speicherwerte nicht belastbar sind; dann ist
    /// `r1_confirmed` immer `false`.
    #[serde(default)]
    pub invalid_reasons: Vec<String>,
    pub host: HostInfo,
    pub docs: u64,
    pub dim: usize,
    pub seed: u64,
    pub questions: usize,
    /// Anzahl der Latenz-Abfragen vor der letzten RSS-Messung.
    pub queries: usize,
    pub build_secs: f64,
    /// `true`, wenn der Build ohne sauberes `close()` endete (Start mit WAL-Rest).
    pub start_mit_wal_rest: bool,
    /// WAL-Bytes auf der Platte unmittelbar vor dem Öffnen im Messprozess.
    pub wal_rest_bytes: u64,
    /// Page-Cache wird nicht geleert (benötigt Root); Kaltstart ist daher „warm“ im Dateicache.
    pub page_cache_dropped: bool,
    /// M7 Aufschlüsselung: reine Öffnungszeit (`Engine::open` + Collection) in Millisekunden.
    #[serde(default)]
    pub open_ms: f64,
    /// B-1063: davon `Engine::open` (WAL-Replay, Schlüssel, Manifeste, Indexladen).
    #[serde(default)]
    pub open_engine_ms: f64,
    /// B-1063: davon `Engine::collection` (Katalog-Lookup).
    #[serde(default)]
    pub open_collection_ms: f64,
    /// B-1063: beim Öffnen eingespielte WAL-Frames (`OpenReport`).
    #[serde(default)]
    pub open_frames_replayed: u64,
    /// B-1063: beim Öffnen geladene Segmente (`OpenReport`).
    #[serde(default)]
    pub open_segments_loaded: u64,
    /// M7 Aufschlüsselung: Latenz der ersten BM25-Suche nach dem Öffnen in Millisekunden.
    #[serde(default)]
    pub first_query_ms: f64,
    /// M1 Logische Nutzlast in Bytes.
    #[serde(default)]
    pub logical_payload_bytes: u64,
    /// M1 Physisch geschriebene Bytes (`/proc/self/io` `write_bytes`).
    #[serde(default)]
    pub physical_write_bytes: u64,
    /// Gesamtgröße des Datenverzeichnisses auf Platte in Bytes.
    #[serde(default)]
    pub disk_bytes_after_build: u64,
    /// M1 Schreibverstärkung (`physical_write_bytes / logical_payload_bytes`).
    #[serde(default)]
    pub write_amplification: f64,
    /// M1 laut Zähler des Blockgeräts.
    #[serde(default)]
    pub write_amplification_device: Option<f64>,
    /// M1 laut `io.stat` der cgroup.
    #[serde(default)]
    pub write_amplification_cgroup: Option<f64>,
    /// Platzverstärkung (`disk_bytes_after_build / logical_payload_bytes`).
    #[serde(default)]
    pub space_amplification: f64,
    /// M4 Speicheraufschlüsselung (`/proc/self/smaps_rollup`) direkt nach dem Öffnen.
    #[serde(default)]
    pub smaps_open: Option<SmapsRollup>,
    /// M4 Speicheraufschlüsselung (`/proc/self/smaps_rollup`) nach allen Abfragen.
    #[serde(default)]
    pub smaps_end: Option<SmapsRollup>,
    pub metrics: Vec<Metric>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn fragen_sind_genug_eindeutig_und_deutsch() -> Result<(), String> {
        let qs = questions(100_000)?;
        assert!(qs.len() >= 50);
        let c: BTreeSet<_> = qs.iter().map(|q| q.compound.clone()).collect();
        let k: BTreeSet<_> = qs.iter().map(|q| q.expected_key.clone()).collect();
        assert_eq!(c.len(), qs.len());
        assert_eq!(k.len(), qs.len());
        assert!(qs.iter().any(|q| q.text.contains(['ä', 'ö', 'ü', 'ß'])));
        assert!(questions(10).is_err());
        Ok(())
    }

    #[test]
    fn nur_anker_enthalten_kompositum() -> Result<(), String> {
        let qs = questions(120)?;
        let q = qs.get(3).ok_or("Frage fehlt")?;
        assert!(doc_text(7, 1, Some(&q.compound)).contains(&q.compound));
        assert!(!doc_text(7, 1, None).contains(&q.compound));
        assert_eq!(doc_text(9, 1, None), doc_text(9, 1, None));
        Ok(())
    }

    #[test]
    fn perzentile_nearest_rank() {
        let v: Vec<u64> = (1..=100).collect();
        assert_eq!(percentile(&v, 500), 50);
        assert_eq!(percentile(&v, 950), 95);
        assert_eq!(percentile(&[], 500), 0);
        assert_eq!(median(&[9, 1, 5]), 5);
    }

    #[test]
    fn host_erkennung() {
        assert_eq!(parse_cpu_count("processor\t: 0\nprocessor\t: 1\n"), 2);
        assert_eq!(
            parse_mem_total_kib("MemTotal:  8000000 kB\n"),
            Ok(8_000_000)
        );
        assert!(parse_mem_total_kib("nichts\n").is_err());
        let m = "/dev/a / ext4 rw 0 0\n/dev/b /data xfs rw 0 0\n";
        assert_eq!(fs_type_for(m, "/data/x").as_deref(), Some("xfs"));
        assert_eq!(fs_type_for(m, "/home/x").as_deref(), Some("ext4"));
        let r1 = HostInfo {
            logical_cpus: 8,
            mem_total_kib: 8_500_000,
            data_fs_type: Some("ext4".into()),
        };
        assert!(r1.is_r1());
        assert!(!HostInfo {
            logical_cpus: 16,
            ..r1.clone()
        }
        .is_r1());
        assert!(!HostInfo {
            data_fs_type: Some("tmpfs".into()),
            ..r1
        }
        .is_r1());
    }

    #[test]
    fn proc_status_liefert_rss() -> Result<(), String> {
        assert!(proc_status_bytes("VmRSS")? > 0);
        assert!(proc_status_bytes("GibtEsNicht").is_err());
        Ok(())
    }

    #[test]
    fn proc_io_und_smaps_parse_und_live() -> Result<(), String> {
        let io_sample =
            "rchar: 100\nwchar: 4096\nsyscr: 2\nsyscw: 8\nread_bytes: 0\nwrite_bytes: 16384\n";
        let io = parse_proc_io(io_sample)?;
        assert_eq!(io.write_bytes, 16384);
        assert_eq!(io.wchar, 4096);
        assert_eq!(io.syscw, 8);
        assert!(parse_proc_io("rchar: 1\n").is_err());
        let _live_io = proc_io_stats()?;

        let sm_sample = "00400000-7fff0000 ---p 00000000 00:00 0 [rollup]\n\
            Rss:                4096 kB\n\
            Pss:                3072 kB\n\
            Pss_Anon:           2048 kB\n\
            Pss_File:           1024 kB\n\
            Private_Dirty:      1536 kB\n\
            SwapPss:             128 kB\n";
        let sm = parse_smaps_rollup(sm_sample)?;
        assert_eq!(sm.rss_bytes, 4096 * 1024);
        assert_eq!(sm.pss_bytes, 3072 * 1024);
        assert_eq!(sm.pss_anon_bytes, 2048 * 1024);
        assert_eq!(sm.pss_file_bytes, 1024 * 1024);
        assert_eq!(sm.private_dirty_bytes, 1536 * 1024);
        assert_eq!(sm.swap_pss_bytes, 128 * 1024);
        assert!(parse_smaps_rollup("Rss: 10 kB\n").is_err());
        let live_sm = proc_smaps_rollup()?;
        assert!(live_sm.rss_bytes > 0);
        Ok(())
    }

    #[test]
    fn dir_total_bytes_summiert_rekursiv() -> Result<(), String> {
        let dir = tempfile::TempDir::new().map_err(|e| e.to_string())?;
        let sub = dir.path().join("sub");
        std::fs::create_dir_all(&sub).map_err(|e| e.to_string())?;
        std::fs::write(dir.path().join("a.bin"), [1u8; 50]).map_err(|e| e.to_string())?;
        std::fs::write(sub.join("b.bin"), [2u8; 75]).map_err(|e| e.to_string())?;
        assert_eq!(dir_total_bytes(dir.path())?, 125);
        assert!(dir_total_bytes(&dir.path().join("fehlt")).is_err());
        Ok(())
    }

    #[test]
    fn wal_bytes_summiert_segmente_rekursiv() -> Result<(), String> {
        let dir = tempfile::TempDir::new().map_err(|e| e.to_string())?;
        let sub = dir.path().join("sub");
        std::fs::create_dir_all(&sub).map_err(|e| e.to_string())?;
        std::fs::write(dir.path().join("wal_000001.wal"), [0u8; 100]).map_err(|e| e.to_string())?;
        std::fs::write(sub.join("wal_000002.wal"), [0u8; 23]).map_err(|e| e.to_string())?;
        std::fs::write(dir.path().join("sst_1.sst"), [0u8; 999]).map_err(|e| e.to_string())?;
        assert_eq!(wal_bytes(dir.path())?, 123);
        assert!(wal_bytes(&dir.path().join("fehlt")).is_err());
        Ok(())
    }

    #[test]
    fn gedrosselter_oder_swappender_lauf_hat_gruende() {
        assert!(host_reasons(0, 0, &["max 100000\n".into()]).is_empty());
        let r = host_reasons(3, 10, &["200000 100000\n".into()]);
        assert_eq!(r.len(), 3, "{r:?}");
        let stat = "7 (a) b) S 1 2 3 4 5 6 7 8 9 10 11 12 13 14 20 10 1 0";
        assert_eq!(parse_nice(stat), Some(10));
    }

    #[test]
    fn status_nie_erreicht_ohne_r1() {
        let m = Metric::new(
            "rss",
            "MiB",
            100.0,
            1024.0,
            512.0,
            Direction::LowerIsBetter,
            false,
        );
        assert_eq!(m.status, UNCHECKED_ON_R1);
        let m = Metric::new(
            "rss",
            "MiB",
            100.0,
            1024.0,
            512.0,
            Direction::LowerIsBetter,
            true,
        );
        assert_eq!(m.status, "Ziel erreicht (R1)");
        let m = Metric::new(
            "rss",
            "MiB",
            800.0,
            1024.0,
            512.0,
            Direction::LowerIsBetter,
            true,
        );
        assert_eq!(m.status, "Nur Pflicht erreicht (R1)");
        let m = Metric::new("rec", "", 0.5, 0.95, 0.95, Direction::HigherIsBetter, true);
        assert_eq!(m.status, "Pflicht verfehlt (R1)");
    }

    #[test]
    fn require_real_fsync_verweigert_tmpfs() {
        let mounts = "tmpfs /tmp tmpfs rw,nosuid,nodev 0 0\n/dev/nvme0n1p1 / ext4 rw 0 0\n";
        assert!(
            require_real_fsync_with_mounts(std::path::Path::new("/tmp/bench"), mounts).is_err()
        );
        assert!(
            require_real_fsync_with_mounts(std::path::Path::new("/data/bench"), mounts).is_ok()
        );
    }
}
