//! # Katalog als KV-Zeilen in den SSTables (`B-585`, `DR1-12`)
//!
//! Die Schlüssel beschreibt [`crate::catalog_key`], hier stehen die Werte und der Lader.
//!
//! Eine Zeile trägt als Sequenz die ihrer letzten Änderung, nicht die des Flushs. Nur so erfasst
//! ein Löschauftrag bis Sequenz `n` jeden Stand, der bis `n` entstand, auch wenn er später auf
//! die Platte kam. Gleiche Schlüssel mit gleicher Sequenz haben deshalb immer gleichen Inhalt.
//!
//! Quellen nennen den Dokumentschlüssel und gehören wie Vektoren zum Löschauftrag ihres
//! Dokuments ([`crate::catalog_key::source_owner`]). Eine bereinigte Quelle bekommt keinen Grabstein: Er trüge den
//! Schlüssel weiter, und die Bereinigung entfernt die Zeile selbst.

use std::collections::BTreeMap;
use std::ops::Bound;
use std::sync::Arc;

use bytes::Bytes;
use contextra_types::{
    ChunkSlot, CollectionName, CommitSeq, DocKey, GenerationId, Result, TOMBSTONE_BIT,
};

use super::catalog_state::{ColMeta, DocState, SourceState};
use crate::catalog_key::{
    is_reserved, malformed, CatalogKey, ColRef, Reader, BEYOND_ROWS, PREFIX_SYSTEM,
};
use crate::sstable::{SstableCursor, SstableReader};

const ROW_VERSION: u8 = 1;
const STATE_ACTIVE: u8 = 0;
const STATE_RETIRED: u8 = 1;
const TIME_ENTRY_LEN: usize = 16;
/// Einträge je Zeitindex-Block (16 KiB).
const TIME_BLOCK_ENTRIES: usize = 1024;

/// Eine geänderte Zeile auf dem Weg in die MemTable; `value == None` ist ein Grabstein.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ChangedRow {
    pub(crate) key: Vec<u8>,
    pub(crate) value: Option<Vec<u8>>,
    pub(crate) seq: CommitSeq,
}

/// Stand einer Collection: Name, Generation, nächster Slot, Fingerprint und `version_floor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CollectionRow {
    pub(crate) name: CollectionName,
    pub(crate) meta: ColMeta,
}

impl CollectionRow {
    pub(crate) fn encode(&self) -> Result<Vec<u8>> {
        let name = self.name.as_str().as_bytes();
        let name_len =
            u32::try_from(name.len()).map_err(|_| malformed("Name der Collection zu lang"))?;
        let mut out = vec![ROW_VERSION];
        out.extend_from_slice(&self.meta.generation.as_u64().to_le_bytes());
        out.extend_from_slice(&self.meta.next_slot.to_le_bytes());
        out.extend_from_slice(&self.meta.version_floor.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(name);
        // Dimension 0 heißt ungebunden; eine gebundene ist nie 0.
        match &self.meta.fingerprint {
            Some((0, _)) => return Err(malformed("Fingerprint ohne Dimension")),
            Some((dim, fingerprint)) => {
                out.extend_from_slice(&dim.to_le_bytes());
                out.extend_from_slice(fingerprint);
            }
            None => out.extend_from_slice(&0u32.to_le_bytes()),
        }
        Ok(out)
    }

    fn decode(value: &[u8]) -> Result<Self> {
        let mut r = versioned(value)?;
        let generation = GenerationId(r.u64()?);
        let next_slot = r.u32()?;
        let version_floor = r.u64()?;
        let name_len = r.u32()?;
        let name = usize::try_from(name_len).map_err(|_| malformed("Länge des Namens"))?;
        let name = std::str::from_utf8(r.take(name)?)
            .map_err(|_| malformed("Name der Collection ist kein UTF-8"))?;
        let name = CollectionName::try_new(name)?;
        let dim = r.u32()?;
        let fingerprint = if dim == 0 {
            r.finish()?;
            None
        } else {
            Some((dim, r.0.to_vec()))
        };
        Ok(Self {
            name,
            meta: ColMeta {
                generation,
                next_slot,
                fingerprint,
                version_floor,
            },
        })
    }
}

/// Wert der Quellenzeile. Eine bereinigte Quelle hat keine Zeile, ihre Version steckt in
/// `version_floor` (`D-222` Nr. 2).
pub(crate) fn encode_source(doc: &DocState) -> Result<Vec<u8>> {
    let state = match doc.state {
        SourceState::Active => STATE_ACTIVE,
        SourceState::Retired => STATE_RETIRED,
        SourceState::Purged => return Err(malformed("bereinigte Quelle hat keine Zeile")),
    };
    if doc.version == 0 {
        return Err(malformed("Quelle ohne Version"));
    }
    let mut out = vec![ROW_VERSION, state];
    out.extend_from_slice(&doc.version.to_le_bytes());
    out.extend_from_slice(&doc.gen.as_u64().to_le_bytes());
    for slot in &doc.slots {
        out.extend_from_slice(&slot.as_u32().to_le_bytes());
    }
    Ok(out)
}

fn versioned(value: &[u8]) -> Result<Reader<'_>> {
    let mut r = Reader(value);
    if r.u8()? == ROW_VERSION {
        Ok(r)
    } else {
        Err(malformed("unbekannte Version"))
    }
}

