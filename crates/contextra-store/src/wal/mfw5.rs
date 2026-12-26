//! Einheitliches Batch-WAL-Format `MFW5` Version 2 (`SPEC §6.3`, `I-1`, `I-WAL-1`, `I-9`..`I-14`, `D-81`, `D-92`, `D-96`).
//!
//! Datei-Header (24 B):
//! `"MFW5" | ver:u8 (2) | flags:u8 | rsv:u16le (0) | first_seq:u64le | hdr_crc:u32le | seg_id:u32le`
//!
//! Frame-Kopf (20 B, auch bei Verschlüsselung im Klartext):
//! `sync:u32le (0xC7F5_A5C7) | len:u32le | durable_to:u64le | head_crc:u32le`
//! mit `head_crc` über die 16 Byte davor, `seg_id` und Frame-Offset.
//!
//! Danach unverschlüsselt (`flags & 0x01 == 0`):
//! `crc32:u32le | payload[len] | end:u32le (!len)`
//!
//! oder verschlüsselt (`flags & 0x01 == 1`):
//! `nonce[12] | ct[len] | tag[16] | end:u32le (!len)`
//! mit `nonce = boot_random[8] || frame_counter_u32le[4]` (`I-13`) und
//! `aad = seg_id:u32le || frame_offset:u64le || prev_tag:[u8; 16] || durable_to:u64le`.
//!
//! # Bestätigte Grenze (`B-551`)
//!
//! Ein Gruppencommit ist ein `write` und ein `fsync`. Fällt der Strom dazwischen, überlebt eine
//! beliebige Teilmenge der Sektoren, und ein gültiger Frame kann hinter einem abgerissenen
//! stehen. `durable_to` ist das Ende des letzten Frames, den ein `fsync` vor diesem
//! Schreibvorgang bestätigt hat; die Füllung bis zur nächsten Seite zählt zur neuen Gruppe. Im
//! ersten Schreibvorgang eines Segments ist es 0, denn der Datei-Header gehört dazu.
//!
//! Steht an einer Stelle kein gültiger Frame, gilt:
//!
//! | Befund | Folge |
//! | --- | --- |
//! | Ein späterer Frame-Kopf nennt eine Grenze dahinter, das Segment ist versiegelt oder das `MANIFEST` bezeugt die Stelle ([`SegmentFacts`]) | bestätigte Daten beschädigt: `WalCorruption`, nichts wird verändert |
//! | Nur der Anfang eines Frames, dahinter nichts | abgebrochener Schreibvorgang: kürzen und zählen (`D-183`) |
//! | Alles andere | letzte, womöglich bestätigte Gruppe: [`WalTailPolicy`] |
//!
//! **Grenzen:** Schaden an der letzten bestätigten Gruppe ist nicht von einem abgerissenen
//! Schreibvorgang zu unterscheiden. Fehlt ihr Ende oder steht dort nur noch Null, sieht sie aus
//! wie nie fertig geschrieben und wird gekürzt und gezählt. Beides erkennt nur ein Zeuge
//! außerhalb des Segments.

use crate::io_seam::{parent_dir, temp_path_for, DurableRewrite, IoWriteCategory, RewriteTarget};
use bytes::Bytes;
use contextra_crypto::KeyManager;
use contextra_ports::{Clock, DurableBatch, WalOp};
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, DocKey, DurabilityMode, GenerationId,
    Result, TenantId, WalTailAmbiguousDetail,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// 4-Byte-Dateikopf für `MFW5`.
pub const MFW5_MAGIC: &[u8; 4] = b"MFW5";
/// Aktuelle Header-Version innerhalb `MFW5`.
pub const MFW5_FORMAT_VERSION: u8 = 2;
/// Flag für AES-256-GCM-SIV-verkettete Frames (`SPEC §6.3`).
pub const MFW5_FLAG_ENCRYPTED: u8 = 0x01;
/// Flag für HKDF-abgeleiteten Domänenschlüssel (`Domain::Wal`, `B-304`, `D-229`).
/// Nur zusammen mit [`MFW5_FLAG_ENCRYPTED`] gültig (`0x03`).
pub const MFW5_FLAG_DERIVED_WAL_KEY: u8 = 0x02;
/// Exakte Header-Größe in Bytes.
pub const MFW5_HEADER_LEN: usize = 24;
/// Frame-Sync-Marker (`SPEC §6.3`).
pub const MFW5_FRAME_SYNC: u32 = 0xC7F5_A5C7;
/// Im Modus `Synced` beginnt jeder Schreibvorgang auf einer Vielfachen davon (`INV-LOG-1`):
/// Ein `fdatasync` schreibt so keine Seite mit bestätigten Frames neu (`B-584`).
pub(crate) const MFW5_WRITE_ALIGN: u64 = 4096;
/// Maximale Nutzlastgröße je `MFW5`-Frame (64 MiB; begrenzt Streaming-Puffer `I-9`).
pub const MAX_MFW5_PAYLOAD_LEN: usize = crate::limits::MAX_FRAME_PAYLOAD;
/// Größe des Streaming-Lesepuffers (`I-9`: 1 MiB).
pub const STREAM_READ_CHUNK_BYTES: usize = 1024 * 1024;
/// Schwelle für sofortigen Single-Thread-WAL-Replay ohne Batch-Pipeline (`B-547`, `D-208`).
pub const INSTANT_REPLAY_FRAME_LIMIT: u64 = 2_000;
/// Zielgröße eines Replay-Stapels für parallele Vorbereitung bei sequenziellem Apply (`B-547`).
pub const REPLAY_BATCH_FRAMES: usize = 256;
/// Byte-Obergrenze eines Replay-Stapels (`B-523`): verhindert, dass große Werte
/// (z. B. 256 × 256 KiB = 64 MiB) die RSS-Schranke beim Replay sprengen.
pub const REPLAY_BATCH_MAX_BYTES: usize = 8 * 1024 * 1024;
/// Profilabhängige Obergrenze für noch nicht geflushte Commit-Bytes (`B-547`, `B-584`).
///
/// Die Wiederanlaufzeit wächst mit den nachzuspielenden Bytes, nicht mit der Zahl der Frames:
/// Eine Frame-Grenze zählte bei Einzel-Commits 16-mal so früh wie bei Gruppen zu 16.
pub const fn wal_checkpoint_max_bytes(profile: contextra_types::DeploymentProfile) -> u64 {
    const MIB: u64 = 1024 * 1024;
    match profile {
        contextra_types::DeploymentProfile::Micro => 8 * MIB,
        contextra_types::DeploymentProfile::Edge => 16 * MIB,
        contextra_types::DeploymentProfile::Standard
        | contextra_types::DeploymentProfile::Regulated => 32 * MIB,
    }
}

/// Politik für ein mehrdeutiges WAL-Ende (`D-81`, `D-91`, `D-96`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WalTailPolicy {
    /// Rohbytes nach `wal.quarantine/<seg>-<off>.bin` retten, kürzen und in `OpenReport.wal_tail_loss` ausweisen.
    /// Ein schon belegter Name erhält eine laufende Nummer.
    #[default]
    Quarantine,
    /// Fail-stop mit `ContextraError::WalTailAmbiguous` ohne Dateiänderung.
    Fail,
}

/// Verlustbericht über ein abgeschnittenes `Ambiguous`-WAL-Ende (`D-81`, `D-96`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalTailLossReport {
    /// Betroffene Segment-ID.
    pub segment: u32,
    /// Byte-Offset, ab dem das Segmentende verworfen wurde.
    pub offset: u64,
    /// Anzahl gesicherter Rohbytes.
    pub bytes: usize,
    /// Pfad zur gesicherten Quarantäne-Datei unter `wal.quarantine/`.
    pub quarantine_path: PathBuf,
}

/// Strukturierter Öffnungs- und WAL-Recovery-Bericht (`SPEC §6.3`, `D-81`, `D-96`, `I-10`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenReport {
    /// Gesetzter Hinweis bei abgeschnittenem `Ambiguous`-WAL-Ende unter `WalTailPolicy::Quarantine`.
    pub wal_tail_loss: Option<WalTailLossReport>,
    /// Verworfene WAL-Enden (`I-10`): abgerissene ebenso wie die in `wal_tail_loss` gemeldeten.
    pub wal_torn_tail_total: u64,
    /// `true`, wenn im `Buffered`-Modus ein Verlust festgestellt wurde.
    pub recovered_with_loss: bool,
    /// Anzahl beim Start erfolgreich eingespielter `MFW5`-Frames.
    pub frames_replayed: u64,
    /// Nach Recovery erreichte sichtbare `CommitSeq`.
    pub visible_seq: CommitSeq,
    /// Anzahl beim Start gelesener `CSG2`-Segmente (WPS-03); 0 ohne Restore.
    pub segments_loaded: u64,
    /// Beim Start entfernte verwaiste abgeleitete Dateien (WPS-05, §3.1).
    pub orphan_derived_deleted: u64,
    /// Beim Start entfernte WAL-Segmente unter dem Checkpoint (Rest eines Absturzes zwischen
    /// Manifest und Unlink, `I-STO-7`).
    pub stale_wal_deleted: u64,
    /// Dateien in `quarantine/` und `wal.quarantine/` beim Start. Sie bleiben liegen und
    /// blockieren `Sealed` bis zum Fristablauf (`D-91`).
    pub quarantine_files: u64,
    /// Aufräumschritte beim Öffnen, die fehlschlugen (`B-41a`, `D-182`). Das Öffnen bleibt
    /// erfolgreich; die Dateien bleiben liegen und werden beim nächsten Öffnen erneut versucht.
    pub cleanup_failed_total: u64,
    /// `sync_dir`-Fehler beim Aufräumen veralteter WAL-Segmente (`B-55c`).
    pub sync_dir_failed_total: u64,
    /// Anzahl gelieferter Replay-Stapel (`B-547`).
    pub batches_replayed: u64,
    /// Reine Dekodierzeit beim WAL-Replay in Nanosekunden (`B-547`).
    pub decode_elapsed_ns: u64,
    /// Beim Öffnen übersprungene fehlende oder defekte abgeleitete `CSG2`-Segmente (S-01, Fail-soft).
    pub derived_segments_degraded_total: u64,
    /// Beim Öffnen konservativ nach `orphan/` verschobene unbekannte abgeleitete Dateien (S-01).
    pub orphan_derived_quarantined: u64,
    /// Anzahl `ReplacedSyncOpen`-Fehler beim Öffnen (`B-55c`).
    pub replaced_sync_open_total: u64,
    /// Beim Öffnen nach dem WAL-Replay eingesammelte verwaiste Dokument-DEKs (`D-229` §3).
    pub orphan_deks_collected: u64,
}

impl Default for OpenReport {
    fn default() -> Self {
        Self {
            wal_tail_loss: None,
            wal_torn_tail_total: 0,
            recovered_with_loss: false,
            frames_replayed: 0,
            visible_seq: CommitSeq::ZERO,
            segments_loaded: 0,
            orphan_derived_deleted: 0,
            stale_wal_deleted: 0,
            quarantine_files: 0,
            cleanup_failed_total: 0,
            sync_dir_failed_total: 0,
            batches_replayed: 0,
            decode_elapsed_ns: 0,
            derived_segments_degraded_total: 0,
            orphan_derived_quarantined: 0,
            replaced_sync_open_total: 0,
            orphan_deks_collected: 0,
        }
    }
}

/// Checkpoint-Anker vor dem Löschen versiegelter WAL-Segmente (`I-12`, `D-81`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WalCheckpoint {
    /// Kleinste noch nötige WAL-Segment-ID beim Replay.
    pub min_replay_seg_id: u32,
    /// Start-Byte-Offset im ersten zu replienden Segment (`>= MFW5_HEADER_LEN` oder `0`).
    pub min_replay_offset: u64,
    /// AEAD-Anker-Tag (`[0u8; 16]` im Klartext) vor bzw. bis zu diesem Schnitt.
    pub anchor_tag: [u8; 16],
    /// Höchste persistierte Commit-Sequenz der versiegelten Segmente (`retired_hwm_seq`).
    pub retired_hwm_seq: CommitSeq,
}

/// Dekodierter `MFW5`-Datei-Header (24 B).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mfw5Header {
    pub version: u8,
    pub flags: u8,
    pub first_seq: CommitSeq,
    pub seg_id: u32,
}

impl Mfw5Header {
    /// Prüft, ob das Segment AES-256-GCM-SIV-verschlüsselt ist.
    pub const fn is_encrypted(self) -> bool {
        (self.flags & MFW5_FLAG_ENCRYPTED) != 0
    }

    /// Prüft, ob das Segment den abgeleiteten WAL-Domänenschlüssel (`Domain::Wal`) nutzt (`B-304`).
    pub const fn uses_derived_wal_key(self) -> bool {
        (self.flags & MFW5_FLAG_DERIVED_WAL_KEY) != 0
    }

    /// Serialisiert den 24-Byte-Header inklusive `hdr_crc`.
    pub fn encode(self) -> [u8; MFW5_HEADER_LEN] {
        let mut buf = [0u8; MFW5_HEADER_LEN];
        buf[0..4].copy_from_slice(MFW5_MAGIC);
        buf[4] = self.version;
        buf[5] = self.flags;
        // buf[6..8] reserved = 0
        buf[8..16].copy_from_slice(&self.first_seq.as_u64().to_le_bytes());
        buf[20..24].copy_from_slice(&self.seg_id.to_le_bytes());
        let crc = header_crc(&buf);
        buf[16..20].copy_from_slice(&crc.to_le_bytes());
        buf
    }

    /// Dekodiert einen 24-Byte-Header fail-closed und lehnt Legacy-Formate `MFW2`/`3`/`4` ab (`D-92`).
    pub fn decode(bytes: &[u8]) -> Result<Self> {
        Self::reject_other_versions(bytes)?;
        let buf: [u8; MFW5_HEADER_LEN] = bytes
            .get(..MFW5_HEADER_LEN)
            .and_then(|s| s.first_chunk().copied())
            .ok_or_else(|| ContextraError::wal_corruption(0, "MFW5 WAL header truncated"))?;
        if &buf[0..4] != MFW5_MAGIC {
            return Err(ContextraError::wal_corruption(
                0,
                "invalid WAL header magic (expected MFW5)",
            ));
        }
        let ver = buf[4];
        if ver != MFW5_FORMAT_VERSION {
            return Err(ContextraError::UnsupportedStoreVersion {
                found: format!("MFW5 ver={ver}").into_boxed_str(),
            });
        }
        let flags = buf[5];
        let known_flags = MFW5_FLAG_ENCRYPTED | MFW5_FLAG_DERIVED_WAL_KEY;
        if (flags & !known_flags) != 0 {
            return Err(ContextraError::wal_corruption(
                5,
                format!("unknown MFW5 header flags: {flags:#x}"),
            ));
        }
        if (flags & MFW5_FLAG_DERIVED_WAL_KEY) != 0 && (flags & MFW5_FLAG_ENCRYPTED) == 0 {
            return Err(ContextraError::wal_corruption(
                5,
                format!("invalid MFW5 header flags (derived key without encrypted): {flags:#x}"),
            ));
        }
        let rsv = u16::from_le_bytes([buf[6], buf[7]]);
        if rsv != 0 {
            return Err(ContextraError::wal_corruption(
                6,
                format!("non-zero reserved field in MFW5 header: {rsv:#x}"),
            ));
        }
        let stored_crc = u32::from_le_bytes([buf[16], buf[17], buf[18], buf[19]]);
        let expected_crc = header_crc(&buf);
        if stored_crc != expected_crc {
            return Err(ContextraError::wal_corruption(
                16,
                "MFW5 header CRC mismatch",
            ));
        }
        let first_seq = CommitSeq::from_wire(u64::from_le_bytes(
            buf[8..16]
                .try_into()
                .map_err(|_| ContextraError::wal_corruption(8, "invalid first_seq bytes"))?,
        ));
        let seg_id = u32::from_le_bytes([buf[20], buf[21], buf[22], buf[23]]);
        Ok(Self {
            version: ver,
            flags,
            first_seq,
            seg_id,
        })
    }
}

