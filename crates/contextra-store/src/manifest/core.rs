//! # Manifest-Kernlogik (Ring 1)
//!
//! Serialisiert und deserialisiert Manifest-Eintraege fuer Dateiaustausch und Compaction.

// FILE-CONTEXT
// STAND: 2026-09-29 (S-01 / T-04)
// ZWECK: Kernimplementierung des Manifests zum Lesen, Schreiben, Rollover und Reconstruct aktiver SSTables.
// INVARIANTEN: Atomare Schreiboperationen via Buffer & Sync; Tail-Truncation Recovery bei unvollständigem Frame am EOF.
// HOTSPOTS: load, reconstruct_valid_sstables, append_batch
// `Replace` enthält kein gespeichertes Rank-Feld; die interne Recovery-Reihenfolge wird aus der Operationsfolge rekonstruiert.

use crate::io_seam::append_file::{AppendFile, IoFault};
use contextra_ports::VfsOpenOptions;
use contextra_types::{ContextraError, Result};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::entry::ManifestEntry;
use super::recovery::is_valid_tail_truncation_candidate;
use super::state::ManifestState;
use super::MAX_MANIFEST_ENTRY_SIZE;
use crate::io_seam::StoreIo;

pub const MANIFEST_HEADER_MAGIC: &[u8; 4] = b"CMAN";
pub const LEGACY_MANIFEST_HEADER_MAGIC: &[u8; 4] = b"MFMN";
pub const CURRENT_MANIFEST_VERSION: u8 = 2;
/// Verbindlicher Format-Marker ab `V3` (`SPEC §5.1`, `D-92`).
pub const STORE_FORMAT: u32 = 8;

/// Ergebnis der schreibfreien Format-Prüfung eines Store-Verzeichnisses (`D-92`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum StoreOpenKind {
    /// Leeres Verzeichnis — wird als `store_format = 8` neu angelegt.
    Fresh,
    /// Bestehender Store mit bestätigtem `store_format = 8`.
    Existing { state: Box<ManifestState> },
}

async fn append_durable(
    file: Arc<parking_lot::Mutex<AppendFile>>,
    bytes: Vec<u8>,
) -> std::result::Result<(), IoFault> {
    tokio::task::spawn_blocking(move || file.lock().append_durable(&bytes))
        .await
        .map_err(|error| IoFault::TaskFailed(error.to_string()))?
}

async fn truncate_durable(file: Arc<parking_lot::Mutex<AppendFile>>, len: u64) -> Result<()> {
    tokio::task::spawn_blocking(move || file.lock().truncate_durable(len))
        .await
        .map_err(|error| {
            ContextraError::Storage(format!("Manifest truncate task failed: {error}").into())
        })?
        .map_err(ContextraError::Io)
}

async fn read_append_file(file: Arc<parking_lot::Mutex<AppendFile>>) -> Result<Vec<u8>> {
    tokio::task::spawn_blocking(move || file.lock().read_all())
        .await
        .map_err(|error| {
            ContextraError::Storage(format!("Manifest read task failed: {error}").into())
        })?
        .map_err(ContextraError::Io)
}

async fn sync_all_file(file: Arc<parking_lot::Mutex<AppendFile>>) -> Result<()> {
    tokio::task::spawn_blocking(move || file.lock().sync_all())
        .await
        .map_err(|error| {
            ContextraError::Storage(format!("Manifest sync task failed: {error}").into())
        })?
        .map_err(|error| ContextraError::Storage(error.to_string().into()))
}

