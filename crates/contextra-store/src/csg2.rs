//! Segmentcontainer `CSG2` (`WPS-02`, `PLAN.md` §3.2, `store_format = 8`).
//!
//! Blockweise geprüfter, 64-Byte-ausgerichteter Container für abgeleitete Segmente
//! (Vektor, Text, Sichtbarkeit) mit optionaler blockweiser AEAD-Verschlüsselung.
//!
//! Layout:
//! - Header (64 B): `"CSG2"` | `kind:u8` | `ver:u8` | `flags:u8` | `rsv:u8`
//!   | `tenant:u64le` | `col:u32le` | `gen:u64le` | `slot_lo:u32le` | `slot_hi:u32le`
//!   | `dim:u32le` | `count:u32le` | `blocks:u32le` | `block_size:u32le`
//!   | `hdr_crc:u32le` | `pad[8]`
//! - Body: Blöcke, jeweils 64-Byte-ausgerichtet, CRC32 je Block im Footer-Index (`R-8`).
//! - Footer: `block_index[(offset:u64, len:u32, crc32:u32)]` | `blake3[32]` über Header+Index
//!   | `footer_len:u32` | `"CSGE"`
//!
//! Version 2 (`CSG2_VERSION`): Vektor-Nutzlast mit fester Zeilenbreite (siehe `VectorLayout`).
//! Version 1 (variable Vektorzeilen) wird mit `UnsupportedStoreVersion` abgelehnt.
//! Golden-Fixtures: `tests/fixtures/golden/csg2_v2_*`.

use bytes::Bytes;
use contextra_crypto::KeyManager;
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, GenerationId, Result, SegmentCorruptDetail,
    TenantId,
};
use std::collections::BTreeSet;

/// Vektoreintrag eines Segments: `(slot, dim, values)`.
pub type VectorEntry = (ChunkSlot, u32, Vec<f32>);
/// Dokumentlänge oder Posting: `(slot, wert)`.
pub type SlotCount = (ChunkSlot, u32);
/// Postingliste eines Terms.
pub type TermPostings = (String, Vec<SlotCount>);
/// Sichtbarkeitseintrag: `(slot, ins_seq, ret_seq)`.
pub type VisEntry = (ChunkSlot, CommitSeq, Option<CommitSeq>);

/// Magic-Bytes am Dateianfang.
pub const CSG2_MAGIC: &[u8; 4] = b"CSG2";
/// Magic-Bytes am Dateiende.
pub const CSG2_END_MAGIC: &[u8; 4] = b"CSGE";
/// Aktuelle Container-Version.
/// v2: Vektor-Nutzlast mit fester Zeilenbreite, Bitmap, SQ8 und f32 (V-1); v1 wird abgelehnt.
pub const CSG2_VERSION: u8 = 2;
/// Feste Header-Größe in Bytes.
pub const CSG2_HEADER_LEN: usize = 64;
/// Standard-Blockgröße (64 KiB).
pub const CSG2_DEFAULT_BLOCK_SIZE: u32 = 64 * 1024;
/// Flag-Bit 0: Blöcke sind AEAD-verschlüsselt.
pub const CSG2_FLAG_AEAD: u8 = 1 << 0;

/// Art eines `CSG2`-Segments.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Csg2Kind {
    /// Vektorsegment (SQ8-Region + f32-Region).
    Vector = 1,
    /// Textsegment (Doc-Lengths + Postings).
    Text = 2,
    /// Sichtbarkeits-Delta (`(slot, ins_seq, ret_seq)`).
    Vis = 3,
}

impl Csg2Kind {
    /// Dekodiert ein Wire-Byte in [`Csg2Kind`].
    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            1 => Some(Self::Vector),
            2 => Some(Self::Text),
            3 => Some(Self::Vis),
            _ => None,
        }
    }
}

/// 64-Byte-Header eines `CSG2`-Segments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Csg2Header {
    pub kind: Csg2Kind,
    pub version: u8,
    pub flags: u8,
    pub tenant: TenantId,
    pub col: CatalogColId,
    pub gen: GenerationId,
    pub slot_lo: u32,
    pub slot_hi: u32,
    pub dim: u32,
    pub count: u32,
    pub blocks: u32,
    pub block_size: u32,
}

impl Csg2Header {
    /// Ob die Blöcke AEAD-verschlüsselt sind.
    pub fn is_encrypted(&self) -> bool {
        (self.flags & CSG2_FLAG_AEAD) != 0
    }

    /// Serialisiert den Header in exakt 64 Bytes inkl. Header-CRC32.
    pub fn encode(&self) -> [u8; CSG2_HEADER_LEN] {
        let mut buf = [0u8; CSG2_HEADER_LEN];
        buf[0..4].copy_from_slice(CSG2_MAGIC);
        buf[4] = self.kind as u8;
        buf[5] = self.version;
        buf[6] = self.flags;
        buf[7] = 0; // rsv
        buf[8..16].copy_from_slice(&self.tenant.as_u64().to_le_bytes());
        buf[16..20].copy_from_slice(&self.col.as_u32().to_le_bytes());
        buf[20..28].copy_from_slice(&self.gen.as_u64().to_le_bytes());
        buf[28..32].copy_from_slice(&self.slot_lo.to_le_bytes());
        buf[32..36].copy_from_slice(&self.slot_hi.to_le_bytes());
        buf[36..40].copy_from_slice(&self.dim.to_le_bytes());
        buf[40..44].copy_from_slice(&self.count.to_le_bytes());
        buf[44..48].copy_from_slice(&self.blocks.to_le_bytes());
        buf[48..52].copy_from_slice(&self.block_size.to_le_bytes());
        let crc = crc32fast::hash(&buf[0..52]);
        buf[52..56].copy_from_slice(&crc.to_le_bytes());
        // 56..64: Null-Padding
        buf
    }

