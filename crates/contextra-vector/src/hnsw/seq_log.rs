//! Versionsprotokoll (Insert-/Delete-Historie) für MVCC-Sichtbarkeit im HNSW-Kern.
//!
//! Autarke Nachbildung der vom Index genutzten Teilmenge von `crate::hnsw::seq_log::SequenceLog`
//! (WP-1, INV-VEC-AUTARK-1). Semantik: Sichtbarkeit `insert_seq <= s < delete_seq`,
//! Pins mit Zeitstempel, Compaction unterhalb einer Mindest-Sequenz.

use std::sync::Arc;
use std::time::Duration;

use ahash::AHashMap;

use crate::types::{Clock, DocId, SystemClock};

/// Markierungsbit (oberstes Bit), das bei Vergleichen ausmaskiert wird.
pub(crate) const TOMBSTONE_BIT: u64 = 1 << 63;

/// Standard-Obergrenze für die Haltedauer eines Snapshot-Pins (5 Minuten).
const DEFAULT_MAX_PIN_DURATION: Duration = Duration::from_secs(300);

/// Ein Eintrag der Versionshistorie: Einfügung und optional Löschung eines Dokuments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SeqLogEntry {
    /// Dokument-Identifikator.
    pub doc_id: DocId,
    /// Sequenz der Einfügung.
    pub insert_seq: u64,
    /// Sequenz der Löschung, falls vorhanden.
    pub delete_seq: Option<u64>,
}

/// Änderung der Historie, geordnet nach Sequenz.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SeqLogChange {
    /// Einfügung eines Dokuments.
    Insert {
        /// Dokument-Identifikator.
        doc_id: DocId,
        /// Sequenz der Einfügung.
        seq: u64,
    },
    /// Löschung eines Dokuments.
    Delete {
        /// Dokument-Identifikator.
        doc_id: DocId,
        /// Sequenz der Löschung.
        seq: u64,
    },
}

impl SeqLogChange {
    /// Sequenznummer der Änderung.
    pub fn seq(&self) -> u64 {
        match self {
            Self::Insert { seq, .. } | Self::Delete { seq, .. } => *seq,
        }
    }

    /// Dokument-Identifikator der Änderung.
    pub fn doc_id(&self) -> DocId {
        match self {
            Self::Insert { doc_id, .. } | Self::Delete { doc_id, .. } => *doc_id,
        }
    }
}

/// Versionsprotokoll mit Snapshot-Pins und Compaction.
#[derive(Clone)]
pub struct SequenceLog {
    entries: Vec<SeqLogEntry>,
    pinned_snapshots: AHashMap<u64, Vec<u64>>,
    compacted_below: Option<u64>,
    deletions: AHashMap<DocId, u64>,
    max_pin_duration: Duration,
    clock: Arc<dyn Clock>,
}

impl std::fmt::Debug for SequenceLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SequenceLog")
            .field("entries", &self.entries.len())
            .field("pinned_snapshots", &self.pinned_snapshots.len())
            .field("compacted_below", &self.compacted_below)
            .field("max_pin_duration", &self.max_pin_duration)
            .finish()
    }
}

impl Default for SequenceLog {
    fn default() -> Self {
        Self::new()
    }
}

impl SequenceLog {
    /// Leeres Protokoll mit Systemuhr und 5 Minuten Pin-Obergrenze.
    pub fn new() -> Self {
        Self::with_clock(Arc::new(SystemClock::new()))
    }

    /// Leeres Protokoll mit benutzerdefinierter Uhr (z. B. deterministische Tests).
    pub fn with_clock(clock: Arc<dyn Clock>) -> Self {
        Self {
            entries: Vec::new(),
            pinned_snapshots: AHashMap::new(),
            compacted_below: None,
            deletions: AHashMap::new(),
            max_pin_duration: DEFAULT_MAX_PIN_DURATION,
            clock,
        }
    }

    /// Pinnt eine Snapshot-Sequenz mit dem aktuellen Zeitstempel der Uhr.
    pub fn pin_snapshot(&mut self, seq_no: u64) {
        let now_nanos = self.clock.monotonic_nanos();
        let seq_no = seq_no & !TOMBSTONE_BIT;
        self.pinned_snapshots
            .entry(seq_no)
            .or_default()
            .push(now_nanos);
    }

    /// Entfernt einen Pin derselben Sequenz (LIFO).
    pub fn unpin_snapshot(&mut self, seq_no: u64) {
        let seq_no = seq_no & !TOMBSTONE_BIT;
        if let std::collections::hash_map::Entry::Occupied(mut entry) =
            self.pinned_snapshots.entry(seq_no)
        {
            let timestamps = entry.get_mut();
            timestamps.pop();
            if timestamps.is_empty() {
                entry.remove();
            }
        }
    }