impl Mfw5Header {
    /// Lehnt `MFW2` bis `MFW4` und jede andere `MFW5`-Version ab. Ein abgerissener Header
    /// (Version noch 0) ist kein fremdes Format.
    fn reject_other_versions(bytes: &[u8]) -> Result<()> {
        let found = match bytes {
            [b'M', b'F', b'W', old @ b'2'..=b'4', ..] => format!("WAL MFW{}", char::from(*old)),
            [b'M', b'F', b'W', b'5', ver, ..] if *ver != 0 && *ver != MFW5_FORMAT_VERSION => {
                format!("MFW5 ver={ver}")
            }
            _ => return Ok(()),
        };
        Err(ContextraError::UnsupportedStoreVersion {
            found: found.into_boxed_str(),
        })
    }
}

fn header_crc(buf: &[u8; MFW5_HEADER_LEN]) -> u32 {
    let mut h = crc32fast::Hasher::new();
    h.update(&buf[0..16]);
    h.update(&buf[20..24]);
    h.finalize()
}

/// Leitet den WAL-Domänenschlüssel (`Domain::Wal`) aus dem Store-DEK ab (`B-304`, `D-229`).
pub fn derive_wal_key(km: &KeyManager) -> Result<KeyManager> {
    Ok(km.domain_key(contextra_crypto::Domain::Wal)?)
}

/// Kodiert den unverschlüsselten Payload `[commit_seq | commit_unix_ms | op_count | ops..]`.
pub fn encode_batch_payload(batch: &DurableBatch) -> Result<Vec<u8>> {
    let op_count = u32::try_from(batch.ops.len())
        .map_err(|_| ContextraError::invalid_input("MFW5 op_count exceeds u32"))?;
    let mut out = Vec::with_capacity(32 + batch.ops.len() * 32);
    out.extend_from_slice(&batch.commit_seq.as_u64().to_le_bytes());
    out.extend_from_slice(&batch.commit_unix_ms.to_le_bytes());
    out.extend_from_slice(&op_count.to_le_bytes());

    for op in &batch.ops {
        match op {
            WalOp::PutRecord {
                tenant,
                col,
                gen,
                slot,
                record_bytes,
            } => {
                out.push(0x01);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
                out.extend_from_slice(&col.as_u32().to_le_bytes());
                out.extend_from_slice(&gen.as_u64().to_le_bytes());
                out.extend_from_slice(&slot.as_u32().to_le_bytes());
                write_bytes_u32(&mut out, record_bytes)?;
            }
            WalOp::PutVector {
                tenant,
                col,
                slot,
                dim,
                values,
            } => {
                let count = u32::try_from(values.len()).map_err(|_| {
                    ContextraError::invalid_input("PutVector value count exceeds u32")
                })?;
                out.push(0x02);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
                out.extend_from_slice(&col.as_u32().to_le_bytes());
                out.extend_from_slice(&slot.as_u32().to_le_bytes());
                out.extend_from_slice(&dim.to_le_bytes());
                out.extend_from_slice(&count.to_le_bytes());
                for &v in values {
                    out.extend_from_slice(&v.to_le_bytes());
                }
            }
            WalOp::Retire {
                tenant,
                col,
                gen,
                slot,
            } => {
                out.push(0x03);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
                out.extend_from_slice(&col.as_u32().to_le_bytes());
                out.extend_from_slice(&gen.as_u64().to_le_bytes());
                out.extend_from_slice(&slot.as_u32().to_le_bytes());
            }
            WalOp::PutManifest {
                tenant,
                col,
                expected_version,
                doc_key,
                manifest_bytes,
            } => {
                out.push(0x04);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
                out.extend_from_slice(&col.as_u32().to_le_bytes());
                match expected_version {
                    Some(v) => {
                        out.push(1);
                        out.extend_from_slice(&v.to_le_bytes());
                    }
                    None => {
                        out.push(0);
                        out.extend_from_slice(&0u64.to_le_bytes());
                    }
                }
                let dk = doc_key.as_bytes();
                let dk_len = u16::try_from(dk.len()).map_err(|_| {
                    ContextraError::invalid_input("PutManifest doc_key exceeds u16")
                })?;
                out.extend_from_slice(&dk_len.to_le_bytes());
                out.extend_from_slice(dk);
                write_bytes_u32(&mut out, manifest_bytes)?;
            }
            WalOp::KvPut { key, value } => {
                out.push(0x05);
                write_bytes_u32(&mut out, key)?;
                write_bytes_u32(&mut out, value)?;
            }
            WalOp::KvDelete { key } => {
                out.push(0x06);
                write_bytes_u32(&mut out, key)?;
            }
            WalOp::PutSealedVector {
                tenant,
                col,
                slot,
                dim,
                sealed_bytes,
            } => {
                out.push(0x07);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
                out.extend_from_slice(&col.as_u32().to_le_bytes());
                out.extend_from_slice(&slot.as_u32().to_le_bytes());
                out.extend_from_slice(&dim.to_le_bytes());
                write_bytes_u32(&mut out, sealed_bytes)?;
            }
            WalOp::DropCollection { tenant, col } => {
                out.push(0x08);
                out.extend_from_slice(&tenant.as_u64().to_le_bytes());
                out.extend_from_slice(&col.as_u32().to_le_bytes());
            }
        }
    }

    if out.len() > MAX_MFW5_PAYLOAD_LEN {
        return Err(ContextraError::InvalidInput(
            format!(
                "MFW5 frame payload ({}) exceeds MAX_MFW5_PAYLOAD_LEN ({MAX_MFW5_PAYLOAD_LEN})",
                out.len()
            )
            .into(),
        ));
    }
    Ok(out)
}

/// Dekodiert den entschlüsselten Payload in `(CommitSeq, commit_unix_ms, Vec<WalOp>)`.
pub fn decode_batch_payload(data: &[u8], frame_offset: u64) -> Result<DurableBatch> {
    let mut cur = PayloadCursor::new(data, frame_offset);
    let commit_seq = CommitSeq::from_wire(cur.read_u64_le()?);
    let commit_unix_ms = cur.read_u64_le()?;
    let op_count = usize::try_from(cur.read_u32_le()?)
        .map_err(|_| ContextraError::wal_corruption(frame_offset, "MFW5 op_count exceeds usize"))?;
    let mut ops = Vec::with_capacity(op_count.min(4096));

    for _ in 0..op_count {
        let tag = cur.read_u8()?;
        let op = match tag {
            0x01 => {
                let tenant = TenantId(cur.read_u64_le()?);
                let col = CatalogColId(cur.read_u32_le()?);
                let gen = GenerationId(cur.read_u64_le()?);
                let slot = ChunkSlot(cur.read_u32_le()?);
                let record_bytes = Bytes::copy_from_slice(cur.read_bytes_u32()?);
                WalOp::PutRecord {
                    tenant,
                    col,
                    gen,
                    slot,
                    record_bytes,
                }
            }
            0x02 => {
                let tenant = TenantId(cur.read_u64_le()?);
                let col = CatalogColId(cur.read_u32_le()?);
                let slot = ChunkSlot(cur.read_u32_le()?);
                let dim = cur.read_u32_le()?;
                let count = usize::try_from(cur.read_u32_le()?).map_err(|_| {
                    ContextraError::wal_corruption(frame_offset, "PutVector count exceeds usize")
                })?;
                let byte_len = count.checked_mul(4).ok_or_else(|| {
                    ContextraError::wal_corruption(frame_offset, "PutVector byte size overflow")
                })?;
                let raw = cur.read_exact(byte_len)?;
                let mut values = Vec::with_capacity(count);
                for ch in raw.chunks_exact(4) {
                    let arr: [u8; 4] = ch.try_into().map_err(|_| {
                        ContextraError::wal_corruption(frame_offset, "PutVector alignment")
                    })?;
                    values.push(f32::from_le_bytes(arr));
                }
                WalOp::PutVector {
                    tenant,
                    col,
                    slot,
                    dim,
                    values,
                }
            }
            0x03 => {
                let tenant = TenantId(cur.read_u64_le()?);
                let col = CatalogColId(cur.read_u32_le()?);
                let gen = GenerationId(cur.read_u64_le()?);
                let slot = ChunkSlot(cur.read_u32_le()?);
                WalOp::Retire {
                    tenant,
                    col,
                    gen,
                    slot,
                }
            }
            0x04 => {
                let tenant = TenantId(cur.read_u64_le()?);
                let col = CatalogColId(cur.read_u32_le()?);
                let has_expected = cur.read_u8()?;
                let expected_raw = cur.read_u64_le()?;
                let expected_version = match has_expected {
                    0 => None,
                    1 => Some(expected_raw),
                    other => {
                        return Err(ContextraError::wal_corruption(
                            frame_offset,
                            format!("invalid PutManifest has_expected byte: {other}"),
                        ));
                    }
                };
                let dk_len = usize::from(cur.read_u16_le()?);
                let dk_slice = cur.read_exact(dk_len)?;
                let doc_key = DocKey::try_new(dk_slice.to_vec()).map_err(|e| {
                    ContextraError::wal_corruption(
                        frame_offset,
                        format!("invalid DocKey in MFW5: {e}"),
                    )
                })?;
                let manifest_bytes = Bytes::copy_from_slice(cur.read_bytes_u32()?);
                WalOp::PutManifest {
                    tenant,
                    col,
                    expected_version,
                    doc_key,
                    manifest_bytes,
                }
            }
            0x05 => {
                let key = Bytes::copy_from_slice(cur.read_bytes_u32()?);
                let value = Bytes::copy_from_slice(cur.read_bytes_u32()?);
                WalOp::KvPut { key, value }
            }
            0x06 => {
                let key = Bytes::copy_from_slice(cur.read_bytes_u32()?);
                WalOp::KvDelete { key }
            }
            0x07 => {
                let tenant = TenantId(cur.read_u64_le()?);
                let col = CatalogColId(cur.read_u32_le()?);
                let slot = ChunkSlot(cur.read_u32_le()?);
                let dim = cur.read_u32_le()?;
                let sealed_bytes = Bytes::copy_from_slice(cur.read_bytes_u32()?);
                WalOp::PutSealedVector {
                    tenant,
                    col,
                    slot,
                    dim,
                    sealed_bytes,
                }
            }
            0x08 => {
                let tenant = TenantId(cur.read_u64_le()?);
                let col = CatalogColId(cur.read_u32_le()?);
                WalOp::DropCollection { tenant, col }
            }
            other => {
                return Err(ContextraError::wal_corruption(
                    frame_offset,
                    format!("unknown MFW5 op tag {other:#x}"),
                ));
            }
        };
        ops.push(op);
    }

    if !cur.is_eof() {
        return Err(ContextraError::wal_corruption(
            frame_offset,
            "trailing bytes in MFW5 frame payload",
        ));
    }

    let applied_bytes = u64::try_from(data.len()).unwrap_or(u64::MAX);
    Ok(DurableBatch {
        commit_seq,
        commit_unix_ms,
        ops,
        applied_bytes,
    })
}

/// Wo ein Frame liegt und was bei seinem Schreiben schon dauerhaft war.
#[derive(Debug, Clone, Copy)]
pub struct FrameSite<'a> {
    pub seg_id: u32,
    /// Anfang des Frames in der Segmentdatei.
    pub offset: u64,
    /// Alles vor diesem Offset war mit `fsync` bestätigt, bevor der Frame geschrieben wurde
    /// (`B-551`): das Ende des letzten bestätigten Frames, 0 im ersten Schreibvorgang.
    pub durable_to: u64,
    /// Tag des Frames davor.
    pub prev_tag: &'a [u8; 16],
}

impl<'a> FrameSite<'a> {
    /// Frame direkt hinter dem bestätigten Bestand, ohne Füllung davor.
    pub const fn after_confirmed(seg_id: u32, offset: u64, prev_tag: &'a [u8; 16]) -> Self {
        Self {
            seg_id,
            offset,
            durable_to: offset,
            prev_tag,
        }
    }
}

/// AAD eines Frames: `seg_id | offset | prev_tag | durable_to`.
fn build_frame_aad(site: FrameSite<'_>) -> [u8; 36] {
    let mut aad = [0u8; 36];
    aad[0..4].copy_from_slice(&site.seg_id.to_le_bytes());
    aad[4..12].copy_from_slice(&site.offset.to_le_bytes());
    aad[12..28].copy_from_slice(site.prev_tag);
    aad[28..36].copy_from_slice(&site.durable_to.to_le_bytes());
    aad
}

/// Länge des Frame-Kopfs, siehe Moduldoku.
const FRAME_HEAD_LEN: usize = 20;

/// Unversehrter Frame-Kopf.
///
/// Er beweist `durable_to` für sich allein, auch wenn der Rest des Frames beschädigt oder ohne
/// den Tag des Vorgängers nicht zu entschlüsseln ist: Geschrieben wurde er erst nach dem
/// `fsync`, auf den er sich beruft. Die CRC bindet Segment und Offset, damit Bytes in einer
/// Payload oder ein verirrter Sektor nicht als Kopf gelten.
#[derive(Debug, Clone, Copy)]
struct FrameHead {
    /// Rohwert, dessen Komplement den Frame abschließt.
    len: u32,
    payload_len: usize,
    durable_to: u64,
}

impl FrameHead {
    fn encode(len: u32, site: FrameSite<'_>) -> [u8; FRAME_HEAD_LEN] {
        let mut head = [0u8; FRAME_HEAD_LEN];
        head[0..4].copy_from_slice(&MFW5_FRAME_SYNC.to_le_bytes());
        head[4..8].copy_from_slice(&len.to_le_bytes());
        head[8..16].copy_from_slice(&site.durable_to.to_le_bytes());
        let crc = Self::checksum(&head[0..16], site.seg_id, site.offset);
        head[16..20].copy_from_slice(&crc.to_le_bytes());
        head
    }

    fn checksum(fields: &[u8], seg_id: u32, offset: u64) -> u32 {
        let mut h = crc32fast::Hasher::new();
        h.update(fields);
        h.update(&seg_id.to_le_bytes());
        h.update(&offset.to_le_bytes());
        h.finalize()
    }

