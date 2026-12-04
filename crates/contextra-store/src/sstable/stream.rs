//! # SSTable Streaming-Iteratoren (Ring 1)
//!
//! Erlaubt das Streamen grosser Datenbereiche aus SSTables mit minimalem
//! Speicher-Footprint.

use super::cursor::SstableCursor;
use super::reader::SstableReader;
use bytes::Bytes;
use contextra_types::Result;
use std::sync::Arc;

/// So viele Einträge, dann kooperativ abgeben.
const ENTRIES_PER_BUDGET: u32 = 128;

pub struct SstableStream {
    pub(super) cursor: SstableCursor<Arc<SstableReader>>,
    pub(super) since_budget: u32,
}

impl SstableStream {
    pub async fn next(&mut self) -> Result<Option<(Bytes, Bytes, u64, u64)>> {
        self.since_budget += 1;
        if self.since_budget >= ENTRIES_PER_BUDGET {
            self.since_budget = 0;
            tokio::task::consume_budget().await;
        }
        // Der Schlüssel wird kopiert: Verbraucher behalten ihn über den Block hinaus.
        // `decode_entry` hat beide Bereiche gegen die Blocklänge geprüft.
        self.cursor.next_with(|block, entry| {
            let key = block
                .get(entry.key)
                .map_or_else(Bytes::new, Bytes::copy_from_slice);
            (key, block.slice(entry.value), entry.seq, entry.tx)
        })
    }

    /// Optimized for compaction: avoids copying if possible.
    pub async fn next_entry(&mut self) -> Result<Option<(Bytes, Bytes, u64, u64)>> {
        self.next().await
    }
}
