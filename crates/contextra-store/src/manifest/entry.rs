//! # Manifest-Eintraege (Ring 1)
//!
//! Modelliert Hinzufuegen und Entfernen von SSTables sowie Snapshot-Zustaende.

// FILE-CONTEXT
// STAND: 2026-09-29 (S-01 / T-04)
// ZWECK: Datenstruktur und (De-)Serialisierungslogik für SSTable-Manifest-Einträge (ManifestEntry).
// INVARIANTEN: Binäre Abwärtskompatibilität der Serialisierung; CRC32-Integritätsprüfung für jeden Eintrag.
// HOTSPOTS: to_bytes, from_bytes
// v1-Reader-Kompatibilität: Das reservierte Rank-Wort wird gelesen und verworfen. Im Modell und im v2-Format gibt es kein Rank-Feld.

use super::MAX_MANIFEST_ENTRY_SIZE;
use contextra_types::{ContextraError, Result};
use std::borrow::Borrow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Validated, path-free SSTable identity used by manifest state.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct SstName(String);

impl SstName {
    pub(crate) fn try_from_path(path: &Path) -> Result<Self> {
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or_else(|| ContextraError::Serialization("SST name is not valid UTF-8".into()))?;
        if !name.ends_with(".sst") || name.contains('/') || name.contains('\\') {
            return Err(ContextraError::Serialization(
                format!("Invalid SST name: {name}").into(),
            ));
        }
        Ok(Self(name.to_owned()))
    }

    pub(crate) fn as_path(&self) -> &Path {
        Path::new(&self.0)
    }

    pub(crate) fn to_path_buf(&self) -> PathBuf {
        PathBuf::from(&self.0)
    }
}

impl Borrow<Path> for SstName {
    fn borrow(&self) -> &Path {
        self.as_path()
    }
}

fn checked_u32_len(len: usize, field: &str) -> Result<u32> {
    u32::try_from(len).map_err(|_| {
        ContextraError::Serialization(format!("Manifest {field} exceeds u32 length").into())
    })
}

fn u32_len_to_usize(len: u32, field: &str) -> Result<usize> {
    usize::try_from(len).map_err(|_| {
        ContextraError::Serialization(
            (format!("Manifest {field} is not representable as usize")).into(),
        )
    })
}

fn encode_name(path: &Path, out: &mut Vec<u8>) -> Result<()> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| ContextraError::Serialization("SST name is not valid UTF-8".into()))?;
    if !name.ends_with(".sst") || name.contains('/') || name.contains('\\') {
        return Err(ContextraError::Serialization(
            format!("Invalid SST name: {name}").into(),
        ));
    }
    let bytes = name.as_bytes();
    let len = u16::try_from(bytes.len())
        .map_err(|_| ContextraError::Serialization("SST name exceeds u16 length".into()))?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

fn encode_str_opt(opt: &Option<String>, out: &mut Vec<u8>) -> Result<()> {
    match opt {
        None => out.push(0),
        Some(s) => {
            out.push(1);
            let b = s.as_bytes();
            let len = u16::try_from(b.len())
                .map_err(|_| ContextraError::Serialization("artifact name exceeds u16".into()))?;
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(b);
        }
    }
    Ok(())
}

fn encode_hnsw_item((covered, name): &(u32, String), out: &mut Vec<u8>) -> Result<()> {
    out.extend_from_slice(&covered.to_le_bytes());
    encode_str_opt(&Some(name.clone()), out)
}

fn decode_hnsw_item(data: &[u8], pos: &mut usize) -> Result<(u32, String)> {
    let covered = take_u32(data, pos)?;
    let name = decode_str_opt(data, pos)?
        .ok_or_else(|| ContextraError::Serialization("missing hnsw snapshot name".into()))?;
    Ok((covered, name))
}

fn decode_str_opt(data: &[u8], pos: &mut usize) -> Result<Option<String>> {
    let flag = *take(data, pos, 1)?
        .first()
        .ok_or_else(|| ContextraError::Serialization("truncated option flag in manifest".into()))?;
    if flag == 0 {
        return Ok(None);
    }
    let len = usize::from(take_u16(data, pos)?);
    let raw = take(data, pos, len)?;
    let s = std::str::from_utf8(raw)
        .map_err(|_| ContextraError::Serialization("invalid utf-8 in manifest artifact".into()))?;
    Ok(Some(s.to_owned()))
}