    /// `None`, wenn `buf` nicht mit dem unversehrten Kopf eines Frames an dieser Stelle beginnt.
    fn decode(buf: &[u8], seg_id: u32, offset: u64) -> Option<Self> {
        let (sync, rest) = buf.split_first_chunk::<4>()?;
        if u32::from_le_bytes(*sync) != MFW5_FRAME_SYNC {
            return None;
        }
        let (len, rest) = rest.split_first_chunk::<4>()?;
        let (durable_to, rest) = rest.split_first_chunk::<8>()?;
        let (crc, _) = rest.split_first_chunk::<4>()?;
        if Self::checksum(buf.get(..16)?, seg_id, offset) != u32::from_le_bytes(*crc) {
            return None;
        }
        let len = u32::from_le_bytes(*len);
        let Ok(payload_len) = usize::try_from(len) else {
            return None;
        };
        let durable_to = u64::from_le_bytes(*durable_to);
        let plausible = (1..=MAX_MFW5_PAYLOAD_LEN).contains(&payload_len) && durable_to <= offset;
        plausible.then_some(Self {
            len,
            payload_len,
            durable_to,
        })
    }

    /// Länge des ganzen Frames: Kopf, Payload, Prüfwerte und das Komplement am Ende.
    fn frame_len(&self, header: Mfw5Header) -> usize {
        let checks = if header.is_encrypted() { 12 + 16 } else { 4 };
        self.payload_len + FRAME_HEAD_LEN + checks + 4
    }
}

/// Baut Nonce `boot_random[8 B] || frame_counter_u32le[4 B]` (`I-13`).
pub fn build_frame_nonce(boot_random: &[u8; 8], frame_counter: u32) -> [u8; 12] {
    let mut nonce = [0u8; 12];
    nonce[0..8].copy_from_slice(boot_random);
    nonce[8..12].copy_from_slice(&frame_counter.to_le_bytes());
    nonce
}

/// Länge der Nullfüllung, falls bei `offset` nur sie steht und an der nächsten Grenze der erste
/// Frame des nächsten Schreibvorgangs beginnt, sonst 0.
///
/// Er muss `offset` als bestätigte Grenze nennen. Sonst fehlt in der Lücke ein Frame.
fn padding_before_frame(seg_id: u32, offset: u64, buf: &[u8]) -> usize {
    let aligned = offset.next_multiple_of(MFW5_WRITE_ALIGN);
    // Die Lücke ist kleiner als `MFW5_WRITE_ALIGN` und passt in `usize`.
    let Ok(gap) = usize::try_from(aligned - offset) else {
        return 0;
    };
    let next_write = buf
        .get(gap..)
        .and_then(|rest| FrameHead::decode(rest, seg_id, aligned))
        .is_some_and(|head| head.durable_to == offset);
    if next_write && buf.get(..gap).is_some_and(|p| p.iter().all(|&b| b == 0)) {
        gap
    } else {
        0
    }
}

/// Puffermenge, mit der [`padding_before_frame`] sicher entscheiden kann.
const PADDING_LOOKAHEAD: usize = 4 * 1024 + FRAME_HEAD_LEN;
const _: () = assert!(PADDING_LOOKAHEAD as u64 == MFW5_WRITE_ALIGN + FRAME_HEAD_LEN as u64);

/// Kodiert einen vollständigen `MFW5`-Frame (Klartext oder AES-256-GCM-SIV-verkettet).
///
/// Liefert `(frame_bytes, new_tag)`. Im Klartextfall ist `new_tag == [0u8; 16]`.
pub fn encode_frame(
    batch: &DurableBatch,
    site: FrameSite<'_>,
    boot_random: &[u8; 8],
    frame_counter: u32,
    key_manager: Option<&KeyManager>,
) -> Result<(Vec<u8>, [u8; 16])> {
    // Ein Leser verwürfe den Frame, nachdem der Commit bestätigt ist.
    if site.durable_to > site.offset {
        return Err(ContextraError::Internal(
            format!(
                "MFW5 frame at {} claims {} as confirmed",
                site.offset, site.durable_to
            )
            .into(),
        ));
    }
    let payload = encode_batch_payload(batch)?;
    let len = u32::try_from(payload.len())
        .map_err(|_| ContextraError::invalid_input("MFW5 frame len exceeds u32"))?;
    let end = !len;
    let head = FrameHead::encode(len, site);

    if let Some(km) = key_manager {
        let nonce = build_frame_nonce(boot_random, frame_counter);
        let aad = build_frame_aad(site);
        let (ct, tag) = km
            .encrypt_with_nonce_and_aad(&nonce, &aad, &payload)
            .map_err(|e| {
                ContextraError::Crypto(format!("MFW5 frame encrypt failed: {e}").into())
            })?;
        let mut frame = Vec::with_capacity(FRAME_HEAD_LEN + 32 + ct.len());
        frame.extend_from_slice(&head);
        frame.extend_from_slice(&nonce);
        frame.extend_from_slice(&ct);
        frame.extend_from_slice(&tag);
        frame.extend_from_slice(&end.to_le_bytes());
        Ok((frame, tag))
    } else {
        let crc = crc32fast::hash(&payload);
        let mut frame = Vec::with_capacity(FRAME_HEAD_LEN + 8 + payload.len());
        frame.extend_from_slice(&head);
        frame.extend_from_slice(&crc.to_le_bytes());
        frame.extend_from_slice(&payload);
        frame.extend_from_slice(&end.to_le_bytes());
        Ok((frame, [0u8; 16]))
    }
}

/// Ergebnis eines Streaming-Replays über eine `MFW5`-Segmentdatei (`D-81`, `D-96`).
#[derive(Debug, Clone, Default)]
pub struct Mfw5ReplayReport {
    pub frames_replayed: u64,
    pub last_seq: Option<CommitSeq>,
    pub valid_end_offset: u64,
    pub last_tag: [u8; 16],
    pub wal_torn_tail_total: u64,
    pub wal_tail_loss: Option<WalTailLossReport>,
    pub recovered_with_loss: bool,
    /// Reine Dekodier- und Prüfzeit der Frames in Nanosekunden (`B-547`, reine Messung).
    pub decode_elapsed_ns: u64,
}

impl Mfw5ReplayReport {
    /// Anzahl der Replay-Stapel zu je `REPLAY_BATCH_FRAMES` Frames (aufgerundet, `B-547`).
    pub fn batches_replayed(&self) -> u64 {
        self.frames_replayed.div_ceil(REPLAY_BATCH_FRAMES as u64)
    }
}

#[derive(Debug)]
enum FrameCheck {
    CleanEof,
    /// Hier steht etwas, aber kein gültiger Frame. Was das heißt, entscheidet [`scan_tail`].
    Damaged(String),
    Valid {
        batch: DurableBatch,
        frame_len: usize,
        tag: [u8; 16],
    },
}

fn inspect_frame_slice(
    buf: &[u8],
    header: Mfw5Header,
    frame_offset: u64,
    prev_tag: &[u8; 16],
    key_manager: Option<&KeyManager>,
) -> FrameCheck {
    if buf.iter().all(|&b| b == 0) {
        return FrameCheck::CleanEof;
    }
    let damaged = |reason: &str| FrameCheck::Damaged(reason.into());
    let Some(head) = FrameHead::decode(buf, header.seg_id, frame_offset) else {
        return damaged("MFW5 frame head missing or damaged");
    };
    let frame_len = head.frame_len(header);
    let Some((body, end)) = buf
        .get(FRAME_HEAD_LEN..frame_len)
        .and_then(|rest| rest.split_last_chunk::<4>())
    else {
        return damaged("MFW5 frame is cut off");
    };
    if u32::from_le_bytes(*end) != !head.len {
        return damaged("MFW5 frame end marker mismatch");
    }

    let (payload, tag) = if header.is_encrypted() {
        let Some(km) = key_manager else {
            return damaged("encrypted MFW5 frame without KeyManager");
        };
        let Some((nonce, (ct, tag))) = body
            .split_first_chunk::<12>()
            .and_then(|(nonce, rest)| Some((nonce, rest.split_last_chunk::<16>()?)))
        else {
            return damaged("MFW5 frame is too short");
        };
        let aad = build_frame_aad(FrameSite {
            seg_id: header.seg_id,
            offset: frame_offset,
            durable_to: head.durable_to,
            prev_tag,
        });
        let Ok(payload) = km.decrypt_with_nonce_and_aad(nonce, &aad, ct, tag) else {
            return damaged("MFW5 AEAD authentication failed");
        };
        (std::borrow::Cow::Owned(payload), *tag)
    } else {
        let Some((crc, payload)) = body.split_first_chunk::<4>() else {
            return damaged("MFW5 frame is too short");
        };
        let expected_crc = u32::from_le_bytes(*crc);
        let actual_crc = crc32fast::hash(payload);
        if expected_crc != actual_crc {
            return FrameCheck::Damaged(format!(
                "MFW5 CRC mismatch (expected {expected_crc:#x}, got {actual_crc:#x})"
            ));
        }
        (std::borrow::Cow::Borrowed(payload), [0u8; 16])
    };
    match decode_batch_payload(&payload, frame_offset) {
        Ok(batch) => FrameCheck::Valid {
            batch,
            frame_len,
            tag,
        },
        Err(e) => FrameCheck::Damaged(e.to_string()),
    }
}

/// Fuzzing-Einstiegspunkt für `inspect_frame_slice` (`SPEC-HO` Schritt 19).
/// Nur unter `feature = "test-hooks"` aktiv; verändert das Release-API nicht.
#[cfg(feature = "test-hooks")]
#[doc(hidden)]
pub fn fuzz_inspect_frame_slice(
    buf: &[u8],
    header: Mfw5Header,
    frame_offset: u64,
    prev_tag: &[u8; 16],
    key_manager: Option<&KeyManager>,
) {
    let _ = inspect_frame_slice(buf, header, frame_offset, prev_tag, key_manager);
}

fn vfs_read_chunk_at(
    file: &dyn contextra_ports::VfsFile,
    offset: u64,
    buf: &mut [u8],
) -> Result<usize> {
    file.read_at(buf, offset).map_err(ContextraError::Io)
}

/// Prüft im Streaming, ob ab `read_pos` bis EOF ausschließlich Nullbytes folgen (`SPEC-HO B4`).
fn remaining_stream_is_all_zeros(
    file: &dyn contextra_ports::VfsFile,
    read_pos: &mut u64,
    read_chunk: &mut [u8],
    eof_reached: &mut bool,
) -> Result<bool> {
    while !*eof_reached {
        let n = vfs_read_chunk_at(file, *read_pos, read_chunk)?;
        *read_pos = read_pos.saturating_add(n as u64);
        if n == 0 {
            *eof_reached = true;
            break;
        }
        if let Some(slice) = read_chunk.get(..n) {
            if slice.iter().any(|&b| b != 0) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// Zustand eines letzten Segments ohne lesbaren Header, siehe [`unstarted_segment`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnstartedSegment {
    /// Vollständig genullt, auch mit Länge 0 (`ST-25`) oder nach der Vorabfüllung (`B-08`).
    Blank,
    /// Abgerissener Header, dahinter nur Nullen (`D-183`).
    TornHeader,
    /// Header genullt, dahinter Reste ohne einen einzigen Frame-Kopf (`B-52`).
    HeaderLost,
}

/// Erkennt ein letztes Segment, dessen Header nie dauerhaft wurde; `None`: normal lesen.
///
/// Header und erste Frames entstehen gemeinsam und werden erst nach dem fsync bestätigt. Ist
/// hinter dem Header alles null, gab es keinen bestätigten Commit, und der Rest eines
/// abgebrochenen Header-Schreibens darf das Öffnen nicht verhindern. Als abgerissen gilt nur ein
/// Anfang von `MFW5`; fremde oder ältere Formate bleiben fail-closed.
///
/// Fehlt der Sektor mit dem Header samt dem ersten Frame-Kopf und findet sich dahinter kein
/// weiterer, ist kein Frame mehr nachweisbar. Dann gilt die [`WalTailPolicy`]. Steht noch einer
/// da, könnte er bestätigt sein, und der Store bleibt fail-closed.
/// Nur für das **letzte** Segment aussagekräftig.
pub(crate) fn unstarted_segment(
    io: &crate::io_seam::StoreIo,
    path: &Path,
    seg_id: u32,
) -> Result<Option<UnstartedSegment>> {
    let head = read_segment_header(io, path)?;
    let written = head.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1);
    let len = io.vfs().len(path)?;
    if !tail_is_all_zeros(io, path, MFW5_HEADER_LEN as u64, len)? {
        let lost = written == 0 && scan_segment_tail(io, path, seg_id)?.holds_no_frame();
        return Ok(lost.then_some(UnstartedSegment::HeaderLost));
    }
    if written == 0 {
        return Ok(Some(UnstartedSegment::Blank));
    }
    let magic_len = written.min(MFW5_MAGIC.len());
    let torn = head.get(..magic_len) == MFW5_MAGIC.get(..magic_len)
        && (written <= MFW5_MAGIC.len() || head.get(4) == Some(&MFW5_FORMAT_VERSION))
        && Mfw5Header::decode(&head).is_err();
    Ok(torn.then_some(UnstartedSegment::TornHeader))
}

/// Entfernt ein Segment nach [`unstarted_segment`] dauerhaft; der Writer legt es neu an.
///
/// Reste ohne Header könnten ein einzelner bestätigter Frame gewesen sein und folgen `policy`.
pub(crate) fn discard_unstarted_segment(
    io: &crate::io_seam::StoreIo,
    (seg_id, path): (u32, &Path),
    kind: UnstartedSegment,
    policy: WalTailPolicy,
    quarantine_dir: &Path,
) -> Result<Option<WalTailLossReport>> {
    let loss = if kind == UnstartedSegment::HeaderLost {
        if policy == WalTailPolicy::Fail {
            return Err(tail_ambiguous(seg_id, 0, "MFW5 header is missing".into()));
        }
        let end = scan_segment_tail(io, path, seg_id)?.data_end;
        let file = io
            .vfs()
            .open(path, &contextra_ports::VfsOpenOptions::read_only())?;
        Some(quarantine_tail(io, &*file, quarantine_dir, seg_id, 0..end)?)
    } else {
        None
    };
    io.vfs().remove_file(path)?;
    io.vfs().sync_dir(parent_dir(path))?;
    Ok(loss)
}

/// Kennung des Segments, dessen Ende noch unbestätigt sein kann. Jedes andere ist versiegelt.
///
/// Der Writer beginnt ein Segment erst, wenn das vorige mit `fsync` bestätigt ist. Ein leeres
/// beweist das nicht, denn es wird vorab angelegt. `unstarted` beschreibt das letzte Segment.
pub(crate) fn unsealed_segment(
    segments: &[(u32, PathBuf)],
    unstarted: Option<UnstartedSegment>,
) -> Option<u32> {
    let newest = match unstarted {
        None => segments.last(),
        Some(UnstartedSegment::Blank) => segments.iter().rev().nth(1),
        Some(UnstartedSegment::TornHeader | UnstartedSegment::HeaderLost) => None,
    };
    newest.map(|(id, _)| *id)
}

/// Prüft rein lesend, ob der Bereich `[start, end)` einer WAL-Datei ausschließlich aus Nullbytes besteht.
fn tail_is_all_zeros(
    io: &crate::io_seam::StoreIo,
    path: &Path,
    start: u64,
    end: u64,
) -> Result<bool> {
    if start >= end {
        return Ok(true);
    }
    let file = io
        .vfs()
        .open(path, &contextra_ports::VfsOpenOptions::read_only())?;
    let mut read_pos = start;
    let mut buf = vec![0u8; STREAM_READ_CHUNK_BYTES];
    let mut eof = false;
    remaining_stream_is_all_zeros(&*file, &mut read_pos, &mut buf, &mut eof)
}

fn vfs_read_exact_at(
    file: &dyn contextra_ports::VfsFile,
    offset: u64,
    mut buf: &mut [u8],
) -> Result<()> {
    let mut pos = offset;
    while !buf.is_empty() {
        let n = file.read_at(buf, pos).map_err(ContextraError::Io)?;
        if n == 0 {
            return Err(ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "unexpected EOF reading MFW5 file",
            )));
        }
        pos = pos.saturating_add(n as u64);
        buf = buf.get_mut(n..).ok_or_else(|| {
            ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "read_at returned byte count exceeding buffer slice",
            ))
        })?;
    }
    Ok(())
}

