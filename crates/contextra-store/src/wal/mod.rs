//! Write-Ahead Log (WAL) for durability and crash recovery with HMAC chaining.

pub mod encode;
pub(crate) mod error;
#[cfg(feature = "fault-injection")]
pub mod fault;
mod file;
pub mod flusher;
pub mod hmac;
pub mod io;
pub mod replay;
mod v4;

/// Ein `MFW4`-Header in einem verschlüsselten WAL wäre ein Downgrade auf unauthentisierten Klartext.
fn v4_downgrade_error(path: &std::path::Path) -> contextra_types::ContextraError {
    contextra_types::ContextraError::wal_corruption(
        0,
        format!(
            "{}: unencrypted MFW4 segment while encryption is active — refusing downgrade",
            path.display()
        ),
    )
}
pub mod telemetry;

#[cfg(test)]
mod tests;

#[cfg(test)]
mod open_heal_tests;

pub use encode::*;
#[cfg(feature = "fault-injection")]
pub use fault::{Action, FaultGuard, Latch, TxMatch, WalFaults};
pub(crate) use file::WalFile;
pub use flusher::*;
pub use hmac::*;
pub use replay::*;

/// Typisierte Ursache für das Vergiften eines WAL-Handles (SPEC §3.5, docs/SPEC.md Anhang A E-FSYNC-1 / INV-FSYNC-1).
///
/// Nach einem Fsync-, Write-, Truncate- oder HMAC-Kettendivergenz-Fehler wird das WAL-Handle
/// irreversibel vergiftet. Einzig bei einem partiellen Schreibabbruch (`TornWrite`) darf
/// das Handle über `recover_from_poison()` repariert werden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PoisonCause {
    /// Ein `fsync` (`sync_all` oder Verzeichnis-fsync) ist fehlgeschlagen. Irreversibel (fsyncgate).
    FsyncFailed = 1,
    /// Ein physischer Schreibaufruf (`write`/`write_all`/`flush`) ist fehlgeschlagen. Irreversibel.
    WriteFailed = 2,
    /// `set_len` / Dateitrunkierung ist fehlgeschlagen. Irreversibel.
    TruncateFailed = 3,
    /// HMAC-Kette ist divergiert (z. B. Rollback-Lock-Contention oder ungültiger Zustand). Irreversibel.
    HmacChainDiverged = 4,
    /// Verdacht auf unvollständigen Schreibvorgang am Dateiende (Torn Write). Behebbar via Replay.
    TornWrite = 5,
}

impl PoisonCause {
    #[inline]
    pub const fn to_u8(self) -> u8 {
        self as u8
    }

    #[inline]
    pub const fn from_u8(val: u8) -> Option<Self> {
        match val {
            1 => Some(Self::FsyncFailed),
            2 => Some(Self::WriteFailed),
            3 => Some(Self::TruncateFailed),
            4 => Some(Self::HmacChainDiverged),
            5 => Some(Self::TornWrite),
            _ => None,
        }
    }
}

/// Echtes Dateisystem **ausschließlich** für Schlüssel-, UUID- und Migrationsmarker-Dateien
/// (`hmac.rs`). Diese brauchen `hard_link` (race-freie Erzeugung), Modus `0600` und ACLs, was
/// der `Vfs`-Port nicht abbildet. Die WAL-Datendatei läuft vollständig über `StoreIo`.
#[cfg(not(contextra_loom))]
pub(crate) mod secure_fs {
    pub use tokio::fs::*;
}

#[cfg(contextra_loom)]
#[allow(dead_code)] // allow: Loom-Mock von secure_fs, nur Teilmenge wird genutzt
pub(crate) mod secure_fs {
    use std::path::Path;

    // INVARIANT-KONFORM: Exklusiv in loom (Single-Thread / Loom-Simulation) für Mock-File-I/O verwendet.
    pub async fn read<P: AsRef<Path>>(path: P) -> std::io::Result<Vec<u8>> {
        std::fs::read(path)
    }
    // INVARIANT-KONFORM: Exklusiv in loom (Single-Thread / Loom-Simulation) für Mock-File-I/O verwendet.
    #[allow(dead_code)]
    pub async fn write<P: AsRef<Path>, C: AsRef<[u8]>>(
        path: P,
        contents: C,
    ) -> std::io::Result<()> {
        std::fs::write(path, contents)
    }
    pub async fn remove_file<P: AsRef<Path>>(path: P) -> std::io::Result<()> {
        let _ = path;
        Ok(())
    }
    pub async fn rename<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> std::io::Result<()> {
        let _ = (from, to);
        Ok(())
    }
    pub async fn copy<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> std::io::Result<u64> {
        let _ = (from, to);
        Ok(0)
    }
    pub async fn hard_link<P: AsRef<Path>, Q: AsRef<Path>>(from: P, to: Q) -> std::io::Result<()> {
        let _ = (from, to);
        Ok(())
    }
    pub async fn try_exists<P: AsRef<Path>>(path: P) -> std::io::Result<bool> {
        let _ = path;
        Ok(false)
    }
    // INVARIANT-KONFORM: Perm-Signatur in Loom-Mock-Typen.
    pub async fn set_permissions<P: AsRef<Path>>(
        path: P,
        perm: std::fs::Permissions,
    ) -> std::io::Result<()> {
        let _ = (path, perm);
        Ok(())
    }
    pub async fn metadata<P: AsRef<Path>>(path: P) -> std::io::Result<LoomMetadata> {
        let _ = path;
        Ok(LoomMetadata)
    }

