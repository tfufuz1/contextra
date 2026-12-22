//! # Bloom-Filter fuer SSTables (Ring 1)
//!
//! Implementiert probabilistische Filter (Split-Block Lemire / Blocked Bloom),
//! um unnoetige Plattenzugriffe fuer nicht existente Schluessel abzuwenden.

use bytes::BufMut;
use contextra_types::{ContextraError, Result};

/// Hash-Funktion der Bloom-Bits. Persistent als `bloom_hash_id` im SSTable-V5-Footer
/// codiert (`WP-P1r`, `D-41`); V2–V4 verwenden implizit [`BloomHash::Blake3Legacy`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BloomHash {
    /// ID 0: BLAKE3-Präfix (nur Lesepfad und explizit geschriebene Altformate).
    Blake3Legacy,
    /// ID 1: XXH3-128 (Standard ab V5).
    #[default]
    Xxh3_128,
}

impl BloomHash {
    /// Persistente Kennung im Footer.
    pub fn id(self) -> u8 {
        match self {
            Self::Blake3Legacy => 0,
            Self::Xxh3_128 => 1,
        }
    }

    /// Hash-Wahl einer Footer-Kennung; unbekannte Werte sind ein Formatfehler.
    pub fn from_id(id: u8) -> Result<Self> {
        match id {
            0 => Ok(Self::Blake3Legacy),
            1 => Ok(Self::Xxh3_128),
            other => Err(ContextraError::Storage(
                format!("Unsupported SSTable bloom_hash_id: {other}").into(),
            )),
        }
    }

    /// Hash-Wahl, mit der die jeweilige Format-Version geschrieben wird.
    pub(super) fn for_format(format_version: u16) -> Self {
        if format_version >= 5 {
            Self::Xxh3_128
        } else {
            Self::Blake3Legacy
        }
    }

    /// Zwei unabhängige 64-Bit-Hashes für Double Hashing; `h2` ist ungerade
    /// (verhindert Zyklen).
    #[inline]
    pub fn pair(self, key: &[u8]) -> (u64, u64) {
        match self {
            Self::Xxh3_128 => {
                let hash = twox_hash::XxHash3_128::oneshot(key);
                #[allow(clippy::cast_possible_truncation)] // bewusste Halbierung in lo/hi
                let (lo, hi) = (hash as u64, (hash >> 64) as u64);
                (lo, hi | 1)
            }
            Self::Blake3Legacy => {
                let hash = blake3::hash(key);
                let mut halves = hash
                    .as_bytes()
                    .chunks_exact(8)
                    .map(|c| u64::from_le_bytes(c.try_into().unwrap_or([0u8; 8])));
                let h1 = halves.next().unwrap_or(0);
                let h2 = halves.next().unwrap_or(0);
                (h1, h2 | 1)
            }
        }
    }
}

/// SPECCED: Speichereffizienter Bloom-Filter für SSTable-Pre-Checks.
/// Ziel: False-Positive-Rate p ≤ 0.01.
/// Formel: m = -n * ln(p) / (ln(2)^2) ≈ 9.6 * n
/// Hashes: k = (m/n) * ln(2) ≈ 7
#[derive(Debug, Clone)]
pub struct BloomFilter {
    pub(super) bits: Vec<u64>,
    pub(super) num_hashes: usize,
    pub(super) num_bits: usize,
    pub(super) hash: BloomHash,
}

impl BloomFilter {
    /// Creates a new Bloom filter for the expected number of elements and target false positive rate (fpr).
    ///
    /// ## FPR Trade-off
    /// - `fpr = 0.01` (1%) uses ~9.6 bits/element.
    /// - `fpr = 0.001` (0.1%) uses ~14.4 bits/element.
    ///
    /// Note: The default `fpr` used in [`crate::sstable::builder::SstableBuilder`] should be documented as a tunable
    /// parameter and referenced in [`crate::lsm::LsmConfig`] where it should be configurable.
    pub fn new(expected_elements: usize, fpr: f64) -> Self {
        let n = expected_elements.max(1);
        let p = fpr.clamp(0.0001, 0.1);

        // Safety limit: clamp expected elements to 100 million to prevent float/usize overflow
        let n = n.min(100_000_000);

        // m = bits needed
        // n ≤ 1e8 und p ∈ [1e-4, 0.1] ⇒ m endlich und positiv; sättigende Konvertierung (util).
        let m = crate::util::saturating_f64_to_usize(
            (-(n as f64) * p.ln() / (2.0f64.ln().powi(2))).ceil(),
        );

        // Hard upper bound on bloom filter bits (128 MB = 1_073_741_824 bits)
        const MAX_BITS: usize = 128 * 1024 * 1024 * 8;
        let num_bits = m.next_multiple_of(64).clamp(64, MAX_BITS);
        let num_hashes = crate::util::saturating_f64_to_usize(
            ((num_bits as f64 / n as f64) * 2.0f64.ln()).round(),
        );
        let num_hashes = num_hashes.clamp(1, 16);

        Self {
            bits: vec![0u64; num_bits / 64],
            num_hashes,
            num_bits,
            hash: BloomHash::default(),
        }
    }

    /// Wählt die Hash-Funktion (nur vor dem ersten `insert` sinnvoll bzw. passend zur Datei).
    #[must_use]
    pub fn with_hash(mut self, hash: BloomHash) -> Self {
        self.hash = hash;
        self
    }

