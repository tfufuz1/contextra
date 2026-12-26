//! Atomare Pending-Delete-Liste für sichere Datei-Entsorgung (§8, WP-4.1).
//!
//! Persistiert zu löschende Pfade vor dem `remove_file` über `StoreIo::write_atomic`,
//! sodass Crashs zwischen Commit und Unlink/Sync beim nächsten Boot bereinigt werden.
//!
//! Invarianten: Ein Eintrag verlässt die Liste erst nach `remove_file` und erfolgreichem
//! `sync_dir` (oder wenn das Manifest die Datei noch referenziert). Solange sie nicht leer ist,
//! gibt es kein Siegel.

use crate::erasure::journal::ByteReader;
use crate::io_seam::StoreIo;
use contextra_types::{ContextraError, ErasureError, ErasureIoStage, PendingListDefect};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

const PDL_MAGIC: &[u8; 8] = b"CTXPDL01";
const PDL_MAGIC_V2: &[u8; 8] = b"CTXPDL02";
use crate::erasure::pending_signal::PendingSignal;
use crate::file_lease::{FileLeaseRegistry, LeaseCheck};
use crate::lsm::ranked_mutex::{LockScope, RankedMutex, RANK_PENDING_DEL, RANK_PENDING_IO};

const PDL_FILE_NAME: &str = "pending-delete.list";

/// Verwaltet die durabel persistierte Liste ausstehender Dateilöschungen.
///
/// Klone teilen sich den Zustand. Datei-I/O läuft nur auf Blocking-Threads und nie unter
/// `state`; `io_lock` ordnet die Schreiber der Liste.
#[derive(Clone)]
pub(crate) struct PendingDelete {
    io: StoreIo,
    data_dir: PathBuf,
    list_path: PathBuf,
    state: Arc<RankedMutex<PendingState, RANK_PENDING_DEL>>,
    io_lock: Arc<RankedMutex<(), RANK_PENDING_IO>>,
    signal: Arc<PendingSignal>,
    retry_limit: u32,
    /// Sicherungs-Leases (`W-90`): geleaste Pfade bleiben ausstehend.
    leases: Arc<FileLeaseRegistry>,
    /// P1 Stufe 2: Manifest-Referenz, um noch referenzierte Dateien vor `remove_file` zu schützen.
    manifest: Arc<OnceLock<crate::manifest::Manifest>>,
    /// Entfernte Dateien, die weitere Namen (Hardlinks) hatten (`D-222` Nr. 6, `B-579`).
    /// Durabel im `CTXPDL02`-Header von `pending-delete.list` persistiert, sodass ein Absturz
    /// zwischen `unlink` und `seal` die Ausnahme `ExternalHardlink` niemals verliert.
    hardlinked: Arc<AtomicU32>,
    /// Seit dem Öffnen gescheiterte `sync_dir` nach Entfernungen (`OpenReport`).
    sync_failures: Arc<AtomicU32>,
}

fn lock_error(e: ContextraError) -> ErasureError {
    ErasureError::Io(e.to_string())
}

async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, ErasureError> + Send + 'static,
) -> Result<T, ErasureError> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ErasureError::Io(format!("pending-delete task: {e}")))?
}

struct PendingState {
    /// Relative Pfade (relativ zu `data_dir`).
    entries: BTreeSet<String>,
    retries: u32,
}

/// Untergrenze des Wiederholungsabstands nach einem Fehlversuch (`B-55c`).
const BACKOFF_BASE_MS: u64 = 100;
/// Obergrenze des Wiederholungsabstands (`B-55c`).
const BACKOFF_MAX_MS: u64 = 60_000;
/// Obergrenze des Abstands, in dem auf die Freigabe einer Sicherungs-Lease geprüft wird.
const LEASE_POLL_MAX_MS: u64 = 2_000;

/// Exponentieller Wiederholungsabstand: `100 ms · 2^(retries-1)`, gedeckelt auf 60 s.
/// `0` Fehlversuche ergeben keinen Abstand.
pub(crate) fn backoff_ms(retries: u32) -> u64 {
    if retries == 0 {
        return 0;
    }
    let shift = (retries - 1).min(20);
    BACKOFF_BASE_MS
        .saturating_mul(1u64 << shift)
        .min(BACKOFF_MAX_MS)
}

impl PendingDelete {
    fn is_safe_relative(path: &Path) -> bool {
        !path.as_os_str().is_empty()
            && !path.is_absolute()
            && path
                .components()
                .all(|component| matches!(component, std::path::Component::Normal(_)))
    }

