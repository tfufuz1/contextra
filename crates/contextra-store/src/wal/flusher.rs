//! # Asynchroner WAL-Flusher (Ring 1)
//!
//! Koordiniert Flush- und fsync-Aufrufe mit Timeout und Batching-Strategien.

use contextra_types::{ContextraError, Result};
use std::path::PathBuf;
use std::sync::Arc;

use super::{PoisonCause, Wal, WalEntry, WalVersion, WAL_V3_HEADER, WAL_V4_HEADER};

static WAL_SEAL_COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

#[derive(Debug, Clone, Copy)]
enum SyncSite {
    Append,
    Truncate,
    SealFile,
    #[cfg(feature = "fault-injection")]
    SealDir,
    Rewrite,
}

/// Checks whether the WAL flusher may execute a command under the current `poison_state`,
/// returning the `expected_poison` value to use for CAS transitions on subsequent failures.
fn check_writable_state(
    poison_state: &std::sync::atomic::AtomicU8,
    allow_when_torn: bool,
) -> std::result::Result<u8, ContextraError> {
    let current_cause = poison_state.load(std::sync::atomic::Ordering::SeqCst);
    let torn_ok = allow_when_torn && current_cause == PoisonCause::TornWrite.to_u8();
    if current_cause != 0 && !torn_ok {
        // Unbekannter Code: fail-closed als divergierte Kette behandeln.
        let cause = PoisonCause::from_u8(current_cause).unwrap_or(PoisonCause::HmacChainDiverged);
        return Err(super::error::poisoned(cause));
    }
    Ok(if torn_ok { current_cause } else { 0 })
}

/// Central fsync barrier for WAL file operations (`INV-FSYNC-1`): any sync failure
/// poisons the handle with `PoisonCause::FsyncFailed` before returning an error.
async fn sync_file_or_poison(
    file: &mut super::WalFile,
    poison_state: &std::sync::atomic::AtomicU8,
    expected_poison: u8,
    path: &std::path::Path,
    site: SyncSite,
    #[cfg(feature = "fault-injection")] faults: &super::WalFaults,
) -> Result<()> {
    #[cfg(feature = "fault-injection")]
    if let Some(errno) = faults.take_sync_failure() {
        let _ = poison_state.compare_exchange(
            expected_poison,
            PoisonCause::FsyncFailed.to_u8(),
            std::sync::atomic::Ordering::SeqCst,
            std::sync::atomic::Ordering::SeqCst,
        );
        return Err(super::error::outcome_unknown(
            PoisonCause::FsyncFailed,
            format!("WAL fsync failed, outcome unknown ({site:?}): simulated fsync failure (errno {errno})"
        ),
        ));
    }

    if let Err(e) = file.sync_all().await {
        let _ = poison_state.compare_exchange(
            expected_poison,
            PoisonCause::FsyncFailed.to_u8(),
            std::sync::atomic::Ordering::SeqCst,
            std::sync::atomic::Ordering::SeqCst,
        );
        return Err(super::error::outcome_unknown(
            PoisonCause::FsyncFailed,
            format!(
                "WAL fsync failed, outcome unknown ({site:?}) for {}: {}",
                path.display(),
                e
            ),
        ));
    }

    Ok(())
}

/// Central parent-directory fsync barrier (`INV-FSYNC-1`).
async fn sync_dir_or_poison(
    io: &crate::io_seam::StoreIo,
    target: &std::path::Path,
    poison_state: &std::sync::atomic::AtomicU8,
    expected_poison: u8,
    #[cfg(feature = "fault-injection")] faults: &super::WalFaults,
) -> Result<()> {
    #[cfg(feature = "fault-injection")]
    if let Some(errno) = faults.take_sync_failure() {
        let _ = poison_state.compare_exchange(
            expected_poison,
            PoisonCause::FsyncFailed.to_u8(),
            std::sync::atomic::Ordering::SeqCst,
            std::sync::atomic::Ordering::SeqCst,
        );
        return Err(super::error::outcome_unknown(
            PoisonCause::FsyncFailed,
            format!("WAL fsync failed, outcome unknown ({:?}): simulated dir fsync failure (errno {errno})",
            SyncSite::SealDir
        ),
        ));
    }

    if let Err(e) = io.sync_parent_dir(target).await {
        let _ = poison_state.compare_exchange(
            expected_poison,
            PoisonCause::FsyncFailed.to_u8(),
            std::sync::atomic::Ordering::SeqCst,
            std::sync::atomic::Ordering::SeqCst,
        );
        return Err(super::error::outcome_unknown(
            PoisonCause::FsyncFailed,
            format!("WAL dir fsync failed (SealDir): {e}"),
        ));
    }

    Ok(())
}

