//! # `MANIFEST` (Ring 1)
//!
//! Nennt alle Dateien, die zum Store gehören, und den WAL-Schnitt. Format und Veröffentlichung
//! stehen in [`v3`]; [`Manifest`] macht daraus einen Schreiber für nebenläufige Tasks.

// WP-S6: Längen- und Offsetfelder im Format nie mit `as` abschneiden (`try_from` nutzen).
#![deny(clippy::cast_possible_truncation)]

mod artifacts;
pub(crate) mod v3;

use crate::compaction::deadline::DeadlineClock;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use contextra_types::{CommitSeq, ContextraError, PoisonCauseKind, ProfileId, Result};

use crate::io_seam::StoreIo;
use crate::lsm::lock_order::{OrderedMutex, RANK_MANIFEST_MUTEX};
use crate::wal::mfw5::WalCheckpoint;

pub use artifacts::{FusedFlushArtifacts, SegmentRef};
pub(crate) use v3::{ManifestEdit, WalPosition};

/// Konvertiert eine aus persistentem Store-Format gelesene Sequenznummer in [`CommitSeq`].
#[inline]
pub(crate) const fn wire_seq_to_commit(raw: u64) -> CommitSeq {
    CommitSeq::from_wire(raw)
}

/// Stand einer Generation, wie ihn die übrigen Teile des Stores lesen.
#[derive(Debug, Clone)]
pub(crate) struct ManifestState {
    manifest: Arc<v3::ManifestV3>,
    artifacts: Arc<FusedFlushArtifacts>,
    /// Bis hierhin bilden die Segmente die Sichten vollständig ab.
    artifacts_seq: CommitSeq,
}

impl ManifestState {
    fn new(manifest: v3::ManifestV3) -> Result<Self> {
        let (artifacts_seq, artifacts) = match manifest.extension(v3::EXT_DERIVED_FILES) {
            Some(bytes) => artifacts::decode(bytes)?,
            None => (CommitSeq::ZERO, FusedFlushArtifacts::default()),
        };
        Ok(Self {
            manifest: Arc::new(manifest),
            artifacts: Arc::new(artifacts),
            artifacts_seq,
        })
    }

    /// Höchste je veröffentlichte Zeit.
    pub(crate) fn clock_hwm_unix_ms(&self) -> u64 {
        self.manifest.clock_hwm_unix_ms
    }

    /// Grabsteinstempel der SSTable `path`, 0 wenn unbekannt.
    pub(crate) fn oldest_tombstone_ms(&self, path: &Path) -> u64 {
        let name = path.file_name().and_then(|name| name.to_str());
        self.manifest
            .ssts()
            .iter()
            .find(|entry| name == Some(entry.file_name().as_str()))
            .map_or(0, |entry| entry.oldest_tombstone_unix_ms)
    }

    /// Dateinamen der lebenden SSTables.
    pub(crate) fn sst_names(&self) -> BTreeSet<String> {
        self.manifest
            .ssts()
            .iter()
            .map(v3::SstEntry::file_name)
            .collect()
    }

    /// Dateinamen aller SSTables, Segmente und HNSW-Snapshots.
    pub(crate) fn file_names(&self) -> BTreeSet<String> {
        let mut names = self.artifacts.file_names();
        names.extend(self.manifest.ssts().iter().map(v3::SstEntry::file_name));
        names
    }

    /// Segmente und HNSW-Snapshots des letzten Flushs.
    pub(crate) fn latest_artifacts(&self) -> &FusedFlushArtifacts {
        &self.artifacts
    }

    /// Obere Schranke der Segmentkette.
    pub(crate) fn artifacts_seq(&self) -> CommitSeq {
        self.artifacts_seq
    }

    /// Schnitt des letzten Flushs; `None`, solange es keinen gab.
    pub(crate) fn wal_checkpoint(&self) -> Option<WalCheckpoint> {
        let checkpoint = self.manifest.checkpoint();
        (checkpoint.min_replay_offset > 0).then_some(checkpoint)
    }

    /// Alles bis hierhin steht vollständig in SSTables.
    pub(crate) fn applied_seq(&self) -> CommitSeq {
        self.manifest.checkpoint().retired_hwm_seq
    }

