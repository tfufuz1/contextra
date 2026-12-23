//! # Fauler k-Way-Merge für LSM-Scans (Ring 1, `WP-R2`)
//!
//! Merged SSTable-Cursor und MemTables in Schlüsselreihenfolge, ohne den Bereich vorab
//! zu materialisieren: Ein Scan mit `limit` liest nur, was er liefert.
//!
//! ## Sichtbarkeit
//! Je Schlüssel gewinnt die höchste Version mit `seq <= snapshot_seq` und
//! `tx <= last_tx` (oder interne Tx). `snapshot_seq` ist höchstens
//! `last_applied_seq` zu Scanbeginn (P3): Die MemTable wird in Teilstücken gelesen,
//! später angewendete Commits bleiben dadurch unsichtbar. Bei gleicher Seq gewinnt
//! die ältere Quelle (SSTables, dann immutable, dann aktive MemTable).

use crate::memtable::{MemTable, MemTableVersion};
use crate::sstable::{SstableCursor, SstableReader};
use bytes::Bytes;
use contextra_types::{Result, TxId, TOMBSTONE_BIT};
use std::collections::VecDeque;
use std::ops::Bound;
use std::sync::Arc;

/// Größter MemTable-Teilabschnitt je Sperrnahme.
pub(super) const MEMTABLE_BATCH: usize = 256;

/// Schlüsselbereich eines Scans.
#[derive(Clone, Copy)]
pub(super) struct KeyRange<'a> {
    pub(super) start: Bound<&'a [u8]>,
    pub(super) end: Bound<&'a [u8]>,
}

impl KeyRange<'_> {
    fn after_start(&self, key: &[u8]) -> bool {
        match self.start {
            Bound::Included(s) => key >= s,
            Bound::Excluded(s) => key > s,
            Bound::Unbounded => true,
        }
    }

    fn before_end(&self, key: &[u8]) -> bool {
        match self.end {
            Bound::Included(e) => key <= e,
            Bound::Excluded(e) => key < e,
            Bound::Unbounded => true,
        }
    }
}

/// Besitzende Bereichsgrenzen (für Scans, die den Aufrufer überleben, `B-549`).
#[derive(Clone)]
pub(super) struct OwnedKeyRange {
    pub(super) start: Bound<Bytes>,
    pub(super) end: Bound<Bytes>,
}

impl OwnedKeyRange {
    pub(super) fn from_borrowed(range: KeyRange<'_>) -> Self {
        fn own(b: Bound<&[u8]>) -> Bound<Bytes> {
            match b {
                Bound::Included(k) => Bound::Included(Bytes::copy_from_slice(k)),
                Bound::Excluded(k) => Bound::Excluded(Bytes::copy_from_slice(k)),
                Bound::Unbounded => Bound::Unbounded,
            }
        }
        Self {
            start: own(range.start),
            end: own(range.end),
        }
    }

    pub(super) fn borrow(&self) -> KeyRange<'_> {
        fn lend(b: &Bound<Bytes>) -> Bound<&[u8]> {
            match b {
                Bound::Included(k) => Bound::Included(k.as_ref()),
                Bound::Excluded(k) => Bound::Excluded(k.as_ref()),
                Bound::Unbounded => Bound::Unbounded,
            }
        }
        KeyRange {
            start: lend(&self.start),
            end: lend(&self.end),
        }
    }
}

/// Sichtbarkeitshorizont eines Scans.
#[derive(Clone, Copy)]
pub(super) struct Visibility {
    pub(super) snapshot_seq: u64,
    pub(super) last_tx: u64,
}

impl Visibility {
    fn sees(&self, seq: u64, tx: u64) -> bool {
        (seq & !TOMBSTONE_BIT) <= self.snapshot_seq
            && (tx <= self.last_tx || tx >= TxId::INTERNAL_BASE)
    }
}

/// Sichtbarste Version eines Schlüssels; `seq` trägt ggf. [`TOMBSTONE_BIT`].
pub(super) struct Version {
    pub(super) key: Bytes,
    pub(super) value: Bytes,
    pub(super) seq: u64,
}

fn newer(candidate: u64, current: u64) -> bool {
    (candidate & !TOMBSTONE_BIT) > (current & !TOMBSTONE_BIT)
}

enum Source {
    Sst {
        cursor: SstableCursor<Arc<SstableReader>>,
        /// Bereits gelesener erster Eintrag des Folgeschlüssels.
        peeked: Option<(Bytes, Bytes, u64, u64)>,
    },
    Mem {
        table: Arc<MemTable>,
        batch: VecDeque<(Bytes, Vec<MemTableVersion>)>,
        cursor: Option<Bytes>,
        batch_size: usize,
        exhausted: bool,
    },
}