/// Schreibt den gültigen Bestand des MANIFEST neu und öffnet das Ergebnis.
async fn harden_manifest(
    path: &Path,
    io: &StoreIo,
    mut bytes: Vec<u8>,
    valid_offset: usize,
) -> Result<Arc<parking_lot::Mutex<AppendFile>>> {
    bytes.truncate(valid_offset);
    let io = io.clone();
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let has_header = bytes.starts_with(MANIFEST_HEADER_MAGIC)
            || bytes.starts_with(LEGACY_MANIFEST_HEADER_MAGIC);
        crate::io_seam::harden_frames(
            &io,
            &path,
            crate::io_seam::temp_path_for(&path),
            crate::io_seam::IoWriteCategory::Manifest,
            &crate::io_seam::FramedFile {
                bytes: &bytes,
                header_len: if has_header { 5 } else { 0 },
                frame_overhead: 4,
                min_len: 0,
            },
        )?;
        let options = VfsOpenOptions {
            read: true,
            write: true,
            ..Default::default()
        };
        let file = io.open(&path, &options)?;
        let len = file.len().map_err(ContextraError::Io)?;
        Ok(Arc::new(parking_lot::Mutex::new(AppendFile::new(
            file, len,
        ))))
    })
    .await
    .map_err(|error| {
        ContextraError::Storage(format!("Manifest rewrite task failed: {error}").into())
    })?
}

fn has_crc_mismatch(raw: &[u8]) -> bool {
    let Some(crc_bytes) = raw.get(..4) else {
        return false;
    };
    let Ok(crc_bytes) = <[u8; 4]>::try_from(crc_bytes) else {
        return false;
    };
    let Some(payload) = raw.get(4..) else {
        return false;
    };
    u32::from_le_bytes(crc_bytes) != crc32fast::hash(payload)
}

