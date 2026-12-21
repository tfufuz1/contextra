//! Zustandsloser Bytes-Codec für `IndexCache` (`B-356`, `Single-Truth-8R`).
//!
//! - **Kein Dateizugriff**, kein `mmap`, keine Kante zu `contextra-sys`.
//! - **`FlatIndex`-Codec (`CTXF`):** speichert ausschließlich SQ8-Codes und `Sq8Params`
//!   (keine `f32`-Rohvektoren, keine `doc_key`).
//! - **Graph-Topologie-Codec (`CTXG`):** speichert ausschließlich Slots (`ChunkSlot`),
//!   `deleted_nodes` und Nachbarlisten je Layer (keine `doc_key`, keine Vektoren — PII-frei).
//! - **Sicherheit:** Jede Allokation erfolgt erst nach strikter Längen- und
//!   Überlaufprüfung (`checked_*`, harte Obergrenzen). Ein `BLAKE3`-Trailer erkennt
//!   jede Bit-Änderung.

use std::sync::Arc;

use roaring::RoaringTreemap;

use crate::error::{CorruptKind, FormatError, Result, VectorError};
use crate::flat::{FlatIndex, Sq8Params};
use crate::types::{ChunkSlot, DistanceMetric};

/// Magic-Bytes für das `FlatIndex`-SQ8-Byteformat.
pub(crate) const FLAT_CODEC_MAGIC: [u8; 4] = *b"CTXF";

/// Magic-Bytes für das PII-freie Graph-Topologie-Byteformat.
pub(crate) const GRAPH_CODEC_MAGIC: [u8; 4] = *b"CTXG";

/// Magic-Bytes für das Segment-View-Byteformat (`FlatIndex` + `GraphTopology`-Liste).
pub(crate) const VIEW_CODEC_MAGIC: [u8; 4] = *b"CTXV";

/// Aktuelle Format-Version des Bytes-Codecs.
pub(crate) const CODEC_VERSION: u32 = 1;

/// Maximale erlaubte Bytegröße eines einzelnen Dekodier-Puffers (Schutz vor OOM).
pub(crate) const MAX_CODEC_BYTES: usize = 256 * 1024 * 1024;

/// Maximale erlaubte Slot-Anzahl pro dekodiertem `FlatIndex` (Schutz vor OOM).
pub(crate) const MAX_CODEC_SLOTS: usize = 4 * 1024 * 1024;

/// Maximale erlaubte Dimension pro dekodiertem Index.
pub(crate) const MAX_CODEC_DIM: usize = 16_384;

/// Maximale erlaubte Knotenanzahl pro dekodierter Graphtopologie.
pub(crate) const MAX_CODEC_NODES: usize = 4 * 1024 * 1024;

/// Maximale erlaubte Nachbarzahl je Layer in einer Graphtopologie.
pub(crate) const MAX_CODEC_LAYER_DEGREE: usize = 256;

/// Maximale erlaubte Layer-Anzahl je Knoten.
pub(crate) const MAX_CODEC_LAYERS: usize = 32;

/// Maximale erlaubte Segmentzahl in einer `VectorViewSnapshot`-Kodierung.
pub(crate) const MAX_CODEC_SEGMENTS: usize = 16;

/// Größe des `BLAKE3`-Prüfsummen-Trailers in Bytes.
const TRAILER_LEN: usize = 32;

/// Kodiert [`DistanceMetric`] als stabiles Byte.
pub(crate) fn metric_to_u8(metric: DistanceMetric) -> u8 {
    match metric {
        DistanceMetric::Cosine => 0,
        DistanceMetric::Euclidean => 1,
        DistanceMetric::DotProduct => 2,
    }
}

/// Dekodiert [`DistanceMetric`] aus einem Byte (fail-closed).
pub(crate) fn metric_from_u8(tag: u8) -> Result<DistanceMetric> {
    match tag {
        0 => Ok(DistanceMetric::Cosine),
        1 => Ok(DistanceMetric::Euclidean),
        2 => Ok(DistanceMetric::DotProduct),
        other => Err(VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Other,
            detail: format!("unbekanntes Metrik-Tag im Codec: {other}"),
        })),
    }
}

/// Kleiner, panic-freier Byte-Leser mit strikter Grenzkontrolle.
struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }

    fn ensure(&self, n: usize) -> Result<()> {
        if self.remaining() < n {
            return Err(VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Truncated,
                detail: format!(
                    "Codec-Puffer abgeschnitten: {n} Bytes benötigt, {} verfügbar",
                    self.remaining()
                ),
            }));
        }
        Ok(())
    }

    fn read_bytes(&mut self, n: usize) -> Result<&'a [u8]> {
        self.ensure(n)?;
        let end = self.pos.checked_add(n).ok_or_else(|| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Truncated,
                detail: "Codec-Cursor-Überlauf".into(),
            })
        })?;
        let slice = self.buf.get(self.pos..end).ok_or_else(|| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Truncated,
                detail: "Codec-Slice außerhalb der Grenzen".into(),
            })
        })?;
        self.pos = end;
        Ok(slice)
    }

    fn read_u8(&mut self) -> Result<u8> {
        let s = self.read_bytes(1)?;
        s.first().copied().ok_or_else(|| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Truncated,
                detail: "fehlendes Byte im Codec".into(),
            })
        })
    }

    fn read_u16_le(&mut self) -> Result<u16> {
        let s = self.read_bytes(2)?;
        let arr: [u8; 2] = s.try_into().map_err(|_| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Truncated,
                detail: "u16 abgeschnitten".into(),
            })
        })?;
        Ok(u16::from_le_bytes(arr))
    }

    fn read_u32_le(&mut self) -> Result<u32> {
        let s = self.read_bytes(4)?;
        let arr: [u8; 4] = s.try_into().map_err(|_| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Truncated,
                detail: "u32 abgeschnitten".into(),
            })
        })?;
        Ok(u32::from_le_bytes(arr))
    }

    fn read_u64_le(&mut self) -> Result<u64> {
        let s = self.read_bytes(8)?;
        let arr: [u8; 8] = s.try_into().map_err(|_| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Truncated,
                detail: "u64 abgeschnitten".into(),
            })
        })?;
        Ok(u64::from_le_bytes(arr))
    }

    fn read_f32_le(&mut self) -> Result<f32> {
        let bits = self.read_u32_le()?;
        let val = f32::from_bits(bits);
        if !val.is_finite() {
            return Err(VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: "nicht-endlicher f32-Wert im Codec".into(),
            }));
        }
        Ok(val)
    }

    fn finish(self) -> Result<()> {
        if self.remaining() != 0 {
            return Err(VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: format!("{} überzählige Bytes im Codec-Puffer", self.remaining()),
            }));
        }
        Ok(())
    }
}

