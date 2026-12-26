//! Nur-Gerät-Modus der Block-Schreibverstärkung (`B-1060`, `EXP-1`), ohne Root.
//!
//! Einziger Zähler ist `/sys/block/<Elterngerät>/stat` (Feld 7 × 512 B). Er zählt auch fremde
//! Prozesse. Das Ergebnis ist deshalb eine **Obergrenze** der Schreibverstärkung: Fremdlast ist
//! enthalten und wird nicht abgezogen. Ein Ruhefenster vor und nach jedem Lauf begrenzt sie;
//! ist sie zu hoch oder schwankt sie, ist der Lauf `INVALID`.

use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde::Serialize;

use crate::block_io::{open_store, write_records};
use crate::engine_harness::BenchStore;
use crate::write_counters::parse_block_stat;

/// Datensätze der kleinen Stufe; die volle Stufe ist [`crate::block_io::DEFAULT_DOCS`].
pub const SMALL_DOCS: u64 = 10_000;
/// Vorgabe des Ruhefensters: länger als das ext4-Commit-Intervall von 5 s.
pub const DEFAULT_QUIET_WINDOW_S: u64 = 6;
/// Erlaubter Anteil der erwarteten Fremdlast an der Nutzlast. 5 % heben die Obergrenze um
/// höchstens 0,05 an, unter 1 % der Entscheidungsschwelle von 6,0× (`D-207` §1.5).
pub const MAX_FOREIGN_SHARE: f64 = 0.05;
/// Ab diesem Verhältnis gelten die Fenster vor und nach dem Lauf als stark verschieden.
pub const MAX_WINDOW_RATIO: f64 = 3.0;
/// Unter dieser Rate ist ein Fensterverhältnis bedeutungslos (einzelne Journal-Blöcke).
const RATIO_FLOOR_BYTES_PER_S: f64 = 16.0 * 1024.0;
/// Höchster Zuwachs je Sekunde, bei dem das Gerät als ruhig gilt.
const QUIET_BYTES_PER_S: u64 = 256 * 1024;
const QUIET_SECONDS: u32 = 3;
const QUIET_TIMEOUT_S: u32 = 60;
/// Dimension und Textlänge eines Dokuments: 1536 B Vektor + 1270 B Text = 2806 B.
pub const DOC_DIM: usize = 384;
const DOC_TEXT_BYTES: usize = 1270;

/// Lastart eines Falls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Load {
    /// Text und Vektor über die Engine; nur so entstehen `CSG2`-Segmente.
    Dokumente,
    /// Reine Schlüssel-Wert-Paare direkt am Store (ohne Applier, also nie `CSG2`).
    Kv,
}

/// Erwarteter Stand des Speicherkerns; wird an den Dateien nach dem Lauf geprüft.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Variant {
    #[serde(rename = "format8")]
    Format8,
    /// Store mit Feature `exp1-sst-only-probe` gebaut.
    #[serde(rename = "sst-only")]
    SstOnly,
}

/// Messwerte, aus denen sich die Gültigkeit eines Laufs ergibt.
#[derive(Debug, Clone, Copy)]
pub struct Evidence {
    pub payload_bytes: u64,
    /// Gerätezähler: Fenster vor dem Lauf, Lauf, Fenster nach dem Lauf (je Anfang und Ende).
    pub before: (u64, u64),
    pub run: (u64, u64),
    pub after: (u64, u64),
    pub window: Duration,
    pub run_duration: Duration,
    pub swap_pages: u64,
}

/// Bewertung eines Laufs.
#[derive(Debug, Clone, Serialize)]
pub struct Verdict {
    pub device_bytes: u64,
    /// Obergrenze: fremde Schreiblast eingeschlossen.
    pub wa_device_obergrenze: f64,
    pub foreign_before_bytes_per_s: f64,
    pub foreign_after_bytes_per_s: f64,
    pub foreign_expected_bytes: f64,
    /// Leer heißt gültig.
    pub invalid: Vec<String>,
}

