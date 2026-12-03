//! # Low-Level Dateisystem-I/O fuer WAL (Ring 1)
//!
//! Fuehrt sequentielle Appends und fsync-Befehle auf dem physischen Dateisystem durch.

use contextra_crypto::wal_crypto::{IntegrityVerifier, WalEntrySnapshot};
use contextra_types::{ContextraError, Result, TxId};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::legacy_integrity_key;
use super::{
    PreparedBatch, Wal, WalCommand, WalEntry, WalOp, WalVersion, MAX_WAL_ENTRY_SIZE, WAL_V2_HEADER,
    WAL_V3_HEADER,
};

#[allow(deprecated, clippy::too_many_arguments)]
pub(crate) async fn do_scan_entries_with_callback<F>(
    file: &mut super::WalFile,
    file_size: u64,
    path: &Path,
    _key_manager: Option<&super::KeyManager>,
    fallback_integrity_key: Option<[u8; 32]>,
    allow_legacy_integrity_key_fallback: bool,
    legacy_key_used: &std::sync::atomic::AtomicBool,
    mut callback: F,
) -> Result<WalVersion>
where
    F: FnMut(u64, WalEntry, u64) -> bool,
{
    file.seek(std::io::SeekFrom::Start(0))
        .await
        .map_err(|e| ContextraError::Storage(format!("WAL replay seek failed: {}", e)))?;

    // WalFile puffert Lesezugriffe selbst (kein BufReader nötig).
    let reader = file;

    let mut entries_count = 0u64;
    let mut pos = 0u64;

    let mut version = WalVersion::V1;
    if file_size == 0 {
        return Ok(version);
    }

    let key_manager = _key_manager;

    let integrity_key = if let Some(km) = key_manager {
        km.integrity_key()?
    } else if let Some(key) = fallback_integrity_key {
        key
    } else {
        return Err(ContextraError::Storage("No integrity key available".into()));
    };

    let mut verifier = IntegrityVerifier::new(&integrity_key);
    let mut using_legacy_key = false;
    let _ = (
        path,
        fallback_integrity_key,
        allow_legacy_integrity_key_fallback,
        &mut using_legacy_key,
    );

    if file_size >= 4 {
        let mut header_buf = [0u8; 4];
        if reader.read_exact(&mut header_buf).await.is_ok() {
            if header_buf == super::WAL_V4_HEADER {
                if key_manager.is_some() {
                    return Err(super::v4_downgrade_error(path));
                }
                // V4 braucht für die Gap-Regel die ganze Datei.
                let len = usize::try_from(file_size)
                    .map_err(|_| ContextraError::Storage("WAL too large".into()))?;
                let mut data = header_buf.to_vec();
                data.resize(len.max(header_buf.len()), 0);
                reader
                    .read_exact(data.get_mut(header_buf.len()..).unwrap_or_default())
                    .await
                    .map_err(|e| ContextraError::Storage(format!("WAL read failed: {e}")))?;
                super::v4::scan(&data, callback)?;
                return Ok(WalVersion::V4);
            } else if header_buf == WAL_V3_HEADER {
                version = WalVersion::V3;
                pos = 4;
            } else if header_buf == WAL_V2_HEADER {
                version = WalVersion::V2;
                pos = 4;
            } else {
                reader
                    .seek(std::io::SeekFrom::Start(0))
                    .await
                    .map_err(|e| {
                        ContextraError::Storage(format!("WAL replay seek failed: {}", e))
                    })?;
                pos = 0;
            }
        }
    }

    'scan_loop: while pos < file_size {
        let mut len_buf = [0u8; 4];
        if let Err(e) = reader.read_exact(&mut len_buf).await {
            if e.kind() == std::io::ErrorKind::UnexpectedEof {
                tracing::warn!(
                    "WAL tail corruption (partial entry length) at offset {}",
                    pos
                );
                break;
            }
            return Err(ContextraError::Storage(format!("WAL read failed: {}", e)));
        }

        let len = u32::from_le_bytes(len_buf) as usize;

        if len > MAX_WAL_ENTRY_SIZE as usize {
            if pos + 4 + len as u64 > file_size {
                if entries_count == 0 && file_size > 64 {
                    return Err(ContextraError::wal_corruption(
                        pos,
                        format!(
                            "WAL entry length ({}) exceeds hard limit and file size",
                            len
                        ),
                    ));
                }
                tracing::warn!("WAL tail corruption (huge len) at offset {}", pos);
                break;
            }
            return Err(ContextraError::wal_corruption(
                pos,
                format!("WAL entry too large ({} bytes)", len),
            ));
        }

        if pos + 4 + len as u64 > file_size {
            if entries_count == 0 && file_size > 64 {
                return Err(ContextraError::wal_corruption(
                    pos,
                    format!(
                        "WAL entry length ({}) exceeds file size ({}) at start of file",
                        len, file_size
                    ),
                ));
            }
            tracing::warn!("WAL tail corruption (partial entry) at offset {}", pos);
            break;
        }

        let mut entry_data_raw = vec![0u8; len];
        if let Err(e) = reader.read_exact(&mut entry_data_raw).await {
            if e.kind() == std::io::ErrorKind::UnexpectedEof {
                tracing::warn!(
                    "WAL tail corruption (truncated entry payload) at offset {}",
                    pos
                );
                break;
            }
            return Err(ContextraError::Storage(format!("WAL read failed: {}", e)));
        }

        let chunk_start_pos = pos;
        pos += (4 + len) as u64;

        {
            if let (Some(km), WalVersion::V2 | WalVersion::V3) = (key_manager, version) {
                if entry_data_raw.len() < 12 {
                    if pos >= file_size {
                        tracing::warn!("WAL truncated during read at offset {}", chunk_start_pos);
                        break;
                    }
                    return Err(ContextraError::Storage(
                        "WAL entry too short for nonce".into(),
                    ));
                }
                let nonce_slice = match entry_data_raw.get(0..12) {
                    Some(s) => s,
                    None => {
                        return Err(ContextraError::wal_corruption(
                            chunk_start_pos,
                            "WAL entry too short for nonce",
                        ));
                    }
                };
                let mut nonce = [0u8; 12];
                nonce.copy_from_slice(nonce_slice);
                let ciphertext = entry_data_raw.get(12..).ok_or_else(|| {
                    ContextraError::wal_corruption(chunk_start_pos, "WAL entry missing ciphertext")
                })?;
                let decrypted_data = match km.decrypt_auto_nonce(ciphertext, &nonce) {
                    Ok(data) => data,
                    Err(e) => {
                        if pos >= file_size {
                            // Policy: An AEAD decryption failure at physical tail can be caused by zero-filled/truncated write.
                            tracing::error!(
                                "WAL truncation at tail (offset {}), AEAD decryption failed: {}. Tolerated as incomplete tail write.",
                                chunk_start_pos,
                                e
                            );
                            break;
                        }
                        return Err(ContextraError::wal_corruption(
                            chunk_start_pos,
                            format!("Decryption failed: {}", e),
                        ));
                    }
                };

                let mut inner_slice = decrypted_data.as_slice();
                while !inner_slice.is_empty() {
                    if inner_slice.len() < 4 {
                        return Err(ContextraError::wal_corruption(
                            chunk_start_pos,
                            "Incomplete inner framing in decrypted batch",
                        ));
                    }
                    let inner_len_bytes: [u8; 4] =
                        match inner_slice.get(0..4).and_then(|s| s.try_into().ok()) {
                            Some(b) => b,
                            None => {
                                return Err(ContextraError::wal_corruption(
                                    chunk_start_pos,
                                    "Failed to extract inner WAL entry length",
                                ));
                            }
                        };
                    let inner_len = u32::from_le_bytes(inner_len_bytes) as usize;
                    if inner_slice.len() < 4 + inner_len {
                        return Err(ContextraError::wal_corruption(
                            chunk_start_pos,
                            "Truncated inner WAL entry payload in decrypted batch",
                        ));
                    }
                    let inner_entry_bytes = match inner_slice.get(4..4 + inner_len) {
                        Some(b) => b,
                        None => {
                            return Err(ContextraError::wal_corruption(
                                chunk_start_pos,
                                "Truncated inner WAL entry payload in decrypted batch",
                            ));
                        }
                    };
                    inner_slice = inner_slice.get(4 + inner_len..).unwrap_or(&[]);

                    let entry = match WalEntry::from_bytes_classified(inner_entry_bytes) {
                        Ok(e) => e,
                        Err(parse_err) => {
                            // Policy: Authenticated data is never a tail!
                            return Err(ContextraError::wal_corruption(
                                chunk_start_pos,
                                format!(
                                    "Deserialization failed in authenticated batch: {parse_err}"
                                ),
                            ));
                        }
                    };

                    let (op_type, key, value) = match &entry.op {
                        WalOp::Put { key, value, .. } => (0u8, key.clone(), value.clone()),
                        WalOp::Delete { key, .. } => (1u8, key.clone(), Vec::new()),
                        WalOp::TxEnd { committed, .. } => (2u8, Vec::new(), vec![*committed as u8]),
                    };

                    let snapshot = WalEntrySnapshot {
                        tx_id: entry.tx_id().inner(),
                        seq_no: entry.seq_no,
                        op_type,
                        key,
                        value,
                        checksum: entry.checksum,
                        prev_hmac: entry.prev_hmac,
                    };

                    #[allow(deprecated)]
                    let verify_res = match version {
                        WalVersion::V3 => verifier.verify_and_update_v3(&snapshot, chunk_start_pos),
                        WalVersion::V2 => verifier.verify_and_update_v2(&snapshot, chunk_start_pos),
                        WalVersion::V4 => Ok(()), // eigener Pfad (v4::scan)
                        WalVersion::V1 => {
                            verifier.skip_hmac_verify_legacy(&snapshot);
                            Ok(())
                        }
                    };

                    if let Err(e) = verify_res {
                        if !using_legacy_key && allow_legacy_integrity_key_fallback {
                            let legacy_key = legacy_integrity_key()?;
                            let mut legacy_verifier = IntegrityVerifier::new(&legacy_key);
                            legacy_verifier.set_last_hmac(verifier.last_hmac_snapshot());
                            let legacy_res =
                                match version {
                                    WalVersion::V3 => legacy_verifier
                                        .verify_and_update_v3(&snapshot, chunk_start_pos),
                                    WalVersion::V2 => legacy_verifier
                                        .verify_and_update_v2(&snapshot, chunk_start_pos),
                                    WalVersion::V4 => Ok(()), // eigener Pfad (v4::scan)
                                    WalVersion::V1 => {
                                        legacy_verifier.skip_hmac_verify_legacy(&snapshot);
                                        Ok(())
                                    }
                                };
                            if legacy_res.is_ok() {
                                tracing::warn!(
                                    target: "contextra_store::wal::legacy_fallback",
                                    wal_path = %path.display(),
                                    event = "legacy_integrity_key_fallback_used",
                                    "Legacy-WAL-Integritätsschlüssel aktiv für Segment {} — dieses Segment hat keine reale Manipulationssicherheit, da der Rückfallschlüssel öffentlich im Quellcode liegt.",
                                    path.display()
                                );
                                verifier = legacy_verifier;
                                using_legacy_key = true;
                                legacy_key_used.store(true, std::sync::atomic::Ordering::SeqCst);
                            } else {
                                return Err(e.into());
                            }
                        } else {
                            return Err(e.into());
                        }
                    }

                    entries_count += 1;
                    let seq = entry.seq_no;
                    if !callback(seq, entry, pos) {
                        break 'scan_loop;
                    }
                }
            } else {
                let decrypted_data;
                let entry_data = if let Some(km) = key_manager {
                    if entry_data_raw.len() < 12 {
                        return Err(ContextraError::Storage(
                            "WAL entry too short for nonce".into(),
                        ));
                    }
                    let nonce_slice = match entry_data_raw.get(0..12) {
                        Some(s) => s,
                        None => {
                            return Err(ContextraError::wal_corruption(
                                chunk_start_pos,
                                "WAL entry too short for nonce",
                            ));
                        }
                    };
                    let mut nonce = [0u8; 12];
                    nonce.copy_from_slice(nonce_slice);
                    let ciphertext = entry_data_raw.get(12..).ok_or_else(|| {
                        ContextraError::wal_corruption(
                            chunk_start_pos,
                            "WAL entry missing ciphertext",
                        )
                    })?;
                    decrypted_data = match km.decrypt_auto_nonce(ciphertext, &nonce) {
                        Ok(data) => data,
                        Err(e) => {
                            if version == WalVersion::V1 {
                                return Err(ContextraError::Storage(format!(
                                    "WAL entry at {} claims V1/plaintext format while KeyManager is active for {} \
                                     (decryption failed: {}) — refusing potential downgrade attack. \
                                     Set allow_legacy_integrity_key_fallback / min_wal_version appropriately if \
                                     this WAL genuinely predates encryption and requires migration.",
                                    chunk_start_pos,
                                    path.display(),
                                    e
                                )));
                            } else {
                                if pos >= file_size {
                                    tracing::error!(
                                        "WAL truncation at tail (offset {}), AEAD decryption failed: {}. Tolerated as incomplete tail write.",
                                        chunk_start_pos,
                                        e
                                    );
                                    break;
                                }
                                return Err(ContextraError::wal_corruption(
                                    chunk_start_pos,
                                    format!("Decryption failed: {}", e),
                                ));
                            }
                        }
                    };
                    &decrypted_data
                } else {
                    &entry_data_raw
                };

                let entry = match WalEntry::from_bytes_classified(entry_data) {
                    Ok(e) => e,
                    Err(parse_err) => {
                        if key_manager.is_some() && version != WalVersion::V1 {
                            return Err(ContextraError::wal_corruption(
                                chunk_start_pos,
                                format!(
                                    "Deserialization failed in authenticated entry: {parse_err}"
                                ),
                            ));
                        }
                        if let Some(err) = Wal::handle_wal_entry_parse_error(
                            parse_err,
                            chunk_start_pos,
                            pos,
                            file_size,
                        ) {
                            return Err(err);
                        }
                        break;
                    }
                };

                let (op_type, key, value) = match &entry.op {
                    WalOp::Put { key, value, .. } => (0u8, key.clone(), value.clone()),
                    WalOp::Delete { key, .. } => (1u8, key.clone(), Vec::new()),
                    WalOp::TxEnd { committed, .. } => (2u8, Vec::new(), vec![*committed as u8]),
                };

                let snapshot = WalEntrySnapshot {
                    tx_id: entry.tx_id().inner(),
                    seq_no: entry.seq_no,
                    op_type,
                    key,
                    value,
                    checksum: entry.checksum,
                    prev_hmac: entry.prev_hmac,
                };

                let verify_res = match version {
                    WalVersion::V3 => verifier.verify_and_update_v3(&snapshot, chunk_start_pos),
                    WalVersion::V2 => verifier.verify_and_update_v2(&snapshot, chunk_start_pos),
                    WalVersion::V4 => Ok(()), // eigener Pfad (v4::scan)
                    WalVersion::V1 => {
                        verifier.skip_hmac_verify_legacy(&snapshot);
                        Ok(())
                    }
                };

                if let Err(e) = verify_res {
                    if !using_legacy_key && allow_legacy_integrity_key_fallback {
                        let legacy_key = legacy_integrity_key()?;
                        let mut legacy_verifier = IntegrityVerifier::new(&legacy_key);
                        legacy_verifier.set_last_hmac(verifier.last_hmac_snapshot());
                        let legacy_res = match version {
                            WalVersion::V3 => {
                                legacy_verifier.verify_and_update_v3(&snapshot, chunk_start_pos)
                            }
                            WalVersion::V2 => {
                                legacy_verifier.verify_and_update_v2(&snapshot, chunk_start_pos)
                            }
                            WalVersion::V4 => Ok(()), // eigener Pfad (v4::scan)
                            WalVersion::V1 => {
                                legacy_verifier.skip_hmac_verify_legacy(&snapshot);
                                Ok(())
                            }
                        };
                        if legacy_res.is_ok() {
                            tracing::warn!(
                                target: "contextra_store::wal::legacy_fallback",
                                wal_path = %path.display(),
                                event = "legacy_integrity_key_fallback_used",
                                "Legacy-WAL-Integritätsschlüssel aktiv für Segment {} — dieses Segment hat keine reale Manipulationssicherheit, da der Rückfallschlüssel öffentlich im Quellcode liegt.",
                                path.display()
                            );
                            verifier = legacy_verifier;
                            using_legacy_key = true;
                            legacy_key_used.store(true, std::sync::atomic::Ordering::SeqCst);
                        } else {
                            return Err(e.into());
                        }
                    } else {
                        return Err(e.into());
                    }
                }

                entries_count += 1;
                let seq = entry.seq_no;
                if !callback(seq, entry, pos) {
                    break 'scan_loop;
                }
            }
        }
    }

    Ok(version)
}