fn encode_v2_entry(entry: &ManifestEntry, out: &mut Vec<u8>) -> Result<()> {
    match entry {
        ManifestEntry::Add { path, max_tx } => {
            out.push(1);
            encode_name(path, out)?;
            out.extend_from_slice(&max_tx.to_le_bytes());
        }
        ManifestEntry::Replace {
            removed,
            added,
            added_max_tx,
        } => {
            out.push(2);
            out.extend_from_slice(&checked_u32_len(removed.len(), "removed count")?.to_le_bytes());
            for path in removed {
                encode_name(path, out)?;
            }
            encode_name(added, out)?;
            out.extend_from_slice(&added_max_tx.to_le_bytes());
        }
        ManifestEntry::Remove { path } => {
            out.push(3);
            encode_name(path, out)?;
        }
        ManifestEntry::RollbackComplete { target_tx } => {
            out.push(4);
            out.extend_from_slice(&target_tx.to_le_bytes());
        }
        ManifestEntry::WalCheckpoint { hmac } => {
            out.push(5);
            out.extend_from_slice(hmac);
        }
        ManifestEntry::StoreFormat { version } => {
            out.push(6);
            out.extend_from_slice(&version.to_le_bytes());
        }
        ManifestEntry::WalCheckpointV5(cp) => {
            out.push(7);
            out.extend_from_slice(&cp.min_replay_seg_id.to_le_bytes());
            out.extend_from_slice(&cp.min_replay_offset.to_le_bytes());
            out.extend_from_slice(&cp.anchor_tag);
            out.extend_from_slice(&cp.retired_hwm_seq.as_u64().to_le_bytes());
        }
        ManifestEntry::FusedFlush {
            applied_seq,
            sst_files,
            artifacts,
        } => {
            out.push(8);
            out.extend_from_slice(&applied_seq.as_u64().to_le_bytes());
            out.extend_from_slice(
                &checked_u32_len(sst_files.len(), "fused sst count")?.to_le_bytes(),
            );
            for path in sst_files {
                encode_name(path, out)?;
            }
            encode_str_opt(&artifacts.time_index_file, out)?;
            encode_str_opt(&artifacts.actor_state_file, out)?;
            encode_str_opt(&artifacts.vis_table_file, out)?;
            encode_segment_refs(&artifacts.segments, out)?;
            // Flag 0 = kein Snapshot, 1 = genau einer (Altform), 2 = Liste mit `u32`-Anzahl
            // (ST-13). Ein einzelner Snapshot bleibt in Altform, damit ältere Leser ihn lesen.
            match artifacts.hnsw_snapshots.as_slice() {
                [] => out.push(0),
                [single] => {
                    out.push(1);
                    encode_hnsw_item(single, out)?;
                }
                many => {
                    out.push(2);
                    out.extend_from_slice(&checked_u32_len(many.len(), "hnsw list")?.to_le_bytes());
                    for item in many {
                        encode_hnsw_item(item, out)?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn finish_v2_frame(tag: u8, body: Vec<u8>) -> Result<Vec<u8>> {
    let payload_len = body
        .len()
        .checked_add(1)
        .ok_or_else(|| ContextraError::Serialization("Manifest frame length overflow".into()))?;
    let frame_len = payload_len
        .checked_add(4)
        .ok_or_else(|| ContextraError::Serialization("Manifest frame length overflow".into()))?;
    if frame_len > MAX_MANIFEST_ENTRY_SIZE as usize {
        return Err(ContextraError::Serialization(
            "Manifest frame exceeds max size".into(),
        ));
    }
    let frame_len = checked_u32_len(frame_len, "frame")?;
    let mut crc_payload = Vec::with_capacity(payload_len);
    crc_payload.push(tag);
    crc_payload.extend_from_slice(&body);
    let crc = crc32fast::hash(&crc_payload);
    let mut frame = Vec::with_capacity(8 + payload_len);
    frame.extend_from_slice(&frame_len.to_le_bytes());
    frame.extend_from_slice(&crc.to_le_bytes());
    frame.extend_from_slice(&crc_payload);
    Ok(frame)
}

pub(crate) fn encode_batch_frame(entries: &[ManifestEntry]) -> Result<Vec<u8>> {
    let mut body = Vec::new();
    body.extend_from_slice(&checked_u32_len(entries.len(), "batch count")?.to_le_bytes());
    for entry in entries {
        encode_v2_entry(entry, &mut body)?;
    }
    finish_v2_frame(1, body)
}

pub(crate) fn encode_snapshot_frame(
    live: &BTreeMap<SstName, u64>,
    dead: &BTreeSet<SstName>,
    rollbacks: &BTreeSet<u64>,
    wal_hwm: Option<[u8; 32]>,
) -> Result<Vec<u8>> {
    let mut body = Vec::new();
    body.extend_from_slice(&checked_u32_len(live.len(), "live count")?.to_le_bytes());
    for (name, max_tx) in live {
        encode_name(name.as_path(), &mut body)?;
        body.extend_from_slice(&max_tx.to_le_bytes());
    }
    body.extend_from_slice(&checked_u32_len(dead.len(), "dead count")?.to_le_bytes());
    for name in dead {
        encode_name(name.as_path(), &mut body)?;
    }
    body.extend_from_slice(&checked_u32_len(rollbacks.len(), "rollback count")?.to_le_bytes());
    for target_tx in rollbacks {
        body.extend_from_slice(&target_tx.to_le_bytes());
    }
    match wal_hwm {
        Some(hmac) => {
            body.push(1);
            body.extend_from_slice(&hmac);
        }
        None => body.push(0),
    }
    finish_v2_frame(2, body)
}

fn take<'a>(data: &'a [u8], pos: &mut usize, len: usize) -> Result<&'a [u8]> {
    let end = pos
        .checked_add(len)
        .ok_or_else(|| ContextraError::Serialization("Manifest offset overflow".into()))?;
    let result = data
        .get(*pos..end)
        .ok_or_else(|| ContextraError::Serialization("Truncated v2 manifest frame".into()))?;
    *pos = end;
    Ok(result)
}

fn take_u16(data: &[u8], pos: &mut usize) -> Result<u16> {
    Ok(u16::from_le_bytes(take(data, pos, 2)?.try_into().map_err(
        |_| ContextraError::Serialization("Invalid u16 in manifest frame".into()),
    )?))
}

fn take_u32(data: &[u8], pos: &mut usize) -> Result<u32> {
    Ok(u32::from_le_bytes(take(data, pos, 4)?.try_into().map_err(
        |_| ContextraError::Serialization("Invalid u32 in manifest frame".into()),
    )?))
}

fn take_u64(data: &[u8], pos: &mut usize) -> Result<u64> {
    Ok(u64::from_le_bytes(take(data, pos, 8)?.try_into().map_err(
        |_| ContextraError::Serialization("Invalid u64 in manifest frame".into()),
    )?))
}

fn take_name(data: &[u8], pos: &mut usize) -> Result<std::path::PathBuf> {
    let len = usize::from(take_u16(data, pos)?);
    let bytes = take(data, pos, len)?;
    let name = std::str::from_utf8(bytes).map_err(|error| {
        ContextraError::Serialization(format!("Invalid SST name UTF-8: {error}").into())
    })?;
    if !name.ends_with(".sst") || name.contains('/') || name.contains('\\') {
        return Err(ContextraError::Serialization(
            format!("Invalid SST name: {name}").into(),
        ));
    }
    Ok(std::path::PathBuf::from(name))
}

fn decode_v2_entry(data: &[u8], pos: &mut usize) -> Result<ManifestEntry> {
    let tag = *take(data, pos, 1)?
        .first()
        .ok_or_else(|| ContextraError::Serialization("Missing manifest entry tag".into()))?;
    match tag {
        1 => Ok(ManifestEntry::Add {
            path: take_name(data, pos)?,
            max_tx: take_u64(data, pos)?,
        }),
        2 => {
            let count = usize::try_from(take_u32(data, pos)?).map_err(|_| {
                ContextraError::Serialization("Removed count not representable".into())
            })?;
            if count > data.len().saturating_sub(*pos) / 6 {
                return Err(ContextraError::Serialization(
                    "Removed count exceeds remaining manifest frame".into(),
                ));
            }
            let mut removed = Vec::with_capacity(count);
            for _ in 0..count {
                removed.push(take_name(data, pos)?);
            }
            let added = take_name(data, pos)?;
            let added_max_tx = take_u64(data, pos)?;
            Ok(ManifestEntry::Replace {
                removed,
                added,
                added_max_tx,
            })
        }
        3 => Ok(ManifestEntry::Remove {
            path: take_name(data, pos)?,
        }),
        4 => Ok(ManifestEntry::RollbackComplete {
            target_tx: take_u64(data, pos)?,
        }),
        5 => Ok(ManifestEntry::WalCheckpoint {
            hmac: take(data, pos, 32)?
                .try_into()
                .map_err(|_| ContextraError::Serialization("Invalid WAL HWM size".into()))?,
        }),
        6 => Ok(ManifestEntry::StoreFormat {
            version: take_u32(data, pos)?,
        }),
        7 => {
            let min_replay_seg_id = take_u32(data, pos)?;
            let min_replay_offset = take_u64(data, pos)?;
            let anchor_tag: [u8; 16] = take(data, pos, 16)?.try_into().map_err(|_| {
                ContextraError::Serialization("Invalid WalCheckpointV5 anchor_tag".into())
            })?;
            let retired_hwm_seq = contextra_types::CommitSeq::from_wire(take_u64(data, pos)?);
            Ok(ManifestEntry::WalCheckpointV5(
                crate::wal::mfw5::WalCheckpoint {
                    min_replay_seg_id,
                    min_replay_offset,
                    anchor_tag,
                    retired_hwm_seq,
                },
            ))
        }
        8 => {
            let applied_seq = contextra_types::CommitSeq::from_wire(take_u64(data, pos)?);
            let count = usize::try_from(take_u32(data, pos)?).map_err(|_| {
                ContextraError::Serialization("FusedFlush sst count not representable".into())
            })?;
            if count > data.len().saturating_sub(*pos) / 6 {
                return Err(ContextraError::Serialization(
                    "FusedFlush sst count exceeds remaining manifest frame".into(),
                ));
            }
            let mut sst_files = Vec::with_capacity(count);
            for _ in 0..count {
                sst_files.push(take_name(data, pos)?);
            }
            let artifacts = if *pos < data.len() {
                let time_index_file = decode_str_opt(data, pos)?;
                let actor_state_file = decode_str_opt(data, pos)?;
                let vis_table_file = decode_str_opt(data, pos)?;
                let segments = decode_segment_refs(data, pos)?;
                let has_hnsw = *take(data, pos, 1)?.first().ok_or_else(|| {
                    ContextraError::Serialization("truncated hnsw flag in manifest".into())
                })?;
                let hnsw_snapshots = match has_hnsw {
                    0 => Vec::new(),
                    1 => vec![decode_hnsw_item(data, pos)?],
                    2 => {
                        let count = usize::try_from(take_u32(data, pos)?).map_err(|_| {
                            ContextraError::Serialization("hnsw list count overflow".into())
                        })?;
                        // Je Eintrag mindestens 4 (covered) + 1 (Flag) + 2 (Länge) Byte.
                        if count > data.len().saturating_sub(*pos) / 7 {
                            return Err(ContextraError::Serialization(
                                "hnsw list count exceeds remaining frame".into(),
                            ));
                        }
                        let mut items = Vec::with_capacity(count);
                        for _ in 0..count {
                            items.push(decode_hnsw_item(data, pos)?);
                        }
                        items
                    }
                    other => {
                        return Err(ContextraError::Serialization(
                            format!("unknown hnsw flag {other} in manifest").into(),
                        ))
                    }
                };
                FusedFlushArtifacts {
                    time_index_file,
                    actor_state_file,
                    vis_table_file,
                    segments,
                    hnsw_snapshots,
                }
            } else {
                FusedFlushArtifacts::default()
            };
            Ok(ManifestEntry::FusedFlush {
                applied_seq,
                sst_files,
                artifacts,
            })
        }
        _ => Err(ContextraError::Serialization(
            format!("Unknown v2 manifest entry tag {tag}").into(),
        )),
    }
}

pub(crate) fn decode_v2_frame(raw: &[u8]) -> Result<Vec<ManifestEntry>> {
    if raw.len() < 5 {
        return Err(ContextraError::Serialization(
            "v2 manifest frame too short".into(),
        ));
    }
    let stored_crc = u32::from_le_bytes(
        raw.get(..4)
            .ok_or_else(|| ContextraError::Serialization("Missing v2 manifest CRC".into()))?
            .try_into()
            .map_err(|_| ContextraError::Serialization("Invalid v2 manifest CRC".into()))?,
    );
    let payload = raw
        .get(4..)
        .ok_or_else(|| ContextraError::Serialization("Missing v2 manifest payload".into()))?;
    if crc32fast::hash(payload) != stored_crc {
        return Err(ContextraError::Serialization(
            "v2 manifest CRC mismatch".into(),
        ));
    }
    let mut pos = 1usize;
    let tag = *payload
        .first()
        .ok_or_else(|| ContextraError::Serialization("Missing v2 manifest frame tag".into()))?;
    let mut entries = Vec::new();
    match tag {
        1 => {
            let count = usize::try_from(take_u32(payload, &mut pos)?).map_err(|_| {
                ContextraError::Serialization("Batch count not representable".into())
            })?;
            if count > payload.len().saturating_sub(pos) {
                return Err(ContextraError::Serialization(
                    "Batch count exceeds remaining manifest frame".into(),
                ));
            }
            for _ in 0..count {
                entries.push(decode_v2_entry(payload, &mut pos)?);
            }
        }
        2 => {
            let live_count = usize::try_from(take_u32(payload, &mut pos)?).map_err(|_| {
                ContextraError::Serialization("Live count not representable".into())
            })?;
            if live_count > payload.len().saturating_sub(pos) / 14 {
                return Err(ContextraError::Serialization(
                    "Live count exceeds remaining snapshot frame".into(),
                ));
            }
            for _ in 0..live_count {
                entries.push(ManifestEntry::Add {
                    path: take_name(payload, &mut pos)?,
                    max_tx: take_u64(payload, &mut pos)?,
                });
            }
            let dead_count = usize::try_from(take_u32(payload, &mut pos)?).map_err(|_| {
                ContextraError::Serialization("Dead count not representable".into())
            })?;
            if dead_count > payload.len().saturating_sub(pos) / 6 {
                return Err(ContextraError::Serialization(
                    "Dead count exceeds remaining snapshot frame".into(),
                ));
            }
            for _ in 0..dead_count {
                entries.push(ManifestEntry::Remove {
                    path: take_name(payload, &mut pos)?,
                });
            }
            let rollback_count = usize::try_from(take_u32(payload, &mut pos)?).map_err(|_| {
                ContextraError::Serialization("Rollback count not representable".into())
            })?;
            if rollback_count > payload.len().saturating_sub(pos) / 8 {
                return Err(ContextraError::Serialization(
                    "Rollback count exceeds remaining snapshot frame".into(),
                ));
            }
            for _ in 0..rollback_count {
                entries.push(ManifestEntry::RollbackComplete {
                    target_tx: take_u64(payload, &mut pos)?,
                });
            }
            let has_hwm = *take(payload, &mut pos, 1)?
                .first()
                .ok_or_else(|| ContextraError::Serialization("Missing snapshot HWM flag".into()))?;
            match has_hwm {
                0 => {}
                1 => entries.push(ManifestEntry::WalCheckpoint {
                    hmac: take(payload, &mut pos, 32)?.try_into().map_err(|_| {
                        ContextraError::Serialization("Invalid snapshot HWM".into())
                    })?,
                }),
                _ => {
                    return Err(ContextraError::Serialization(
                        "Invalid snapshot HWM flag".into(),
                    ))
                }
            }
        }
        _ => {
            return Err(ContextraError::Serialization(
                format!("Unknown v2 manifest frame tag {tag}").into(),
            ))
        }
    }
    if pos != payload.len() {
        return Err(ContextraError::Serialization(
            "Trailing bytes in v2 manifest frame".into(),
        ));
    }
    Ok(entries)
}

/// Neben-Artefakte eines verschmolzenen V4-Flushes im selben Manifest-Eintrag (`D-69`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FusedFlushArtifacts {
    /// Persistierter `TimeIndex` (`time_index-<seq>.bin`).
    pub time_index_file: Option<String>,
    /// Persistierter Aktor-Zustand (`actor_state-<seq>.bin`).
    pub actor_state_file: Option<String>,
    /// Persistierte Sichtbarkeitstabelle (`vis_table-<seq>.bin`).
    pub vis_table_file: Option<String>,
    /// `CSG2`-Segmente (Vektor, Text, Sichtbarkeit), je Datei `<= max_rewrite_file_bytes`
    /// (`WPS-02`, `store_format` 7 (Historie; aktuell 8), PLAN §3.3).
    pub segments: Vec<SegmentRef>,
    /// HNSW-Snapshots `(covered_slots, filename)`, einer je Collection-Generation (ST-13).
    pub hnsw_snapshots: Vec<(u32, String)>,
}

/// Verweis des Manifests auf eine `CSG2`-Segmentdatei (`WPS-02`, PLAN §3.3).
///
/// `[slot_lo, slot_hi)` ist der Slot-Bereich, für den die Datei gilt; `blake3_prefix` und
/// `len` binden den Verweis an genau diese Datei (Austausch oder Kürzung fällt beim Öffnen auf).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentRef {
    /// Art des Segments.
    pub kind: crate::csg2::Csg2Kind,
    /// Mandant.
    pub tenant: contextra_types::TenantId,
    /// Collection.
    pub col: contextra_types::CatalogColId,
    /// Collection-Generation.
    pub gen: contextra_types::GenerationId,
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

/// Mindestgröße eines kodierten [`SegmentRef`] (feste Felder + 2-Byte-Namenslänge).
const SEGMENT_REF_MIN_LEN: usize = 1 + 8 + 4 + 8 + 4 + 4 + 2 + 8 + 8;

fn encode_segment_refs(refs: &[SegmentRef], out: &mut Vec<u8>) -> Result<()> {
    out.extend_from_slice(&checked_u32_len(refs.len(), "segment refs")?.to_le_bytes());
    for r in refs {
        out.push(r.kind as u8);
        out.extend_from_slice(&r.tenant.as_u64().to_le_bytes());
        out.extend_from_slice(&r.col.as_u32().to_le_bytes());
        out.extend_from_slice(&r.gen.as_u64().to_le_bytes());
        out.extend_from_slice(&r.slot_lo.to_le_bytes());
        out.extend_from_slice(&r.slot_hi.to_le_bytes());
        let b = r.file.as_bytes();
        let len = u16::try_from(b.len())
            .map_err(|_| ContextraError::Serialization("segment name exceeds u16".into()))?;
        out.extend_from_slice(&len.to_le_bytes());
        out.extend_from_slice(b);
        out.extend_from_slice(&r.blake3_prefix);
        out.extend_from_slice(&r.len.to_le_bytes());
    }
    Ok(())
}

fn decode_segment_refs(data: &[u8], pos: &mut usize) -> Result<Vec<SegmentRef>> {
    let count = usize::try_from(take_u32(data, pos)?)
        .map_err(|_| ContextraError::Serialization("segment ref count overflow".into()))?;
    if count > data.len().saturating_sub(*pos) / SEGMENT_REF_MIN_LEN {
        return Err(ContextraError::Serialization(
            "segment ref count exceeds remaining frame".into(),
        ));
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let kind_raw = *take(data, pos, 1)?
            .first()
            .ok_or_else(|| ContextraError::Serialization("truncated segment kind".into()))?;
        let kind = crate::csg2::Csg2Kind::from_u8(kind_raw).ok_or_else(|| {
            ContextraError::Serialization(format!("unknown segment kind {kind_raw}").into())
        })?;
        let tenant = match take_u64(data, pos)? {
            0 => contextra_types::TenantId::SYSTEM,
            raw => contextra_types::TenantId::try_new(raw)?,
        };
        let col = contextra_types::CatalogColId(take_u32(data, pos)?);
        let gen = contextra_types::GenerationId(take_u64(data, pos)?);
        let slot_lo = take_u32(data, pos)?;
        let slot_hi = take_u32(data, pos)?;
        if slot_hi < slot_lo {
            return Err(ContextraError::Serialization(
                "segment ref slot range inverted".into(),
            ));
        }
        let name_len = usize::from(take_u16(data, pos)?);
        let file = std::str::from_utf8(take(data, pos, name_len)?)
            .map_err(|_| ContextraError::Serialization("invalid utf-8 in segment name".into()))?
            .to_owned();
        let blake3_prefix: [u8; 8] = take(data, pos, 8)?
            .try_into()
            .map_err(|_| ContextraError::Serialization("invalid segment blake3 prefix".into()))?;
        let len = take_u64(data, pos)?;
        out.push(SegmentRef {
            kind,
            tenant,
            col,
            gen,
            slot_lo,
            slot_hi,
            file,
            blake3_prefix,
            len,
        });
    }
    Ok(out)
}

/// An entry in the SSTable manifest log.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestEntry {
    /// A new SSTable file was created and fully fsynced.
    Add { path: PathBuf, max_tx: u64 },
    /// An SSTable file was removed or superseded.
    Remove { path: PathBuf },
    /// A transaction rollback operation completed.
    RollbackComplete { target_tx: u64 },
    /// An atomic replacement of multiple input SSTables by a single compacted output SSTable.
    Replace {
        removed: Vec<PathBuf>,
        added: PathBuf,
        added_max_tx: u64,
    },
    /// A WAL high-water-mark entry recording the valid WAL-tail HMAC at flush/checkpoint time.
    WalCheckpoint { hmac: [u8; 32] },
    /// Canonical store format marker (`store_format = 8` ab `WPS-02`, `D-92`).
    StoreFormat { version: u32 },
    /// Checkpoint-Anker vor dem Löschen versiegelter `MFW5`-Segmente (`I-12`, `D-81`).
    WalCheckpointV5(crate::wal::mfw5::WalCheckpoint),
    /// Verschmolzener Flush-Anker (`applied_seq = S`, `D-69`, `V4`).
    FusedFlush {
        applied_seq: contextra_types::CommitSeq,
        sst_files: Vec<PathBuf>,
        artifacts: FusedFlushArtifacts,
    },
}

impl ManifestEntry {
    /// Serializes the entry into binary format with a 4-byte total size prefix and a 4-byte CRC32.
    pub fn to_bytes(&self) -> Result<Vec<u8>> {
        let mut payload = Vec::new();
        match self {
            ManifestEntry::Add { path, max_tx } => {
                payload.push(0u8); // op_tag = 0
                payload.extend_from_slice(&max_tx.to_le_bytes());
                let path_str = path.to_string_lossy();
                let path_bytes = path_str.as_bytes();
                payload
                    .extend_from_slice(&checked_u32_len(path_bytes.len(), "path")?.to_le_bytes());
                payload.extend_from_slice(path_bytes);
            }
            ManifestEntry::Remove { path } => {
                payload.push(1u8); // op_tag = 1
                let path_str = path.to_string_lossy();
                let path_bytes = path_str.as_bytes();
                payload
                    .extend_from_slice(&checked_u32_len(path_bytes.len(), "path")?.to_le_bytes());
                payload.extend_from_slice(path_bytes);
            }
            ManifestEntry::RollbackComplete { target_tx } => {
                payload.push(2u8); // op_tag = 2
                payload.extend_from_slice(&target_tx.to_le_bytes());
            }
            ManifestEntry::Replace {
                removed,
                added,
                added_max_tx,
            } => {
                payload.push(3u8); // op_tag = 3
                payload.extend_from_slice(&added_max_tx.to_le_bytes());
                // Keep the reserved v1 word so callers that still write v1 fixtures remain compatible.
                payload.extend_from_slice(&0u64.to_le_bytes());
                let added_str = added.to_string_lossy();
                let added_bytes = added_str.as_bytes();
                payload.extend_from_slice(
                    &checked_u32_len(added_bytes.len(), "added path")?.to_le_bytes(),
                );
                payload.extend_from_slice(added_bytes);
                payload.extend_from_slice(
                    &checked_u32_len(removed.len(), "removed count")?.to_le_bytes(),
                );
                for p in removed {
                    let p_str = p.to_string_lossy();
                    let p_bytes = p_str.as_bytes();
                    payload.extend_from_slice(
                        &checked_u32_len(p_bytes.len(), "removed path")?.to_le_bytes(),
                    );
                    payload.extend_from_slice(p_bytes);
                }
            }
            ManifestEntry::WalCheckpoint { hmac } => {
                payload.push(4u8); // op_tag = 4
                payload.extend_from_slice(hmac);
            }
            ManifestEntry::StoreFormat { .. }
            | ManifestEntry::WalCheckpointV5(_)
            | ManifestEntry::FusedFlush { .. } => {
                return Err(ContextraError::Serialization(
                    "StoreFormat/WalCheckpointV5/FusedFlush require CMAN v2+ encoding".into(),
                ));
            }
        }

        let entry_len = payload.len().checked_add(4).ok_or_else(|| {
            ContextraError::Serialization("Manifest entry length overflow".into())
        })?;
        let total_payload_size = checked_u32_len(entry_len, "entry")?;
        if total_payload_size > MAX_MANIFEST_ENTRY_SIZE {
            return Err(ContextraError::Serialization(
                format!(
                    "Manifest entry exceeds max size: {} bytes",
                    total_payload_size
                )
                .into(),
            ));
        }

        let crc = crc32fast::hash(&payload);

        let capacity = usize::try_from(total_payload_size)
            .map_err(|_| {
                ContextraError::Serialization("Manifest entry size is not representable".into())
            })?
            .checked_add(4)
            .ok_or_else(|| {
                ContextraError::Serialization("Manifest entry capacity overflow".into())
            })?;
        let mut buf = Vec::with_capacity(capacity);
        buf.extend_from_slice(&total_payload_size.to_le_bytes());
        buf.extend_from_slice(&crc.to_le_bytes());
        buf.extend_from_slice(&payload);

        Ok(buf)
    }

    /// Deserializes a manifest entry from a slice containing `[crc32: u32 LE] [payload...]`.
    #[deny(clippy::indexing_slicing)]
    pub fn from_bytes(data: &[u8]) -> Result<Self> {
        if data.len() < 5 {
            return Err(ContextraError::Serialization(
                "Manifest entry too short".into(),
            ));
        }

        let stored_crc_bytes = data.get(0..4).ok_or_else(|| {
            ContextraError::Serialization("Failed to read stored CRC bytes".into())
        })?;
        let stored_crc = u32::from_le_bytes(
            stored_crc_bytes
                .try_into()
                .map_err(|_| ContextraError::Serialization("Invalid CRC format".into()))?,
        );
        let payload = data
            .get(4..)
            .ok_or_else(|| ContextraError::Serialization("Failed to read payload bytes".into()))?;
        let computed_crc = crc32fast::hash(payload);

        if stored_crc != computed_crc {
            return Err(ContextraError::Serialization(
                format!(
                    "CRC mismatch: stored={:#010x}, computed={:#010x}",
                    stored_crc, computed_crc
                )
                .into(),
            ));
        }

        let op_tag = *payload
            .first()
            .ok_or_else(|| ContextraError::Serialization("Failed to read op_tag".into()))?;
        let remaining = payload.get(1..).ok_or_else(|| {
            ContextraError::Serialization("Failed to read remaining payload".into())
        })?;

        match op_tag {
            0 => {
                // Add
                if remaining.len() < 12 {
                    return Err(ContextraError::Serialization(
                        "Add payload too short".into(),
                    ));
                }
                let max_tx_bytes = remaining.get(0..8).ok_or_else(|| {
                    ContextraError::Serialization("Add max_tx bytes missing".into())
                })?;
                let max_tx =
                    u64::from_le_bytes(max_tx_bytes.try_into().map_err(|_| {
                        ContextraError::Serialization("Invalid max_tx format".into())
                    })?);
                let path_len_bytes = remaining.get(8..12).ok_or_else(|| {
                    ContextraError::Serialization("Add path_len bytes missing".into())
                })?;
                let path_len = u32_len_to_usize(
                    u32::from_le_bytes(path_len_bytes.try_into().map_err(|_| {
                        ContextraError::Serialization("Invalid path_len format".into())
                    })?),
                    "path length",
                )?;
                let expected_len = 12usize.checked_add(path_len).ok_or_else(|| {
                    ContextraError::Serialization("Add path length overflow".into())
                })?;
                if remaining.len() != expected_len {
                    return Err(ContextraError::Serialization(format!(
                        "Add payload length mismatch or trailing unparsed bytes: expected {}, got {}",
                        expected_len,
                        remaining.len()
                    ).into()));
                }
                let path_bytes = remaining.get(12..expected_len).ok_or_else(|| {
                    ContextraError::Serialization("Add path bytes missing".into())
                })?;
                let path_str = std::str::from_utf8(path_bytes).map_err(|e| {
                    ContextraError::Serialization(format!("Invalid path UTF-8: {}", e).into())
                })?;
                Ok(ManifestEntry::Add {
                    path: PathBuf::from(path_str),
                    max_tx,
                })
            }
            1 => {
                // Remove
                if remaining.len() < 4 {
                    return Err(ContextraError::Serialization(
                        "Remove payload too short".into(),
                    ));
                }
                let path_len_bytes = remaining.get(0..4).ok_or_else(|| {
                    ContextraError::Serialization("Remove path_len bytes missing".into())
                })?;
                let path_len = u32_len_to_usize(
                    u32::from_le_bytes(path_len_bytes.try_into().map_err(|_| {
                        ContextraError::Serialization("Invalid path_len format".into())
                    })?),
                    "path length",
                )?;
                let expected_len = 4usize.checked_add(path_len).ok_or_else(|| {
                    ContextraError::Serialization("Remove path length overflow".into())
                })?;
                if remaining.len() != expected_len {
                    return Err(ContextraError::Serialization(format!(
                        "Remove payload length mismatch or trailing unparsed bytes: expected {}, got {}",
                        expected_len,
                        remaining.len()
                    ).into()));
                }
                let path_bytes = remaining.get(4..expected_len).ok_or_else(|| {
                    ContextraError::Serialization("Remove path bytes missing".into())
                })?;
                let path_str = std::str::from_utf8(path_bytes).map_err(|e| {
                    ContextraError::Serialization(format!("Invalid path UTF-8: {}", e).into())
                })?;
                Ok(ManifestEntry::Remove {
                    path: PathBuf::from(path_str),
                })
            }
            2 => {
                // RollbackComplete
                if remaining.len() != 8 {
                    return Err(ContextraError::Serialization(
                        format!(
                            "RollbackComplete payload length mismatch: expected 8, got {}",
                            remaining.len()
                        )
                        .into(),
                    ));
                }
                let target_tx_bytes = remaining.get(0..8).ok_or_else(|| {
                    ContextraError::Serialization("target_tx bytes missing".into())
                })?;
                let target_tx = u64::from_le_bytes(target_tx_bytes.try_into().map_err(|_| {
                    ContextraError::Serialization("Invalid target_tx format".into())
                })?);
                Ok(ManifestEntry::RollbackComplete { target_tx })
            }
            3 => {
                // Replace
                if remaining.len() < 24 {
                    return Err(ContextraError::Serialization(
                        "Replace payload header too short".into(),
                    ));
                }
                let added_max_tx_bytes = remaining.get(0..8).ok_or_else(|| {
                    ContextraError::Serialization("added_max_tx bytes missing".into())
                })?;
                let added_max_tx =
                    u64::from_le_bytes(added_max_tx_bytes.try_into().map_err(|_| {
                        ContextraError::Serialization("Invalid added_max_tx format".into())
                    })?);
                // v1 persisted a reserved rank field; consume it for compatibility, then discard it.
                remaining.get(8..16).ok_or_else(|| {
                    ContextraError::Serialization("reserved rank bytes missing".into())
                })?;
                let added_path_len_bytes = remaining.get(16..20).ok_or_else(|| {
                    ContextraError::Serialization("added_path_len bytes missing".into())
                })?;
                let added_path_len = u32_len_to_usize(
                    u32::from_le_bytes(added_path_len_bytes.try_into().map_err(|_| {
                        ContextraError::Serialization("Invalid added_path_len format".into())
                    })?),
                    "added path length",
                )?;
                let mut offset = 20usize;
                let added_path_end = offset.checked_add(added_path_len).ok_or_else(|| {
                    ContextraError::Serialization("Replace added path length overflow".into())
                })?;
                if remaining.len() < added_path_end {
                    return Err(ContextraError::Serialization(
                        "Replace added path data truncated".into(),
                    ));
                }
                let added_path_bytes = remaining.get(offset..added_path_end).ok_or_else(|| {
                    ContextraError::Serialization("added_path bytes missing".into())
                })?;
                let added_str = std::str::from_utf8(added_path_bytes).map_err(|e| {
                    ContextraError::Serialization(format!("Invalid added path UTF-8: {}", e).into())
                })?;
                let added = PathBuf::from(added_str);
                offset = added_path_end;

                let count_end = offset.checked_add(4).ok_or_else(|| {
                    ContextraError::Serialization("Replace removed count offset overflow".into())
                })?;
                if remaining.len() < count_end {
                    return Err(ContextraError::Serialization(
                        "Replace removed count truncated".into(),
                    ));
                }
                let removed_count_bytes = remaining.get(offset..count_end).ok_or_else(|| {
                    ContextraError::Serialization("removed_count bytes missing".into())
                })?;
                let removed_count = u32_len_to_usize(
                    u32::from_le_bytes(removed_count_bytes.try_into().map_err(|_| {
                        ContextraError::Serialization("Invalid removed_count format".into())
                    })?),
                    "removed count",
                )?;
                offset = count_end;

                let max_possible_removed = remaining.get(offset..).map_or(0, |r| r.len() / 4);
                if removed_count > max_possible_removed {
                    return Err(ContextraError::Serialization(
                        format!(
                            "Invalid removed_count {} exceeds remaining buffer capacity {}",
                            removed_count, max_possible_removed
                        )
                        .into(),
                    ));
                }

                let mut removed = Vec::with_capacity(removed_count);
                for _ in 0..removed_count {
                    let length_end = offset.checked_add(4).ok_or_else(|| {
                        ContextraError::Serialization(
                            "Replace removed length offset overflow".into(),
                        )
                    })?;
                    if remaining.len() < length_end {
                        return Err(ContextraError::Serialization(
                            "Replace removed path length truncated".into(),
                        ));
                    }
                    let r_len_bytes = remaining.get(offset..length_end).ok_or_else(|| {
                        ContextraError::Serialization("r_len bytes missing".into())
                    })?;
                    let r_len = u32_len_to_usize(
                        u32::from_le_bytes(r_len_bytes.try_into().map_err(|_| {
                            ContextraError::Serialization("Invalid r_len format".into())
                        })?),
                        "removed path length",
                    )?;
                    offset = length_end;
                    let r_end = offset.checked_add(r_len).ok_or_else(|| {
                        ContextraError::Serialization("Replace removed path length overflow".into())
                    })?;
                    if remaining.len() < r_end {
                        return Err(ContextraError::Serialization(
                            "Replace removed path data truncated".into(),
                        ));
                    }
                    let r_bytes = remaining.get(offset..r_end).ok_or_else(|| {
                        ContextraError::Serialization("r_path bytes missing".into())
                    })?;
                    let r_str = std::str::from_utf8(r_bytes).map_err(|e| {
                        ContextraError::Serialization(
                            format!("Invalid removed path UTF-8: {}", e).into(),
                        )
                    })?;
                    removed.push(PathBuf::from(r_str));
                    offset = r_end;
                }

                if offset != remaining.len() {
                    return Err(ContextraError::Serialization(
                        format!(
                            "Replace payload trailing unparsed bytes: consumed {}, total {}",
                            offset,
                            remaining.len()
                        )
                        .into(),
                    ));
                }

                Ok(ManifestEntry::Replace {
                    removed,
                    added,
                    added_max_tx,
                })
            }
            4 => {
                // WalCheckpoint
                if remaining.len() != 32 {
                    return Err(ContextraError::Serialization(
                        format!(
                            "WalCheckpoint payload length mismatch: expected 32, got {}",
                            remaining.len()
                        )
                        .into(),
                    ));
                }
                let hmac_bytes = remaining.get(0..32).ok_or_else(|| {
                    ContextraError::Serialization("WalCheckpoint hmac bytes missing".into())
                })?;
                let hmac: [u8; 32] = hmac_bytes
                    .try_into()
                    .map_err(|_| ContextraError::Serialization("Invalid hmac format".into()))?;
                Ok(ManifestEntry::WalCheckpoint { hmac })
            }
            _ => Err(ContextraError::Serialization(
                format!("Unknown Manifest op tag: {}", op_tag).into(),
            )),
        }
    }
}