/// Was außerhalb eines Segments über seinen Inhalt feststeht.
///
/// Der Vorgabewert behauptet nichts und passt für ein einzeln gelesenes Segment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct SegmentFacts {
    /// Ein späteres Segment ist begonnen ([`unsealed_segment`]) oder das `MANIFEST` bezeugt eine
    /// Grenze darin: Jeder Frame hier ist bestätigt.
    pub(crate) sealed: bool,
    /// Alles vor diesem Offset bezeugt das `MANIFEST` (dieselbe Aussage wie `confirms_frame_at`).
    /// 0, wenn es über dieses Segment nichts sagt.
    pub(crate) confirmed_to: u64,
    /// Das Segment beginnt genau bei der erwarteten Sequenz, weil der Bestand davor bekannt ist.
    /// Sonst bliebe ein verlorenes Ende des vorigen Segments unbemerkt (`B-587`).
    pub(crate) gapless: bool,
}

/// Was ab einer Stelle ohne gültigen Frame noch in der Datei steht (`B-551`).
#[derive(Debug)]
struct TailScan {
    start: u64,
    /// Erstes und Ende des letzten Bytes ungleich null.
    first_data: Option<u64>,
    data_end: u64,
    /// Erster unversehrter Frame-Kopf samt Offset.
    first_head: Option<(u64, FrameHead)>,
    /// Ein Frame-Kopf nennt eine bestätigte Grenze hinter `start`. Der Scan endet dort.
    confirmed: bool,
}

impl TailScan {
    fn holds_no_frame(&self) -> bool {
        self.first_head.is_none() && !self.confirmed
    }

    /// `true`, wenn nur der Anfang eines Frames dasteht: Sein Ende ist nie null, also wurde es
    /// nie geschrieben. Das ist die Form jedes abgebrochenen Schreibvorgangs (`D-183` Nr. 2).
    ///
    /// Alles Übrige enthält Daten hinter dem Schaden und könnte bestätigt gewesen sein.
    fn is_torn(&self, header: Mfw5Header) -> bool {
        let aligned = self.start.next_multiple_of(MFW5_WRITE_ALIGN);
        // Füllung vor dem Frame, wie in `padding_before_frame`.
        let frame_start = match self.first_data {
            Some(first) if first >= aligned => aligned,
            _ => self.start,
        };
        let expected = match self.first_head {
            Some((at, head)) if at == frame_start => head.frame_len(header),
            // Vom Kopf selbst fehlt etwas: mehr als er darf nicht dastehen.
            _ => return self.data_end <= frame_start.saturating_add(FRAME_HEAD_LEN as u64),
        };
        self.data_end < frame_start.saturating_add(expected as u64)
    }
}

/// Durchsucht das Segment ab `start` nach Frame-Köpfen und dem Ende der Daten.
fn scan_tail(file: &dyn contextra_ports::VfsFile, seg_id: u32, start: u64) -> Result<TailScan> {
    let mut tail = TailScan {
        start,
        first_data: None,
        data_end: start,
        first_head: None,
        confirmed: false,
    };
    let mut chunk = vec![0u8; STREAM_READ_CHUNK_BYTES];
    let mut buf = Vec::new();
    // Offset von `buf[0]` in der Datei.
    let mut buf_offset = start;
    loop {
        let read_pos = buf_offset.saturating_add(buf.len() as u64);
        let n = vfs_read_chunk_at(file, read_pos, &mut chunk)?;
        let read = chunk.get(..n).unwrap_or_default();
        if let Some(last) = read.iter().rposition(|&b| b != 0) {
            tail.data_end = read_pos.saturating_add(last as u64).saturating_add(1);
        }
        if tail.first_data.is_none() {
            let first = read.iter().position(|&b| b != 0);
            tail.first_data = first.map(|i| read_pos.saturating_add(i as u64));
        }
        buf.extend_from_slice(read);

        let mut pos = 0usize;
        while let Some(rest) = buf.get(pos..).filter(|rest| rest.len() >= FRAME_HEAD_LEN) {
            let at = buf_offset.saturating_add(pos as u64);
            if let Some(head) = FrameHead::decode(rest, seg_id, at) {
                if head.durable_to > start {
                    tail.confirmed = true;
                    return Ok(tail);
                }
                tail.first_head.get_or_insert((at, head));
            }
            pos += 1;
        }
        if n == 0 {
            return Ok(tail);
        }
        // Ein Kopf kann über die Lesegrenze reichen.
        buf.drain(..pos);
        buf_offset = buf_offset.saturating_add(pos as u64);
    }
}

/// [`scan_tail`] über eine ganze Datei ohne lesbaren Header.
fn scan_segment_tail(io: &crate::io_seam::StoreIo, path: &Path, seg_id: u32) -> Result<TailScan> {
    let file = io
        .vfs()
        .open(path, &contextra_ports::VfsOpenOptions::read_only())?;
    scan_tail(&*file, seg_id, 0)
}

fn tail_ambiguous(segment: u32, offset: u64, reason: String) -> ContextraError {
    ContextraError::WalTailAmbiguous(Box::new(WalTailAmbiguousDetail {
        segment,
        offset,
        reason: reason.into_boxed_str(),
    }))
}

/// Sichert `range` dauerhaft nach `<seg>-<off>.bin`, bevor der Aufrufer es verwirft.
fn quarantine_tail(
    io: &crate::io_seam::StoreIo,
    file: &dyn contextra_ports::VfsFile,
    dir: &Path,
    segment: u32,
    range: std::ops::Range<u64>,
) -> Result<WalTailLossReport> {
    let offset = range.start;
    io.vfs().create_dir_all(dir)?;
    // Ohne den Namen des Verzeichnisses verlöre ein Stromausfall nach dem Kürzen die Kopie.
    io.vfs().sync_dir(parent_dir(dir))?;
    // Nach dem Kürzen kann dieselbe Stelle noch einmal verloren gehen; die ältere Kopie bleibt.
    let mut path = dir.join(format!("{segment}-{offset}.bin"));
    let mut copy = 1u32;
    while io.vfs().exists(&path)? {
        path = dir.join(format!("{segment}-{offset}.{copy}.bin"));
        copy = copy.saturating_add(1);
    }
    let target = RewriteTarget::NewFile(temp_path_for(&path));
    let mut out = DurableRewrite::begin(io, &path, target, IoWriteCategory::Wal)?;
    let mut chunk = vec![0u8; STREAM_READ_CHUNK_BYTES];
    let mut pos = offset;
    while pos < range.end {
        let left = range.end.saturating_sub(pos);
        let len = usize::try_from(left).map_or(chunk.len(), |left| left.min(chunk.len()));
        let piece = chunk
            .get_mut(..len)
            .ok_or_else(|| ContextraError::Internal("quarantine chunk out of range".into()))?;
        vfs_read_exact_at(file, pos, piece)?;
        out.push(piece)?;
        pos = pos.saturating_add(len as u64);
    }
    out.commit(0)?;
    Ok(WalTailLossReport {
        segment,
        offset,
        bytes: usize::try_from(range.end.saturating_sub(offset)).unwrap_or(usize::MAX),
        quarantine_path: path,
    })
}

/// Cursor-basierter Streaming-Leser für ein einzelnes `MFW5`-Segment (`O(MAX_WAL_ENTRY_SIZE)` RAM).
pub struct Mfw5SegmentReader {
    io: crate::io_seam::StoreIo,
    /// Misst nur die Dekodierzeit im Bericht, entscheidet nichts.
    clock: Arc<dyn Clock>,
    path: PathBuf,
    file: Box<dyn contextra_ports::VfsFile>,
    quarantine_dir: PathBuf,
    key_manager: Option<Arc<KeyManager>>,
    tail_policy: WalTailPolicy,
    durability_mode: DurabilityMode,
    min_expected_seq: CommitSeq,
    facts: SegmentFacts,
    header: Mfw5Header,
    report: Mfw5ReplayReport,
    buf: Vec<u8>,
    buf_pos: usize,
    read_chunk: Vec<u8>,
    offset: u64,
    read_pos: u64,
    eof_reached: bool,
    expected_seq: Option<CommitSeq>,
    finished: bool,
    /// Nullfüllung vor dem zuletzt gelieferten Frame.
    last_padding: usize,
}

impl Mfw5SegmentReader {
    /// Öffnet ein `MFW5`-Segment und prüft Header sowie Verschlüsselungspflicht.
    #[allow(clippy::too_many_arguments)]
    pub fn open(
        env: &crate::io_seam::StoreEnv,
        seg_path: &Path,
        quarantine_dir: &Path,
        key_manager: Option<&Arc<KeyManager>>,
        tail_policy: WalTailPolicy,
        durability_mode: DurabilityMode,
        min_expected_seq: CommitSeq,
        initial_prev_tag: [u8; 16],
    ) -> Result<Self> {
        let opts = contextra_ports::VfsOpenOptions {
            read: true,
            write: true,
            ..Default::default()
        };
        let file = env.io.vfs().open(seg_path, &opts)?;
        let file_len = file.len()?;

        if file_len == 0 {
            return Err(ContextraError::wal_corruption(
                0,
                "empty WAL segment without MFW5 header",
            ));
        }

        let hdr_read_len =
            usize::try_from(file_len.min(MFW5_HEADER_LEN as u64)).unwrap_or(MFW5_HEADER_LEN);
        let mut hdr_buf = vec![0u8; hdr_read_len];
        vfs_read_exact_at(&*file, 0, &mut hdr_buf)?;
        let header = Mfw5Header::decode(&hdr_buf)?;

        if key_manager.is_some() && !header.is_encrypted() {
            return Err(ContextraError::UnsupportedStoreVersion {
                found: "unencrypted WAL segment with encryption enabled".into(),
            });
        }
        if key_manager.is_none() && header.is_encrypted() {
            return Err(ContextraError::Crypto(
                "encrypted MFW5 WAL segment opened without encryption key".into(),
            ));
        }

        let effective_key = match key_manager {
            Some(km) if header.uses_derived_wal_key() => Some(Arc::new(derive_wal_key(km)?)),
            Some(km) => Some(Arc::clone(km)),
            None => None,
        };

        let report = Mfw5ReplayReport {
            valid_end_offset: MFW5_HEADER_LEN as u64,
            last_tag: initial_prev_tag,
            ..Default::default()
        };

        Ok(Self {
            io: env.io.clone(),
            clock: Arc::clone(&env.clock),
            path: seg_path.to_path_buf(),
            file,
            quarantine_dir: quarantine_dir.to_path_buf(),
            key_manager: effective_key,
            tail_policy,
            durability_mode,
            min_expected_seq,
            facts: SegmentFacts::default(),
            header,
            report,
            buf: Vec::with_capacity(STREAM_READ_CHUNK_BYTES),
            buf_pos: 0,
            read_chunk: vec![0u8; STREAM_READ_CHUNK_BYTES],
            offset: MFW5_HEADER_LEN as u64,
            read_pos: MFW5_HEADER_LEN as u64,
            eof_reached: false,
            expected_seq: None,
            finished: false,
            last_padding: 0,
        })
    }

    /// Ergänzt, was der Aufrufer aus den übrigen Segmenten und dem `MANIFEST` weiß.
    ///
    /// Die Lücke zum vorigen Segment zeigt schon der Header. Auf den ersten Frame zu warten
    /// genügt nicht: Fehlt das Ende des Vorgängers, scheitert er an dessen Tag und gälte als
    /// abgerissenes Ende dieses Segments.
    pub(crate) fn with_facts(mut self, facts: SegmentFacts) -> Result<Self> {
        self.facts = facts;
        if facts.gapless && self.header.first_seq != self.min_expected_seq {
            return Err(self.corruption(format!(
                "confirmed frames missing: expected seq {}, segment starts at {}",
                self.min_expected_seq.as_u64(),
                self.header.first_seq.as_u64()
            )));
        }
        Ok(self)
    }

    /// Liefert den unkonsumierten Rest des Lesepuffers (`O(1)`).
    #[inline]
    fn remaining(&self) -> &[u8] {
        self.buf.get(self.buf_pos..).unwrap_or(&[])
    }

    /// Entfernt bereits verarbeitete Bytes erst vor dem nächsten Nachladen (`O(N)` statt `O(N²)`).
    fn compact_buf(&mut self) {
        if self.buf_pos > 0 {
            if self.buf_pos >= self.buf.len() {
                self.buf.clear();
            } else {
                self.buf.drain(..self.buf_pos);
            }
            self.buf_pos = 0;
        }
    }