impl Wal {
    pub(crate) async fn prepare_append_payload(
        &self,
        batch: &PreparedBatch,
    ) -> Result<(Vec<u8>, [u8; 32])> {
        if self.is_sealed() {
            return Err(ContextraError::Storage(format!(
                "Cannot append to sealed WAL segment {}",
                self.path.display()
            )));
        }

        let entries = &batch.0;
        if entries.is_empty() {
            return Ok((Vec::new(), [0u8; 32]));
        }

        #[cfg(feature = "fault-injection")]
        if let Some(kind) = self
            .faults
            .on_append(entries.iter().map(|e| e.tx_id().inner()))
            .await
        {
            return Err(ContextraError::Storage(format!(
                "Simulated WAL append_batch I/O failure via fault injection ({kind:?})"
            )));
        }

        let estimated_size = entries.len() * 256;
        let mut payload_bytes = Vec::with_capacity(estimated_size);
        let mut last_hmac_val = [0u8; 32];

        if let Some(km) = &self.key_manager {
            let max_frame_len = MAX_WAL_ENTRY_SIZE as usize;
            let max_plaintext_per_frame = max_frame_len.saturating_sub(28);

            let mut serialized_entries = Vec::with_capacity(entries.len());
            for entry in entries {
                let bytes = entry.to_bytes()?;
                let inner_record_len = bytes.len();

                if inner_record_len > max_plaintext_per_frame {
                    return Err(ContextraError::invalid_input(format!(
                        "WAL entry too large for frame: {} bytes plaintext (max frame payload {})",
                        inner_record_len, max_plaintext_per_frame
                    )));
                }

                let is_tx_end = matches!(entry.op, WalOp::TxEnd { .. });
                serialized_entries.push((is_tx_end, bytes, inner_record_len));
            }

            let km_clone = Arc::clone(km);
            let frames_payload = tokio::task::spawn_blocking(move || -> Result<Vec<u8>> {
                let mut out_bytes = Vec::with_capacity(estimated_size);
                let mut current_frame_plaintext = Vec::new();

                for (is_tx_end, bytes, inner_record_len) in serialized_entries {
                    if !current_frame_plaintext.is_empty()
                        && current_frame_plaintext
                            .len()
                            .saturating_add(inner_record_len)
                            > max_plaintext_per_frame
                    {
                        let (encrypted, nonce) =
                            km_clone.encrypt_auto_nonce(&current_frame_plaintext)?;
                        let chunk_len_usize =
                            12usize.checked_add(encrypted.len()).ok_or_else(|| {
                                ContextraError::invalid_input("Frame length calculation overflow")
                            })?;
                        let chunk_len = u32::try_from(chunk_len_usize).map_err(|_| {
                            ContextraError::invalid_input("Frame length exceeds u32")
                        })?;
                        if chunk_len > MAX_WAL_ENTRY_SIZE {
                            return Err(ContextraError::invalid_input(format!(
                                "Frame size {} exceeds MAX_WAL_ENTRY_SIZE {}",
                                chunk_len, MAX_WAL_ENTRY_SIZE
                            )));
                        }
                        out_bytes.extend_from_slice(&chunk_len.to_le_bytes());
                        out_bytes.extend_from_slice(&nonce);
                        out_bytes.extend_from_slice(&encrypted);

                        current_frame_plaintext.clear();
                    }

                    current_frame_plaintext.extend_from_slice(&bytes);

                    if is_tx_end {
                        let (encrypted, nonce) =
                            km_clone.encrypt_auto_nonce(&current_frame_plaintext)?;
                        let chunk_len_usize =
                            12usize.checked_add(encrypted.len()).ok_or_else(|| {
                                ContextraError::invalid_input("Frame length calculation overflow")
                            })?;
                        let chunk_len = u32::try_from(chunk_len_usize).map_err(|_| {
                            ContextraError::invalid_input("Frame length exceeds u32")
                        })?;
                        if chunk_len > MAX_WAL_ENTRY_SIZE {
                            return Err(ContextraError::invalid_input(format!(
                                "Frame size {} exceeds MAX_WAL_ENTRY_SIZE {}",
                                chunk_len, MAX_WAL_ENTRY_SIZE
                            )));
                        }
                        out_bytes.extend_from_slice(&chunk_len.to_le_bytes());
                        out_bytes.extend_from_slice(&nonce);
                        out_bytes.extend_from_slice(&encrypted);

                        current_frame_plaintext.clear();
                    }
                }

                if !current_frame_plaintext.is_empty() {
                    let (encrypted, nonce) =
                        km_clone.encrypt_auto_nonce(&current_frame_plaintext)?;
                    let chunk_len_usize =
                        12usize.checked_add(encrypted.len()).ok_or_else(|| {
                            ContextraError::invalid_input("Frame length calculation overflow")
                        })?;
                    let chunk_len = u32::try_from(chunk_len_usize)
                        .map_err(|_| ContextraError::invalid_input("Frame length exceeds u32"))?;
                    if chunk_len > MAX_WAL_ENTRY_SIZE {
                        return Err(ContextraError::invalid_input(format!(
                            "Frame size {} exceeds MAX_WAL_ENTRY_SIZE {}",
                            chunk_len, MAX_WAL_ENTRY_SIZE
                        )));
                    }
                    out_bytes.extend_from_slice(&chunk_len.to_le_bytes());
                    out_bytes.extend_from_slice(&nonce);
                    out_bytes.extend_from_slice(&encrypted);
                }

                Ok(out_bytes)
            })
            .await
            .map_err(|e| ContextraError::Storage(format!("WAL encryption task panicked: {e}")))??;

            payload_bytes = frames_payload;
            if let Some(last) = entries.last() {
                last_hmac_val = last.checksum;
            }
        } else {
            let v4 = self.v4.load(std::sync::atomic::Ordering::SeqCst);
            for entry in entries {
                let bytes = if v4 {
                    super::v4::encode_frame(entry)?
                } else {
                    entry.to_bytes()?
                };
                payload_bytes.extend_from_slice(&bytes);
                last_hmac_val = entry.checksum;
            }
        }

        Ok((payload_bytes, last_hmac_val))
    }