fn delta(label: &str, (start, end): (u64, u64), invalid: &mut Vec<String>) -> u64 {
    end.checked_sub(start).unwrap_or_else(|| {
        invalid.push(format!(
            "{label}: Zähler läuft rückwärts ({start} -> {end})"
        ));
        0
    })
}

/// Wendet die Gültigkeitsregeln an.
#[must_use]
#[allow(clippy::cast_precision_loss)] // Messwerte < 2^52
pub fn judge(e: &Evidence) -> Verdict {
    let mut invalid = Vec::new();
    let before = delta("Ruhefenster vorher", e.before, &mut invalid);
    let device = delta("Lauf", e.run, &mut invalid);
    let after = delta("Ruhefenster nachher", e.after, &mut invalid);
    let window = e.window.as_secs_f64();
    let rate = |bytes: u64| {
        if window > 0.0 {
            bytes as f64 / window
        } else {
            f64::INFINITY
        }
    };
    let (r_before, r_after) = (rate(before), rate(after));
    let high = r_before.max(r_after);
    let low = r_before.min(r_after);
    let expected = high * e.run_duration.as_secs_f64();
    let payload = e.payload_bytes as f64;
    if e.payload_bytes == 0 {
        invalid.push("keine Nutzlast".into());
    } else if expected > MAX_FOREIGN_SHARE * payload {
        invalid.push(format!(
            "fremde Schreiblast zu hoch: erwartet {expected:.0} B, erlaubt {:.0} B",
            MAX_FOREIGN_SHARE * payload
        ));
    }
    if high > RATIO_FLOOR_BYTES_PER_S && high > MAX_WINDOW_RATIO * low {
        invalid.push(format!(
            "Ruhefenster unterscheiden sich stark: {r_before:.0} B/s vorher, {r_after:.0} B/s nachher"
        ));
    }
    if device == 0 || device < e.payload_bytes {
        invalid.push(format!(
            "Gerätezuwachs {device} B kleiner als die Nutzlast {} B: falsches Gerät oder Page-Cache",
            e.payload_bytes
        ));
    }
    if e.swap_pages > 0 {
        invalid.push(format!(
            "Swap-I/O während Messung ({} Seiten, erlaubt 0)",
            e.swap_pages
        ));
    }
    Verdict {
        device_bytes: device,
        wa_device_obergrenze: if payload > 0.0 {
            device as f64 / payload
        } else {
            0.0
        },
        foreign_before_bytes_per_s: r_before,
        foreign_after_bytes_per_s: r_after,
        foreign_expected_bytes: expected,
        invalid,
    }
}

/// Summe `pswpin + pswpout` aus `/proc/vmstat`; fehlt ein Zähler, ist das ein Fehler.
///
/// # Errors
///
/// Zähler fehlt oder ist keine Zahl.
pub fn parse_swap_pages(vmstat: &str) -> Result<u64, String> {
    let field = |name: &str| -> Result<u64, String> {
        let value = vmstat
            .lines()
            .find_map(|l| l.strip_prefix(name)?.strip_prefix(' '))
            .ok_or_else(|| format!("/proc/vmstat: {name} fehlt"))?;
        value
            .trim()
            .parse()
            .map_err(|e| format!("/proc/vmstat: {name} `{value}`: {e}"))
    };
    Ok(field("pswpin")?.saturating_add(field("pswpout")?))
}

pub(crate) fn swap_pages() -> Result<u64, String> {
    let text = std::fs::read_to_string("/proc/vmstat").map_err(|e| format!("/proc/vmstat: {e}"))?;
    parse_swap_pages(&text)
}