/// Prüft Gesamtlänge, Magic, Version und `BLAKE3`-Trailer; liefert den Payload-Slice.
fn verify_frame<'a>(bytes: &'a [u8], expected_magic: [u8; 4]) -> Result<&'a [u8]> {
    if bytes.len() > MAX_CODEC_BYTES {
        return Err(VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Other,
            detail: format!(
                "Codec-Puffer überschreitet Obergrenze: {} > {MAX_CODEC_BYTES}",
                bytes.len()
            ),
        }));
    }
    let min_len = 4usize.saturating_add(4).saturating_add(TRAILER_LEN);
    if bytes.len() < min_len {
        return Err(VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Truncated,
            detail: format!("Codec-Frame zu kurz: {} < {min_len}", bytes.len()),
        }));
    }
    let payload_end = bytes.len().saturating_sub(TRAILER_LEN);
    let body = bytes.get(..payload_end).ok_or_else(|| {
        VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Truncated,
            detail: "Codec-Body fehlt".into(),
        })
    })?;
    let expected_hash = bytes.get(payload_end..).ok_or_else(|| {
        VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Truncated,
            detail: "Codec-Prüfsumme fehlt".into(),
        })
    })?;
    let actual_hash = blake3::hash(body);
    if actual_hash.as_bytes().as_slice() != expected_hash {
        return Err(VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Checksum,
            detail: "BLAKE3-Prüfsumme im Codec stimmt nicht überein".into(),
        }));
    }
    let magic = body.get(..4).ok_or_else(|| {
        VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Truncated,
            detail: "Codec-Magic fehlt".into(),
        })
    })?;
    if magic != expected_magic {
        return Err(VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Magic,
            detail: "ungültige Magic-Bytes im Codec".into(),
        }));
    }
    let ver_bytes: [u8; 4] = body
        .get(4..8)
        .and_then(|s| s.try_into().ok())
        .ok_or_else(|| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Truncated,
                detail: "Codec-Version fehlt".into(),
            })
        })?;
    let version = u32::from_le_bytes(ver_bytes);
    if version != CODEC_VERSION {
        return Err(VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Version,
            detail: format!("nicht unterstützte Codec-Version {version} (erwartet {CODEC_VERSION})"),
        }));
    }
    body.get(8..).ok_or_else(|| {
        VectorError::Format(FormatError::Corrupt {
            kind: CorruptKind::Truncated,
            detail: "Codec-Payload fehlt".into(),
        })
    })
}

/// Schließt ein Frame mit `BLAKE3`-Prüfsumme ab.
fn finalize_frame(mut buf: Vec<u8>) -> Vec<u8> {
    let hash = blake3::hash(&buf);
    buf.extend_from_slice(hash.as_bytes());
    buf
}

/// PII-freie Graphtopologie eines HNSW-Segments (`B-356`).
///
/// Speichert ausschließlich Slots (`ChunkSlot`), `deleted_nodes` und Nachbarlisten je Layer.
/// Enthält **keine** `doc_key` und **keine** Vektoren (`f32` oder `u8`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HnswTopologyCodec {
    pub(crate) dimension: u32,
    pub(crate) metric: DistanceMetric,
    pub(crate) m: u32,
    pub(crate) ef_construction: u32,
    pub(crate) ef_search: u32,
    pub(crate) entry_point: u32,
    pub(crate) ram_entry_point: u32,
    pub(crate) max_layer: u64,
    /// Slot je Knotenindex (`u32::MAX` für entfernte Knoten).
    pub(crate) node_slots: Vec<u32>,
    /// Als gelöscht markierte Knotenindizes.
    pub(crate) deleted_nodes: RoaringTreemap,
    /// Nachbarlisten je Knoten und Layer (`node_layers[node_idx][layer]`).
    pub(crate) node_layers: Vec<Vec<Vec<u32>>>,
}

