//! Versionierte Little-Endian-Kodierer für Graph-Datensätze (graph `G3`, `D-33`, `D-134`).
//!
//! Ersetzt `bincode` (`RUSTSEC-2025-0141`). Layout siehe `PLAN.md` §6:
//!
//! - `CGE3` (Entität): Magic 4 B · Version 1 B · `EntityId` u64 LE · Name, Typ je u32-Länge + UTF-8.
//! - `CGP3` (Kantenpayload): Magic · Version · Gewicht f32 LE · `Option<DocId>` · Business-Fenster
//!   von/bis als `Option<i64>`. Jede Option trägt ein Tag-Byte (0 = keine, 1 = vorhanden).
//!   `DocId` ist immer 16 Byte (u128 LE), damit das Format nicht vom Feature `docid-128` abhängt.
//!
//! Attribute einer Entität und die `TxId`-Fenster einer Kante werden nicht kodiert: Sie entfallen
//! mit `G5` (PLAN §5.3). Altformate und unbekannte Versionen ergeben [`CodecError::Incompatible`],
//! defekte Datensätze [`CodecError::Corrupt`]; nichts wird still übersprungen.

use contextra_types::{ContextraError, DocId, Entity, EntityId, SegmentCorruptDetail};

use crate::csr::PersistedEdgePayload;

/// Magic eines Entitäts-Datensatzes.
pub const ENTITY_MAGIC: [u8; 4] = *b"CGE3";
/// Magic eines Kantenpayloads.
pub const EDGE_MAGIC: [u8; 4] = *b"CGP3";
/// Einzige unterstützte Formatversion.
pub const CODEC_VERSION: u8 = 1;

/// Fehler beim Dekodieren eines Graph-Datensatzes.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CodecError {
    /// Fremdes Magic, Altformat oder unbekannte Version (`D-33`: keine Migration).
    #[error("Graph-Format inkompatibel: {0}")]
    Incompatible(Box<str>),
    /// Passendes Format, aber defekter Inhalt.
    #[error("Graph-Datensatz defekt: {0}")]
    Corrupt(Box<str>),
}

impl From<CodecError> for ContextraError {
    fn from(e: CodecError) -> Self {
        match e {
            CodecError::Incompatible(found) => ContextraError::UnsupportedStoreVersion { found },
            CodecError::Corrupt(reason) => {
                ContextraError::SegmentCorrupt(Box::new(SegmentCorruptDetail {
                    file: "graph".into(),
                    block: 0,
                    reason,
                }))
            }
        }
    }
}

/// Kodiert eine Entität als `CGE3`. Name oder Typ über `u32::MAX` Byte ist `Corrupt`.
pub fn encode_entity(entity: &Entity) -> Result<Vec<u8>, CodecError> {
    let mut out = Vec::with_capacity(21 + entity.name.len() + entity.entity_type.len());
    out.extend_from_slice(&ENTITY_MAGIC);
    out.push(CODEC_VERSION);
    out.extend_from_slice(&entity.id.inner().to_le_bytes());
    put_str(&mut out, &entity.name)?;
    put_str(&mut out, &entity.entity_type)?;
    Ok(out)
}

/// Dekodiert einen `CGE3`-Datensatz.
pub fn decode_entity(bytes: &[u8]) -> Result<Entity, CodecError> {
    let mut r = Reader::open(bytes, ENTITY_MAGIC)?;
    let id = EntityId::new(u64::from_le_bytes(r.array()?));
    let name = r.string()?;
    let entity_type = r.string()?;
    r.finish()?;
    Ok(Entity::new(id, name, entity_type))
}

/// Kodiert einen Kantenpayload als `CGP3`.
pub fn encode_edge_payload(p: &PersistedEdgePayload) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 + 1 + 4 + 17 + 9 + 9);
    out.extend_from_slice(&EDGE_MAGIC);
    out.push(CODEC_VERSION);
    out.extend_from_slice(&p.weight.to_le_bytes());
    match p.source_doc_id {
        Some(doc) => {
            out.push(1);
            out.extend_from_slice(&doc_raw(doc).to_le_bytes());
        }
        None => out.push(0),
    }
    put_opt_i64(&mut out, p.business_valid_from);
    put_opt_i64(&mut out, p.business_valid_to);
    out
}