/// Verzeichnis des Elterngeräts unter `sys` (Partition → ganze Platte, auch `nvme0n1p2`).
///
/// # Errors
///
/// Kein Blockgerät zu `major:minor` (`tmpfs`, `overlayfs`, btrfs-Subvolume haben Major 0).
pub fn parent_device_dir(sys: &Path, major: u64, minor: u64) -> Result<PathBuf, String> {
    let link = sys.join(format!("dev/block/{major}:{minor}"));
    let dir = std::fs::canonicalize(&link).map_err(|e| {
        format!(
            "kein Blockgerät für {major}:{minor} ({}): {e}",
            link.display()
        )
    })?;
    let partition = dir
        .join("partition")
        .try_exists()
        .map_err(|e| format!("{}: {e}", dir.display()))?;
    if partition {
        dir.parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| format!("{}: Partition ohne Elterngerät", dir.display()))
    } else {
        Ok(dir)
    }
}

/// Elterngerät, auf dem das Datenverzeichnis liegt.
#[derive(Debug, Clone)]
pub struct Device {
    pub name: String,
    stat: PathBuf,
}

impl Device {
    /// # Errors
    ///
    /// `tmpfs`/`ramfs`, kein echtes Blockgerät oder kein lesbarer Zähler.
    pub fn of(data_dir: &Path) -> Result<Self, String> {
        crate::r1::require_real_fsync_in(data_dir)?;
        let dev = std::fs::metadata(data_dir)
            .map_err(|e| format!("{}: {e}", data_dir.display()))?
            .dev();
        let major = ((dev >> 8) & 0xfff) | ((dev >> 32) & !0xfff);
        let minor = (dev & 0xff) | ((dev >> 12) & !0xff);
        let dir = parent_device_dir(Path::new("/sys"), major, minor)?;
        let device = Self {
            name: dir
                .file_name()
                .ok_or_else(|| format!("{}: ohne Gerätename", dir.display()))?
                .to_string_lossy()
                .into_owned(),
            stat: dir.join("stat"),
        };
        device.written()?;
        Ok(device)
    }

    fn written(&self) -> Result<u64, String> {
        let text = std::fs::read_to_string(&self.stat)
            .map_err(|e| format!("{}: {e}", self.stat.display()))?;
        parse_block_stat(&text).map_err(|e| format!("{}: {e}", self.stat.display()))
    }

    /// `syncfs` und warten, bis das Gerät einige Sekunden in Folge ruhig ist.
    async fn settle(&self, dir: &Path) -> Result<bool, String> {
        contextra_sys::durable::syncfs_dir(dir)
            .map_err(|e| format!("syncfs {}: {e}", dir.display()))?;
        let mut last = self.written()?;
        let mut calm = 0;
        for _ in 0..QUIET_TIMEOUT_S {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let now = self.written()?;
            calm = if now.saturating_sub(last) <= QUIET_BYTES_PER_S {
                calm + 1
            } else {
                0
            };
            last = now;
            if calm >= QUIET_SECONDS {
                return Ok(true);
            }
        }
        Ok(false)
    }

    async fn window(&self, length: Duration) -> Result<(u64, u64), String> {
        let start = self.written()?;
        tokio::time::sleep(length).await;
        Ok((start, self.written()?))
    }
}

/// Ein Fall der Matrix.
#[derive(Debug, Clone, Copy)]
pub struct Case {
    pub load: Load,
    pub variant: Variant,
    pub docs: u64,
    pub value_bytes: usize,
    pub group: u64,
    pub window: Duration,
}

/// Ergebnis eines Durchgangs.
#[derive(Debug, Serialize)]
pub struct Run {
    pub payload_bytes: u64,
    pub seconds: f64,
    pub csg_files: u64,
    #[serde(flatten)]
    pub verdict: Verdict,
}

/// Alle Wiederholungen eines Falls; Median und Spannweite nur, wenn jede gültig ist.
#[derive(Debug, Serialize)]
pub struct CaseReport {
    pub load: Load,
    pub variant: Variant,
    pub docs: u64,
    pub value_bytes: usize,
    pub group: u64,
    pub device: String,
    pub valid: bool,
    pub wa_median_obergrenze: Option<f64>,
    pub wa_min: Option<f64>,
    pub wa_max: Option<f64>,
    pub runs: Vec<Run>,
}