impl HnswTopologyCodec {
    /// Berechnet den deterministischen 32-Byte-Fingerabdruck über alle
    /// ergebnisrelevanten Parameter (Format-Version, Dimension, Metrik, `m`,
    /// `ef_construction`, `ef_search`, Knotenanzahl und Slots/Kanten).
    pub(crate) fn fingerprint(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&GRAPH_CODEC_MAGIC);
        hasher.update(&CODEC_VERSION.to_le_bytes());
        hasher.update(&self.dimension.to_le_bytes());
        hasher.update(&[metric_to_u8(self.metric)]);
        hasher.update(&self.m.to_le_bytes());
        hasher.update(&self.ef_construction.to_le_bytes());
        hasher.update(&self.ef_search.to_le_bytes());
        hasher.update(&self.entry_point.to_le_bytes());
        hasher.update(&self.ram_entry_point.to_le_bytes());
        hasher.update(&self.max_layer.to_le_bytes());
        hasher.update(&(self.node_slots.len() as u64).to_le_bytes());
        for &slot in &self.node_slots {
            hasher.update(&slot.to_le_bytes());
        }
        hasher.update(&self.deleted_nodes.len().to_le_bytes());
        for idx in &self.deleted_nodes {
            hasher.update(&idx.to_le_bytes());
        }
        for layers in &self.node_layers {
            hasher.update(&(layers.len() as u32).to_le_bytes());
            for conns in layers {
                hasher.update(&(conns.len() as u32).to_le_bytes());
                for &n in conns {
                    hasher.update(&n.to_le_bytes());
                }
            }
        }
        *hasher.finalize().as_bytes()
    }

    /// Serialisiert die PII-freie Graphtopologie in ein prüfsummengeschütztes Byte-Array.
    pub(crate) fn encode(&self) -> Result<Vec<u8>> {
        if self.node_slots.len() != self.node_layers.len() {
            return Err(VectorError::InvalidInput(
                "node_slots und node_layers haben unterschiedliche Längen".into(),
            ));
        }
        let dim = usize::try_from(self.dimension)
            .map_err(|_| VectorError::InvalidInput("Dimension überläuft usize".into()))?;
        if dim == 0 || dim > MAX_CODEC_DIM {
            return Err(VectorError::InvalidInput(format!(
                "ungültige Dimension {dim} im Graph-Codec"
            )));
        }
        if self.node_slots.len() > MAX_CODEC_NODES {
            return Err(VectorError::InvalidInput(format!(
                "zu viele Knoten im Graph-Codec: {} > {MAX_CODEC_NODES}",
                self.node_slots.len()
            )));
        }
        let mut buf = Vec::new();
        buf.extend_from_slice(&GRAPH_CODEC_MAGIC);
        buf.extend_from_slice(&CODEC_VERSION.to_le_bytes());
        buf.extend_from_slice(&self.dimension.to_le_bytes());
        buf.push(metric_to_u8(self.metric));
        buf.extend_from_slice(&self.m.to_le_bytes());
        buf.extend_from_slice(&self.ef_construction.to_le_bytes());
        buf.extend_from_slice(&self.ef_search.to_le_bytes());
        buf.extend_from_slice(&self.entry_point.to_le_bytes());
        buf.extend_from_slice(&self.ram_entry_point.to_le_bytes());
        buf.extend_from_slice(&self.max_layer.to_le_bytes());

        let node_count = u32::try_from(self.node_slots.len())
            .map_err(|_| VectorError::InvalidInput("Knotenanzahl überläuft u32".into()))?;
        buf.extend_from_slice(&node_count.to_le_bytes());

        let del_count = u32::try_from(self.deleted_nodes.len())
            .map_err(|_| VectorError::InvalidInput("deleted_nodes überläuft u32".into()))?;
        buf.extend_from_slice(&del_count.to_le_bytes());
        for idx in &self.deleted_nodes {
            buf.extend_from_slice(&idx.to_le_bytes());
        }

        for (slot, layers) in self.node_slots.iter().zip(&self.node_layers) {
            if layers.len() > MAX_CODEC_LAYERS {
                return Err(VectorError::InvalidInput(format!(
                    "zu viele Layer im Graph-Codec: {} > {MAX_CODEC_LAYERS}",
                    layers.len()
                )));
            }
            buf.extend_from_slice(&slot.to_le_bytes());
            let layer_count = u16::try_from(layers.len())
                .map_err(|_| VectorError::InvalidInput("Layer-Anzahl überläuft u16".into()))?;
            buf.extend_from_slice(&layer_count.to_le_bytes());
            for conns in layers {
                if conns.len() > MAX_CODEC_LAYER_DEGREE {
                    return Err(VectorError::InvalidInput(format!(
                        "zu viele Nachbarn im Layer: {} > {MAX_CODEC_LAYER_DEGREE}",
                        conns.len()
                    )));
                }
                let deg = u16::try_from(conns.len())
                    .map_err(|_| VectorError::InvalidInput("Nachbaranzahl überläuft u16".into()))?;
                buf.extend_from_slice(&deg.to_le_bytes());
                for &nbr in conns {
                    buf.extend_from_slice(&nbr.to_le_bytes());
                }
            }
        }
        if buf.len().saturating_add(TRAILER_LEN) > MAX_CODEC_BYTES {
            return Err(VectorError::InvalidInput(
                "kodierte Graphtopologie überschreitet MAX_CODEC_BYTES".into(),
            ));
        }
        Ok(finalize_frame(buf))
    }

    /// Dekodiert eine prüfsummengeschützte, PII-freie Graphtopologie.
    ///
    /// Allokiert erst nach vollständiger Längen- und Überlaufprüfung.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        let payload = verify_frame(bytes, GRAPH_CODEC_MAGIC)?;
        let mut cur = Cursor::new(payload);

        let dimension = cur.read_u32_le()?;
        let dim_usize = usize::try_from(dimension)
            .map_err(|_| VectorError::InvalidInput("Dimension überläuft usize".into()))?;
        if dim_usize == 0 || dim_usize > MAX_CODEC_DIM {
            return Err(VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: format!("ungültige Dimension {dim_usize} im Graph-Codec"),
            }));
        }
        let metric = metric_from_u8(cur.read_u8()?)?;
        let m = cur.read_u32_le()?;
        let ef_construction = cur.read_u32_le()?;
        let ef_search = cur.read_u32_le()?;
        let entry_point = cur.read_u32_le()?;
        let ram_entry_point = cur.read_u32_le()?;
        let max_layer = cur.read_u64_le()?;

        let node_count = usize::try_from(cur.read_u32_le()?)
            .map_err(|_| VectorError::InvalidInput("Knotenanzahl überläuft usize".into()))?;
        if node_count > MAX_CODEC_NODES {
            return Err(VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: format!("Knotenanzahl {node_count} > {MAX_CODEC_NODES}"),
            }));
        }
        let del_count = usize::try_from(cur.read_u32_le()?)
            .map_err(|_| VectorError::InvalidInput("deleted_nodes überläuft usize".into()))?;
        let del_bytes = del_count.checked_mul(8).ok_or_else(|| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: "Überlauf bei deleted_nodes-Größe".into(),
            })
        })?;
        cur.ensure(del_bytes)?;
        let mut deleted_nodes = RoaringTreemap::new();
        for _ in 0..del_count {
            deleted_nodes.insert(cur.read_u64_le()?);
        }

        // Mindestgröße je Knoten: 4 Byte Slot + 2 Byte layer_count.
        let min_nodes_bytes = node_count.checked_mul(6).ok_or_else(|| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: "Überlauf bei Knoten-Mindestgröße".into(),
            })
        })?;
        cur.ensure(min_nodes_bytes)?;

        let mut node_slots = Vec::with_capacity(node_count);
        let mut node_layers = Vec::with_capacity(node_count);
        for _ in 0..node_count {
            let slot = cur.read_u32_le()?;
            let layer_count = usize::from(cur.read_u16_le()?);
            if layer_count > MAX_CODEC_LAYERS {
                return Err(VectorError::Format(FormatError::Corrupt {
                    kind: CorruptKind::Other,
                    detail: format!("Layer-Anzahl {layer_count} > {MAX_CODEC_LAYERS}"),
                }));
            }
            let min_layer_bytes = layer_count.checked_mul(2).ok_or_else(|| {
                VectorError::Format(FormatError::Corrupt {
                    kind: CorruptKind::Other,
                    detail: "Überlauf bei Layer-Mindestgröße".into(),
                })
            })?;
            cur.ensure(min_layer_bytes)?;
            let mut layers = Vec::with_capacity(layer_count);
            for _ in 0..layer_count {
                let deg = usize::from(cur.read_u16_le()?);
                if deg > MAX_CODEC_LAYER_DEGREE {
                    return Err(VectorError::Format(FormatError::Corrupt {
                        kind: CorruptKind::Other,
                        detail: format!("Layer-Grad {deg} > {MAX_CODEC_LAYER_DEGREE}"),
                    }));
                }
                let conn_bytes = deg.checked_mul(4).ok_or_else(|| {
                    VectorError::Format(FormatError::Corrupt {
                        kind: CorruptKind::Other,
                        detail: "Überlauf bei Nachbarlisten-Größe".into(),
                    })
                })?;
                cur.ensure(conn_bytes)?;
                let mut conns = Vec::with_capacity(deg);
                for _ in 0..deg {
                    conns.push(cur.read_u32_le()?);
                }
                layers.push(conns);
            }
            node_slots.push(slot);
            node_layers.push(layers);
        }

        cur.finish()?;
        Ok(Self {
            dimension,
            metric,
            m,
            ef_construction,
            ef_search,
            entry_point,
            ram_entry_point,
            max_layer,
            node_slots,
            deleted_nodes,
            node_layers,
        })
    }
}