    /// Segmentstand zum Wiederherstellen der Sichten. `None`, wenn es keinen Flush gab oder den
    /// Segmenten Frames fehlen, die das WAL nicht mehr hat.
    pub(crate) fn restorable_views_seq(&self) -> Option<CommitSeq> {
        let applied = self.applied_seq();
        (applied > CommitSeq::ZERO && self.artifacts_seq == applied).then_some(applied)
    }

    /// Siehe [`v3::ManifestV3::confirmed_wal`].
    pub(crate) fn confirmed_wal(&self) -> WalPosition {
        self.manifest.confirmed_wal()
    }

    /// Eindeutige 16-Byte-Kennung dieses Stores (`store_id`).
    pub(crate) fn store_id(&self) -> [u8; 16] {
        self.manifest.store_id()
    }

    /// Verankerte Schlüssel-Epoche im `MANIFEST` (`0`, solange kein Schlüsselregister verankert ist).
    pub(crate) fn epoch_kek_id(&self) -> u64 {
        self.manifest.epoch_kek_id()
    }

    /// `true`, wenn das `MANIFEST` `INCOMPAT_DOC_DEK` trägt.
    pub(crate) fn doc_dek(&self) -> bool {
        self.manifest.doc_dek()
    }

    /// `true`, wenn das `MANIFEST` `INCOMPAT_SEALED_SINCE_GENESIS` trägt.
    pub(crate) fn sealed_since_genesis(&self) -> bool {
        self.manifest.sealed_since_genesis()
    }
}

/// Wie weit das WAL mit `fsync` bestätigt ist. Der WAL-Aktor meldet es, jede Veröffentlichung
/// übernimmt es ins `MANIFEST`.
#[derive(Debug, Default)]
pub(crate) struct ConfirmedWal(AtomicU64);

impl ConfirmedWal {
    /// Nur nach geglücktem `fsync` aufrufen; ein älterer Stand ändert nichts.
    pub(crate) fn advance(&self, end: WalPosition) {
        // Segment oben, Offset unten, damit beides zusammen wechselt. Ein zu kleiner Offset
        // bestätigt nur weniger.
        let offset = u32::try_from(end.offset).unwrap_or(u32::MAX);
        let packed = (u64::from(end.seg_id) << 32) | u64::from(offset);
        self.0.fetch_max(packed, Ordering::AcqRel);
    }

    fn get(&self) -> WalPosition {
        let packed = self.0.load(Ordering::Acquire);
        WalPosition {
            seg_id: u32::try_from(packed >> 32).unwrap_or(u32::MAX),
            offset: packed & u64::from(u32::MAX),
        }
    }
}

/// Schreiber des `MANIFEST` für nebenläufige Tasks.
///
/// Eine Veröffentlichung läuft auch dann zu Ende, wenn ihr Aufrufer verworfen wird; Platte und
/// Speicher laufen so nicht auseinander.
#[derive(Clone)]
pub struct Manifest {
    inner: Arc<Inner>,
}

struct Inner {
    #[cfg(any(test, feature = "test-hooks"))]
    io: StoreIo,
    dir: PathBuf,
    deadline_clock: Arc<DeadlineClock>,
    store: Arc<OrderedMutex<v3::ManifestStore>>,
    state: parking_lot::RwLock<ManifestState>,
    poison: OnceLock<PoisonCauseKind>,
    confirmed_wal: Arc<ConfirmedWal>,
}

impl std::fmt::Debug for Manifest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Manifest")
            .field("dir", &self.inner.dir)
            .finish_non_exhaustive()
    }
}

/// Zugang zum `MANIFEST` beim Öffnen: Schlüssel und Uhr des Stores.
pub(crate) struct ManifestAccess {
    pub(crate) io: StoreIo,
    pub(crate) dir: PathBuf,
    pub(crate) clock: Arc<dyn contextra_ports::Clock>,
    pub(crate) mac_key: Option<v3::ManifestMacKey>,
}

impl ManifestAccess {
    /// `key_manager` ist `None` in einem unverschlüsselten Store.
    pub(crate) fn new(
        io: StoreIo,
        dir: &Path,
        clock: Arc<dyn contextra_ports::Clock>,
        key_manager: Option<&contextra_crypto::KeyManager>,
    ) -> Result<Self> {
        let mac_key = match key_manager {
            Some(km) => Some(v3::ManifestMacKey::new(*km.derive_subkey(MAC_KEY_INFO)?)),
            None => None,
        };
        Ok(Self {
            io,
            dir: dir.to_path_buf(),
            clock,
            mac_key,
        })
    }