    /// Dekodiert und prüft einen 64-Byte-Header.
    pub fn decode(data: &[u8], file: &str) -> Result<Self> {
        let hdr = data
            .get(0..CSG2_HEADER_LEN)
            .ok_or_else(|| corrupt(file, 0, "CSG2 header truncated (< 64 bytes)"))?;
        if hdr.get(0..4) != Some(CSG2_MAGIC.as_slice()) {
            return Err(corrupt(file, 0, "invalid CSG2 magic"));
        }
        let kind_byte = hdr.get(4).copied().unwrap_or(0);
        let kind =
            Csg2Kind::from_u8(kind_byte).ok_or_else(|| corrupt(file, 0, "unknown CSG2 kind"))?;
        let version = hdr.get(5).copied().unwrap_or(0);
        if version != CSG2_VERSION {
            return Err(ContextraError::UnsupportedStoreVersion {
                found: format!("CSG2 version {version}").into_boxed_str(),
            });
        }
        let flags = hdr.get(6).copied().unwrap_or(0);
        let stored_crc = read_u32(hdr, 52, file, 0)?;
        let body_for_crc = hdr
            .get(0..52)
            .ok_or_else(|| corrupt(file, 0, "header slice"))?;
        let computed_crc = crc32fast::hash(body_for_crc);
        if stored_crc != computed_crc {
            return Err(corrupt(file, 0, "CSG2 header CRC mismatch"));
        }
        Ok(Self {
            kind,
            version,
            flags,
            tenant: match read_u64(hdr, 8, file, 0)? {
                0 => TenantId::SYSTEM,
                raw => TenantId::try_new(raw)?,
            },
            col: CatalogColId(read_u32(hdr, 16, file, 0)?),
            gen: GenerationId(read_u64(hdr, 20, file, 0)?),
            slot_lo: read_u32(hdr, 28, file, 0)?,
            slot_hi: read_u32(hdr, 32, file, 0)?,
            dim: read_u32(hdr, 36, file, 0)?,
            count: read_u32(hdr, 40, file, 0)?,
            blocks: read_u32(hdr, 44, file, 0)?,
            block_size: read_u32(hdr, 48, file, 0)?,
        })
    }
}

/// Eintrag im Footer-Blockindex (16 Bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Csg2BlockEntry {
    pub offset: u64,
    pub len: u32,
    pub crc32: u32,
}

fn corrupt(file: &str, block: u32, reason: &str) -> ContextraError {
    ContextraError::SegmentCorrupt(Box::new(SegmentCorruptDetail {
        file: file.into(),
        block,
        reason: reason.into(),
    }))
}

fn read_u32(data: &[u8], off: usize, file: &str, block: u32) -> Result<u32> {
    let slice = data
        .get(off..off.saturating_add(4))
        .ok_or_else(|| corrupt(file, block, "truncated u32"))?;
    let arr: [u8; 4] = slice
        .try_into()
        .map_err(|_| corrupt(file, block, "invalid u32"))?;
    Ok(u32::from_le_bytes(arr))
}

fn read_u64(data: &[u8], off: usize, file: &str, block: u32) -> Result<u64> {
    let slice = data
        .get(off..off.saturating_add(8))
        .ok_or_else(|| corrupt(file, block, "truncated u64"))?;
    let arr: [u8; 8] = slice
        .try_into()
        .map_err(|_| corrupt(file, block, "invalid u64"))?;
    Ok(u64::from_le_bytes(arr))
}

/// Nonce (12 B) und Tag (16 B) vor jedem verschlüsselten Block.
const CSG2_AEAD_OVERHEAD: usize = 12 + 16;

/// AAD eines verschlüsselten Blocks: Header-Bytes und Blockindex (`R-8`, Bindung an Datei und Lage).
fn block_aad(hdr_bytes: &[u8; CSG2_HEADER_LEN], block_idx: u32) -> [u8; CSG2_HEADER_LEN + 4] {
    let mut aad = [0u8; CSG2_HEADER_LEN + 4];
    let (h, i) = aad.split_at_mut(CSG2_HEADER_LEN);
    h.copy_from_slice(hdr_bytes);
    i.copy_from_slice(&block_idx.to_le_bytes());
    aad
}

/// Kodiert Nutzdaten-Blöcke in einen vollständigen `CSG2`-Container inkl. optionaler AEAD-Verschlüsselung.
///
/// Gibt `(container_bytes, blake3_prefix_8)` zurück.
pub fn encode_csg2_container(
    header: Csg2Header,
    raw_payload: &[u8],
    key_manager: Option<&KeyManager>,
) -> Result<(Vec<u8>, [u8; 8])> {
    encode_csg2_container_with_pad(header, [0u8; 8], raw_payload, key_manager)
}

fn encode_csg2_container_with_pad(
    mut header: Csg2Header,
    pad: [u8; 8],
    raw_payload: &[u8],
    key_manager: Option<&KeyManager>,
) -> Result<(Vec<u8>, [u8; 8])> {
    let block_size = if header.block_size == 0 {
        CSG2_DEFAULT_BLOCK_SIZE
    } else {
        header.block_size
    };
    header.block_size = block_size;
    header.version = CSG2_VERSION;
    if key_manager.is_some() {
        header.flags |= CSG2_FLAG_AEAD;
    } else {
        header.flags &= !CSG2_FLAG_AEAD;
    }

    let bs = usize::try_from(block_size).unwrap_or(65536).max(64);
    let chunks: Vec<&[u8]> = if raw_payload.is_empty() {
        Vec::new()
    } else {
        raw_payload.chunks(bs).collect()
    };
    header.blocks = u32::try_from(chunks.len())
        .map_err(|_| ContextraError::Serialization("CSG2 block count overflow".into()))?;

    let mut hdr_bytes = header.encode();
    if let Some(tail) = hdr_bytes.get_mut(56..64) {
        tail.copy_from_slice(&pad);
    }
    let mut out = Vec::with_capacity(CSG2_HEADER_LEN + raw_payload.len() + chunks.len() * 64 + 64);
    out.extend_from_slice(&hdr_bytes);

    let mut index: Vec<Csg2BlockEntry> = Vec::with_capacity(chunks.len());
    for (block_idx, chunk) in (0u32..).zip(chunks) {
        // 64-Byte-Ausrichtung
        let rem = out.len() % 64;
        if rem != 0 {
            out.resize(out.len() + (64 - rem), 0);
        }
        let offset = u64::try_from(out.len())
            .map_err(|_| ContextraError::Serialization("CSG2 offset overflow".into()))?;
        let stored_block: Vec<u8> = if let Some(km) = key_manager {
            // Nonce aus dem Zähler des `KeyManager` (eindeutig je Schlüsselinstanz); AAD bindet
            // den Block an Header und Position, damit vertauschte Blöcke auffallen.
            let (_, nonce) = km.encrypt_auto_nonce(&[])?;
            let aad = block_aad(&hdr_bytes, block_idx);
            let (cipher, tag) = km.encrypt_with_nonce_and_aad(&nonce, &aad, chunk)?;
            let mut b = Vec::with_capacity(CSG2_AEAD_OVERHEAD + cipher.len());
            b.extend_from_slice(&nonce);
            b.extend_from_slice(&tag);
            b.extend_from_slice(&cipher);
            b
        } else {
            chunk.to_vec()
        };
        let crc32 = crc32fast::hash(&stored_block);
        let len = u32::try_from(stored_block.len())
            .map_err(|_| ContextraError::Serialization("CSG2 block len overflow".into()))?;
        out.extend_from_slice(&stored_block);
        index.push(Csg2BlockEntry { offset, len, crc32 });
    }

    // Footer: block_index | blake3[32] | footer_len:u32 | "CSGE"
    let mut idx_bytes = Vec::with_capacity(index.len() * 16);
    for entry in &index {
        idx_bytes.extend_from_slice(&entry.offset.to_le_bytes());
        idx_bytes.extend_from_slice(&entry.len.to_le_bytes());
        idx_bytes.extend_from_slice(&entry.crc32.to_le_bytes());
    }

    let mut hasher = blake3::Hasher::new();
    hasher.update(&hdr_bytes);
    hasher.update(&idx_bytes);
    let digest = hasher.finalize();
    let digest_bytes = digest.as_bytes();

    let footer_len = u32::try_from(idx_bytes.len() + 32 + 4 + 4)
        .map_err(|_| ContextraError::Serialization("CSG2 footer len overflow".into()))?;
    out.extend_from_slice(&idx_bytes);
    out.extend_from_slice(digest_bytes);
    out.extend_from_slice(&footer_len.to_le_bytes());
    out.extend_from_slice(CSG2_END_MAGIC);

    let mut prefix = [0u8; 8];
    prefix.copy_from_slice(&digest_bytes[0..8]);
    Ok((out, prefix))
}