    pub async fn append_batch(&self, batch: PreparedBatch) -> Result<()> {
        let next_seq_after = batch.0.last().map(|e| e.seq_no.saturating_add(1));
        let in_flight =
            super::flusher::InFlightAppendGuard::new(Arc::clone(&self.in_flight_appends));
        let ack_rx = {
            let truncate_guard = self.lock_truncate().await;
            self.enqueue_append_batch_inner(batch, &truncate_guard, in_flight)
                .await?
        };
        ack_rx
            .await
            .map_err(|_| ContextraError::Storage("WAL flusher dropped".into()))??;
        if let Some(next_seq) = next_seq_after {
            self.next_wal_seq
                .store(next_seq, std::sync::atomic::Ordering::SeqCst);
        }
        Ok(())
    }

    pub async fn enqueue_append_batch_locked(
        &self,
        batch: PreparedBatch,
        guard: &TruncateGuard<'_>,
    ) -> Result<tokio::sync::oneshot::Receiver<Result<()>>> {
        let in_flight =
            super::flusher::InFlightAppendGuard::new(Arc::clone(&self.in_flight_appends));
        self.enqueue_append_batch_inner(batch, guard, in_flight)
            .await
    }

    async fn enqueue_append_batch_inner(
        &self,
        batch: PreparedBatch,
        guard: &TruncateGuard<'_>,
        in_flight: super::flusher::InFlightAppendGuard,
    ) -> Result<tokio::sync::oneshot::Receiver<Result<()>>> {
        self.check_truncate_guard(guard)?;
        self.ensure_writable(false)?;
        let entries = &batch.0;
        if entries.is_empty() {
            let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
            let _ = ack_tx.send(Ok(()));
            return Ok(ack_rx);
        }

        let (payload_bytes, last_hmac_val) = self.prepare_append_payload(&batch).await?;

        let flusher_tx = {
            let guard = self.flusher_tx.read().unwrap_or_else(|e| e.into_inner());
            guard.clone()
        };

        let tx = flusher_tx
            .ok_or_else(|| ContextraError::Storage("WAL flusher actor is not enabled".into()))?;

        let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
        tx.send(WalCommand::Append {
            payload: payload_bytes,
            last_hmac_val,
            ack: ack_tx,
            in_flight: Some(in_flight),
        })
        .await
        .map_err(|_| ContextraError::Storage("WAL flusher channel closed".into()))?;

        Ok(ack_rx)
    }