    /// Liefert den nächsten gültigen [`DurableBatch`] oder `None` am Segment-Ende.
    pub fn next_batch(&mut self) -> Result<Option<DurableBatch>> {
        if self.finished {
            return Ok(None);
        }

        {
            // Mindestens bis Frame-Kopf (8 B) auffüllen: ein kurzer `read` ohne EOF darf
            // nie als zerrissener Tail gelten und abgeschnitten werden.
            let mut first_fill = true;
            while !self.eof_reached
                && (self.remaining().len() < PADDING_LOOKAHEAD
                    || (first_fill && self.remaining().len() < STREAM_READ_CHUNK_BYTES))
            {
                if first_fill {
                    self.compact_buf();
                }
                first_fill = false;
                let n = vfs_read_chunk_at(&*self.file, self.read_pos, &mut self.read_chunk)?;
                self.read_pos = self.read_pos.saturating_add(n as u64);
                if n == 0 {
                    self.eof_reached = true;
                } else if let Some(slice) = self.read_chunk.get(..n) {
                    self.buf.extend_from_slice(slice);
                }
            }

            let padding = padding_before_frame(self.header.seg_id, self.offset, self.remaining());
            self.last_padding = padding;
            self.offset = self.offset.saturating_add(padding as u64);
            self.buf_pos = self.buf_pos.saturating_add(padding);

            if let Some(head) = FrameHead::decode(self.remaining(), self.header.seg_id, self.offset)
            {
                let need = head.frame_len(self.header);
                while !self.eof_reached && self.remaining().len() < need {
                    self.compact_buf();
                    let n = vfs_read_chunk_at(&*self.file, self.read_pos, &mut self.read_chunk)?;
                    self.read_pos = self.read_pos.saturating_add(n as u64);
                    if n == 0 {
                        self.eof_reached = true;
                    } else if let Some(slice) = self.read_chunk.get(..n) {
                        self.buf.extend_from_slice(slice);
                    }
                }
            }

            let decode_start = self.clock.monotonic_nanos();
            let check = inspect_frame_slice(
                self.remaining(),
                self.header,
                self.offset,
                &self.report.last_tag,
                self.key_manager.as_deref(),
            );
            self.report.decode_elapsed_ns = self
                .report
                .decode_elapsed_ns
                .saturating_add(self.clock.monotonic_nanos().saturating_sub(decode_start));
            let check = if matches!(check, FrameCheck::CleanEof)
                && !self.remaining().is_empty()
                && !self.eof_reached
                && !remaining_stream_is_all_zeros(
                    &*self.file,
                    &mut self.read_pos,
                    &mut self.read_chunk,
                    &mut self.eof_reached,
                )? {
                FrameCheck::Damaged("zeroed gap in front of later data".into())
            } else {
                check
            };
            match check {
                FrameCheck::CleanEof => {
                    if self.offset < self.facts.confirmed_to {
                        return Err(self.corruption(format!(
                            "MFW5 segment ends before the confirmed offset {}",
                            self.facts.confirmed_to
                        )));
                    }
                    self.finished = true;
                    Ok(None)
                }
                FrameCheck::Valid {
                    batch,
                    frame_len,
                    tag,
                } => {
                    let expected = match self.expected_seq {
                        Some(exp) => exp,
                        None => {
                            if batch.commit_seq < self.min_expected_seq {
                                return Err(ContextraError::wal_corruption_at(
                                    self.header.seg_id,
                                    self.offset,
                                    format!(
                                        "first MFW5 seq {} < min_expected_seq {}",
                                        batch.commit_seq.as_u64(),
                                        self.min_expected_seq.as_u64()
                                    ),
                                ));
                            }
                            if batch.commit_seq != self.header.first_seq {
                                return Err(ContextraError::wal_corruption_at(
                                    self.header.seg_id,
                                    self.offset,
                                    format!(
                                        "first MFW5 frame seq {} != header.first_seq {}",
                                        batch.commit_seq.as_u64(),
                                        self.header.first_seq.as_u64()
                                    ),
                                ));
                            }
                            batch.commit_seq
                        }
                    };
                    if batch.commit_seq != expected {
                        return Err(ContextraError::wal_corruption_at(
                            self.header.seg_id,
                            self.offset,
                            format!(
                                "I-WAL-1 gap/mismatch at offset {}: expected CommitSeq({}), got {}",
                                self.offset,
                                expected.as_u64(),
                                batch.commit_seq.as_u64()
                            ),
                        ));
                    }
                    self.expected_seq = Some(batch.commit_seq.next().ok_or_else(|| {
                        ContextraError::wal_corruption_at(
                            self.header.seg_id,
                            self.offset,
                            "CommitSeq overflow during replay",
                        )
                    })?);
                    self.report.frames_replayed = self.report.frames_replayed.saturating_add(1);
                    self.report.last_seq = Some(batch.commit_seq);
                    self.report.last_tag = tag;
                    self.offset = self.offset.saturating_add(frame_len as u64);
                    self.report.valid_end_offset = self.offset;
                    self.buf_pos = self.buf_pos.saturating_add(frame_len);
                    Ok(Some(batch))
                }
                FrameCheck::Damaged(reason) => self.stop_at_damage(reason),
            }
        }
    }

    fn corruption(&self, reason: String) -> ContextraError {
        ContextraError::wal_corruption_at(self.header.seg_id, self.offset, reason)
    }

    /// Beendet das Lesen bei [`Self::offset`], wo kein gültiger Frame steht (Moduldoku).
    fn stop_at_damage(&mut self, reason: String) -> Result<Option<DurableBatch>> {
        let tail = scan_tail(&*self.file, self.header.seg_id, self.offset)?;
        if tail.confirmed || self.facts.sealed || self.offset < self.facts.confirmed_to {
            return Err(self.corruption(format!("confirmed MFW5 frame is damaged: {reason}")));
        }
        if !tail.is_torn(self.header) {
            if self.tail_policy == WalTailPolicy::Fail {
                return Err(tail_ambiguous(self.header.seg_id, self.offset, reason));
            }
            self.report.wal_tail_loss = Some(quarantine_tail(
                &self.io,
                &*self.file,
                &self.quarantine_dir,
                self.header.seg_id,
                self.offset..tail.data_end,
            )?);
        }
        self.file.set_len(self.offset)?;
        self.file.sync_all()?;
        self.report.wal_torn_tail_total = self.report.wal_torn_tail_total.saturating_add(1);
        if self.durability_mode == DurabilityMode::Buffered {
            self.report.recovered_with_loss = true;
        }
        self.finished = true;
        Ok(None)
    }

    /// Liest bis zu `max_frames` aufeinanderfolgende Batches in `out` (`B-547`, `B-523`).
    ///
    /// Begrenzt den Stapel zusätzlich auf [`REPLAY_BATCH_MAX_BYTES`]. Gibt die Anzahl
    /// der gelesenen Batches zurück (`0` am Segmentende).
    pub fn next_batch_chunk(
        &mut self,
        max_frames: usize,
        out: &mut Vec<DurableBatch>,
    ) -> Result<usize> {
        self.next_batch_chunk_bounded(max_frames, REPLAY_BATCH_MAX_BYTES, out)
    }

    /// Liest bis zu `max_frames` und maximal `max_bytes` Nutzlast in `out` (`B-523`).
    ///
    /// Ein einzelner größerer Batch wird immer gelesen, damit der Replay Fortschritt macht.
    pub fn next_batch_chunk_bounded(
        &mut self,
        max_frames: usize,
        max_bytes: usize,
        out: &mut Vec<DurableBatch>,
    ) -> Result<usize> {
        out.clear();
        let limit = max_frames.max(1);
        let byte_limit = max_bytes.max(1);
        let mut bytes_used = 0usize;
        for _ in 0..limit {
            if bytes_used >= byte_limit && !out.is_empty() {
                break;
            }
            let Some(batch) = self.next_batch()? else {
                break;
            };
            let batch_bytes = usize::try_from(batch.applied_bytes).unwrap_or(usize::MAX);
            bytes_used = bytes_used.saturating_add(batch_bytes);
            out.push(batch);
        }
        Ok(out.len())
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Ende des zuletzt gelieferten Frames.
    pub(crate) fn offset(&self) -> u64 {
        self.offset
    }

    /// Schreibt den gültigen Bereich des Segments neu und macht Inhalt und Namen dauerhaft.
    ///
    /// Beim Öffnen steht nicht fest, dass gelesene Frames auf der Platte liegen: Nach einem
    /// gescheiterten `fsync` hält Linux die Seiten für sauber, liest sie aus dem Page-Cache und
    /// meldet beim nächsten `fsync` Erfolg, ohne sie zu schreiben. Hinge ein neuer Commit
    /// dahinter, läge nach einem Stromausfall ein Loch vor ihm. Geschrieben werden deshalb die
    /// geprüften Bytes aus dem Lesepuffer; ein zweites Lesen könnte nach einer Verdrängung
    /// schon den alten Plattenstand liefern.
    ///
    /// Der Bericht gilt auch im Fehlerfall: Ein dabei gekürztes Ende meldet kein späterer
    /// Lauf mehr.
    pub(crate) fn rewrite_durable(
        mut self,
        target: RewriteTarget,
    ) -> (Result<()>, Mfw5ReplayReport) {
        let io = self.io.clone();
        let path = self.path.clone();
        let out = DurableRewrite::begin(&io, &path, target, crate::io_seam::IoWriteCategory::Wal)
            .and_then(|mut out| self.push_valid_frames(&mut out).map(|()| out));
        let Self { file, report, .. } = self;
        // Windows ersetzt keine Datei mit offenem Handle.
        drop(file);
        (out.and_then(|out| out.commit(0)), report)
    }

    /// Übergibt Header und alle gültigen Frames an `out`.
    fn push_valid_frames(&mut self, out: &mut DurableRewrite<'_>) -> Result<()> {
        out.push(&self.header.encode())?;
        loop {
            let frame_start = self.offset;
            if self.next_batch()?.is_none() {
                return Ok(());
            }
            // `next_batch` hat den Frame gerade konsumiert, er endet bei `buf_pos`.
            let len = usize::try_from(self.offset.saturating_sub(frame_start))
                .map_err(|_| ContextraError::Internal("MFW5 frame exceeds usize".into()))?;
            // Die Füllung davor bleibt erhalten: Der Offset geht in die AAD ein. Der Puffer
            // kann sie beim Nachladen schon verworfen haben.
            let padding = self.last_padding;
            if padding > 0 {
                out.push(&vec![0u8; padding])?;
            }
            let len = len.saturating_sub(padding);
            let frame = self
                .buf_pos
                .checked_sub(len)
                .and_then(|start| self.buf.get(start..self.buf_pos))
                .ok_or_else(|| ContextraError::Internal("MFW5 frame not buffered".into()))?;
            out.push(frame)?;
        }
    }

    /// Schließt den Segment-Leser ab und liefert Header + Replay-Bericht.
    pub fn finish(self) -> (Mfw5Header, Mfw5ReplayReport) {
        (self.header, self.report)
    }
}

/// Einziger Streaming-Replay-Pfad für `MFW5` (`I-9`, `I-10`, `I-11`, `I-WAL-1`, `D-81`, `D-92`, `D-96`).
///
/// Lädt maximal `STREAM_READ_CHUNK_BYTES + ein Frame` in den RAM und klassifiziert
/// defekte Enden strikt in `Torn`, `Ambiguous` oder `Corrupt`.
#[allow(clippy::too_many_arguments)]
pub fn replay_segment_streaming<F>(
    env: &crate::io_seam::StoreEnv,
    seg_path: &Path,
    quarantine_dir: &Path,
    key_manager: Option<&Arc<KeyManager>>,
    tail_policy: WalTailPolicy,
    durability_mode: DurabilityMode,
    min_expected_seq: CommitSeq,
    initial_prev_tag: [u8; 16],
    mut on_batch: F,
) -> Result<(Mfw5Header, Mfw5ReplayReport)>
where
    F: FnMut(DurableBatch) -> Result<()>,
{
    let mut reader = Mfw5SegmentReader::open(
        env,
        seg_path,
        quarantine_dir,
        key_manager,
        tail_policy,
        durability_mode,
        min_expected_seq,
        initial_prev_tag,
    )?;
    while let Some(batch) = reader.next_batch()? {
        on_batch(batch)?;
    }
    Ok(reader.finish())
}

/// Listet alle `MFW5`-Segmente (`wal_<seg_id>.wal`) deterministisch sortiert nach `seg_id`.
pub fn list_mfw5_segments(io: &crate::io_seam::StoreIo, dir: &Path) -> Result<Vec<(u32, PathBuf)>> {
    let names = match io.vfs().list_dir(dir) {
        Ok(n) => n,
        Err(ContextraError::NotFound(_)) => return Ok(Vec::new()),
        Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Vec::new())
        }
        Err(e) => return Err(e),
    };
    let mut out = Vec::new();
    for name in names {
        if let Some(stem) = name
            .strip_prefix("wal_")
            .and_then(|s| s.strip_suffix(".wal"))
        {
            if let Ok(seg_id) = stem.parse::<u32>() {
                out.push((seg_id, dir.join(name)));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
    Ok(out)
}

/// Lehnt einen Bestand mit WAL einer anderen Version rein lesend ab. Das Öffnen ruft dies auf,
/// bevor es irgendetwas verändert.
pub(crate) fn reject_other_wal_versions(io: &crate::io_seam::StoreIo, dir: &Path) -> Result<()> {
    list_mfw5_segments(io, dir)?
        .iter()
        .try_for_each(|(_, path)| {
            Mfw5Header::reject_other_versions(&read_segment_header(io, path)?)
        })
}

/// Liest höchstens die ersten `MFW5_HEADER_LEN` Bytes eines Segments (kürzer bei kurzer Datei).
pub(crate) fn read_segment_header(io: &crate::io_seam::StoreIo, path: &Path) -> Result<Vec<u8>> {
    let file = io
        .vfs()
        .open(path, &contextra_ports::VfsOpenOptions::read_only())?;
    let len = usize::try_from(file.len()?.min(MFW5_HEADER_LEN as u64)).unwrap_or(0);
    let mut buf = vec![0u8; len];
    vfs_read_exact_at(&*file, 0, &mut buf)?;
    Ok(buf)
}

/// Liest gültige `MFW5`-Frames eines Segments **rein lesend** im 1-MiB-Streaming (`I-9`, `K-51`)
/// und liefert das letzte beobachtete AEAD-Tag (`[0u8; 16]` im Klartext).
pub fn scan_segment_readonly<F>(
    io: &crate::io_seam::StoreIo,
    seg_path: &Path,
    key_manager: Option<&Arc<KeyManager>>,
    initial_prev_tag: [u8; 16],
    on_batch: F,
) -> Result<[u8; 16]>
where
    F: FnMut(&DurableBatch) -> Result<bool>,
{
    scan_frames(io, seg_path, key_manager, initial_prev_tag, on_batch).map(|(tag, _)| tag)
}

/// [`scan_segment_readonly`]; der zweite Wert ist `true` bei einem abgerissenen Ende.
fn scan_frames<F>(
    io: &crate::io_seam::StoreIo,
    seg_path: &Path,
    key_manager: Option<&Arc<KeyManager>>,
    initial_prev_tag: [u8; 16],
    mut on_batch: F,
) -> Result<([u8; 16], bool)>
where
    F: FnMut(&DurableBatch) -> Result<bool>,
{
    let file = match io
        .vfs()
        .open(seg_path, &contextra_ports::VfsOpenOptions::read_only())
    {
        Ok(f) => f,
        Err(ContextraError::NotFound(_)) => return Ok((initial_prev_tag, false)),
        Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((initial_prev_tag, false))
        }
        Err(e) => return Err(e),
    };
    if file.len()? < MFW5_HEADER_LEN as u64 {
        return Ok((initial_prev_tag, false));
    }
    let mut hdr_buf = [0u8; MFW5_HEADER_LEN];
    vfs_read_exact_at(&*file, 0, &mut hdr_buf)?;
    let header = Mfw5Header::decode(&hdr_buf)?;
    let derived_key = match key_manager {
        Some(km) if header.uses_derived_wal_key() => Some(derive_wal_key(km)?),
        _ => None,
    };
    let effective_key = derived_key
        .as_ref()
        .or_else(|| key_manager.map(Arc::as_ref));
    let mut prev_tag = initial_prev_tag;
    let mut buf = Vec::with_capacity(STREAM_READ_CHUNK_BYTES);
    let mut read_chunk = vec![0u8; STREAM_READ_CHUNK_BYTES];
    let mut offset = MFW5_HEADER_LEN as u64;
    let mut read_pos = MFW5_HEADER_LEN as u64;
    let mut eof_reached = false;

    loop {
        while !eof_reached && buf.len() < PADDING_LOOKAHEAD {
            let n = vfs_read_chunk_at(&*file, read_pos, &mut read_chunk)?;
            read_pos = read_pos.saturating_add(n as u64);
            if n == 0 {
                eof_reached = true;
            } else if let Some(slice) = read_chunk.get(..n) {
                buf.extend_from_slice(slice);
            }
        }
        if !eof_reached && buf.len() < STREAM_READ_CHUNK_BYTES {
            let n = vfs_read_chunk_at(&*file, read_pos, &mut read_chunk)?;
            read_pos = read_pos.saturating_add(n as u64);
            if n == 0 {
                eof_reached = true;
            } else if let Some(slice) = read_chunk.get(..n) {
                buf.extend_from_slice(slice);
            }
        }
        let padding = padding_before_frame(header.seg_id, offset, &buf);
        offset = offset.saturating_add(padding as u64);
        buf.drain(..padding);
        if let Some(head) = FrameHead::decode(&buf, header.seg_id, offset) {
            let need = head.frame_len(header);
            while !eof_reached && buf.len() < need {
                let n = vfs_read_chunk_at(&*file, read_pos, &mut read_chunk)?;
                read_pos = read_pos.saturating_add(n as u64);
                if n == 0 {
                    eof_reached = true;
                } else if let Some(slice) = read_chunk.get(..n) {
                    buf.extend_from_slice(slice);
                }
            }
        }
        let check = inspect_frame_slice(&buf, header, offset, &prev_tag, effective_key);
        let check = if matches!(check, FrameCheck::CleanEof)
            && !buf.is_empty()
            && !eof_reached
            && !remaining_stream_is_all_zeros(
                &*file,
                &mut read_pos,
                &mut read_chunk,
                &mut eof_reached,
            )? {
            FrameCheck::Damaged("zeroed gap in front of later data".into())
        } else {
            check
        };
        match check {
            FrameCheck::Valid {
                batch,
                frame_len,
                tag,
            } => {
                prev_tag = tag;
                offset = offset.saturating_add(frame_len as u64);
                buf.drain(..frame_len);
                if !on_batch(&batch)? {
                    break;
                }
            }
            FrameCheck::CleanEof => break,
            FrameCheck::Damaged(reason) => {
                // Wie im Replay: Nur ein abgerissenes Ende darf enden, ohne gelesen zu sein.
                let tail = scan_tail(&*file, header.seg_id, offset)?;
                if tail.confirmed || !tail.is_torn(header) {
                    return Err(ContextraError::wal_corruption(offset, reason));
                }
                return Ok((prev_tag, true));
            }
        }
    }
    Ok((prev_tag, false))
}

fn write_bytes_u32(out: &mut Vec<u8>, bytes: &[u8]) -> Result<()> {
    let len = u32::try_from(bytes.len())
        .map_err(|_| ContextraError::invalid_input("MFW5 field exceeds u32 length"))?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(bytes);
    Ok(())
}

struct PayloadCursor<'a> {
    rest: &'a [u8],
    frame_offset: u64,
}

