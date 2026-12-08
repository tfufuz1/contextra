//! V4-Segmentformate (`D-69`, `D-98`, `D-99`, `D-102`): Vektor- und Textsegmente sowie `VisTable`-Snapshots.
//!
//! Alle Segmente werden in Teildateien bis höchstens `max_rewrite_file_bytes` (Default 64 MiB)
//! geschnitten, damit `erase` (G3) jede Datei über die Neuschreib-Reserve (`RESERVE`) ersetzen kann.

use contextra_ports::FrozenCollectionView;
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, GenerationId, Result, TenantId,
};
use std::collections::BTreeSet;

/// Maximale Dateigröße für G3-Neuschreiben (`D-98`, Default 64 MiB).
pub const DEFAULT_MAX_REWRITE_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// Standardgröße der Neuschreib-Reserve `RESERVE` (`2 × max_rewrite_file_bytes`, `D-98`).
pub const DEFAULT_ERASE_RESERVE_BYTES: u64 = 2 * DEFAULT_MAX_REWRITE_FILE_BYTES;
/// Standard-Bündelungsfenster für `erase`-Dateineuschreiben (`D-99`).
pub const DEFAULT_ERASE_REWRITE_WINDOW_SECS: u64 = 5;

const VSEG_MAGIC: &[u8; 4] = b"CVSG";
const TSEG_MAGIC: &[u8; 4] = b"CTSG";
const VTAB_MAGIC: &[u8; 4] = b"CVTB";
const SEGMENT_VERSION: u8 = 1;
const NEVER_WIRE: u64 = u64::MAX;

/// Dekodierter Vektor-Eintrag aus einem V4-Vektorsegment.
#[derive(Debug, Clone, PartialEq)]
pub struct VectorSegmentEntry {
    /// Chunk-Slot.
    pub slot: ChunkSlot,
    /// Dimension.
    pub dim: u32,
    /// Roh-`f32`-Vektor.
    pub values: Vec<f32>,
    /// SQ8-quantisierte Codes.
    pub sq8: Vec<u8>,
    /// SQ8-Skalierung.
    pub scale: f32,
    /// SQ8-Minimum.
    pub min_val: f32,
}

/// Dekodiertes V4-Vektorsegment.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodedVectorSegment {
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: GenerationId,
    pub entries: Vec<VectorSegmentEntry>,
}

/// Dekodiertes V4-Textsegment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedTextSegment {
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: GenerationId,
    pub doc_lengths: Vec<(ChunkSlot, u32)>,
    pub postings: Vec<(String, Vec<(ChunkSlot, u32)>)>,
}

/// Dekodierter `VisTable`-Snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecodedVisCollection {
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: GenerationId,
    pub entries: Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>,
}

fn quantize_sq8(values: &[f32]) -> (Vec<u8>, f32, f32) {
    if values.is_empty() {
        return (Vec::new(), 1.0, 0.0);
    }
    let mut min_v = f32::INFINITY;
    let mut max_v = f32::NEG_INFINITY;
    for &v in values {
        if v < min_v {
            min_v = v;
        }
        if v > max_v {
            max_v = v;
        }
    }
    if !min_v.is_finite() || !max_v.is_finite() {
        return (vec![0u8; values.len()], 1.0, 0.0);
    }
    let span = max_v - min_v;
    let scale = if span <= f32::EPSILON {
        1.0
    } else {
        span / 255.0
    };
    let codes = values
        .iter()
        .map(|&v| {
            let q = ((v - min_v) / scale).round().clamp(0.0, 255.0);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let b = q as u8;
            b
        })
        .collect();
    (codes, scale, min_v)
}

fn finish_segment_frame(magic: &[u8; 4], body: &[u8]) -> Vec<u8> {
    let crc = crc32fast::hash(body);
    let mut out = Vec::with_capacity(9 + body.len());
    out.extend_from_slice(magic);
    out.push(SEGMENT_VERSION);
    out.extend_from_slice(body);
    out.extend_from_slice(&crc.to_le_bytes());
    out
}

fn verify_segment_frame<'a>(
    data: &'a [u8],
    expected_magic: &[u8; 4],
    what: &str,
) -> Result<&'a [u8]> {
    if data.len() < 9 || data.get(..4) != Some(expected_magic.as_slice()) {
        return Err(ContextraError::Serialization(
            format!("invalid {what} magic/header").into(),
        ));
    }
    if data.get(4).copied() != Some(SEGMENT_VERSION) {
        return Err(ContextraError::UnsupportedStoreVersion {
            found: format!("{what} version {:?}", data.get(4)).into_boxed_str(),
        });
    }
    let body_end = data.len() - 4;
    let body = data.get(5..body_end).unwrap_or(&[]);
    let expected_crc = u32::from_le_bytes(
        data.get(body_end..)
            .and_then(|s| s.first_chunk().copied())
            .ok_or_else(|| ContextraError::Serialization(format!("{what} crc missing").into()))?,
    );
    if crc32fast::hash(body) != expected_crc {
        return Err(ContextraError::checksum_mismatch(what, 0));
    }
    Ok(body)
}