fn decode_source(value: &[u8]) -> Result<DocState> {
    let mut r = versioned(value)?;
    let state = match r.u8()? {
        STATE_ACTIVE => SourceState::Active,
        STATE_RETIRED => SourceState::Retired,
        _ => return Err(malformed("unbekannter Quellenzustand")),
    };
    let version = r.u64()?;
    if version == 0 {
        return Err(malformed("Quelle ohne Version"));
    }
    let gen = GenerationId(r.u64()?);
    // Die Zahl der Slots folgt aus der Restlänge, es gibt keine Anzahl zu fälschen.
    let mut slots = std::collections::BTreeSet::new();
    while !r.0.is_empty() {
        let slot = ChunkSlot(r.u32()?);
        if slots.last().is_some_and(|last| *last >= slot) {
            return Err(malformed("Slots nicht aufsteigend"));
        }
        slots.insert(slot);
    }
    Ok(DocState {
        state,
        version,
        gen,
        slots,
    })
}

/// Zeilen für neue Einträge `(Zeit in ms, Sequenz)` des Zeitindex. Frühere Blöcke bleiben, wie
/// sie sind; der Flush kostet so nur den Zuwachs.
pub(crate) fn time_index_rows(added: &[(u64, CommitSeq)]) -> Vec<ChangedRow> {
    added
        .chunks(TIME_BLOCK_ENTRIES)
        .filter_map(|block| {
            let ((_, first), (_, last)) = (block.first()?, block.last()?);
            let mut out = Vec::with_capacity(1 + block.len() * TIME_ENTRY_LEN);
            out.push(ROW_VERSION);
            for (unix_ms, seq) in block {
                out.extend_from_slice(&unix_ms.to_le_bytes());
                out.extend_from_slice(&seq.as_u64().to_le_bytes());
            }
            Some(ChangedRow {
                key: CatalogKey::TimeIndex(*first).encode(),
                value: Some(out),
                seq: *last,
            })
        })
        .collect()
}

fn decode_time_block(first: CommitSeq, value: &[u8]) -> Result<Vec<(u64, CommitSeq)>> {
    let mut r = versioned(value)?;
    let mut entries: Vec<(u64, CommitSeq)> = Vec::with_capacity(r.0.len() / TIME_ENTRY_LEN);
    while !r.0.is_empty() {
        let entry = (r.u64()?, CommitSeq::from_wire(r.u64()?));
        let in_order = match entries.last() {
            Some((unix_ms, seq)) => *unix_ms <= entry.0 && *seq < entry.1,
            None => entry.1 == first,
        };
        if !in_order {
            return Err(malformed("Zeitindex nicht aufsteigend"));
        }
        entries.push(entry);
    }
    if entries.is_empty() {
        return Err(malformed("leerer Zeitindex-Block"));
    }
    Ok(entries)
}