/// O(1)-geöffneter `CSG2`-Leser über `Bytes` (mmap-gestützt oder Heap).
#[derive(Debug, Clone)]
pub struct Csg2Reader {
    file: Box<str>,
    bytes: Bytes,
    header: Csg2Header,
    blocks: Vec<Csg2BlockEntry>,
    blake3_digest: [u8; 32],
}

impl Csg2Reader {
    /// Öffnet und prüft Header, Footer und BLAKE3-Hash in O(1) (Blöcke erst bei `read_block`).
    pub fn open(bytes: Bytes, file: impl Into<Box<str>>) -> Result<Self> {
        let file: Box<str> = file.into();
        let data = bytes.as_ref();
        if data.len() < CSG2_HEADER_LEN + 40 {
            return Err(corrupt(&file, 0, "CSG2 file too short"));
        }
        let header = Csg2Header::decode(data, &file)?;

        let end_magic_off = data.len() - 4;
        if data.get(end_magic_off..) != Some(CSG2_END_MAGIC.as_slice()) {
            return Err(corrupt(&file, 0, "invalid CSG2 end magic"));
        }
        let footer_len = read_u32(data, end_magic_off - 4, &file, 0)?;
        let footer_len_usize =
            usize::try_from(footer_len).map_err(|_| corrupt(&file, 0, "footer_len overflow"))?;
        if footer_len_usize < 40 || footer_len_usize > data.len() - CSG2_HEADER_LEN {
            return Err(corrupt(&file, 0, "invalid CSG2 footer_len"));
        }
        let footer_start = data.len() - footer_len_usize;
        let idx_len = footer_len_usize - 40;
        let expected_idx_len = usize::try_from(header.blocks)
            .unwrap_or(usize::MAX)
            .saturating_mul(16);
        if idx_len != expected_idx_len {
            return Err(corrupt(&file, 0, "CSG2 block index length mismatch"));
        }

        let idx_slice = data
            .get(footer_start..footer_start + idx_len)
            .ok_or_else(|| corrupt(&file, 0, "CSG2 index slice out of bounds"))?;
        let digest_slice = data
            .get(footer_start + idx_len..footer_start + idx_len + 32)
            .ok_or_else(|| corrupt(&file, 0, "CSG2 blake3 slice out of bounds"))?;
        let mut blake3_digest = [0u8; 32];
        blake3_digest.copy_from_slice(digest_slice);

        let hdr_slice = data
            .get(0..CSG2_HEADER_LEN)
            .ok_or_else(|| corrupt(&file, 0, "CSG2 header slice"))?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(hdr_slice);
        hasher.update(idx_slice);
        if hasher.finalize().as_bytes() != &blake3_digest {
            return Err(corrupt(&file, 0, "CSG2 footer BLAKE3 mismatch"));
        }

        let mut blocks = Vec::with_capacity(usize::try_from(header.blocks).unwrap_or(0));
        for i in 0..header.blocks {
            let base = usize::try_from(i).unwrap_or(0) * 16;
            let offset = read_u64(idx_slice, base, &file, i)?;
            let len = read_u32(idx_slice, base + 8, &file, i)?;
            let crc32 = read_u32(idx_slice, base + 12, &file, i)?;
            let end = offset.saturating_add(u64::from(len));
            if offset < CSG2_HEADER_LEN as u64 || end > footer_start as u64 {
                return Err(corrupt(&file, i, "CSG2 block range out of bounds"));
            }
            blocks.push(Csg2BlockEntry { offset, len, crc32 });
        }

        Ok(Self {
            file,
            bytes,
            header,
            blocks,
            blake3_digest,
        })
    }

    /// Liefert den geparsten Header.
    pub fn header(&self) -> &Csg2Header {
        &self.header
    }

    /// Liefert den 8-Byte-BLAKE3-Präfix für `SegmentRef`.
    pub fn blake3_prefix(&self) -> [u8; 8] {
        let mut p = [0u8; 8];
        p.copy_from_slice(&self.blake3_digest[0..8]);
        p
    }

    /// Anzahl der Blöcke.
    pub fn block_count(&self) -> u32 {
        self.header.blocks
    }

    /// Liest und prüft Block `idx` (CRC32 + ggf. AEAD-Entschlüsselung).
    pub fn read_block(&self, idx: u32, key_manager: Option<&KeyManager>) -> Result<Bytes> {
        let entry = self
            .blocks
            .get(usize::try_from(idx).unwrap_or(usize::MAX))
            .ok_or_else(|| corrupt(&self.file, idx, "block index out of range"))?;
        let start = usize::try_from(entry.offset)
            .map_err(|_| corrupt(&self.file, idx, "block offset overflow"))?;
        let end = start
            .checked_add(usize::try_from(entry.len).unwrap_or(usize::MAX))
            .ok_or_else(|| corrupt(&self.file, idx, "block end overflow"))?;
        let slice = self
            .bytes
            .get(start..end)
            .ok_or_else(|| corrupt(&self.file, idx, "block slice out of bounds"))?;
        if crc32fast::hash(slice) != entry.crc32 {
            return Err(corrupt(&self.file, idx, "block CRC32 mismatch"));
        }
        if self.header.is_encrypted() {
            let km = key_manager.ok_or_else(|| {
                corrupt(&self.file, idx, "encrypted CSG2 block without KeyManager")
            })?;
            let nonce_slice = slice
                .get(0..12)
                .ok_or_else(|| corrupt(&self.file, idx, "encrypted block missing nonce"))?;
            let mut nonce = [0u8; 12];
            nonce.copy_from_slice(nonce_slice);
            let mut tag = [0u8; 16];
            tag.copy_from_slice(
                slice
                    .get(12..CSG2_AEAD_OVERHEAD)
                    .ok_or_else(|| corrupt(&self.file, idx, "encrypted block missing tag"))?,
            );
            let cipher = slice
                .get(CSG2_AEAD_OVERHEAD..)
                .ok_or_else(|| corrupt(&self.file, idx, "encrypted block missing ciphertext"))?;
            let aad = block_aad(&self.header.encode(), idx);
            let plain = km
                .decrypt_with_nonce_and_aad(&nonce, &aad, cipher, &tag)
                .map_err(|_| corrupt(&self.file, idx, "AEAD decryption failed"))?;
            Ok(Bytes::from(plain))
        } else {
            Ok(self.bytes.slice(start..end))
        }
    }