    /// Legt das `MANIFEST` eines neuen Stores ohne Dokument-DEK-Flags an (Test-Kompatibilität).
    #[cfg(test)]
    pub(crate) async fn create(self, store_id: [u8; 16], profile: ProfileId) -> Result<Manifest> {
        self.create_with_flags(store_id, profile, false).await
    }

    /// Legt das `MANIFEST` eines neuen Stores an. Bei `sealed_since_genesis == true` werden
    /// `INCOMPAT_DOC_DEK | INCOMPAT_SEALED_SINCE_GENESIS` gesetzt.
    pub(crate) async fn create_with_flags(
        self,
        store_id: [u8; 16],
        profile: ProfileId,
        sealed_since_genesis: bool,
    ) -> Result<Manifest> {
        blocking(move || {
            let deadline = DeadlineClock::resume(Arc::clone(&self.clock), 0);
            let now = deadline.now_unix_ms();
            let (io, mac_key) = (self.io.clone(), self.mac_key.clone());
            let store = v3::ManifestStore::create_with_flags(
                io,
                &self.dir,
                store_id,
                profile,
                mac_key,
                now,
                sealed_since_genesis,
            )?;
            Manifest::new(self, store, deadline)
        })
        .await
    }

    /// Liest das vorhandene `MANIFEST` und schreibt es neu, bevor die Recovery etwas entfernt.
    pub(crate) async fn open(self) -> Result<Manifest> {
        blocking(move || {
            let vfs = self.io.vfs();
            let loaded = v3::load(vfs.as_ref(), &self.dir, self.mac_key.as_ref())?
                .ok_or_else(|| ContextraError::Internal("MANIFEST verschwunden".into()))?;
            // Vor dem Neuschreiben prüfen, dass auch die Erweiterungen lesbar und alle SSTables
            // da sind.
            ManifestState::new(loaded.clone())?;
            loaded.verify_ssts(vfs.as_ref(), &self.dir)?;
            let highest = vfs
                .list_dir(&self.dir)?
                .iter()
                .filter_map(|name| v3::parse_sst_file_name(name))
                .max();
            let deadline = DeadlineClock::resume(Arc::clone(&self.clock), loaded.clock_hwm_unix_ms);
            let now = deadline.now_unix_ms();
            let (io, mac_key) = (self.io.clone(), self.mac_key.clone());
            let store = v3::ManifestStore::resume(io, &self.dir, loaded, mac_key, highest, now)?;
            Manifest::new(self, store, deadline)
        })
        .await
    }
}

/// Bindet den MAC des `MANIFEST` an den Store-Schlüssel.
const MAC_KEY_INFO: &[u8] = b"CTX-MAN-MAC-V3";

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ContextraError::Storage(format!("MANIFEST-Task: {e}").into()))?
}

impl Manifest {
    fn new(
        access: ManifestAccess,
        store: v3::ManifestStore,
        deadline_clock: DeadlineClock,
    ) -> Result<Self> {
        let state = ManifestState::new(store.current().clone())?;
        Ok(Self {
            inner: Arc::new(Inner {
                #[cfg(any(test, feature = "test-hooks"))]
                io: access.io,
                dir: access.dir,
                deadline_clock: Arc::new(deadline_clock),
                store: Arc::new(OrderedMutex::new(RANK_MANIFEST_MUTEX, store)),
                state: parking_lot::RwLock::new(state),
                poison: OnceLock::new(),
                confirmed_wal: Arc::default(),
            }),
        })
    }

    /// Fristuhr des Stores; setzt den zuletzt veröffentlichten Zeitstand fort.
    pub(crate) fn deadline_clock(&self) -> Arc<DeadlineClock> {
        Arc::clone(&self.inner.deadline_clock)
    }

    /// Stand der zuletzt veröffentlichten Generation.
    pub(crate) fn state(&self) -> ManifestState {
        self.inner.state.read().clone()
    }

    /// Grund, aus dem das `MANIFEST` nichts mehr annimmt (`INV-FSYNC-1`).
    pub(crate) fn poison_cause(&self) -> Option<PoisonCauseKind> {
        self.inner.poison.get().copied()
    }

    /// Gemeinsamer Stand der bestätigten WAL-Grenze.
    pub(crate) fn confirmed_wal(&self) -> Arc<ConfirmedWal> {
        Arc::clone(&self.inner.confirmed_wal)
    }