/// Eine gelesene Katalogzeile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CatalogRow {
    TimeIndex(Vec<(u64, CommitSeq)>),
    Collection(ColRef, CollectionRow),
    Source(ColRef, DocKey, DocState),
    /// Zurückgezogener Slot mit der Sequenz seines Retire-Commits.
    Retired(ColRef, GenerationId, ChunkSlot, CommitSeq),
}

impl CatalogRow {
    /// # Errors
    /// `Serialization`, wenn Schlüssel oder Wert nicht genau dem Aufbau folgen.
    pub(crate) fn decode(key: &[u8], value: &[u8]) -> Result<Self> {
        Ok(match CatalogKey::decode(key)? {
            CatalogKey::TimeIndex(first) => Self::TimeIndex(decode_time_block(first, value)?),
            CatalogKey::Collection(col) => Self::Collection(col, CollectionRow::decode(value)?),
            CatalogKey::Source(col, doc_key) => Self::Source(col, doc_key, decode_source(value)?),
            CatalogKey::Retired(col, gen, slot) => {
                let mut r = Reader(value);
                let seq = CommitSeq::from_wire(r.u64()?);
                r.finish()?;
                Self::Retired(col, gen, slot, seq)
            }
        })
    }
}

/// Liest die jüngste Fassung jeder Katalogzeile aus `ssts`, in Schlüsselreihenfolge und ohne
/// Grabsteine. `dropped` nennt Fassungen, die ein laufender Löschauftrag schon verwirft.
pub(crate) fn for_each_row(
    ssts: &[Arc<SstableReader>],
    dropped: impl Fn(&[u8], u64) -> bool,
    mut visit: impl FnMut(CatalogRow) -> Result<()>,
) -> Result<()> {
    // Fehlerbewusster k-Wege-Merge: je Tabelle liegt der nächste Eintrag vorn.
    let mut heads = BTreeMap::new();
    let mut cursors = Vec::with_capacity(ssts.len());
    let advance = |cursors: &mut Vec<SstableCursor<Arc<SstableReader>>>,
                   heads: &mut BTreeMap<_, _>,
                   at: usize|
     -> Result<()> {
        let Some(cursor) = cursors.get_mut(at) else {
            return Ok(());
        };
        while let Some((key, value, seq, _)) = cursor.next_raw()? {
            if !is_reserved(&key) {
                break;
            }
            if dropped(&key, seq & !TOMBSTONE_BIT) {
                continue;
            }
            // Absteigende Sequenz je Schlüssel, damit die jüngste Fassung zuerst kommt.
            heads.insert(
                (key, std::cmp::Reverse(seq & !TOMBSTONE_BIT), at),
                (value, seq & TOMBSTONE_BIT != 0),
            );
            break;
        }
        Ok(())
    };
    let holds_rows = |sst: &&Arc<SstableReader>| sst.first_key().as_ref() < BEYOND_ROWS.as_slice();
    for (at, sst) in ssts.iter().filter(holds_rows).enumerate() {
        cursors.push(SstableCursor::new(
            Arc::clone(sst),
            Bound::Included([PREFIX_SYSTEM].as_slice()),
        ));
        advance(&mut cursors, &mut heads, at)?;
    }
    let mut last: Option<Bytes> = None;
    while let Some(((key, _, at), (value, tombstone))) = heads.pop_first() {
        advance(&mut cursors, &mut heads, at)?;
        if last.as_ref() == Some(&key) {
            continue;
        }
        if !tombstone {
            visit(CatalogRow::decode(&key, &value)?)?;
        }
        last = Some(key);
    }
    Ok(())
}

#[cfg(test)]
mod tests;