impl Source {
    /// Nächster Schlüssel dieser Quelle mit mindestens einer sichtbaren Version.
    fn next_visible(&mut self, range: KeyRange<'_>, vis: Visibility) -> Result<Option<Version>> {
        match self {
            Self::Sst { cursor, peeked } => loop {
                let first = match peeked.take() {
                    Some(entry) => Some(entry),
                    None => cursor.next_raw()?,
                };
                let Some((key, value, seq, tx)) = first else {
                    return Ok(None);
                };
                if !range.after_start(&key) {
                    continue;
                }
                if !range.before_end(&key) {
                    return Ok(None);
                }
                let mut best = vis.sees(seq, tx).then_some((value, seq));
                while let Some((k, v, s, t)) = cursor.next_raw()? {
                    if k != key {
                        *peeked = Some((k, v, s, t));
                        break;
                    }
                    if vis.sees(s, t) && best.as_ref().is_none_or(|(_, b)| newer(s, *b)) {
                        best = Some((v, s));
                    }
                }
                if let Some((value, seq)) = best {
                    return Ok(Some(Version { key, value, seq }));
                }
            },
            Self::Mem {
                table,
                batch,
                cursor,
                batch_size,
                exhausted,
            } => loop {
                if batch.is_empty() {
                    if *exhausted {
                        return Ok(None);
                    }
                    let next = table.next_batch((range.start, range.end), cursor, *batch_size);
                    *exhausted = next.len() < *batch_size;
                    batch.extend(next);
                    continue;
                }
                let Some((key, versions)) = batch.pop_front() else {
                    continue;
                };
                let mut best: Option<(Bytes, u64)> = None;
                for (seq, value, tx) in versions {
                    if vis.sees(seq, tx) && best.as_ref().is_none_or(|(_, b)| newer(seq, *b)) {
                        best = Some((value, seq));
                    }
                }
                if let Some((value, seq)) = best {
                    return Ok(Some(Version { key, value, seq }));
                }
            },
        }
    }
}

/// Merge über alle Quellen eines Snapshots. Synchron; Aufrufer geben selbst ab.
pub(super) struct MergeScan {
    range: OwnedKeyRange,
    vis: Visibility,
    /// Quellen in Alterreihenfolge samt vorausgelesenem Kopf.
    sources: Vec<(Source, Option<Version>)>,
}

impl MergeScan {
    /// `range` muss gültige Grenzen haben ([`crate::memtable::is_valid_range_bounds`]).
    pub(super) fn new(
        range: KeyRange<'_>,
        vis: Visibility,
        sstables: impl IntoIterator<Item = Arc<SstableReader>>,
        memtables: impl IntoIterator<Item = Arc<MemTable>>,
        limit_hint: Option<usize>,
    ) -> Result<Self> {
        let batch_size = limit_hint.map_or(MEMTABLE_BATCH, |l| l.clamp(8, MEMTABLE_BATCH));
        let ssts = sstables.into_iter().map(|reader| Source::Sst {
            cursor: SstableCursor::new(reader, range.start),
            peeked: None,
        });
        let mems = memtables.into_iter().map(|table| Source::Mem {
            table,
            batch: VecDeque::new(),
            cursor: None,
            batch_size,
            exhausted: false,
        });
        let mut sources = Vec::new();
        for mut source in ssts.chain(mems) {
            if let Some(head) = source.next_visible(range, vis)? {
                sources.push((source, Some(head)));
            }
        }
        Ok(Self {
            range: OwnedKeyRange::from_borrowed(range),
            vis,
            sources,
        })
    }

    /// Nächster Schlüssel mit seiner sichtbarsten Version (auch Tombstones). Katalogzeilen
    /// gehören dem Store und kommen nie in einem Scan vor.
    pub(super) fn next_version(&mut self) -> Result<Option<Version>> {
        loop {
            match self.next_raw_version()? {
                Some(version) if crate::catalog_key::is_reserved(&version.key) => {}
                other => return Ok(other),
            }
        }
    }

    fn next_raw_version(&mut self) -> Result<Option<Version>> {
        let Some(key) = self
            .sources
            .iter()
            .filter_map(|(_, head)| head.as_ref().map(|v| &v.key))
            .min()
            .cloned()
        else {
            return Ok(None);
        };
        let mut winner: Option<Version> = None;
        for (source, head) in &mut self.sources {
            if head.as_ref().is_some_and(|v| v.key == key) {
                let next = source.next_visible(self.range.borrow(), self.vis)?;
                if let Some(version) = std::mem::replace(head, next) {
                    if winner.as_ref().is_none_or(|w| newer(version.seq, w.seq)) {
                        winner = Some(version);
                    }
                }
            }
        }
        Ok(winner)
    }
}
