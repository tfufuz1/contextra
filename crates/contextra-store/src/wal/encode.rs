//! # WAL-Frame-Kodierung (Ring 1)
//!
//! Kodiert und dekodiert WAL-Eintraege mit Laengenfeldern, Sequenznummern und Prüfsummen.

use contextra_crypto::wal_crypto::WalHmac;
use contextra_types::{ContextraError, Result, TxId};

use super::MAX_WAL_ENTRY_SIZE;

fn checked_u32_len(len: usize, field: &str) -> Result<u32> {
    u32::try_from(len).map_err(|_| {
        ContextraError::Serialization(format!("WAL {field} exceeds the u32 format limit"))
    })
}

fn checked_encoded_size(parts: &[usize], field: &str) -> Result<usize> {
    parts.iter().try_fold(0usize, |total, part| {
        total
            .checked_add(*part)
            .ok_or_else(|| ContextraError::Serialization(format!("WAL {field} size overflow")))
    })
}

/// Typed parsing errors encountered when decoding WAL entries from raw bytes.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum WalParseError {
    #[error("WAL entry too short for CRC header")]
    HeaderTooShort,
    #[error("CRC mismatch: stored={stored:#010x}, computed={computed:#010x}")]
    CrcMismatch { stored: u32, computed: u32 },
    #[error("WAL payload truncated")]
    Truncated,
    #[error("key_len exceeds 1 MiB limit")]
    OversizedKey,
    #[error("val_len exceeds {limit} bytes limit")]
    OversizedValue { limit: usize },
    #[error("Unknown WAL op type: {0}")]
    UnknownOp(u8),
    #[error("Invalid TxEnd committed flag: {0} (must be 0 or 1)")]
    InvalidCommittedByte(u8),
    #[error("Trailing bytes after WAL entry operation payload")]
    TrailingBytes,
    #[error("Malformed WAL entry: {0}")]
    Malformed(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub enum WalOp {
    /// Inserts or updates a key-value pair.
    Put {
        tx_id: TxId,
        key: Vec<u8>,
        value: Vec<u8>,
    },
    /// Deletes a key.
    Delete { tx_id: TxId, key: Vec<u8> },
    /// Transaction outcome marker (committed / aborted).
    TxEnd { tx_id: TxId, committed: bool },
}

impl WalOp {
    pub fn tx_id(&self) -> TxId {
        match self {
            WalOp::Put { tx_id, .. } => *tx_id,
            WalOp::Delete { tx_id, .. } => *tx_id,
            WalOp::TxEnd { tx_id, .. } => *tx_id,
        }
    }
}

/// Magic header for V2 batch-encrypted WAL files (`b"MFW2"`).
pub const WAL_V2_HEADER: [u8; 4] = *b"MFW2";

/// Magic header for V3 WAL files (`b"MFW3"`).
pub const WAL_V3_HEADER: [u8; 4] = *b"MFW3";

/// Magic header for V4 WAL files (`b"MFW4"`): CRC-32 only, no HMAC chain, never encrypted.
pub const WAL_V4_HEADER: [u8; 4] = *b"MFW4";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum WalVersion {
    V1, // Legacy: kein HMAC
    V2, // Current: HMAC ohne tx_id
    V3, // New: HMAC mit tx_id
    V4, // CRC-32 ohne HMAC (D-31), nur unverschlüsselt
}

/// A batch of prepared WAL entries bound to a specific HMAC chain.
///
/// `PreparedBatch` has a private inner field and cannot be constructed outside `wal.rs`.
/// It can only be created by calling [`crate::wal::Wal::prepare_batch`].
#[derive(Debug, Clone)]
pub struct PreparedBatch(pub(crate) Vec<WalEntry>);

impl PreparedBatch {
    /// Einträge ohne Kette, für Pfade, die nie in ein WAL geschrieben werden.
    pub(crate) fn unchained(ops: Vec<(WalOp, u64)>) -> Self {
        Self(
            ops.into_iter()
                .map(|(op, seq_no)| WalEntry {
                    op,
                    seq_no,
                    checksum: [0u8; 32],
                    prev_hmac: [0u8; 32],
                })
                .collect(),
        )
    }

    /// Returns `true` if the batch contains no entries.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Returns the number of entries in the batch.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Returns a slice of the inner WAL entries.
    pub fn entries(&self) -> &[WalEntry] {
        &self.0
    }

    /// Consumes the `PreparedBatch` and returns the inner vector of entries.
    pub fn into_inner(self) -> Vec<WalEntry> {
        self.0
    }

    /// Extends this prepared batch with entries from another prepared batch.
    pub fn extend(&mut self, other: PreparedBatch) {
        self.0.extend(other.0);
    }
}

/// A single entry in the Write-Ahead Log.
#[derive(Debug, Clone, PartialEq)]
pub struct WalEntry {
    /// The operation performed.
    pub op: WalOp,
    /// Sequence number assigned to the operation.
    pub seq_no: u64,
    /// HMAC of the current entry (includes previous HMAC).
    pub checksum: [u8; 32],
    /// HMAC of the previous entry (the chain link).
    pub prev_hmac: [u8; 32],
}

impl WalEntry {
    pub fn tx_id(&self) -> TxId {
        self.op.tx_id()
    }
}

impl WalEntry {
    /// Creates a new WAL entry with HMAC-SHA256 checksum and chaining.
    pub fn try_new(
        op: WalOp,
        seq_no: u64,
        integrity_key: &[u8],
        prev_hmac: [u8; 32],
    ) -> Result<Self> {
        let checksum = Self::compute_checksum_v3(&op, seq_no, integrity_key, prev_hmac)?;
        Ok(Self {
            op,
            seq_no,
            checksum,
            prev_hmac,
        })
    }

    /// Computes V3 checksum (includes tx_id and length prefixes for key/value).
    pub fn compute_checksum_v3(
        op: &WalOp,
        seq_no: u64,
        integrity_key: &[u8],
        prev_hmac: [u8; 32],
    ) -> Result<[u8; 32]> {
        let mut mac = WalHmac::new(integrity_key)?;

        // Hash Chaining: binding to the previous entry
        mac.update(&prev_hmac);
        mac.update(&seq_no.to_le_bytes());

        // tx_id MUST come before op_type
        let tx_id_bytes = op.tx_id().inner().to_le_bytes();
        mac.update(&tx_id_bytes);

        match op {
            WalOp::Put { key, value, .. } => {
                mac.update(&[0u8]); // op type
                mac.update(&checked_u32_len(key.len(), "key")?.to_le_bytes());
                mac.update(key);
                mac.update(&checked_u32_len(value.len(), "value")?.to_le_bytes());
                mac.update(value);
            }
            WalOp::Delete { key, .. } => {
                mac.update(&[1u8]); // op type
                mac.update(&checked_u32_len(key.len(), "key")?.to_le_bytes());
                mac.update(key);
            }
            WalOp::TxEnd { committed, .. } => {
                mac.update(&[2u8]); // op type
                mac.update(&[*committed as u8]);
            }
        }
        Ok(mac.finalize())
    }

    /// Legacy V2 checksum calculation (without tx_id and length-prefixes in HMAC).
    pub fn compute_checksum_v2(
        op: &WalOp,
        seq_no: u64,
        integrity_key: &[u8],
        prev_hmac: [u8; 32],
    ) -> Result<[u8; 32]> {
        let mut mac = WalHmac::new(integrity_key)?;

        mac.update(&prev_hmac);
        mac.update(&seq_no.to_le_bytes());
        match op {
            WalOp::Put { key, value, .. } => {
                mac.update(&[0u8]);
                mac.update(key);
                mac.update(value);
            }
            WalOp::Delete { key, .. } => {
                mac.update(&[1u8]);
                mac.update(key);
            }
            WalOp::TxEnd { committed, .. } => {
                mac.update(&[2u8]);
                mac.update(&[*committed as u8]);
            }
        }
        Ok(mac.finalize())
    }

    pub fn compute_checksum(
        op: &WalOp,
        seq_no: u64,
        integrity_key: &[u8],
        prev_hmac: [u8; 32],
    ) -> Result<[u8; 32]> {
        Self::compute_checksum_v3(op, seq_no, integrity_key, prev_hmac)
    }

    /// Serializes the entry to bytes.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        match &self.op {
            WalOp::Put { key, value, .. } => {
                checked_u32_len(key.len(), "key")?;
                checked_u32_len(value.len(), "value")?;
            }
            WalOp::Delete { key, .. } => {
                checked_u32_len(key.len(), "key")?;
            }
            WalOp::TxEnd { .. } => {}
        }
        let op_size = match &self.op {
            WalOp::Put { key, value, .. } => {
                checked_encoded_size(&[1, 8, 4, key.len(), 4, value.len()], "Put operation")?
            }
            WalOp::Delete { key, .. } => {
                checked_encoded_size(&[1, 8, 4, key.len()], "Delete operation")?
            }
            WalOp::TxEnd { .. } => checked_encoded_size(&[1, 8, 1], "TxEnd operation")?,
        };

        // payload = seq_no(8) + checksum(32) + prev_hmac(32) + op
        let payload_size = 72usize
            .checked_add(op_size)
            .ok_or_else(|| ContextraError::Serialization("WAL payload size overflow".into()))?;
        // total_payload = CRC32(4) + payload
        let total_payload_size = 4usize
            .checked_add(payload_size)
            .ok_or_else(|| ContextraError::Serialization("WAL entry size overflow".into()))?;
        // total_size = length_prefix(4) + total_payload
        let total_size = 4usize
            .checked_add(total_payload_size)
            .ok_or_else(|| ContextraError::Serialization("WAL entry size overflow".into()))?;

        let mut buf = Vec::with_capacity(total_size);

        // 1. Length Prefix
        if total_payload_size > MAX_WAL_ENTRY_SIZE as usize {
            return Err(ContextraError::Serialization(format!(
                "WAL entry too large: {} bytes (max {})",
                total_payload_size, MAX_WAL_ENTRY_SIZE
            )));
        }
        buf.extend_from_slice(&checked_u32_len(total_payload_size, "entry")?.to_le_bytes());

        // 2. CRC32 Placeholder (we'll fill this at the end)
        let crc_offset = buf.len();
        buf.extend_from_slice(&[0u8; 4]);

        // 3. Payload
        let payload_start = buf.len();
        buf.extend_from_slice(&self.seq_no.to_le_bytes());
        buf.extend_from_slice(&self.checksum);
        buf.extend_from_slice(&self.prev_hmac);

        encode_op(&mut buf, &self.op)?;

        // 4. Compute CRC32 over payload and fill placeholder
        let crc = crc32fast::hash(buf.get(payload_start..).unwrap_or_default());
        buf.get_mut(crc_offset..crc_offset + 4)
            .ok_or_else(|| ContextraError::Internal("WAL encode: CRC placeholder missing".into()))?
            .copy_from_slice(&crc.to_le_bytes());

        Ok(buf)
    }

    /// Deserializes a WAL entry from bytes, returning a classified `WalParseError` on failure.
    pub fn from_bytes_classified(data: &[u8]) -> std::result::Result<Self, WalParseError> {
        let crc_bytes = data.get(0..4).ok_or(WalParseError::HeaderTooShort)?;
        let stored_crc = u32::from_le_bytes(
            crc_bytes
                .try_into()
                .map_err(|_| WalParseError::HeaderTooShort)?,
        );

        let payload = data.get(4..).ok_or(WalParseError::HeaderTooShort)?;
        let computed_crc = crc32fast::hash(payload);

        if stored_crc != computed_crc {
            return Err(WalParseError::CrcMismatch {
                stored: stored_crc,
                computed: computed_crc,
            });
        }

        let seq_bytes = payload.get(0..8).ok_or(WalParseError::Truncated)?;
        let checksum_bytes = payload.get(8..40).ok_or(WalParseError::Truncated)?;
        let prev_hmac_bytes = payload.get(40..72).ok_or(WalParseError::Truncated)?;
        let op_type = *payload.get(72).ok_or(WalParseError::Truncated)?;
        let remaining = payload.get(73..).ok_or(WalParseError::Truncated)?;

        let seq_no =
            u64::from_le_bytes(seq_bytes.try_into().map_err(|_| WalParseError::Truncated)?);
        let checksum: [u8; 32] = checksum_bytes
            .try_into()
            .map_err(|_| WalParseError::Truncated)?;
        let prev_hmac: [u8; 32] = prev_hmac_bytes
            .try_into()
            .map_err(|_| WalParseError::Truncated)?;

        let op = decode_op(op_type, remaining)?;

        Ok(Self {
            op,
            seq_no,
            checksum,
            prev_hmac,
        })
    }

    /// Deserializes a WAL entry from bytes, verifying CRC32.
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        Self::from_bytes_classified(data).map_err(|e| ContextraError::Serialization(e.to_string()))
    }
}

