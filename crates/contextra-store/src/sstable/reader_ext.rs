//! # Erweiterte SSTable-Leseoperationen (Ring 1)
//!
//! Stellt Scanner und Hilfsiteratoren fuer Snapshot-orientierte Abfragen bereit.

use super::cursor::SstableCursor;
use super::reader::SstableReader;
use bytes::Bytes;
use contextra_types::Result;
use std::ops::Bound;

/// So viele Einträge, dann kooperativ abgeben (kein Thread-Hop liefert mehr Fairness).
const ENTRIES_PER_BUDGET: usize = 128;

impl SstableReader {
    /// Scans the SSTable for keys starting with the given prefix.
    pub async fn scan_prefix(&self, prefix: &[u8]) -> Result<Vec<(Bytes, Bytes, u64, u64)>> {
        let mut cursor = SstableCursor::new(self, Bound::Included(prefix));
        let mut results = Vec::with_capacity(16);
        let mut visited = 0usize;
        while let Some(entry) = cursor.next_raw()? {
            if entry.0.starts_with(prefix) {
                results.push(entry);
            } else if entry.0.as_ref() > prefix {
                break; // Passed prefix lexicographically
            }
            visited += 1;
            if visited % ENTRIES_PER_BUDGET == 0 {
                tokio::task::consume_budget().await;
            }
        }
        Ok(results)
    }

    /// Kleinster Schlüssel hinter den Katalogzeilen; `None`, wenn die Tabelle nur Zeilen trägt.
    ///
    /// Fast jeder Flush schreibt Katalogzeilen (`B-585`). Mit [`Self::first_key`] gälte deshalb
    /// jede Tabelle als betroffen, sobald irgendein Mandant davor gelöscht wird.
    pub(crate) fn first_data_key(&self) -> Result<Option<&Bytes>> {
        if !crate::catalog_key::is_reserved(self.first_key()) {
            return Ok(Some(self.first_key()));
        }
        if let Some(cached) = self.first_data_key.get() {
            return Ok(cached.as_ref());
        }
        let mut cursor = SstableCursor::new(
            self,
            Bound::Included(crate::catalog_key::BEYOND_ROWS.as_slice()),
        );
        let first = cursor.next_raw()?.map(|(key, ..)| key);
        Ok(self.first_data_key.get_or_init(|| first).as_ref())
    }

    /// Ob ein Schlüssel mit `prefix` beginnt. Liest höchstens zwei Blöcke.
    pub(crate) fn holds_prefix(&self, prefix: &[u8]) -> Result<bool> {
        let mut cursor = SstableCursor::new(self, Bound::Included(prefix));
        Ok(cursor
            .next_raw()?
            .is_some_and(|(key, ..)| key.starts_with(prefix)))
    }

    /// Computes the earliest block index that could contain keys matching `start` (`WP-R1` / `DEC-35`).
    ///
    /// `self.index` stores `(block_last_key, block_offset)` per block (sorted non-decreasing).
    /// Any block with `block_last_key < s` (or `<= s` for `Excluded(s)`) cannot contain matching keys.
    pub(super) fn seek_start_block(&self, start: Bound<&[u8]>) -> usize {
        match start {
            Bound::Unbounded => 0,
            Bound::Included(s) => self
                .index
                .partition_point(|(last_k, _)| last_k.as_ref() < s),
            Bound::Excluded(s) => self
                .index
                .partition_point(|(last_k, _)| last_k.as_ref() <= s),
        }
    }

    /// Scans all entries within a key range using block-index seek and upper-bound pruning (`WP-R1`).
    pub async fn scan_range(
        &self,
        start: Bound<&[u8]>,
        end: Bound<&[u8]>,
    ) -> Result<Vec<(Bytes, Bytes, u64, u64)>> {
        let mut cursor = SstableCursor::new(self, start);
        let mut results = Vec::with_capacity(16);
        let mut visited = 0usize;
        while let Some(entry) = cursor.next_raw()? {
            let key = entry.0.as_ref();
            let after_start = match start {
                Bound::Included(s) => key >= s,
                Bound::Excluded(s) => key > s,
                Bound::Unbounded => true,
            };
            let before_end = match end {
                Bound::Included(e) => key <= e,
                Bound::Excluded(e) => key < e,
                Bound::Unbounded => true,
            };
            if !before_end {
                break;
            }
            if after_start {
                results.push(entry);
            }
            visited += 1;
            if visited % ENTRIES_PER_BUDGET == 0 {
                tokio::task::consume_budget().await;
            }
        }
        Ok(results)
    }
}
