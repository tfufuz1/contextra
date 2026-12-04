// FILE-CONTEXT
// ZWECK: Persistenz-Schicht für HNSW-Dateiserialisierung (`.hnsw`) - Header-Format.
// INVARIANTEN: Zero-Panic bei Deserialisierung.

use crate::error::Result;
use crate::error::VectorError;
use crate::hnsw::Sq8Bias;

/// Magic number for HNSW files (0x484E5357 = "HNSW").
pub const HNSW_MAGIC: u32 = 0x484E5357;
/// Current file format version.
pub const HNSW_VERSION: u16 = 4;
pub const HNSW_VERSION_V1: u16 = 1;
pub const HNSW_VERSION_V2: u16 = 2;
pub const HNSW_VERSION_V3: u16 = 3;
pub const HNSW_VERSION_V4: u16 = 4;

/// Commit marker appended to v3 snapshots.
pub const HNSW_V3_COMMIT_MAGIC: u64 = 0x56336D48534E5357;
/// Trailersize: commit_magic (8) + file_len (8) + blake3_full (32).
pub const HNSW_V3_TRAILER_SIZE: usize = 48;

/// The header of an HNSW persistent file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HnswHeader {
    magic: u32,
    version: u16,
    dimension: u32,
    m: u32,
    metric: u8,
    quantized: u8,
    q_min: f32, // Legacy v1 field
    q_max: f32, // Legacy v1 field
    node_count: u64,
    entry_point: i64,
    nodes_offset: u64,
    connections_offset: u64,
    last_tx_id: u64,               // Added for Repair-on-Open
    quant_calibration_offset: u64, // Added in v2 for per-dimension calibration
    quant_calibration_len: u32,    // Added in v2 for per-dimension calibration
    sq8_bias_mean: f32,            // SQ8 quantization bias mean
    sq8_bias_variance: f32,        // SQ8 quantization bias variance
    doc_id_width: u8,              // Added in v4: DocId byte width (8 or 16)
}

impl HnswHeader {
    pub const SIZE: usize = 85;

