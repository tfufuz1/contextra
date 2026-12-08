//! Durable Checkpoint-Pins (`PINS`).
//!
//! Layout: `CPIN` · Version `1` · `u32` Anzahl · je Eintrag `u64` Sequenz + `u32` Zähler ·
//! `u32` CRC-32 über alles Vorige (Little Endian). Eine fehlende Datei bedeutet „keine
//! Pins“ (Altbestände); eine beschädigte verhindert das Öffnen, weil sonst gepinnte
//! Historie verworfen würde. Geschrieben wird ausschließlich atomar.

use crate::io_seam::StoreIo;
use crate::txn::SnapshotRegistry;
use contextra_types::{ContextraError, Result};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

const FILE_NAME: &str = "PINS";
const MAGIC: &[u8; 4] = b"CPIN";
const VERSION: u8 = 1;
const ENTRY_LEN: usize = 12;

type Counts = BTreeMap<u64, u32>;

fn corrupt(reason: &str) -> ContextraError {
    ContextraError::Storage(format!("Corrupt PINS file: {reason}").into())
}

fn encode(counts: &Counts) -> Result<Vec<u8>> {
    let len = u32::try_from(counts.len()).map_err(|_| corrupt("too many entries"))?;
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.push(VERSION);
    out.extend_from_slice(&len.to_le_bytes());
    for (seq, count) in counts {
        out.extend_from_slice(&seq.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
    }
    let crc = crc32fast::hash(&out);
    out.extend_from_slice(&crc.to_le_bytes());
    Ok(out)
}

fn decode(data: &[u8]) -> Result<Counts> {
    let (body, crc) = data
        .split_last_chunk::<4>()
        .ok_or_else(|| corrupt("truncated"))?;
    if crc32fast::hash(body) != u32::from_le_bytes(*crc) {
        return Err(corrupt("checksum mismatch"));
    }
    let rest = body
        .strip_prefix(MAGIC.as_slice())
        .ok_or_else(|| corrupt("bad magic"))?;
    let (&version, rest) = rest.split_first().ok_or_else(|| corrupt("no version"))?;
    if version != VERSION {
        return Err(corrupt("unsupported version"));
    }
    let (len, entries) = rest
        .split_first_chunk::<4>()
        .ok_or_else(|| corrupt("no count"))?;
    let len = usize::try_from(u32::from_le_bytes(*len)).map_err(|_| corrupt("count"))?;
    if len.checked_mul(ENTRY_LEN) != Some(entries.len()) {
        return Err(corrupt("length does not match count"));
    }
    let mut counts = Counts::new();
    for entry in entries.chunks_exact(ENTRY_LEN) {
        let (seq, count) = entry
            .split_first_chunk::<8>()
            .ok_or_else(|| corrupt("short entry"))?;
        let count = <[u8; 4]>::try_from(count).map_err(|_| corrupt("short entry"))?;
        let count = u32::from_le_bytes(count);
        if count == 0 || counts.insert(u64::from_le_bytes(*seq), count).is_some() {
            return Err(corrupt("invalid entry"));
        }
    }
    Ok(counts)
}

/// Hält `PINS` und die Pins der [`SnapshotRegistry`] deckungsgleich.
pub(crate) struct DurablePins {
    dir: PathBuf,
    io: StoreIo,
    registry: Arc<SnapshotRegistry>,
    counts: tokio::sync::Mutex<Counts>,
}

impl DurablePins {
    /// Lädt `PINS` und registriert jeden Pin. Muss vor dem ersten Flush laufen.
    pub(crate) async fn load(
        dir: PathBuf,
        io: StoreIo,
        registry: Arc<SnapshotRegistry>,
    ) -> Result<Self> {
        let path = dir.join(FILE_NAME);
        let counts = if io.exists(&path).await? {
            decode(&io.read(&path).await?)?
        } else {
            Counts::new()
        };
        for (&seq, &count) in &counts {
            for _ in 0..count {
                registry.pin(seq);
            }
        }
        Ok(Self {
            dir,
            io,
            registry,
            counts: tokio::sync::Mutex::new(counts),
        })
    }

    async fn persist(&self, counts: &Counts) -> Result<()> {
        self.io
            .write_atomic(&self.dir.join(FILE_NAME), encode(counts)?)
            .await?;
        self.io.sync_dir(&self.dir).await
    }

    /// Pinnt `seq`. Der Schutz gilt ab sofort und ist bei `Ok` durabel.
    pub(crate) async fn pin(&self, seq: u64) -> Result<()> {
        let seq = seq & !contextra_types::TOMBSTONE_BIT;
        let mut counts = self.counts.lock().await;
        let mut next = counts.clone();
        let count = next.entry(seq).or_insert(0);
        *count = count
            .checked_add(1)
            .ok_or_else(|| ContextraError::Storage("pin count overflow".into()))?;
        self.registry.pin(seq);
        if let Err(error) = self.persist(&next).await {
            self.registry.unpin(seq);
            return Err(error);
        }
        *counts = next;
        Ok(())
    }

    /// Gibt einen Pin auf `seq` frei; ohne Pin ein No-op. Bei `Err` bleibt er bestehen.
    pub(crate) async fn unpin(&self, seq: u64) -> Result<()> {
        let seq = seq & !contextra_types::TOMBSTONE_BIT;
        let mut counts = self.counts.lock().await;
        let mut next = counts.clone();
        match next.get_mut(&seq) {
            Some(count) if *count > 1 => *count -= 1,
            Some(_) => {
                next.remove(&seq);
            }
            None => return Ok(()),
        }
        self.persist(&next).await?;
        self.registry.unpin(seq);
        *counts = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOLDEN: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/golden/pins_v1.bin"
    );

    #[test]
    fn golden_pins_v1_decodes_and_reencodes() {
        let bytes = std::fs::read(GOLDEN).expect("fixture");
        let expected = Counts::from([(3, 1), (4_000_000_000_000, 2)]);
        assert_eq!(decode(&bytes).expect("decode"), expected);
        assert_eq!(encode(&expected).expect("encode"), bytes);
    }

    #[test]
    fn every_truncation_and_bit_flip_is_rejected() {
        let bytes = std::fs::read(GOLDEN).expect("fixture");
        for len in 0..bytes.len() {
            assert!(decode(bytes.get(..len).expect("prefix")).is_err());
        }
        for position in 0..bytes.len() {
            let mut flipped = bytes.clone();
            *flipped.get_mut(position).expect("byte") ^= 1;
            assert!(decode(&flipped).is_err(), "Position {position}");
        }
    }
}