    #[derive(Debug, Clone)]
    pub struct LoomMetadata;
    impl LoomMetadata {
        pub fn len(&self) -> u64 {
            0
        }
        // INVARIANT-KONFORM: Perm-Signatur und Mode-Konstruktion in Loom-Mock-Metadata.
        pub fn permissions(&self) -> std::fs::Permissions {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                // INVARIANT-KONFORM: Constructing Permissions from unix mode mask in Loom mock metadata.
                std::fs::Permissions::from_mode(0o644)
            }
            #[cfg(not(unix))]
            {
                // INVARIANT-KONFORM: Non-unix fallback in Loom mock metadata without unwrap.
                let mut perm_res = std::fs::metadata(".").map(|m| m.permissions());
                if perm_res.is_err() {
                    perm_res = std::fs::metadata(std::env::temp_dir()).map(|m| m.permissions());
                }
                if perm_res.is_err() {
                    perm_res = std::fs::metadata("NUL").map(|m| m.permissions());
                }
                if let Ok(p) = perm_res {
                    p
                } else {
                    let tmp = std::env::temp_dir().join("loom_perm.tmp");
                    let p = std::fs::File::create(&tmp)
                        .and_then(|f| f.metadata())
                        .map(|m| m.permissions());
                    let _ = std::fs::remove_file(tmp);
                    p.unwrap_or_else(|_| {
                        std::fs::metadata(std::env::current_dir().unwrap_or_default())
                            .map(|m| m.permissions())
                            .unwrap_or_else(|_| {
                                std::fs::metadata(".")
                                    .map(|m| m.permissions())
                                    .unwrap_or_else(|_| {
                                        std::fs::metadata(std::env::temp_dir())
                                            .map(|m| m.permissions())
                                            .unwrap_or_else(|_| {
                                                std::fs::metadata(
                                                    std::env::current_exe().unwrap_or_default(),
                                                )
                                                .map(|m| m.permissions())
                                                .unwrap_or_else(|_| {
                                                    let local_tmp = std::path::PathBuf::from(
                                                        "loom_local_perm.tmp",
                                                    );
                                                    let p2 = std::fs::File::create(&local_tmp)
                                                        .and_then(|f| f.metadata())
                                                        .map(|m| m.permissions());
                                                    let _ = std::fs::remove_file(local_tmp);
                                                    p2.unwrap_or_else(|_| loop {
                                                        if let Ok(m) = std::fs::metadata(".") {
                                                            return m.permissions();
                                                        }
                                                    })
                                                })
                                            })
                                    })
                            })
                    })
                }
            }
        }
    }

    pub struct OpenOptions;
    impl OpenOptions {
        pub fn new() -> Self {
            Self
        }
        pub fn read(&mut self, _read: bool) -> &mut Self {
            self
        }
        pub fn write(&mut self, _write: bool) -> &mut Self {
            self
        }
        pub fn create(&mut self, _create: bool) -> &mut Self {
            self
        }
        pub fn create_new(&mut self, _create_new: bool) -> &mut Self {
            self
        }
        pub fn append(&mut self, _append: bool) -> &mut Self {
            self
        }
        pub fn mode(&mut self, _mode: u32) -> &mut Self {
            self
        }
        pub async fn open<P: AsRef<Path>>(&self, _path: P) -> std::io::Result<LoomFile> {
            Ok(LoomFile::new())
        }
    }

    #[derive(Default)]
    pub struct LoomFile {
        pub pos: usize,
        pub buf: Vec<u8>,
    }

    impl LoomFile {
        pub fn new() -> Self {
            Self {
                pos: 0,
                buf: Vec::new(),
            }
        }
        pub async fn open<P: AsRef<Path>>(_path: P) -> std::io::Result<Self> {
            Ok(Self::new())
        }
        pub async fn write_all(&mut self, buf: &[u8]) -> std::io::Result<()> {
            self.buf.extend_from_slice(buf);
            Ok(())
        }
        pub async fn flush(&self) -> std::io::Result<()> {
            Ok(())
        }
        pub async fn sync_all(&self) -> std::io::Result<()> {
            Ok(())
        }
        pub async fn set_len(&mut self, len: u64) -> std::io::Result<()> {
            self.buf.truncate(len as usize);
            Ok(())
        }
        pub async fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
            match pos {
                std::io::SeekFrom::Start(offset) => self.pos = offset as usize,
                std::io::SeekFrom::End(offset) => {
                    self.pos = (self.buf.len() as i64 + offset).max(0) as usize;
                }
                std::io::SeekFrom::Current(offset) => {
                    self.pos = (self.pos as i64 + offset).max(0) as usize;
                }
            }
            Ok(self.pos as u64)
        }
        pub async fn metadata(&self) -> std::io::Result<LoomMetadata> {
            Ok(LoomMetadata)
        }
    }

    impl tokio::io::AsyncRead for LoomFile {
        fn poll_read(
            mut self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
            buf: &mut tokio::io::ReadBuf<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            let pos = self.pos;
            if pos < self.buf.len() {
                let rem = &self.buf[pos..];
                let amt = rem.len().min(buf.remaining());
                buf.put_slice(&rem[..amt]);
                self.pos += amt;
            }
            std::task::Poll::Ready(Ok(()))
        }
    }

    impl tokio::io::AsyncWrite for LoomFile {
        fn poll_write(
            mut self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
            buf: &[u8],
        ) -> std::task::Poll<std::io::Result<usize>> {
            self.buf.extend_from_slice(buf);
            std::task::Poll::Ready(Ok(buf.len()))
        }
        fn poll_flush(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }
        fn poll_shutdown(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<()>> {
            std::task::Poll::Ready(Ok(()))
        }
    }

    impl tokio::io::AsyncSeek for LoomFile {
        fn start_seek(
            mut self: std::pin::Pin<&mut Self>,
            pos: std::io::SeekFrom,
        ) -> std::io::Result<()> {
            match pos {
                std::io::SeekFrom::Start(offset) => self.pos = offset as usize,
                std::io::SeekFrom::End(offset) => {
                    self.pos = (self.buf.len() as i64 + offset).max(0) as usize;
                }
                std::io::SeekFrom::Current(offset) => {
                    self.pos = (self.pos as i64 + offset).max(0) as usize;
                }
            }
            Ok(())
        }
        fn poll_complete(
            self: std::pin::Pin<&mut Self>,
            _cx: &mut std::task::Context<'_>,
        ) -> std::task::Poll<std::io::Result<u64>> {
            std::task::Poll::Ready(Ok(self.pos as u64))
        }
    }

    pub type File = LoomFile;
}

pub use contextra_crypto::crypto::KeyManager;
use contextra_ports::VfsOpenOptions;
use contextra_types::{ContextraError, Result};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Maximum WAL size before triggering a flush (128MB).
pub const MAX_WAL_SIZE: u64 = 128 * 1024 * 1024;

/// Maximum size for a single WAL entry payload (64MB).
pub const MAX_WAL_ENTRY_SIZE: u32 = 64 * 1024 * 1024;

