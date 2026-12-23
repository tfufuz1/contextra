//! # Katalog als KV-Zeilen in den SSTables (`B-534`, `B-500`, `DR1-12`)
//!
//! Ein Byte vorn trennt die Arten, alle Zahlen im Schlüssel stehen big-endian. Damit liegen
//! die Zeilen einer Collection beieinander, und [`CatalogKey`] ordnet genauso wie seine Bytes.
//!
//! | Präfix | Schlüssel danach | Wert |
//! | --- | --- | --- |
//! | `0x01` | `1 u16`, erste Sequenz `u64` | Block des Zeitindex |
//! | `0x02` | Mandant `u64`, Collection `u32` | [`CollectionRow`] |
//! | `0x03` | Mandant, Collection, Dokument-Hash `[32]` | [`SourceRow`] |
//! | `0x04` | Mandant, Collection, Dokument-Hash `[32]` | `DocumentManifest` |
//! | `0x05` | Mandant, Collection, Generation `u64`, Slot `u32`, Teil `u8` | Datensatz oder Vektor |
//! | `0x06` | Mandant, Collection, Generation, Slot | [`SlotVisibility`] |
//!
//! Kein Schlüssel enthält einen Dokumentschlüssel im Klartext: Schlüssel stehen auch in Index,
//! Bloom-Filter und Löschjournal. Im **Wert** der Quelle steht er, denn Auflisten und Verdichten
//! brauchen ihn. Eine gelöschte Quelle verliert deshalb die ganze Zeile, samt Grabstein; der
//! Hash allein wäre ohne Ruheschutz durch Raten umkehrbar.

use std::collections::BTreeSet;

use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DocKey, GenerationId,
    Result, TenantId,
};

use super::catalog_state::{ColMeta, DocState, SourceState};

const PREFIX_SYSTEM: u8 = 0x01;
const PREFIX_COLLECTION: u8 = 0x02;
const PREFIX_SOURCE: u8 = 0x03;
const PREFIX_MANIFEST: u8 = 0x04;
const PREFIX_SLOT: u8 = 0x05;
const PREFIX_VISIBILITY: u8 = 0x06;

const SYSTEM_TIME_INDEX: u16 = 1;
const PART_RECORD: u8 = 0x01;
const PART_VECTOR: u8 = 0x02;

const ROW_VERSION: u8 = 1;
const STATE_ACTIVE: u8 = 0;
const STATE_RETIRED: u8 = 1;
const TIME_ENTRY_LEN: usize = 16;
/// Einträge je Zeitindex-Block (16 KiB).
const TIME_BLOCK_ENTRIES: usize = 1024;

/// Zeile, wie sie in die SSTable geht.
pub(crate) type Row = (Vec<u8>, Vec<u8>);

fn malformed(what: &str) -> ContextraError {
    ContextraError::Serialization(format!("Katalogzeile: {what}").into())
}

/// `true` für Schlüssel des Stores. Rohe Schreibzugriffe darauf sind verboten.
pub(crate) fn is_reserved(key: &[u8]) -> bool {
    key.first()
        .is_some_and(|p| (PREFIX_SYSTEM..=PREFIX_VISIBILITY).contains(p))
}

/// Hash eines Dokumentschlüssels unter [`CatalogHashKey`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct DocHash([u8; 32]);

/// Schlüssel der Dokument-Hashes, je Store verschieden.
#[derive(Clone)]
pub(crate) struct CatalogHashKey([u8; 32]);

impl CatalogHashKey {
    /// Mit Ruheschutz: aus dem Store-DEK abgeleitet (`contextra/catalog-key-hash/v1`).
    pub(crate) fn from_derived(key: [u8; 32]) -> Self {
        Self(key)
    }

    /// Ohne Ruheschutz: aus der `store_id` des `MANIFEST`. Das trennt Stores voneinander,
    /// schützt aber nicht vor jemandem, der das Verzeichnis lesen kann.
    pub(crate) fn from_store_id(store_id: &[u8; 16]) -> Self {
        Self(blake3::derive_key(
            "contextra/catalog-key-hash-unencrypted/v1",
            store_id,
        ))
    }

    pub(crate) fn doc_hash(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: &DocKey,
    ) -> DocHash {
        let doc_key = doc_key.as_bytes();
        let mut hasher = blake3::Hasher::new_keyed(&self.0);
        hasher.update(b"CTX-DOCKEY-V1");
        hasher.update(&tenant.as_u64().to_be_bytes());
        hasher.update(&col.as_u32().to_be_bytes());
        hasher.update(&(doc_key.len() as u64).to_be_bytes());
        hasher.update(doc_key);
        DocHash(*hasher.finalize().as_bytes())
    }
}