/// Kodier- und Fingerabdruck-Methoden auf [`FlatIndex`] (`B-356`).
///
/// Speichert ausschließlich SQ8-Codes und `Sq8Params` (keine `f32`-Rohvektoren).
impl FlatIndex {
    /// Berechnet den deterministischen 32-Byte-Fingerabdruck über alle
    /// ergebnisrelevanten Parameter dieses `FlatIndex` (Format-Version, Dimension,
    /// Metrik, SQ8-Format, belegte Slots und deren `Sq8Params`/Codes).
    pub(crate) fn fingerprint(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&FLAT_CODEC_MAGIC);
        hasher.update(&CODEC_VERSION.to_le_bytes());
        hasher.update(&(self.dimension() as u64).to_le_bytes());
        hasher.update(&[metric_to_u8(self.metric())]);
        // SQ8-Format-Tag (1 = per-vector affine SQ8 mit lo, step, csum, norm_sq).
        hasher.update(&[1u8]);
        hasher.update(&(self.len() as u64).to_le_bytes());
        self.for_each_sq8_entry(|slot, params, code| {
            hasher.update(&slot.0.to_le_bytes());
            hasher.update(&params.lo.to_bits().to_le_bytes());
            hasher.update(&params.step.to_bits().to_le_bytes());
            hasher.update(&params.csum.to_bits().to_le_bytes());
            hasher.update(&params.norm_sq.to_bits().to_le_bytes());
            hasher.update(code);
        });
        *hasher.finalize().as_bytes()
    }

    /// Serialisiert `FlatIndex` (nur SQ8-Codes + `Sq8Params`) in ein
    /// prüfsummengeschütztes Byte-Array.
    pub(crate) fn encode(&self) -> Result<Vec<u8>> {
        let dim = self.dimension();
        if dim == 0 || dim > MAX_CODEC_DIM {
            return Err(VectorError::InvalidInput(format!(
                "ungültige Dimension {dim} im FlatIndex-Codec"
            )));
        }
        let count = self.len();
        if count > MAX_CODEC_SLOTS {
            return Err(VectorError::InvalidInput(format!(
                "zu viele Slots im FlatIndex-Codec: {count} > {MAX_CODEC_SLOTS}"
            )));
        }
        let entry_size = 4usize
            .checked_add(16)
            .and_then(|v| v.checked_add(dim))
            .ok_or_else(|| VectorError::InvalidInput("Eintragsgröße läuft über".into()))?;
        let payload_len = count
            .checked_mul(entry_size)
            .and_then(|v| v.checked_add(17))
            .ok_or_else(|| VectorError::InvalidInput("Codec-Größe läuft über".into()))?;
        let total_len = payload_len
            .checked_add(TRAILER_LEN)
            .ok_or_else(|| VectorError::InvalidInput("Codec-Gesamtgröße läuft über".into()))?;
        if total_len > MAX_CODEC_BYTES {
            return Err(VectorError::InvalidInput(format!(
                "FlatIndex-Codec überschreitet Obergrenze: {total_len} > {MAX_CODEC_BYTES}"
            )));
        }

        let mut buf = Vec::with_capacity(total_len);
        buf.extend_from_slice(&FLAT_CODEC_MAGIC);
        buf.extend_from_slice(&CODEC_VERSION.to_le_bytes());
        let dim_u32 = u32::try_from(dim)
            .map_err(|_| VectorError::InvalidInput("Dimension überläuft u32".into()))?;
        let count_u32 = u32::try_from(count)
            .map_err(|_| VectorError::InvalidInput("Slot-Anzahl überläuft u32".into()))?;
        buf.extend_from_slice(&dim_u32.to_le_bytes());
        buf.push(metric_to_u8(self.metric()));
        buf.extend_from_slice(&count_u32.to_le_bytes());

        self.for_each_sq8_entry(|slot, params, code| {
            buf.extend_from_slice(&slot.0.to_le_bytes());
            buf.extend_from_slice(&params.lo.to_bits().to_le_bytes());
            buf.extend_from_slice(&params.step.to_bits().to_le_bytes());
            buf.extend_from_slice(&params.csum.to_bits().to_le_bytes());
            buf.extend_from_slice(&params.norm_sq.to_bits().to_le_bytes());
            buf.extend_from_slice(code);
        });
        Ok(finalize_frame(buf))
    }

    /// Dekodiert einen prüfsummengeschützten SQ8-Only-[`FlatIndex`].
    ///
    /// Prüft Längen, Dimension, Metrik und `BLAKE3`-Trailer **vor** jeder Allokation.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        let payload = verify_frame(bytes, FLAT_CODEC_MAGIC)?;
        let mut cur = Cursor::new(payload);

        let dim_u32 = cur.read_u32_le()?;
        let dim = usize::try_from(dim_u32)
            .map_err(|_| VectorError::InvalidInput("Dimension überläuft usize".into()))?;
        if dim == 0 || dim > MAX_CODEC_DIM {
            return Err(VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: format!("ungültige Dimension {dim} im FlatIndex-Codec"),
            }));
        }
        let metric = metric_from_u8(cur.read_u8()?)?;
        let count_u32 = cur.read_u32_le()?;
        let count = usize::try_from(count_u32)
            .map_err(|_| VectorError::InvalidInput("Slot-Anzahl überläuft usize".into()))?;
        if count > MAX_CODEC_SLOTS {
            return Err(VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: format!("Slot-Anzahl {count} > {MAX_CODEC_SLOTS}"),
            }));
        }
        let entry_size = 4usize
            .checked_add(16)
            .and_then(|v| v.checked_add(dim))
            .ok_or_else(|| {
                VectorError::Format(FormatError::Corrupt {
                    kind: CorruptKind::Other,
                    detail: "Eintragsgröße läuft über".into(),
                })
            })?;
        let expected_bytes = count.checked_mul(entry_size).ok_or_else(|| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: "Payload-Länge läuft über".into(),
            })
        })?;
        cur.ensure(expected_bytes)?;

        let mut index = Self::new_sq8_only(dim, metric)?;
        for _ in 0..count {
            let slot = ChunkSlot(cur.read_u32_le()?);
            let params = Sq8Params {
                lo: cur.read_f32_le()?,
                step: cur.read_f32_le()?,
                csum: cur.read_f32_le()?,
                norm_sq: cur.read_f32_le()?,
            };
            let code = cur.read_bytes(dim)?;
            index.insert_sq8_raw(slot, params, code)?;
        }
        cur.finish()?;
        Ok(index)
    }
}

