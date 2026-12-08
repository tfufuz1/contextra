//! # SSTable-Cursor (Ring 1)
//!
//! Der eine Decoder für Blockeinträge und der synchrone Cursor darüber. Bereichs-,
//! Präfix-Scan, Compaction-Stream und der k-Way-Merge des LSM-Scans nutzen ihn.
//! Schlüssel und Werte sind Ausschnitte des Blocks (keine Kopie, keine Allokation).

use super::block_search::{binary_search_index_in_block, get_entry_at_index};
use super::reader::{parse_block_trailer, SstableReader};
use bytes::Bytes;
use contextra_types::{ContextraError, Result};
use std::ops::{Bound, Deref, Range};

/// Lage eines Eintrags im Block.
pub(super) struct EntryRef {
    pub(super) key: Range<usize>,
    pub(super) seq: u64,
    pub(super) tx: u64,
    pub(super) value: Range<usize>,
}

fn malformed(what: &str) -> ContextraError {
    ContextraError::Storage(format!("malformed block: {what}").into())
}

/// Dekodiert Eintrag `idx`: `klen:u16 | key | seq:u64 | tx:u64 | vlen:u32 | value`.
#[inline]
pub(super) fn decode_entry(
    block: &[u8],
    offsets_start: usize,
    idx: usize,
    is_v3: bool,
) -> Result<EntryRef> {
    let (entry_off, k_len) = get_entry_at_index(block, offsets_start, idx, is_v3)?;
    let key_start = entry_off.saturating_add(2);
    let key_end = key_start.saturating_add(k_len);
    // seq, tx und vlen hängen fest hinter dem Schlüssel.
    let Some((fixed, _)) = block
        .get(key_end..)
        .and_then(|rest| rest.split_first_chunk::<20>())
    else {
        return Err(malformed("entry header"));
    };
    let (seq, rest) = fixed
        .split_first_chunk::<8>()
        .ok_or_else(|| malformed("seq_no"))?;
    let (tx, v_len) = rest
        .split_first_chunk::<8>()
        .ok_or_else(|| malformed("tx_id"))?;
    let v_len = u32::from_le_bytes(v_len.try_into().map_err(|_| malformed("v_len"))?);
    let v_len = usize::try_from(v_len).map_err(|_| malformed("v_len exceeds usize"))?;
    let value_start = key_end.saturating_add(20);
    let value_end = value_start.saturating_add(v_len);
    if value_end > offsets_start {
        return Err(malformed("value length out of bounds"));
    }
    Ok(EntryRef {
        key: key_start..key_end,
        seq: u64::from_le_bytes(*seq),
        tx: u64::from_le_bytes(*tx),
        value: value_start..value_end,
    })
}

/// Geladener Block samt Leseposition.
struct LoadedBlock {
    data: Bytes,
    offsets_start: usize,
    num_offsets: usize,
    next_entry: usize,
}

/// Vorwärts-Cursor über alle Einträge (Schlüssel aufsteigend, Versionen absteigend).
pub(crate) struct SstableCursor<R> {
    reader: R,
    next_block: usize,
    block: Option<LoadedBlock>,
    /// Nur für den ersten geladenen Block: Sprung zum ersten passenden Eintrag.
    seek: Option<Bytes>,
}

impl<R: Deref<Target = SstableReader>> SstableCursor<R> {
    /// Cursor ab dem ersten Block, der `start` enthalten kann. Bei `Excluded` liefert er
    /// den Grenzschlüssel noch mit; der Aufrufer filtert.
    pub(crate) fn new(reader: R, start: Bound<&[u8]>) -> Self {
        let next_block = reader.seek_start_block(start);
        let seek = match start {
            Bound::Included(s) | Bound::Excluded(s) => Some(Bytes::copy_from_slice(s)),
            Bound::Unbounded => None,
        };
        Self {
            reader,
            next_block,
            block: None,
            seek,
        }
    }

    /// Nächster Eintrag als `(key, value, seq, tx)`; synchron (versiegelte Datei).
    #[inline]
    pub(crate) fn next_raw(&mut self) -> Result<Option<(Bytes, Bytes, u64, u64)>> {
        self.next_with(|block, entry| {
            (
                block.slice(entry.key),
                block.slice(entry.value),
                entry.seq,
                entry.tx,
            )
        })
    }

    /// Wie [`Self::next_raw`], der Aufrufer bestimmt, was er dem Block entnimmt
    /// (jeder `slice` kostet zwei atomare Operationen).
    #[inline]
    pub(super) fn next_with<T>(
        &mut self,
        take: impl FnOnce(&Bytes, EntryRef) -> T,
    ) -> Result<Option<T>> {
        loop {
            if let Some(block) = &mut self.block {
                if block.next_entry < block.num_offsets {
                    let entry = decode_entry(
                        &block.data,
                        block.offsets_start,
                        block.next_entry,
                        self.reader.format_version >= 3,
                    )?;
                    block.next_entry += 1;
                    return Ok(Some(take(&block.data, entry)));
                }
            }
            if !self.load_next_block()? {
                return Ok(None);
            }
        }
    }

    fn load_next_block(&mut self) -> Result<bool> {
        self.block = None;
        let Some(&(_, offset)) = self.reader.index.get(self.next_block) else {
            return Ok(false);
        };
        let next_offset = self
            .reader
            .index
            .get(self.next_block + 1)
            .map_or(self.reader.index_offset, |(_, o)| *o);
        let data = self.reader.get_block_sync(offset, next_offset)?;
        self.next_block += 1;
        let (num_offsets, offsets_start, _) =
            parse_block_trailer(&data, self.reader.format_version)?;
        let next_entry = match self.seek.take() {
            Some(key) => match binary_search_index_in_block(
                &data,
                offsets_start,
                num_offsets,
                &key,
                self.reader.format_version >= 3,
            )? {
                Ok(i) | Err(i) => i,
            },
            None => 0,
        };
        self.block = Some(LoadedBlock {
            data,
            offsets_start,
            num_offsets,
            next_entry,
        });
        Ok(true)
    }
}