/// RAII-Guard für aktive `WalCommand::Append`-Aufrufe (D-04).
///
/// Inkrementiert `in_flight_appends` beim Eintritt in den Append-Pfad und
/// dekrementiert beim Drop (nach Abschluss im Flusher, bei Fehler oder Cancel).
pub(crate) struct InFlightAppendGuard {
    counter: Arc<std::sync::atomic::AtomicUsize>,
}

impl InFlightAppendGuard {
    pub(crate) fn new(counter: Arc<std::sync::atomic::AtomicUsize>) -> Self {
        counter.fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        Self { counter }
    }
}

impl Drop for InFlightAppendGuard {
    fn drop(&mut self) {
        self.counter
            .fetch_sub(1, std::sync::atomic::Ordering::AcqRel);
    }
}

pub(crate) enum WalCommand {
    Append {
        payload: Vec<u8>,
        last_hmac_val: [u8; 32],
        ack: tokio::sync::oneshot::Sender<Result<()>>,
        in_flight: Option<InFlightAppendGuard>,
    },
    Truncate {
        offset: u64,
        new_last_hmac: [u8; 32],
        /// Erlaubt die Ausführung im Zustand `TornWrite`. Nur der Recovery-Pfad setzt es;
        /// das Poison wird dort erst nach Erfolg gelöscht (kein poison-freies Fenster).
        allow_when_torn: bool,
        ack: tokio::sync::oneshot::Sender<Result<()>>,
    },
    Seal {
        ack: tokio::sync::oneshot::Sender<Result<PathBuf>>,
    },
    Rewrite {
        replayed_entries: Vec<(u64, WalEntry, u64)>,
        integrity_key: [u8; 32],
        ack: tokio::sync::oneshot::Sender<Result<()>>,
    },
    Scan {
        file_size: u64,
        item_tx: tokio::sync::mpsc::UnboundedSender<(u64, WalEntry, u64)>,
        ack: tokio::sync::oneshot::Sender<Result<WalVersion>>,
    },
}

/// Zu einem `write` + `fsync` zusammengefasste Appends.
#[derive(Default)]
struct AppendBatch {
    payload: Vec<u8>,
    last_hmac_val: [u8; 32],
    acks: Vec<tokio::sync::oneshot::Sender<Result<()>>>,
    in_flight_guards: Vec<InFlightAppendGuard>,
}

impl AppendBatch {
    fn push(
        &mut self,
        payload: Vec<u8>,
        last_hmac_val: [u8; 32],
        ack: tokio::sync::oneshot::Sender<Result<()>>,
        in_flight: Option<InFlightAppendGuard>,
    ) {
        if self.payload.is_empty() {
            self.payload = payload;
        } else {
            self.payload.extend_from_slice(&payload);
        }
        self.last_hmac_val = last_hmac_val;
        self.acks.push(ack);
        self.in_flight_guards.extend(in_flight);
    }

    /// Übernimmt alle sofort verfügbaren Appends und liefert den ersten anderen Befehl.
    fn drain_ready(
        &mut self,
        rx: &mut tokio::sync::mpsc::Receiver<WalCommand>,
    ) -> Option<WalCommand> {
        while let Ok(next_cmd) = rx.try_recv() {
            match next_cmd {
                WalCommand::Append {
                    payload,
                    last_hmac_val,
                    ack,
                    in_flight,
                } => self.push(payload, last_hmac_val, ack, in_flight),
                other => return Some(other),
            }
        }
        None
    }
}

impl std::fmt::Debug for WalCommand {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Append {
                payload,
                last_hmac_val,
                ..
            } => f
                .debug_struct("Append")
                .field("payload_len", &payload.len())
                .field("last_hmac_val", last_hmac_val)
                .finish(),
            Self::Truncate {
                offset,
                new_last_hmac,
                ..
            } => f
                .debug_struct("Truncate")
                .field("offset", offset)
                .field("new_last_hmac", new_last_hmac)
                .finish(),
            Self::Seal { .. } => f.debug_struct("Seal").finish(),
            Self::Rewrite {
                replayed_entries, ..
            } => f
                .debug_struct("Rewrite")
                .field("replayed_entries_len", &replayed_entries.len())
                .finish(),
            Self::Scan { file_size, .. } => f
                .debug_struct("Scan")
                .field("file_size", file_size)
                .finish(),
        }
    }
}