    /// Öffnet oder initialisiert die Pending-Delete-Liste.
    pub async fn open(
        io: StoreIo,
        erasure_dir: &Path,
        data_dir: PathBuf,
        retry_limit: u32,
    ) -> Result<Self, ErasureError> {
        io.create_dir_all(erasure_dir)
            .await
            .map_err(|e| ErasureError::from((ErasureIoStage::Scan, &e)))?;
        let list_path = erasure_dir.join(PDL_FILE_NAME);
        let (entries, hardlinked) = if io
            .exists(&list_path)
            .await
            .map_err(|e| ErasureError::from((ErasureIoStage::Scan, &e)))?
        {
            let bytes = io
                .read(&list_path)
                .await
                .map_err(|e| ErasureError::from((ErasureIoStage::Scan, &e)))?;
            Self::decode(&bytes)?
        } else {
            (BTreeSet::new(), 0)
        };
        Ok(Self {
            io,
            data_dir,
            list_path,
            state: Arc::new(RankedMutex::new(PendingState {
                entries,
                retries: 0,
            })),
            io_lock: Arc::new(RankedMutex::new(())),
            signal: Arc::new(PendingSignal::new()),
            retry_limit,
            leases: Arc::new(FileLeaseRegistry::new()),
            manifest: Arc::new(OnceLock::new()),
            hardlinked: Arc::new(AtomicU32::new(hardlinked)),
            sync_failures: Arc::new(AtomicU32::new(0)),
        })
    }

    /// Hinterlegt das Manifest für die Tiefenverteidigung in `drain_pending` (P1 Stufe 2).
    ///
    /// Ein zweites Manifest wird abgewiesen: Sonst prüfte der Abbau weiter gegen das erste.
    pub(crate) fn attach_manifest(
        &self,
        manifest: crate::manifest::Manifest,
    ) -> contextra_types::Result<()> {
        self.manifest.set(manifest).map_err(|_| {
            ContextraError::Internal("pending-delete: Manifest bereits gesetzt".into())
        })
    }

    /// Register der Sicherungs-Leases, das vor jedem Löschen geprüft wird (`W-90`).
    pub fn leases(&self) -> &Arc<FileLeaseRegistry> {
        &self.leases
    }

    /// Weck- und Stoppsignal des Aufräum-Arbeiters.
    pub(crate) fn signal(&self) -> &Arc<PendingSignal> {
        &self.signal
    }

    fn with_state<R>(&self, f: impl FnOnce(&mut PendingState) -> R) -> Result<R, ErasureError> {
        LockScope::with_root(|root| f(&mut self.state.lock(root))).map_err(lock_error)
    }

    /// Schnappschuss der aktuell ausstehenden relativen Pfade.
    pub(crate) async fn snapshot_entries(&self) -> Result<BTreeSet<String>, ErasureError> {
        self.with_state(|st| st.entries.clone())
    }

    fn to_absolute(&self, relative: &str) -> PathBuf {
        self.data_dir.join(relative)
    }

    fn encode(entries: &BTreeSet<String>, hardlinked: u32) -> Result<Vec<u8>, ErasureError> {
        let mut buf = Vec::with_capacity(20 + entries.len() * 32);
        buf.extend_from_slice(PDL_MAGIC_V2);
        buf.extend_from_slice(&hardlinked.to_le_bytes());
        let n = u32::try_from(entries.len())
            .map_err(|_| ErasureError::InvalidTarget("pending-delete list too large"))?;
        buf.extend_from_slice(&n.to_le_bytes());
        for entry in entries {
            let b = entry.as_bytes();
            let len = u16::try_from(b.len())
                .map_err(|_| ErasureError::InvalidTarget("pending-delete path > 64 KiB"))?;
            buf.extend_from_slice(&len.to_le_bytes());
            buf.extend_from_slice(b);
        }
        let crc = crc32fast::hash(&buf);
        buf.extend_from_slice(&crc.to_le_bytes());
        Ok(buf)
    }