    /// Returns the compiled DocId width in bytes (8 for 64-bit, 16 for `docid-128`).
    pub const fn compiled_doc_id_width() -> u8 {
        if cfg!(feature = "docid-128") {
            16
        } else {
            8
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        dimension: u32,
        m: u32,
        metric: u8,
        quantized: u8,
        q_min: f32,
        q_max: f32,
        node_count: u64,
        entry_point: i64,
        nodes_offset: u64,
        connections_offset: u64,
        last_tx_id: u64,
    ) -> Self {
        Self::new_v2(
            dimension,
            m,
            metric,
            quantized,
            q_min,
            q_max,
            node_count,
            entry_point,
            nodes_offset,
            connections_offset,
            last_tx_id,
            0,
            0,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_v2(
        dimension: u32,
        m: u32,
        metric: u8,
        quantized: u8,
        q_min: f32,
        q_max: f32,
        node_count: u64,
        entry_point: i64,
        nodes_offset: u64,
        connections_offset: u64,
        last_tx_id: u64,
        quant_calibration_offset: u64,
        quant_calibration_len: u32,
    ) -> Self {
        Self::new_v2_with_bias(
            dimension,
            m,
            metric,
            quantized,
            q_min,
            q_max,
            node_count,
            entry_point,
            nodes_offset,
            connections_offset,
            last_tx_id,
            quant_calibration_offset,
            quant_calibration_len,
            0.0,
            0.0,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_v2_with_bias(
        dimension: u32,
        m: u32,
        metric: u8,
        quantized: u8,
        q_min: f32,
        q_max: f32,
        node_count: u64,
        entry_point: i64,
        nodes_offset: u64,
        connections_offset: u64,
        last_tx_id: u64,
        quant_calibration_offset: u64,
        quant_calibration_len: u32,
        sq8_bias_mean: f32,
        sq8_bias_variance: f32,
    ) -> Self {
        Self {
            magic: HNSW_MAGIC,
            version: HNSW_VERSION_V2,
            dimension,
            m,
            metric,
            quantized,
            q_min,
            q_max,
            node_count,
            entry_point,
            nodes_offset,
            connections_offset,
            last_tx_id,
            quant_calibration_offset,
            quant_calibration_len,
            sq8_bias_mean,
            sq8_bias_variance,
            doc_id_width: Self::compiled_doc_id_width(),
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_v3_with_bias(
        dimension: u32,
        m: u32,
        metric: u8,
        quantized: u8,
        q_min: f32,
        q_max: f32,
        node_count: u64,
        entry_point: i64,
        nodes_offset: u64,
        connections_offset: u64,
        last_tx_id: u64,
        quant_calibration_offset: u64,
        quant_calibration_len: u32,
        sq8_bias_mean: f32,
        sq8_bias_variance: f32,
    ) -> Self {
        let mut header = Self::new_v2_with_bias(
            dimension,
            m,
            metric,
            quantized,
            q_min,
            q_max,
            node_count,
            entry_point,
            nodes_offset,
            connections_offset,
            last_tx_id,
            quant_calibration_offset,
            quant_calibration_len,
            sq8_bias_mean,
            sq8_bias_variance,
        );
        header.version = HNSW_VERSION_V3;
        header
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new_v4_with_bias(
        dimension: u32,
        m: u32,
        metric: u8,
        quantized: u8,
        q_min: f32,
        q_max: f32,
        node_count: u64,
        entry_point: i64,
        nodes_offset: u64,
        connections_offset: u64,
        last_tx_id: u64,
        quant_calibration_offset: u64,
        quant_calibration_len: u32,
        sq8_bias_mean: f32,
        sq8_bias_variance: f32,
    ) -> Self {
        let mut header = Self::new_v3_with_bias(
            dimension,
            m,
            metric,
            quantized,
            q_min,
            q_max,
            node_count,
            entry_point,
            nodes_offset,
            connections_offset,
            last_tx_id,
            quant_calibration_offset,
            quant_calibration_len,
            sq8_bias_mean,
            sq8_bias_variance,
        );
        header.version = HNSW_VERSION_V4;
        header.doc_id_width = Self::compiled_doc_id_width();
        header
    }

    pub fn doc_id_width(&self) -> u8 {
        self.doc_id_width
    }

    pub fn magic(&self) -> u32 {
        self.magic
    }

    pub fn version(&self) -> u16 {
        self.version
    }

    pub fn m(&self) -> u32 {
        self.m
    }

    pub fn metric(&self) -> u8 {
        self.metric
    }

    pub fn quantized(&self) -> u8 {
        self.quantized
    }

    pub fn q_min(&self) -> f32 {
        self.q_min
    }

    pub fn q_max(&self) -> f32 {
        self.q_max
    }

    pub fn nodes_offset(&self) -> u64 {
        self.nodes_offset
    }

    pub fn connections_offset(&self) -> u64 {
        self.connections_offset
    }

    pub fn set_connections_offset(&mut self, offset: u64) {
        self.connections_offset = offset;
    }

    pub fn node_count(&self) -> u64 {
        self.node_count
    }

    pub fn last_tx_id(&self) -> u64 {
        self.last_tx_id
    }

    pub fn quant_calibration_offset(&self) -> u64 {
        self.quant_calibration_offset
    }

    pub fn quant_calibration_len(&self) -> u32 {
        self.quant_calibration_len
    }

    pub fn sq8_bias_mean(&self) -> f32 {
        self.sq8_bias_mean
    }

    pub fn sq8_bias_variance(&self) -> f32 {
        self.sq8_bias_variance
    }

    pub fn sq8_bias(&self) -> Sq8Bias {
        Sq8Bias {
            mean_bias: self.sq8_bias_mean,
            variance_bias: self.sq8_bias_variance,
            sample_count: 0,
        }
    }

    pub fn dimension(&self) -> u32 {
        self.dimension
    }

    pub fn entry_point(&self) -> i64 {
        self.entry_point
    }

    pub fn is_quantized(&self) -> bool {
        self.quantized != 0
    }

    pub fn q_range(&self) -> (f32, f32) {
        (self.q_min, self.q_max)
    }

    /// Länge des Headers laut Versionsfeld (WP-V02 Schritt 3, ersetzt den Größen-Fallback).
    ///
    /// `prefix` sind die ersten 64 Bytes (gemeinsam für alle Versionen). V1 = 64, V3 = 84,
    /// V4 = [`Self::SIZE`]. V2 hat zwei historische Layouts: ohne SQ8-Bias (76 Byte Felder, Knoten
    /// ab ≥ 76, z. B. 80) und mit Bias (84 Byte). Die Bias-Felder existieren nur, wenn der
    /// Knotenbereich nicht vor Byte 84 beginnt; sonst gehören 76..84 zu Füllung oder Knoten.
    pub fn encoded_len(prefix: &[u8]) -> Result<usize> {
        let field = |range: std::ops::Range<usize>| {
            prefix
                .get(range)
                .ok_or_else(|| VectorError::Io("HNSW file too small for header".into()))
        };
        let magic_bytes: [u8; 4] = field(0..4)?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid magic bytes".into()))?;
        if u32::from_le_bytes(magic_bytes) != HNSW_MAGIC {
            return Err(VectorError::Format(crate::error::FormatError::BadMagic));
        }
        let version_bytes: [u8; 2] = field(4..6)?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid version bytes".into()))?;
        let nodes_offset_bytes: [u8; 8] = field(40..48)?
            .try_into()
            .map_err(|_| VectorError::Io("Invalid nodes_offset bytes".into()))?;
        // Mindestlänge des gemeinsamen Präfixes erzwingen.
        field(0..64)?;
        match u16::from_le_bytes(version_bytes) {
            HNSW_VERSION_V1 => Ok(64),
            HNSW_VERSION_V2 => {
                if u64::from_le_bytes(nodes_offset_bytes) >= 84 {
                    Ok(84)
                } else {
                    Ok(76)
                }
            }
            HNSW_VERSION_V3 => Ok(84),
            HNSW_VERSION_V4 => Ok(Self::SIZE),
            _ => Err(VectorError::Format(
                crate::error::FormatError::UnsupportedVersion,
            )),
        }
    }

    pub fn try_from_bytes(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < 64 {
            return Err(VectorError::Corrupt {
                section: crate::error::Section::Header,
                offset: bytes.len() as u64,
                kind: crate::error::CorruptKind::Truncated,
            });
        }

        let magic = u32::from_le_bytes(
            bytes
                .get(0..4)
                .ok_or_else(|| VectorError::Io("Invalid magic offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid magic bytes".into()))?,
        );
        if magic != HNSW_MAGIC {
            return Err(VectorError::Format(crate::error::FormatError::BadMagic));
        }

        let version = u16::from_le_bytes(
            bytes
                .get(4..6)
                .ok_or_else(|| VectorError::Io("Invalid version offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid version bytes".into()))?,
        );
        if !matches!(
            version,
            HNSW_VERSION_V1 | HNSW_VERSION_V2 | HNSW_VERSION_V3 | HNSW_VERSION_V4
        ) {
            return Err(VectorError::Format(
                crate::error::FormatError::UnsupportedVersion,
            ));
        }

        let dimension = u32::from_le_bytes(
            bytes
                .get(6..10)
                .ok_or_else(|| VectorError::Io("Invalid dimension offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid dimension bytes".into()))?,
        );

        let m = u32::from_le_bytes(
            bytes
                .get(10..14)
                .ok_or_else(|| VectorError::Io("Invalid m offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid m bytes".into()))?,
        );

        let metric = *bytes
            .get(14)
            .ok_or_else(|| VectorError::Io("Invalid metric offset".into()))?;

        let quantized = *bytes
            .get(15)
            .ok_or_else(|| VectorError::Io("Invalid quantized offset".into()))?;

        let q_min = f32::from_le_bytes(
            bytes
                .get(16..20)
                .ok_or_else(|| VectorError::Io("Invalid q_min offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid q_min bytes".into()))?,
        );

        let q_max = f32::from_le_bytes(
            bytes
                .get(20..24)
                .ok_or_else(|| VectorError::Io("Invalid q_max offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid q_max bytes".into()))?,
        );

        let node_count = u64::from_le_bytes(
            bytes
                .get(24..32)
                .ok_or_else(|| VectorError::Io("Invalid node_count offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid node_count bytes".into()))?,
        );

        let entry_point = i64::from_le_bytes(
            bytes
                .get(32..40)
                .ok_or_else(|| VectorError::Io("Invalid entry_point offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid entry_point bytes".into()))?,
        );

        let nodes_offset = u64::from_le_bytes(
            bytes
                .get(40..48)
                .ok_or_else(|| VectorError::Io("Invalid nodes_offset offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid nodes_offset bytes".into()))?,
        );

        let connections_offset = u64::from_le_bytes(
            bytes
                .get(48..56)
                .ok_or_else(|| VectorError::Io("Invalid connections_offset offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid connections_offset bytes".into()))?,
        );

        let last_tx_id = u64::from_le_bytes(
            bytes
                .get(56..64)
                .ok_or_else(|| VectorError::Io("Invalid last_tx_id offset".into()))?
                .try_into()
                .map_err(|_| VectorError::Io("Invalid last_tx_id bytes".into()))?,
        );

        let (quant_calibration_offset, quant_calibration_len) = if version >= HNSW_VERSION_V2 {
            if bytes.len() < 76 {
                return Err(VectorError::Io("Header too small for v2".into()));
            }
            let off = u64::from_le_bytes(
                bytes
                    .get(64..72)
                    .ok_or_else(|| VectorError::Io("Invalid quant_calibration_offset".into()))?
                    .try_into()
                    .map_err(|_| {
                        VectorError::Io("Invalid quant_calibration_offset bytes".into())
                    })?,
            );
            let len = u32::from_le_bytes(
                bytes
                    .get(72..76)
                    .ok_or_else(|| VectorError::Io("Invalid quant_calibration_len".into()))?
                    .try_into()
                    .map_err(|_| VectorError::Io("Invalid quant_calibration_len bytes".into()))?,
            );
            (off, len)
        } else {
            tracing::warn!("Loading legacy HNSW file format version 1 — using degraded uniform quantization range fallback");
            (0, 0)
        };

        let (sq8_bias_mean, sq8_bias_variance) = if bytes.len() >= 84 {
            let mean = f32::from_le_bytes(
                bytes
                    .get(76..80)
                    .ok_or_else(|| VectorError::Io("Invalid sq8_bias_mean".into()))?
                    .try_into()
                    .map_err(|_| VectorError::Io("Invalid sq8_bias_mean bytes".into()))?,
            );
            let variance = f32::from_le_bytes(
                bytes
                    .get(80..84)
                    .ok_or_else(|| VectorError::Io("Invalid sq8_bias_variance".into()))?
                    .try_into()
                    .map_err(|_| VectorError::Io("Invalid sq8_bias_variance bytes".into()))?,
            );
            (mean, variance)
        } else {
            (0.0, 0.0)
        };

        let doc_id_width = if version >= HNSW_VERSION_V4 {
            let width = *bytes.get(84).ok_or(VectorError::Corrupt {
                section: crate::error::Section::Header,
                offset: bytes.len() as u64,
                kind: crate::error::CorruptKind::Truncated,
            })?;
            if width != Self::compiled_doc_id_width() {
                return Err(VectorError::Format(crate::error::FormatError::DocIdWidth));
            }
            width
        } else {
            Self::compiled_doc_id_width()
        };

        Ok(Self {
            magic,
            version,
            dimension,
            m,
            metric,
            quantized,
            q_min,
            q_max,
            node_count,
            entry_point,
            nodes_offset,
            connections_offset,
            last_tx_id,
            quant_calibration_offset,
            quant_calibration_len,
            sq8_bias_mean,
            sq8_bias_variance,
            doc_id_width,
        })
    }

    pub fn to_bytes(self) -> [u8; Self::SIZE] {
        let mut buf = [0u8; Self::SIZE];
        buf[0..4].copy_from_slice(&self.magic.to_le_bytes());
        buf[4..6].copy_from_slice(&self.version.to_le_bytes());
        buf[6..10].copy_from_slice(&self.dimension.to_le_bytes());
        buf[10..14].copy_from_slice(&self.m.to_le_bytes());
        buf[14] = self.metric;
        buf[15] = self.quantized;
        buf[16..20].copy_from_slice(&self.q_min.to_le_bytes());
        buf[20..24].copy_from_slice(&self.q_max.to_le_bytes());
        buf[24..32].copy_from_slice(&self.node_count.to_le_bytes());
        buf[32..40].copy_from_slice(&self.entry_point.to_le_bytes());
        buf[40..48].copy_from_slice(&self.nodes_offset.to_le_bytes());
        buf[48..56].copy_from_slice(&self.connections_offset.to_le_bytes());
        buf[56..64].copy_from_slice(&self.last_tx_id.to_le_bytes());
        buf[64..72].copy_from_slice(&self.quant_calibration_offset.to_le_bytes());
        buf[72..76].copy_from_slice(&self.quant_calibration_len.to_le_bytes());
        buf[76..80].copy_from_slice(&self.sq8_bias_mean.to_le_bytes());
        buf[80..84].copy_from_slice(&self.sq8_bias_variance.to_le_bytes());
        buf[84] = self.doc_id_width;
        buf
    }
}

/// Appends the v3 commit trailer and returns the complete snapshot.
pub(crate) fn append_v3_trailer(mut bytes: Vec<u8>) -> Vec<u8> {
    let file_len = bytes.len() as u64;
    let hash = blake3::hash(&bytes);
    bytes.extend_from_slice(&HNSW_V3_COMMIT_MAGIC.to_le_bytes());
    bytes.extend_from_slice(&file_len.to_le_bytes());
    bytes.extend_from_slice(hash.as_bytes());
    bytes
}

/// Verifies the v3 commit trailer and full-file Blake3 checksum.
pub(crate) fn verify_v3_trailer(bytes: &[u8]) -> Result<()> {
    let trailer_offset = verify_v3_trailer_frame(bytes)?;
    let trailer_offset_u64 = crate::casting::to_u64(trailer_offset);
    let payload = bytes.get(..trailer_offset).ok_or(VectorError::Corrupt {
        section: crate::error::Section::Trailer,
        offset: trailer_offset_u64,
        kind: crate::error::CorruptKind::OutOfBounds,
    })?;
    let expected = blake3::hash(payload);
    let checksum_slice =
        bytes
            .get(trailer_offset.saturating_add(16)..)
            .ok_or(VectorError::Corrupt {
                section: crate::error::Section::Trailer,
                offset: trailer_offset_u64.saturating_add(16),
                kind: crate::error::CorruptKind::OutOfBounds,
            })?;
    if checksum_slice != expected.as_bytes() {
        return Err(VectorError::Corrupt {
            section: crate::error::Section::Trailer,
            offset: trailer_offset_u64.saturating_add(16),
            kind: crate::error::CorruptKind::Checksum,
        });
    }
    Ok(())
}

/// O(1)-Prüfung des V3/V4-Trailers ohne Hash: Commit-Magic und gespeicherte Länge.
/// Liefert das Ende der Nutzdaten (= Beginn des Trailers).
pub(crate) fn verify_v3_trailer_frame(bytes: &[u8]) -> Result<usize> {
    if bytes.len() < HNSW_V3_TRAILER_SIZE {
        return Err(VectorError::Corrupt {
            section: crate::error::Section::Trailer,
            offset: 0,
            kind: crate::error::CorruptKind::Truncated,
        });
    }

    let trailer_offset = bytes.len() - HNSW_V3_TRAILER_SIZE;
    let trailer_offset_u64 = crate::casting::to_u64(trailer_offset);
    let trailer = bytes.get(trailer_offset..).ok_or(VectorError::Corrupt {
        section: crate::error::Section::Trailer,
        offset: trailer_offset_u64,
        kind: crate::error::CorruptKind::Truncated,
    })?;
    let magic_bytes: [u8; 8] =
        trailer
            .get(0..8)
            .and_then(|s| s.try_into().ok())
            .ok_or(VectorError::Corrupt {
                section: crate::error::Section::Trailer,
                offset: trailer_offset_u64,
                kind: crate::error::CorruptKind::OutOfBounds,
            })?;
    let magic = u64::from_le_bytes(magic_bytes);
    if magic != HNSW_V3_COMMIT_MAGIC {
        return Err(VectorError::Corrupt {
            section: crate::error::Section::Trailer,
            offset: trailer_offset_u64,
            kind: crate::error::CorruptKind::Checksum,
        });
    }

    let recorded_len_bytes: [u8; 8] =
        trailer
            .get(8..16)
            .and_then(|s| s.try_into().ok())
            .ok_or(VectorError::Corrupt {
                section: crate::error::Section::Trailer,
                offset: trailer_offset_u64.saturating_add(8),
                kind: crate::error::CorruptKind::OutOfBounds,
            })?;
    let recorded_len = u64::from_le_bytes(recorded_len_bytes);
    let recorded_len_usize =
        crate::casting::u64_to_usize(recorded_len).map_err(|_| VectorError::Corrupt {
            section: crate::error::Section::Trailer,
            offset: trailer_offset_u64.saturating_add(8),
            kind: crate::error::CorruptKind::OutOfBounds,
        })?;
    if recorded_len_usize != trailer_offset {
        return Err(VectorError::Corrupt {
            section: crate::error::Section::Trailer,
            offset: trailer_offset_u64.saturating_add(8),
            kind: crate::error::CorruptKind::OutOfBounds,
        });
    }
    Ok(trailer_offset)
}