/// Was unter einem Slot liegt.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SlotPart {
    Record,
    Vector,
}

/// Collection eines Mandanten.
pub(crate) type ColRef = (TenantId, CatalogColId);

/// Schlüssel einer Zeile. Die abgeleitete Ordnung ist die der kodierten Bytes, deshalb stehen
/// Varianten und Felder in Schlüsselreihenfolge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CatalogKey {
    TimeIndex(CommitSeq),
    Collection(ColRef),
    Source(ColRef, DocHash),
    Manifest(ColRef, DocHash),
    Slot(ColRef, GenerationId, ChunkSlot, SlotPart),
    Visibility(ColRef, GenerationId, ChunkSlot),
}

impl CatalogKey {
    pub(crate) fn encode(&self) -> Vec<u8> {
        fn scoped(prefix: u8, col: &ColRef) -> Vec<u8> {
            let mut out = Vec::with_capacity(45);
            out.push(prefix);
            out.extend_from_slice(&col.0.as_u64().to_be_bytes());
            out.extend_from_slice(&col.1.as_u32().to_be_bytes());
            out
        }
        match self {
            Self::TimeIndex(first) => {
                let mut out = vec![PREFIX_SYSTEM];
                out.extend_from_slice(&SYSTEM_TIME_INDEX.to_be_bytes());
                out.extend_from_slice(&first.as_u64().to_be_bytes());
                out
            }
            Self::Collection(col) => scoped(PREFIX_COLLECTION, col),
            Self::Source(col, hash) => {
                let mut out = scoped(PREFIX_SOURCE, col);
                out.extend_from_slice(&hash.0);
                out
            }
            Self::Manifest(col, hash) => {
                let mut out = scoped(PREFIX_MANIFEST, col);
                out.extend_from_slice(&hash.0);
                out
            }
            Self::Slot(col, gen, slot, part) => {
                let mut out = scoped(PREFIX_SLOT, col);
                out.extend_from_slice(&gen.as_u64().to_be_bytes());
                out.extend_from_slice(&slot.as_u32().to_be_bytes());
                out.push(match part {
                    SlotPart::Record => PART_RECORD,
                    SlotPart::Vector => PART_VECTOR,
                });
                out
            }
            Self::Visibility(col, gen, slot) => {
                let mut out = scoped(PREFIX_VISIBILITY, col);
                out.extend_from_slice(&gen.as_u64().to_be_bytes());
                out.extend_from_slice(&slot.as_u32().to_be_bytes());
                out
            }
        }
    }

    /// Liest einen Schlüssel mit reserviertem Präfix.
    ///
    /// # Errors
    /// `Serialization` bei unbekannter Art oder falscher Länge.
    pub(crate) fn decode(key: &[u8]) -> Result<Self> {
        let mut r = Reader(key);
        let prefix = r.u8()?;
        let decoded = if prefix == PREFIX_SYSTEM {
            if u16::from_be_bytes(r.array()?) != SYSTEM_TIME_INDEX {
                return Err(malformed("unbekannter Systemschlüssel"));
            }
            Self::TimeIndex(CommitSeq::from_wire(u64::from_be_bytes(r.array()?)))
        } else if (PREFIX_COLLECTION..=PREFIX_VISIBILITY).contains(&prefix) {
            let col = (
                TenantId(u64::from_be_bytes(r.array()?)),
                CatalogColId(u32::from_be_bytes(r.array()?)),
            );
            match prefix {
                PREFIX_COLLECTION => Self::Collection(col),
                PREFIX_SOURCE => Self::Source(col, DocHash(r.array()?)),
                PREFIX_MANIFEST => Self::Manifest(col, DocHash(r.array()?)),
                _ => {
                    let gen = GenerationId(u64::from_be_bytes(r.array()?));
                    let slot = ChunkSlot(u32::from_be_bytes(r.array()?));
                    if prefix == PREFIX_VISIBILITY {
                        Self::Visibility(col, gen, slot)
                    } else {
                        let part = match r.u8()? {
                            PART_RECORD => SlotPart::Record,
                            PART_VECTOR => SlotPart::Vector,
                            _ => return Err(malformed("unbekannter Slot-Teil")),
                        };
                        Self::Slot(col, gen, slot, part)
                    }
                }
            }
        } else {
            return Err(malformed("unbekanntes Präfix"));
        };
        r.finish()?;
        Ok(decoded)
    }
}