/// Kodiert Vektor-Einträge einer Collection in Teildateien `<= max_part_bytes`, unter Auslassung
/// G1-gesperrter Slots (`D-98`, `D-99`).
pub fn encode_vector_segment_parts(
    tenant: TenantId,
    col: CatalogColId,
    gen: GenerationId,
    vectors: &[(ChunkSlot, u32, Vec<f32>)],
    gated_slots: &BTreeSet<ChunkSlot>,
    max_part_bytes: usize,
) -> Result<Vec<Vec<u8>>> {
    let mut filtered: Vec<&(ChunkSlot, u32, Vec<f32>)> = vectors
        .iter()
        .filter(|(slot, _, _)| !gated_slots.contains(slot))
        .collect();
    if filtered.is_empty() {
        return Ok(Vec::new());
    }
    filtered.sort_by_key(|(slot, _, _)| *slot);

    let limit = max_part_bytes.max(1024);
    let mut parts = Vec::new();
    let mut idx = 0usize;

    while idx < filtered.len() {
        let mut entries_buf = Vec::new();
        let mut count = 0u32;
        while idx < filtered.len() {
            let Some(&(slot, dim, vals)) = filtered.get(idx) else {
                break;
            };
            let (sq8, scale, min_val) = quantize_sq8(vals);
            let entry_len = 8usize
                .saturating_add(vals.len().saturating_mul(4))
                .saturating_add(sq8.len())
                .saturating_add(8);
            // 24 bytes header + 4 bytes crc
            if count > 0
                && entries_buf
                    .len()
                    .saturating_add(entry_len)
                    .saturating_add(32)
                    > limit
            {
                break;
            }
            entries_buf.extend_from_slice(&slot.as_u32().to_le_bytes());
            entries_buf.extend_from_slice(&dim.to_le_bytes());
            for &v in vals {
                entries_buf.extend_from_slice(&v.to_le_bytes());
            }
            entries_buf.extend_from_slice(&sq8);
            entries_buf.extend_from_slice(&scale.to_le_bytes());
            entries_buf.extend_from_slice(&min_val.to_le_bytes());
            count = count.saturating_add(1);
            idx += 1;
        }

        let mut body = Vec::with_capacity(24 + entries_buf.len());
        body.extend_from_slice(&tenant.as_u64().to_le_bytes());
        body.extend_from_slice(&col.as_u32().to_le_bytes());
        body.extend_from_slice(&gen.as_u64().to_le_bytes());
        body.extend_from_slice(&count.to_le_bytes());
        body.extend_from_slice(&entries_buf);
        parts.push(finish_segment_frame(VSEG_MAGIC, &body));
    }

    Ok(parts)
}

/// Dekodiert eine Vektor-Segment-Teildatei.
pub fn decode_vector_segment(data: &[u8]) -> Result<DecodedVectorSegment> {
    let body = verify_segment_frame(data, VSEG_MAGIC, "vector_segment")?;
    let mut pos = 0usize;
    let take = |pos: &mut usize, n: usize| -> Result<&[u8]> {
        let end = pos
            .checked_add(n)
            .ok_or_else(|| ContextraError::Serialization("vseg overflow".into()))?;
        let slice = body
            .get(*pos..end)
            .ok_or_else(|| ContextraError::Serialization("vseg truncated".into()))?;
        *pos = end;
        Ok(slice)
    };
    let take_u32 = |pos: &mut usize| -> Result<u32> {
        let b: [u8; 4] = take(pos, 4)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("vseg u32".into()))?;
        Ok(u32::from_le_bytes(b))
    };
    let take_u64 = |pos: &mut usize| -> Result<u64> {
        let b: [u8; 8] = take(pos, 8)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("vseg u64".into()))?;
        Ok(u64::from_le_bytes(b))
    };
    let take_f32 = |pos: &mut usize| -> Result<f32> {
        let b: [u8; 4] = take(pos, 4)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("vseg f32".into()))?;
        Ok(f32::from_le_bytes(b))
    };

    let tenant = TenantId(take_u64(&mut pos)?);
    let col = CatalogColId(take_u32(&mut pos)?);
    let gen = GenerationId(take_u64(&mut pos)?);
    let count = usize::try_from(take_u32(&mut pos)?)
        .map_err(|_| ContextraError::Serialization("vseg count".into()))?;
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let slot = ChunkSlot(take_u32(&mut pos)?);
        let dim = take_u32(&mut pos)?;
        let dim_usize =
            usize::try_from(dim).map_err(|_| ContextraError::Serialization("vseg dim".into()))?;
        let mut values = Vec::with_capacity(dim_usize);
        for _ in 0..dim_usize {
            values.push(take_f32(&mut pos)?);
        }
        let sq8 = take(&mut pos, dim_usize)?.to_vec();
        let scale = take_f32(&mut pos)?;
        let min_val = take_f32(&mut pos)?;
        entries.push(VectorSegmentEntry {
            slot,
            dim,
            values,
            sq8,
            scale,
            min_val,
        });
    }
    if pos != body.len() {
        return Err(ContextraError::Serialization(
            "trailing bytes in vector segment".into(),
        ));
    }
    Ok(DecodedVectorSegment {
        tenant,
        col,
        gen,
        entries,
    })
}