    pub async fn append_batch_locked(
        &self,
        batch: PreparedBatch,
        guard: &TruncateGuard<'_>,
    ) -> Result<()> {
        let next_seq_after = batch.0.last().map(|e| e.seq_no.saturating_add(1));
        let ack_rx = self.enqueue_append_batch_locked(batch, guard).await?;
        ack_rx
            .await
            .map_err(|_| ContextraError::Storage("WAL flusher dropped".into()))??;
        if let Some(next_seq) = next_seq_after {
            self.next_wal_seq
                .store(next_seq, std::sync::atomic::Ordering::SeqCst);
        }
        Ok(())
    }

    /// Non-blocking attempt to append a prepared batch. Returns `Err(ContextraError::Storage("WAL queue full (backpressure)"))`
    /// if the flusher channel buffer is full.
    pub async fn try_append_batch(&self, batch: PreparedBatch) -> Result<()> {
        let next_seq_after = batch.0.last().map(|e| e.seq_no.saturating_add(1));
        let in_flight =
            super::flusher::InFlightAppendGuard::new(Arc::clone(&self.in_flight_appends));
        let ack_rx = {
            let truncate_guard = self.lock_truncate().await;
            self.try_enqueue_append_batch_inner(batch, &truncate_guard, in_flight)
                .await?
        };
        ack_rx
            .await
            .map_err(|_| ContextraError::Storage("WAL flusher dropped".into()))??;
        if let Some(next_seq) = next_seq_after {
            self.next_wal_seq
                .store(next_seq, std::sync::atomic::Ordering::SeqCst);
        }
        Ok(())
    }