/// Default capacity for the bounded WAL flusher command channel.
pub const DEFAULT_WAL_QUEUE_CAPACITY: usize = 1_024;

#[derive(Clone)]
// ANCHOR[contextra-store:WAL-CORE-001]
/// Konfigurationsoptionen für das Write-Ahead-Log (WAL).
///
/// Steuert Schlüsselmanager, Integritätsschlüssel-Rückfallebenen, Mindestversion
/// und Flusher-Einstellungen für asynchrone Schreibvorgänge.
pub struct WalConfig {
    pub key_manager: Option<Arc<KeyManager>>,
    pub(crate) allow_legacy_integrity_key_fallback: bool,
    pub min_wal_version: WalVersion,
    /// Format neuer, unverschlüsselter Segmente: `V4` oder `V3` (Default).
    /// Bestehende Segmente behalten ihr Format; mit `key_manager` ist es immer `V3`.
    pub(crate) write_format: WalVersion,
    pub flusher_config: WalFlusherConfig,
    /// `false` (`DurabilityMode::Buffered`): Appends ohne `fsync`.
    pub(crate) sync_appends: bool,
    pub id_gen: Option<Arc<dyn contextra_ports::IdGen>>,
    /// I/O-Port für die WAL-Datendatei (Default: echtes Dateisystem).
    pub io: crate::io_seam::StoreIo,
    /// Fault-Regeln dieser Instanz (nur mit Feature `fault-injection`).
    #[cfg(feature = "fault-injection")]
    pub faults: WalFaults,
    /// Lebensdauer-Anteil des besitzenden Stores (WP-L1): der Flusher-Task hält ihn bis zu
    /// seinem Ende, damit die Verzeichnissperre nicht vor dem letzten WAL-Schreibzugriff fällt.
    pub(crate) keep_alive: Option<crate::util::KeepAlive>,
}

impl std::fmt::Debug for WalConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WalConfig")
            .field("key_manager", &self.key_manager)
            .field(
                "allow_legacy_integrity_key_fallback",
                &self.allow_legacy_integrity_key_fallback,
            )
            .field("min_wal_version", &self.min_wal_version)
            .field("flusher_config", &self.flusher_config)
            .field("id_gen", &self.id_gen.as_ref().map(|_| "Arc<dyn IdGen>"))
            .field("io", &self.io)
            .finish()
    }
}

impl Default for WalConfig {
    fn default() -> Self {
        Self {
            key_manager: None,
            allow_legacy_integrity_key_fallback: false,
            min_wal_version: WalVersion::V3,
            write_format: WalVersion::V3,
            sync_appends: true,
            flusher_config: WalFlusherConfig::default(),
            id_gen: None,
            io: crate::io_seam::StoreIo::default(),
            #[cfg(feature = "fault-injection")]
            faults: WalFaults::default(),
            keep_alive: None,
        }
    }
}

impl WalConfig {
    /// Bindet den Flusher-Task an die Lebensdauer des besitzenden Stores (WP-L1).
    pub(crate) fn with_keep_alive(mut self, keep_alive: crate::util::KeepAlive) -> Self {
        self.keep_alive = Some(keep_alive);
        self
    }

    /// Konfiguration des LSM-Schreibpfads (WP-S10, INV-W1): Schlüsselmanager und
    /// explizites Flusher-Sammelfenster. `None` behält den Default.
    pub fn for_lsm(
        key_manager: Option<Arc<KeyManager>>,
        flusher_window_micros: Option<u64>,
    ) -> Self {
        let mut flusher_config = WalFlusherConfig::default();
        if let Some(w) = flusher_window_micros {
            flusher_config.batch_window_micros = w;
        }
        let write_format = if key_manager.is_some() {
            WalVersion::V3
        } else {
            WalVersion::V4
        };
        Self {
            key_manager,
            write_format,
            flusher_config,
            ..Default::default()
        }
    }

    /// Übernimmt die Sync-Politik des Stores.
    pub(crate) fn with_durability(mut self, mode: contextra_types::DurabilityMode) -> Self {
        self.sync_appends = mode != contextra_types::DurabilityMode::Buffered;
        self
    }

    /// Teilt dem WAL die Fault-Regeln seines Besitzers zu.
    #[cfg(feature = "fault-injection")]
    pub fn with_faults(mut self, faults: WalFaults) -> Self {
        self.faults = faults;
        self
    }

    pub fn with_legacy_fallback(mut self, allow: bool) -> Self {
        self.allow_legacy_integrity_key_fallback = allow;
        self
    }

    pub fn with_id_gen(mut self, id_gen: Arc<dyn contextra_ports::IdGen>) -> Self {
        self.id_gen = Some(id_gen);
        self
    }

    /// Setzt den I/O-Port (z. B. `CrashVfs`/`FaultVfs` in Tests).
    pub fn with_io(mut self, io: crate::io_seam::StoreIo) -> Self {
        self.io = io;
        self
    }
}