    fn decode(bytes: &[u8]) -> Result<(BTreeSet<String>, u32), ErasureError> {
        if bytes.is_empty() {
            return Ok((BTreeSet::new(), 0));
        }
        if bytes.len() < 16 {
            return Err(ErasureError::PendingListCorrupt(
                PendingListDefect::Truncated,
            ));
        }
        let is_v2 = match bytes.get(..8) {
            Some(magic) if magic == PDL_MAGIC.as_slice() => false,
            Some(magic) if magic == PDL_MAGIC_V2.as_slice() => {
                if bytes.len() < 20 {
                    return Err(ErasureError::PendingListCorrupt(
                        PendingListDefect::Truncated,
                    ));
                }
                true
            }
            _ => {
                return Err(ErasureError::PendingListCorrupt(
                    PendingListDefect::BadMagic,
                ));
            }
        };
        let payload_end = bytes.len() - 4;
        let payload = bytes
            .get(..payload_end)
            .ok_or(ErasureError::PendingListCorrupt(
                PendingListDefect::InvalidPayload,
            ))?;
        let crc_bytes: [u8; 4] = bytes
            .get(payload_end..)
            .and_then(|s| s.first_chunk().copied())
            .ok_or(ErasureError::PendingListCorrupt(
                PendingListDefect::MissingCrc,
            ))?;
        let expected_crc = u32::from_le_bytes(crc_bytes);
        if crc32fast::hash(payload) != expected_crc {
            return Err(ErasureError::PendingListCorrupt(
                PendingListDefect::CrcMismatch,
            ));
        }

        let mut r = ByteReader::new(payload.get(8..).ok_or(ErasureError::PendingListCorrupt(
            PendingListDefect::HeaderError,
        ))?);
        let hardlinked = if is_v2 { r.read_u32()? } else { 0 };
        let n = r.read_u32()? as usize;
        let mut set = BTreeSet::new();
        for _ in 0..n {
            let len = r.read_u16()? as usize;
            let pbytes = r.read_bytes(len)?;
            let s = std::str::from_utf8(pbytes)
                .map_err(|_| ErasureError::PendingListCorrupt(PendingListDefect::InvalidUtf8))?;
            let path = Path::new(s);
            if !Self::is_safe_relative(path) {
                return Err(ErasureError::PendingListCorrupt(
                    PendingListDefect::UnsafePath,
                ));
            }
            set.insert(s.to_string());
        }
        if !r.is_empty() {
            return Err(ErasureError::PendingListCorrupt(
                PendingListDefect::TrailingBytes,
            ));
        }
        Ok((set, hardlinked))
    }

    /// Fügt Pfade atomar zur Liste hinzu, löscht sie physisch, synchronisiert das Verzeichnis
    /// und entfernt erledigte Pfade wieder aus der Liste (§8).
    pub async fn remove_after_commit(&self, paths: &[PathBuf]) -> Result<u32, ErasureError> {
        if paths.is_empty() {
            return Ok(0);
        }
        let mut relative_paths = Vec::with_capacity(paths.len());
        for path in paths {
            let relative = path.strip_prefix(&self.data_dir).map_err(|_| {
                ErasureError::InvalidTarget(
                    "pending-delete path must reside inside the store data directory",
                )
            })?;
            if !Self::is_safe_relative(relative) {
                return Err(ErasureError::InvalidTarget(
                    "pending-delete path must be a safe relative path",
                ));
            }
            relative_paths.push(relative.to_string_lossy().into_owned());
        }
        let this = self.clone();
        blocking(move || this.persist_new(relative_paths)).await?;

        self.drain_pending().await
    }

    fn persist_new(&self, relative_paths: Vec<String>) -> Result<(), ErasureError> {
        LockScope::with_root(|root| {
            let mut io = self.io_lock.lock(root);
            let encoded = {
                let mut st = self.state.lock(io.scope_mut());
                st.entries.extend(relative_paths);
                Self::encode(&st.entries, self.hardlinked.load(Ordering::Acquire))?
            };
            self.write_list(&encoded)
        })
        .map_err(lock_error)?
    }

    /// Erhöht den persistenten Zähler für entfernte Dateien mit externen Hardlinks (`B-579`,
    /// `#A8`) und schreibt `pending-delete.list` atomar fort, bevor die Datei gelöscht wird.
    pub(crate) async fn record_external_hardlink(&self, count: u32) -> Result<(), ErasureError> {
        if count == 0 {
            return Ok(());
        }
        let this = self.clone();
        blocking(move || this.record_external_hardlink_blocking(count)).await
    }

    /// Blockierende Variante von [`Self::record_external_hardlink`] für synchrone Aufräumpfade.
    pub(crate) fn record_external_hardlink_blocking(&self, count: u32) -> Result<(), ErasureError> {
        if count == 0 {
            return Ok(());
        }
        LockScope::with_root(|root| {
            let mut io = self.io_lock.lock(root);
            self.record_external_hardlink_locked(count, io.scope_mut())
        })
        .map_err(lock_error)?
    }

    fn record_external_hardlink_locked(
        &self,
        count: u32,
        scope: &mut LockScope<RANK_PENDING_IO>,
    ) -> Result<(), ErasureError> {
        let next = self
            .hardlinked
            .load(Ordering::Acquire)
            .saturating_add(count);
        let encoded = {
            let st = self.state.lock(scope);
            Self::encode(&st.entries, next)?
        };
        self.write_list(&encoded)?;
        self.hardlinked.store(next, Ordering::Release);
        Ok(())
    }