/// Configuration for the WAL background flusher actor.
///
/// Controls how aggressively the flusher coalesces concurrent writes
/// into a single `sync_all()` call to reduce fsync overhead under load,
/// and sets bounded backpressure queue capacity.
#[derive(Debug, Clone, Copy)]
pub struct WalFlusherConfig {
    /// Maximum time to wait for additional messages after receiving the first,
    /// before issuing `sync_all()`. Set to 0 to disable (immediate flush).
    ///
    /// Typical range: 50–500 µs. Higher values coalesce more writes per fsync
    /// at the cost of added tail latency. Default: 100 µs.
    pub batch_window_micros: u64,

    /// Queue capacity for the bounded flusher actor command channel.
    /// Default: 1_024. Must be > 0.
    pub queue_capacity: usize,
}

impl Default for WalFlusherConfig {
    fn default() -> Self {
        Self {
            batch_window_micros: 100,
            queue_capacity: super::DEFAULT_WAL_QUEUE_CAPACITY,
        }
    }
}

fn encode_encrypted_rewrite_chunks(
    v3_entries: &[WalEntry],
    km: &crate::wal::KeyManager,
) -> Result<Vec<u8>> {
    let mut total_bytes = Vec::new();
    let mut current_batch_plaintext = Vec::new();

    const OVERHEAD: usize = 12 + 16;
    let max_frame_size = super::MAX_WAL_ENTRY_SIZE as usize;

    for entry in v3_entries {
        let entry_bytes = entry.to_bytes()?;
        if OVERHEAD + entry_bytes.len() > max_frame_size {
            return Err(ContextraError::Storage(format!(
                "Single WAL entry size {} exceeds MAX_WAL_ENTRY_SIZE frame limit {}",
                entry_bytes.len(),
                max_frame_size
            )));
        }

        if OVERHEAD + current_batch_plaintext.len() + entry_bytes.len() > max_frame_size {
            let (encrypted, nonce) = km.encrypt_auto_nonce(&current_batch_plaintext)?;
            let chunk_len = u32::try_from(12 + encrypted.len())
                .map_err(|e| ContextraError::Storage(e.to_string()))?;

            total_bytes.extend_from_slice(&chunk_len.to_le_bytes());
            total_bytes.extend_from_slice(&nonce);
            total_bytes.extend_from_slice(&encrypted);

            current_batch_plaintext.clear();
        }

        current_batch_plaintext.extend_from_slice(&entry_bytes);
    }

    if !current_batch_plaintext.is_empty() {
        let (encrypted, nonce) = km.encrypt_auto_nonce(&current_batch_plaintext)?;
        let chunk_len = u32::try_from(12 + encrypted.len())
            .map_err(|e| ContextraError::Storage(e.to_string()))?;

        total_bytes.extend_from_slice(&chunk_len.to_le_bytes());
        total_bytes.extend_from_slice(&nonce);
        total_bytes.extend_from_slice(&encrypted);
    }

    Ok(total_bytes)
}

/// Typisierte Ursache eines fehlgeschlagenen WAL-Appends.
///
/// Leitet die [`PoisonCause`] aus dem Typ ab, statt aus Fehlertext oder geteiltem
/// Zustand (`Cell`/String-Match). `Torn` markiert einen Teil-Schreibvorgang, bei dem
/// ein halber Frame im WAL zurückbleiben kann.
#[derive(Debug)]
enum AppendFailure {
    /// Teilschreibung: das WAL kann einen unvollständigen Frame enthalten.
    #[cfg(feature = "fault-injection")]
    Torn(ContextraError),
    /// Schreib- oder Flush-Fehler ohne bekannten Teil-Frame.
    Failed(ContextraError),
}