    /// Liest und prüft alle Blöcke zusammenhängend.
    pub fn read_all_payload(&self, key_manager: Option<&KeyManager>) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        for idx in 0..self.header.blocks {
            let b = self.read_block(idx, key_manager)?;
            out.extend_from_slice(&b);
        }
        Ok(out)
    }
}

/// Ausrichtung der Regionen in der Vektor-Nutzlast (wie die Blöcke, `R-8`).
const VECTOR_REGION_ALIGN: usize = 64;

fn align_up(n: usize) -> Option<usize> {
    n.checked_add(VECTOR_REGION_ALIGN - 1)
        .map(|v| v / VECTOR_REGION_ALIGN * VECTOR_REGION_ALIGN)
}

/// Feste Zeilenbreite der Vektor-Nutzlast (`CSG2` v2, Store PLAN Schritt 3, V-1).
///
/// Die Nutzlast deckt die Slots `[slot_lo, slot_hi)` dicht ab (`rows = slot_hi - slot_lo`).
/// Zeile `r` gehört zu Slot `slot_lo + r`. Jede Region beginnt 64-Byte-ausgerichtet
/// relativ zum Nutzlast-Anfang, Lücken sind mit Nullen gefüllt:
///
/// 1. `has_vector`: Bitmap, `ceil(rows / 8)` Bytes, Bit `r % 8` von Byte `r / 8`.
/// 2. SQ8-Parameter je Zeile (16 B): `lo:f32le | step:f32le | csum:f32le | norm_sq:f32le`.
///    Kalibrierung je Vektor wie `contextra-vector` (`flat.rs`, `quantize_into`):
///    `lo = min`, `step = (max - min) / 255`, `cᵢ = round((xᵢ - lo) / step)` (bei `step = 0`
///    alle `cᵢ = 0`), `csum = Σ cᵢ`, `norm_sq = Σ (lo + step · cᵢ)²`.
/// 3. SQ8-Codes: `rows × dim` Bytes.
/// 4. f32-Werte: `rows × dim` × `f32le`.
///
/// Zeilen ohne Vektor (Lücke oder `D-99`-gesperrter Slot) haben Bit 0 und nur Nullen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct VectorLayout {
    rows: usize,
    dim: usize,
    params_off: usize,
    codes_off: usize,
    f32_off: usize,
    total: usize,
}

impl VectorLayout {
    fn new(rows: usize, dim: usize) -> Option<Self> {
        let bitmap_len = rows.div_ceil(8);
        let params_off = align_up(bitmap_len)?;
        let codes_off = align_up(params_off.checked_add(rows.checked_mul(SQ8_PARAMS_LEN)?)?)?;
        let cells = rows.checked_mul(dim)?;
        let f32_off = align_up(codes_off.checked_add(cells)?)?;
        let total = f32_off.checked_add(cells.checked_mul(4)?)?;
        Some(Self {
            rows,
            dim,
            params_off,
            codes_off,
            f32_off,
            total,
        })
    }
}

/// Bytes der SQ8-Parameter je Zeile (`lo`, `step`, `csum`, `norm_sq`).
const SQ8_PARAMS_LEN: usize = 16;

/// Quantisiert eine Zeile nach `codes`; liefert `[lo, step, csum, norm_sq]`.
/// Muss mit `contextra-vector` `flat.rs::quantize_into` übereinstimmen.
fn sq8_quantize_row(vals: &[f32], codes: &mut [u8]) -> [f32; 4] {
    let (lo, hi) = vals
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), &x| {
            (lo.min(x), hi.max(x))
        });
    let step = (hi - lo) / 255.0;
    let inv = if step > 0.0 { 1.0 / step } else { 0.0 };
    let mut norm_sq = 0.0f32;
    let mut csum = 0u32;
    for (c, &x) in codes.iter_mut().zip(vals) {
        // `clamp` hält den Wert in 0..=255.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let code = ((x - lo) * inv).round().clamp(0.0, 255.0) as u8;
        *c = code;
        csum = csum.saturating_add(u32::from(code));
        let r = lo + step * f32::from(code);
        norm_sq += r * r;
    }
    #[allow(clippy::cast_precision_loss)]
    let csum = csum as f32;
    [lo, step, csum, norm_sq]
}

fn put_f32(buf: &mut [u8], off: usize, v: f32) -> Result<()> {
    buf.get_mut(off..off + 4)
        .ok_or_else(|| ContextraError::Serialization("CSG2 vector layout overflow".into()))?
        .copy_from_slice(&v.to_le_bytes());
    Ok(())
}

