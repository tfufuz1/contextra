//! # WAL V4 (`MFW4`): unverschlüsselte Frames ohne HMAC-Kette (`D-31`, `D-56`)
//!
//! Dateiaufbau: `"MFW4"`, danach Frames
//! `len:u32le | crc32:u32le | seq_no:u64le | op_type:u8 | tx_id:u64le | ...`.
//! `len` zählt alles nach sich selbst, `crc32` deckt alles ab `seq_no`.
//!
//! **Grenze:** CRC-32 erkennt Zufallsfehler, keine absichtliche Manipulation, und ein
//! sauber an einer Frame-Grenze gekürztes Segment ist nicht erkennbar.
//!
//! **Gap-Regel (`D-56`):** Ein ungültiger Frame ist ein abgerissenes Ende, außer dahinter
//! folgt ein gültiger Frame mit größerer Sequenznummer. Dann ist es Korruption (fail-stop).

use contextra_types::{ContextraError, Result, TOMBSTONE_BIT};

use super::encode::{decode_op, encode_op};
use super::{WalEntry, MAX_WAL_ENTRY_SIZE, WAL_V4_HEADER};

/// CRC-32 (4) + `seq_no` (8) + `op_type` (1) + `tx_id` (8).
const MIN_FRAME_LEN: usize = 21;

/// Kodiert einen Eintrag als V4-Frame. `checksum`/`prev_hmac` werden nicht gespeichert.
pub(super) fn encode_frame(entry: &WalEntry) -> Result<Vec<u8>> {
    let mut body = entry.seq_no.to_le_bytes().to_vec();
    encode_op(&mut body, &entry.op)?;

    let len = body.len().saturating_add(4);
    let len_u32 = u32::try_from(len)
        .ok()
        .filter(|l| *l <= MAX_WAL_ENTRY_SIZE)
        .ok_or_else(|| {
            ContextraError::Serialization(format!(
                "WAL entry too large: {len} bytes (max {MAX_WAL_ENTRY_SIZE})"
            ))
        })?;

    let mut frame = Vec::with_capacity(len.saturating_add(4));
    frame.extend_from_slice(&len_u32.to_le_bytes());
    frame.extend_from_slice(&crc32fast::hash(&body).to_le_bytes());
    frame.extend_from_slice(&body);
    Ok(frame)
}

fn read_u32(data: &[u8], at: usize) -> Option<u32> {
    let bytes = data.get(at..at.checked_add(4)?)?;
    Some(u32::from_le_bytes(bytes.try_into().ok()?))
}

/// Liefert den Body (ab `seq_no`) und das Frame-Ende, wenn bei `at` ein ganzer Frame liegt.
fn frame_bounds(data: &[u8], at: usize) -> Option<(&[u8], usize)> {
    let len = read_u32(data, at)? as usize;
    if !(MIN_FRAME_LEN..=MAX_WAL_ENTRY_SIZE as usize).contains(&len) {
        return None;
    }
    let body_start = at.checked_add(8)?;
    let end = at.checked_add(4)?.checked_add(len)?;
    Some((data.get(body_start..end)?, end))
}

fn seq_of(body: &[u8]) -> Option<u64> {
    Some(u64::from_le_bytes(body.get(0..8)?.try_into().ok()?))
}

fn decode_body(body: &[u8]) -> Option<WalEntry> {
    let seq_no = seq_of(body)?;
    let op = decode_op(*body.get(8)?, body.get(9..)?).ok()?;
    Some(WalEntry {
        op,
        seq_no,
        checksum: [0u8; 32],
        prev_hmac: [0u8; 32],
    })
}

fn decode_at(data: &[u8], at: usize) -> Option<(WalEntry, usize)> {
    let (body, end) = frame_bounds(data, at)?;
    if read_u32(data, at.checked_add(4)?)? != crc32fast::hash(body) {
        return None;
    }
    Some((decode_body(body)?, end))
}