    pub async fn try_enqueue_append_batch_locked(
        &self,
        batch: PreparedBatch,
        guard: &TruncateGuard<'_>,
    ) -> Result<tokio::sync::oneshot::Receiver<Result<()>>> {
        let in_flight =
            super::flusher::InFlightAppendGuard::new(Arc::clone(&self.in_flight_appends));
        self.try_enqueue_append_batch_inner(batch, guard, in_flight)
            .await
    }

    async fn try_enqueue_append_batch_inner(
        &self,
        batch: PreparedBatch,
        guard: &TruncateGuard<'_>,
        in_flight: super::flusher::InFlightAppendGuard,
    ) -> Result<tokio::sync::oneshot::Receiver<Result<()>>> {
        self.check_truncate_guard(guard)?;
        self.ensure_writable(false)?;
        let entries = &batch.0;
        if entries.is_empty() {
            let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
            let _ = ack_tx.send(Ok(()));
            return Ok(ack_rx);
        }

        let (payload_bytes, last_hmac_val) = self.prepare_append_payload(&batch).await?;

        let flusher_tx = {
            let guard = self.flusher_tx.read().unwrap_or_else(|e| e.into_inner());
            guard.clone()
        };

        let tx = flusher_tx
            .ok_or_else(|| ContextraError::Storage("WAL flusher actor is not enabled".into()))?;

        let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
        tx.try_send(WalCommand::Append {
            payload: payload_bytes,
            last_hmac_val,
            ack: ack_tx,
            in_flight: Some(in_flight),
        })
        .map_err(|e| match e {
            tokio::sync::mpsc::error::TrySendError::Full(_) => {
                ContextraError::Storage("WAL queue full (backpressure)".into())
            }
            tokio::sync::mpsc::error::TrySendError::Closed(_) => {
                ContextraError::Storage("WAL flusher channel closed".into())
            }
        })?;

        Ok(ack_rx)
    }

