//! `VisTable`-Snapshot (`D-94`): einzige Stelle außerhalb von WAL und Manifest, die
//! `CommitSeq` aus Plattenbytes zurückgewinnt.

use crate::segments::{finish_segment_frame, verify_segment_frame};
use contextra_ports::FrozenCollectionView;
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, GenerationId, Result, TenantId,
};

const VTAB_MAGIC: &[u8; 4] = b"CVTB";
/// Kodierung von „nie zurückgezogen“.
const NEVER_WIRE: u64 = u64::MAX;

/// Plattenkodierung eines `ret_seq` (`None` = nie zurückgezogen). Einzige Stelle für
/// `NEVER_WIRE`; auch der Segmentcontainer `CSG2` (Art `vis`) nutzt sie (`D-94`).
pub(crate) fn ret_to_wire(ret: Option<CommitSeq>) -> u64 {
    ret.map_or(NEVER_WIRE, CommitSeq::as_u64)
}

/// Dekodiert ein `ins_seq` von der Platte (`D-94`: `from_wire` nur in Wire-Dekodern).
pub(crate) fn ins_from_wire(raw: u64) -> CommitSeq {
    CommitSeq::from_wire(raw)
}

/// Dekodiert ein `ret_seq` von der Platte; `NEVER_WIRE` ergibt `None`.
pub(crate) fn ret_from_wire(raw: u64) -> Option<CommitSeq> {
    (raw != NEVER_WIRE).then_some(CommitSeq::from_wire(raw))
}

/// Dekodierter `VisTable`-Snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedVisCollection {
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: GenerationId,
    pub entries: Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>,
}

/// Kodiert die `VisTable`-Einträge aller eingefrorenen Collections für den V4-Flush.
pub fn encode_vis_table_snapshot(collections: &[FrozenCollectionView]) -> Result<Vec<u8>> {
    let mut body = Vec::new();
    let ccount = u32::try_from(collections.len())
        .map_err(|_| ContextraError::Serialization("vis collections exceed u32".into()))?;
    body.extend_from_slice(&ccount.to_le_bytes());
    for col in collections {
        body.extend_from_slice(&col.tenant.as_u64().to_le_bytes());
        body.extend_from_slice(&col.col.as_u32().to_le_bytes());
        body.extend_from_slice(&col.gen.as_u64().to_le_bytes());
        let ecount = u32::try_from(col.vis_entries.len())
            .map_err(|_| ContextraError::Serialization("vis entries exceed u32".into()))?;
        body.extend_from_slice(&ecount.to_le_bytes());
        for &(slot, ins_seq, ret_seq) in &col.vis_entries {
            body.extend_from_slice(&slot.as_u32().to_le_bytes());
            body.extend_from_slice(&ins_seq.as_u64().to_le_bytes());
            body.extend_from_slice(&ret_to_wire(ret_seq).to_le_bytes());
        }
    }
    Ok(finish_segment_frame(VTAB_MAGIC, &body))
}

/// Dekodiert einen gespeicherten `VisTable`-Snapshot.
pub fn decode_vis_table_snapshot(data: &[u8]) -> Result<Vec<DecodedVisCollection>> {
    let body = verify_segment_frame(data, VTAB_MAGIC, "vis_table")?;
    let mut pos = 0usize;
    let take = |pos: &mut usize, n: usize| -> Result<&[u8]> {
        let end = pos
            .checked_add(n)
            .ok_or_else(|| ContextraError::Serialization("vtab overflow".into()))?;
        let slice = body
            .get(*pos..end)
            .ok_or_else(|| ContextraError::Serialization("vtab truncated".into()))?;
        *pos = end;
        Ok(slice)
    };
    let take_u32 = |pos: &mut usize| -> Result<u32> {
        let b: [u8; 4] = take(pos, 4)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("vtab u32".into()))?;
        Ok(u32::from_le_bytes(b))
    };
    let take_u64 = |pos: &mut usize| -> Result<u64> {
        let b: [u8; 8] = take(pos, 8)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("vtab u64".into()))?;
        Ok(u64::from_le_bytes(b))
    };

    let ccount = usize::try_from(take_u32(&mut pos)?)
        .map_err(|_| ContextraError::Serialization("vtab ccount".into()))?;
    let mut out = Vec::with_capacity(ccount.min(body.len().saturating_sub(pos) / 24));
    for _ in 0..ccount {
        let tenant = TenantId(take_u64(&mut pos)?);
        let col = CatalogColId(take_u32(&mut pos)?);
        let gen = GenerationId(take_u64(&mut pos)?);
        let ecount = usize::try_from(take_u32(&mut pos)?)
            .map_err(|_| ContextraError::Serialization("vtab ecount".into()))?;
        let mut entries = Vec::with_capacity(ecount.min(body.len().saturating_sub(pos) / 20));
        for _ in 0..ecount {
            let slot = ChunkSlot(take_u32(&mut pos)?);
            let ins = ins_from_wire(take_u64(&mut pos)?);
            let ret = ret_from_wire(take_u64(&mut pos)?);
            entries.push((slot, ins, ret));
        }
        out.push(DecodedVisCollection {
            tenant,
            col,
            gen,
            entries,
        });
    }
    if pos != body.len() {
        return Err(ContextraError::Serialization(
            "trailing bytes in vis_table".into(),
        ));
    }
    Ok(out)
}