    fn write_list(&self, encoded: &[u8]) -> Result<(), ErasureError> {
        self.io
            .write_atomic_blocking(&self.list_path, encoded)
            .map_err(|e| ErasureError::from((ErasureIoStage::Rewrite, &e)))
    }

    /// Wiederholt den Abbau, solange Fehlversuche (`retries > 0`) oder Leases Einträge übrig
    /// lassen (`B-55c`, Punkt 4), mit exponentiellem Abstand. `Ok(true)`, wenn die Liste leer
    /// ist, `Ok(false)` bei Stopp oder am Versuchslimit. Blockiert: nur auf eigenem Thread.
    ///
    /// # Fehler
    /// Fehler der Liste selbst (Schreiben der Liste) werden durchgereicht.
    fn retry_until_drained(&self) -> Result<bool, ErasureError> {
        let mut lease_waits = 0u32;
        loop {
            if self.signal.is_stopped().map_err(lock_error)? {
                return Ok(false);
            }
            let (outstanding, retries) =
                self.with_state(|st| (!st.entries.is_empty(), st.retries))?;
            if !outstanding {
                return Ok(true);
            }
            if retries >= self.retry_limit {
                return Ok(false);
            }
            if retries > 0 {
                let wait = std::time::Duration::from_millis(backoff_ms(retries));
                if !self.signal.sleep(wait).map_err(lock_error)? {
                    return Ok(false);
                }
            }
            self.drain_blocking()?;
            let (outstanding, retries) =
                self.with_state(|st| (!st.entries.is_empty(), st.retries))?;
            if outstanding && retries == 0 {
                // Nur noch Leases: Das Register meldet keine Freigabe, also mit wachsendem
                // Abstand nachsehen statt sich über das eigene Wecksignal im Kreis zu drehen.
                lease_waits = lease_waits.saturating_add(1);
                let wait = std::time::Duration::from_millis(
                    backoff_ms(lease_waits).min(LEASE_POLL_MAX_MS),
                );
                if !self.signal.sleep(wait).map_err(lock_error)? {
                    return Ok(false);
                }
            }
        }
    }

    /// Arbeiter: baut ab und wartet auf das nächste Wecken, bis [`PendingSignal::stop`] kommt.
    /// Blockiert: nur auf eigenem Thread.
    ///
    /// # Fehler
    /// Fehler beim Schreiben der Liste beenden den Arbeiter.
    pub(crate) fn run_worker(&self) -> Result<(), ErasureError> {
        loop {
            self.retry_until_drained()?;
            if !self.signal.wait_for_work().map_err(lock_error)? {
                return Ok(());
            }
        }
    }

    /// Anzahl der seit dem Öffnen entfernten Dateien mit weiteren Namen (`D-222` Nr. 6).
    pub(crate) fn hardlinked_removals(&self) -> u32 {
        self.hardlinked.load(Ordering::Acquire)
    }

    /// Zahl der seit dem Öffnen gescheiterten `sync_dir` nach Entfernungen.
    pub(crate) fn sync_failures(&self) -> u64 {
        u64::from(self.sync_failures.load(Ordering::Acquire))
    }

    /// Ob noch Einträge auf ihre Löschung warten (`seal` verweigert dann, WPS-06).
    pub async fn has_outstanding(&self) -> Result<bool, ErasureError> {
        self.with_state(|st| !st.entries.is_empty())
    }

    /// Anzahl der Pfade, die noch in der Liste stehen, also physisch oder per `sync_dir` nicht
    /// bestätigt entfernt sind (`E-02`).
    pub async fn count_outstanding(&self, paths: &[PathBuf]) -> Result<usize, ErasureError> {
        self.with_state(|st| {
            paths
                .iter()
                .filter(|p| {
                    p.strip_prefix(&self.data_dir)
                        .is_ok_and(|r| st.entries.contains(r.to_string_lossy().as_ref()))
                })
                .count()
        })
    }

    /// Ob einer der Pfade noch in der Liste steht, also physisch oder per `sync_dir` nicht
    /// bestätigt entfernt ist.
    #[cfg(test)]
    pub async fn any_outstanding(&self, paths: &[PathBuf]) -> Result<bool, ErasureError> {
        Ok(self.count_outstanding(paths).await? > 0)
    }