/// Stand einer Collection: Generation, nächster Slot, Fingerprint und `version_floor`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CollectionRow {
    pub(crate) name: CollectionName,
    pub(crate) meta: ColMeta,
}

impl CollectionRow {
    pub(crate) fn encode(&self, col: ColRef) -> Result<Row> {
        let name = self.name.as_str().as_bytes();
        let name_len =
            u8::try_from(name.len()).map_err(|_| malformed("Name der Collection zu lang"))?;
        let mut out = vec![ROW_VERSION];
        out.extend_from_slice(&self.meta.generation.as_u64().to_le_bytes());
        out.extend_from_slice(&self.meta.next_slot.to_le_bytes());
        out.extend_from_slice(&self.meta.version_floor.to_le_bytes());
        out.push(name_len);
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
        Ok((CatalogKey::Collection(col).encode(), out))
    }

    fn decode(value: &[u8]) -> Result<Self> {
        let mut r = Reader::versioned(value)?;
        let generation = GenerationId(r.u64()?);
        let next_slot = r.u32()?;
        let version_floor = r.u64()?;
        let name_len = usize::from(r.u8()?);
        let name = std::str::from_utf8(r.take(name_len)?)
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

/// Stand einer aktiven oder ausgeblendeten Quelle. Eine bereinigte hat keine Zeile, ihre
/// Version geht in `version_floor` auf (`D-222` Nr. 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceRow {
    pub(crate) doc_key: DocKey,
    pub(crate) doc: DocState,
}

impl SourceRow {
    pub(crate) fn encode(&self, hash_key: &CatalogHashKey, col: ColRef) -> Result<Row> {
        let state = match self.doc.state {
            SourceState::Active => STATE_ACTIVE,
            SourceState::Retired => STATE_RETIRED,
            SourceState::Purged => return Err(malformed("bereinigte Quelle hat keine Zeile")),
        };
        if self.doc.version == 0 {
            return Err(malformed("Quelle ohne Version"));
        }
        let doc_key = self.doc_key.as_bytes();
        let doc_key_len =
            u32::try_from(doc_key.len()).map_err(|_| malformed("Dokumentschlüssel zu lang"))?;
        let mut out = vec![ROW_VERSION, state];
        out.extend_from_slice(&self.doc.version.to_le_bytes());
        out.extend_from_slice(&self.doc.gen.as_u64().to_le_bytes());
        out.extend_from_slice(&doc_key_len.to_le_bytes());
        out.extend_from_slice(doc_key);
        for slot in &self.doc.slots {
            out.extend_from_slice(&slot.as_u32().to_le_bytes());
        }
        let hash = hash_key.doc_hash(col.0, col.1, &self.doc_key);
        Ok((CatalogKey::Source(col, hash).encode(), out))
    }

    fn decode(hash_key: &CatalogHashKey, col: ColRef, hash: DocHash, value: &[u8]) -> Result<Self> {
        let mut r = Reader::versioned(value)?;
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
        let doc_key_len =
            usize::try_from(r.u32()?).map_err(|_| malformed("Länge des Dokumentschlüssels"))?;
        let doc_key = DocKey::try_new(r.take(doc_key_len)?.to_vec())?;
        // Eine Zeile unter fremdem Schlüssel fände kein Löschauftrag.
        if hash_key.doc_hash(col.0, col.1, &doc_key) != hash {
            return Err(malformed("Dokumentschlüssel passt nicht zum Hash"));
        }
        // Die Zahl der Slots folgt aus der Restlänge, es gibt keine Anzahl zu fälschen.
        let mut slots = BTreeSet::new();
        while !r.0.is_empty() {
            let slot = ChunkSlot(r.u32()?);
            if slots.last().is_some_and(|last| *last >= slot) {
                return Err(malformed("Slots nicht aufsteigend"));
            }
            slots.insert(slot);
        }
        Ok(Self {
            doc_key,
            doc: DocState {
                state,
                version,
                gen,
                slots,
            },
        })
    }
}

/// Ab wann ein Slot sichtbar ist und ab wann nicht mehr.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SlotVisibility {
    pub(crate) inserted: CommitSeq,
    pub(crate) retired: Option<CommitSeq>,
}