/// Median, Minimum und Maximum; `None` ohne Werte.
#[must_use]
pub fn median_min_max(values: &[f64]) -> Option<(f64, f64, f64)> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mid = sorted.len() / 2;
    let upper = *sorted.get(mid)?;
    let median = if sorted.len() % 2 == 0 {
        f64::midpoint(*sorted.get(mid.checked_sub(1)?)?, upper)
    } else {
        upper
    };
    Some((median, *sorted.first()?, *sorted.last()?))
}

/// Zählt die `CSG2`-Dateien unter `dir`.
fn csg_files(dir: &Path) -> Result<u64, String> {
    let mut count = 0u64;
    for entry in std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let path = entry.map_err(|e| format!("{}: {e}", dir.display()))?.path();
        if path.is_dir() {
            count = count.saturating_add(csg_files(&path)?);
        } else if path.extension().is_some_and(|e| e == "csg") {
            count = count.saturating_add(1);
        }
    }
    Ok(count)
}

/// Passt die Zahl der `CSG2`-Dateien zur erwarteten Variante?
#[must_use]
pub fn check_variant(load: Load, variant: Variant, csg_files: u64) -> Option<String> {
    match (load, variant, csg_files) {
        (Load::Dokumente, Variant::Format8, 0) => {
            Some("format8 ohne CSG2-Datei: Store mit Probe-Feature gebaut?".into())
        }
        (_, Variant::SstOnly, n) if n > 0 => Some(format!(
            "sst-only, aber {n} CSG2-Dateien: Feature `exp1-sst-only-probe` fehlt"
        )),
        _ => None,
    }
}

/// Zufallswörter aus einem Vorrat von 5000, damit der Textindex realistisch viele Terme sieht.
fn doc_text(rng: &mut StdRng) -> String {
    let mut text = String::with_capacity(DOC_TEXT_BYTES + 8);
    while text.len() < DOC_TEXT_BYTES {
        text.push_str(&format!("w{:04} ", rng.gen_range(0..5000u32)));
    }
    text.truncate(DOC_TEXT_BYTES);
    text
}

/// Schreibt die Dokumente und schließt die Engine (der Abschluss leert die `MemTable`).
pub(crate) async fn write_documents(
    store: BenchStore,
    docs: u64,
    group: u64,
) -> Result<u64, String> {
    let mut rng = StdRng::seed_from_u64(1060);
    let mut payload = 0u64;
    let mut batch = Vec::new();
    for n in 0..docs {
        let key = format!("k{n:012}");
        let vector: Vec<f32> = (0..DOC_DIM).map(|_| rng.gen_range(-1.0..1.0)).collect();
        let text = doc_text(&mut rng);
        payload = payload.saturating_add((key.len() + text.len() + DOC_DIM * 4) as u64);
        batch.push((key, vector, text));
        if batch.len() as u64 >= group || n + 1 == docs {
            store
                .insert_batch(&batch)
                .await
                .map_err(|e| format!("insert: {e}"))?;
            batch.clear();
        }
    }
    store.close().await.map_err(|e| format!("close: {e}"))?;
    Ok(payload)
}