/// Kodiert Text-Postings und Längen einer Collection in Teildateien `<= max_part_bytes`,
/// unter Auslassung G1-gesperrter Slots (`D-98`, `D-99`).
pub fn encode_text_segment_parts(
    tenant: TenantId,
    col: CatalogColId,
    gen: GenerationId,
    doc_lengths: &[(ChunkSlot, u32)],
    postings: &[(String, Vec<(ChunkSlot, u32)>)],
    gated_slots: &BTreeSet<ChunkSlot>,
    max_part_bytes: usize,
) -> Result<Vec<Vec<u8>>> {
    let mut lengths_filtered: Vec<(ChunkSlot, u32)> = doc_lengths
        .iter()
        .copied()
        .filter(|(slot, _)| !gated_slots.contains(slot))
        .collect();
    lengths_filtered.sort_by_key(|(s, _)| *s);

    let mut filtered_terms: Vec<(String, Vec<(ChunkSlot, u32)>)> = Vec::new();
    for (term, list) in postings {
        let mut sub: Vec<(ChunkSlot, u32)> = list
            .iter()
            .copied()
            .filter(|(slot, _)| !gated_slots.contains(slot))
            .collect();
        if !sub.is_empty() {
            sub.sort_by_key(|(s, _)| *s);
            filtered_terms.push((term.clone(), sub));
        }
    }
    if lengths_filtered.is_empty() && filtered_terms.is_empty() {
        return Ok(Vec::new());
    }
    filtered_terms.sort_by(|a, b| a.0.cmp(&b.0));

    let limit = max_part_bytes.max(1024);
    let mut parts = Vec::new();

    // Teil 0 trägt die Dokumentlängen (oder wird bei Bedarf mit Termen kombiniert)
    let mut lengths_written = false;
    let mut term_idx = 0usize;

    while !lengths_written || term_idx < filtered_terms.len() {
        let mut len_buf = Vec::new();
        let mut len_count = 0u32;
        if !lengths_written {
            for &(slot, len) in &lengths_filtered {
                len_buf.extend_from_slice(&slot.as_u32().to_le_bytes());
                len_buf.extend_from_slice(&len.to_le_bytes());
                len_count = len_count.saturating_add(1);
            }
            lengths_written = true;
        }

        let mut terms_buf = Vec::new();
        let mut term_count = 0u32;
        while term_idx < filtered_terms.len() {
            let Some((term, list)) = filtered_terms.get(term_idx) else {
                break;
            };
            let tb = term.as_bytes();
            let tlen = u16::try_from(tb.len())
                .map_err(|_| ContextraError::Serialization("term exceeds u16".into()))?;
            let est = 6usize + tb.len() + list.len().saturating_mul(8);
            if term_count > 0 && len_buf.len() + terms_buf.len() + est + 36 > limit {
                break;
            }
            terms_buf.extend_from_slice(&tlen.to_le_bytes());
            terms_buf.extend_from_slice(tb);
            let pcount = u32::try_from(list.len())
                .map_err(|_| ContextraError::Serialization("postings exceed u32".into()))?;
            terms_buf.extend_from_slice(&pcount.to_le_bytes());
            let mut prev_slot = 0u32;
            for &(slot, tf) in list {
                let delta = slot.as_u32().saturating_sub(prev_slot);
                prev_slot = slot.as_u32();
                terms_buf.extend_from_slice(&delta.to_le_bytes());
                terms_buf.extend_from_slice(&tf.to_le_bytes());
            }
            term_count = term_count.saturating_add(1);
            term_idx += 1;
        }

        let mut body = Vec::with_capacity(28 + len_buf.len() + terms_buf.len());
        body.extend_from_slice(&tenant.as_u64().to_le_bytes());
        body.extend_from_slice(&col.as_u32().to_le_bytes());
        body.extend_from_slice(&gen.as_u64().to_le_bytes());
        body.extend_from_slice(&len_count.to_le_bytes());
        body.extend_from_slice(&len_buf);
        body.extend_from_slice(&term_count.to_le_bytes());
        body.extend_from_slice(&terms_buf);
        parts.push(finish_segment_frame(TSEG_MAGIC, &body));
    }

    Ok(parts)
}

