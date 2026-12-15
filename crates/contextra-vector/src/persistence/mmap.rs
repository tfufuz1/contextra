// FILE-CONTEXT
// ZWECK: Lesen von HNSW-Indexdateien über `pread` + Block-Cache (Standard) oder mmap.
// INVARIANTEN: Zero-Panic bei Deserialisierung; offener Deskriptor überlebt rename/unlink.
// NICHT-OFFENSICHTLICH: MmapIndex hält read-only FD; Schreibvorgänge laufen atomar über .tmp und Rename.
// HOTSPOTS: persistence/mmap.rs (MmapIndex::open)

use super::cache::BlockCacheStats;
#[cfg(not(feature = "mmap"))]
use super::cache::DEFAULT_BLOCK_CACHE_BYTES;
use super::source::{ByteSource, Bytes};
use super::{HnswHeader, NodeRecord};
use crate::error::Result;
use crate::error::{FormatError, VectorError};

/// Prüftiefe beim Öffnen einer Indexdatei (WP-V02 Schritt 3, V-14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenMode {
    /// O(1): Header, Trailer-Magic, gespeicherte Länge und Abschnittsgrenzen. Kein Volltext-Hash;
    /// eine Bitkippung in den Nutzdaten fällt erst bei [`MmapIndex::verify_integrity`] auf.
    Fast,
    /// Wie `Fast`, zusätzlich BLAKE3 über die ganze Datei (liest sie vollständig).
    Full,
}

fn trailer_checksum_error(file_len: usize) -> VectorError {
    VectorError::Corrupt {
        section: crate::error::Section::Trailer,
        offset: crate::casting::to_u64(file_len.saturating_sub(super::HNSW_V3_TRAILER_SIZE)),
        kind: crate::error::CorruptKind::Checksum,
    }
}

/// Prüft den V3/V4-Trailer und liefert das Ende der Nutzdaten. E/A-Fehler bleiben E/A-Fehler.
fn verify_trailer(source: &ByteSource, mode: OpenMode) -> Result<usize> {
    let file_len = source.len();
    let tail = source
        .read(
            file_len.saturating_sub(super::HNSW_V3_TRAILER_SIZE),
            file_len.min(super::HNSW_V3_TRAILER_SIZE),
        )?
        .ok_or_else(|| trailer_checksum_error(file_len))?;
    let end = super::verify_v3_trailer_tail(&tail, file_len)
        .map_err(|_| trailer_checksum_error(file_len))?;
    if mode == OpenMode::Full
        && tail.get(16..) != Some(source.hash_prefix(end)?.as_bytes().as_slice())
    {
        return Err(trailer_checksum_error(file_len));
    }
    Ok(end)
}

/// Ende des Knotenbereichs: `nodes_offset + node_count * NodeRecord::SIZE`.
fn nodes_end(header: &HnswHeader) -> Result<u64> {
    header
        .node_count()
        .checked_mul(crate::casting::to_u64(NodeRecord::SIZE))
        .and_then(|bytes| header.nodes_offset().checked_add(bytes))
        .ok_or(VectorError::Format(FormatError::SectionBounds))
}

/// Prüft das Abschnittslayout gegen Headerlänge und Nutzdatenende (vor jedem Slice-Zugriff).
fn validate_layout(header: &HnswHeader, header_len: usize, payload_end: usize) -> Result<()> {
    let payload_end = crate::casting::to_u64(payload_end);
    if header.node_count() > 0 {
        let nodes_offset = header.nodes_offset();
        if nodes_offset < crate::casting::to_u64(header_len) {
            return Err(VectorError::Format(FormatError::HeaderSize));
        }
        let nodes_end = nodes_end(header)?;
        if nodes_end > payload_end {
            return Err(VectorError::Format(FormatError::SectionBounds));
        }
        let connections_offset = header.connections_offset();
        if connections_offset < nodes_offset {
            return Err(VectorError::Format(FormatError::OffsetOrder));
        }
        if connections_offset < nodes_end {
            // V2/V3 tragen die ChunkSlot-Breite nicht im Header: ein zu kleiner Knotenbereich heißt dort
            // „mit anderer Breite geschrieben“. Ab V4 prüft der Header die Breite selbst.
            return Err(VectorError::Format(
                if matches!(
                    header.version(),
                    super::HNSW_VERSION_V2 | super::HNSW_VERSION_V3
                ) {
                    FormatError::DocIdWidth
                } else {
                    FormatError::OffsetOrder
                },
            ));
        }
        if connections_offset > payload_end {
            return Err(VectorError::Format(FormatError::SectionBounds));
        }
    }
    let calibration_len = u64::from(header.quant_calibration_len());
    if calibration_len > 0 {
        let calibration_end = header
            .quant_calibration_offset()
            .checked_add(calibration_len)
            .ok_or(VectorError::Format(FormatError::SectionBounds))?;
        if calibration_end > payload_end {
            return Err(VectorError::Format(FormatError::SectionBounds));
        }
    }
    Ok(())
}