fn parse_manifest_bytes(data: &[u8]) -> Result<(Vec<ManifestEntry>, usize, u8)> {
    if data.is_empty() {
        return Ok((Vec::new(), 0, CURRENT_MANIFEST_VERSION));
    }
    let mut pos = 0usize;
    let mut version = 0u8;
    let has_current_header = data.get(..4) == Some(MANIFEST_HEADER_MAGIC.as_slice());
    let has_legacy_header = data.get(..4) == Some(LEGACY_MANIFEST_HEADER_MAGIC.as_slice());
    if data.len() >= 5 && (has_current_header || has_legacy_header) {
        version = *data
            .get(4)
            .ok_or_else(|| ContextraError::Storage("MANIFEST version missing".into()))?;
        let expected_version = if has_current_header { 2 } else { 1 };
        if version != expected_version {
            return Err(ContextraError::Storage(
                format!(
                    "Unsupported MANIFEST format/version pairing: magic version {}",
                    version
                )
                .into(),
            ));
        }
        pos = 5;
    } else if data.len() < 5 {
        let current_prefix = MANIFEST_HEADER_MAGIC
            .get(..data.len())
            .is_some_and(|prefix| prefix == data);
        let legacy_prefix = LEGACY_MANIFEST_HEADER_MAGIC
            .get(..data.len())
            .is_some_and(|prefix| prefix == data);
        if current_prefix || legacy_prefix {
            return Ok((Vec::new(), 0, CURRENT_MANIFEST_VERSION));
        }
        return Err(ContextraError::Storage("Unknown MANIFEST format".into()));
    }
    if version == 0 {
        version = 1; // Headerless v0 uses the v1 entry encoding.
    }

    let mut entries = Vec::new();
    loop {
        if pos == data.len() {
            break;
        }
        let entry_pos = pos;
        let len_end = pos
            .checked_add(4)
            .ok_or_else(|| ContextraError::Storage("MANIFEST offset overflow".into()))?;
        if len_end > data.len() {
            tracing::warn!("MANIFEST tail truncation detected at offset {entry_pos}");
            break;
        }
        let len_bytes: [u8; 4] = data
            .get(pos..len_end)
            .and_then(|slice| slice.first_chunk().copied())
            .ok_or_else(|| ContextraError::Storage("MANIFEST length header invalid".into()))?;
        let len = usize::try_from(u32::from_le_bytes(len_bytes)).map_err(|_| {
            ContextraError::Storage("MANIFEST frame length is not representable".into())
        })?;
        if len < 5 || len > MAX_MANIFEST_ENTRY_SIZE as usize {
            return Err(ContextraError::Storage(
                format!(
                    "MANIFEST entry length ({}) invalid or exceeds max size ({}) at offset {}",
                    len, MAX_MANIFEST_ENTRY_SIZE, entry_pos
                )
                .into(),
            ));
        }
        let frame_end = len_end
            .checked_add(len)
            .ok_or_else(|| ContextraError::Storage("MANIFEST frame end overflow".into()))?;
        if frame_end > data.len() {
            let partial = data.get(len_end..).ok_or_else(|| {
                ContextraError::Storage("MANIFEST partial frame range invalid".into())
            })?;
            let is_tail_truncation = if version == 2 {
                super::recovery::is_valid_v2_tail_truncation_candidate(len, entry_pos, partial)
            } else {
                is_valid_tail_truncation_candidate(len, partial)
            };
            if is_tail_truncation {
                tracing::warn!("MANIFEST tail truncation detected at offset {entry_pos}");
                break;
            }
            return Err(ContextraError::Storage(
                format!(
                    "MANIFEST mid-file corruption at offset {}: invalid frame length {}",
                    entry_pos, len
                )
                .into(),
            ));
        }
        let raw = data
            .get(len_end..frame_end)
            .ok_or_else(|| ContextraError::Storage("MANIFEST frame range invalid".into()))?;
        if version == 2 {
            let frame_tag = raw
                .get(4)
                .copied()
                .ok_or_else(|| ContextraError::Storage("MANIFEST v2 frame tag missing".into()))?;
            if (entry_pos == 5 && frame_tag != 2) || (entry_pos != 5 && frame_tag == 2) {
                return Err(ContextraError::Storage(
                    format!(
                        "MANIFEST snapshot must be exactly the first frame (offset {})",
                        entry_pos
                    )
                    .into(),
                ));
            }
        }
        let decoded = if version == 2 {
            super::entry::decode_v2_frame(raw)
        } else {
            ManifestEntry::from_bytes(raw).map(|entry| vec![entry])
        };
        pos = frame_end;
        match decoded {
            Ok(mut frame_entries) => entries.append(&mut frame_entries),
            Err(error) if pos == data.len() && has_crc_mismatch(raw) => {
                tracing::warn!(
                    "MANIFEST final-frame CRC error at EOF offset {}; discarding torn tail: {}",
                    entry_pos,
                    error
                );
                pos = entry_pos;
                break;
            }
            Err(error) => {
                return Err(ContextraError::Storage(
                    format!(
                        "MANIFEST entry corruption at offset {}: {}",
                        entry_pos, error
                    )
                    .into(),
                ))
            }
        }
    }
    Ok((entries, pos, version))
}

/// Append-only Manifest file handle for recording active SSTable set transitions.
// ANCHOR[contextra-store:MAN-CORE-001]
/// Verwaltet die VersionSet-Manifestdatei zur dauerhaften Erfassung aller SSTables.
use std::sync::atomic::{AtomicBool, Ordering};

pub struct Manifest {
    pub(super) path: PathBuf,
    pub(super) io: StoreIo,
    pub(super) file: Arc<parking_lot::Mutex<AppendFile>>,
    pub(super) operation_lock: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    pub(super) state: Arc<tokio::sync::Mutex<ManifestState>>,
    pub(super) is_poisoned: Arc<AtomicBool>,
}

impl std::fmt::Debug for Manifest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Manifest")
            .field("path", &self.path)
            .finish()
    }
}

impl Manifest {
    pub(crate) async fn state_snapshot(&self) -> ManifestState {
        self.state.lock().await.clone()
    }

    /// Wie [`Self::state_snapshot`] für eigene Threads; aus einer Async-Task heraus verboten
    /// (`blocking_lock` bricht dort ab).
    pub(crate) fn state_snapshot_blocking(&self) -> ManifestState {
        self.state.blocking_lock().clone()
    }