    /// Vergibt eine Kennung für eine neue SSTable und liefert deren Pfad.
    pub(crate) async fn allocate_sst(&self) -> Result<PathBuf> {
        let id = self.inner.store.lock().await.allocate_sst_id()?;
        Ok(self.inner.dir.join(v3::sst_file_name(id)))
    }

    /// Veröffentlicht `edit` als neue Generation. `Ok` heißt dauerhaft.
    ///
    /// # Errors
    /// Ohne [`Self::poison_cause`] gilt der bisherige Stand weiter. Sonst ist offen, welche der
    /// beiden Fassungen auf der Platte steht; dann keine Datei entfernen.
    pub(crate) async fn publish(&self, edit: ManifestEdit) -> Result<()> {
        // Der Task besitzt die Sperre und führt den Stand im Speicher selbst nach. So bleibt
        // beides beieinander, wenn der Aufrufer verworfen wird.
        let mut store = self.inner.store.lock_owned().await;
        let inner = Arc::clone(&self.inner);
        let task = tokio::task::spawn_blocking(move || {
            let now_unix_ms = inner.deadline_clock.now_unix_ms();
            let edit = edit.confirmed_wal(inner.confirmed_wal.get());
            let published = store.publish(edit, now_unix_ms);
            if let Some(cause) = store.poison_cause() {
                inner.poison.get_or_init(|| cause);
            }
            published?;
            let state = ManifestState::new(store.current().clone())?;
            #[cfg(any(test, feature = "test-hooks"))]
            let checked = state.clone();
            *inner.state.write() = state;
            drop(store);
            #[cfg(any(test, feature = "test-hooks"))]
            inner.io.verify_manifest_files(&checked)?;
            Ok(())
        });
        match task.await {
            Ok(published) => published,
            Err(error) => {
                // Ob geschrieben wurde, ist unbekannt: fail-closed.
                let cause = PoisonCauseKind::WriteFailed;
                self.inner.poison.get_or_init(|| cause);
                Err(ContextraError::Storage(
                    format!("MANIFEST-Task: {error}").into(),
                ))
            }
        }
    }
}

/// Ergebnis der schreibfreien Prüfung eines Store-Verzeichnisses (`D-92`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StoreOpenKind {
    /// Kein Store vorhanden.
    Fresh,
    /// `MANIFEST` v3 vorhanden, Inhalt noch ungeprüft.
    Existing,
}

/// Prüft `dir`, ohne etwas zu verändern, und lehnt ältere Bestände ab.
///
/// # Errors
/// `UnsupportedStoreVersion` für ältere Formate von `MANIFEST` und WAL sowie für Daten ohne
/// `MANIFEST`, `SegmentCorrupt` für ein `MANIFEST` mit unbekannter Kennung.
pub(crate) async fn inspect_store_format(dir: &Path, io: &StoreIo) -> Result<StoreOpenKind> {
    if !io.exists(dir).await? {
        return Ok(StoreOpenKind::Fresh);
    }
    let mut kind = StoreOpenKind::Fresh;
    let mut has_data = false;
    for path in io.read_dir(dir).await? {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == v3::FILE_NAME {
            kind = StoreOpenKind::Existing;
        }
        has_data |= name.ends_with(".sst")
            || name.ends_with(".wal")
            || name == "wal.log"
            || ((name.starts_with("wal_") || name.starts_with("wal-")) && name.ends_with(".log"));
    }
    match kind {
        StoreOpenKind::Existing => v3::check_format(io.vfs().as_ref(), dir)?,
        StoreOpenKind::Fresh if has_data => {
            return Err(ContextraError::UnsupportedStoreVersion {
                found: "Datendateien ohne MANIFEST".into(),
            })
        }
        StoreOpenKind::Fresh => {}
    }
    Ok(kind)
}

/// Einstieg für Fuzzing: liest das `MANIFEST` in `dir`, ohne etwas zu verändern.
///
/// # Errors
/// Wie beim Öffnen des Stores.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn fuzz_load(dir: &Path) -> Result<()> {
    let env = crate::io_seam::StoreEnv::system();
    if let Some(loaded) = v3::load(env.io.vfs().as_ref(), dir, None)? {
        ManifestState::new(loaded)?;
    }
    Ok(())
}