#[derive(Clone)]
/// Leser einer HNSW-Indexdatei: `pread` mit Block-Cache (Standard) oder mmap (Feature `mmap`).
///
/// Felder sind privat (Kapselung, WP-4). Vertrag: Eine Datei ist nach dem Commit immutable;
/// Writer ersetzen sie ausschließlich per `rename` (siehe `persistence::durable`). Ein In-Place-
/// Truncate durch Dritte liegt außerhalb dieses Vertrags: `pread` meldet dann einen Fehler, ein
/// Mapping (Feature `mmap`) endet in SIGBUS. Klone teilen Datei und Cache.
pub struct MmapIndex {
    source: std::sync::Arc<ByteSource>,
    header: HnswHeader,
}

impl MmapIndex {
    /// Geparster Header.
    #[must_use]
    pub fn header(&self) -> &HnswHeader {
        &self.header
    }

    /// Zähler des Block-Cache; `None`, wenn die Datei per mmap gelesen wird.
    #[must_use]
    pub fn cache_stats(&self) -> Option<BlockCacheStats> {
        self.source.cache_stats()
    }

    /// Liest einen Dateibereich; `missing` benennt den Fehler, falls er außerhalb der Datei liegt.
    pub(crate) fn read_range(
        &self,
        offset: usize,
        len: usize,
        missing: &'static str,
    ) -> Result<Bytes<'_>> {
        self.source
            .read(offset, len)?
            .ok_or_else(|| VectorError::Io(missing.into()))
    }

    /// Öffnet eine Indexdatei im Modus [`OpenMode::Full`] (volle Prüfsumme, bisheriges Verhalten).
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self> {
        Self::open_with(path, OpenMode::Full)
    }

    /// Öffnet eine Indexdatei im gewählten Prüfmodus.
    ///
    /// Lesequelle ist `pread` mit [`DEFAULT_BLOCK_CACHE_BYTES`](super::DEFAULT_BLOCK_CACHE_BYTES); mit Feature `mmap` eine
    /// Speicherabbildung. Die Headerlänge folgt aus dem Versionsfeld
    /// ([`HnswHeader::encoded_len`]), nie aus der Dateigröße.
    pub fn open_with(path: impl AsRef<std::path::Path>, mode: OpenMode) -> Result<Self> {
        let file = Self::open_file(path.as_ref())?;
        #[cfg(feature = "mmap")]
        let source = ByteSource::mapped(&file)?;
        #[cfg(not(feature = "mmap"))]
        let source = ByteSource::paged(file, DEFAULT_BLOCK_CACHE_BYTES)?;
        Self::from_source(source, mode)
    }

    /// Öffnet immer über `pread`, mit eigenem Byte-Budget für den Block-Cache (`0` = ohne Cache).
    pub fn open_paged(
        path: impl AsRef<std::path::Path>,
        mode: OpenMode,
        cache_budget_bytes: usize,
    ) -> Result<Self> {
        let file = Self::open_file(path.as_ref())?;
        Self::from_source(ByteSource::paged(file, cache_budget_bytes)?, mode)
    }

    fn open_file(path: &std::path::Path) -> Result<std::fs::File> {
        std::fs::File::open(path)
            .map_err(|e| VectorError::Io(format!("Failed to open HNSW file: {e}")))
    }

    /// Prüft Header, Trailer und Abschnittslayout, bevor ein Abschnitt gelesen wird.
    fn from_source(source: ByteSource, mode: OpenMode) -> Result<Self> {
        let file_len = source.len();
        let truncated = || VectorError::Corrupt {
            section: crate::error::Section::Header,
            offset: crate::casting::to_u64(file_len),
            kind: crate::error::CorruptKind::Truncated,
        };
        let header = {
            let prefix = source
                .read(0, file_len.min(HnswHeader::SIZE))?
                .ok_or_else(truncated)?;
            let header_len = HnswHeader::encoded_len(&prefix)?;
            let header_slice = prefix.get(0..header_len).ok_or_else(truncated)?;
            (HnswHeader::try_from_bytes(header_slice)?, header_len)
        };
        let (header, header_len) = header;

        let payload_end = if header.version() >= super::HNSW_VERSION_V3 {
            verify_trailer(&source, mode)?
        } else {
            file_len
        };
        validate_layout(&header, header_len, payload_end)?;

        let index_obj = Self {
            source: std::sync::Arc::new(source),
            header,
        };

        if index_obj.header.node_count() > 0
            && matches!(
                index_obj.header.version(),
                super::HNSW_VERSION_V2 | super::HNSW_VERSION_V3
            )
        {
            // V2/V3 kennen die ChunkSlot-Breite nicht im Header: der erste Vektor muss direkt hinter
            // dem Knotenbereich beginnen, sonst wurde die Datei mit anderer Breite geschrieben.
            let rec0 = index_obj.get_node_record(0)?;
            let expected_vector_offset = nodes_end(&index_obj.header)?;
            if rec0.vector_offset != expected_vector_offset {
                return Err(VectorError::Format(FormatError::DocIdWidth));
            }
        }

        Ok(index_obj)
    }

    /// Volle Integritätsprüfung (BLAKE3 über die Nutzdaten, O(Dateigröße)).
    ///
    /// Für Dateien, die mit [`OpenMode::Fast`] geöffnet wurden. V1/V2 tragen keine Prüfsumme;
    /// für sie ist der Aufruf ein No-op.
    pub fn verify_integrity(&self) -> Result<()> {
        if self.header.version() >= super::HNSW_VERSION_V3 {
            verify_trailer(&self.source, OpenMode::Full)?;
        }
        Ok(())
    }

    pub fn get_node_record(&self, index: usize) -> Result<NodeRecord> {
        let byte_offset = index
            .checked_mul(NodeRecord::SIZE)
            .ok_or_else(|| VectorError::Io("Node index overflow in mmap".into()))?;
        let nodes_offset = crate::casting::u64_to_usize(self.header.nodes_offset())?;
        let offset = nodes_offset
            .checked_add(byte_offset)
            .ok_or_else(|| VectorError::Io("Node record offset overflow in mmap".into()))?;
        let record_end = offset
            .checked_add(NodeRecord::SIZE)
            .ok_or_else(|| VectorError::Io("Node record end overflow in mmap".into()))?;
        let slice = self.read_range(offset, record_end - offset, "Node record out of bounds")?;
        NodeRecord::from_bytes(&slice)
    }

    pub(crate) fn get_vector(&self, record: &NodeRecord) -> Result<Bytes<'_>> {
        let dim = self.header.dimension() as usize;
        let size = if self.header.is_quantized() {
            dim
        } else {
            dim.checked_mul(4)
                .ok_or_else(|| VectorError::Io("Vector size overflow in mmap".into()))?
        };
        let offset = crate::casting::u64_to_usize(record.vector_offset)?;
        self.read_range(offset, size, "Vector data out of bounds")
    }

    pub fn get_connections(&self, record: &NodeRecord, layer: usize) -> Result<Vec<u32>> {
        let offset = crate::casting::u64_to_usize(record.connections_offset)?;
        let num_layers_byte = self
            .read_range(offset, 1, "Connections offset out of bounds")?
            .first()
            .copied()
            .ok_or_else(|| VectorError::Io("Connections offset out of bounds".into()))?;

        let num_layers = num_layers_byte as usize;
        if layer >= num_layers {
            return Ok(Vec::new());
        }

        let mut current_pos = offset
            .checked_add(1)
            .ok_or_else(|| VectorError::Io("Connection offset overflow".into()))?;
        for _ in 0..layer {
            let len_bytes = self.read_range(current_pos, 4, "Connection length out of bounds")?;
            let len = u32::from_le_bytes(
                (*len_bytes)
                    .try_into()
                    .map_err(|_| VectorError::Io("Corrupt connection length".into()))?,
            ) as usize;

            let connections_byte_size = len.checked_mul(4).ok_or_else(|| {
                VectorError::Io("Connection count overflow in node record".into())
            })?;
            let new_pos = current_pos
                .checked_add(4)
                .and_then(|p| p.checked_add(connections_byte_size))
                .ok_or_else(|| {
                    VectorError::Io("Cumulative offset overflow in node connections".into())
                })?;
            current_pos = new_pos;
        }

        let check_pos = current_pos
            .checked_add(4)
            .ok_or_else(|| VectorError::Io("Connection length position overflow".into()))?;
        let len_bytes = self.read_range(current_pos, 4, "Connection length out of bounds")?;

        let len = u32::from_le_bytes(
            (*len_bytes)
                .try_into()
                .map_err(|_| VectorError::Io("Corrupt connection length".into()))?,
        ) as usize;

        let connections_byte_size = len
            .checked_mul(4)
            .ok_or_else(|| VectorError::Io("Connection count overflow in node record".into()))?;
        let start = check_pos;
        let end = start
            .checked_add(connections_byte_size)
            .ok_or_else(|| VectorError::Io("Connection end offset overflow".into()))?;

        let raw = self.read_range(start, end - start, "Connection data out of bounds")?;

        let mut connections = Vec::with_capacity(len);
        for i in 0..len {
            let elem_offset = i
                .checked_mul(4)
                .ok_or_else(|| VectorError::Io("Connection index overflow".into()))?;
            let elem_end = elem_offset
                .checked_add(4)
                .ok_or_else(|| VectorError::Io("Connection elem end overflow".into()))?;
            let elem_slice = raw
                .get(elem_offset..elem_end)
                .ok_or_else(|| VectorError::Io("Connection slice out of bounds".into()))?;
            let val = u32::from_le_bytes(
                elem_slice
                    .try_into()
                    .map_err(|_| VectorError::Io("Corrupt connection value".into()))?,
            );
            // Nachbar-IDs gegen node_count validieren (INV-VEC-NOPANIC-1): ein beschädigter Nachbar
            // wird übersprungen statt später als Index außerhalb der Grenzen verwendet zu werden.
            if u64::from(val) < self.header.node_count() {
                connections.push(val);
            } else {
                tracing::warn!(neighbor = val, "corrupt_neighbor_skipped: id >= node_count");
            }
        }

        Ok(connections)
    }
}
