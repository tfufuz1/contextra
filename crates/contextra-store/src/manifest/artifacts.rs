//! Verweise auf Segmente und HNSW-Snapshots (Erweiterung [`v3::EXT_DERIVED_FILES`]).
//!
//! Aufbau, Zahlen little-endian, Namen als `len u16` und UTF-8:
//!
//! | Feld | Größe |
//! | --- | --- |
//! | Version `1` | 1 |
//! | Sequenz, bis zu der die Segmente vollständig sind | 8 |
//! | Zahl der Segmente | 4 |
//! | je Segment: Art 1, Mandant 8, Collection 4, Generation 8, `slot_lo` 4, `slot_hi` 4, Name, BLAKE3-Präfix 8, Länge 8 | ab 47 |
//! | Zahl der HNSW-Snapshots | 4 |
//! | je Snapshot: abgedeckte Slots 4, Name | ab 6 |

use std::collections::BTreeSet;

use contextra_types::{CatalogColId, CommitSeq, ContextraError, GenerationId, Result, TenantId};

use super::v3::{self, Reader};

const VERSION: u8 = 1;
const SEGMENT_MIN_LEN: usize = 47;
const HNSW_MIN_LEN: usize = 6;

/// Abgeleitete Dateien des letzten Flushs (`D-69`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FusedFlushArtifacts {
    /// `CSG2`-Segmente (Vektor, Text, Sichtbarkeit), je Datei `<= max_rewrite_file_bytes`
    /// (`WPS-02`).
    pub segments: Vec<SegmentRef>,
    /// HNSW-Snapshots `(covered_slots, filename)`, einer je Collection-Generation (ST-13).
    pub hnsw_snapshots: Vec<(u32, String)>,
}

impl FusedFlushArtifacts {
    /// Alle genannten Dateinamen.
    pub(crate) fn file_names(&self) -> BTreeSet<String> {
        let segments = self.segments.iter().map(|s| s.file.clone());
        let hnsw = self.hnsw_snapshots.iter().map(|(_, f)| f.clone());
        segments.chain(hnsw).collect()
    }
}

/// Verweis des Manifests auf eine `CSG2`-Segmentdatei (`WPS-02`).
///
/// `[slot_lo, slot_hi)` ist der Slot-Bereich, für den die Datei gilt; `blake3_prefix` und
/// `len` binden den Verweis an genau diese Datei (Austausch oder Kürzung fällt beim Öffnen auf).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentRef {
    /// Art des Segments.
    pub kind: crate::csg2::Csg2Kind,
    /// Mandant.
    pub tenant: TenantId,
    /// Collection.
    pub col: CatalogColId,
    /// Collection-Generation.
    pub gen: GenerationId,
    /// Erster Slot (inklusiv).
    pub slot_lo: u32,
    /// Letzter Slot (exklusiv).
    pub slot_hi: u32,
    /// Dateiname relativ zum Datenverzeichnis.
    pub file: String,
    /// Die ersten 8 Byte des BLAKE3-Footer-Hashes.
    pub blake3_prefix: [u8; 8],
    /// Dateigröße in Byte.
    pub len: u64,
}

fn put_count(out: &mut Vec<u8>, n: usize) -> Result<()> {
    let n = u32::try_from(n)
        .map_err(|_| ContextraError::Serialization("zu viele abgeleitete Dateien".into()))?;
    out.extend_from_slice(&n.to_le_bytes());
    Ok(())
}

fn put_name(out: &mut Vec<u8>, name: &str) -> Result<()> {
    if !is_file_name(name) {
        return Err(ContextraError::invalid_input("kein Dateiname im Store"));
    }
    let len = u16::try_from(name.len())
        .map_err(|_| ContextraError::Serialization("Dateiname zu lang".into()))?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(name.as_bytes());
    Ok(())
}

/// Verweise zeigen nie aus dem Datenverzeichnis hinaus.
fn is_file_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..") && !name.contains(['/', '\\', '\0'])
}