    /// Kleinste gepinnte Sequenz; überschreitet ein Pin die Obergrenze, wird dies geloggt.
    pub fn min_retention_seq(&self) -> Option<u64> {
        let now_nanos = self.clock.monotonic_nanos();
        let min_seq = self.pinned_snapshots.keys().copied().min()?;
        if let Some(timestamps) = self.pinned_snapshots.get(&min_seq) {
            let max_nanos = u64::try_from(self.max_pin_duration.as_nanos()).unwrap_or(u64::MAX);
            for &ts in timestamps {
                let elapsed = now_nanos.saturating_sub(ts);
                if elapsed > max_nanos {
                    tracing::warn!(
                        seq_no = min_seq,
                        max_pin_duration = ?self.max_pin_duration,
                        elapsed_nanos = elapsed,
                        "Snapshot pin active beyond max duration"
                    );
                    break;
                }
            }
        }
        Some(min_seq)
    }

    /// Löschsequenz eines Dokuments, falls gelöscht.
    pub fn deletion_seq(&self, doc_id: DocId) -> Option<u64> {
        self.deletions.get(&doc_id).copied()
    }

    /// Protokolliert eine Einfügung. Eine vorherige offene Version wird implizit beendet.
    pub fn record_insert(&mut self, doc_id: DocId, seq: u64) {
        let seq = seq & !TOMBSTONE_BIT;
        if let Some(entry) = self
            .entries
            .iter_mut()
            .rfind(|e| e.doc_id == doc_id && e.delete_seq.is_none())
        {
            entry.delete_seq = Some(seq);
        }
        self.deletions.remove(&doc_id);
        self.entries.push(SeqLogEntry {
            doc_id,
            insert_seq: seq,
            delete_seq: None,
        });
    }

    /// Protokolliert eine Löschung der zuletzt offenen Version eines Dokuments.
    pub fn record_delete(&mut self, doc_id: DocId, seq: u64) {
        let seq = seq & !TOMBSTONE_BIT;
        if let Some(entry) = self
            .entries
            .iter_mut()
            .rfind(|e| e.doc_id == doc_id && e.delete_seq.is_none())
        {
            entry.delete_seq = Some(seq);
            self.deletions.insert(doc_id, seq);
        }
    }

    /// Ist das Dokument zur Sequenz `seq_no` sichtbar?
    pub fn is_visible(&self, doc_id: DocId, seq_no: u64) -> bool {
        let seq_no = seq_no & !TOMBSTONE_BIT;
        let mut inserted = false;
        let mut deleted = false;
        for entry in &self.entries {
            let insert_seq = entry.insert_seq & !TOMBSTONE_BIT;
            if entry.doc_id == doc_id && insert_seq <= seq_no {
                inserted = true;
                if let Some(del) = entry.delete_seq {
                    deleted = (del & !TOMBSTONE_BIT) <= seq_no;
                } else {
                    deleted = false;
                }
            }
        }
        inserted && !deleted
    }

    /// Entfernt Einträge, deren Löschung unterhalb `min_active_seqno` liegt.
    pub fn compact(&mut self, min_active_seqno: u64) {
        let min_active_seqno = min_active_seqno & !TOMBSTONE_BIT;
        self.compacted_below = Some(
            self.compacted_below
                .map_or(min_active_seqno, |c| c.max(min_active_seqno)),
        );
        self.entries.retain(|entry| match entry.delete_seq {
            Some(del) => (del & !TOMBSTONE_BIT) >= min_active_seqno,
            None => true,
        });
        self.deletions
            .retain(|_, &mut del| (del & !TOMBSTONE_BIT) >= min_active_seqno);
    }

    /// Anzahl der Einträge.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Ist das Protokoll leer?
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Alle Änderungen mit Sequenz größer `snapshot_seq`, aufsteigend sortiert.
    pub fn changes_since(&self, snapshot_seq: u64) -> Vec<SeqLogChange> {
        let snapshot_seq = snapshot_seq & !TOMBSTONE_BIT;
        let mut changes = Vec::new();
        for entry in &self.entries {
            let insert_seq = entry.insert_seq & !TOMBSTONE_BIT;
            if insert_seq > snapshot_seq {
                changes.push(SeqLogChange::Insert {
                    doc_id: entry.doc_id,
                    seq: insert_seq,
                });
            }
            if let Some(del) = entry.delete_seq {
                let del = del & !TOMBSTONE_BIT;
                if del > snapshot_seq {
                    changes.push(SeqLogChange::Delete {
                        doc_id: entry.doc_id,
                        seq: del,
                    });
                }
            }
        }
        changes.sort_by_key(SeqLogChange::seq);
        changes
    }
}
