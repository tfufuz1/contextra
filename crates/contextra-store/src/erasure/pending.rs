//! Atomare Pending-Delete-Liste für sichere Datei-Entsorgung (§8, WP-4.1).
//!
//! Persistiert zu löschende Pfade vor dem `remove_file` über `StoreIo::write_atomic`,
//! sodass Crashs zwischen Commit und Unlink/Sync beim nächsten Boot bereinigt werden.

use crate::erasure::journal::ByteReader;
use crate::io_seam::StoreIo;
use contextra_types::{ContextraError, ErasureError, ErasureIoStage, PendingListDefect};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use tokio::sync::{Mutex, Notify};

const PDL_MAGIC: &[u8; 8] = b"CTXPDL01";
use crate::file_lease::{FileLeaseRegistry, LeaseCheck};

const PDL_FILE_NAME: &str = "pending-delete.list";

/// Verwaltet die durabel persistierte Liste ausstehender Dateilöschungen.
pub(crate) struct PendingDelete {
    io: StoreIo,
    data_dir: PathBuf,
    list_path: PathBuf,
    state: Mutex<PendingState>,
    notify: Arc<Notify>,
    retry_limit: u32,
    /// Sicherungs-Leases (`W-90`): geleaste Pfade bleiben ausstehend.
    leases: Arc<FileLeaseRegistry>,
    /// P1 Stufe 2: Manifest-Referenz, um noch referenzierte Dateien vor `remove_file` zu schützen.
    manifest: OnceLock<Arc<crate::manifest::Manifest>>,
    /// Seit dem Öffnen entfernte Dateien, die weitere Namen (Hardlinks) hatten. Nur im
    /// Speicher: Nach einem Absturz ist die Zahl nicht mehr feststellbar.
    hardlinked: AtomicU32,
    /// Seit dem Öffnen gescheiterte `sync_dir` nach Entfernungen (`OpenReport`).
    sync_failures: AtomicU32,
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
        let entries = if io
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
            BTreeSet::new()
        };
        Ok(Self {
            io,
            data_dir,
            list_path,
            state: Mutex::new(PendingState {
                entries,
                retries: 0,
            }),
            notify: Arc::new(Notify::new()),
            retry_limit,
            leases: Arc::new(FileLeaseRegistry::new()),
            manifest: OnceLock::new(),
            hardlinked: AtomicU32::new(0),
            sync_failures: AtomicU32::new(0),
        })
    }

    /// Hinterlegt das Manifest für die Tiefenverteidigung in `drain_pending` (P1 Stufe 2).
    ///
    /// Ein zweites Manifest wird abgewiesen: Sonst prüfte der Abbau weiter gegen das erste.
    pub(crate) fn attach_manifest(
        &self,
        manifest: Arc<crate::manifest::Manifest>,
    ) -> contextra_types::Result<()> {
        self.manifest.set(manifest).map_err(|_| {
            ContextraError::Internal("pending-delete: Manifest bereits gesetzt".into())
        })
    }

    /// Register der Sicherungs-Leases, das vor jedem Löschen geprüft wird (`W-90`).
    pub fn leases(&self) -> &Arc<FileLeaseRegistry> {
        &self.leases
    }

    pub fn notify_handle(&self) -> Arc<Notify> {
        Arc::clone(&self.notify)
    }

    /// Schnappschuss der aktuell ausstehenden relativen Pfade (ohne Lock über I/O zu halten).
    pub(crate) async fn snapshot_entries(&self) -> BTreeSet<String> {
        self.state.lock().await.entries.clone()
    }

    fn to_absolute(&self, relative: &str) -> PathBuf {
        self.data_dir.join(relative)
    }

    fn encode(entries: &BTreeSet<String>) -> Result<Vec<u8>, ErasureError> {
        let mut buf = Vec::with_capacity(16 + entries.len() * 32);
        buf.extend_from_slice(PDL_MAGIC);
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

    fn decode(bytes: &[u8]) -> Result<BTreeSet<String>, ErasureError> {
        if bytes.is_empty() {
            return Ok(BTreeSet::new());
        }
        if bytes.len() < 16 {
            return Err(ErasureError::PendingListCorrupt(
                PendingListDefect::Truncated,
            ));
        }
        if bytes.get(..8) != Some(PDL_MAGIC.as_slice()) {
            return Err(ErasureError::PendingListCorrupt(
                PendingListDefect::BadMagic,
            ));
        }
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
        Ok(set)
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
        {
            let mut st = self.state.lock().await;
            for relative in relative_paths {
                st.entries.insert(relative);
            }
            let encoded = Self::encode(&st.entries)?;
            self.io
                .write_atomic(&self.list_path, encoded)
                .await
                .map_err(|e| ErasureError::from((ErasureIoStage::Rewrite, &e)))?;
        }

        self.drain_pending().await
    }

    /// Wartezeit bis zum nächsten Versuch nach Fehlschlägen (exponentiell, gedeckelt).
    pub async fn retry_backoff(&self) -> std::time::Duration {
        std::time::Duration::from_millis(backoff_ms(self.state.lock().await.retries))
    }

    /// Wiederholt `drain_pending`, solange Fehlversuche (`retries > 0`) Einträge übrig lassen
    /// (`B-55c`, Punkt 4). Zwischen den Versuchen wartet es `retry_backoff()` über die
    /// Tokio-Uhr ab; `stop` bricht die Wartezeit ab. Endet mit `Ok(true)`, wenn die Liste leer
    /// ist, mit `Ok(false)` bei Abbruch oder wenn das Versuchslimit erreicht ist.
    ///
    /// # Fehler
    /// Fehler der Liste selbst (Schreiben der Liste) werden durchgereicht.
    // TODO(DR1-10, B-55c, F-04): `tokio::sync::{Mutex, Notify}` durch pegelbasiertes
    // `Arc<(RankedMutex<PendingState, RANK_PENDING_DEL>, Condvar)>` mit `stop: bool`
    // ersetzen, sobald `RankedMutex` (DR1-15) vorliegt; nach Drain-Timeout
    // `EraseOutcome::PendingUnlink` liefern.
    pub async fn retry_until_drained(&self, stop: &Notify) -> Result<bool, ErasureError> {
        let stop_flag = AtomicBool::new(false);
        self.retry_until_drained_with_flag(&stop_flag, stop).await
    }

    /// Wie [`Self::retry_until_drained`], merkt sich aber ein empfangenes Stoppsignal dauerhaft
    /// in `stop_flag`, sodass ein äußeres `select!` kein Permit verlieren kann (`B-55c`).
    ///
    /// # Fehler
    /// Fehler der Liste selbst (Schreiben der Liste) werden durchgereicht.
    pub async fn retry_until_drained_with_flag(
        &self,
        stop_flag: &AtomicBool,
        stop: &Notify,
    ) -> Result<bool, ErasureError> {
        // Vor jeder Arbeit anmelden: Auch ein `notify_waiters` während eines laufenden
        // `drain_pending` geht so nicht verloren (`B-55c`).
        let mut stopped = std::pin::pin!(stop.notified());
        if stopped.as_mut().enable() {
            stop_flag.store(true, Ordering::Release);
            return Ok(false);
        }
        let result = self.drain_until(stop_flag, stopped.as_mut()).await;
        // Ein hier eingetroffenes Signal verbraucht `stopped`: dauerhaft vermerken.
        tokio::select! {
            biased;
            () = stopped => stop_flag.store(true, Ordering::Release),
            () = std::future::ready(()) => {}
        }
        result
    }

    async fn drain_until(
        &self,
        stop_flag: &AtomicBool,
        mut stopped: std::pin::Pin<&mut tokio::sync::futures::Notified<'_>>,
    ) -> Result<bool, ErasureError> {
        let mut lease_waits = 0u32;
        loop {
            if stop_flag.load(Ordering::Acquire) {
                return Ok(false);
            }
            let (outstanding, retries) = {
                let st = self.state.lock().await;
                (!st.entries.is_empty(), st.retries)
            };
            if !outstanding {
                return Ok(true);
            }
            if retries >= self.retry_limit {
                return Ok(false);
            }
            if retries > 0 {
                let wait = self.retry_backoff().await;
                tokio::select! {
                    () = tokio::time::sleep(wait) => {}
                    () = stopped.as_mut() => {
                        stop_flag.store(true, Ordering::Release);
                        return Ok(false);
                    }
                }
                if stop_flag.load(Ordering::Acquire) {
                    return Ok(false);
                }
            }
            self.drain_pending().await?;
            if stop_flag.load(Ordering::Acquire) {
                return Ok(false);
            }
            let (outstanding, retries) = {
                let st = self.state.lock().await;
                (!st.entries.is_empty(), st.retries)
            };
            if !outstanding {
                return Ok(true);
            }
            if retries == 0 {
                // Nur noch Leases: Das Register meldet keine Freigabe, also mit wachsendem
                // Abstand nachsehen. Früher endete der Lauf hier und das eigene `notify_one`
                // weckte ihn sofort wieder (Dauerschleife, solange eine Sicherung lief).
                lease_waits = lease_waits.saturating_add(1);
                let wait = std::time::Duration::from_millis(
                    backoff_ms(lease_waits).min(LEASE_POLL_MAX_MS),
                );
                tokio::select! {
                    () = tokio::time::sleep(wait) => {}
                    () = stopped.as_mut() => {
                        stop_flag.store(true, Ordering::Release);
                        return Ok(false);
                    }
                }
                continue;
            }
            if retries >= self.retry_limit {
                return Ok(false);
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
    pub async fn has_outstanding(&self) -> bool {
        !self.state.lock().await.entries.is_empty()
    }

    /// Anzahl der Pfade, die noch in der Liste stehen, also physisch oder per `sync_dir` nicht
    /// bestätigt entfernt sind (`E-02`).
    pub async fn count_outstanding(&self, paths: &[PathBuf]) -> usize {
        let st = self.state.lock().await;
        paths
            .iter()
            .filter(|p| {
                p.strip_prefix(&self.data_dir)
                    .is_ok_and(|r| st.entries.contains(r.to_string_lossy().as_ref()))
            })
            .count()
    }

    /// Ob einer der Pfade noch in der Liste steht, also physisch oder per `sync_dir` nicht
    /// bestätigt entfernt ist.
    #[cfg(test)]
    pub async fn any_outstanding(&self, paths: &[PathBuf]) -> bool {
        self.count_outstanding(paths).await > 0
    }

    /// Versucht, alle aktuell in der Liste stehenden Dateien physisch zu entfernen.
    pub async fn drain_pending(&self) -> Result<u32, ErasureError> {
        // P1 Stufe 2: Snapshot vor dem `PendingDelete::state`-Lock holen, um den Manifest-Lock
        // nie unter `PendingDelete::state` zu nehmen (`R-5`).
        let referenced: Option<BTreeSet<String>> = match self.manifest.get() {
            Some(manifest) => {
                let snap = manifest.state_snapshot().await;
                let mut refs =
                    crate::lsm::ops::compaction::derived_artifact_names(snap.latest_artifacts());
                for name in snap.live().keys() {
                    let path = name.to_path_buf();
                    if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
                        refs.insert(file_name.to_owned());
                    }
                }
                Some(refs)
            }
            None => None,
        };

        let mut st = self.state.lock().await;
        if st.entries.is_empty() {
            return Ok(0);
        }

        let snapshot: Vec<String> = st.entries.iter().cloned().collect();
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
            // `D-222` Nr. 6: Namenszahl vor dem Entfernen lesen. `None` heißt nicht
            // feststellbar; ein Lesefehler (auch „fehlt“) entscheidet erst `remove_file`.
            let links = match self.io.link_count(&full).await {
                Ok(links) => links,
                Err(e) => {
                    tracing::debug!(path = ?full, error = %e, "Namenszahl nicht lesbar");
                    None
                }
            };
            match self.io.remove_file(&full).await {
                Ok(()) | Err(contextra_types::ContextraError::NotFound(_)) => {
                    if links.is_some_and(|n| n > 1) {
                        self.hardlinked.fetch_add(1, Ordering::AcqRel);
                    }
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
            if let Err(e) = self.io.sync_dir(&parent).await {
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
        for rel in &removed_rel {
            st.entries.remove(rel);
        }
        for rel in &skipped_referenced {
            st.entries.remove(rel);
        }
        if !had_error {
            if st.entries.is_empty() {
                st.retries = 0;
            } else if had_lease_pending {
                self.notify.notify_one();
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
                // B-55c: Schlafenden Worker wecken; `retry_until_drained` wartet `retry_backoff()` ab.
                self.notify.notify_one();
            }
        }

        let encoded = Self::encode(&st.entries)?;
        self.io
            .write_atomic(&self.list_path, encoded)
            .await
            .map_err(|e| ErasureError::from((ErasureIoStage::Rewrite, &e)))?;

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

    /// `B-55c`: Mehrere Fehlversuche in Folge laufen mit wachsendem Abstand und enden am Limit.
    #[tokio::test(start_paused = true)]
    async fn retry_until_drained_wartet_backoff_ab_und_stoppt_am_limit() {
        use contextra_ports::Vfs;
        use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};

        let vfs = CrashVfs::new(CrashSeed(55));
        for d in ["/d", "/d/data", "/e"] {
            vfs.create_dir_all(Path::new(d)).unwrap();
        }
        vfs.sync_dir(Path::new("/")).unwrap();
        vfs.write_atomic(Path::new("/d/data/a.sst"), b"x").unwrap();
        let io = StoreIo::new(Arc::new(vfs.clone()));
        let pdl = PendingDelete::open(io, Path::new("/e"), PathBuf::from("/d/data"), 4)
            .await
            .unwrap();
        // Jedes `sync_dir` unter dem Datenverzeichnis scheitert dauerhaft.
        vfs.fail_sync(Path::new("/d/data"), 0, ErrKind::Io);
        let _ = pdl
            .remove_after_commit(&[PathBuf::from("/d/data/a.sst")])
            .await;
        assert!(pdl.has_outstanding().await, "Eintrag muss offen bleiben");
        let start = tokio::time::Instant::now();
        let stop = Notify::new();
        let drained = pdl.retry_until_drained(&stop).await.unwrap();
        assert!(!drained, "Limit erreicht, Liste nicht leer");
        assert!(pdl.has_outstanding().await);
        assert_eq!(pdl.state.lock().await.retries, 4);
        // Nach dem ersten Fehlversuch (in `remove_after_commit`) folgen 200 ms und 400 ms.
        assert!(
            start.elapsed() >= std::time::Duration::from_millis(600),
            "Backoff wurde nicht abgewartet: {:?}",
            start.elapsed()
        );
    }

    /// `B-55c`: Ein bereits auf `pending_delete_notify()` parkender Worker muss nach einem
    /// fehlgeschlagenen `remove_after_commit` geweckt werden und den Eintrag abarbeiten.
    #[tokio::test(start_paused = true)]
    async fn b55c_worker_wakes_after_failed_remove_after_commit() {
        use contextra_ports::Vfs;
        use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};

        let vfs = CrashVfs::new(CrashSeed(5503));
        for d in ["/d", "/d/data", "/e"] {
            vfs.create_dir_all(Path::new(d)).unwrap();
        }
        vfs.sync_dir(Path::new("/")).unwrap();
        vfs.write_atomic(Path::new("/d/data/a.sst"), b"x").unwrap();
        let io = StoreIo::new(Arc::new(vfs.clone()));
        let pdl = Arc::new(
            PendingDelete::open(io, Path::new("/e"), PathBuf::from("/d/data"), 4)
                .await
                .unwrap(),
        );
        let wake = pdl.notify_handle();
        let stop = Arc::new(Notify::new());
        let pdl_worker = Arc::clone(&pdl);
        let stop_worker = Arc::clone(&stop);
        let worker = tokio::spawn(async move {
            loop {
                pdl_worker.retry_until_drained(&stop_worker).await.unwrap();
                tokio::select! {
                    () = wake.notified() => {}
                    () = stop_worker.notified() => return,
                }
            }
        });
        // Worker sicher in `wake.notified()` parken lassen.
        tokio::task::yield_now().await;

        // Einmaliges `sync_dir`-Versagen erzwingen; danach erholt sich das VFS.
        vfs.fail_sync(Path::new("/d/data"), 0, ErrKind::Io);
        let _ = pdl
            .remove_after_commit(&[PathBuf::from("/d/data/a.sst")])
            .await;
        assert!(pdl.has_outstanding().await, "Eintrag muss offen bleiben");

        // Genug Zeit für den Backoff geben (100 ms + 200 ms): der geparkte Worker muss aufwachen
        // und mindestens einen weiteren Versuch unternehmen (`retries >= 2`).
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let retries_after = pdl.state.lock().await.retries;
        worker.abort();
        let _ = worker.await;
        assert!(
            retries_after >= 2,
            "Worker wurde nach fehlgeschlagenem remove_after_commit nicht geweckt (Lost-Wakeup, retries={retries_after})"
        );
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
        assert!(pdl.state.lock().await.entries.is_empty());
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

    /// `B-55c`: Ein `stop`-Signal während des Backoff-Schlafs setzt `stop_flag`,
    /// sodass weder `retry_until_drained_with_flag` noch eine äußere Worker-Schleife
    /// das Permit verliert (20 deterministische Runden).
    #[tokio::test(start_paused = true)]
    async fn b55c_stop_during_backoff_never_loses_wakeup() {
        use contextra_ports::Vfs;
        use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};

        for round in 0..20u64 {
            let vfs = CrashVfs::new(CrashSeed(55_000 + round));
            for d in ["/d", "/d/data", "/e"] {
                vfs.create_dir_all(Path::new(d)).unwrap();
            }
            vfs.sync_dir(Path::new("/")).unwrap();
            vfs.write_atomic(Path::new("/d/data/a.sst"), b"x").unwrap();
            let io = StoreIo::new(Arc::new(vfs.clone()));
            let pdl = Arc::new(
                PendingDelete::open(io, Path::new("/e"), PathBuf::from("/d/data"), 8)
                    .await
                    .unwrap(),
            );
            vfs.fail_sync(Path::new("/d/data"), 0, ErrKind::Io);
            let _ = pdl
                .remove_after_commit(&[PathBuf::from("/d/data/a.sst")])
                .await;
            assert!(pdl.has_outstanding().await);

            let wake = pdl.notify_handle();
            let stop = Arc::new(Notify::new());
            let stop_flag = Arc::new(AtomicBool::new(false));
            let pdl_w = Arc::clone(&pdl);
            let stop_w = Arc::clone(&stop);
            let flag_w = Arc::clone(&stop_flag);
            let worker = tokio::spawn(async move {
                loop {
                    pdl_w
                        .retry_until_drained_with_flag(&flag_w, &stop_w)
                        .await
                        .unwrap();
                    if flag_w.load(Ordering::Acquire) {
                        return;
                    }
                    tokio::select! {
                        () = wake.notified() => {}
                        () = stop_w.notified() => return,
                    }
                }
            });

            // Worker in den Backoff-Sleep laufen lassen.
            tokio::task::yield_now().await;
            stop.notify_one();
            tokio::time::timeout(std::time::Duration::from_secs(1), worker)
                .await
                .expect("Worker darf nach stop während Backoff nicht hängen")
                .unwrap();
            assert!(stop_flag.load(Ordering::Acquire));
        }
    }

    /// Eine Lease ist kein Endzustand: Der Lauf wartet ihre Freigabe ab und löscht dann, ohne
    /// sich in einer Dauerschleife selbst zu wecken.
    #[tokio::test(start_paused = true)]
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
        let stop = Notify::new();
        let release = async {
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
            drop(lease);
        };
        let (drained, ()) = tokio::join!(pdl.retry_until_drained(&stop), release);
        assert!(
            drained.unwrap(),
            "nach der Freigabe muss die Liste leer sein"
        );
        assert!(!pdl.has_outstanding().await);
    }

    /// `B-55c`: Ein `notify_waiters` während eines laufenden `drain_pending` geht nicht verloren.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn b55c_stop_waehrend_drain_geht_nicht_verloren() {
        let dir = tempfile::tempdir().unwrap();
        let io = crate::io_seam::StoreEnv::system().io;
        let pdl = PendingDelete::open(io, &dir.path().join("e"), dir.path().to_path_buf(), 4)
            .await
            .unwrap();
        pdl.state.lock().await.entries.insert("a.sst".into());
        let stop = Notify::new();
        let flag = AtomicBool::new(false);
        let mut run = std::pin::pin!(pdl.retry_until_drained_with_flag(&flag, &stop));
        std::future::poll_fn(|cx| {
            assert!(
                std::future::Future::poll(run.as_mut(), cx).is_pending(),
                "Vorbedingung: drain wartet auf I/O"
            );
            std::task::Poll::Ready(())
        })
        .await;
        stop.notify_waiters();
        run.await.unwrap();
        assert!(flag.load(Ordering::Acquire), "Stoppsignal verloren");
    }
}
