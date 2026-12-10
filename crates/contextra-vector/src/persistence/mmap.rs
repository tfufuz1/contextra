// FILE-CONTEXT
// ZWECK: mmap-basiertes Lesen für HNSW Vektor-Indizes.
// INVARIANTEN: Zero-Panic bei Deserialisierung; mmap-Reads überleben POSIX file replace.
// NICHT-OFFENSICHTLICH: MmapIndex hält read-only FD; Schreibvorgänge laufen atomar über .tmp und Rename.
// HOTSPOTS: persistence/mmap.rs (MmapIndex::open)

use super::{HnswHeader, NodeRecord};
use crate::error::Result;
use crate::error::{FormatError, VectorError};

/// Abbildung einer Indexdatei. Mit Feature `mmap`: schreibgeschützte Speicherabbildung
/// (über `contextra-sys`, das den `unsafe`-Aufruf kapselt). Ohne Feature: vollständig in den Heap
/// gelesen (`ReadToHeap`), ohne SIGBUS-Risiko bei Trunkierung durch Dritte.
#[cfg(feature = "mmap")]
pub(crate) type MappedBytes = memmap2::Mmap;
/// Heap-Variante der Dateiabbildung (ohne Feature `mmap`).
#[cfg(not(feature = "mmap"))]
pub(crate) type MappedBytes = Vec<u8>;

/// Bildet eine Datei lesend ab (Feature `mmap`) bzw. liest sie vollständig (ohne `mmap`).
pub(crate) fn map_file(file: &std::fs::File) -> std::io::Result<MappedBytes> {
    #[cfg(feature = "mmap")]
    {
        contextra_sys::mmap_readonly(file)
    }
    #[cfg(not(feature = "mmap"))]
    {
        use std::io::Read;
        let mut buf = Vec::new();
        let mut reader: &std::fs::File = file;
        reader.read_to_end(&mut buf)?;
        Ok(buf)
    }
}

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
/// A reader for memory-mapped HNSW indices.
///
/// Felder sind privat (Kapselung, WP-4). Vertrag: Eine Datei ist nach dem Commit immutable;
/// Writer ersetzen sie ausschließlich per `rename` (siehe `persistence::durable`). Ein In-Place-
/// Truncate durch Dritte während des Mappings führt zu SIGBUS und liegt außerhalb dieses Vertrags.
pub struct MmapIndex {
    mmap: std::sync::Arc<MappedBytes>,
    header: HnswHeader,
    path: Option<std::path::PathBuf>,
}

impl MmapIndex {
    /// Geparster Header.
    #[must_use]
    pub fn header(&self) -> &HnswHeader {
        &self.header
    }

    /// Quellpfad der gemappten Datei.
    #[must_use]
    pub fn path(&self) -> Option<&std::path::Path> {
        self.path.as_deref()
    }