impl<'a> PayloadCursor<'a> {
    fn new(rest: &'a [u8], frame_offset: u64) -> Self {
        Self { rest, frame_offset }
    }

    fn is_eof(&self) -> bool {
        self.rest.is_empty()
    }

    fn read_exact(&mut self, n: usize) -> Result<&'a [u8]> {
        if n > MAX_MFW5_PAYLOAD_LEN {
            return Err(ContextraError::wal_corruption(
                self.frame_offset,
                "MFW5 field exceeds MAX_MFW5_PAYLOAD_LEN",
            ));
        }
        let (head, tail) = self.rest.split_at_checked(n).ok_or_else(|| {
            ContextraError::wal_corruption(
                self.frame_offset,
                "unexpected EOF inside MFW5 frame payload",
            )
        })?;
        self.rest = tail;
        Ok(head)
    }

    fn read_array<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.read_exact(N)?.try_into().map_err(|_| {
            ContextraError::wal_corruption(self.frame_offset, "MFW5 array length mismatch")
        })
    }

    fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_array::<1>()?[0])
    }

    fn read_u16_le(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.read_array::<2>()?))
    }

    fn read_u32_le(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.read_array::<4>()?))
    }

    fn read_u64_le(&mut self) -> Result<u64> {
        Ok(u64::from_le_bytes(self.read_array::<8>()?))
    }

    fn read_bytes_u32(&mut self) -> Result<&'a [u8]> {
        let len = usize::try_from(self.read_u32_le()?).map_err(|_| {
            ContextraError::wal_corruption(self.frame_offset, "MFW5 byte length exceeds usize")
        })?;
        self.read_exact(len)
    }
}

/// Diagnose-Ergebnis für ein einzelnes `MFW5`-WAL-Segment (`F1.4`, `wal inspect`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalSegmentInspection {
    /// Segment-ID aus dem Dateinamen bzw. Header.
    pub seg_id: u32,
    /// Pfad zur Segmentdatei.
    pub path: PathBuf,
    /// Ob das Segment AEAD-verschlüsselt ist.
    pub encrypted: bool,
    /// Anzahl vollständig gültiger Frames im Segment.
    pub frames_ok: u64,
    /// Ob ein abgerissener oder ambiger Tail erkannt wurde.
    pub tail_issue: bool,
    /// Diagnosemeldung, falls ein Fehler (z. B. Korruption oder Legacy-Format) vorliegt.
    pub error: Option<String>,
}

/// Prüft alle `MFW5`-WAL-Segmente im Verzeichnis rein lesend ohne Dateien zu verändern (`F1.4`).
pub fn inspect_wal_dir(
    io: &crate::io_seam::StoreIo,
    dir: &Path,
    key_manager: Option<&Arc<KeyManager>>,
) -> Result<Vec<WalSegmentInspection>> {
    let segments = list_mfw5_segments(io, dir)?;
    let mut results = Vec::with_capacity(segments.len());
    for (seg_id, path) in segments {
        let mut frames_ok = 0u64;
        // SB-10: nur den Header lesen; die Frames streamt `scan_segment_readonly` in 1-MiB-Stücken.
        let raw_bytes = match read_segment_header(io, &path) {
            Ok(b) => b,
            Err(err) => {
                results.push(WalSegmentInspection {
                    seg_id,
                    path,
                    encrypted: false,
                    frames_ok: 0,
                    tail_issue: true,
                    error: Some(err.to_string()),
                });
                continue;
            }
        };
        let hdr = match Mfw5Header::decode(&raw_bytes) {
            Ok(h) => h,
            Err(err) => {
                results.push(WalSegmentInspection {
                    seg_id,
                    path,
                    encrypted: false,
                    frames_ok: 0,
                    tail_issue: true,
                    error: Some(err.to_string()),
                });
                continue;
            }
        };
        let scan_res = scan_frames(io, &path, key_manager, [0u8; 16], |_batch| {
            frames_ok = frames_ok.saturating_add(1);
            Ok(true)
        });
        match scan_res {
            Ok((_last_tag, torn)) => {
                results.push(WalSegmentInspection {
                    seg_id: hdr.seg_id,
                    path,
                    encrypted: hdr.is_encrypted(),
                    frames_ok,
                    tail_issue: torn,
                    error: None,
                });
            }
            Err(err) => {
                results.push(WalSegmentInspection {
                    seg_id: hdr.seg_id,
                    path,
                    encrypted: hdr.is_encrypted(),
                    frames_ok,
                    tail_issue: true,
                    error: Some(err.to_string()),
                });
            }
        }
    }
    Ok(results)
}

/// Repariert alle `MFW5`-WAL-Segmente im Verzeichnis gemäß `WalTailPolicy` (`F1.4`, `wal repair`).
///
/// Abgerissene Tails (`Torn`) werden sauber gekürzt; `Ambiguous`-Tails werden je nach
/// `policy` in `quarantine_dir` gesichert (`Quarantine`) oder fail-stop abgelehnt (`Fail`).
/// Darf nur unter gehaltener Verzeichnissperre laufen (`B-39a`).
pub(crate) fn repair_wal_dir(
    env: &crate::io_seam::StoreEnv,
    dir: &Path,
    quarantine_dir: &Path,
    key_manager: Option<&Arc<KeyManager>>,
    policy: WalTailPolicy,
) -> Result<Vec<Mfw5ReplayReport>> {
    replay_wal_dir(env, dir, quarantine_dir, key_manager, policy, |_| ())
}

fn replay_wal_dir(
    env: &crate::io_seam::StoreEnv,
    dir: &Path,
    quarantine_dir: &Path,
    key_manager: Option<&Arc<KeyManager>>,
    policy: WalTailPolicy,
    mut on_batch: impl FnMut(DurableBatch),
) -> Result<Vec<Mfw5ReplayReport>> {
    let segments = list_mfw5_segments(&env.io, dir)?;
    let mut reports = Vec::with_capacity(segments.len());
    let mut expected_seq = CommitSeq::from_wire(1);
    let mut prev_tag = [0u8; 16];
    let unstarted = match segments.last() {
        Some((id, path)) => unstarted_segment(&env.io, path, *id)?,
        None => None,
    };
    let unsealed = unsealed_segment(&segments, unstarted);
    let last_id = segments.last().map(|(id, _)| *id);
    let mut previous_id = None;
    for (seg_id, path) in &segments {
        if let Some(kind) = unstarted.filter(|_| Some(*seg_id) == last_id) {
            // Leere Segmente und Kopfreste räumt das nächste Öffnen weg.
            if kind == UnstartedSegment::HeaderLost {
                let site = (*seg_id, path.as_path());
                let wal_tail_loss =
                    discard_unstarted_segment(&env.io, site, kind, policy, quarantine_dir)?;
                reports.push(Mfw5ReplayReport {
                    wal_torn_tail_total: 1,
                    wal_tail_loss,
                    ..Default::default()
                });
            }
            continue;
        }
        let mut reader = Mfw5SegmentReader::open(
            env,
            path,
            quarantine_dir,
            key_manager,
            policy,
            DurabilityMode::Synced,
            expected_seq,
            prev_tag,
        )?
        .with_facts(SegmentFacts {
            sealed: unsealed != Some(*seg_id),
            confirmed_to: 0,
            // Wo das WAL beginnt, steht nur im `MANIFEST`. Unter dem Checkpoint liegen nach
            // einem Absturz auch einzelne Reste.
            gapless: previous_id.and_then(|id: u32| id.checked_add(1)) == Some(*seg_id),
        })?;
        previous_id = Some(*seg_id);
        while let Some(batch) = reader.next_batch()? {
            expected_seq = CommitSeq::from_wire(batch.commit_seq.as_u64().saturating_add(1));
            on_batch(batch);
        }
        let (_hdr, report) = reader.finish();
        prev_tag = report.last_tag;
        reports.push(report);
    }
    Ok(reports)
}