/// Kodiert Vektoren eines Deltas in einen `CSG2`-Vektorcontainer (beachtet `gated_slots`, `D-99`).
///
/// Alle nicht gesperrten Vektoren müssen dieselbe Dimension haben und `values.len() == dim`.
/// Layout der Nutzlast siehe [`VectorLayout`].
pub fn encode_csg2_vector(
    tenant: TenantId,
    col: CatalogColId,
    gen: GenerationId,
    vectors: &[VectorEntry],
    gated_slots: &BTreeSet<ChunkSlot>,
    key_manager: Option<&KeyManager>,
) -> Result<(Vec<u8>, Csg2Header, [u8; 8])> {
    let ser = |m: &str| ContextraError::Serialization(m.to_owned().into());
    let slot_lo = vectors
        .iter()
        .map(|(s, _, _)| s.as_u32())
        .min()
        .unwrap_or(0);
    let slot_hi = vectors
        .iter()
        .map(|(s, _, _)| s.as_u32().saturating_add(1))
        .max()
        .unwrap_or(slot_lo);
    let live: Vec<&VectorEntry> = vectors
        .iter()
        .filter(|(s, _, _)| !gated_slots.contains(s))
        .collect();
    let dim = live.first().map_or(0, |(_, d, _)| *d);
    let dim_usize = usize::try_from(dim).map_err(|_| ser("vector dim overflow"))?;
    for (_, d, vals) in &live {
        if *d != dim || vals.len() != dim_usize {
            return Err(ser("CSG2 vector segment needs one fixed dimension"));
        }
    }
    let rows = usize::try_from(slot_hi - slot_lo).map_err(|_| ser("vector rows overflow"))?;
    let layout = VectorLayout::new(rows, dim_usize).ok_or_else(|| ser("vector layout overflow"))?;

    let mut payload = vec![0u8; layout.total];
    let mut count = 0u32;
    for (slot, _, vals) in &live {
        if vals.iter().any(|v| !v.is_finite()) {
            return Err(ser("non-finite value in CSG2 vector segment"));
        }
        let row = usize::try_from(slot.as_u32() - slot_lo).map_err(|_| ser("row overflow"))?;
        let bit = payload
            .get_mut(row / 8)
            .ok_or_else(|| ser("vector bitmap overflow"))?;
        if *bit & (1 << (row % 8)) != 0 {
            return Err(ser("duplicate slot in CSG2 vector segment"));
        }
        *bit |= 1 << (row % 8);
        count += 1;
        let cell = row * dim_usize;
        let codes = payload
            .get_mut(layout.codes_off + cell..layout.codes_off + cell + dim_usize)
            .ok_or_else(|| ser("vector code overflow"))?;
        let params = sq8_quantize_row(vals, codes);
        for (i, p) in params.iter().enumerate() {
            put_f32(
                &mut payload,
                layout.params_off + row * SQ8_PARAMS_LEN + i * 4,
                *p,
            )?;
        }
        for (i, v) in vals.iter().enumerate() {
            put_f32(&mut payload, layout.f32_off + (cell + i) * 4, *v)?;
        }
    }

    let header = Csg2Header {
        kind: Csg2Kind::Vector,
        version: CSG2_VERSION,
        flags: 0,
        tenant,
        col,
        gen,
        slot_lo,
        slot_hi,
        dim,
        count,
        blocks: 0,
        block_size: CSG2_DEFAULT_BLOCK_SIZE,
    };
    let (bytes, prefix) = encode_csg2_container(header, &payload, key_manager)?;
    let final_hdr = Csg2Header::decode(&bytes, "encode_csg2_vector")?;
    Ok((bytes, final_hdr, prefix))
}

/// Dekodiert einen `CSG2`-Vektorcontainer zurück in `(ChunkSlot, dim, Vec<f32>)`, aufsteigend nach Slot.
///
/// Prüft Nutzlastlänge, Bitmap gegen `count` und Bits außerhalb von `rows`.
pub fn decode_csg2_vector(
    bytes: Bytes,
    file: &str,
    key_manager: Option<&KeyManager>,
) -> Result<(Csg2Header, Vec<VectorEntry>)> {
    let reader = Csg2Reader::open(bytes, file)?;
    let hdr = *reader.header();
    if hdr.kind != Csg2Kind::Vector {
        return Err(corrupt(file, 0, "expected Vector CSG2 segment"));
    }
    let payload = reader.read_all_payload(key_manager)?;
    let rows = hdr
        .slot_hi
        .checked_sub(hdr.slot_lo)
        .ok_or_else(|| corrupt(file, 0, "slot_hi < slot_lo"))
        .and_then(|r| usize::try_from(r).map_err(|_| corrupt(file, 0, "rows overflow")))?;
    let dim = usize::try_from(hdr.dim).map_err(|_| corrupt(file, 0, "dim overflow"))?;
    let layout =
        VectorLayout::new(rows, dim).ok_or_else(|| corrupt(file, 0, "vector layout overflow"))?;
    if payload.len() != layout.total {
        return Err(corrupt(file, 0, "vector payload length mismatch"));
    }
    let bitmap = payload
        .get(..rows.div_ceil(8))
        .ok_or_else(|| corrupt(file, 0, "vector bitmap truncated"))?;
    let set_bits: u32 = bitmap.iter().map(|b| b.count_ones()).sum();
    if set_bits != hdr.count {
        return Err(corrupt(file, 0, "vector bitmap disagrees with count"));
    }
    let mut out = Vec::with_capacity(usize::try_from(hdr.count).unwrap_or(0));
    for row in 0..layout.rows {
        let byte = bitmap.get(row / 8).copied().unwrap_or(0);
        if byte & (1 << (row % 8)) == 0 {
            continue;
        }
        let start = layout.f32_off + row * dim * 4;
        let cells = payload
            .get(start..start + dim * 4)
            .ok_or_else(|| corrupt(file, 0, "vector row out of bounds"))?;
        let vals = cells
            .chunks_exact(4)
            .map(|c| <[u8; 4]>::try_from(c).map(f32::from_le_bytes))
            .collect::<std::result::Result<Vec<f32>, _>>()
            .map_err(|_| corrupt(file, 0, "vector cell truncated"))?;
        let slot = u32::try_from(row)
            .map_err(|_| corrupt(file, 0, "slot overflow"))?
            .checked_add(hdr.slot_lo)
            .ok_or_else(|| corrupt(file, 0, "slot overflow"))?;
        out.push((ChunkSlot(slot), hdr.dim, vals));
    }
    if bitmap
        .last()
        .is_some_and(|b| rows % 8 != 0 && (b >> (rows % 8)) != 0)
    {
        return Err(corrupt(file, 0, "vector bitmap bit beyond slot range"));
    }
    Ok((hdr, out))
}

/// Kodiert Text-Doc-Lengths und Postings in einen `CSG2`-Textcontainer (beachtet `gated_slots`, `D-99`).
pub fn encode_csg2_text(
    tenant: TenantId,
    col: CatalogColId,
    gen: GenerationId,
    doc_lengths: &[(ChunkSlot, u32)],
    postings: &[(String, Vec<(ChunkSlot, u32)>)],
    gated_slots: &BTreeSet<ChunkSlot>,
    key_manager: Option<&KeyManager>,
) -> Result<(Vec<u8>, Csg2Header, [u8; 8])> {
    encode_csg2_text_with_fp(
        tenant,
        col,
        gen,
        doc_lengths,
        postings,
        gated_slots,
        key_manager,
        0,
    )
}