async fn run_once(data_dir: &Path, device: &Device, case: Case) -> Result<Run, String> {
    let dir = tempfile::TempDir::new_in(data_dir).map_err(|e| format!("TempDir: {e}"))?;
    enum Open {
        Documents(Box<BenchStore>),
        Kv(Box<contextra_store::LsmStorage>),
    }
    let open = match case.load {
        Load::Dokumente => {
            let dim = u32::try_from(DOC_DIM).map_err(|e| format!("Dimension: {e}"))?;
            let store = BenchStore::open(dir.path(), "block_io", dim)
                .await
                .map_err(|e| format!("Engine öffnen: {e}"))?;
            Open::Documents(Box::new(store))
        }
        Load::Kv => Open::Kv(Box::new(open_store(dir.path()).await?)),
    };
    let swap_start = swap_pages()?;
    let calm_start = device.settle(dir.path()).await?;
    let before = device.window(case.window).await?;

    let start = device.written()?;
    #[allow(clippy::disallowed_methods)] // Benchmark misst Wandzeit
    let clock = Instant::now();
    let payload = match open {
        Open::Documents(store) => write_documents(*store, case.docs, case.group).await?,
        Open::Kv(db) => write_records(&db, case.docs, case.value_bytes, case.group).await?,
    };
    let calm_end = device.settle(dir.path()).await?;
    let end = device.written()?;
    let run_duration = clock.elapsed();

    let after = device.window(case.window).await?;
    let mut verdict = judge(&Evidence {
        payload_bytes: payload,
        before,
        run: (start, end),
        after,
        window: case.window,
        run_duration,
        swap_pages: swap_pages()?.saturating_sub(swap_start),
    });
    if !(calm_start && calm_end) {
        verdict
            .invalid
            .push(format!("Gerät nach {QUIET_TIMEOUT_S} s nicht ruhig"));
    }
    let csg_files = csg_files(dir.path())?;
    verdict
        .invalid
        .extend(check_variant(case.load, case.variant, csg_files));
    Ok(Run {
        payload_bytes: payload,
        seconds: run_duration.as_secs_f64(),
        csg_files,
        verdict,
    })
}