impl Wal {
    /// Enables background flusher actor for processing WAL I/O commands sequentially.
    pub(crate) fn enable_flusher_with_config(
        &self,
        mut file: crate::wal::WalFile,
        config: WalFlusherConfig,
    ) -> Result<()> {
        if config.queue_capacity == 0 {
            return Err(ContextraError::invalid_input(
                "WAL queue_capacity must be greater than 0",
            ));
        }

        let mut tx_guard = self.flusher_tx.write().unwrap_or_else(|e| e.into_inner());
        if tx_guard.is_some() {
            return Ok(());
        }

        let (tx, mut rx) = tokio::sync::mpsc::channel::<WalCommand>(config.queue_capacity);
        let path = self.path.clone();
        let io = self.io.clone();
        let header_written = Arc::clone(&self.header_written);
        let size = Arc::clone(&self.size);
        let last_hmac = Arc::clone(&self.last_hmac);
        let truncate_epoch = Arc::clone(&self.truncate_epoch);
        let v4 = Arc::clone(&self.v4);
        let sync_appends = self.sync_appends;
        let poison_state = Arc::clone(&self.poison_state);
        let key_manager = self.key_manager.clone();
        let fallback_integrity_key = self.fallback_integrity_key;
        let allow_legacy_integrity_key_fallback =
            Arc::clone(&self.allow_legacy_integrity_key_fallback);
        let legacy_key_used = Arc::clone(&self.legacy_key_used);
        let telemetry_cell = Arc::clone(&self.telemetry);
        let in_flight_appends = Arc::clone(&self.in_flight_appends);
        #[cfg(feature = "fault-injection")]
        let faults = self.faults.clone();

        // WP-L1: Sperranteil des Stores bis zum Task-Ende halten (Join/Drain → WP-W1).
        let keep_alive = self.keep_alive.clone();
        let handle = tokio::spawn(async move {
            let _keep_alive = keep_alive;
            let mut pending_cmd: Option<WalCommand> = None;

            loop {
                let cmd = match pending_cmd.take() {
                    Some(c) => c,
                    None => match rx.recv().await {
                        Some(c) => c,
                        None => break,
                    },
                };

                match cmd {
                    WalCommand::Append {
                        payload,
                        last_hmac_val,
                        ack,
                        in_flight,
                    } => {
                        if let Err(err) = check_writable_state(&poison_state, false) {
                            let _ = ack.send(Err(err));
                            drop(in_flight);
                            // Nur Appends ablehnen. Der erste andere Befehl wird geparkt und
                            // regulär beantwortet (`RecoveryTruncate` darf nie verloren gehen).
                            while let Ok(next_cmd) = rx.try_recv() {
                                match next_cmd {
                                    WalCommand::Append { ack, .. } => {
                                        let cause = PoisonCause::from_u8(
                                            poison_state.load(std::sync::atomic::Ordering::SeqCst),
                                        )
                                        .unwrap_or(PoisonCause::HmacChainDiverged);
                                        let _ = ack.send(Err(super::error::poisoned(cause)));
                                    }
                                    other => {
                                        pending_cmd = Some(other);
                                        break;
                                    }
                                }
                            }
                            continue;
                        }

                        let mut batch = AppendBatch::default();
                        batch.push(payload, last_hmac_val, ack, in_flight);
                        pending_cmd = batch.drain_ready(&mut rx);

                        let tel = telemetry_cell.read().clone();
                        let window_start = tel.as_ref().map(|t| t.now());
                        // D-04: Gewartet wird nur, solange mehr Appends angekündigt sind
                        // (`in_flight_appends`) als bereits im Batch liegen.
                        let has_more_in_flight = |guards_len: usize| {
                            in_flight_appends.load(std::sync::atomic::Ordering::Acquire)
                                > guards_len
                        };
                        if pending_cmd.is_none()
                            && config.batch_window_micros > 0
                            && has_more_in_flight(batch.in_flight_guards.len())
                        {
                            let deadline = tokio::time::Instant::now()
                                + tokio::time::Duration::from_micros(config.batch_window_micros);
                            loop {
                                match tokio::time::timeout_at(deadline, rx.recv()).await {
                                    Ok(Some(WalCommand::Append {
                                        payload,
                                        last_hmac_val,
                                        ack,
                                        in_flight,
                                    })) => {
                                        batch.push(payload, last_hmac_val, ack, in_flight);
                                        pending_cmd = batch.drain_ready(&mut rx);
                                        if pending_cmd.is_some()
                                            || !has_more_in_flight(batch.in_flight_guards.len())
                                        {
                                            break;
                                        }
                                    }
                                    Ok(Some(other)) => {
                                        pending_cmd = Some(other);
                                        break;
                                    }
                                    Ok(None) | Err(_) => break,
                                }
                            }
                        }
                        // Die Guards leben bis zum Ende dieses Arms (nach `fsync` und `ack`).
                        let AppendBatch {
                            payload: batch_payload,
                            last_hmac_val: final_last_hmac_val,
                            acks,
                            in_flight_guards: _in_flight_guards,
                        } = batch;

                        if let (Some(t), Some(start)) = (tel.as_ref(), window_start) {
                            // Nur ein tatsaechlich betretenes Fenster ist eine Wartezeit; bei
                            // Fenster 0 misst dies den reinen Drain (~0) und bleibt vergleichbar.
                            t.lap(super::telemetry::STAGE_WINDOW_WAIT, start);
                            t.batch_size(acks.len());
                        }

                        if acks.iter().all(|a| a.is_closed()) {
                            // All waiting callers cancelled/timed out before physical write.
                            // Discard this batch to maintain atomicity and prevent phantom commits.
                            continue;
                        }

                        let size_before = size.load(std::sync::atomic::Ordering::Acquire);
                        let write_header = !header_written
                            .load(std::sync::atomic::Ordering::Acquire)
                            && size_before == 0;

                        let header = if v4.load(std::sync::atomic::Ordering::Acquire) {
                            WAL_V4_HEADER
                        } else {
                            WAL_V3_HEADER
                        };
                        let write_start = tel.as_ref().map(|t| t.now());
                        let write_res: std::result::Result<(), AppendFailure> = async {
                            if write_header {
                                file.write_all(&header).await.map_err(|e| {
                                    AppendFailure::Failed(ContextraError::Storage(format!(
                                        "WAL flusher header write failed for {}: {}",
                                        path.display(),
                                        e
                                    )))
                                })?;
                            }

                            #[cfg(feature = "fault-injection")]
                            if let Some(partial_bytes) = faults.take_torn_write() {
                                let cut = partial_bytes.min(batch_payload.len());
                                if cut > 0 {
                                    if let Err(err) = file.write_all(batch_payload.get(..cut).unwrap_or_default()).await {
                                        tracing::warn!(
                                            "Failed write_all during simulated WAL append partial write: {}",
                                            err
                                        );
                                    }
                                    if let Err(err) = file.flush().await {
                                        tracing::warn!(
                                            "Failed flush during simulated WAL append partial write: {}",
                                            err
                                        );
                                    }
                                }
                                return Err(AppendFailure::Torn(ContextraError::Storage(
                                    "Simulated WAL append partial write failure (fault injection)".into(),
                                )));
                            }

                            file.write_all(&batch_payload).await.map_err(|e| {
                                AppendFailure::Failed(ContextraError::Storage(format!(
                                    "WAL flusher write failed for {}: {}",
                                    path.display(),
                                    e
                                )))
                            })?;
                            file.flush().await.map_err(|e| {
                                AppendFailure::Failed(ContextraError::Storage(format!(
                                    "WAL flusher flush failed for {}: {}",
                                    path.display(),
                                    e
                                )))
                            })?;

                            Ok(())
                        }
                        .await;

                        if let (Some(t), Some(start)) = (tel.as_ref(), write_start) {
                            t.lap(super::telemetry::STAGE_WRITE, start);
                        }

                        if let Err(failure) = write_res {
                            let (cause, write_err) = match failure {
                                #[cfg(feature = "fault-injection")]
                                AppendFailure::Torn(err) => (PoisonCause::TornWrite, err),
                                AppendFailure::Failed(err) => (PoisonCause::WriteFailed, err),
                            };
                            let _ = poison_state.compare_exchange(
                                0,
                                cause.to_u8(),
                                std::sync::atomic::Ordering::SeqCst,
                                std::sync::atomic::Ordering::SeqCst,
                            );

                            for ack in acks {
                                let err = match cause {
                                    // Ein Teil-Frame wird beim Replay verworfen und ist
                                    // per Recovery behebbar.
                                    PoisonCause::TornWrite => super::error::forward("", &write_err),
                                    _ => {
                                        super::error::outcome_unknown(cause, write_err.to_string())
                                    }
                                };
                                let _ = ack.send(Err(err));
                            }
                            continue;
                        }

                        #[cfg(feature = "fault-injection")]
                        faults.on_append_sync().await;

                        let fsync_start = tel.as_ref().map(|t| t.now());
                        let sync_res = if sync_appends {
                            sync_file_or_poison(
                                &mut file,
                                &poison_state,
                                0,
                                &path,
                                SyncSite::Append,
                                #[cfg(feature = "fault-injection")]
                                &faults,
                            )
                            .await
                        } else {
                            Ok(())
                        };

                        if let (Some(t), Some(start)) = (tel.as_ref(), fsync_start) {
                            t.lap(super::telemetry::STAGE_FSYNC, start);
                        }

                        if let Err(sync_err) = sync_res {
                            for ack in acks {
                                let _ = ack.send(Err(super::error::forward("", &sync_err)));
                            }
                            continue;
                        }

                        if write_header {
                            header_written.store(true, std::sync::atomic::Ordering::Release);
                        }

                        let written_len =
                            (if write_header { header.len() } else { 0 }) + batch_payload.len();
                        let written_len_u64 = u64::try_from(written_len).unwrap_or(u64::MAX);

                        size.fetch_add(written_len_u64, std::sync::atomic::Ordering::SeqCst);
                        let mut last_hmac_guard = last_hmac.lock();
                        *last_hmac_guard = final_last_hmac_val;

                        for ack in acks {
                            let _ = ack.send(Ok(()));
                        }
                    }

                    WalCommand::Truncate {
                        offset,
                        new_last_hmac,
                        allow_when_torn,
                        ack,
                    } => {
                        let expected_poison =
                            match check_writable_state(&poison_state, allow_when_torn) {
                                Ok(expected) => expected,
                                Err(err) => {
                                    let _ = ack.send(Err(err));
                                    continue;
                                }
                            };

                        let res: Result<()> = async {
                            #[cfg(feature = "fault-injection")]
                            if faults.take_truncate_failure() {
                                let _ = poison_state.compare_exchange(
                                    expected_poison,
                                    PoisonCause::TruncateFailed.to_u8(),
                                    std::sync::atomic::Ordering::SeqCst,
                                    std::sync::atomic::Ordering::SeqCst,
                                );
                                return Err(super::error::outcome_unknown(
                                    PoisonCause::TruncateFailed,
                                    "Simulated WAL truncate I/O failure (fault injection)",
                                ));
                            }

                            let previous_size = size.load(std::sync::atomic::Ordering::SeqCst);
                            if offset > previous_size {
                                return Err(ContextraError::invalid_input(format!(
                                    "WAL truncate offset {offset} exceeds current WAL size {previous_size}"
                                )));
                            }
                            size.store(offset, std::sync::atomic::Ordering::SeqCst);
                            if let Err(e) = file.set_len(offset).await {
                                size.store(previous_size, std::sync::atomic::Ordering::SeqCst);
                                let _ = poison_state.compare_exchange(
                                    expected_poison,
                                    PoisonCause::TruncateFailed.to_u8(),
                                    std::sync::atomic::Ordering::SeqCst,
                                    std::sync::atomic::Ordering::SeqCst,
                                );
                                return Err(super::error::outcome_unknown(
                                    PoisonCause::TruncateFailed,
                                    format!("WAL truncate failed for {}: {}", path.display(), e),
                                ));
                            }

                            sync_file_or_poison(
                                &mut file,
                                &poison_state,
                                expected_poison,
                                &path,
                                SyncSite::Truncate,
                                #[cfg(feature = "fault-injection")]
                                &faults,
                            )
                            .await?;

                            if let Err(e) = file.seek(std::io::SeekFrom::Start(offset)).await {
                                let _ = poison_state.compare_exchange(
                                    expected_poison,
                                    PoisonCause::TruncateFailed.to_u8(),
                                    std::sync::atomic::Ordering::SeqCst,
                                    std::sync::atomic::Ordering::SeqCst,
                                );
                                return Err(super::error::outcome_unknown(
                                    PoisonCause::TruncateFailed,
                                    format!(
                                        "WAL seek after truncate failed for {}: {}",
                                        path.display(),
                                        e
                                    ),
                                ));
                            }
                            if offset < 4 {
                                header_written.store(false, std::sync::atomic::Ordering::Release);
                            } else {
                                header_written.store(true, std::sync::atomic::Ordering::Release);
                            }

                            let mut last_hmac_guard = last_hmac.lock();
                            *last_hmac_guard = new_last_hmac;
                            truncate_epoch.fetch_add(1, std::sync::atomic::Ordering::Release);

                            Ok(())
                        }
                        .await;

                        let _ = ack.send(res);
                    }

                    WalCommand::Seal { ack } => {
                        let res: Result<PathBuf> = async {
                            check_writable_state(&poison_state, false)?;
                            sync_file_or_poison(
                                &mut file,
                                &poison_state,
                                0,
                                &path,
                                SyncSite::SealFile,
                                #[cfg(feature = "fault-injection")]
                                &faults,
                            )
                            .await?;

                            let mut seq = WAL_SEAL_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                            let sealed_path = loop {
                                let sealed_name = format!(
                                    "{}.sealed.{}",
                                    path.file_name().and_then(|n| n.to_str()).unwrap_or("wal"),
                                    seq
                                );
                                let candidate_path = path.with_file_name(sealed_name);

                                match io.exists(&candidate_path).await {
                                    Ok(true) => {
                                        seq = WAL_SEAL_COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                    }
                                    Ok(false) => break candidate_path,
                                    Err(e) => {
                                        return Err(ContextraError::Storage(format!(
                                            "WAL try_exists check failed during rotate_and_seal for {}: {}",
                                            candidate_path.display(),
                                            e
                                        )));
                                    }
                                }
                            };

                            io.rename(&path, &sealed_path)
                                .await
                                .map_err(|e| {
                                    ContextraError::Storage(format!(
                                        "WAL rotate_and_seal rename {} → {} fehlgeschlagen: {}",
                                        path.display(),
                                        sealed_path.display(),
                                        e
                                    ))
                                })?;

                            sync_dir_or_poison(
                                &io,
                                &sealed_path,
                                &poison_state,
                                0,
                                #[cfg(feature = "fault-injection")]
                                &faults,
                            )
                            .await?;

                            io.set_readonly(&sealed_path).await.map_err(|e| {
                                ContextraError::Storage(format!(
                                    "WAL set_readonly fehlgeschlagen: {}",
                                    e
                                ))
                            })?;

                            Ok(sealed_path)
                        }
                        .await;

                        let _ = ack.send(res);
                    }

                    WalCommand::Rewrite {
                        replayed_entries,
                        integrity_key,
                        ack,
                    } => {
                        let res: Result<()> = async {
                            check_writable_state(&poison_state, false)?;
                            let mut v3_entries = Vec::with_capacity(replayed_entries.len());
                            let mut prev_hmac = [0u8; 32];

                            for (_, entry, _) in &replayed_entries {
                                let v3_entry = WalEntry::try_new(
                                    entry.op.clone(),
                                    entry.seq_no,
                                    &integrity_key,
                                    prev_hmac,
                                )?;
                                prev_hmac = v3_entry.checksum;
                                v3_entries.push(v3_entry);
                            }

                            let mut total_bytes = Vec::new();
                            total_bytes.extend_from_slice(&WAL_V3_HEADER);

                            let last_hmac_val = if let Some(last_entry) = v3_entries.last() {
                                last_entry.checksum
                            } else {
                                [0u8; 32]
                            };

                            if let Some(km) = &key_manager {
                                let chunk_bytes = encode_encrypted_rewrite_chunks(&v3_entries, km)?;
                                total_bytes.extend_from_slice(&chunk_bytes);
                            } else {
                                for entry in &v3_entries {
                                    let bytes = entry.to_bytes()?;
                                    total_bytes.extend_from_slice(&bytes);
                                }
                            }

                            let write_res: Result<()> = async {
                                file.seek(std::io::SeekFrom::Start(0)).await.map_err(|e| {
                                    let _ = poison_state.compare_exchange(
                                        0,
                                        PoisonCause::TruncateFailed.to_u8(),
                                        std::sync::atomic::Ordering::SeqCst,
                                        std::sync::atomic::Ordering::SeqCst,
                                    );
                                    super::error::outcome_unknown(
                                        PoisonCause::TruncateFailed,
                                        format!(
                                            "WAL seek failed during migration for {}: {}",
                                            path.display(),
                                            e
                                        ),
                                    )
                                })?;
                                file.set_len(0).await.map_err(|e| {
                                    let _ = poison_state.compare_exchange(
                                        0,
                                        PoisonCause::TruncateFailed.to_u8(),
                                        std::sync::atomic::Ordering::SeqCst,
                                        std::sync::atomic::Ordering::SeqCst,
                                    );
                                    super::error::outcome_unknown(
                                        PoisonCause::TruncateFailed,
                                        format!(
                                            "WAL truncate failed during migration for {}: {}",
                                            path.display(),
                                            e
                                        ),
                                    )
                                })?;

                                file.write_all(&total_bytes).await.map_err(|e| {
                                    let _ = poison_state.compare_exchange(
                                        0,
                                        PoisonCause::WriteFailed.to_u8(),
                                        std::sync::atomic::Ordering::SeqCst,
                                        std::sync::atomic::Ordering::SeqCst,
                                    );
                                    super::error::outcome_unknown(
                                        PoisonCause::WriteFailed,
                                        format!(
                                            "WAL migration write failed for {}: {}",
                                            path.display(),
                                            e
                                        ),
                                    )
                                })?;
                                file.flush().await.map_err(|e| {
                                    let _ = poison_state.compare_exchange(
                                        0,
                                        PoisonCause::WriteFailed.to_u8(),
                                        std::sync::atomic::Ordering::SeqCst,
                                        std::sync::atomic::Ordering::SeqCst,
                                    );
                                    super::error::outcome_unknown(
                                        PoisonCause::WriteFailed,
                                        format!(
                                            "WAL migration flush failed for {}: {}",
                                            path.display(),
                                            e
                                        ),
                                    )
                                })?;

                                sync_file_or_poison(
                                    &mut file,
                                    &poison_state,
                                    0,
                                    &path,
                                    SyncSite::Rewrite,
                                    #[cfg(feature = "fault-injection")]
                                    &faults,
                                )
                                .await?;

                                Ok(())
                            }
                            .await;

                            write_res?;

                            let total_len_u64 = u64::try_from(total_bytes.len())
                                .map_err(|e| ContextraError::Storage(e.to_string()))?;
                            size.store(total_len_u64, std::sync::atomic::Ordering::SeqCst);
                            header_written.store(true, std::sync::atomic::Ordering::Release);
                            v4.store(false, std::sync::atomic::Ordering::Release);
                            let mut last_hmac_guard = last_hmac.lock();
                            *last_hmac_guard = last_hmac_val;

                            Ok(())
                        }
                        .await;

                        let _ = ack.send(res);
                    }

                    WalCommand::Scan {
                        file_size,
                        item_tx,
                        ack,
                    } => {
                        let res = crate::wal::io::do_scan_entries_with_callback(
                            &mut file,
                            file_size,
                            &path,
                            key_manager.as_deref(),
                            fallback_integrity_key,
                            allow_legacy_integrity_key_fallback
                                .load(std::sync::atomic::Ordering::SeqCst),
                            &legacy_key_used,
                            |seq, entry, pos| item_tx.send((seq, entry, pos)).is_ok(),
                        )
                        .await;

                        let _ = file.seek(std::io::SeekFrom::End(0)).await; // INTENTIONAL-DROP

                        let _ = ack.send(res);
                    }
                }
            }
        });

        *tx_guard = Some(tx);
        if let Ok(mut guard) = self.flusher_task.lock() {
            *guard = Some(handle);
        }
        Ok(())
    }
}

