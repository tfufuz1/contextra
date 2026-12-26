//! Größengrenzen des Stores an einer Stelle (`SB-31`).
//!
//! Die Zulassung im Commit-Aktor prüft jede Anfrage gegen diese Grenzen, **bevor** Katalog,
//! `CommitSeq` oder Budget verändert werden. Was zugelassen ist, muss sich danach ins WAL
//! kodieren, in eine SSTable schreiben und wieder lesen lassen.

use contextra_ports::WalOp;
use contextra_types::{ContextraError, Result};

/// Größte Schlüssellänge in Byte; SSTable-Index und -Blöcke speichern die Länge als `u16`.
pub const MAX_KEY_SIZE: usize = 65_535;

/// Größter Wert, den ein **neuer** Commit schreiben darf (15 MiB). Liegt mit Abstand unter
/// der SSTable-Blockgrenze, die jeder ältere Leser durchsetzt.
pub const MAX_VALUE_SIZE: usize = 15 * 1024 * 1024;

/// Größter SSTable-Block, den der Leser annimmt (16 MiB).
pub(crate) const MAX_SST_BLOCK_SIZE: usize = 16 * 1024 * 1024;

/// Größter Wert aus Altbeständen, der samt längstem Schlüssel noch in einen Block passt.
/// Größere Werte ließen sich flushen, aber nie wieder lesen.
pub(crate) const MAX_STORED_VALUE_SIZE: usize = MAX_SST_BLOCK_SIZE - MAX_KEY_SIZE - 1024;

/// Größte Nutzlast eines WAL-Frames (64 MiB, Format `MFW5`).
pub(crate) const MAX_FRAME_PAYLOAD: usize = 64 * 1024 * 1024;

/// `commit_seq`, `commit_unix_ms`, `op_count`.
const FRAME_PAYLOAD_PREFIX: usize = 8 + 8 + 4;

pub(crate) fn validate_key(key: &[u8]) -> Result<()> {
    if key.is_empty() {
        return Err(ContextraError::invalid_input("Key cannot be empty"));
    }
    if key.len() > MAX_KEY_SIZE {
        return Err(ContextraError::invalid_input(format!(
            "Key length ({} bytes) exceeds limit of {MAX_KEY_SIZE} bytes",
            key.len()
        )));
    }
    Ok(())
}

pub(crate) fn validate_value(value: &[u8]) -> Result<()> {
    validate_value_len(value.len())
}

fn validate_value_len(len: usize) -> Result<()> {
    if len > MAX_VALUE_SIZE {
        return Err(ContextraError::invalid_input(format!(
            "Value length ({len} bytes) exceeds limit of {MAX_VALUE_SIZE} bytes"
        )));
    }
    Ok(())
}

/// Weist Operationen aus einem vorhandenen WAL ab, die sich nie in eine SSTable schreiben
/// und zurücklesen ließen. Frühere Stände haben sie angenommen.
pub(crate) fn check_replayable(ops: &[WalOp], commit_seq: u64) -> Result<()> {
    for op in ops {
        let key_len = crate::record::wal_op_key(op).map_or(0, |key| key.len());
        let value_len = match op {
            WalOp::PutRecord { record_bytes, .. } => record_bytes.len(),
            WalOp::PutManifest { manifest_bytes, .. } => manifest_bytes.len(),
            WalOp::KvPut { value, .. } => value.len(),
            WalOp::PutVector { values, .. } => crate::record::vector_encoded_len(values.len()),
            WalOp::PutSealedVector { sealed_bytes, .. } => sealed_bytes.len(),
            WalOp::Retire { .. } | WalOp::KvDelete { .. } | WalOp::DropCollection { .. } => 0,
        };
        if key_len > MAX_KEY_SIZE || value_len > MAX_STORED_VALUE_SIZE {
            return Err(ContextraError::UnsupportedStoreVersion {
                found: format!(
                    "oversize entry (key {key_len} bytes, value {value_len} bytes) in WAL at commit_seq {commit_seq}"
                )
                .into(),
            });
        }
    }
    Ok(())
}