/// Wie [`encode_csg2_text`], bettet aber den 64-Bit-Analyzer-Fingerabdruck in `pad[8]` ein.
#[allow(clippy::too_many_arguments)]
pub fn encode_csg2_text_with_fp(
    tenant: TenantId,
    col: CatalogColId,
    gen: GenerationId,
    doc_lengths: &[(ChunkSlot, u32)],
    postings: &[(String, Vec<(ChunkSlot, u32)>)],
    gated_slots: &BTreeSet<ChunkSlot>,
    key_manager: Option<&KeyManager>,
    analyzer_fp: u64,
) -> Result<(Vec<u8>, Csg2Header, [u8; 8])> {
    let slot_lo = doc_lengths
        .iter()
        .map(|(s, _)| s.as_u32())
        .min()
        .unwrap_or(0);
    let slot_hi = doc_lengths
        .iter()
        .map(|(s, _)| s.as_u32().saturating_add(1))
        .max()
        .unwrap_or(slot_lo);

    let mut payload = Vec::new();
    let live_dl: Vec<(ChunkSlot, u32)> = doc_lengths
        .iter()
        .copied()
        .filter(|(s, _)| !gated_slots.contains(s))
        .collect();
    let dl_count = u32::try_from(live_dl.len())
        .map_err(|_| ContextraError::Serialization("doc_lengths count overflow".into()))?;
    payload.extend_from_slice(&dl_count.to_le_bytes());
    for (slot, len) in &live_dl {
        payload.extend_from_slice(&slot.as_u32().to_le_bytes());
        payload.extend_from_slice(&len.to_le_bytes());
    }

    let mut filtered_postings: Vec<(&str, Vec<(ChunkSlot, u32)>)> = Vec::new();
    for (term, list) in postings {
        let live: Vec<(ChunkSlot, u32)> = list
            .iter()
            .copied()
            .filter(|(s, _)| !gated_slots.contains(s))
            .collect();
        if !live.is_empty() {
            filtered_postings.push((term.as_str(), live));
        }
    }
    let term_count = u32::try_from(filtered_postings.len())
        .map_err(|_| ContextraError::Serialization("term count overflow".into()))?;
    payload.extend_from_slice(&term_count.to_le_bytes());
    for (term, list) in filtered_postings {
        let tb = term.as_bytes();
        let tlen = u32::try_from(tb.len())
            .map_err(|_| ContextraError::Serialization("term len overflow".into()))?;
        payload.extend_from_slice(&tlen.to_le_bytes());
        payload.extend_from_slice(tb);
        let plist_len = u32::try_from(list.len())
            .map_err(|_| ContextraError::Serialization("posting len overflow".into()))?;
        payload.extend_from_slice(&plist_len.to_le_bytes());
        for (slot, tf) in list {
            payload.extend_from_slice(&slot.as_u32().to_le_bytes());
            payload.extend_from_slice(&tf.to_le_bytes());
        }
    }

    let header = Csg2Header {
        kind: Csg2Kind::Text,
        version: CSG2_VERSION,
        flags: 0,
        tenant,
        col,
        gen,
        slot_lo,
        slot_hi,
        dim: 0,
        count: dl_count,
        blocks: 0,
        block_size: CSG2_DEFAULT_BLOCK_SIZE,
    };
    let (bytes, prefix) =
        encode_csg2_container_with_pad(header, analyzer_fp.to_le_bytes(), &payload, key_manager)?;
    let final_hdr = Csg2Header::decode(&bytes, "encode_csg2_text")?;
    Ok((bytes, final_hdr, prefix))
}

/// Dekodiert einen `CSG2`-Textcontainer inkl. eingebettetem Analyzer-Fingerabdruck (`0` = Altstand).
pub fn decode_csg2_text_with_fp(
    bytes: Bytes,
    file: &str,
    key_manager: Option<&KeyManager>,
) -> Result<(Csg2Header, u64, Vec<SlotCount>, Vec<TermPostings>)> {
    let fp = match bytes.get(56..64) {
        Some(&[a, b, c, d, e, f, g, h]) => u64::from_le_bytes([a, b, c, d, e, f, g, h]),
        _ => 0,
    };
    let (hdr, dl, postings) = decode_csg2_text(bytes, file, key_manager)?;
    Ok((hdr, fp, dl, postings))
}

/// Reservierung für `count` Einträge, begrenzt durch die verbleibenden Bytes: Ein Zähler von
/// der Platte darf keine Allokation erzwingen, die der Rumpf nicht füllen kann.
fn reservierung(count: u32, payload: &[u8], pos: usize, min_bytes: usize) -> usize {
    let passend = payload.len().saturating_sub(pos) / min_bytes;
    usize::try_from(count).map_or(passend, |n| n.min(passend))
}

/// Dekodiert einen `CSG2`-Textcontainer.
pub fn decode_csg2_text(
    bytes: Bytes,
    file: &str,
    key_manager: Option<&KeyManager>,
) -> Result<(Csg2Header, Vec<SlotCount>, Vec<TermPostings>)> {
    let reader = Csg2Reader::open(bytes, file)?;
    let hdr = *reader.header();
    if hdr.kind != Csg2Kind::Text {
        return Err(corrupt(file, 0, "expected Text CSG2 segment"));
    }
    let payload = reader.read_all_payload(key_manager)?;
    if payload.is_empty() {
        return Ok((hdr, Vec::new(), Vec::new()));
    }
    let mut pos = 0usize;
    let dl_count = read_u32(&payload, pos, file, 0)?;
    pos += 4;
    let mut doc_lengths = Vec::with_capacity(reservierung(dl_count, &payload, pos, 8));
    for _ in 0..dl_count {
        let slot = ChunkSlot(read_u32(&payload, pos, file, 0)?);
        pos += 4;
        let len = read_u32(&payload, pos, file, 0)?;
        pos += 4;
        doc_lengths.push((slot, len));
    }
    let term_count = read_u32(&payload, pos, file, 0)?;
    pos += 4;
    let mut postings = Vec::with_capacity(reservierung(term_count, &payload, pos, 8));
    for _ in 0..term_count {
        let tlen = usize::try_from(read_u32(&payload, pos, file, 0)?)
            .map_err(|_| corrupt(file, 0, "term len overflow"))?;
        pos += 4;
        let tbytes = payload
            .get(pos..pos.saturating_add(tlen))
            .ok_or_else(|| corrupt(file, 0, "term bytes out of bounds"))?;
        pos += tlen;
        let term = std::str::from_utf8(tbytes)
            .map_err(|_| corrupt(file, 0, "invalid utf8 term"))?
            .to_string();
        let plist_len = read_u32(&payload, pos, file, 0)?;
        pos += 4;
        let mut list = Vec::with_capacity(reservierung(plist_len, &payload, pos, 8));
        for _ in 0..plist_len {
            let slot = ChunkSlot(read_u32(&payload, pos, file, 0)?);
            pos += 4;
            let tf = read_u32(&payload, pos, file, 0)?;
            pos += 4;
            list.push((slot, tf));
        }
        postings.push((term, list));
    }
    Ok((hdr, doc_lengths, postings))
}