#[cfg(test)]
mod window_and_drain_tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use crate::wal::WalConfig;

    fn append(wal: &Wal) -> tokio::sync::oneshot::Receiver<Result<()>> {
        let tx = wal
            .flusher_tx
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
            .expect("flusher");
        let (ack, rx) = tokio::sync::oneshot::channel();
        tx.try_send(WalCommand::Append {
            payload: Vec::new(),
            last_hmac_val: [0u8; 32],
            ack,
            in_flight: None,
        })
        .expect("enqueue");
        rx
    }

    async fn open(dir: &tempfile::TempDir, window_micros: u64) -> Wal {
        let mut config = WalConfig::default();
        config.flusher_config.batch_window_micros = window_micros;
        Wal::open_with_config(dir.path().join("wal.log"), config)
            .await
            .expect("open")
    }

    /// Ohne angekündigte Appends wird das Sammelfenster nicht abgewartet.
    #[tokio::test]
    async fn unguarded_append_does_not_wait_for_the_window() {
        let dir = tempfile::tempdir().unwrap();
        let wal = open(&dir, 60_000_000).await;
        tokio::time::timeout(std::time::Duration::from_secs(10), append(&wal))
            .await
            .expect("waited for the batch window")
            .expect("ack")
            .expect("append");
    }

    #[tokio::test]
    async fn poison_drain_rejects_every_queued_append_with_a_typed_error() {
        let dir = tempfile::tempdir().unwrap();
        let wal = open(&dir, 0).await;
        wal.poison_with_cause(PoisonCause::FsyncFailed);
        // Beide liegen in der Queue, bevor der Flusher-Task läuft.
        let (first, second) = (append(&wal), append(&wal));
        for rx in [first, second] {
            let err = rx.await.expect("ack").expect_err("poisoned");
            assert!(
                matches!(err, contextra_types::ContextraError::Poisoned { .. }),
                "{err:?}"
            );
        }
    }
}