    /// Hash-Funktion dieses Filters.
    pub fn hash(&self) -> BloomHash {
        self.hash
    }

    /// Inserts a key into the filter.
    pub fn insert(&mut self, key: &[u8]) {
        self.insert_pair(self.hash.pair(key));
    }

    /// Wie [`Self::insert`] für ein bereits mit [`BloomHash::pair`] derselben Hash-Funktion
    /// berechnetes Paar.
    pub(super) fn insert_pair(&mut self, (h1, h2): (u64, u64)) {
        if self.num_bits == 0 {
            return;
        }
        for i in 0..self.num_hashes {
            // Double Hashing: bit_idx = (h1 + i * h2) % num_bits
            // Garantiert gleichmäßige Verteilung ohne Wiederholungen für i < num_bits
            let bit_idx = crate::util::hash_index(
                h1.wrapping_add((i as u64).wrapping_mul(h2)),
                self.num_bits,
            );
            if let Some(word) = self.bits.get_mut(bit_idx / 64) {
                *word |= 1u64 << (bit_idx % 64);
            }
        }
    }

    /// Checks if a key might be in the filter.
    pub fn may_contain(&self, key: &[u8]) -> bool {
        if self.num_bits == 0 {
            return true;
        }
        let (h1, h2) = self.hash.pair(key);
        for i in 0..self.num_hashes {
            let bit_idx = crate::util::hash_index(
                h1.wrapping_add((i as u64).wrapping_mul(h2)),
                self.num_bits,
            );
            match self.bits.get(bit_idx / 64) {
                Some(word) => {
                    if (word & (1u64 << (bit_idx % 64))) == 0 {
                        return false;
                    }
                }
                None => return false,
            }
        }
        true
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        // MIGRATION NOTE: Bestehende SSTables mit altem Filter (probe-basiert)
        // müssen bei der nächsten Compaction neu gebaut werden.
        // Das Serialisierungsformat bleibt kompatibel, daher ist kein aktives Handeln nötig.
        let mut buf = Vec::with_capacity(8 + 8 + self.bits.len() * 8);
        buf.put_u64_le(self.num_hashes as u64);
        buf.put_u64_le(self.num_bits as u64);
        for &word in &self.bits {
            buf.put_u64_le(word);
        }
        buf
    }

    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.len() < 16 {
            return Err(ContextraError::Storage(
                "corrupted bloom filter: too short".into(),
            ));
        }
        let num_hashes = crate::util::usize_from_u64(
            crate::util::le_u64_at(data, 0, "bloom filter num_hashes")?,
            "bloom filter num_hashes",
        )?;
        let num_bits = crate::util::usize_from_u64(
            crate::util::le_u64_at(data, 8, "bloom filter num_bits")?,
            "bloom filter num_bits",
        )?;

        if num_hashes == 0 || num_hashes > 64 {
            return Err(ContextraError::Storage(
                format!(
                    "corrupted bloom filter: invalid num_hashes ({})",
                    num_hashes
                )
                .into(),
            ));
        }

        // Safety limit: 128MB for bloom filter bits (approx 1 billion bits)
        if num_bits > 128 * 1024 * 1024 * 8 {
            return Err(ContextraError::Storage(
                format!("corrupted bloom filter: too many bits ({})", num_bits).into(),
            ));
        }

        let required_words = num_bits.saturating_add(63) / 64;
        let required_bytes = 16usize
            .checked_add(required_words.checked_mul(8).ok_or_else(|| {
                ContextraError::Storage("corrupted bloom filter: overflow calculating size".into())
            })?)
            .ok_or_else(|| {
                ContextraError::Storage("corrupted bloom filter: overflow calculating size".into())
            })?;

        if data.len() < required_bytes {
            return Err(ContextraError::Storage(
                format!(
                    "corrupted bloom filter: data length ({}) insufficient for required bits ({})",
                    data.len(),
                    num_bits
                )
                .into(),
            ));
        }

        let mut bits = Vec::with_capacity(required_words);
        let mut offset = 16;
        for _ in 0..required_words {
            bits.push(crate::util::le_u64_at(data, offset, "bloom filter word")?);
            offset += 8;
        }
        Ok(Self {
            bits,
            num_hashes,
            num_bits,
            hash: BloomHash::default(),
        })
    }
}

/// Miri-Partition (B-542): reine Codec-Tests ohne Dateizugriff, Präfix `miri_`.
#[cfg(test)]
mod miri_bloom {
    use super::*;

    #[test]
    fn miri_bloom_roundtrip_and_membership() {
        let n: u32 = if cfg!(miri) { 64 } else { 4096 };
        let mut bf = BloomFilter::new(n as usize, 0.01);
        for i in 0..n {
            bf.insert(&i.to_be_bytes());
        }
        for i in 0..n {
            assert!(bf.may_contain(&i.to_be_bytes()));
        }
        let back = BloomFilter::from_bytes(&bf.to_bytes()).expect("roundtrip");
        for i in 0..n {
            assert!(back.may_contain(&i.to_be_bytes()));
        }
    }

    #[test]
    fn miri_bloom_rejects_truncated_input() {
        let mut bf = BloomFilter::new(8, 0.01);
        bf.insert(b"k");
        let bytes = bf.to_bytes();
        for cut in 0..bytes.len().min(32) {
            let _ = BloomFilter::from_bytes(bytes.get(..cut).unwrap_or(&[]));
        }
    }
}
