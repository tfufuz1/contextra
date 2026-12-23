//! Zählt, welche Dateiart wie viel schreibt (`B-584` Nr. 1), statt am Gerät zu messen.
//!
//! Ein umhüllendes [`Vfs`] summiert Schreibbytes und Sync-Aufrufe je Dateiart. Je Sync-Abschnitt
//! zählt jede berührte 4-KiB-Seite einer Datei einmal, so wie sie auf das Gerät ginge.
//! Unabhängig von Fremdlast und Swap; Journal und Metadaten des Dateisystems fehlen darin.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use contextra_ports::{FsClass, Result, VerifiedVia, Vfs, VfsFile, VfsOpenOptions};
use contextra_store::{LsmConfig, RealFs, StoreEnv, StoreIo};
use serde::Serialize;

use crate::block_io::{open_store_with, write_records, GROUPS, VALUE_SIZES};
use crate::block_io_geraet::{write_documents, Load, DOC_DIM};
use crate::engine_harness::BenchStore;

const PAGE: u64 = 4096;

/// Dateiart, nach Namen bestimmt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    WalVorabnullung,
    WalNutzdaten,
    SstFlush,
    SstVerdichtung,
    SstSonstige,
    Manifest,
    KatalogSnapshot,
    Csg2,
    Hnsw,
    Reserve,
    Sonstiges,
}

/// Art einer Datei; `zero` unterscheidet nur beim WAL Vorabnullung von Nutzdaten.
/// Temp-Namen (`.{ziel}.{pid}.{n}.tmp`) enthalten das Ziel und zählen dazu.
#[must_use]
pub fn kind_of(path: &Path, zero: bool) -> Kind {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy())
        .unwrap_or_default();
    if name.contains(".wal") {
        if zero {
            Kind::WalVorabnullung
        } else {
            Kind::WalNutzdaten
        }
    } else if name.contains(".stage.sst") {
        Kind::SstSonstige
    } else if name.contains("sst-compact-") {
        Kind::SstVerdichtung
    } else if name.contains(".sst") {
        Kind::SstFlush
    } else if name.contains("MANIFEST") {
        Kind::Manifest
    } else if name.contains("actor_state-") {
        Kind::KatalogSnapshot
    } else if name.contains(".csg") {
        Kind::Csg2
    } else if name.contains("hnsw-") {
        Kind::Hnsw
    } else if name.contains("RESERVE") {
        Kind::Reserve
    } else {
        Kind::Sonstiges
    }
}

/// Summen einer Dateiart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Totals {
    /// An `write_at`/`write_atomic` übergebene Bytes.
    pub bytes: u64,
    /// Auf 4-KiB-Seiten je Sync-Abschnitt gerundet.
    pub page_bytes: u64,
    pub syncs: u64,
    /// `fallocate`, schreibt keine Daten.
    pub preallocated_bytes: u64,
}

#[derive(Default)]
struct Counts {
    totals: BTreeMap<Kind, Totals>,
    /// Seit dem letzten Sync berührte Seiten je Datei; `true`, wenn sie Nicht-Nullen trägt.
    dirty: BTreeMap<PathBuf, BTreeMap<u64, bool>>,
    seen: BTreeSet<PathBuf>,
    dir_syncs: u64,
}

impl Counts {
    fn entry(&mut self, path: &Path, zero: bool) -> &mut Totals {
        self.totals.entry(kind_of(path, zero)).or_default()
    }

    fn write(&mut self, path: &Path, data: &[u8], offset: u64) {
        if data.is_empty() {
            return;
        }
        let zero = data.iter().all(|b| *b == 0);
        let len = data.len() as u64;
        let total = self.entry(path, zero);
        total.bytes = total.bytes.saturating_add(len);
        self.seen.insert(path.to_path_buf());
        let pages = self.dirty.entry(path.to_path_buf()).or_default();
        for page in offset / PAGE..=offset.saturating_add(len - 1) / PAGE {
            *pages.entry(page).or_insert(false) |= !zero;
        }
    }