    pub async fn try_append_batch_locked(
        &self,
        batch: PreparedBatch,
        guard: &TruncateGuard<'_>,
    ) -> Result<()> {
        let next_seq_after = batch.0.last().map(|e| e.seq_no.saturating_add(1));
        let ack_rx = self.try_enqueue_append_batch_locked(batch, guard).await?;
        ack_rx
            .await
            .map_err(|_| ContextraError::Storage("WAL flusher dropped".into()))??;
        if let Some(next_seq) = next_seq_after {
            self.next_wal_seq
                .store(next_seq, std::sync::atomic::Ordering::SeqCst);
        }
        Ok(())
    }

    /// Scans the WAL entry by entry, executing full HMAC chain validation, CRC checks, and key manager decryption.
    ///
    /// Invokes `callback(seq_no, entry, end_offset)` for each valid entry.
    /// If `callback` returns `false`, scanning halts early.
    pub async fn scan_entries_with_callback<F>(
        &self,
        file_size: u64,
        mut callback: F,
    ) -> Result<WalVersion>
    where
        F: FnMut(u64, WalEntry, u64) -> bool,
    {
        let flusher_tx = {
            let guard = self.flusher_tx.read().unwrap_or_else(|e| e.into_inner());
            guard.clone()
        };

        let tx = flusher_tx
            .ok_or_else(|| ContextraError::Storage("WAL flusher actor is not enabled".into()))?;

        let (item_tx, mut item_rx) = tokio::sync::mpsc::unbounded_channel();
        let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();

        tx.send(WalCommand::Scan {
            file_size,
            item_tx,
            ack: ack_tx,
        })
        .await
        .map_err(|_| ContextraError::Storage("WAL flusher channel closed".into()))?;

        let mut stopped = false;
        while let Some((seq, entry, pos)) = item_rx.recv().await {
            if !stopped && !callback(seq, entry, pos) {
                stopped = true;
            }
        }

        let version = ack_rx
            .await
            .map_err(|_| ContextraError::Storage("WAL flusher dropped".into()))??;

        Ok(version)
    }

    /// Rewrites legacy V1 or V2 WAL files as V3.
    pub(crate) async fn rewrite_as_v3(
        &self,
        replayed_entries: &[(u64, WalEntry, u64)],
    ) -> Result<()> {
        let integrity_key = self.get_integrity_key()?;
        self.rewrite_as_v3_with_key_inner(replayed_entries, integrity_key)
            .await
    }

    /// Rewrites legacy V1 or V2 WAL files as V3 using an explicit integrity key.
    #[cfg(feature = "fault-injection")]
    pub async fn rewrite_as_v3_with_integrity_key(
        &self,
        replayed_entries: &[(u64, WalEntry, u64)],
        integrity_key: [u8; 32],
    ) -> Result<()> {
        self.rewrite_as_v3_with_key_inner(replayed_entries, integrity_key)
            .await
    }