/// Kodiert Sichtbarkeits-Änderungen `(slot, ins_seq, ret_seq)` in einen `CSG2`-Vis-Container.
pub fn encode_csg2_vis(
    tenant: TenantId,
    col: CatalogColId,
    gen: GenerationId,
    entries: &[(ChunkSlot, CommitSeq, Option<CommitSeq>)],
    key_manager: Option<&KeyManager>,
) -> Result<(Vec<u8>, Csg2Header, [u8; 8])> {
    let slot_lo = entries
        .iter()
        .map(|(s, _, _)| s.as_u32())
        .min()
        .unwrap_or(0);
    let slot_hi = entries
        .iter()
        .map(|(s, _, _)| s.as_u32().saturating_add(1))
        .max()
        .unwrap_or(slot_lo);

    let count = u32::try_from(entries.len())
        .map_err(|_| ContextraError::Serialization("vis count overflow".into()))?;
    let mut payload = Vec::with_capacity(4 + entries.len() * 20);
    payload.extend_from_slice(&count.to_le_bytes());
    for (slot, ins, ret) in entries {
        payload.extend_from_slice(&slot.as_u32().to_le_bytes());
        payload.extend_from_slice(&ins.as_u64().to_le_bytes());
        let ret_wire = crate::vis_table::ret_to_wire(*ret);
        payload.extend_from_slice(&ret_wire.to_le_bytes());
    }

    let header = Csg2Header {
        kind: Csg2Kind::Vis,
        version: CSG2_VERSION,
        flags: 0,
        tenant,
        col,
        gen,
        slot_lo,
        slot_hi,
        dim: 0,
        count,
        blocks: 0,
        block_size: CSG2_DEFAULT_BLOCK_SIZE,
    };
    let (bytes, prefix) = encode_csg2_container(header, &payload, key_manager)?;
    let final_hdr = Csg2Header::decode(&bytes, "encode_csg2_vis")?;
    Ok((bytes, final_hdr, prefix))
}

/// Dekodiert einen `CSG2`-Vis-Container.
pub fn decode_csg2_vis(
    bytes: Bytes,
    file: &str,
    key_manager: Option<&KeyManager>,
) -> Result<(Csg2Header, Vec<VisEntry>)> {
    let reader = Csg2Reader::open(bytes, file)?;
    let hdr = *reader.header();
    if hdr.kind != Csg2Kind::Vis {
        return Err(corrupt(file, 0, "expected Vis CSG2 segment"));
    }
    let payload = reader.read_all_payload(key_manager)?;
    if payload.is_empty() {
        return Ok((hdr, Vec::new()));
    }
    let mut pos = 0usize;
    let count = read_u32(&payload, pos, file, 0)?;
    pos += 4;
    let mut out = Vec::with_capacity(reservierung(count, &payload, pos, 20));
    for _ in 0..count {
        let slot = ChunkSlot(read_u32(&payload, pos, file, 0)?);
        pos += 4;
        let ins = crate::vis_table::ins_from_wire(read_u64(&payload, pos, file, 0)?);
        pos += 8;
        let ret_wire = read_u64(&payload, pos, file, 0)?;
        pos += 8;
        let ret = crate::vis_table::ret_from_wire(ret_wire);
        out.push((slot, ins, ret));
    }
    Ok((hdr, out))
}

/// Prüft die äußeren Merkmale eines Segments gegen seinen Manifest-Verweis (Länge, BLAKE3-Präfix,
/// Art und Collection im Header). So fällt eine vertauschte oder fremde Datei typisiert auf.
#[cfg(not(contextra_loom))] // Manifest ist unter Loom ausgeblendet.
pub(crate) fn check_segment_ref(seg: &crate::manifest::SegmentRef, bytes: &Bytes) -> Result<()> {
    let file = seg.file.as_str();
    if u64::try_from(bytes.len()) != Ok(seg.len) {
        return Err(corrupt(file, 0, "length differs from manifest SegmentRef"));
    }
    let reader = Csg2Reader::open(bytes.clone(), file)?;
    if reader.blake3_prefix() != seg.blake3_prefix {
        return Err(corrupt(
            file,
            0,
            "blake3 prefix differs from manifest SegmentRef",
        ));
    }
    let h = reader.header();
    if h.kind != seg.kind || h.tenant != seg.tenant || h.col != seg.col || h.gen != seg.gen {
        return Err(corrupt(
            file,
            0,
            "header identity differs from manifest SegmentRef",
        ));
    }
    Ok(())
}

/// Liest ein Segment und prüft es gegen seinen Manifest-Verweis (Länge, BLAKE3-Präfix, Identität).
#[cfg(not(contextra_loom))] // Manifest ist unter Loom ausgeblendet.
pub(crate) async fn read_checked_segment(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    seg: &crate::manifest::SegmentRef,
) -> Result<Bytes> {
    let bytes = Bytes::from(io.read(&data_dir.join(&seg.file)).await?);
    check_segment_ref(seg, &bytes)?;
    Ok(bytes)
}

/// Setzt die Sichten einer Collection-Generation aus einer Segmentkette zusammen (WPS-04).
///
/// Segmente kommen in Kettenreihenfolge (alt → neu). Je Slot gilt der zuletzt gesehene Eintrag:
/// Ein Delta-Segment überschreibt so etwa den Sichtbarkeitseintrag eines älteren Slots, der
/// inzwischen zurückgezogen wurde. Postings gelten je `(Term, Slot)`.
#[derive(Default)]
pub(crate) struct ViewAccumulator {
    vectors: std::collections::BTreeMap<ChunkSlot, (u32, Vec<f32>)>,
    doc_lengths: std::collections::BTreeMap<ChunkSlot, u32>,
    postings: std::collections::BTreeMap<String, std::collections::BTreeMap<ChunkSlot, u32>>,
    vis: std::collections::BTreeMap<ChunkSlot, (CommitSeq, Option<CommitSeq>)>,
    /// `None` = noch kein Textsegment, `Some(Some(fp))` = einheitlicher Fingerabdruck != 0,
    /// `Some(None)` = Altstand oder abweichende Fingerabdrücke.
    text_analyzer_fp: Option<Option<u64>>,
}

impl ViewAccumulator {
    /// Dekodiert ein geprüftes Segment und übernimmt seine Einträge (spätere gewinnen).
    pub(crate) fn add_segment(
        &mut self,
        kind: Csg2Kind,
        bytes: Bytes,
        file: &str,
        key_manager: Option<&KeyManager>,
    ) -> Result<()> {
        match kind {
            Csg2Kind::Vector => {
                let (_, v) = decode_csg2_vector(bytes, file, key_manager)?;
                for (slot, dim, values) in v {
                    self.vectors.insert(slot, (dim, values));
                }
            }
            Csg2Kind::Text => {
                let (_, fp, dl, p) = decode_csg2_text_with_fp(bytes, file, key_manager)?;
                let cur = (fp != 0).then_some(fp);
                self.text_analyzer_fp = Some(match self.text_analyzer_fp {
                    None => cur,
                    Some(prev) if prev == cur => prev,
                    Some(_) => None,
                });
                self.doc_lengths.extend(dl);
                for (term, list) in p {
                    self.postings.entry(term).or_default().extend(list);
                }
            }
            Csg2Kind::Vis => {
                let (_, v) = decode_csg2_vis(bytes, file, key_manager)?;
                for (slot, ins, ret) in v {
                    self.vis.insert(slot, (ins, ret));
                }
            }
        }
        Ok(())
    }

    /// Einheitlicher Analyzer-Fingerabdruck aller geladenen Textsegmente (`None` bei Altstand/Konflikt).
    pub(crate) fn text_analyzer_fp(&self) -> Option<u64> {
        self.text_analyzer_fp.flatten()
    }