/// Kodiert die Verweise; `seq` ist der Stand, bis zu dem die Segmente vollständig sind.
pub(super) fn encode(seq: CommitSeq, artifacts: &FusedFlushArtifacts) -> Result<Vec<u8>> {
    let mut out = vec![VERSION];
    out.extend_from_slice(&seq.as_u64().to_le_bytes());
    put_count(&mut out, artifacts.segments.len())?;
    for s in &artifacts.segments {
        out.push(s.kind as u8);
        out.extend_from_slice(&s.tenant.as_u64().to_le_bytes());
        out.extend_from_slice(&s.col.as_u32().to_le_bytes());
        out.extend_from_slice(&s.gen.as_u64().to_le_bytes());
        out.extend_from_slice(&s.slot_lo.to_le_bytes());
        out.extend_from_slice(&s.slot_hi.to_le_bytes());
        put_name(&mut out, &s.file)?;
        out.extend_from_slice(&s.blake3_prefix);
        out.extend_from_slice(&s.len.to_le_bytes());
    }
    put_count(&mut out, artifacts.hnsw_snapshots.len())?;
    for (covered, name) in &artifacts.hnsw_snapshots {
        out.extend_from_slice(&covered.to_le_bytes());
        put_name(&mut out, name)?;
    }
    Ok(out)
}

fn take_count(r: &mut Reader<'_>, min_len: usize) -> Result<usize> {
    // Vor dem Reservieren gegen den Rest prüfen: Die Zahl stammt von der Platte.
    let most = r.remaining() / min_len;
    r.count(most)
}

fn take_name(r: &mut Reader<'_>) -> Result<String> {
    let len = usize::from(r.u16()?);
    match std::str::from_utf8(r.take(len)?) {
        Ok(name) if is_file_name(name) => Ok(name.to_owned()),
        _ => Err(v3::corrupt("Verweis ist kein Dateiname")),
    }
}

/// Liest, was [`encode`] geschrieben hat.
pub(super) fn decode(bytes: &[u8]) -> Result<(CommitSeq, FusedFlushArtifacts)> {
    let mut r = Reader(bytes);
    let [version] = r.array()?;
    if version != VERSION {
        return Err(v3::unsupported(format!("Dateiverweise v{version}")));
    }
    let seq = CommitSeq::from_wire(r.u64()?);
    let count = take_count(&mut r, SEGMENT_MIN_LEN)?;
    let mut segments = Vec::with_capacity(count);
    for _ in 0..count {
        let [kind] = r.array()?;
        let kind = crate::csg2::Csg2Kind::from_u8(kind)
            .ok_or_else(|| v3::corrupt(format!("unbekannte Segmentart {kind}")))?;
        let tenant = match r.u64()? {
            0 => TenantId::SYSTEM,
            raw => TenantId::try_new(raw)?,
        };
        let segment = SegmentRef {
            kind,
            tenant,
            col: CatalogColId(r.u32()?),
            gen: GenerationId(r.u64()?),
            slot_lo: r.u32()?,
            slot_hi: r.u32()?,
            file: take_name(&mut r)?,
            blake3_prefix: r.array()?,
            len: r.u64()?,
        };
        if segment.slot_hi < segment.slot_lo {
            return Err(v3::corrupt("Slot-Bereich eines Segments ist verdreht"));
        }
        segments.push(segment);
    }
    let count = take_count(&mut r, HNSW_MIN_LEN)?;
    let mut hnsw_snapshots = Vec::with_capacity(count);
    for _ in 0..count {
        hnsw_snapshots.push((r.u32()?, take_name(&mut r)?));
    }
    if r.remaining() > 0 {
        return Err(v3::corrupt("überzählige Bytes hinter den Dateiverweisen"));
    }
    let artifacts = FusedFlushArtifacts {
        segments,
        hnsw_snapshots,
    };
    Ok((seq, artifacts))
}

#[cfg(test)]
mod tests;