/// Repariert das WAL in `dir` unter exklusiver Verzeichnissperre (`B-39a`, `D-171`).
///
/// Hält die Sperre für die gesamte Dauer der Reparatur. Ist der Store bereits geöffnet,
/// scheitert der Aufruf mit [`ContextraError::AlreadyLocked`].
pub fn repair_wal(
    dir: &Path,
    key_manager: Option<&Arc<KeyManager>>,
    policy: WalTailPolicy,
) -> Result<OpenReport> {
    let _dir_lock = crate::util::StoreDirLock::try_acquire(dir, DurabilityMode::Synced)?
        .ok_or_else(|| ContextraError::AlreadyLocked {
            path: format!("{} (Sperre belegt)", dir.display()).into(),
        })?;
    let env = crate::io_seam::StoreEnv::system();
    let quarantine_dir = dir.join("wal.quarantine");
    let reports = repair_wal_dir(&env, dir, &quarantine_dir, key_manager, policy)?;
    let mut out = OpenReport::default();
    for report in reports {
        out.frames_replayed = out.frames_replayed.saturating_add(report.frames_replayed);
        out.wal_torn_tail_total = out
            .wal_torn_tail_total
            .saturating_add(report.wal_torn_tail_total);
        out.recovered_with_loss |= report.recovered_with_loss;
        if let Some(loss) = report.wal_tail_loss {
            out.wal_tail_loss = Some(loss);
        }
        if let Some(seq) = report.last_seq {
            if seq > out.visible_seq {
                out.visible_seq = seq;
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod damage_tests;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use std::io::Write;

    fn sample_batch(seq: u64, ts_ms: u64) -> DurableBatch {
        DurableBatch {
            commit_seq: CommitSeq::from_wire(seq),
            commit_unix_ms: ts_ms,
            ops: vec![
                WalOp::PutRecord {
                    tenant: TenantId::try_new(1).unwrap(),
                    col: CatalogColId(2),
                    gen: GenerationId(seq),
                    slot: ChunkSlot(seq as u32),
                    record_bytes: Bytes::from_static(b"rec-bytes"),
                },
                WalOp::PutManifest {
                    tenant: TenantId::try_new(1).unwrap(),
                    col: CatalogColId(2),
                    expected_version: Some(seq - 1),
                    doc_key: DocKey::try_new(b"doc-1".to_vec()).unwrap(),
                    manifest_bytes: Bytes::from_static(b"man-bytes"),
                },
            ],
            applied_bytes: 128,
        }
    }

    /// `D-183`: Nur ein abgerissener `MFW5`-Header ohne Inhalt dahinter gilt als unbegonnen.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn unstarted_segment_bleibt_bei_fremdem_inhalt_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let seg = dir.path().join("wal_000001.wal");
        let io = crate::io_seam::StoreEnv::system().io;
        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(7),
            seg_id: 1,
        }
        .encode();
        let classify = |head: &[u8], tail: &[u8]| {
            let mut bytes = head.to_vec();
            bytes.resize(4096, 0);
            bytes.extend_from_slice(tail);
            std::fs::write(&seg, bytes).unwrap();
            unstarted_segment(&io, &seg, 1).unwrap()
        };
        assert_eq!(classify(&[], &[]), Some(UnstartedSegment::Blank));
        for cut in 1..=20 {
            assert_eq!(
                classify(&hdr[..cut], &[]),
                Some(UnstartedSegment::TornHeader),
                "Schnitt bei {cut}"
            );
        }
        assert_eq!(classify(&hdr, &[]), None, "gültiger Header");
        assert_eq!(classify(&hdr[..10], &[1]), None, "Inhalt hinter dem Header");
        assert_eq!(classify(b"MFW4", &[]), None, "älteres Format");
        assert_eq!(
            classify(&[], &[1]),
            Some(UnstartedSegment::HeaderLost),
            "Rest ohne Header und ohne Frame"
        );
        for durable_to in [0, 24] {
            let site = FrameSite {
                seg_id: 1,
                offset: 4096,
                durable_to,
                prev_tag: &[0; 16],
            };
            let (frame, _) = encode_frame(&sample_batch(1, 1), site, &[0; 8], 0, None).unwrap();
            assert_eq!(classify(&[], &frame), None, "Frame ohne Header");
        }
        let mut fremde_version = hdr;
        fremde_version[4] = MFW5_FORMAT_VERSION + 1;
        assert_eq!(classify(&fremde_version, &[]), None, "fremde Version");
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn mfw5_plaintext_and_aead_roundtrip_and_three_way_tail() {
        let dir = tempfile::tempdir().unwrap();
        let seg = dir.path().join("000001.wal");
        let qdir = dir.path().join("wal.quarantine");

        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        let b1 = sample_batch(1, 1000);
        let b2 = sample_batch(2, 1005);
        let (f1, _) = encode_frame(
            &b1,
            FrameSite::after_confirmed(1, 24, &[0u8; 16]),
            &[0u8; 8],
            0,
            None,
        )
        .unwrap();
        let off2 = 24 + f1.len() as u64;
        let (f2, _) = encode_frame(
            &b2,
            FrameSite::after_confirmed(1, off2, &[0u8; 16]),
            &[0u8; 8],
            1,
            None,
        )
        .unwrap();

        {
            let mut f = std::fs::File::create(&seg).unwrap();
            f.write_all(&hdr.encode()).unwrap();
            f.write_all(&f1).unwrap();
            f.write_all(&f2).unwrap();
            // Torn-Rest: unvollständiger Frame-Präfix (Nicht-Nullbytes; Nullen bis EOF wären CleanEof nach SPEC-HO B4)
            f.write_all(&[0xAAu8; 5]).unwrap();
        }

        let mut replayed = Vec::new();
        let (_, rep) = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            None,
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |b| {
                replayed.push(b);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(replayed.len(), 2);
        assert_eq!(rep.wal_torn_tail_total, 1);
        assert!(rep.wal_tail_loss.is_none());

        // Jetzt einen Ambiguous-Frame anhängen (sync + len + !len gültig, CRC defekt).
        let valid_len = std::fs::metadata(&seg).unwrap().len();
        let (mut bad_last, _) = encode_frame(
            &sample_batch(3, 1010),
            FrameSite::after_confirmed(1, valid_len, &[0u8; 16]),
            &[0u8; 8],
            2,
            None,
        )
        .unwrap();
        bad_last[FRAME_HEAD_LEN + 4] ^= 0xFF; // Korrupt Payload -> CRC mismatch
        {
            let mut f = std::fs::OpenOptions::new().append(true).open(&seg).unwrap();
            f.write_all(&bad_last).unwrap();
        }

        // Fail policy bricht fail-stop mit WalTailAmbiguous ab und tastet Datei nicht an:
        let err = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            None,
            WalTailPolicy::Fail,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        )
        .unwrap_err();
        assert!(
            matches!(err, ContextraError::WalTailAmbiguous(_)),
            "{err:?}"
        );

        // Quarantine policy sichert Rohbytes nach wal.quarantine/ und setzt OpenReport-Feld:
        let (_, rep_q) = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            None,
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        )
        .unwrap();
        let loss = rep_q.wal_tail_loss.expect("wal_tail_loss must be set");
        assert!(loss.quarantine_path.exists());
        assert_eq!(std::fs::metadata(&seg).unwrap().len(), valid_len);

        // Corrupt middle frame: defekter Frame gefolgt von gültigem Frame => IMMER fail-stop!
        let (f3_corrupt, _) = encode_frame(
            &sample_batch(3, 1010),
            FrameSite::after_confirmed(1, valid_len, &[0u8; 16]),
            &[0u8; 8],
            2,
            None,
        )
        .unwrap();
        let mut mid_bad = f3_corrupt.clone();
        mid_bad[FRAME_HEAD_LEN + 4] ^= 0xAA;
        let off4 = valid_len + mid_bad.len() as u64;
        let (f4_valid, _) = encode_frame(
            &sample_batch(4, 1020),
            FrameSite::after_confirmed(1, off4, &[0u8; 16]),
            &[0u8; 8],
            3,
            None,
        )
        .unwrap();
        {
            let mut f = std::fs::OpenOptions::new().append(true).open(&seg).unwrap();
            f.write_all(&mid_bad).unwrap();
            f.write_all(&f4_valid).unwrap();
        }
        let corrupt_err = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            None,
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        )
        .unwrap_err();
        assert!(
            matches!(corrupt_err, ContextraError::WalCorruption { .. }),
            "{corrupt_err:?}"
        );
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn mfw5_aead_chained_roundtrip_and_downgrade_rejection() {
        let dir = tempfile::tempdir().unwrap();
        let seg = dir.path().join("000001_enc.wal");
        let qdir = dir.path().join("wal.quarantine");
        let km = Arc::new(KeyManager::try_new("top-secret", b"salt-v3-aead").unwrap());
        let boot_random = [0x42u8; 8];

        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: MFW5_FLAG_ENCRYPTED,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        let (f1, tag1) = encode_frame(
            &sample_batch(1, 10),
            FrameSite::after_confirmed(1, 24, &[0u8; 16]),
            &boot_random,
            0,
            Some(&km),
        )
        .unwrap();
        let off2 = 24 + f1.len() as u64;
        let (f2, tag2) = encode_frame(
            &sample_batch(2, 20),
            FrameSite::after_confirmed(1, off2, &tag1),
            &boot_random,
            1,
            Some(&km),
        )
        .unwrap();

        {
            let mut f = std::fs::File::create(&seg).unwrap();
            f.write_all(&hdr.encode()).unwrap();
            f.write_all(&f1).unwrap();
            f.write_all(&f2).unwrap();
        }

        let mut out = Vec::new();
        let (_, rep) = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            Some(&km),
            WalTailPolicy::Fail,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |b| {
                out.push(b);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(out.len(), 2);
        assert_eq!(rep.last_tag, tag2);

        // Downgrade-Schutz I-11: Klartext-Segment bei aktivem KeyManager abgelehnt.
        let plain_seg = dir.path().join("plain.wal");
        let plain_hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        std::fs::write(&plain_seg, plain_hdr.encode()).unwrap();
        let err = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &plain_seg,
            &qdir,
            Some(&km),
            WalTailPolicy::Fail,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        )
        .unwrap_err();
        assert!(
            matches!(err, ContextraError::UnsupportedStoreVersion { .. }),
            "{err:?}"
        );
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn mfw5_rejects_legacy_headers_and_i_wal_1_seq_gaps() {
        let dir = tempfile::tempdir().unwrap();
        let qdir = dir.path().join("wal.quarantine");
        for magic in [b"MFW2", b"MFW3", b"MFW4"] {
            let mut bytes = [0u8; 24];
            bytes[0..4].copy_from_slice(magic);
            let p = dir
                .path()
                .join(format!("{}.wal", std::str::from_utf8(magic).unwrap()));
            std::fs::write(&p, bytes).unwrap();
            let err = replay_segment_streaming(
                &crate::io_seam::StoreEnv::system(),
                &p,
                &qdir,
                None,
                WalTailPolicy::Fail,
                DurabilityMode::Synced,
                CommitSeq::from_wire(1),
                [0u8; 16],
                |_| Ok(()),
            )
            .unwrap_err();
            assert!(matches!(
                err,
                ContextraError::UnsupportedStoreVersion { .. }
            ));
        }

        // Sequenzlücke 1 -> 3 bricht I-WAL-1
        let seg = dir.path().join("gap.wal");
        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        let (f1, _) = encode_frame(
            &sample_batch(1, 10),
            FrameSite::after_confirmed(1, 24, &[0u8; 16]),
            &[0u8; 8],
            0,
            None,
        )
        .unwrap();
        let off2 = 24 + f1.len() as u64;
        let (f3, _) = encode_frame(
            &sample_batch(3, 20),
            FrameSite::after_confirmed(1, off2, &[0u8; 16]),
            &[0u8; 8],
            1,
            None,
        )
        .unwrap();
        {
            let mut f = std::fs::File::create(&seg).unwrap();
            f.write_all(&hdr.encode()).unwrap();
            f.write_all(&f1).unwrap();
            f.write_all(&f3).unwrap();
        }
        let err = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            None,
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        )
        .unwrap_err();
        assert!(
            matches!(err, ContextraError::WalCorruption { .. }),
            "{err:?}"
        );
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn f14_wal_inspect_and_repair_handles_torn_tail() {
        let dir = tempfile::tempdir().unwrap();
        let seg = dir.path().join("wal_00000001.wal");
        let qdir = dir.path().join("wal.quarantine");
        let io = crate::io_seam::StoreEnv::system().io;

        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        let b1 = sample_batch(1, 1_000);
        let b2 = sample_batch(2, 2_000);
        let (f1, _) = encode_frame(
            &b1,
            FrameSite::after_confirmed(1, MFW5_HEADER_LEN as u64, &[0u8; 16]),
            &[0u8; 8],
            1,
            None,
        )
        .unwrap();
        let (f2, _) = encode_frame(
            &b2,
            FrameSite::after_confirmed(1, (MFW5_HEADER_LEN + f1.len()) as u64, &[0u8; 16]),
            &[0u8; 8],
            2,
            None,
        )
        .unwrap();

        let mut raw = hdr.encode().to_vec();
        raw.extend_from_slice(&f1);
        // Zweiten Frame abschneiden (Torn Tail):
        raw.extend_from_slice(&f2[..f2.len() / 2]);
        std::fs::write(&seg, &raw).unwrap();

        // 1. `inspect_wal_dir` ist rein lesend und verändert keine Bytes:
        let inspected = inspect_wal_dir(&io, dir.path(), None).unwrap();
        assert_eq!(inspected.len(), 1);
        assert_eq!(inspected[0].frames_ok, 1);
        assert!(inspected[0].tail_issue);
        assert_eq!(std::fs::read(&seg).unwrap(), raw);

        // 2. `repair_wal_dir` kürzt den abgerissenen Tail sauber:
        let reports = repair_wal_dir(
            &crate::io_seam::StoreEnv::system(),
            dir.path(),
            &qdir,
            None,
            WalTailPolicy::Quarantine,
        )
        .unwrap();
        assert_eq!(reports.len(), 1);
        assert_eq!(reports[0].frames_replayed, 1);
        assert!(reports[0].wal_torn_tail_total > 0);

        // 3. Danach ist das Segment sauber:
        let after = inspect_wal_dir(&io, dir.path(), None).unwrap();
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].frames_ok, 1);
        assert!(!after[0].tail_issue);
        assert!(after[0].error.is_none());
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn zero_tail_is_clean_eof() {
        let dir = tempfile::tempdir().unwrap();
        let qdir = dir.path().join("wal.quarantine");
        let seg = dir.path().join("wal_000001.wal");
        let io = crate::io_seam::StoreEnv::system().io;

        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        let b1 = sample_batch(1, 1_000);
        let (f1, _) = encode_frame(
            &b1,
            FrameSite::after_confirmed(1, MFW5_HEADER_LEN as u64, &[0u8; 16]),
            &[0u8; 8],
            1,
            None,
        )
        .unwrap();

        let mut raw = hdr.encode().to_vec();
        raw.extend_from_slice(&f1);
        let logical_end = raw.len() as u64;
        // Vorab genullter Tail über mehr als einen 1-MiB-Leseblock hinaus:
        raw.resize(raw.len() + STREAM_READ_CHUNK_BYTES + 4096, 0u8);
        std::fs::write(&seg, &raw).unwrap();

        // 1. `inspect_frame_slice` wertet Nullen als `CleanEof`:
        assert!(matches!(
            inspect_frame_slice(&[0u8; 64], hdr, logical_end, &[0u8; 16], None),
            FrameCheck::CleanEof
        ));
        assert!(matches!(
            inspect_frame_slice(&[0u8; 3], hdr, logical_end, &[0u8; 16], None),
            FrameCheck::CleanEof
        ));

        // 2. `inspect_wal_dir` meldet kein `tail_issue` bei Nullen bis EOF:
        let inspected = inspect_wal_dir(&io, dir.path(), None).unwrap();
        assert_eq!(inspected.len(), 1);
        assert_eq!(inspected[0].frames_ok, 1);
        assert!(!inspected[0].tail_issue);
        assert!(inspected[0].error.is_none());

        // 3. `replay_segment_streaming` zählt keinen Torn-Tail und kürzt die Vorabfüllung nicht:
        let mut replayed = Vec::new();
        let (_h, rep) = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            None,
            WalTailPolicy::Fail,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |b| {
                replayed.push(b);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(replayed.len(), 1);
        assert_eq!(rep.wal_torn_tail_total, 0);
        assert_eq!(rep.valid_end_offset, logical_end);
        assert!(!rep.recovered_with_loss);
    }

    /// Segment mit `n` Frames; liefert Rohbytes und die Startoffsets aller Frames plus Dateiende.
    fn segment_mit_frames(n: u64, km: Option<&KeyManager>) -> (Vec<u8>, Vec<usize>) {
        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: if km.is_some() { MFW5_FLAG_ENCRYPTED } else { 0 },
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        let mut raw = hdr.encode().to_vec();
        let mut grenzen = vec![raw.len()];
        let mut tag = [0u8; 16];
        for seq in 1..=n {
            let (f, t) = encode_frame(
                &sample_batch(seq, 1_000 + seq),
                FrameSite::after_confirmed(1, raw.len() as u64, &tag),
                &[0x42u8; 8],
                seq as u32,
                km,
            )
            .unwrap();
            if km.is_some() {
                tag = t;
            }
            raw.extend_from_slice(&f);
            grenzen.push(raw.len());
        }
        (raw, grenzen)
    }

    fn replay_fail(seg: &Path, km: Option<&Arc<KeyManager>>) -> Result<u64> {
        let mut n = 0u64;
        replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            seg,
            &seg.with_extension("quarantine"),
            km,
            WalTailPolicy::Fail,
            DurabilityMode::Buffered,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| {
                n += 1;
                Ok(())
            },
        )?;
        Ok(n)
    }

    fn scan_readonly(seg: &Path, km: Option<&Arc<KeyManager>>) -> Result<u64> {
        let mut n = 0u64;
        scan_segment_readonly(
            &crate::io_seam::StoreEnv::system().io,
            seg,
            km,
            [0u8; 16],
            |_| {
                n += 1;
                Ok(true)
            },
        )?;
        Ok(n)
    }

    /// Jedes Bit jedes Frames, dem noch ein gültiger Frame folgt, einzeln gekippt.
    fn bitflips_vor_dem_letzten_frame(
        km: Option<&Arc<KeyManager>>,
        pruefe: impl Fn(&Path, &[u8]) -> Option<String>,
    ) {
        let dir = tempfile::tempdir().unwrap();
        let seg = dir.path().join("flip.wal");
        let (raw, grenzen) = segment_mit_frames(3, km.map(Arc::as_ref));
        let mut verstoesse = Vec::new();
        for byte in grenzen[0]..grenzen[2] {
            for bit in 0..8 {
                let mut defekt = raw.clone();
                defekt[byte] ^= 1 << bit;
                std::fs::write(&seg, &defekt).unwrap();
                if let Some(v) = pruefe(&seg, &defekt) {
                    verstoesse.push(format!("Byte {byte} Bit {bit}: {v}"));
                }
            }
        }
        assert!(
            verstoesse.is_empty(),
            "{} Verstöße, erste: {:#?}",
            verstoesse.len(),
            verstoesse.iter().take(8).collect::<Vec<_>>()
        );
    }

    fn pruefe_replay(km: Option<&Arc<KeyManager>>) {
        bitflips_vor_dem_letzten_frame(km, |seg, defekt| match replay_fail(seg, km) {
            Ok(n) => Some(format!("Replay meldet Ok mit {n} Frames")),
            Err(_) if std::fs::read(seg).unwrap() != defekt => {
                Some("Replay hat das beschädigte Segment verändert".into())
            }
            Err(_) => None,
        });
    }

    fn pruefe_scan(km: Option<&Arc<KeyManager>>) {
        bitflips_vor_dem_letzten_frame(km, |seg, _| match scan_readonly(seg, km) {
            Ok(n) => Some(format!("Scan meldet Ok mit {n} von 3 Frames")),
            Err(_) => None,
        });
    }

    fn test_km() -> Arc<KeyManager> {
        Arc::new(KeyManager::try_new("top-secret", b"salt-bitflip-matrix").unwrap())
    }

    /// `I-10`: Schaden vor einem gültigen Frame ist nie ein Torn Tail.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
    fn bitflip_vor_dem_letzten_frame_stoppt_replay_klartext() {
        pruefe_replay(None);
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
    fn bitflip_vor_dem_letzten_frame_stoppt_replay_aead() {
        pruefe_replay(Some(&test_km()));
    }

    /// Gate A-7: `verify-erased` liest das WAL über diesen Scan. `Ok` nach einem
    /// vorzeitigen Halt würde ungelesene Frames als gelöscht bezeugen.
    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
    fn bitflip_vor_dem_letzten_frame_stoppt_readonly_scan_klartext() {
        pruefe_scan(None);
    }

    #[test]
    #[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
    fn bitflip_vor_dem_letzten_frame_stoppt_readonly_scan_aead() {
        pruefe_scan(Some(&test_km()));
    }

    /// Gate A-1 / `D-183`: Abbruch an jedem Byte liefert genau die vollständigen Frames.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn schnitt_an_jedem_byte_liefert_genau_die_vollstaendigen_frames() {
        let km = test_km();
        for km in [None, Some(&km)] {
            let dir = tempfile::tempdir().unwrap();
            let seg = dir.path().join("cut.wal");
            let (raw, grenzen) = segment_mit_frames(3, km.map(Arc::as_ref));
            for cut in grenzen[0]..=raw.len() {
                let ganz = grenzen.iter().skip(1).filter(|&&ende| ende <= cut).count();
                std::fs::write(&seg, &raw[..cut]).unwrap();
                assert_eq!(
                    scan_readonly(&seg, km).unwrap(),
                    ganz as u64,
                    "Scan, Schnitt {cut}"
                );
                assert_eq!(std::fs::metadata(&seg).unwrap().len(), cut as u64);
                assert_eq!(
                    replay_fail(&seg, km).unwrap(),
                    ganz as u64,
                    "Replay, Schnitt {cut}"
                );
                assert_eq!(
                    std::fs::metadata(&seg).unwrap().len(),
                    grenzen[ganz] as u64,
                    "Tail nach Schnitt {cut} muss exakt bis zur Framegrenze gekürzt sein"
                );
            }
        }
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn zero_hole_followed_by_valid_frame_is_corruption() {
        let dir = tempfile::tempdir().unwrap();
        let qdir = dir.path().join("wal.quarantine");
        let seg = dir.path().join("wal_000001.wal");

        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        let b1 = sample_batch(1, 1_000);
        let b2 = sample_batch(2, 2_000);
        let (f1, _) = encode_frame(
            &b1,
            FrameSite::after_confirmed(1, MFW5_HEADER_LEN as u64, &[0u8; 16]),
            &[0u8; 8],
            1,
            None,
        )
        .unwrap();
        let zero_hole = 64usize;
        let off2 = (MFW5_HEADER_LEN + f1.len() + zero_hole) as u64;
        let (f2, _) = encode_frame(
            &b2,
            FrameSite::after_confirmed(1, off2, &[0u8; 16]),
            &[0u8; 8],
            2,
            None,
        )
        .unwrap();

        let mut raw = hdr.encode().to_vec();
        raw.extend_from_slice(&f1);
        raw.resize(raw.len() + zero_hole, 0u8);
        raw.extend_from_slice(&f2);
        std::fs::write(&seg, &raw).unwrap();

        let err = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            None,
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| Ok(()),
        )
        .unwrap_err();
        assert!(matches!(err, ContextraError::WalCorruption { .. }));
    }
    /// `B-584`: Frames an Seitengrenzen werden gelesen, neu geschrieben bleibt jeder Offset
    /// erhalten, und eine zerrissene Füllung ist ein Tail, keine Korruption.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn ausgerichtete_frames_werden_gelesen_und_offsets_bleiben_erhalten() {
        let km = test_km();
        for km in [None, Some(&km)] {
            let dir = tempfile::tempdir().unwrap();
            let seg = dir.path().join("wal_000001.wal");
            let hdr = Mfw5Header {
                version: MFW5_FORMAT_VERSION,
                flags: if km.is_some() { MFW5_FLAG_ENCRYPTED } else { 0 },
                first_seq: CommitSeq::from_wire(1),
                seg_id: 1,
            };
            let mut raw = hdr.encode().to_vec();
            let mut tag = [0u8; 16];
            for seq in 1..=3u64 {
                let durable_to = if seq > 1 { raw.len() as u64 } else { 0 };
                if seq > 1 {
                    raw.resize(raw.len().next_multiple_of(4096), 0);
                }
                let (frame, next) = encode_frame(
                    &sample_batch(seq, 1_000 + seq),
                    FrameSite {
                        seg_id: 1,
                        offset: raw.len() as u64,
                        durable_to,
                        prev_tag: &tag,
                    },
                    &[0x42u8; 8],
                    seq as u32,
                    km.map(Arc::as_ref),
                )
                .unwrap();
                tag = next;
                raw.extend_from_slice(&frame);
            }
            std::fs::write(&seg, &raw).unwrap();
            assert_eq!(scan_readonly(&seg, km).unwrap(), 3);
            let inspected =
                inspect_wal_dir(&crate::io_seam::StoreEnv::system().io, dir.path(), km).unwrap();
            assert!(!inspected[0].tail_issue, "{inspected:?}");

            let env = crate::io_seam::StoreEnv::system();
            let reader = Mfw5SegmentReader::open(
                &env,
                &seg,
                &dir.path().join("q"),
                km,
                WalTailPolicy::Fail,
                DurabilityMode::Synced,
                CommitSeq::from_wire(1),
                [0u8; 16],
            )
            .unwrap();
            let (res, _) =
                reader.rewrite_durable(RewriteTarget::NewFile(dir.path().join("neu.tmp")));
            res.unwrap();
            assert_eq!(std::fs::read(&seg).unwrap(), raw);

            // Dritter Frame zerrissen: nur sein Anfang steht hinter der Füllung.
            raw.truncate(8192 + 10);
            std::fs::write(&seg, &raw).unwrap();
            assert_eq!(replay_fail(&seg, km).unwrap(), 2);
        }
    }

    /// `B-547`: 10 000 Frames werden vollständig gelesen, in Stapel gezählt und die
    /// Dekodierzeit wird gemessen. Die Zeitgrenze von 500 ms gilt nur im Release-Profil.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn crash_open_10k_frames_unter_500ms() {
        let dir = tempfile::tempdir().unwrap();
        let seg = dir.path().join("wal_00000001.wal");
        let qdir = dir.path().join("wal.quarantine");
        let hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: 0,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        const FRAMES: u64 = 10_000;
        let mut raw = hdr.encode().to_vec();
        for seq in 1..=FRAMES {
            let b = sample_batch(seq, seq);
            let (f, _) = encode_frame(
                &b,
                FrameSite::after_confirmed(1, raw.len() as u64, &[0u8; 16]),
                &[0u8; 8],
                u32::try_from(seq).unwrap(),
                None,
            )
            .unwrap();
            raw.extend_from_slice(&f);
        }
        std::fs::write(&seg, &raw).unwrap();

        let clock = contextra_ports::clock::SystemClock::new();
        let start = contextra_ports::clock::Clock::monotonic_nanos(&clock);
        let mut seen = 0u64;
        let (_, rep) = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg,
            &qdir,
            None,
            WalTailPolicy::Quarantine,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |_| {
                seen += 1;
                Ok(())
            },
        )
        .unwrap();
        let elapsed = std::time::Duration::from_nanos(
            contextra_ports::clock::Clock::monotonic_nanos(&clock) - start,
        );
        assert_eq!(seen, FRAMES);
        assert_eq!(rep.frames_replayed, FRAMES);
        assert_eq!(
            rep.batches_replayed(),
            FRAMES.div_ceil(REPLAY_BATCH_FRAMES as u64)
        );
        assert!(rep.decode_elapsed_ns > 0, "Dekodierzeit nicht gemessen");
        assert!(u128::from(rep.decode_elapsed_ns) <= elapsed.as_nanos());
        #[cfg(not(debug_assertions))]
        assert!(elapsed.as_millis() < 500, "Replay dauerte {elapsed:?}");
    }

    #[test]
    fn put_sealed_vector_payload_roundtrip() {
        let batch = DurableBatch {
            commit_seq: CommitSeq::from_wire(7),
            commit_unix_ms: 1_700_000_000_000,
            ops: vec![WalOp::PutSealedVector {
                tenant: TenantId(2),
                col: CatalogColId(5),
                slot: ChunkSlot(11),
                dim: 8,
                sealed_bytes: Bytes::from_static(b"\x81sealed-vector-envelope"),
            }],
            applied_bytes: 0,
        };
        let encoded = encode_batch_payload(&batch).unwrap();
        let decoded = decode_batch_payload(&encoded, 0).unwrap();
        assert_eq!(decoded.commit_seq, batch.commit_seq);
        assert_eq!(decoded.commit_unix_ms, batch.commit_unix_ms);
        assert_eq!(decoded.ops, batch.ops);
    }

    #[test]
    fn drop_collection_payload_roundtrip() {
        let batch = DurableBatch {
            commit_seq: CommitSeq::from_wire(19),
            commit_unix_ms: 1_700_000_000_123,
            ops: vec![WalOp::DropCollection {
                tenant: TenantId(42),
                col: CatalogColId(7),
            }],
            applied_bytes: 0,
        };
        let encoded = encode_batch_payload(&batch).unwrap();
        // 20-Byte-Kopf + 13-Byte-DropCollection (Tag 0x08 + u64le + u32le)
        assert_eq!(encoded.len(), 20 + 13);
        assert_eq!(encoded.get(20).copied(), Some(0x08));
        let decoded = decode_batch_payload(&encoded, 0).unwrap();
        assert_eq!(decoded.commit_seq, batch.commit_seq);
        assert_eq!(decoded.commit_unix_ms, batch.commit_unix_ms);
        assert_eq!(decoded.ops, batch.ops);
    }

    /// `B-304` / `D-229`: WAL-Domänentrennung über Flag `0x03` (`Domain::Wal`),
    /// Rückwärtskompatibilität für Bestands-WAL mit `0x01`, Ablehnung von `0x02` ohne `0x01`.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn wal_domain_key_separation_flag_0x03_legacy_0x01_and_invalid_0x02() {
        let dir = tempfile::tempdir().unwrap();
        let qdir = dir.path().join("wal.quarantine");
        let io = crate::io_seam::StoreEnv::system().io;
        let store_km = Arc::new(KeyManager::try_new("top-secret", b"salt-b304-domain").unwrap());
        let wal_km = derive_wal_key(&store_km).unwrap();
        let boot_random = [0x99u8; 8];

        // 1. Flag 0x03: verschlüsselt mit `Domain::Wal`.
        let seg_new = dir.path().join("wal_000001.wal");
        let hdr_new = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: MFW5_FLAG_ENCRYPTED | MFW5_FLAG_DERIVED_WAL_KEY,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 1,
        };
        assert_eq!(hdr_new.flags, 0x03);
        assert!(hdr_new.is_encrypted());
        assert!(hdr_new.uses_derived_wal_key());
        assert_eq!(Mfw5Header::decode(&hdr_new.encode()).unwrap(), hdr_new);

        let b1 = sample_batch(1, 1_000);
        let b2 = sample_batch(2, 1_005);
        let (f1, tag1) = encode_frame(
            &b1,
            FrameSite::after_confirmed(1, MFW5_HEADER_LEN as u64, &[0u8; 16]),
            &boot_random,
            0,
            Some(&wal_km),
        )
        .unwrap();
        let off2 = MFW5_HEADER_LEN as u64 + f1.len() as u64;
        let (f2, tag2) = encode_frame(
            &b2,
            FrameSite::after_confirmed(1, off2, &tag1),
            &boot_random,
            1,
            Some(&wal_km),
        )
        .unwrap();

        // Entschlüsselung mit rohem Store-DEK scheitert; mit `Domain::Wal` gelingt sie.
        assert!(matches!(
            inspect_frame_slice(
                &f1,
                hdr_new,
                MFW5_HEADER_LEN as u64,
                &[0u8; 16],
                Some(&store_km),
            ),
            FrameCheck::Damaged(_)
        ));
        assert!(matches!(
            inspect_frame_slice(
                &f1,
                hdr_new,
                MFW5_HEADER_LEN as u64,
                &[0u8; 16],
                Some(&wal_km),
            ),
            FrameCheck::Valid { .. }
        ));

        {
            let mut f = std::fs::File::create(&seg_new).unwrap();
            f.write_all(&hdr_new.encode()).unwrap();
            f.write_all(&f1).unwrap();
            f.write_all(&f2).unwrap();
        }

        // Streaming-Replay und Readonly-Scan leiten `Domain::Wal` aus dem Store-DEK ab.
        let mut replayed = Vec::new();
        let (decoded_hdr, rep) = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg_new,
            &qdir,
            Some(&store_km),
            WalTailPolicy::Fail,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |b| {
                replayed.push(b);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(decoded_hdr, hdr_new);
        assert_eq!(replayed.len(), 2);
        assert_eq!(rep.last_tag, tag2);

        let mut scanned = 0u64;
        let scan_tag = scan_segment_readonly(&io, &seg_new, Some(&store_km), [0u8; 16], |_| {
            scanned += 1;
            Ok(true)
        })
        .unwrap();
        assert_eq!(scanned, 2);
        assert_eq!(scan_tag, tag2);

        // 2. Alt-WAL mit Flag 0x01 (roher Store-DEK) bleibt rückwärtskompatibel lesbar.
        let seg_old = dir.path().join("wal_000002.wal");
        let hdr_old = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: MFW5_FLAG_ENCRYPTED,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 2,
        };
        assert!(!hdr_old.uses_derived_wal_key());
        let (f_old, tag_old) = encode_frame(
            &b1,
            FrameSite::after_confirmed(2, MFW5_HEADER_LEN as u64, &[0u8; 16]),
            &boot_random,
            0,
            Some(&store_km),
        )
        .unwrap();
        {
            let mut f = std::fs::File::create(&seg_old).unwrap();
            f.write_all(&hdr_old.encode()).unwrap();
            f.write_all(&f_old).unwrap();
        }
        let mut old_replayed = Vec::new();
        let (_, old_rep) = replay_segment_streaming(
            &crate::io_seam::StoreEnv::system(),
            &seg_old,
            &qdir,
            Some(&store_km),
            WalTailPolicy::Fail,
            DurabilityMode::Synced,
            CommitSeq::from_wire(1),
            [0u8; 16],
            |b| {
                old_replayed.push(b);
                Ok(())
            },
        )
        .unwrap();
        assert_eq!(old_replayed.len(), 1);
        assert_eq!(old_rep.last_tag, tag_old);

        let mut old_scanned = 0u64;
        let old_scan_tag = scan_segment_readonly(&io, &seg_old, Some(&store_km), [0u8; 16], |_| {
            old_scanned += 1;
            Ok(true)
        })
        .unwrap();
        assert_eq!(old_scanned, 1);
        assert_eq!(old_scan_tag, tag_old);

        // 3. Flag 0x02 ohne 0x01 wird fail-closed abgelehnt.
        let bad_hdr = Mfw5Header {
            version: MFW5_FORMAT_VERSION,
            flags: MFW5_FLAG_DERIVED_WAL_KEY,
            first_seq: CommitSeq::from_wire(1),
            seg_id: 3,
        };
        let err = Mfw5Header::decode(&bad_hdr.encode()).unwrap_err();
        assert!(matches!(err, ContextraError::WalCorruption(..)), "{err:?}");
    }
}