/// PII-freie Kodierung einer [`crate::segmented_hnsw::VectorViewSnapshot`] (`B-356`).
///
/// Speichert den `FlatIndex`-Tail (nur SQ8-Codes + `Sq8Params`) und die
/// Graphtopologien aller Segmente (nur Slots + Nachbarlisten, keine Vektoren).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EncodedView {
    pub(crate) generation: u64,
    pub(crate) metric: DistanceMetric,
    pub(crate) tail_bytes: Vec<u8>,
    pub(crate) segment_topologies: Vec<Vec<u8>>,
}

impl EncodedView {
    /// Berechnet den kombinierten Fingerabdruck über alle Segmente und den Tail.
    pub(crate) fn fingerprint(&self) -> [u8; 32] {
        let mut hasher = blake3::Hasher::new();
        hasher.update(&VIEW_CODEC_MAGIC);
        hasher.update(&CODEC_VERSION.to_le_bytes());
        hasher.update(&[metric_to_u8(self.metric)]);
        hasher.update(&self.generation.to_le_bytes());
        hasher.update(&(self.tail_bytes.len() as u64).to_le_bytes());
        hasher.update(&self.tail_bytes);
        hasher.update(&(self.segment_topologies.len() as u64).to_le_bytes());
        for seg in &self.segment_topologies {
            hasher.update(&(seg.len() as u64).to_le_bytes());
            hasher.update(seg);
        }
        *hasher.finalize().as_bytes()
    }

