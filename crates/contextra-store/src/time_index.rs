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

    /// Wanduhrzeit des Commits `seq` in ms. Fehlt genau dieser Eintrag, gilt der letzte davor,
    /// also eine eher ältere Zeit; vor dem ersten Eintrag ist sie unbekannt.
    pub fn unix_ms_at(&self, seq: CommitSeq) -> Option<u64> {
        let pos = self.entries.partition_point(|&(_, s)| s <= seq);
        pos.checked_sub(1)
            .and_then(|idx| self.entries.get(idx))
            .map(|&(ts, _)| ts)
    }

    /// Liefert die Einträge als Slice für den nächsten Flush.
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
    }
}