    /// Versucht, alle aktuell in der Liste stehenden Dateien physisch zu entfernen.
    pub async fn drain_pending(&self) -> Result<u32, ErasureError> {
        // Erst die Kandidaten, dann das Manifest: So ist jeder Kandidat älter als der Stand,
        // gegen den er geprüft wird, und kein später Eintrag gilt fälschlich als referenziert.
        let candidates = self.snapshot_entries().await?;
        if candidates.is_empty() {
            return Ok(0);
        }
        let referenced = self.manifest.get().map(|m| m.state().file_names());
        let this = self.clone();
        blocking(move || this.drain_candidates(&candidates, referenced.as_ref())).await
    }

    /// Baut die aktuelle Liste einmal ab und zählt, was davon stehen bleibt (`L-4`).
    ///
    /// Später hinzukommende Einträge zählen nicht: Sie gehören zu einer noch laufenden
    /// Verdichtung, die sie selbst abbaut.
    pub(crate) async fn drain_and_count_left(&self) -> Result<usize, ErasureError> {
        let candidates = self.snapshot_entries().await?;
        if candidates.is_empty() {
            return Ok(0);
        }
        self.drain_pending().await?;
        self.with_state(|st| candidates.intersection(&st.entries).count())
    }

    fn drain_blocking(&self) -> Result<u32, ErasureError> {
        let candidates = self.with_state(|st| st.entries.clone())?;
        if candidates.is_empty() {
            return Ok(0);
        }
        let referenced = self.manifest.get().map(|m| m.state().file_names());
        self.drain_candidates(&candidates, referenced.as_ref())
    }

    fn drain_candidates(
        &self,
        candidates: &BTreeSet<String>,
        referenced: Option<&BTreeSet<String>>,
    ) -> Result<u32, ErasureError> {
        LockScope::with_root(|root| {
            let mut io = self.io_lock.lock(root);
            self.drain_locked(candidates, referenced, io.scope_mut())
        })
        .map_err(lock_error)?
    }