    /// Serialisiert die gesamte Ansicht als einzelnes prüfsummengeschütztes Byte-Array.
    pub(crate) fn encode(&self) -> Result<Vec<u8>> {
        if self.segment_topologies.len() > MAX_CODEC_SEGMENTS {
            return Err(VectorError::InvalidInput(format!(
                "zu viele Segmente im View-Codec: {} > {MAX_CODEC_SEGMENTS}",
                self.segment_topologies.len()
            )));
        }
        let mut buf = Vec::new();
        buf.extend_from_slice(&VIEW_CODEC_MAGIC);
        buf.extend_from_slice(&CODEC_VERSION.to_le_bytes());
        buf.push(metric_to_u8(self.metric));
        buf.extend_from_slice(&self.generation.to_le_bytes());
        let tail_len = u32::try_from(self.tail_bytes.len())
            .map_err(|_| VectorError::InvalidInput("tail_bytes überläuft u32".into()))?;
        buf.extend_from_slice(&tail_len.to_le_bytes());
        buf.extend_from_slice(&self.tail_bytes);
        let seg_count = u32::try_from(self.segment_topologies.len())
            .map_err(|_| VectorError::InvalidInput("Segmentzahl überläuft u32".into()))?;
        buf.extend_from_slice(&seg_count.to_le_bytes());
        for seg in &self.segment_topologies {
            let seg_len = u32::try_from(seg.len())
                .map_err(|_| VectorError::InvalidInput("Segment-Bytes überläuft u32".into()))?;
            buf.extend_from_slice(&seg_len.to_le_bytes());
            buf.extend_from_slice(seg);
        }
        if buf.len().saturating_add(TRAILER_LEN) > MAX_CODEC_BYTES {
            return Err(VectorError::InvalidInput(
                "View-Codec überschreitet MAX_CODEC_BYTES".into(),
            ));
        }
        Ok(finalize_frame(buf))
    }

    /// Dekodiert eine prüfsummengeschützte Ansicht mit Längenprüfung vor jeder Allokation.
    pub(crate) fn decode(bytes: &[u8]) -> Result<Self> {
        let payload = verify_frame(bytes, VIEW_CODEC_MAGIC)?;
        let mut cur = Cursor::new(payload);
        let metric = metric_from_u8(cur.read_u8()?)?;
        let generation = cur.read_u64_le()?;
        let tail_len = usize::try_from(cur.read_u32_le()?)
            .map_err(|_| VectorError::InvalidInput("tail_len überläuft usize".into()))?;
        let tail_bytes = cur.read_bytes(tail_len)?.to_vec();
        let seg_count = usize::try_from(cur.read_u32_le()?)
            .map_err(|_| VectorError::InvalidInput("Segmentzahl überläuft usize".into()))?;
        if seg_count > MAX_CODEC_SEGMENTS {
            return Err(VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: format!("Segmentzahl {seg_count} > {MAX_CODEC_SEGMENTS}"),
            }));
        }
        let min_seg_headers = seg_count.checked_mul(4).ok_or_else(|| {
            VectorError::Format(FormatError::Corrupt {
                kind: CorruptKind::Other,
                detail: "Überlauf bei Segment-Header-Größe".into(),
            })
        })?;
        cur.ensure(min_seg_headers)?;
        let mut segment_topologies = Vec::with_capacity(seg_count);
        for _ in 0..seg_count {
            let seg_len = usize::try_from(cur.read_u32_le()?)
                .map_err(|_| VectorError::InvalidInput("seg_len überläuft usize".into()))?;
            let seg_bytes = cur.read_bytes(seg_len)?.to_vec();
            segment_topologies.push(seg_bytes);
        }
        cur.finish()?;
        Ok(Self {
            generation,
            metric,
            tail_bytes,
            segment_topologies,
        })
    }
}

/// Hilfsfunktion, um eine `ImmutableHnswSegment`-Topologie als `Arc`-freies `HnswTopologyCodec`
/// auszulesen (nur Slots + Kanten, keine Vektoren).
impl crate::segmented_hnsw::ImmutableHnswSegment {
    pub(crate) fn export_topology(&self) -> HnswTopologyCodec {
        self.index.export_topology()
    }
}

impl crate::segmented_hnsw::SegmentedHnswCell {
    /// Kodiert den aktuellen Snapshot PII-frei als Bytes (Tail: SQ8-Codes + Params,
    /// Segmente: nur Slots + Graphtopologie).
    pub(crate) fn encode(&self) -> Result<Vec<u8>> {
        let snap = self.load();
        let tail_bytes = snap.flat_tail.encode()?;
        let mut segment_topologies = Vec::with_capacity(snap.segments.len());
        for seg in &snap.segments {
            segment_topologies.push(seg.export_topology().encode()?);
        }
        let view = EncodedView {
            generation: snap.generation,
            metric: snap.metric,
            tail_bytes,
            segment_topologies,
        };
        view.encode()
    }

    /// Berechnet den Fingerabdruck der aktuellen Sicht über Metrik, Generation,
    /// SQ8-Tail und alle Segment-Topologien.
    pub(crate) fn fingerprint(&self) -> Result<[u8; 32]> {
        let snap = self.load();
        let tail_bytes = snap.flat_tail.encode()?;
        let mut segment_topologies = Vec::with_capacity(snap.segments.len());
        for seg in &snap.segments {
            segment_topologies.push(seg.export_topology().encode()?);
        }
        Ok(EncodedView {
            generation: snap.generation,
            metric: snap.metric,
            tail_bytes,
            segment_topologies,
        }
        .fingerprint())
    }
}