/// Dekodiert einen `CGP3`-Datensatz; das Gewicht muss endlich und ≥ 0 sein.
pub fn decode_edge_payload(bytes: &[u8]) -> Result<PersistedEdgePayload, CodecError> {
    let mut r = Reader::open(bytes, EDGE_MAGIC)?;
    let weight = f32::from_le_bytes(r.array()?);
    if !weight.is_finite() || weight < 0.0 {
        return Err(CodecError::Corrupt(
            format!("ungültiges Gewicht {weight}").into(),
        ));
    }
    let source_doc_id = match r.tag()? {
        true => Some(doc_id(u128::from_le_bytes(r.array()?))?),
        false => None,
    };
    let business_valid_from = r.opt_i64()?;
    let business_valid_to = r.opt_i64()?;
    r.finish()?;
    Ok(PersistedEdgePayload {
        weight,
        source_doc_id,
        business_valid_from,
        business_valid_to,
    })
}

#[cfg(not(feature = "docid-128"))]
fn doc_raw(doc: DocId) -> u128 {
    u128::from(doc.inner())
}

#[cfg(feature = "docid-128")]
fn doc_raw(doc: DocId) -> u128 {
    doc.inner()
}

#[cfg(not(feature = "docid-128"))]
fn doc_id(raw: u128) -> Result<DocId, CodecError> {
    u64::try_from(raw)
        .map(DocId::new)
        .map_err(|_| CodecError::Corrupt("DocId über 64 Bit".into()))
}

#[cfg(feature = "docid-128")]
fn doc_id(raw: u128) -> Result<DocId, CodecError> {
    Ok(DocId::new(raw))
}

fn put_str(out: &mut Vec<u8>, s: &str) -> Result<(), CodecError> {
    let len = u32::try_from(s.len())
        .map_err(|_| CodecError::Corrupt("Name länger als u32::MAX".into()))?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(s.as_bytes());
    Ok(())
}

fn put_opt_i64(out: &mut Vec<u8>, v: Option<i64>) {
    match v {
        Some(v) => {
            out.push(1);
            out.extend_from_slice(&v.to_le_bytes());
        }
        None => out.push(0),
    }
}

/// Lesecursor mit Grenzprüfung; jeder Fehler ist ein typisierter `CodecError`.
struct Reader<'a> {
    rest: &'a [u8],
}

impl<'a> Reader<'a> {
    fn open(bytes: &'a [u8], magic: [u8; 4]) -> Result<Self, CodecError> {
        match (bytes.get(..4), bytes.get(4)) {
            (Some(m), Some(&CODEC_VERSION)) if m == magic => Ok(Self {
                rest: bytes.get(5..).unwrap_or_default(),
            }),
            (Some(m), Some(v)) if m == magic => Err(CodecError::Incompatible(
                format!("Version {v} statt {CODEC_VERSION}").into(),
            )),
            _ => Err(CodecError::Incompatible(
                "fremdes Magic oder Altformat (bincode)".into(),
            )),
        }
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], CodecError> {
        let (head, tail) = self
            .rest
            .split_at_checked(n)
            .ok_or_else(|| CodecError::Corrupt("Datensatz gekürzt".into()))?;
        self.rest = tail;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], CodecError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take(N)?);
        Ok(out)
    }

    fn tag(&mut self) -> Result<bool, CodecError> {
        match self.array::<1>()? {
            [0] => Ok(false),
            [1] => Ok(true),
            [t] => Err(CodecError::Corrupt(format!("Tag-Byte {t}").into())),
        }
    }

    fn opt_i64(&mut self) -> Result<Option<i64>, CodecError> {
        Ok(match self.tag()? {
            true => Some(i64::from_le_bytes(self.array()?)),
            false => None,
        })
    }

    fn string(&mut self) -> Result<String, CodecError> {
        let len = u32::from_le_bytes(self.array()?) as usize;
        let raw = self.take(len)?;
        String::from_utf8(raw.to_vec())
            .map_err(|_| CodecError::Corrupt("Name ist kein UTF-8".into()))
    }

    fn finish(self) -> Result<(), CodecError> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            Err(CodecError::Corrupt(
                format!("{} überzählige Bytes", self.rest.len()).into(),
            ))
        }
    }
}