/// Führt `repeats` Durchgänge eines Falls aus.
///
/// # Errors
///
/// Store-, Geräte- oder Zählerfehler. Ungültige Läufe sind kein Fehler, sondern `valid = false`.
pub async fn run_case(
    data_dir: &Path,
    device: &Device,
    case: Case,
    repeats: u32,
) -> Result<CaseReport, String> {
    let mut runs = Vec::new();
    for _ in 0..repeats {
        runs.push(run_once(data_dir, device, case).await?);
    }
    let valid = !runs.is_empty() && runs.iter().all(|r| r.verdict.invalid.is_empty());
    let values: Vec<f64> = runs
        .iter()
        .map(|r| r.verdict.wa_device_obergrenze)
        .collect();
    let stats = if valid { median_min_max(&values) } else { None };
    Ok(CaseReport {
        load: case.load,
        variant: case.variant,
        docs: case.docs,
        value_bytes: case.value_bytes,
        group: case.group,
        device: device.name.clone(),
        valid,
        wa_median_obergrenze: stats.map(|s| s.0),
        wa_min: stats.map(|s| s.1),
        wa_max: stats.map(|s| s.2),
        runs,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // Testcode
mod tests {
    use super::*;

    fn quiet() -> Evidence {
        Evidence {
            payload_bytes: 1_000_000,
            before: (0, 0),
            run: (100, 3_000_100),
            after: (5, 5),
            window: Duration::from_secs(6),
            run_duration: Duration::from_secs(20),
            swap_pages: 0,
        }
    }

    fn reasons(e: Evidence) -> String {
        judge(&e).invalid.join("; ")
    }

    #[test]
    fn ruhiger_lauf_ist_gueltig_und_obergrenze() {
        let v = judge(&quiet());
        assert!(v.invalid.is_empty(), "{:?}", v.invalid);
        assert!((v.wa_device_obergrenze - 3.0).abs() < 1e-9);
    }

    #[test]
    fn zaehler_rueckwaerts_ist_ungueltig() {
        for e in [
            Evidence {
                run: (10, 5),
                ..quiet()
            },
            Evidence {
                before: (10, 5),
                ..quiet()
            },
            Evidence {
                after: (10, 5),
                ..quiet()
            },
        ] {
            assert!(reasons(e).contains("rückwärts"));
        }
    }

    #[test]
    fn hohe_oder_schwankende_fremdlast_ist_ungueltig() {
        // 6000 B in 6 s sind 1000 B/s, in 20 s 20 kB: unter 5 % von 1 MB.
        let low = Evidence {
            before: (0, 6000),
            after: (0, 6000),
            ..quiet()
        };
        assert!(reasons(low).is_empty());
        let high = Evidence {
            before: (0, 60_000),
            after: (0, 60_000),
            ..quiet()
        };
        assert!(reasons(high).contains("zu hoch"));
        let uneven = Evidence {
            payload_bytes: 100_000_000,
            run: (0, 300_000_000),
            after: (0, 600_000),
            ..quiet()
        };
        assert!(reasons(uneven).contains("unterscheiden"));
    }

    #[test]
    fn swap_und_fehlender_page_cache_sind_ungueltig() {
        let swap = Evidence {
            swap_pages: 1,
            ..quiet()
        };
        assert!(reasons(swap).contains("Swap"));
        let short = Evidence {
            run: (0, 10),
            ..quiet()
        };
        assert!(reasons(short).contains("kleiner als die Nutzlast"));
    }

    #[test]
    fn swapzaehler_werden_gelesen() {
        assert_eq!(parse_swap_pages("a 1\npswpin 2\npswpout 3\n"), Ok(5));
        assert!(parse_swap_pages("pswpin 2\n").is_err());
        assert!(parse_swap_pages("pswpin x\npswpout 1\n").is_err());
    }

    #[test]
    fn partition_wird_auf_elterngeraet_abgebildet() {
        let sys = tempfile::tempdir().unwrap();
        let disk = sys.path().join("devices/nvme/nvme0n1");
        let part = disk.join("nvme0n1p2");
        std::fs::create_dir_all(&part).unwrap();
        std::fs::write(part.join("partition"), "2").unwrap();
        let links = sys.path().join("dev/block");
        std::fs::create_dir_all(&links).unwrap();
        std::os::unix::fs::symlink(&part, links.join("259:2")).unwrap();
        std::os::unix::fs::symlink(&disk, links.join("259:0")).unwrap();
        let want = std::fs::canonicalize(&disk).unwrap();
        for minor in [0, 2] {
            assert_eq!(parent_device_dir(sys.path(), 259, minor).unwrap(), want);
        }
        // Major 0 (tmpfs, btrfs) hat keinen Eintrag.
        assert!(parent_device_dir(sys.path(), 0, 25)
            .unwrap_err()
            .contains("kein Blockgerät"));
    }

    #[test]
    fn median_und_spannweite() {
        assert_eq!(median_min_max(&[3.0, 1.0, 2.0]), Some((2.0, 1.0, 3.0)));
        assert_eq!(median_min_max(&[4.0, 1.0, 2.0, 3.0]), Some((2.5, 1.0, 4.0)));
        assert_eq!(median_min_max(&[]), None);
    }

    #[test]
    fn variante_wird_an_den_dateien_geprueft() {
        assert!(check_variant(Load::Dokumente, Variant::Format8, 0).is_some());
        assert!(check_variant(Load::Dokumente, Variant::Format8, 3).is_none());
        assert!(check_variant(Load::Dokumente, Variant::SstOnly, 1).is_some());
        assert!(check_variant(Load::Dokumente, Variant::SstOnly, 0).is_none());
        assert!(check_variant(Load::Kv, Variant::Format8, 0).is_none());
    }

    #[tokio::test]
    async fn dokumentlast_erzeugt_csg2_segmente() {
        let dir = tempfile::tempdir().unwrap();
        let store = BenchStore::open(dir.path(), "block_io", u32::try_from(DOC_DIM).unwrap())
            .await
            .unwrap();
        let payload = write_documents(store, 20, 16).await.unwrap();
        assert_eq!(payload, 20 * (13 + 2806));
        assert!(csg_files(dir.path()).unwrap() > 0);
    }
}