    async fn rewrite_as_v3_with_key_inner(
        &self,
        replayed_entries: &[(u64, WalEntry, u64)],
        integrity_key: [u8; 32],
    ) -> Result<()> {
        self.ensure_writable(false)?;
        let flusher_tx = {
            let guard = self.flusher_tx.read().unwrap_or_else(|e| e.into_inner());
            guard.clone()
        };

        let tx = flusher_tx
            .ok_or_else(|| ContextraError::Storage("WAL flusher actor is not enabled".into()))?;

        let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
        tx.send(WalCommand::Rewrite {
            replayed_entries: replayed_entries.to_vec(),
            integrity_key,
            ack: ack_tx,
        })
        .await
        .map_err(|_| ContextraError::Storage("WAL flusher channel closed".into()))?;

        ack_rx
            .await
            .map_err(|_| ContextraError::Storage("WAL flusher dropped".into()))??;

        Ok(())
    }

    /// Erwirbt `truncate_lock` und kürzt das WAL. Nicht aufrufen, solange der Aufrufer
    /// bereits `truncate_lock` hält; dafür `truncate_locked` mit dem vorhandenen Zeugen nutzen.
    pub async fn truncate(&self, offset: u64, new_last_hmac: [u8; 32]) -> Result<()> {
        let guard = self.lock_truncate().await;
        self.truncate_locked(&guard, offset, new_last_hmac).await
    }

    /// Kürzt unter einem bereits gehaltenen `truncate_lock`-Zeugen.
    pub async fn truncate_locked(
        &self,
        guard: &TruncateGuard<'_>,
        offset: u64,
        new_last_hmac: [u8; 32],
    ) -> Result<()> {
        self.check_truncate_guard(guard)?;
        self.truncate_inner(offset, new_last_hmac, false).await
    }

    /// Gemeinsamer Kern: sendet den Befehl an den Flusher. Aufrufer hält `truncate_lock`.
    pub(crate) async fn truncate_inner(
        &self,
        offset: u64,
        new_last_hmac: [u8; 32],
        allow_when_torn: bool,
    ) -> Result<()> {
        self.ensure_writable(true)?;

        let flusher_tx = {
            let guard = self.flusher_tx.read().unwrap_or_else(|e| e.into_inner());
            guard.clone()
        };
        let tx = flusher_tx
            .ok_or_else(|| ContextraError::Storage("WAL flusher actor is not enabled".into()))?;

        let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
        tx.send(WalCommand::Truncate {
            offset,
            new_last_hmac,
            allow_when_torn,
            ack: ack_tx,
        })
        .await
        .map_err(|_| ContextraError::Storage("WAL flusher channel closed".into()))?;

        ack_rx.await.map_err(|_| {
            ContextraError::Storage("WAL flusher dropped ack for truncate command".into())
        })??;

        if offset <= 4 {
            self.next_wal_seq
                .store(1, std::sync::atomic::Ordering::SeqCst);
        }

        Ok(())
    }

    pub(crate) fn set_next_wal_seq_locked(
        &self,
        guard: &TruncateGuard<'_>,
        next_seq: u64,
    ) -> Result<()> {
        self.check_truncate_guard(guard)?;
        self.next_wal_seq
            .store(next_seq.max(1), std::sync::atomic::Ordering::SeqCst);
        Ok(())
    }

    /// Erwirbt `truncate_lock` und liefert den Zeugen, den Append und Truncate verlangen.
    pub async fn lock_truncate(&self) -> TruncateGuard<'_> {
        TruncateGuard {
            owner: Arc::as_ptr(&self.truncate_lock) as usize,
            _guard: self.truncate_lock.lock().await,
        }
    }

    /// Prüft, dass der Zeuge zu genau diesem `Wal` gehört (Segment-Identität).
    pub(crate) fn check_truncate_guard(&self, guard: &TruncateGuard<'_>) -> Result<()> {
        if guard.owner == Arc::as_ptr(&self.truncate_lock) as usize {
            Ok(())
        } else {
            Err(ContextraError::Internal(
                "TruncateGuard belongs to a different WAL segment".into(),
            ))
        }
    }

    /// Rollback nach einem fehlgeschlagenen Append unter gehaltenem Zeugen.
    ///
    /// - Kein Poison: Kette und Datei auf den Startzustand zurückkürzen.
    /// - `TornWrite`: Kürzen auf den Startzustand, danach Wiederherstellung (siehe `recover_from_poison_locked`).
    /// - Irreversibler Poison (`FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged`):
    ///   kein Truncate, kein Recover. Der Seitenzustand ist unbekannt; der Fehler geht an den Aufrufer.
    pub(crate) async fn rollback_failed_append_locked(
        &self,
        guard: &TruncateGuard<'_>,
        start_offset: u64,
        start_hmac: [u8; 32],
    ) -> Result<()> {
        self.check_truncate_guard(guard)?;
        match self.poison_cause() {
            None => self.truncate_inner(start_offset, start_hmac, false).await,
            Some(crate::wal::PoisonCause::TornWrite) => {
                self.truncate_inner(start_offset, start_hmac, true).await?;
                self.recover_from_poison_locked(guard).await
            }
            Some(_irreversible) => Ok(()),
        }
    }
}

impl Wal {
    /// Merkt einen Append vor, dessen Ausgang kein Aufrufer mehr abwartet (Abbruch des
    /// Commit-Futures). Synchron, damit aus `Drop` nutzbar; muss geschehen, **bevor**
    /// `commit_mutex` frei wird.
    pub(crate) fn mark_append_abandoned(&self, start_offset: u64, start_hmac: [u8; 32]) {
        *self.abandoned_append.lock() = Some((start_offset, start_hmac));
    }