/// Dekodiert eine Text-Segment-Teildatei.
pub fn decode_text_segment(data: &[u8]) -> Result<DecodedTextSegment> {
    let body = verify_segment_frame(data, TSEG_MAGIC, "text_segment")?;
    let mut pos = 0usize;
    let take = |pos: &mut usize, n: usize| -> Result<&[u8]> {
        let end = pos
            .checked_add(n)
            .ok_or_else(|| ContextraError::Serialization("tseg overflow".into()))?;
        let slice = body
            .get(*pos..end)
            .ok_or_else(|| ContextraError::Serialization("tseg truncated".into()))?;
        *pos = end;
        Ok(slice)
    };
    let take_u16 = |pos: &mut usize| -> Result<u16> {
        let b: [u8; 2] = take(pos, 2)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("tseg u16".into()))?;
        Ok(u16::from_le_bytes(b))
    };
    let take_u32 = |pos: &mut usize| -> Result<u32> {
        let b: [u8; 4] = take(pos, 4)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("tseg u32".into()))?;
        Ok(u32::from_le_bytes(b))
    };
    let take_u64 = |pos: &mut usize| -> Result<u64> {
        let b: [u8; 8] = take(pos, 8)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("tseg u64".into()))?;
        Ok(u64::from_le_bytes(b))
    };

    let tenant = TenantId(take_u64(&mut pos)?);
    let col = CatalogColId(take_u32(&mut pos)?);
    let gen = GenerationId(take_u64(&mut pos)?);
    let len_count = usize::try_from(take_u32(&mut pos)?)
        .map_err(|_| ContextraError::Serialization("tseg len_count".into()))?;
    let mut doc_lengths = Vec::with_capacity(len_count);
    for _ in 0..len_count {
        let slot = ChunkSlot(take_u32(&mut pos)?);
        let len = take_u32(&mut pos)?;
        doc_lengths.push((slot, len));
    }
    let term_count = usize::try_from(take_u32(&mut pos)?)
        .map_err(|_| ContextraError::Serialization("tseg term_count".into()))?;
    let mut postings = Vec::with_capacity(term_count);
    for _ in 0..term_count {
        let tlen = usize::from(take_u16(&mut pos)?);
        let term = std::str::from_utf8(take(&mut pos, tlen)?)
            .map_err(|_| ContextraError::Serialization("tseg term utf8".into()))?
            .to_owned();
        let pcount = usize::try_from(take_u32(&mut pos)?)
            .map_err(|_| ContextraError::Serialization("tseg pcount".into()))?;
        let mut list = Vec::with_capacity(pcount);
        let mut prev = 0u32;
        for _ in 0..pcount {
            let delta = take_u32(&mut pos)?;
            let slot_raw = prev.saturating_add(delta);
            prev = slot_raw;
            let tf = take_u32(&mut pos)?;
            list.push((ChunkSlot(slot_raw), tf));
        }
        postings.push((term, list));
    }
    if pos != body.len() {
        return Err(ContextraError::Serialization(
            "trailing bytes in text segment".into(),
        ));
    }
    Ok(DecodedTextSegment {
        tenant,
        col,
        gen,
        doc_lengths,
        postings,
    })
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
            body.extend_from_slice(&ret_seq.map_or(NEVER_WIRE, |s| s.as_u64()).to_le_bytes());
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
    let mut out = Vec::with_capacity(ccount);
    for _ in 0..ccount {
        let tenant = TenantId(take_u64(&mut pos)?);
        let col = CatalogColId(take_u32(&mut pos)?);
        let gen = GenerationId(take_u64(&mut pos)?);
        let ecount = usize::try_from(take_u32(&mut pos)?)
            .map_err(|_| ContextraError::Serialization("vtab ecount".into()))?;
        let mut entries = Vec::with_capacity(ecount);
        for _ in 0..ecount {
            let slot = ChunkSlot(take_u32(&mut pos)?);
            let ins = CommitSeq::from_wire(take_u64(&mut pos)?);
            let raw_ret = take_u64(&mut pos)?;
            let ret = if raw_ret == NEVER_WIRE {
                None
            } else {
                Some(CommitSeq::from_wire(raw_ret))
            };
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