    /// Rohbytes der gemappten Datei (read-only).
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.mmap
    }

    /// Länge der gemappten Datei in Bytes.
    #[must_use]
    pub fn mapped_len(&self) -> usize {
        self.mmap.len()
    }

    /// Öffnet eine Indexdatei im Modus [`OpenMode::Full`] (volle Prüfsumme, bisheriges Verhalten).
    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self> {
        Self::open_with(path, OpenMode::Full)
    }

    /// Öffnet eine Indexdatei im gewählten Prüfmodus.
    ///
    /// Die Headerlänge folgt aus dem Versionsfeld ([`HnswHeader::encoded_len`]), nie aus der
    /// Dateigröße. Anschließend wird das Abschnittslayout gegen das Nutzdatenende geprüft
    /// (typisierte [`FormatError`](crate::error::FormatError)-Varianten), bevor ein Slice entsteht.
    pub fn open_with(path: impl AsRef<std::path::Path>, mode: OpenMode) -> Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let file = std::fs::File::open(&path_buf)
            .map_err(|e| VectorError::Io(format!("Failed to open HNSW file: {}", e)))?;

        let mmap =
            map_file(&file).map_err(|e| VectorError::Io(format!("Failed to mmap HNSW: {}", e)))?;

        let header_len = HnswHeader::encoded_len(&mmap)?;
        let header_slice = mmap.get(0..header_len).ok_or(VectorError::Corrupt {
            section: crate::error::Section::Header,
            offset: crate::casting::to_u64(mmap.len()),
            kind: crate::error::CorruptKind::Truncated,
        })?;
        let header = HnswHeader::try_from_bytes(header_slice)?;

        let payload_end = if header.version() >= super::HNSW_VERSION_V3 {
            match mode {
                OpenMode::Fast => super::verify_v3_trailer_frame(&mmap),
                OpenMode::Full => super::verify_v3_trailer(&mmap)
                    .map(|()| mmap.len().saturating_sub(super::HNSW_V3_TRAILER_SIZE)),
            }
            .map_err(|_| trailer_checksum_error(mmap.len()))?
        } else {
            mmap.len()
        };
        validate_layout(&header, header_len, payload_end)?;

        let index_obj = Self {
            mmap: std::sync::Arc::new(mmap),
            header,
            path: Some(path_buf),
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
            super::verify_v3_trailer(&self.mmap)
                .map_err(|_| trailer_checksum_error(self.mmap.len()))?;
        }
        Ok(())
    }

    /// Opens an HNSW file.
    ///
    /// Achtung: trotz des Namens **synchron** (blockiert den Executor). Ein echtes Async-Open
    /// gehört in einen Adapter, der Tokio kennt (WP-4).
    #[deprecated(
        since = "0.1.0",
        note = "synchron; use MmapIndex::open in spawn_blocking"
    )]
    pub async fn open_async(path: impl AsRef<std::path::Path> + Send) -> Result<Self> {
        Self::open(path)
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
        let slice = self
            .mmap
            .get(offset..record_end)
            .ok_or_else(|| VectorError::Io("Node record out of bounds".into()))?;
        NodeRecord::from_bytes(slice)
    }

    pub fn get_vector(&self, record: &NodeRecord) -> Result<&[u8]> {
        let dim = self.header.dimension() as usize;
        let size = if self.header.is_quantized() {
            dim
        } else {
            dim.checked_mul(4)
                .ok_or_else(|| VectorError::Io("Vector size overflow in mmap".into()))?
        };
        let offset = crate::casting::u64_to_usize(record.vector_offset)?;
        let vector_end = offset
            .checked_add(size)
            .ok_or_else(|| VectorError::Io("Vector offset overflow in mmap".into()))?;
        let slice = self
            .mmap
            .get(offset..vector_end)
            .ok_or_else(|| VectorError::Io("Vector data out of bounds".into()))?;
        Ok(slice)
    }

    /// Nachbarliste von Knoten `idx` auf `layer`; ein Lesefehler wird gemeldet und als leer behandelt.
    ///
    /// Für Traversierung und Reparatur, die einen beschädigten Knoten überspringen sollen.
    /// Der Fehler wird sichtbar geloggt statt verschluckt (`D-93`).
    pub fn connections_lossy(&self, idx: usize, layer: usize) -> Vec<u32> {
        match self
            .get_node_record(idx)
            .and_then(|rec| self.get_connections(&rec, layer))
        {
            Ok(conns) => conns,
            Err(e) => {
                tracing::warn!(node = idx, layer, error = %e, "HNSW-Mmap: Nachbarliste unlesbar, Knoten wird übersprungen");
                Vec::new()
            }
        }
    }

    pub fn get_connections(&self, record: &NodeRecord, layer: usize) -> Result<Vec<u32>> {
        let offset = crate::casting::u64_to_usize(record.connections_offset)?;
        let num_layers_byte = *self
            .mmap
            .get(offset)
            .ok_or_else(|| VectorError::Io("Connections offset out of bounds".into()))?;

        let num_layers = num_layers_byte as usize;
        if layer >= num_layers {
            return Ok(Vec::new());
        }

        let mut current_pos = offset
            .checked_add(1)
            .ok_or_else(|| VectorError::Io("Connection offset overflow".into()))?;
        for _ in 0..layer {
            let check_pos = current_pos
                .checked_add(4)
                .ok_or_else(|| VectorError::Io("Connection length position overflow".into()))?;
            let len_bytes = self
                .mmap
                .get(current_pos..check_pos)
                .ok_or_else(|| VectorError::Io("Connection length out of bounds".into()))?;
            let len = u32::from_le_bytes(
                len_bytes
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
        let len_bytes = self
            .mmap
            .get(current_pos..check_pos)
            .ok_or_else(|| VectorError::Io("Connection length out of bounds".into()))?;

        let len = u32::from_le_bytes(
            len_bytes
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

        let raw = self
            .mmap
            .get(start..end)
            .ok_or_else(|| VectorError::Io("Connection data out of bounds".into()))?;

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