    /// Bucht die offenen Seiten einer Datei und liefert, ob Nutzdaten darunter waren.
    fn settle(&mut self, path: &Path) -> bool {
        let pages = self.dirty.remove(path).unwrap_or_default();
        let data = pages.values().filter(|d| **d).count() as u64;
        let zeros = pages.len() as u64 - data;
        for (count, zero) in [(data, false), (zeros, true)] {
            if count > 0 {
                let total = self.entry(path, zero);
                total.page_bytes = total.page_bytes.saturating_add(count * PAGE);
            }
        }
        data > 0
    }

    fn sync(&mut self, path: &Path) {
        let data = self.settle(path);
        let total = self.entry(path, !data);
        total.syncs = total.syncs.saturating_add(1);
    }

    fn atomic(&mut self, path: &Path, len: u64) {
        let total = self.entry(path, false);
        total.bytes = total.bytes.saturating_add(len);
        total.page_bytes = total.page_bytes.saturating_add(len.div_ceil(PAGE) * PAGE);
        total.syncs = total.syncs.saturating_add(1);
        self.dir_syncs = self.dir_syncs.saturating_add(1);
        self.seen.insert(path.to_path_buf());
    }

    /// Verwirft Zähler, behält die Liste bekannter Dateien.
    fn reset(&mut self) {
        self.totals.clear();
        self.dirty.clear();
        self.dir_syncs = 0;
    }

    /// Nie synchronisierte Seiten schreibt der Kernel trotzdem zurück.
    fn settle_all(&mut self) {
        let paths: Vec<PathBuf> = self.dirty.keys().cloned().collect();
        for path in paths {
            self.settle(&path);
        }
    }
}

type Shared = Arc<Mutex<Counts>>;

fn lock(counts: &Shared) -> MutexGuard<'_, Counts> {
    counts.lock().unwrap_or_else(PoisonError::into_inner)
}

struct CountingFile {
    inner: Box<dyn VfsFile>,
    path: PathBuf,
    counts: Shared,
}

impl CountingFile {
    fn counted(&self, buf: &[u8], offset: u64, written: usize) -> usize {
        if let Some(data) = buf.get(..written) {
            lock(&self.counts).write(&self.path, data, offset);
        }
        written
    }
}

impl VfsFile for CountingFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        self.inner.read_at(buf, offset)
    }
    fn read_verified(&self, offset: u64, len: usize) -> std::io::Result<(Vec<u8>, VerifiedVia)> {
        self.inner.read_verified(offset, len)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        let n = self.inner.write_at(buf, offset)?;
        Ok(self.counted(buf, offset, n))
    }
    fn write_at_dontcache(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        let n = self.inner.write_at_dontcache(buf, offset)?;
        Ok(self.counted(buf, offset, n))
    }
    fn advise_dontneed(&self, offset: u64, len: u64) -> std::io::Result<()> {
        self.inner.advise_dontneed(offset, len)
    }
    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.inner.set_len(len)
    }
    fn len(&self) -> std::io::Result<u64> {
        self.inner.len()
    }
    fn sync_data(&self) -> std::io::Result<()> {
        self.inner.sync_data()?;
        lock(&self.counts).sync(&self.path);
        Ok(())
    }
    fn sync_all(&self) -> std::io::Result<()> {
        self.inner.sync_all()?;
        lock(&self.counts).sync(&self.path);
        Ok(())
    }
    fn preallocate(&self, offset: u64, len: u64) -> std::io::Result<()> {
        self.inner.preallocate(offset, len)?;
        let mut counts = lock(&self.counts);
        let total = counts.entry(&self.path, true);
        total.preallocated_bytes = total.preallocated_bytes.saturating_add(len);
        Ok(())
    }
}

struct CountingVfs {
    inner: RealFs,
    counts: Shared,
}