    /// Slot-geordnete Vektoren.
    pub(crate) fn vectors(&self) -> Vec<VectorEntry> {
        self.vectors
            .iter()
            .map(|(s, (d, v))| (*s, *d, v.clone()))
            .collect()
    }

    /// Slot-geordnete Dokumentlängen.
    pub(crate) fn doc_lengths(&self) -> Vec<SlotCount> {
        self.doc_lengths.iter().map(|(s, l)| (*s, *l)).collect()
    }

    /// Term-geordnete Postings mit slot-geordneten Listen.
    pub(crate) fn postings(&self) -> Vec<TermPostings> {
        self.postings
            .iter()
            .map(|(t, l)| (t.clone(), l.iter().map(|(s, c)| (*s, *c)).collect()))
            .collect()
    }

    /// Slot-geordnete Sichtbarkeitseinträge.
    pub(crate) fn vis(&self) -> Vec<VisEntry> {
        self.vis.iter().map(|(s, (i, r))| (*s, *i, *r)).collect()
    }

    /// Höchster Slot der Sichtbarkeitstabelle + 1 (jeder vergebene Slot hat einen Eintrag).
    fn next_slot(&self) -> u32 {
        self.vis
            .keys()
            .next_back()
            .map_or(0, |s| s.as_u32().saturating_add(1))
    }
}

/// Liest die Segmentkette des letzten `FusedFlush` und setzt daraus die eingefrorenen Sichten
/// bei `seq` zusammen (WPS-03/04, §3.4). Jeder Lese-, Prüf- oder Dekodierfehler ist ein
/// typisierter `SegmentCorrupt`/I/O-Fehler; das Öffnen bricht dann ab (fail-closed).
///
/// `hnsw_snapshot` bleibt leer; der Graph wird aus den Vektoren abgeleitet.
#[cfg(not(contextra_loom))] // Manifest ist unter Loom ausgeblendet.
pub(crate) async fn load_frozen_views(
    io: &crate::io_seam::StoreIo,
    data_dir: &std::path::Path,
    segments: &[crate::manifest::SegmentRef],
    seq: CommitSeq,
    key_manager: Option<&KeyManager>,
) -> Result<contextra_ports::FrozenViews> {
    use contextra_ports::FrozenCollectionView;
    use std::collections::BTreeMap;

    let mut cols: BTreeMap<(TenantId, CatalogColId, GenerationId), ViewAccumulator> =
        BTreeMap::new();
    for seg in segments {
        let bytes = read_checked_segment(io, data_dir, seg).await?;
        cols.entry((seg.tenant, seg.col, seg.gen))
            .or_default()
            .add_segment(seg.kind, bytes, &seg.file, key_manager)?;
    }
    let collections = cols
        .into_iter()
        .map(|((tenant, col, gen), acc)| {
            let text_analyzer_fp = acc.text_analyzer_fp();
            FrozenCollectionView {
                tenant,
                col,
                gen,
                next_slot: acc.next_slot(),
                vectors: acc.vectors(),
                text_postings: acc.postings(),
                doc_lengths: acc.doc_lengths(),
                vis_entries: acc.vis(),
                hnsw_snapshot: None,
                text_analyzer_fp,
            }
        })
        .collect();
    Ok(contextra_ports::FrozenViews { seq, collections })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;

    #[test]
    fn csg2_vector_roundtrip_and_bitflip_detection() {
        let vecs = vec![
            (ChunkSlot(0), 4, vec![0.1, 0.2, 0.3, 0.4]),
            (ChunkSlot(1), 4, vec![1.0, 2.0, 3.0, 4.0]),
        ];
        let (mut bytes, hdr, _prefix) = encode_csg2_vector(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
            &vecs,
            &BTreeSet::new(),
            None,
        )
        .unwrap();
        assert_eq!(hdr.kind, Csg2Kind::Vector);
        assert_eq!(hdr.slot_lo, 0);
        assert_eq!(hdr.slot_hi, 2);

        let (dec_hdr, dec_vecs) =
            decode_csg2_vector(Bytes::from(bytes.clone()), "test.csg", None).unwrap();
        assert_eq!(dec_hdr, hdr);
        assert_eq!(dec_vecs, vecs);

        // Bitflip im ersten Block muss SegmentCorrupt liefern.
        bytes[CSG2_HEADER_LEN] ^= 0xFF;
        let err = decode_csg2_vector(Bytes::from(bytes), "test.csg", None).unwrap_err();
        assert!(matches!(err, ContextraError::SegmentCorrupt(_)), "{err:?}");
    }

    #[test]
    fn csg2_text_and_vis_roundtrip_with_aead() {
        let km = KeyManager::try_new("csg2-test-pass", &[0x42; 32]).unwrap();
        let dl = vec![(ChunkSlot(0), 3)];
        let postings = vec![("secret_term".to_string(), vec![(ChunkSlot(0), 2)])];
        let (bytes, hdr, _) = encode_csg2_text(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
            &dl,
            &postings,
            &BTreeSet::new(),
            Some(&km),
        )
        .unwrap();
        assert!(hdr.is_encrypted());
        // Klartext-Term darf im Container nicht vorkommen!
        assert!(!bytes.windows(11).any(|w| w == b"secret_term"));

        let (_, dec_dl, dec_post) =
            decode_csg2_text(Bytes::from(bytes), "txt.csg", Some(&km)).unwrap();
        assert_eq!(dec_dl, dl);
        assert_eq!(dec_post, postings);

        let vis = vec![(
            ChunkSlot(0),
            CommitSeq::from_wire(5),
            Some(CommitSeq::from_wire(9)),
        )];
        let (vbytes, _, _) = encode_csg2_vis(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
            &vis,
            Some(&km),
        )
        .unwrap();
        let (_, dec_vis) = decode_csg2_vis(Bytes::from(vbytes), "vis.csg", Some(&km)).unwrap();
        assert_eq!(dec_vis, vis);
    }

    #[test]
    fn csg2_gated_slot_writes_no_payload() {
        let mut gated = BTreeSet::new();
        gated.insert(ChunkSlot(1));
        let vecs = vec![
            (ChunkSlot(0), 2, vec![1.0, 2.0]),
            (ChunkSlot(1), 2, vec![999.0, 888.0]),
        ];
        let (bytes, _, _) = encode_csg2_vector(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
            &vecs,
            &gated,
            None,
        )
        .unwrap();
        let canary = 999.0f32.to_le_bytes();
        assert!(!bytes.windows(4).any(|w| w == canary));
        let (_, dec) = decode_csg2_vector(Bytes::from(bytes), "gated.csg", None).unwrap();
        assert_eq!(dec.len(), 1);
        assert_eq!(dec[0].0, ChunkSlot(0));
    }
}