/// Gibt es hinter `bad` einen gültigen Frame mit größerer Sequenznummer?
fn has_later_frame(data: &[u8], bad: usize, last_seq: u64) -> bool {
    (bad.saturating_add(1)..data.len()).any(|at| {
        // Billige Vorprüfung vor der CRC: Länge, Operationstyp, Sequenz.
        let plausible = frame_bounds(data, at).is_some_and(|(body, _)| {
            body.get(8).is_some_and(|op| *op <= 2)
                && seq_of(body).is_some_and(|s| s & !TOMBSTONE_BIT > last_seq)
        });
        plausible && decode_at(data, at).is_some()
    })
}

/// Durchläuft eine vollständige V4-Datei. `callback` erhält Sequenz, Eintrag und Frame-Ende
/// und kann mit `false` abbrechen.
pub(super) fn scan<F>(data: &[u8], mut callback: F) -> Result<()>
where
    F: FnMut(u64, WalEntry, u64) -> bool,
{
    let mut pos = WAL_V4_HEADER.len();
    let mut last_seq = 0u64;
    while pos < data.len() {
        let Some((entry, end)) = decode_at(data, pos) else {
            if has_later_frame(data, pos, last_seq) {
                return Err(ContextraError::wal_corruption(
                    pos as u64,
                    "invalid WAL frame followed by valid frames (D-56)",
                ));
            }
            tracing::warn!(offset = pos, "WAL torn tail");
            return Ok(());
        };
        last_seq = last_seq.max(entry.seq_no & !TOMBSTONE_BIT);
        pos = end;
        if !callback(entry.seq_no, entry, end as u64) {
            return Ok(());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

    use super::*;
    use crate::wal::WalOp;
    use contextra_types::TxId;

    fn entry(op: WalOp, seq_no: u64) -> WalEntry {
        WalEntry {
            op,
            seq_no,
            checksum: [0u8; 32],
            prev_hmac: [0u8; 32],
        }
    }

    fn sample() -> Vec<WalEntry> {
        let tx_id = TxId::new(7);
        vec![
            entry(
                WalOp::Put {
                    tx_id,
                    key: b"alpha".to_vec(),
                    value: b"one".to_vec(),
                },
                1,
            ),
            entry(
                WalOp::Delete {
                    tx_id,
                    key: b"beta".to_vec(),
                },
                2 | TOMBSTONE_BIT,
            ),
            entry(
                WalOp::TxEnd {
                    tx_id,
                    committed: true,
                },
                3,
            ),
        ]
    }

    /// Datei und Frame-Enden.
    fn file() -> (Vec<u8>, Vec<usize>) {
        let mut data = WAL_V4_HEADER.to_vec();
        let mut ends = Vec::new();
        for e in sample() {
            data.extend(encode_frame(&e).unwrap());
            ends.push(data.len());
        }
        (data, ends)
    }

    fn read(data: &[u8]) -> Result<Vec<WalEntry>> {
        let mut out = Vec::new();
        scan(data, |_, e, _| {
            out.push(e);
            true
        })?;
        Ok(out)
    }

    #[test]
    fn golden_fixture_matches_writer_and_reader() {
        let golden: &[u8] = include_bytes!("../../tests/fixtures/golden/wal_v4.bin");
        assert_eq!(file().0, golden);
        assert_eq!(read(golden).unwrap(), sample());
    }

    #[test]
    fn every_truncation_yields_a_clean_prefix() {
        let (data, ends) = file();
        for cut in WAL_V4_HEADER.len()..data.len() {
            let expected = ends.iter().filter(|end| **end <= cut).count();
            let got = read(&data[..cut]).unwrap();
            assert_eq!(got, sample()[..expected], "cut at {cut}");
        }
    }

    #[test]
    fn bit_flip_before_a_valid_frame_is_corruption_never_silent_loss() {
        let (data, ends) = file();
        let last_frame_start = ends[1];
        for pos in WAL_V4_HEADER.len()..last_frame_start {
            let mut broken = data.clone();
            broken[pos] ^= 0x40;
            assert!(read(&broken).is_err(), "flip at {pos} was accepted");
        }
    }

    #[test]
    fn damaged_last_frame_is_a_torn_tail() {
        let (data, ends) = file();
        for pos in ends[1]..data.len() {
            let mut broken = data.clone();
            broken[pos] ^= 0x40;
            assert_eq!(read(&broken).unwrap(), sample()[..2], "flip at {pos}");
        }
    }
}