/// Dekodiert den Operationsteil eines Frames (`tx_id | ...`); gemeinsam für V3 und V4.
pub(super) fn decode_op(
    op_type: u8,
    remaining: &[u8],
) -> std::result::Result<WalOp, WalParseError> {
    let (op, read_bytes) = match op_type {
        0 => {
            // Put
            let tx_bytes = remaining.get(0..8).ok_or(WalParseError::Truncated)?;
            let klen_bytes = remaining.get(8..12).ok_or(WalParseError::Truncated)?;

            let tx_id = TxId::new(u64::from_le_bytes(
                tx_bytes.try_into().map_err(|_| WalParseError::Truncated)?,
            ));
            let key_len = u32::from_le_bytes(
                klen_bytes
                    .try_into()
                    .map_err(|_| WalParseError::Truncated)?,
            ) as usize;

            if key_len > 1024 * 1024 {
                return Err(WalParseError::OversizedKey);
            }

            let key_end = 12usize
                .checked_add(key_len)
                .ok_or(WalParseError::Malformed("key offset overflow"))?;

            let key = remaining
                .get(12..key_end)
                .ok_or(WalParseError::Truncated)?
                .to_vec();

            let vlen_start = key_end;
            let vlen_end = vlen_start
                .checked_add(4)
                .ok_or(WalParseError::Malformed("val_len offset overflow"))?;

            let vlen_bytes = remaining
                .get(vlen_start..vlen_end)
                .ok_or(WalParseError::Truncated)?;

            let val_len = u32::from_le_bytes(
                vlen_bytes
                    .try_into()
                    .map_err(|_| WalParseError::Truncated)?,
            ) as usize;

            if val_len > MAX_WAL_ENTRY_SIZE as usize {
                return Err(WalParseError::OversizedValue {
                    limit: MAX_WAL_ENTRY_SIZE as usize,
                });
            }

            let val_start = vlen_end;
            let val_end = val_start
                .checked_add(val_len)
                .ok_or(WalParseError::Malformed("value offset overflow"))?;

            let value = remaining
                .get(val_start..val_end)
                .ok_or(WalParseError::Truncated)?
                .to_vec();

            (WalOp::Put { tx_id, key, value }, val_end)
        }
        1 => {
            // Delete
            let tx_bytes = remaining.get(0..8).ok_or(WalParseError::Truncated)?;
            let klen_bytes = remaining.get(8..12).ok_or(WalParseError::Truncated)?;

            let tx_id = TxId::new(u64::from_le_bytes(
                tx_bytes.try_into().map_err(|_| WalParseError::Truncated)?,
            ));
            let key_len = u32::from_le_bytes(
                klen_bytes
                    .try_into()
                    .map_err(|_| WalParseError::Truncated)?,
            ) as usize;

            if key_len > 1024 * 1024 {
                return Err(WalParseError::OversizedKey);
            }

            let key_end = 12usize
                .checked_add(key_len)
                .ok_or(WalParseError::Malformed("key offset overflow"))?;

            let key = remaining
                .get(12..key_end)
                .ok_or(WalParseError::Truncated)?
                .to_vec();

            (WalOp::Delete { tx_id, key }, key_end)
        }
        2 => {
            // TxEnd
            let tx_bytes = remaining.get(0..8).ok_or(WalParseError::Truncated)?;
            let committed_byte = *remaining.get(8).ok_or(WalParseError::Truncated)?;

            let tx_id = TxId::new(u64::from_le_bytes(
                tx_bytes.try_into().map_err(|_| WalParseError::Truncated)?,
            ));
            if committed_byte > 1 {
                return Err(WalParseError::InvalidCommittedByte(committed_byte));
            }
            let committed = committed_byte == 1;

            (WalOp::TxEnd { tx_id, committed }, 9usize)
        }
        _ => return Err(WalParseError::UnknownOp(op_type)),
    };

    if remaining.len() > read_bytes {
        return Err(WalParseError::TrailingBytes);
    }

    Ok(op)
}

/// Kodiert `op_type | tx_id | ...`; gemeinsam für V3 und V4.
pub(super) fn encode_op(buf: &mut Vec<u8>, op: &WalOp) -> Result<()> {
    match op {
        WalOp::Put { tx_id, key, value } => {
            buf.push(0u8);
            buf.extend_from_slice(&tx_id.inner().to_le_bytes());
            buf.extend_from_slice(&checked_u32_len(key.len(), "key")?.to_le_bytes());
            buf.extend_from_slice(key);
            buf.extend_from_slice(&checked_u32_len(value.len(), "value")?.to_le_bytes());
            buf.extend_from_slice(value);
        }
        WalOp::Delete { tx_id, key } => {
            buf.push(1u8);
            buf.extend_from_slice(&tx_id.inner().to_le_bytes());
            buf.extend_from_slice(&checked_u32_len(key.len(), "key")?.to_le_bytes());
            buf.extend_from_slice(key);
        }
        WalOp::TxEnd { tx_id, committed } => {
            buf.push(2u8);
            buf.extend_from_slice(&tx_id.inner().to_le_bytes());
            buf.push(*committed as u8);
        }
    }
    Ok(())
}