    /// Artefakte und Segmentstand ohne Warten (synchrone Scanner, WPS-06); `None`, wenn der
    /// Zustand gerade gesperrt ist.
    pub(crate) fn try_latest_artifacts(&self) -> Option<super::FusedFlushArtifacts> {
        match self.state.try_lock() {
            Ok(st) => Some(st.latest_artifacts().clone()),
            Err(_) => None,
        }
    }

    /// Opens or creates an append-only Manifest file at `path`.
    pub async fn open(path: impl AsRef<Path>) -> Result<Self> {
        Self::open_with_io(path, crate::io_seam::StoreEnv::system().io).await
    }

    /// Legt das MANIFEST eines neuen Stores atomar samt `store_format = 8` an (SB-28, `D-92`).
    ///
    /// Header, leerer Snapshot und `StoreFormat` gehen in einem Schritt über Temp-Datei, `fsync`
    /// und Rename auf die Platte, dieselbe Byte-Folge wie beim Rollover. Ein paralleler
    /// Vorprüfer oder ein Neustart nach Absturz sieht damit nie ein MANIFEST ohne
    /// `store_format`. Nur unter der Verzeichnissperre und nur bei `StoreOpenKind::Fresh`
    /// aufrufen; ein leeres MANIFEST wird ersetzt.
    pub(crate) async fn create_fresh(path: &Path, io: &StoreIo) -> Result<()> {
        let mut bytes = Vec::with_capacity(64);
        bytes.extend_from_slice(MANIFEST_HEADER_MAGIC);
        bytes.push(CURRENT_MANIFEST_VERSION);
        bytes.extend_from_slice(&ManifestState::default().snapshot_frame()?);
        bytes.extend_from_slice(&super::entry::encode_batch_frame(&[
            ManifestEntry::StoreFormat {
                version: STORE_FORMAT,
            },
        ])?);
        io.write_atomic(path, bytes).await
    }