impl SlotVisibility {
    pub(crate) fn encode(&self, col: ColRef, gen: GenerationId, slot: ChunkSlot) -> Result<Row> {
        // 0 heißt auf der Platte „nicht ausgeblendet“; kein Sentinel `u64::MAX` (`D-94`).
        if self.inserted == CommitSeq::ZERO || self.retired.is_some_and(|r| r < self.inserted) {
            return Err(malformed("unmögliche Sichtbarkeit"));
        }
        let mut out = Vec::with_capacity(16);
        out.extend_from_slice(&self.inserted.as_u64().to_le_bytes());
        out.extend_from_slice(&self.retired.map_or(0, CommitSeq::as_u64).to_le_bytes());
        Ok((CatalogKey::Visibility(col, gen, slot).encode(), out))
    }

    fn decode(value: &[u8]) -> Result<Self> {
        let mut r = Reader(value);
        let inserted = CommitSeq::from_wire(r.u64()?);
        let retired = match r.u64()? {
            0 => None,
            raw => Some(CommitSeq::from_wire(raw)),
        };
        r.finish()?;
        if inserted == CommitSeq::ZERO || retired.is_some_and(|r| r < inserted) {
            return Err(malformed("unmögliche Sichtbarkeit"));
        }
        Ok(Self { inserted, retired })
    }
}

/// Zeilen für die seit dem letzten Flush hinzugekommenen Einträge `(Zeit in ms, Sequenz)` des
/// Zeitindex. Frühere Blöcke bleiben, wie sie sind; der Flush kostet so nur den Zuwachs.
pub(crate) fn time_index_rows(added: &[(u64, CommitSeq)]) -> Vec<Row> {
    added
        .chunks(TIME_BLOCK_ENTRIES)
        .filter_map(|block| {
            let (_, first) = block.first()?;
            let mut out = Vec::with_capacity(1 + block.len() * TIME_ENTRY_LEN);
            out.push(ROW_VERSION);
            for (unix_ms, seq) in block {
                out.extend_from_slice(&unix_ms.to_le_bytes());
                out.extend_from_slice(&seq.as_u64().to_le_bytes());
            }
            Some((CatalogKey::TimeIndex(*first).encode(), out))
        })
        .collect()
}

fn decode_time_block(first: CommitSeq, value: &[u8]) -> Result<Vec<(u64, CommitSeq)>> {
    let mut r = Reader::versioned(value)?;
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
    Source(ColRef, SourceRow),
    Visibility(ColRef, GenerationId, ChunkSlot, SlotVisibility),
}

impl CatalogRow {
    /// Liest eine Zeile; `None` für Nutzdaten (`0x04`, `0x05`), die nicht zum Katalog gehören.
    ///
    /// # Errors
    /// `Serialization`, wenn Schlüssel oder Wert nicht genau dem Aufbau folgen.
    pub(crate) fn decode(
        hash_key: &CatalogHashKey,
        key: &[u8],
        value: &[u8],
    ) -> Result<Option<Self>> {
        Ok(Some(match CatalogKey::decode(key)? {
            CatalogKey::TimeIndex(first) => Self::TimeIndex(decode_time_block(first, value)?),
            CatalogKey::Collection(col) => Self::Collection(col, CollectionRow::decode(value)?),
            CatalogKey::Source(col, hash) => {
                Self::Source(col, SourceRow::decode(hash_key, col, hash, value)?)
            }
            CatalogKey::Visibility(col, gen, slot) => {
                Self::Visibility(col, gen, slot, SlotVisibility::decode(value)?)
            }
            CatalogKey::Manifest(..) | CatalogKey::Slot(..) => return Ok(None),
        }))
    }
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn versioned(value: &'a [u8]) -> Result<Self> {
        let mut r = Self(value);
        if r.u8()? == ROW_VERSION {
            Ok(r)
        } else {
            Err(malformed("unbekannte Version"))
        }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (head, tail) = self
            .0
            .split_at_checked(n)
            .ok_or_else(|| malformed("zu kurz"))?;
        self.0 = tail;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N]> {
        let (head, tail) = self
            .0
            .split_first_chunk::<N>()
            .ok_or_else(|| malformed("zu kurz"))?;
        self.0 = tail;
        Ok(*head)
    }

    fn u8(&mut self) -> Result<u8> {
        self.array::<1>().map(|[b]| b)
    }

    fn u32(&mut self) -> Result<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Result<u64> {
        self.array().map(u64::from_le_bytes)
    }

    fn finish(&self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(malformed("überzählige Bytes"))
        }
    }
}

#[cfg(test)]
mod tests;