// ANCHOR[contextra-store:WAL-CORE-002]
/// Hauptstruktur fuer das Write-Ahead-Log mit Append- und Replay-Operationen.
pub struct Wal {
    pub(crate) path: PathBuf,
    pub(crate) io: crate::io_seam::StoreIo,
    pub(crate) size: Arc<std::sync::atomic::AtomicU64>,
    pub(crate) header_written: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) key_manager: Option<Arc<KeyManager>>,
    pub(crate) fallback_integrity_key: Option<[u8; 32]>,
    pub(crate) allow_legacy_integrity_key_fallback: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) legacy_key_used: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) was_legacy_rekeyed: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) last_hmac: Arc<parking_lot::Mutex<[u8; 32]>>,
    /// `true`: dieses Segment ist `MFW4` (ohne HMAC-Kette).
    pub(crate) v4: Arc<std::sync::atomic::AtomicBool>,
    /// `false`: Appends ohne `fsync` (`Buffered`).
    sync_appends: bool,
    pub(crate) flusher_tx: std::sync::RwLock<Option<tokio::sync::mpsc::Sender<WalCommand>>>,
    pub(crate) flusher_task: std::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
    pub(crate) sealed: Arc<std::sync::atomic::AtomicBool>,
    pub truncate_lock: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    pub(crate) poison_state: Arc<std::sync::atomic::AtomicU8>,
    /// Anzahl aktiver `Append`-Aufrufe (D-04: ermoeglicht sofortiges Sync bei Einzel-Writer).
    pub(crate) in_flight_appends: Arc<std::sync::atomic::AtomicUsize>,
    /// Stufen-Telemetrie (WP-S9); leer bis `set_telemetry`.
    pub(crate) telemetry: telemetry::TelemetryCell,
    /// Nächste lückenlose WAL-Sequenznummer dieses Segments (initialisiert aus letztem
    /// verifiziertem Record + 1; wird erst nach erfolgreichem Append fortgeschrieben).
    pub(crate) next_wal_seq: Arc<std::sync::atomic::AtomicU64>,
    #[cfg(feature = "fault-injection")]
    pub(crate) faults: WalFaults,
    /// Lebensdauer-Anteil für den Flusher-Task (WP-L1, siehe [`WalConfig`]).
    pub(crate) keep_alive: Option<crate::util::KeepAlive>,
    /// `(Startoffset, Start-HMAC)` eines Appends, dessen Aufrufer nach der Übergabe an den
    /// Flusher abgebrochen wurde. Der nächste Schreiber kürzt darauf zurück
    /// (`repair_abandoned_append`).
    pub(crate) abandoned_append: parking_lot::Mutex<Option<(u64, [u8; 32])>>,
}

impl Drop for Wal {
    fn drop(&mut self) {
        // No-op: Flusher task loop terminates naturally when all flusher_tx senders are dropped (rx.recv() returns None).
    }
}

impl std::fmt::Debug for Wal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Wal")
            .field("path", &self.path)
            .field("size", &self.size())
            .finish()
    }
}

impl Wal {
    /// Schließt Stufen-Telemetrie an (WP-S9). Wirkt auch auf einen laufenden Flusher.
    pub(crate) fn set_telemetry(&self, telemetry: telemetry::WalTelemetry) {
        *self.telemetry.write() = Some(telemetry);
    }