/// Kodierte Länge einer Operation im `MFW5`-Payload, ohne sie zu kodieren.
fn encoded_op_len(op: &WalOp) -> usize {
    match op {
        WalOp::PutRecord { record_bytes, .. } => record_bytes.len().saturating_add(29),
        WalOp::PutVector { values, .. } => values.len().saturating_mul(4).saturating_add(25),
        WalOp::PutSealedVector { sealed_bytes, .. } => sealed_bytes.len().saturating_add(25),
        WalOp::Retire { .. } => 25,
        WalOp::PutManifest {
            doc_key,
            manifest_bytes,
            ..
        } => manifest_bytes
            .len()
            .saturating_add(doc_key.as_bytes().len())
            .saturating_add(28),
        WalOp::KvPut { key, value } => key.len().saturating_add(value.len()).saturating_add(9),
        WalOp::KvDelete { key } => key.len().saturating_add(5),
        WalOp::DropCollection { .. } => 13,
    }
}

/// Prüft die fertig übersetzten Operationen eines Commits samt abgeleiteter Schlüssel und
/// die Größe des daraus entstehenden WAL-Frames. Jeder Commit ist ein eigener Frame, der
/// Gruppen-Commit fasst nur Schreibvorgänge zusammen.
pub(crate) fn validate_ops(ops: &[WalOp]) -> Result<()> {
    let mut payload = FRAME_PAYLOAD_PREFIX;
    for op in ops {
        if let Some(key) = crate::record::wal_op_key(op) {
            validate_key(&key)?;
        }
        match op {
            WalOp::PutRecord { record_bytes, .. } => validate_value(record_bytes)?,
            WalOp::PutManifest { manifest_bytes, .. } => validate_value(manifest_bytes)?,
            WalOp::KvPut { value, .. } => validate_value(value)?,
            WalOp::PutVector { values, .. } => {
                validate_value_len(crate::record::vector_encoded_len(values.len()))?;
            }
            WalOp::PutSealedVector { sealed_bytes, .. } => validate_value(sealed_bytes)?,
            WalOp::Retire { .. } | WalOp::KvDelete { .. } | WalOp::DropCollection { .. } => {}
        }
        payload = payload.saturating_add(encoded_op_len(op));
    }
    if payload > MAX_FRAME_PAYLOAD {
        return Err(ContextraError::invalid_input(format!(
            "Commit payload ({payload} bytes) exceeds WAL frame limit of {MAX_FRAME_PAYLOAD} bytes"
        )));
    }
    Ok(())
}

#[cfg(all(test, not(contextra_loom)))]
mod tests {
    use super::*;
    use bytes::Bytes;
    use contextra_ports::DurableBatch;
    use contextra_types::{CatalogColId, ChunkSlot, CommitSeq, DocKey, GenerationId, TenantId};

    /// Die Längenformel muss byte-genau zum Kodierer passen.
    #[test]
    fn encoded_len_matches_mfw5_encoder() {
        let (tenant, col) = (TenantId::SYSTEM, CatalogColId(2));
        let (gen, slot) = (GenerationId(3), ChunkSlot(4));
        let bytes = Bytes::from_static(b"abcde");
        let ops = vec![
            WalOp::PutRecord {
                tenant,
                col,
                gen,
                slot,
                record_bytes: bytes.clone(),
            },
            WalOp::PutVector {
                tenant,
                col,
                slot,
                dim: 3,
                values: vec![1.0, 2.0, 3.0],
            },
            WalOp::PutSealedVector {
                tenant,
                col,
                slot,
                dim: 3,
                sealed_bytes: bytes.clone(),
            },
            WalOp::Retire {
                tenant,
                col,
                gen,
                slot,
            },
            WalOp::PutManifest {
                tenant,
                col,
                expected_version: None,
                doc_key: DocKey::try_new(b"doc".to_vec()).unwrap(),
                manifest_bytes: bytes.clone(),
            },
            WalOp::KvPut {
                key: bytes.clone(),
                value: bytes.clone(),
            },
            WalOp::KvDelete { key: bytes },
            WalOp::DropCollection { tenant, col },
        ];
        let expected = FRAME_PAYLOAD_PREFIX + ops.iter().map(encoded_op_len).sum::<usize>();
        let batch = DurableBatch {
            commit_seq: CommitSeq::ZERO,
            commit_unix_ms: 1,
            ops,
            applied_bytes: 0,
        };
        let encoded = crate::wal::mfw5::encode_batch_payload(&batch).unwrap();
        assert_eq!(encoded.len(), expected);
    }
}