impl Vfs for CountingVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let inner = self.inner.open(path, opts)?;
        if opts.truncate {
            lock(&self.counts).dirty.remove(path);
        }
        Ok(Box::new(CountingFile {
            inner,
            path: path.to_path_buf(),
            counts: Arc::clone(&self.counts),
        }))
    }
    fn open_direct(&self, path: &Path) -> Result<Box<dyn VfsFile>> {
        self.inner.open_direct(path)
    }
    fn advise_dontneed(&self, file: &dyn VfsFile, offset: u64, len: u64) {
        self.inner.advise_dontneed(file, offset, len);
    }
    fn advise_random(&self, file: &dyn VfsFile) {
        self.inner.advise_random(file);
    }
    fn fs_class(&self, path: &Path) -> Result<FsClass> {
        self.inner.fs_class(path)
    }
    fn open_sealed_source(&self, path: &Path) -> Result<Option<std::fs::File>> {
        self.inner.open_sealed_source(path)
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        self.inner.read(path)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.inner.write_atomic(path, data)?;
        lock(&self.counts).atomic(path, data.len() as u64);
        Ok(())
    }
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.inner.write_atomic_private(path, data)?;
        lock(&self.counts).atomic(path, data.len() as u64);
        Ok(())
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        self.inner.create_dir_all(path)
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        self.inner.remove_file(path)?;
        // Vor dem Löschen nie synchronisierte Seiten zählen trotzdem: Obergrenze.
        lock(&self.counts).settle(path);
        Ok(())
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        self.inner.rename(from, to)?;
        let mut counts = lock(&self.counts);
        if let Some(pages) = counts.dirty.remove(from) {
            counts.dirty.insert(to.to_path_buf(), pages);
        }
        if counts.seen.remove(from) {
            counts.seen.insert(to.to_path_buf());
        }
        Ok(())
    }
    fn exists(&self, path: &Path) -> Result<bool> {
        self.inner.exists(path)
    }
    fn len(&self, path: &Path) -> Result<u64> {
        self.inner.len(path)
    }
    fn link_count(&self, path: &Path) -> Result<Option<u64>> {
        self.inner.link_count(path)
    }
    fn set_readonly(&self, path: &Path) -> Result<()> {
        self.inner.set_readonly(path)
    }
    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        self.inner.list_dir(path)
    }
    fn sync_dir(&self, path: &Path) -> Result<()> {
        self.inner.sync_dir(path)?;
        let mut counts = lock(&self.counts);
        counts.dir_syncs = counts.dir_syncs.saturating_add(1);
        Ok(())
    }
}

/// Anteil einer Dateiart, bezogen auf die Nutzlast.
#[derive(Debug, Serialize)]
pub struct Share {
    pub kind: Kind,
    #[serde(flatten)]
    pub totals: Totals,
    pub wa: f64,
}

/// Ergebnis eines Falls.
#[derive(Debug, Serialize)]
pub struct ShareReport {
    pub load: Load,
    pub docs: u64,
    pub value_bytes: usize,
    pub group: u64,
    pub payload_bytes: u64,
    pub wa_total: f64,
    pub dir_syncs: u64,
    pub shares: Vec<Share>,
    /// Nicht leere Dateien, die nie über das `Vfs` geschrieben wurden.
    pub bypassing_vfs: Vec<String>,
}

fn unseen(dir: &Path, seen: &BTreeSet<PathBuf>, out: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            unseen(&path, seen, out)?;
        } else if entry.metadata()?.len() > 0 && !seen.contains(&path) {
            out.push(path.display().to_string());
        }
    }
    Ok(())
}