    /// Opens or creates an append-only Manifest file with the selected I/O port.
    pub(crate) async fn open_with_io(path: impl AsRef<Path>, io: StoreIo) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let create_new = VfsOpenOptions {
            read: true,
            write: true,
            create_new: true,
            ..Default::default()
        };
        let (file, is_new) = match io.open_async(&path, create_new).await {
            Ok(file) => (file, true),
            Err(ContextraError::Io(error)) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let options = VfsOpenOptions {
                    read: true,
                    write: true,
                    ..Default::default()
                };
                (io.open_async(&path, options).await?, false)
            }
            Err(error) => return Err(error),
        };
        let (file, file_len) = tokio::task::spawn_blocking(move || {
            let len = file.len().map_err(ContextraError::Io)?;
            Ok::<_, ContextraError>((file, len))
        })
        .await
        .map_err(|error| {
            ContextraError::Storage(format!("Manifest metadata task failed: {error}").into())
        })??;
        let mut file = Arc::new(parking_lot::Mutex::new(AppendFile::new(file, file_len)));

        if !is_new && file_len < 5 {
            let prefix = read_append_file(Arc::clone(&file)).await?;
            let current_prefix = MANIFEST_HEADER_MAGIC
                .get(..prefix.len().min(MANIFEST_HEADER_MAGIC.len()))
                .is_some_and(|expected| expected == prefix.as_slice());
            let legacy_prefix = LEGACY_MANIFEST_HEADER_MAGIC
                .get(..prefix.len().min(LEGACY_MANIFEST_HEADER_MAGIC.len()))
                .is_some_and(|expected| expected == prefix.as_slice());
            if !prefix.is_empty() && !current_prefix && !legacy_prefix {
                return Err(ContextraError::Storage(
                    "Unknown or incomplete MANIFEST format header".into(),
                ));
            }
            truncate_durable(Arc::clone(&file), 0).await?;
            let mut header = Vec::with_capacity(5);
            header.extend_from_slice(MANIFEST_HEADER_MAGIC);
            header.push(CURRENT_MANIFEST_VERSION);
            header.extend_from_slice(&ManifestState::default().snapshot_frame()?);
            append_durable(Arc::clone(&file), header)
                .await
                .map_err(|error| ContextraError::Storage(error.to_string().into()))?;
            sync_all_file(Arc::clone(&file)).await?;
        }

        if is_new {
            let mut header = Vec::with_capacity(5);
            header.extend_from_slice(MANIFEST_HEADER_MAGIC);
            header.push(CURRENT_MANIFEST_VERSION);
            header.extend_from_slice(&ManifestState::default().snapshot_frame()?);
            append_durable(Arc::clone(&file), header)
                .await
                .map_err(|error| ContextraError::Storage(error.to_string().into()))?;
            sync_all_file(Arc::clone(&file)).await?;
            if let Some(parent) = path.parent() {
                io.sync_dir(parent).await?;
            }
        }

        let current_bytes = read_append_file(Arc::clone(&file)).await?;
        let (entries, valid_offset, version) = parse_manifest_bytes(&current_bytes)?;
        let state = ManifestState::from_entries(&entries)?;
        let actual_len = u64::try_from(current_bytes.len())
            .map_err(|_| ContextraError::Storage("MANIFEST length is not representable".into()))?;
        if actual_len
            > u64::try_from(valid_offset).map_err(|_| {
                ContextraError::Storage("MANIFEST valid offset is not representable".into())
            })?
        {
            truncate_durable(
                Arc::clone(&file),
                u64::try_from(valid_offset).map_err(|_| {
                    ContextraError::Storage("MANIFEST valid offset is not representable".into())
                })?,
            )
            .await?;
        }
        // Vor jedem Anhängen: Der gelesene Stand kann nach einem gescheiterten `fsync` nur im
        // Page-Cache stehen.
        if !is_new && valid_offset > 0 {
            // Windows ersetzt keine Datei mit offenem Handle.
            drop(file);
            file = harden_manifest(&path, &io, current_bytes, valid_offset).await?;
        }
        if version == CURRENT_MANIFEST_VERSION && valid_offset == 5 {
            let empty_snapshot = ManifestState::default().snapshot_frame()?;
            append_durable(Arc::clone(&file), empty_snapshot)
                .await
                .map_err(|error| ContextraError::Storage(error.to_string().into()))?;
            sync_all_file(Arc::clone(&file)).await?;
        }
        let manifest = Self {
            path,
            io,
            file,
            operation_lock: Arc::new(crate::lsm::lock_order::OrderedMutex::new(
                crate::lsm::lock_order::RANK_MANIFEST_MUTEX,
                (),
            )),
            state: Arc::new(tokio::sync::Mutex::new(state)),
            is_poisoned: Arc::new(AtomicBool::new(false)),
        };
        if version == 1 {
            let backup_path = manifest.path.with_file_name("MANIFEST.v1.bak");
            if !manifest.io.exists(&backup_path).await? {
                let old_bytes = manifest.io.read(&manifest.path).await?;
                manifest.io.write_atomic(&backup_path, old_bytes).await?;
            }
            manifest.rollover().await?;
        }
        Ok(manifest)
    }

    /// Checks if the manifest handle has been poisoned by a preceding fsync failure (INV-FSYNC-1).
    #[inline]
    pub fn is_poisoned(&self) -> bool {
        self.is_poisoned.load(Ordering::SeqCst)
    }

    /// Appends a new entry to the manifest and performs flush + fsync.
    pub async fn append(&self, entry: &ManifestEntry) -> Result<()> {
        self.append_batch(std::slice::from_ref(entry)).await
    }

    /// Appends multiple entries to the manifest in a single atomic batch with flush + fsync.
    pub async fn append_batch(&self, entries: &[ManifestEntry]) -> Result<()> {
        if self.is_poisoned() {
            return Err(ContextraError::Storage(
                format!(
                "Manifest handle for {} is poisoned due to a previous fsync failure (INV-FSYNC-1)",
                self.path.display()
            )
                .into(),
            ));
        }

        if entries.is_empty() {
            return Ok(());
        }
        let batch_bytes = super::entry::encode_batch_frame(entries)?;

        let operation = Arc::clone(&self.operation_lock).lock_owned().await;
        if self.is_poisoned() {
            return Err(ContextraError::Storage(
                format!(
                    "Manifest handle for {} is poisoned due to a previous I/O failure",
                    self.path.display()
                )
                .into(),
            ));
        }
        let mut state = Arc::clone(&self.state).lock_owned().await;
        let mut next_state = state.clone();
        for entry in entries {
            next_state.apply_checked(entry)?;
        }
        // Abbruchsicherheit (WP-T2): Der blockierende Task läuft auch dann zu Ende, wenn der
        // Aufrufer verworfen wird. Er besitzt deshalb beide Guards und führt den Zustand im
        // Speicher selbst nach; Platte und Speicher können so nicht auseinanderlaufen.
        let file = Arc::clone(&self.file);
        let is_poisoned = Arc::clone(&self.is_poisoned);
        let batch_len = u64::try_from(batch_bytes.len()).unwrap_or(u64::MAX);
        #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
        let ledger_state = next_state.clone();
        let (operation, appended) = tokio::task::spawn_blocking(move || {
            let appended = file.lock().append_durable(&batch_bytes);
            match &appended {
                Ok(()) => *state = next_state,
                Err(err) if !matches!(err, IoFault::NoSpace { .. }) => {
                    is_poisoned.store(true, Ordering::SeqCst);
                }
                Err(_) => {}
            }
            drop(state);
            (operation, appended)
        })
        .await
        .map_err(|error| {
            // Ob geschrieben wurde, ist unbekannt: fail-closed.
            self.is_poisoned.store(true, Ordering::SeqCst);
            ContextraError::Storage(format!("MANIFEST append task failed: {error}").into())
        })?;
        appended.map_err(|error| {
            ContextraError::Storage(
                format!(
                    "MANIFEST append failed for {}: {}",
                    self.path.display(),
                    error
                )
                .into(),
            )
        })?;
        self.io
            .write_stats()
            .record_write(crate::io_seam::IoWriteCategory::Manifest, batch_len);
        self.io.write_stats().record_sync_written(true);
        #[cfg(all(not(contextra_loom), any(test, feature = "test-hooks")))]
        self.io.verify_manifest_files(&ledger_state)?;
        let should_rollover =
            self.file.lock().committed_len() >= super::DEFAULT_ROLLOVER_THRESHOLD_BYTES;
        drop(operation);
        if should_rollover {
            if let Err(error) = self
                .maybe_rollover(super::DEFAULT_ROLLOVER_THRESHOLD_BYTES)
                .await
            {
                if self.is_poisoned() {
                    return Err(error);
                }
                tracing::warn!(error = %error, "Automatic MANIFEST rollover failed; durable append remains committed");
            }
        }
        Ok(())
    }

    /// Loads all valid manifest entries from `path`.
    ///
    /// If the file does not exist, returns an empty vector.
    /// Tail-truncation (an incomplete frame at EOF caused by interrupted write / power cut) is recovered
    /// safely by returning valid entries read up to the point of truncation.
    /// Mid-file corruption or CRC mismatches on complete frames return `Err`.
    pub async fn load(path: &Path) -> Result<Vec<ManifestEntry>> {
        Self::load_with_io(path, crate::io_seam::StoreEnv::system().io).await
    }

    pub(crate) async fn load_with_io(path: &Path, io: StoreIo) -> Result<Vec<ManifestEntry>> {
        if !io.exists(path).await? {
            return Ok(Vec::new());
        }
        let data = io.read(path).await?;
        parse_manifest_bytes(&data).map(|(entries, _, _)| entries)
    }

    /// Reconstructs the ordered list of currently valid SSTable file names (or path components)
    /// and their rank (shadowing order: smaller rank = older) from a sequence of manifest entries.
    pub fn reconstruct_valid_sstables(entries: &[ManifestEntry]) -> Vec<(PathBuf, u64)> {
        let mut valid_map = std::collections::BTreeMap::new();
        // `next_rank` führt eine reine Monotonie-über-die-Add-Historie und ist NICHT identisch mit dem
        // zur Kompaktierungszeit lokal berechneten `insertion_point` (siehe `lsm/ops/compaction.rs`).
        // Diese Diskrepanz zwischen den Zähldomänen ist bewusst folgenlos, weil `rank` bei der Recovery
        // an keiner Stelle für Sortier- oder Sichtbarkeitsentscheidungen konsultiert wird:
        // `recovery.rs` verwirft den Wert explizit via `.map(|(path, _rank)| path)`. Die Lese-Sichtbarkeit
        // richtet sich ausschließlich nach `SstableMetadata::max_seq`.
        let mut next_rank = 0u64;

        for entry in entries {
            match entry {
                ManifestEntry::Add { path, .. } => {
                    let key = path
                        .file_name()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| path.clone());
                    valid_map.insert(key, next_rank);
                    next_rank += 1;
                }
                ManifestEntry::Remove { path } => {
                    let key = path
                        .file_name()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| path.clone());
                    valid_map.remove(&key);
                }
                ManifestEntry::RollbackComplete { .. }
                | ManifestEntry::WalCheckpoint { .. }
                | ManifestEntry::StoreFormat { .. }
                | ManifestEntry::WalCheckpointV5(_) => {}
                ManifestEntry::FusedFlush { sst_files, .. } => {
                    for p in sst_files {
                        let key = p
                            .file_name()
                            .map(PathBuf::from)
                            .unwrap_or_else(|| p.clone());
                        valid_map.entry(key).or_insert_with(|| {
                            let r = next_rank;
                            next_rank += 1;
                            r
                        });
                    }
                }
                ManifestEntry::Replace { removed, added, .. } => {
                    for p in removed {
                        let key = p
                            .file_name()
                            .map(PathBuf::from)
                            .unwrap_or_else(|| p.clone());
                        valid_map.remove(&key);
                    }
                    let key = added
                        .file_name()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| added.clone());
                    valid_map.insert(key, next_rank);
                    next_rank += 1;
                }
            }
        }

        let mut sorted: Vec<(PathBuf, u64)> = valid_map.into_iter().collect();
        sorted.sort_by_key(|(_, rank)| *rank);
        sorted
    }

    /// Reconstructs the set of SSTable file names (or path components) that are proven dead
    /// (explicitly removed via `Remove` or `Replace.removed`) and are not in the valid set.
    pub fn reconstruct_dead_sstables(
        entries: &[ManifestEntry],
    ) -> std::collections::BTreeSet<PathBuf> {
        let valid = Self::reconstruct_valid_sstables(entries);
        let valid_set: std::collections::BTreeSet<PathBuf> =
            valid.into_iter().map(|(p, _)| p).collect();
        let mut dead_set = std::collections::BTreeSet::new();

        for entry in entries {
            match entry {
                ManifestEntry::Remove { path } => {
                    let key = path
                        .file_name()
                        .map(PathBuf::from)
                        .unwrap_or_else(|| path.clone());
                    if !valid_set.contains(&key) {
                        dead_set.insert(key);
                    }
                }
                ManifestEntry::Replace { removed, .. } => {
                    for p in removed {
                        let key = p
                            .file_name()
                            .map(PathBuf::from)
                            .unwrap_or_else(|| p.clone());
                        if !valid_set.contains(&key) {
                            dead_set.insert(key);
                        }
                    }
                }
                ManifestEntry::Add { .. }
                | ManifestEntry::RollbackComplete { .. }
                | ManifestEntry::WalCheckpoint { .. }
                | ManifestEntry::StoreFormat { .. }
                | ManifestEntry::WalCheckpointV5(_)
                | ManifestEntry::FusedFlush { .. } => {}
            }
        }

        dead_set
    }

    /// Extracts the most recent WAL high-water-mark HMAC from a list of manifest entries.
    pub fn extract_high_water_mark(entries: &[ManifestEntry]) -> Option<[u8; 32]> {
        for entry in entries.iter().rev() {
            if let ManifestEntry::WalCheckpoint { hmac } = entry {
                return Some(*hmac);
            }
        }
        None
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Prüft ein Store-Verzeichnis **rein lesend** auf `store_format = 8` und lehnt Altbestände
    /// ohne jede Dateisystemänderung mit `UnsupportedStoreVersion` ab (`D-92`).
    pub(crate) async fn inspect_store_format(dir: &Path, io: &StoreIo) -> Result<StoreOpenKind> {
        if !io.exists(dir).await? {
            return Ok(StoreOpenKind::Fresh);
        }

        let entries = io.read_dir(dir).await?;
        let mut has_manifest = false;
        let mut has_sst = false;
        let mut wal_paths = Vec::new();

        for path in entries {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name == "MANIFEST" {
                has_manifest = true;
            } else if name.ends_with(".sst") {
                has_sst = true;
            } else if name == "wal.log"
                || ((name.starts_with("wal_") || name.starts_with("wal-"))
                    && name.ends_with(".log"))
                || name.ends_with(".wal")
            {
                wal_paths.push(path);
            }
        }

        // Legacy WAL-Header (MFW2/3/4) strikt ablehnen ohne Veränderung (`D-92`).
        // Nur den Header lesen: das ganze Segment zu laden kostete RSS in WAL-Größe (WPS-08).
        for wal_path in &wal_paths {
            let raw = crate::wal::mfw5::read_segment_header(io, wal_path)?;
            if let Some(magic) = raw.get(..4) {
                if magic == b"MFW2" || magic == b"MFW3" || magic == b"MFW4" {
                    let label = String::from_utf8_lossy(magic);
                    return Err(ContextraError::UnsupportedStoreVersion {
                        found: format!("WAL {label}").into_boxed_str(),
                    });
                }
            }
        }

        let manifest_path = dir.join("MANIFEST");
        if has_manifest {
            let data = io.read(&manifest_path).await?;
            if !data.is_empty() {
                if data.get(..4) == Some(LEGACY_MANIFEST_HEADER_MAGIC.as_slice()) {
                    return Err(ContextraError::UnsupportedStoreVersion {
                        found: "MANIFEST v1 (MFMN)".into(),
                    });
                }
                let (parsed_entries, _, _) = parse_manifest_bytes(&data).map_err(|_| {
                    ContextraError::UnsupportedStoreVersion {
                        found: "unrecognized legacy MANIFEST".into(),
                    }
                })?;
                let state = ManifestState::from_entries(&parsed_entries)?;
                if state.store_format() != Some(STORE_FORMAT) {
                    let found = match state.store_format() {
                        Some(v) => format!("store_format={v}"),
                        None => "MANIFEST v2 without store_format=8".to_string(),
                    };
                    return Err(ContextraError::UnsupportedStoreVersion {
                        found: found.into_boxed_str(),
                    });
                }
                return Ok(StoreOpenKind::Existing {
                    state: Box::new(state),
                });
            }
        }

        if has_sst || !wal_paths.is_empty() {
            return Err(ContextraError::UnsupportedStoreVersion {
                found: "existing store files without MANIFEST store_format=8".into(),
            });
        }

        Ok(StoreOpenKind::Fresh)
    }
}