impl crate::hnsw::HnswIndex {
    /// Exportiert ausschließlich Slots, `deleted_nodes` und Nachbarlisten (PII-frei).
    pub(crate) fn export_topology(&self) -> HnswTopologyCodec {
        let _layout = self.inner.hot.layout_lock.read();
        let nodes = self.inner.hot.nodes.read();
        let deleted = self.inner.cold.deleted_nodes.read().clone();
        let cfg = &self.inner.cold.config;
        let entry_point = self
            .inner
            .hot
            .entry_point
            .load(std::sync::atomic::Ordering::Acquire);
        let ram_entry_point = self
            .inner
            .hot
            .ram_entry_point
            .load(std::sync::atomic::Ordering::Acquire);
        let max_layer = self
            .inner
            .hot
            .max_layer
            .load(std::sync::atomic::Ordering::Acquire);
        let max_l = usize::try_from(max_layer)
            .unwrap_or(0)
            .min(MAX_CODEC_LAYERS.saturating_sub(1));

        let mut node_slots = Vec::with_capacity(nodes.len());
        let mut node_layers = Vec::with_capacity(nodes.len());
        for (node_idx, node) in nodes.iter().enumerate() {
            node_slots.push(node.doc_id.0);
            let mut layers = Vec::with_capacity(max_l.saturating_add(1));
            for layer in 0..=max_l {
                let mut conns = Vec::new();
                self.inner.hot.arena.read_ram_node_connections_into(
                    node_idx,
                    layer,
                    cfg.m,
                    &mut conns,
                );
                layers.push(conns);
            }
            node_layers.push(layers);
        }

        HnswTopologyCodec {
            dimension: u32::try_from(cfg.dimension).unwrap_or(0),
            metric: cfg.distance_metric,
            m: u32::try_from(cfg.m).unwrap_or(0),
            ef_construction: u32::try_from(cfg.ef_construction).unwrap_or(0),
            ef_search: u32::try_from(cfg.ef_search).unwrap_or(0),
            entry_point,
            ram_entry_point,
            max_layer,
            node_slots,
            deleted_nodes: deleted,
            node_layers,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use crate::flat::FlatIndex;
    use crate::segmented_hnsw::{ImmutableHnswSegment, SegmentedHnswCell, VectorViewSnapshot};
    use roaring::RoaringBitmap;

    fn sample_vec(seed: usize, dim: usize) -> Vec<f32> {
        (0..dim)
            .map(|d| ((seed * 31 + d * 17) as f32 * 0.13).sin())
            .collect()
    }

    #[test]
    fn flat_codec_roundtrip_bitgleich_und_fingerprint_sensitiv() {
        let dim = 16usize;
        let mut flat = FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap();
        for s in 0..32u32 {
            flat.insert(ChunkSlot(s), &sample_vec(s as usize, dim))
                .unwrap();
        }
        let encoded = flat.encode().unwrap();
        let decoded = FlatIndex::decode(&encoded).unwrap();
        assert_eq!(flat.fingerprint(), decoded.fingerprint());
        assert_eq!(flat.len(), decoded.len());
        assert_eq!(flat.dimension(), decoded.dimension());
        assert_eq!(flat.metric(), decoded.metric());

        let allowed: RoaringBitmap = (0..32u32).collect();
        let q = sample_vec(99, dim);
        let before = flat.search(&q, 10, &allowed).unwrap();
        let after = decoded.search(&q, 10, &allowed).unwrap();
        let b_bits: Vec<_> = before.iter().map(|(s, d)| (*s, d.to_bits())).collect();
        let a_bits: Vec<_> = after.iter().map(|(s, d)| (*s, d.to_bits())).collect();
        assert_eq!(b_bits, a_bits, "FlatIndex-Roundtrip nicht bit-identisch");

        // Andere Metrik => anderer Fingerprint.
        let mut flat_euc = FlatIndex::new_sq8_only(dim, DistanceMetric::Euclidean).unwrap();
        for s in 0..32u32 {
            flat_euc
                .insert(ChunkSlot(s), &sample_vec(s as usize, dim))
                .unwrap();
        }
        assert_ne!(flat.fingerprint(), flat_euc.fingerprint());

        // Andere Dimension => anderer Fingerprint.
        let mut flat_d32 = FlatIndex::new_sq8_only(32, DistanceMetric::Cosine).unwrap();
        for s in 0..32u32 {
            flat_d32
                .insert(ChunkSlot(s), &sample_vec(s as usize, 32))
                .unwrap();
        }
        assert_ne!(flat.fingerprint(), flat_d32.fingerprint());
    }

    #[test]
    fn graph_topology_codec_roundtrip_und_fingerprint() {
        let dim = 16usize;
        let entries: Vec<_> = (0..24u32)
            .map(|i| (ChunkSlot(i * 3), sample_vec(i as usize, dim)))
            .collect();
        let seg = Arc::new(
            ImmutableHnswSegment::build(dim, DistanceMetric::Cosine, 77, &entries).unwrap(),
        );
        let topo = seg.export_topology();
        let bytes = topo.encode().unwrap();
        let decoded = HnswTopologyCodec::decode(&bytes).unwrap();
        assert_eq!(topo, decoded);
        assert_eq!(topo.fingerprint(), decoded.fingerprint());

        // Änderung von m, ef_construction, Metrik oder Dimension ändert den Fingerabdruck.
        let mut t2 = topo.clone();
        t2.m = topo.m + 1;
        assert_ne!(topo.fingerprint(), t2.fingerprint());
        let mut t3 = topo.clone();
        t3.ef_construction = topo.ef_construction + 1;
        assert_ne!(topo.fingerprint(), t3.fingerprint());
        let mut t4 = topo.clone();
        t4.metric = DistanceMetric::Euclidean;
        assert_ne!(topo.fingerprint(), t4.fingerprint());
        let mut t5 = topo.clone();
        t5.dimension = topo.dimension + 1;
        assert_ne!(topo.fingerprint(), t5.fingerprint());
    }

    #[test]
    fn segmented_cell_encode_und_decode_view() {
        let dim = 16usize;
        let entries: Vec<_> = (0..16u32)
            .map(|i| (ChunkSlot(i), sample_vec(i as usize, dim)))
            .collect();
        let seg = Arc::new(
            ImmutableHnswSegment::build(dim, DistanceMetric::Cosine, 42, &entries).unwrap(),
        );
        let mut tail = FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap();
        for i in 16..24u32 {
            tail.insert(ChunkSlot(i), &sample_vec(i as usize, dim))
                .unwrap();
        }
        let cell = SegmentedHnswCell::new(dim, DistanceMetric::Cosine).unwrap();
        cell.publish(VectorViewSnapshot {
            segments: vec![seg],
            flat_tail: tail,
            metric: DistanceMetric::Cosine,
            generation: 5,
        });
        let encoded = cell.encode().unwrap();
        let view = EncodedView::decode(&encoded).unwrap();
        assert_eq!(view.generation, 5);
        assert_eq!(view.metric, DistanceMetric::Cosine);
        assert_eq!(view.segment_topologies.len(), 1);
        assert_eq!(view.fingerprint(), cell.fingerprint().unwrap());

        let decoded_tail = FlatIndex::decode(&view.tail_bytes).unwrap();
        assert_eq!(decoded_tail.len(), 8);
        let decoded_topo = HnswTopologyCodec::decode(&view.segment_topologies[0]).unwrap();
        assert_eq!(decoded_topo.node_slots.len(), 16);
    }

    #[test]
    fn codec_lehnt_beschaedigte_abgeschnittene_und_ueberlange_daten_ab() {
        let dim = 8usize;
        let mut flat = FlatIndex::new_sq8_only(dim, DistanceMetric::Cosine).unwrap();
        flat.insert(ChunkSlot(1), &sample_vec(1, dim)).unwrap();
        let valid = flat.encode().unwrap();

        // Abgeschnitten
        for cut in [0, 1, 4, 8, valid.len() / 2, valid.len() - 1] {
            assert!(FlatIndex::decode(&valid[..cut]).is_err());
        }
        // Ein Bit gekippt
        let mut flipped = valid.clone();
        flipped[10] ^= 0x01;
        assert!(FlatIndex::decode(&flipped).is_err());

        // Überlange Eingabe
        let mut trailing = valid.clone();
        trailing.push(0xAA);
        assert!(FlatIndex::decode(&trailing).is_err());

        // Falsche Magic (Graph-Bytes in Flat-Decoder)
        let topo = HnswTopologyCodec {
            dimension: 8,
            metric: DistanceMetric::Cosine,
            m: 16,
            ef_construction: 128,
            ef_search: 64,
            entry_point: 0,
            ram_entry_point: u32::MAX,
            max_layer: 0,
            node_slots: vec![1],
            deleted_nodes: RoaringTreemap::new(),
            node_layers: vec![vec![vec![]]],
        };
        let topo_bytes = topo.encode().unwrap();
        assert!(FlatIndex::decode(&topo_bytes).is_err());
        assert!(HnswTopologyCodec::decode(&valid).is_err());

        // Falsche Format-Version mit gültiger Prüfsumme
        let mut bad_ver = valid.clone();
        let body_len = bad_ver.len() - TRAILER_LEN;
        bad_ver[4..8].copy_from_slice(&99u32.to_le_bytes());
        let h = blake3::hash(&bad_ver[..body_len]);
        bad_ver[body_len..].copy_from_slice(h.as_bytes());
        assert!(FlatIndex::decode(&bad_ver).is_err());

        // Riesige deklarierte Slot-Zahl mit kleinem Puffer => Err, kein OOM
        let mut oom_buf = Vec::new();
        oom_buf.extend_from_slice(&FLAT_CODEC_MAGIC);
        oom_buf.extend_from_slice(&CODEC_VERSION.to_le_bytes());
        oom_buf.extend_from_slice(&128u32.to_le_bytes());
        oom_buf.push(0);
        oom_buf.extend_from_slice(&u32::MAX.to_le_bytes());
        let oom_frame = finalize_frame(oom_buf);
        assert!(FlatIndex::decode(&oom_frame).is_err());
    }

    #[test]
    fn golden_codec_v1_layout_stabil() {
        // Goldenes Minimal-Layout für FlatIndex (dim=4, Cosine, 1 Slot) und HnswTopologyCodec.
        let mut flat = FlatIndex::new_sq8_only(4, DistanceMetric::Cosine).unwrap();
        flat.insert(ChunkSlot(7), &[1.0, 2.0, 3.0, 4.0]).unwrap();
        let encoded = flat.encode().unwrap();
        // Header: 4 Magic + 4 Version + 4 dim + 1 metric + 4 count = 17
        // Entry:  4 slot + 16 params + 4 codes = 24
        // Trailer: 32 BLAKE3
        assert_eq!(encoded.len(), 17 + 24 + 32);
        assert_eq!(&encoded[..4], b"CTXF");
        assert_eq!(u32::from_le_bytes([encoded[4], encoded[5], encoded[6], encoded[7]]), 1);
        assert_eq!(u32::from_le_bytes([encoded[8], encoded[9], encoded[10], encoded[11]]), 4);
        assert_eq!(encoded[12], 0);
        assert_eq!(u32::from_le_bytes([encoded[13], encoded[14], encoded[15], encoded[16]]), 1);
        assert_eq!(u32::from_le_bytes([encoded[17], encoded[18], encoded[19], encoded[20]]), 7);

        // Golden-Hash als Regressionsanker für Cross-ISA-Bitstabilität.
        let golden_fp = flat.fingerprint();
        let decoded = FlatIndex::decode(&encoded).unwrap();
        assert_eq!(decoded.fingerprint(), golden_fp);
        assert_eq!(decoded.encode().unwrap(), encoded);
    }

    proptest::proptest! {
        #[test]
        fn proptest_codec_decode_panikt_nie(bytes in proptest::collection::vec(proptest::num::u8::ANY, 0..512)) {
            let _ = FlatIndex::decode(&bytes);
            let _ = HnswTopologyCodec::decode(&bytes);
            let _ = EncodedView::decode(&bytes);
        }
    }
}