#[allow(clippy::cast_precision_loss)] // Messwerte < 2^52
async fn run_case(
    data_dir: &Path,
    load: Load,
    docs: u64,
    value_bytes: usize,
    group: u64,
) -> std::result::Result<ShareReport, String> {
    let dir = tempfile::TempDir::new_in(data_dir).map_err(|e| format!("TempDir: {e}"))?;
    let counts: Shared = Arc::default();
    let env = StoreEnv::with_io(StoreIo::new(Arc::new(CountingVfs {
        inner: RealFs,
        counts: Arc::clone(&counts),
    })));
    // Öffnen und Anlegen zählen nicht mit.
    let payload = match load {
        Load::Dokumente => {
            let dim = u32::try_from(DOC_DIM).map_err(|e| format!("Dimension: {e}"))?;
            let config = LsmConfig {
                path: dir.path().to_path_buf(),
                env,
                ..LsmConfig::default()
            };
            let store = BenchStore::open_with_config(config, "block_io", dim)
                .await
                .map_err(|e| format!("Engine öffnen: {e}"))?;
            lock(&counts).reset();
            write_documents(store, docs, group).await?
        }
        Load::Kv => {
            let db = open_store_with(dir.path(), env).await?;
            lock(&counts).reset();
            write_records(&db, docs, value_bytes, group).await?
        }
    };
    if payload == 0 {
        return Err("keine Nutzlast".into());
    }
    let mut counts = lock(&counts);
    counts.settle_all();
    let mut bypassing_vfs = Vec::new();
    unseen(dir.path(), &counts.seen, &mut bypassing_vfs)
        .map_err(|e| format!("{}: {e}", dir.path().display()))?;
    let shares: Vec<Share> = counts
        .totals
        .iter()
        .map(|(kind, totals)| Share {
            kind: *kind,
            totals: *totals,
            wa: totals.page_bytes as f64 / payload as f64,
        })
        .collect();
    Ok(ShareReport {
        load,
        docs,
        value_bytes,
        group,
        payload_bytes: payload,
        wa_total: shares.iter().map(|s| s.wa).sum(),
        dir_syncs: counts.dir_syncs,
        shares,
        bypassing_vfs,
    })
}

/// Alle Fälle einer Lastart (Gruppen 1 und 16).
///
/// # Errors
///
/// Store- oder Dateifehler.
pub async fn run(
    data_dir: &Path,
    load: Load,
    docs: u64,
) -> std::result::Result<Vec<ShareReport>, String> {
    crate::r1::require_real_fsync_in(data_dir)?;
    let value_sizes: &[usize] = match load {
        Load::Dokumente => &[2806],
        Load::Kv => &VALUE_SIZES,
    };
    let mut reports = Vec::new();
    for &value_bytes in value_sizes {
        for group in GROUPS {
            reports.push(run_case(data_dir, load, docs, value_bytes, group).await?);
        }
    }
    Ok(reports)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)] // Testcode
mod tests {
    use super::*;

    #[test]
    fn dateiarten_nach_namen() {
        for (name, zero, want) in [
            ("wal_000001.wal", true, Kind::WalVorabnullung),
            ("wal_000001.wal", false, Kind::WalNutzdaten),
            ("sst-00000000000000000001-000000.sst", false, Kind::SstFlush),
            (
                "sst-compact-00000000000000000001-0000.sst",
                false,
                Kind::SstVerdichtung,
            ),
            ("sst-1-000000.stage.sst", false, Kind::SstSonstige),
            (".MANIFEST.1.2.tmp", false, Kind::Manifest),
            ("actor_state-1.bin", false, Kind::KatalogSnapshot),
            ("vec-t1.csg", false, Kind::Csg2),
            ("journal.log", false, Kind::Sonstiges),
        ] {
            assert_eq!(kind_of(Path::new(name), zero), want, "{name}");
        }
    }

    #[test]
    fn seiten_werden_je_sync_abschnitt_gezaehlt() {
        let mut c = Counts::default();
        let wal = Path::new("wal_000001.wal");
        c.write(wal, &[0; 8192], 0);
        c.sync(wal);
        // Zwei kleine Frames auf derselben Seite: je Sync-Abschnitt eine Seite.
        c.write(wal, &[1; 100], 0);
        c.sync(wal);
        c.write(wal, &[1; 100], 100);
        c.sync(wal);
        let zero = c.totals[&Kind::WalVorabnullung];
        let data = c.totals[&Kind::WalNutzdaten];
        assert_eq!((zero.page_bytes, zero.syncs), (8192, 1));
        assert_eq!((data.bytes, data.page_bytes, data.syncs), (200, 8192, 2));
    }

    #[tokio::test]
    async fn kein_schreibweg_laeuft_am_vfs_vorbei() {
        let dir = tempfile::tempdir().unwrap();
        let report = run_case(dir.path(), Load::Dokumente, 20, 2806, 16)
            .await
            .unwrap();
        assert!(
            report.bypassing_vfs.is_empty(),
            "{:?}",
            report.bypassing_vfs
        );
        for kind in [Kind::WalNutzdaten, Kind::SstFlush, Kind::Csg2] {
            assert!(report.shares.iter().any(|s| s.kind == kind), "{kind:?}");
        }
    }
}
