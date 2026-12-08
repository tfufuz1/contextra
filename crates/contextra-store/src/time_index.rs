//! Deterministischer `TimeIndex` für `as_of`- und TTL-Auflösung (`SPEC §6.9`, `D-66`, `D-87`, `T-15`).
//!
//! Bildet monoton geklemmte Frame-Zeitstempel (`commit_unix_ms`) in `O(log N)` per
//! `partition_point` auf [`CommitSeq`] ab.

use contextra_types::{CommitSeq, ContextraError, Result};

/// Deterministische Abbildung `commit_unix_ms -> CommitSeq`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimeIndex {
    entries: Vec<(u64, CommitSeq)>,
}

impl TimeIndex {
    /// Erzeugt einen leeren `TimeIndex`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Rekonstruiert einen `TimeIndex` aus bereits durch WAL/Manifest dekodierten Einträgen.
    pub fn from_decoded(entries: Vec<(u64, CommitSeq)>) -> Result<Self> {
        let mut idx = Self::with_capacity(entries.len());
        for (ts, seq) in entries {
            idx.record(ts, seq)?;
        }
        Ok(idx)
    }

    /// Erzeugt einen `TimeIndex` mit voralloziierter Kapazität.
    pub fn with_capacity(cap: usize) -> Self {
        Self {
            entries: Vec::with_capacity(cap),
        }
    }

    /// Hängt ein `(commit_unix_ms, seq)`-Paar an. Prüft Monotonie (`I-WAL-1`, `D-87`).
    pub fn record(&mut self, commit_unix_ms: u64, seq: CommitSeq) -> Result<()> {
        if let Some(&(last_ts, last_seq)) = self.entries.last() {
            if seq <= last_seq {
                return Err(ContextraError::InvalidSequenceNumber(seq.as_u64()));
            }
            let clamped_ts = commit_unix_ms.max(last_ts);
            self.entries.push((clamped_ts, seq));
        } else {
            self.entries.push((commit_unix_ms, seq));
        }
        Ok(())
    }

    /// Liefert die höchste `CommitSeq` mit `commit_unix_ms <= query_unix_ms` (`O(log N)`, `T-15`).
    pub fn resolve_at_or_before(&self, query_unix_ms: u64) -> Option<CommitSeq> {
        let pos = self.entries.partition_point(|&(ts, _)| ts <= query_unix_ms);
        pos.checked_sub(1)
            .and_then(|idx| self.entries.get(idx))
            .map(|&(_, seq)| seq)
    }

    /// Liefert die Einträge als Slice für Manifest-/Flush-Persistenz.
    pub fn entries(&self) -> &[(u64, CommitSeq)] {
        &self.entries
    }

    /// Anzahl der Einträge.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Prüft auf Leere.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Entfernt alte Einträge strikt vor `min_seq` (`gc_horizon`).
    pub fn prune_before(&mut self, min_seq: CommitSeq) {
        let keep_from = self
            .entries
            .partition_point(|&(_, seq)| seq < min_seq)
            .saturating_sub(1);
        if keep_from > 0 {
            self.entries.drain(..keep_from);
        }
    }

    /// Kanonische binäre Kodierung für Flush-Persistenz (`ver=1 | count:u32le | (ts:u64le, seq:u64le)*`).
    pub fn encode(&self) -> Result<Vec<u8>> {
        let count = u32::try_from(self.entries.len())
            .map_err(|_| ContextraError::Serialization("TimeIndex entries exceed u32".into()))?;
        let mut out = Vec::with_capacity(5 + self.entries.len() * 16);
        out.push(1u8);
        out.extend_from_slice(&count.to_le_bytes());
        for &(ts, seq) in &self.entries {
            out.extend_from_slice(&ts.to_le_bytes());
            out.extend_from_slice(&seq.as_u64().to_le_bytes());
        }
        Ok(out)
    }

    /// Liefert die rohen `(ts, seq_u64)`-Paare beim Dekodieren für Manifest/WAL-Rekonstruktion.
    pub fn decode_raw(data: &[u8]) -> Result<Vec<(u64, u64)>> {
        if data.len() < 5 {
            return Err(ContextraError::Serialization(
                "TimeIndex payload truncated".into(),
            ));
        }
        if data.first().copied() != Some(1u8) {
            return Err(ContextraError::Serialization(
                "unsupported TimeIndex format version".into(),
            ));
        }
        let count_bytes: [u8; 4] = data
            .get(1..5)
            .and_then(|s| s.first_chunk().copied())
            .ok_or_else(|| ContextraError::Serialization("TimeIndex count missing".into()))?;
        let count = usize::try_from(u32::from_le_bytes(count_bytes))
            .map_err(|_| ContextraError::Serialization("TimeIndex count exceeds usize".into()))?;
        let expected = 5usize
            .checked_add(
                count.checked_mul(16).ok_or_else(|| {
                    ContextraError::Serialization("TimeIndex size overflow".into())
                })?,
            )
            .ok_or_else(|| ContextraError::Serialization("TimeIndex total size overflow".into()))?;
        if data.len() != expected {
            return Err(ContextraError::Serialization(
                format!(
                    "TimeIndex length mismatch: expected {expected}, got {}",
                    data.len()
                )
                .into(),
            ));
        }
        let mut out = Vec::with_capacity(count);
        for chunk in data.get(5..).unwrap_or(&[]).chunks_exact(16) {
            let ts = u64::from_le_bytes(
                chunk
                    .get(0..8)
                    .and_then(|s| s.first_chunk().copied())
                    .ok_or_else(|| ContextraError::Serialization("bad ts".into()))?,
            );
            let seq = u64::from_le_bytes(
                chunk
                    .get(8..16)
                    .and_then(|s| s.first_chunk().copied())
                    .ok_or_else(|| ContextraError::Serialization("bad seq".into()))?,
            );
            out.push((ts, seq));
        }
        Ok(out)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn time_index_partition_point_and_monotonic_clamping() {
        let mut ti = TimeIndex::new();
        let s1 = CommitSeq::from_wire(1);
        let s2 = CommitSeq::from_wire(2);
        let s3 = CommitSeq::from_wire(3);
        ti.record(1_000, s1).unwrap();
        // Rückspringende Uhr wird geklemmt auf 1_000.
        ti.record(900, s2).unwrap();
        ti.record(2_000, s3).unwrap();

        assert_eq!(ti.resolve_at_or_before(999), None);
        assert_eq!(ti.resolve_at_or_before(1_000), Some(s2));
        assert_eq!(ti.resolve_at_or_before(1_999), Some(s2));
        assert_eq!(ti.resolve_at_or_before(2_500), Some(s3));

        // Nicht-monotone Sequenz wird abgewiesen.
        assert!(ti.record(3_000, s2).is_err());

        let encoded = ti.encode().unwrap();
        let raw = TimeIndex::decode_raw(&encoded).unwrap();
        let decoded: Vec<(u64, CommitSeq)> = raw
            .into_iter()
            .map(|(ts, seq)| (ts, CommitSeq::from_wire(seq)))
            .collect();
        let ti2 = TimeIndex::from_decoded(decoded).unwrap();
        assert_eq!(ti, ti2);
    }
}