    pub async fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_config(path, WalConfig::default()).await
    }

    /// Explicitly migrates a legacy WAL segment to the V3 format signed with a secure integrity key.
    ///
    /// **INV-WAL-LEGACY-KEY-1**: Legacy migration requires explicit operator invocation.
    /// Fallback to the legacy static integrity key is NEVER enabled implicitly during standard database open.
    ///
    /// # Prerequisites for Future Permanent Removal of `LEGACY_INTEGRITY_KEY_OBFUSCATED`:
    /// 1. Operator migration complete across all active deployments (zero unmigrated V1/V2 WAL files).
    /// 2. Every migrated WAL segment has a `.rekeyed` retirement marker on disk and V3 payload format.
    /// 3. Audit verification (`has_pending_legacy_wal_migration_path`) returns `false` across all paths.
    /// 4. Feature gate `legacy-wal-key` deprecation window elapsed.
    ///
    /// Returns `Ok(true)` if legacy entries were detected and successfully rekeyed to V3 format,
    /// or `Ok(false)` if the segment was already migrated or contained no legacy entries.
    pub async fn migrate_legacy_wal(
        path: impl AsRef<Path>,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<bool> {
        let path_ref = path.as_ref();
        if Self::has_migration_marker(path_ref).await {
            tracing::info!(
                wal_path = %path_ref.display(),
                "WAL segment already has migration marker; no legacy migration needed."
            );
            return Ok(false);
        }

        let config = WalConfig {
            allow_legacy_integrity_key_fallback: true,
            key_manager,
            min_wal_version: WalVersion::V1,
            ..Default::default()
        };
        let wal = Self::open_with_config(path_ref, config).await?;
        let was_rekeyed = wal.rekey_from_legacy().await?;
        wal.was_legacy_rekeyed
            .store(was_rekeyed, std::sync::atomic::Ordering::SeqCst);
        Ok(was_rekeyed)
    }

    /// Explicitly opens a legacy WAL file requiring migration using the legacy integrity key fallback.
    ///
    /// **INV-WAL-LEGACY-KEY-1**: This is the ONLY entry point permitted to enable
    /// `allow_legacy_integrity_key_fallback = true` for legacy WAL migration.
    ///
    /// # Forced Migration Workflow
    /// Calling this function automatically triggers a one-time forced migration (rekeying):
    /// - **(a) Automated Rekeying**: Replays all entries using the static XOR legacy key fallback and
    ///   rewrites the WAL log as V3 entries signed with a freshly generated, secure, file-local
    ///   integrity key (persisted in `.wal_integrity_key`).
    /// - **(b) Permanent Opt-Out**: Upon successful migration, a `.rekeyed` migration marker is
    ///   atomically written to disk, permanently disabling legacy fallback for this `Wal` handle and
    ///   for future process restarts on this file path.
    /// - **(c) Cryptographic Isolation**: The static XOR-obfuscated legacy key (`wal/hmac.rs`)
    ///   remains intentionally weak solely for one-time transitional reading of legacy files; it is
    ///   never used for new writes after migration.
    /// - **(d) Error Boundary**: If rekeying fails (e.g., I/O write error), an `Err(...)` is returned,
    ///   preventing silent ongoing operation in legacy mode.
    pub async fn open_for_legacy_migration(
        path: impl AsRef<Path>,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<Self> {
        let path_ref = path.as_ref();
        if Self::has_migration_marker(path_ref).await {
            tracing::info!(
                "WAL {:?} already has migration marker; opening via standard secure path.",
                path_ref
            );
            return Self::open_with_key_manager(path_ref, key_manager).await;
        }

        let config = WalConfig {
            allow_legacy_integrity_key_fallback: true,
            key_manager,
            min_wal_version: WalVersion::V1,
            ..Default::default()
        };
        let wal = Self::open_with_config(path_ref, config).await?;
        let was_rekeyed = wal.rekey_from_legacy().await?;
        wal.was_legacy_rekeyed
            .store(was_rekeyed, std::sync::atomic::Ordering::SeqCst);
        Ok(wal)
    }

    /// Performs forced rekeying of a legacy WAL segment to a secure integrity key.
    /// Returns `true` if legacy key entries were detected and rekeyed.
    pub(crate) async fn rekey_from_legacy(&self) -> Result<bool> {
        if Self::has_migration_marker(&self.path).await {
            self.allow_legacy_integrity_key_fallback
                .store(false, std::sync::atomic::Ordering::SeqCst);
            self.legacy_key_used
                .store(false, std::sync::atomic::Ordering::SeqCst);
            return Ok(false);
        }

        if !self
            .legacy_key_used
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            Self::write_migration_marker_atomically(&self.path).await?;
            self.allow_legacy_integrity_key_fallback
                .store(false, std::sync::atomic::Ordering::SeqCst);
            return Ok(false);
        }

        // 1. Replay all entries using current legacy-enabled handle
        let entries = self.replay().await?;

        // 2. Ensure secure integrity key exists on disk
        let _secure_key = Self::load_or_create_integrity_key(&self.path).await?;

        // 3. Rewrite all entries using the secure key
        self.rewrite_as_v3(&entries).await?;

        // 4. Atomically write the migration marker file
        Self::write_migration_marker_atomically(&self.path).await?;

        // 5. Permanently disable legacy fallback and clear legacy_key_used flag
        self.allow_legacy_integrity_key_fallback
            .store(false, std::sync::atomic::Ordering::SeqCst);
        self.legacy_key_used
            .store(false, std::sync::atomic::Ordering::SeqCst);

        tracing::info!(
            "WAL segment {:?} successfully rekeyed from legacy static key to secure key.",
            self.path
        );

        Ok(true)
    }

    /// Opens an existing WAL file solely for read-only replay, without spawning
    /// a background write flusher actor or keeping write handles open.
    pub async fn open_read_only(
        path: impl AsRef<Path>,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<Self> {
        Self::open_read_only_with_config(
            path,
            WalConfig {
                key_manager,
                ..Default::default()
            },
        )
        .await
    }

    /// Opens an existing WAL file solely for read-only replay with explicit configuration.
    pub async fn open_read_only_with_config(
        path: impl AsRef<Path>,
        config: WalConfig,
    ) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let has_marker = Self::has_migration_marker(&path).await;
        let allow_legacy_fallback = if has_marker {
            false
        } else {
            config.allow_legacy_integrity_key_fallback
        };

        let (derived_key_manager, fallback_integrity_key) = if let Some(km) = config.key_manager {
            let uuid_bytes =
                Self::load_or_create_wal_uuid_with_gen(&path, config.id_gen.as_deref()).await?;
            (Some(Arc::new(km.derive_file_key(&uuid_bytes)?)), None)
        } else {
            let key = Self::load_or_create_integrity_key(&path).await?;
            (None, Some(key))
        };

        let file_len = config.io.len(&path).await.unwrap_or(0);

        Ok(Self {
            path,
            io: config.io.clone(),
            size: Arc::new(std::sync::atomic::AtomicU64::new(file_len)),
            header_written: Arc::new(std::sync::atomic::AtomicBool::new(file_len > 0)),
            key_manager: derived_key_manager,
            fallback_integrity_key,
            allow_legacy_integrity_key_fallback: Arc::new(std::sync::atomic::AtomicBool::new(
                allow_legacy_fallback,
            )),
            legacy_key_used: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            was_legacy_rekeyed: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            last_hmac: Arc::new(parking_lot::Mutex::new([0u8; 32])),
            v4: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            sync_appends: true,
            flusher_tx: std::sync::RwLock::new(None),
            flusher_task: std::sync::Mutex::new(None),
            keep_alive: None,
            sealed: Arc::new(std::sync::atomic::AtomicBool::new(true)),
            truncate_lock: Arc::new(crate::lsm::lock_order::OrderedMutex::new(
                crate::lsm::lock_order::RANK_WAL_TRUNCATE,
                (),
            )),
            poison_state: Arc::new(std::sync::atomic::AtomicU8::new(0)),
            in_flight_appends: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            telemetry: telemetry::new_cell(),
            next_wal_seq: Arc::new(std::sync::atomic::AtomicU64::new(1)),
            abandoned_append: parking_lot::Mutex::new(None),
            #[cfg(feature = "fault-injection")]
            faults: config.faults,
        })
    }

    /// Opens or creates a WAL file with an optional KeyManager.
    pub async fn open_with_key_manager(
        path: impl AsRef<Path>,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<Self> {
        Self::open_with_config(
            path,
            WalConfig {
                key_manager,
                ..Default::default()
            },
        )
        .await
    }

    /// Oeffnet ein WAL fuer den LSM-Schreibpfad (WP-S10, INV-W1).
    ///
    /// Identisch zu [`Wal::open_with_key_manager`], setzt aber das Flusher-Sammelfenster
    /// explizit. Der Flusher drainiert wartende Kommandos bereits per `try_recv`; ein
    /// zusaetzliches Warten auf einen leeren Kanal kostet nur Latenz (mind. 1 ms
    /// Timer-Aufloesung). `None` behaelt den Default von [`WalFlusherConfig`].
    pub async fn open_for_lsm(
        path: impl AsRef<Path>,
        key_manager: Option<Arc<KeyManager>>,
        flusher_window_micros: Option<u64>,
        telemetry: Option<telemetry::WalTelemetry>,
    ) -> Result<Self> {
        let config = WalConfig::for_lsm(key_manager, flusher_window_micros);
        Self::open_for_lsm_with_config(path, config, telemetry).await
    }

    /// Wie [`Wal::open_for_lsm`], mit vom Aufrufer ergänzter [`WalConfig::for_lsm`].
    pub(crate) async fn open_for_lsm_with_config(
        path: impl AsRef<Path>,
        config: WalConfig,
        telemetry: Option<telemetry::WalTelemetry>,
    ) -> Result<Self> {
        let wal = Self::open_with_config(path, config).await?;
        if let Some(telemetry) = telemetry {
            wal.set_telemetry(telemetry);
        }
        Ok(wal)
    }

    /// Opens or creates a WAL file with explicit configuration options.
    pub async fn open_with_config(path: impl AsRef<Path>, config: WalConfig) -> Result<Self> {
        let path = path.as_ref().to_path_buf();

        // Vor dem eigentlichen Öffnen der WAL-Datei: prüfen, ob ein Crash-Recovery aus
        // einem .bak-Backup nötig ist (z. B. Crash zwischen set_len(0) und V3-Rewrite).
        let io = config.io.clone();
        let _ = recover_from_bak_if_present(&io, &path).await?;

        // SD-09-CRYPTO-002: Use a persisted UUID v4 as file_id instead of the
        // filename.  This makes the WAL's cryptographic sub-key independent of
        // the filesystem path — renaming or moving the file cannot cause nonce-
        // reuse between two WAL instances sharing the same master key.
        let (derived_key_manager, fallback_integrity_key) = if let Some(km) = config.key_manager {
            let uuid_bytes =
                Self::load_or_create_wal_uuid_with_gen(&path, config.id_gen.as_deref()).await?;
            (Some(Arc::new(km.derive_file_key(&uuid_bytes)?)), None)
        } else {
            let key = Self::load_or_create_integrity_key(&path).await?;
            (None, Some(key))
        };

        let create_opts = VfsOpenOptions {
            read: true,
            write: true,
            create_new: true,
            append: true,
            ..Default::default()
        };
        let (file, is_new) = match io.open_async(&path, create_opts).await {
            Ok(file) => (WalFile::new(file), true),
            Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let open_opts = VfsOpenOptions {
                    read: true,
                    write: true,
                    create: true,
                    append: true,
                    ..Default::default()
                };
                let file = io
                    .open_async(&path, open_opts)
                    .await
                    .map_err(|e| ContextraError::Storage(format!("Failed to open WAL: {}", e)))?;
                (WalFile::new(file), false)
            }
            Err(e) => {
                return Err(ContextraError::Storage(format!(
                    "Failed to create WAL: {}",
                    e
                )));
            }
        };

        // 🛡️ SICHERUNG: Directory FSync (FIND-STO-004 / Task G)
        if is_new {
            file.sync_all().await.map_err(|e| {
                ContextraError::Storage(format!(
                    "WAL file fsync failed for {}: {}",
                    path.display(),
                    e
                ))
            })?;
            io.sync_parent_dir(&path).await?;
        }

        let file_len = file
            .len()
            .await
            .map_err(|e| ContextraError::Storage(e.to_string()))?;

        let has_marker = Self::has_migration_marker(&path).await;
        let allow_legacy_fallback = if has_marker {
            false
        } else {
            config.allow_legacy_integrity_key_fallback
        };

        let wal = Self {
            path: path.clone(),
            io: io.clone(),
            size: Arc::new(std::sync::atomic::AtomicU64::new(file_len)),
            header_written: Arc::new(std::sync::atomic::AtomicBool::new(file_len > 0)),
            key_manager: derived_key_manager,
            fallback_integrity_key,
            allow_legacy_integrity_key_fallback: Arc::new(std::sync::atomic::AtomicBool::new(
                allow_legacy_fallback,
            )),
            legacy_key_used: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            was_legacy_rekeyed: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            last_hmac: Arc::new(parking_lot::Mutex::new([0u8; 32])),
            v4: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            sync_appends: config.sync_appends,
            flusher_tx: std::sync::RwLock::new(None),
            flusher_task: std::sync::Mutex::new(None),
            keep_alive: config.keep_alive.clone(),
            sealed: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            truncate_lock: Arc::new(crate::lsm::lock_order::OrderedMutex::new(
                crate::lsm::lock_order::RANK_WAL_TRUNCATE,
                (),
            )),
            poison_state: Arc::new(std::sync::atomic::AtomicU8::new(0)),
            in_flight_appends: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            telemetry: telemetry::new_cell(),
            next_wal_seq: Arc::new(std::sync::atomic::AtomicU64::new(1)),
            abandoned_append: parking_lot::Mutex::new(None),
            #[cfg(feature = "fault-injection")]
            faults: config.faults,
        };

        // Neue (leere) Segmente nehmen das konfigurierte Format an; verschlüsselt nie V4.
        if file_len == 0 && wal.key_manager.is_none() && config.write_format == WalVersion::V4 {
            wal.v4.store(true, std::sync::atomic::Ordering::SeqCst);
        }

        wal.enable_flusher_with_config(file, config.flusher_config)?;

        // If file is not empty, find the last valid HMAC to continue the chain
        if file_len > 0 {
            let (entries, version) = wal.replay_with_size_and_version(file_len).await?;
            let want_v4 = wal.key_manager.is_none() && config.write_format == WalVersion::V4;
            if version == WalVersion::V4 {
                wal.v4.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            if entries.is_empty() && file_len < 4 && want_v4 {
                // Abgerissener Header-Schreibvorgang: leeres Segment neu beginnen.
                wal.truncate(0, [0u8; 32]).await?;
                wal.v4.store(true, std::sync::atomic::Ordering::SeqCst);
            } else if version < config.min_wal_version || version < WalVersion::V3 {
                tracing::info!(
                    "WAL {:?} format detected at {:?}. Will be rewritten as V3 after successful replay.",
                    version,
                    wal.path
                );
                let bak_suffix = match version {
                    WalVersion::V1 => "v1.bak",
                    WalVersion::V2 => "v2.bak",
                    WalVersion::V3 | WalVersion::V4 => "v3.bak",
                };
                let bak_path = PathBuf::from(format!("{}.{}", wal.path.display(), bak_suffix));
                // copy_durable: tmp + fsync + rename + Verzeichnis-fsync VOR der Truncation der Original-WAL.
                let copy_res = wal.io.copy_durable(&wal.path, &bak_path).await;
                let rewrite_res = wal.rewrite_as_v3(&entries).await;

                if copy_res.is_err() || rewrite_res.is_err() {
                    if config.min_wal_version > WalVersion::V1 || version < config.min_wal_version {
                        let err_msg = match (copy_res, rewrite_res) {
                            (Err(e), _) => {
                                format!("Failed to create backup copy {:?}: {}", bak_path, e)
                            }
                            (_, Err(e)) => format!("Failed to rewrite WAL as V3: {}", e),
                            (Ok(_), Ok(_)) => {
                                "Unexpected state during backup and rewrite".to_string()
                            }
                        };
                        return Err(ContextraError::invalid_input(format!(
                            "Configuration error: WAL version {:?} is below min_wal_version {:?} and migration failed: {}",
                            version, config.min_wal_version, err_msg
                        )));
                    } else {
                        rewrite_res?;
                    }
                }
            } else {
                let (verified_end, last_hmac) =
                    if let Some((_, last_entry, end_pos)) = entries.last() {
                        (*end_pos, last_entry.checksum)
                    } else if file_len >= 4 {
                        (4u64, [0u8; 32])
                    } else {
                        (0u64, [0u8; 32])
                    };

                if verified_end < file_len {
                    let discarded_bytes = file_len - verified_end;
                    tracing::warn!(
                        wal_path = %wal.path.display(),
                        discarded_bytes,
                        verified_end,
                        file_len = file_len,
                        "Truncating torn WAL write tail on open"
                    );
                    wal.truncate(verified_end, last_hmac).await?;
                } else {
                    let mut guard = wal.last_hmac.lock();
                    *guard = last_hmac;
                }
            }

            let next_seq = entries
                .last()
                .map(|(_, last_entry, _)| last_entry.seq_no.saturating_add(1))
                .unwrap_or(1);
            wal.next_wal_seq
                .store(next_seq, std::sync::atomic::Ordering::SeqCst);
        }

        Ok(wal)
    }

    /// Liefert die nächste lückenlose WAL-Sequenznummer dieses Segments (`last_verified_seq + 1`,
    /// bzw. `1` bei leerem Segment). Wird erst nach bestätigtem Append fortgeschrieben.
    pub fn next_wal_seq(&self) -> u64 {
        self.next_wal_seq.load(std::sync::atomic::Ordering::Acquire)
    }

    /// Helper to expose integrity key for tests
    pub fn size(&self) -> u64 {
        self.size.load(std::sync::atomic::Ordering::Relaxed)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn is_sealed(&self) -> bool {
        self.sealed.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Fault-Regeln dieser Instanz.
    #[cfg(feature = "fault-injection")]
    pub fn faults(&self) -> &WalFaults {
        &self.faults
    }

    /// Gibt an, ob das Handle vergiftet ist.
    pub fn is_poisoned(&self) -> bool {
        self.poison_state.load(std::sync::atomic::Ordering::SeqCst) != 0
    }

    /// Gibt die typisierte Ursache des Poisoning zurück, sofern vorhanden.
    pub fn poison_cause(&self) -> Option<PoisonCause> {
        let code = self.poison_state.load(std::sync::atomic::Ordering::SeqCst);
        PoisonCause::from_u8(code)
    }

    /// Vergiftet das Handle mit der angegebenen typisierten Ursache.
    ///
    /// Das erste Setzen gewinnt (`compare_exchange`), um die primäre Ursache deterministisch zu bewahren.
    pub fn poison_with_cause(&self, cause: PoisonCause) {
        let _ = self.poison_state.compare_exchange(
            0,
            cause.to_u8(),
            std::sync::atomic::Ordering::SeqCst,
            std::sync::atomic::Ordering::SeqCst,
        );
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn poison_for_test(&self) {
        self.poison_state
            .store(1, std::sync::atomic::Ordering::SeqCst);
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn allow_legacy_fallback_for_test(&self) -> bool {
        self.allow_legacy_integrity_key_fallback
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Returns whether the legacy fallback integrity key was used when replaying this WAL.
    pub(crate) fn legacy_key_used(&self) -> bool {
        self.legacy_key_used
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    #[cfg(any(test, feature = "test-hooks"))]
    pub fn legacy_key_used_for_test(&self) -> bool {
        self.legacy_key_used()
    }

    pub fn was_legacy_rekeyed(&self) -> bool {
        self.was_legacy_rekeyed
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Truncates any uncommitted entries appearing after the last committed `TxEnd` marker in the WAL.
    ///
    /// Returns the number of bytes truncated.
    ///
    /// **Policy Note**: `truncate_uncommitted_tail` is NOT invoked during `Wal::open`.
    /// Transaction commitment policy belongs in the higher LSM/Store layer; low-level
    /// WAL unit tests and single-operation Put loggers write entries without explicit `TxEnd` markers.
    /// In-flight transactions (Puts without `TxEnd`) left behind after a crash are pruned on demand by LSM recovery.
    pub async fn truncate_uncommitted_tail(&self) -> Result<u64> {
        let entries = self.replay().await?;
        let current_len = self.size();

        let mut last_tx_end: Option<(WalEntry, u64)> = None;
        for (_, entry, pos) in &entries {
            if matches!(entry.op, WalOp::TxEnd { .. }) {
                last_tx_end = Some((entry.clone(), *pos));
            }
        }

        if let Some((last_entry, last_pos)) = last_tx_end {
            if last_pos < current_len {
                let truncated_bytes = current_len - last_pos;
                self.truncate(last_pos, last_entry.checksum).await?;
                return Ok(truncated_bytes);
            }
        }

        Ok(0)
    }

    /// Prüft zentral vor Schreib-, Truncate- oder Rewrite-Operationen, ob das WAL-Handle
    /// beschreibbar ist (weder versiegelt noch vergiftet).
    ///
    /// Bei `allow_when_torn == true` wird ein behebbarer `PoisonCause::TornWrite`-Zustand
    /// zugelassen (für `recover_from_poison_locked` -> `truncate_inner`), während alle
    /// irreversiblen Ursachen (`FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged`)
    /// und versiegelte Segmente deterministisch abgewiesen werden (`INV-FSYNC-1`).
    pub(crate) fn ensure_writable(&self, allow_when_torn: bool) -> Result<()> {
        if self.is_sealed() {
            return Err(ContextraError::Storage(format!(
                "WAL segment {} is sealed and read-only",
                self.path.display()
            )));
        }
        if let Some(cause) = self.poison_cause() {
            if !(allow_when_torn && cause == PoisonCause::TornWrite) {
                return Err(error::poisoned(cause));
            }
        }
        Ok(())
    }

    /// Stellt ein mit `PoisonCause::TornWrite` vergiftetes `Wal`-Handle nach einem partiellen Schreibabbruch wieder her.
    ///
    /// Re-verifiziert den physischen Dateizustand per Replay gegen die letzte gültige HMAC-Kette,
    /// aktualisiert `size` und `last_hmac` auf den verifizierten Endzustand, schneidet verwaiste / partielle
    /// Bytes am Dateiende physisch ab und setzt den Poison-Zustand auf `0` (nicht vergiftet) zurück.
    ///
    /// **Dies ist der einzige erlaubte Mechanismus, um ein vergiftetes `Wal`-Handle wieder in Betrieb zu nehmen.**
    /// Gemäß `docs/SPEC.md` Anhang A (`E-FSYNC-1`) und `ADR-002` sind alle anderen Ursachen
    /// (`FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged`) pro Handle-Instanz
    /// **irreversibel**. Ein Wiederherstellungsversuch für diese Ursachen wird deterministisch mit einem Fehler abgewiesen.
    ///
    /// # Errors
    /// Gibt einen Fehler zurück, wenn:
    /// - Das Handle mit einer irreversiblen Ursache vergiftet ist (`FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged`).
    /// - Das Replay fehlschlägt oder die HMAC-Kette vor dem verifizierten Ende inkonsistent ist.
    /// - Das Dateisystem-Truncate fehlschlägt.
    ///
    /// # Crash
    /// Bricht die Wiederherstellung während des Dateisystem-Truncates ab, bleibt das Handle vergiftet.
    /// Ein erneuter Start liest beim nächsten Öffnen das WAL bis zum letzten gültigen HMAC-Präfix ein.
    pub async fn recover_from_poison(&self) -> Result<()> {
        let guard = self.lock_truncate().await;
        self.recover_from_poison_locked(&guard).await
    }

    /// Wie `recover_from_poison`, aber unter einem bereits gehaltenen `truncate_lock`-Zeugen.
    ///
    /// Das Poison bleibt während des Truncates gesetzt (Appends bleiben abgewiesen) und wird
    /// erst nach Erfolg per CAS `TornWrite -> 0` gelöscht. Es gibt kein poison-freies Fenster.
    pub(crate) async fn recover_from_poison_locked(
        &self,
        guard: &io::TruncateGuard<'_>,
    ) -> Result<()> {
        self.check_truncate_guard(guard)?;
        let cause = match self.poison_cause() {
            Some(c) => c,
            None => return Ok(()),
        };

        if cause != PoisonCause::TornWrite {
            return Err(ContextraError::Storage(format!(
                "Irreversible WAL poison state ({cause:?}); handle cannot be recovered into service (E-FSYNC-1, INV-FSYNC-1)"
            )));
        }

        // Replay all entries up to the last valid HMAC-verified entry
        let entries = self.replay().await?;

        let file_len = self.io.len(&self.path).await.map_err(|e| {
            ContextraError::Storage(format!("Failed to stat WAL for poison recovery: {e}"))
        })?;

        let (verified_offset, verified_hmac) =
            if let Some((_, last_entry, end_pos)) = entries.last() {
                (*end_pos, last_entry.checksum)
            } else if file_len >= 4
                && self
                    .header_written
                    .load(std::sync::atomic::Ordering::Acquire)
            {
                (4u64, [0u8; 32])
            } else {
                (0u64, [0u8; 32])
            };

        if verified_offset > file_len {
            return Err(ContextraError::wal_corruption(
                verified_offset,
                "Verified end offset exceeds physical file length during poison recovery",
            ));
        }

        // Der Flusher nimmt den Truncate im Zustand TornWrite an (allow_when_torn). Schlägt er fehl,
        // setzt er den Zustand irreversibel auf TruncateFailed; wir geben den Fehler weiter.
        self.truncate_inner(verified_offset, verified_hmac, true)
            .await?;

        // Erst nach erfolgreichem Truncate das Poison löschen.
        self.poison_state
            .compare_exchange(
                PoisonCause::TornWrite.to_u8(),
                0,
                std::sync::atomic::Ordering::SeqCst,
                std::sync::atomic::Ordering::SeqCst,
            )
            .map_err(|actual| {
                ContextraError::Storage(format!(
                    "WAL poison state changed during torn-write recovery (now {actual}); handle stays poisoned"
                ))
            })?;

        self.size
            .store(verified_offset, std::sync::atomic::Ordering::SeqCst);
        let verified_next_seq = entries
            .last()
            .map(|(_, last_entry, _)| last_entry.seq_no.saturating_add(1))
            .unwrap_or(1);
        self.next_wal_seq
            .store(verified_next_seq, std::sync::atomic::Ordering::SeqCst);
        let mut hmac_guard = self.last_hmac.lock();
        *hmac_guard = verified_hmac;

        Ok(())
    }
}

#[cfg(contextra_loom)]
impl Wal {
    pub fn open_loom() -> Self {
        let wal = Self {
            path: PathBuf::from("loom.wal"),
            io: crate::io_seam::StoreIo::default(),
            size: Arc::new(std::sync::atomic::AtomicU64::new(0)),
            header_written: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            key_manager: None,
            fallback_integrity_key: Some([1u8; 32]),
            allow_legacy_integrity_key_fallback: Arc::new(std::sync::atomic::AtomicBool::new(
                false,
            )),
            legacy_key_used: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            was_legacy_rekeyed: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            last_hmac: Arc::new(parking_lot::Mutex::new([0u8; 32])),
            v4: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            sync_appends: true,
            flusher_tx: std::sync::RwLock::new(None),
            flusher_task: std::sync::Mutex::new(None),
            keep_alive: None,
            sealed: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            truncate_lock: Arc::new(crate::lsm::lock_order::OrderedMutex::new(
                crate::lsm::lock_order::RANK_WAL_TRUNCATE,
                (),
            )),
            poison_state: Arc::new(std::sync::atomic::AtomicU8::new(0)),
            in_flight_appends: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            telemetry: telemetry::new_cell(),
            next_wal_seq: Arc::new(std::sync::atomic::AtomicU64::new(1)),
            abandoned_append: parking_lot::Mutex::new(None),
            #[cfg(feature = "fault-injection")]
            faults: WalFaults::default(),
        };
        if let Err(e) = wal.enable_flusher_with_config(
            WalFile::new(file::loom_mem_file()),
            WalFlusherConfig {
                batch_window_micros: 0,
                queue_capacity: DEFAULT_WAL_QUEUE_CAPACITY,
            },
        ) {
            tracing::error!("Failed to enable flusher in loom: {e}");
        }
        wal
    }
}