    /// Kürzt einen abgebrochenen Append zurück. Der `Truncate`-Befehl durchläuft dieselbe
    /// FIFO wie der `Append` und wirkt daher erst, nachdem dieser geschrieben oder
    /// verworfen ist. Die Vormerkung bleibt bei Fehler oder Abbruch bestehen (fail-closed).
    /// Aufrufer halten `commit_mutex` und **nicht** `truncate_lock`.
    pub(crate) async fn repair_abandoned_append(&self) -> Result<()> {
        let pending = *self.abandoned_append.lock();
        let Some((start_offset, start_hmac)) = pending else {
            return Ok(());
        };
        let guard = self.lock_truncate().await;
        self.rollback_failed_append_locked(&guard, start_offset, start_hmac)
            .await?;
        *self.abandoned_append.lock() = None;
        Ok(())
    }
}

/// Zeugentyp: beweist, dass `truncate_lock` des angegebenen `Wal` gehalten wird.
/// Einziger Konstruktor ist `Wal::lock_truncate`. Der Besitz ist ein Typ, keine Konvention.
pub struct TruncateGuard<'a> {
    owner: usize,
    _guard: crate::lsm::lock_order::Ranked<tokio::sync::MutexGuard<'a, ()>>,
}

impl Wal {
    pub async fn rotate_and_seal(&self) -> Result<PathBuf> {
        self.sealed.store(true, std::sync::atomic::Ordering::SeqCst);

        let flusher_tx = {
            let mut guard = self
                .flusher_tx
                .write()
                .map_err(|_| ContextraError::Storage("flusher_tx RwLock poisoned".into()))?;
            guard.take()
        };

        let tx = flusher_tx
            .ok_or_else(|| ContextraError::Storage("WAL flusher actor is not enabled".into()))?;

        let (ack_tx, ack_rx) = tokio::sync::oneshot::channel();
        tx.send(WalCommand::Seal { ack: ack_tx })
            .await
            .map_err(|_| ContextraError::Storage("WAL flusher channel closed".into()))?;

        let sealed_path = ack_rx
            .await
            .map_err(|_| ContextraError::Storage("WAL flusher dropped".into()))??;

        Ok(sealed_path)
    }

    pub async fn find_tx_offset(&self, target_tx_id: TxId) -> Result<(u64, [u8; 32])> {
        let (offset, hmac, _) = self.find_tx_offset_and_seq(target_tx_id).await?;
        Ok((offset, hmac))
    }

    pub(crate) async fn find_tx_offset_and_seq(
        &self,
        target_tx_id: TxId,
    ) -> Result<(u64, [u8; 32], u64)> {
        let file_size = self
            .io
            .len(&self.path)
            .await
            .map_err(|e| ContextraError::Storage(e.to_string()))?;

        let mut last_offset = 0u64;
        let mut last_hmac = [0u8; 32];
        let mut last_seq = 0u64;
        let mut found_rollback_point = false;

        self.scan_entries_with_callback(file_size, |seq, entry, offset| {
            let entry_tx = entry.tx_id().inner();
            if target_tx_id.inner() < TxId::INTERNAL_BASE && entry_tx >= TxId::INTERNAL_BASE {
                last_offset = offset;
                last_hmac = entry.checksum;
                last_seq = seq;
                return true;
            }

            if entry_tx > target_tx_id.inner() {
                found_rollback_point = true;
                return false;
            }
            last_offset = offset;
            last_hmac = entry.checksum;
            last_seq = seq;
            true
        })
        .await?;

        let _ = found_rollback_point;
        Ok((last_offset, last_hmac, last_seq))
    }

    /// Returns a snapshot of the last HMAC written to the log.
    pub async fn last_hmac_snapshot(&self) -> [u8; 32] {
        *self.last_hmac.lock()
    }
}

#[cfg(windows)]
pub(crate) fn set_restrictive_file_acl(path: &Path) -> Result<()> {
    contextra_sys::set_restrictive_file_acl(path)
        .map_err(|e| ContextraError::Storage(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io_seam::StoreIo;
    use crate::wal::WalFile;
    use contextra_ports::VfsOpenOptions;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_do_scan_entries_with_callback_v3_without_key_manager() {
        let dir = tempdir().expect("tempdir creation failed");
        let file_path = dir.path().join("test_v3.wal");

        let io = StoreIo::default();
        {
            let create = VfsOpenOptions {
                read: true,
                write: true,
                create_new: true,
                append: true,
                ..Default::default()
            };
            let mut file = WalFile::new(
                io.open_async(&file_path, create)
                    .await
                    .expect("file create failed"),
            );
            file.write_all(&WAL_V3_HEADER)
                .await
                .expect("write header failed");
            file.flush().await.expect("flush failed");
        }

        let mut file = WalFile::new(
            io.open_async(&file_path, VfsOpenOptions::read_only())
                .await
                .expect("open read failed"),
        );

        let fallback_key = [1u8; 32];
        let mut scanned_entries = Vec::new();

        let dummy_legacy_flag = std::sync::atomic::AtomicBool::new(false);
        let res = do_scan_entries_with_callback(
            &mut file,
            4,
            &file_path,
            None,
            Some(fallback_key),
            false,
            &dummy_legacy_flag,
            |_seq, entry, _pos| {
                scanned_entries.push(entry);
                true
            },
        )
        .await;

        assert!(res.is_ok());
        assert_eq!(res.expect("scan result"), WalVersion::V3);
        assert!(scanned_entries.is_empty());
    }
}