    fn drain_locked(
        &self,
        candidates: &BTreeSet<String>,
        referenced: Option<&BTreeSet<String>>,
        scope: &mut LockScope<RANK_PENDING_IO>,
    ) -> Result<u32, ErasureError> {
        // Ein anderer Abbau kann Kandidaten inzwischen erledigt haben.
        let st = self.state.lock(scope);
        let snapshot: Vec<String> = candidates.intersection(&st.entries).cloned().collect();
        drop(st);
        if snapshot.is_empty() {
            return Ok(0);
        }

        let mut removed_rel = Vec::new();
        let mut skipped_referenced = Vec::new();
        let mut parents_to_sync = BTreeSet::new();
        let mut had_error = false;
        let mut had_lease_pending = false;

        for rel in &snapshot {
            let rel_name = Path::new(rel)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(rel.as_str());
            if referenced
                .as_ref()
                .is_some_and(|refs| refs.contains(rel) || refs.contains(rel_name))
            {
                tracing::error!(
                    path = %rel,
                    "P1 Stufe 2: pending-delete überspringt noch vom Manifest referenzierte Datei"
                );
                skipped_referenced.push(rel.clone());
                continue;
            }
            let full = self.to_absolute(rel);
            // `Pending { blocker: Lease }`: unter einer laufenden Sicherung nicht löschen,
            // zählt aber nicht als I/O-Fehler und eskaliert `retries` nicht (`B-56b`).
            if self.leases.check_erase(&full) == LeaseCheck::PendingBackupLease {
                had_lease_pending = true;
                continue;
            }
            // `D-222` Nr. 6 & `B-579` (`#A8`): Namenszahl vor dem Entfernen lesen und bei
            // `link_count > 1` VOR `remove_file` atomar in `pending-delete.list` persistieren,
            // damit ein Absturz zwischen Unlink und Siegel den Nachweis niemals verliert.
            let links = match self.io.vfs().link_count(&full) {
                Ok(links) => links,
                Err(e) => {
                    tracing::debug!(path = ?full, error = %e, "Namenszahl nicht lesbar");
                    None
                }
            };
            if links.is_some_and(|n| n > 1) {
                self.record_external_hardlink_locked(1, scope)?;
            }
            match self.io.remove_file_blocking(&full) {
                Ok(()) | Err(contextra_types::ContextraError::NotFound(_)) => {
                    removed_rel.push(rel.clone());
                    if let Some(parent) = full.parent() {
                        if !parent.as_os_str().is_empty() {
                            parents_to_sync.insert(parent.to_path_buf());
                        }
                    }
                }
                Err(e) => {
                    tracing::warn!(path = ?full, error = %e, "pending-delete remove_file failed; keeping entry");
                    had_error = true;
                }
            }
        }

        // F-04: Ein entfernter Eintrag gilt erst nach bestätigtem `sync_dir` seines Verzeichnisses
        // als erledigt. Sonst könnte ein Stromausfall die Datei samt Nutzdaten zurückbringen,
        // während die Liste sie schon als gelöscht führt.
        let mut failed_parents = BTreeSet::new();
        for parent in parents_to_sync {
            if let Err(e) = self.io.sync_dir_blocking(&parent) {
                tracing::warn!(dir = ?parent, error = %e, "pending-delete sync_dir failed");
                had_error = true;
                failed_parents.insert(parent);
                self.sync_failures.fetch_add(1, Ordering::AcqRel);
            }
        }
        removed_rel.retain(|rel| {
            let parent = self.to_absolute(rel).parent().map(Path::to_path_buf);
            !parent.is_some_and(|p| failed_parents.contains(&p))
        });

        let removed_count = u32::try_from(removed_rel.len()).unwrap_or(u32::MAX);
        let mut wake = false;
        let encoded = {
            let mut st = self.state.lock(scope);
            for rel in removed_rel.iter().chain(&skipped_referenced) {
                st.entries.remove(rel);
            }
            if !had_error {
                if st.entries.is_empty() {
                    st.retries = 0;
                } else if had_lease_pending {
                    wake = true;
                }
            } else {
                st.retries = st.retries.saturating_add(1);
                if st.retries >= self.retry_limit {
                    tracing::error!(
                        retries = st.retries,
                        remaining = st.entries.len(),
                        "erasure_pending_delete_remaining exceeded retry limit"
                    );
                } else {
                    // B-55c: Schlafenden Arbeiter wecken; er wartet den Backoff selbst ab.
                    wake = true;
                }
            }
            Self::encode(&st.entries, self.hardlinked.load(Ordering::Acquire))?
        };
        if wake {
            self.signal.wake_with(scope);
        }
        self.write_list(&encoded)?;

        Ok(removed_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_waechst_exponentiell_und_ist_gedeckelt() {
        assert_eq!(backoff_ms(0), 0);
        assert_eq!(backoff_ms(1), 100);
        assert_eq!(backoff_ms(2), 200);
        assert_eq!(backoff_ms(4), 800);
        assert_eq!(backoff_ms(100), 60_000);
        assert_eq!(backoff_ms(u32::MAX), 60_000);
    }

    fn crash_vfs(seed: u64) -> contextra_testkit::crash_vfs::CrashVfs {
        use contextra_ports::Vfs;
        use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs};

        let vfs = CrashVfs::new(CrashSeed(seed));
        for d in ["/d", "/d/data", "/e"] {
            vfs.create_dir_all(Path::new(d)).unwrap();
        }
        vfs.sync_dir(Path::new("/")).unwrap();
        vfs.write_atomic(Path::new("/d/data/a.sst"), b"x").unwrap();
        vfs
    }

    async fn open_on(
        vfs: &contextra_testkit::crash_vfs::CrashVfs,
        retry_limit: u32,
    ) -> PendingDelete {
        let io = StoreIo::new(Arc::new(vfs.clone()));
        PendingDelete::open(io, Path::new("/e"), PathBuf::from("/d/data"), retry_limit)
            .await
            .unwrap()
    }

    /// Jedes `sync_dir` unter dem Datenverzeichnis scheitert, ein Eintrag bleibt offen.
    async fn fail_removal(vfs: &contextra_testkit::crash_vfs::CrashVfs, pdl: &PendingDelete) {
        vfs.fail_sync(
            Path::new("/d/data"),
            0,
            contextra_testkit::crash_vfs::ErrKind::Io,
        );
        let _ = pdl
            .remove_after_commit(&[PathBuf::from("/d/data/a.sst")])
            .await;
        assert!(
            pdl.has_outstanding().await.unwrap(),
            "Eintrag muss offen bleiben"
        );
    }

    fn spawn_worker(pdl: &PendingDelete) -> std::thread::JoinHandle<Result<(), ErasureError>> {
        let worker = pdl.clone();
        std::thread::spawn(move || worker.run_worker())
    }

    async fn join_worker(worker: std::thread::JoinHandle<Result<(), ErasureError>>) {
        let join = tokio::task::spawn_blocking(move || worker.join());
        tokio::time::timeout(std::time::Duration::from_secs(5), join)
            .await
            .expect("Arbeiter endet nicht: Stoppsignal verloren")
            .unwrap()
            .expect("Arbeiter abgestürzt")
            .unwrap();
    }

    /// `B-556`: Ein Stopp vor dem ersten Warten beendet den Arbeiter ohne Tokio-Runtime.
    #[test]
    fn stopp_vor_dem_ersten_warten_ohne_runtime() {
        let vfs = crash_vfs(556);
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let pdl = rt.block_on(open_on(&vfs, 4));
        drop(rt);
        pdl.signal().stop().unwrap();
        pdl.run_worker().unwrap();
    }

    /// `B-55c`: Mehrere Fehlversuche in Folge laufen mit wachsendem Abstand und enden am Limit.
    #[tokio::test]
    async fn retry_until_drained_wartet_backoff_ab_und_stoppt_am_limit() {
        let vfs = crash_vfs(55);
        let pdl = open_on(&vfs, 4).await;
        let start = tokio::time::Instant::now();
        fail_removal(&vfs, &pdl).await;
        let worker = pdl.clone();
        let drained = blocking(move || worker.retry_until_drained())
            .await
            .unwrap();
        assert!(!drained, "Limit erreicht, Liste nicht leer");
        assert!(pdl.has_outstanding().await.unwrap());
        assert_eq!(pdl.with_state(|st| st.retries).unwrap(), 4);
        // Nach dem ersten Fehlversuch folgen 100, 200 und 400 ms.
        assert!(
            start.elapsed() >= std::time::Duration::from_millis(600),
            "Backoff wurde nicht abgewartet: {:?}",
            start.elapsed()
        );
    }

    /// `B-55c`: Ein wartender Arbeiter wird nach einem gescheiterten Abbau geweckt.
    #[tokio::test]
    async fn b55c_worker_wakes_after_failed_remove_after_commit() {
        let vfs = crash_vfs(5503);
        let pdl = open_on(&vfs, 4).await;
        let worker = spawn_worker(&pdl);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        fail_removal(&vfs, &pdl).await;
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let retries = pdl.with_state(|st| st.retries).unwrap();
        pdl.signal().stop().unwrap();
        join_worker(worker).await;
        assert!(retries >= 2, "Arbeiter nicht geweckt (retries={retries})");
    }

    #[test]
    fn pending_paths_must_be_safe_and_store_relative() {
        assert!(PendingDelete::is_safe_relative(Path::new("sst-1.sst")));
        assert!(!PendingDelete::is_safe_relative(Path::new("../outside")));
        assert!(!PendingDelete::is_safe_relative(Path::new("/outside")));
        assert!(!PendingDelete::is_safe_relative(Path::new("")));
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn test_pending_delete_roundtrip_and_not_found() {
        let dir = tempfile::tempdir().unwrap();
        let erasure_dir = dir.path().join("erasure");
        let io = crate::io_seam::StoreEnv::system().io;
        let pdl = PendingDelete::open(io.clone(), &erasure_dir, dir.path().to_path_buf(), 10)
            .await
            .unwrap();

        let f1 = dir.path().join("sst-1.sst");
        let f2 = dir.path().join("already-gone.sst");
        std::fs::write(&f1, b"abc").unwrap();

        let removed = pdl.remove_after_commit(&[f1.clone(), f2]).await.unwrap();
        assert_eq!(removed, 2);
        assert!(!f1.exists());
        assert!(!pdl.has_outstanding().await.unwrap());
    }

    #[test]
    fn pending_decode_defekt_ist_strukturiert() {
        assert!(matches!(
            PendingDelete::decode(b"short"),
            Err(ErasureError::PendingListCorrupt(
                PendingListDefect::Truncated
            ))
        ));
        assert!(matches!(
            PendingDelete::decode(b"BADMAGIC01234567"),
            Err(ErasureError::PendingListCorrupt(
                PendingListDefect::BadMagic
            ))
        ));
        let mut bad_crc = vec![0u8; 16];
        bad_crc[..8].copy_from_slice(PDL_MAGIC);
        assert!(matches!(
            PendingDelete::decode(&bad_crc),
            Err(ErasureError::PendingListCorrupt(
                PendingListDefect::CrcMismatch
            ))
        ));
    }

    /// `B-55c`: Ein Stopp während des Backoffs beendet den Arbeiter sofort.
    #[tokio::test]
    async fn b55c_stop_during_backoff_never_loses_wakeup() {
        for round in 0..20u64 {
            let vfs = crash_vfs(55_000 + round);
            let pdl = open_on(&vfs, 8).await;
            fail_removal(&vfs, &pdl).await;
            let worker = spawn_worker(&pdl);
            tokio::task::yield_now().await;
            pdl.signal().stop().unwrap();
            join_worker(worker).await;
        }
    }

    /// Eine Lease ist kein Endzustand: Der Lauf wartet ihre Freigabe ab und löscht dann, ohne
    /// sich in einer Dauerschleife selbst zu wecken.
    #[tokio::test]
    async fn lease_wird_abgewartet_statt_selbst_geweckt() {
        use contextra_ports::Vfs;
        use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs};

        let vfs = CrashVfs::new(CrashSeed(12));
        for d in ["/d", "/d/data", "/e"] {
            vfs.create_dir_all(Path::new(d)).unwrap();
        }
        vfs.sync_dir(Path::new("/")).unwrap();
        let file = PathBuf::from("/d/data/a.sst");
        vfs.write_atomic(&file, b"x").unwrap();
        let io = StoreIo::new(Arc::new(vfs.clone()));
        let pdl = PendingDelete::open(io, Path::new("/e"), PathBuf::from("/d/data"), 4)
            .await
            .unwrap();
        let lease = pdl.leases().acquire(vec![file.clone()]);
        assert_eq!(pdl.remove_after_commit(&[file]).await.unwrap(), 0);
        let release = async {
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            drop(lease);
        };
        let worker = pdl.clone();
        let (drained, ()) = tokio::join!(blocking(move || worker.retry_until_drained()), release);
        assert!(
            drained.unwrap(),
            "nach der Freigabe muss die Liste leer sein"
        );
        assert!(!pdl.has_outstanding().await.unwrap());
    }

    /// `B-579` (`#A8`): Persistenter Hardlink-Zähler im `CTXPDL02`-Header überlebt Neustarts
    /// und bleibt abwärtskompatibel zu `CTXPDL01` (`hardlinked = 0`).
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn b579_external_hardlink_ueberlebt_neustart() {
        // 1. Abwärtskompatibilität: v1-Format (`CTXPDL01`) dekodiert mit `hardlinked == 0`.
        let mut v1 = Vec::new();
        v1.extend_from_slice(PDL_MAGIC);
        v1.extend_from_slice(&1u32.to_le_bytes());
        let name = b"alt.sst";
        v1.extend_from_slice(&(name.len() as u16).to_le_bytes());
        v1.extend_from_slice(name);
        let crc = crc32fast::hash(&v1);
        v1.extend_from_slice(&crc.to_le_bytes());
        let (v1_entries, v1_hardlinked) = PendingDelete::decode(&v1).unwrap();
        assert_eq!(v1_hardlinked, 0);
        assert!(v1_entries.contains("alt.sst"));

        // 2. v2-Format Roundtrip (`CTXPDL02`) inklusive abgeschnittener Prüfung.
        let encoded_v2 = PendingDelete::encode(&v1_entries, 5).unwrap();
        assert_eq!(&encoded_v2[..8], PDL_MAGIC_V2);
        let (v2_entries, v2_hardlinked) = PendingDelete::decode(&encoded_v2).unwrap();
        assert_eq!(v2_entries, v1_entries);
        assert_eq!(v2_hardlinked, 5);

        let mut short_v2 = vec![0u8; 16];
        short_v2[..8].copy_from_slice(PDL_MAGIC_V2);
        assert!(matches!(
            PendingDelete::decode(&short_v2),
            Err(ErasureError::PendingListCorrupt(
                PendingListDefect::Truncated
            ))
        ));

        // 3. Echter Neustart nach `record_external_hardlink` und nach Entfernen einer Datei mit Hardlink.
        let dir = tempfile::tempdir().unwrap();
        let erasure_dir = dir.path().join("erasure");
        let io = crate::io_seam::StoreEnv::system().io;

        {
            let pdl = PendingDelete::open(io.clone(), &erasure_dir, dir.path().to_path_buf(), 10)
                .await
                .unwrap();
            assert_eq!(pdl.hardlinked_removals(), 0);
            pdl.record_external_hardlink(2).await.unwrap();
            assert_eq!(pdl.hardlinked_removals(), 2);

            #[cfg(unix)]
            {
                let outside = tempfile::tempdir().unwrap();
                let target = dir.path().join("linked.sst");
                std::fs::write(&target, b"daten").unwrap();
                std::fs::hard_link(&target, outside.path().join("copy.sst")).unwrap();
                let removed = pdl.remove_after_commit(&[target]).await.unwrap();
                assert_eq!(removed, 1);
                assert_eq!(pdl.hardlinked_removals(), 3);
            }
        }

        // Neustart: `PendingDelete::open` muss den Zähler aus `pending-delete.list` wiederherstellen.
        let reopened = PendingDelete::open(io, &erasure_dir, dir.path().to_path_buf(), 10)
            .await
            .unwrap();
        #[cfg(unix)]
        assert_eq!(reopened.hardlinked_removals(), 3);
        #[cfg(not(unix))]
        assert_eq!(reopened.hardlinked_removals(), 2);
    }
}
