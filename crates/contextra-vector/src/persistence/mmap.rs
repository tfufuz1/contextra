// FILE-CONTEXT
// ZWECK: mmap-basiertes Lesen für HNSW Vektor-Indizes.
// INVARIANTEN: Zero-Panic bei Deserialisierung; mmap-Reads überleben POSIX file replace.
// NICHT-OFFENSICHTLICH: MmapIndex hält read-only FD; Schreibvorgänge laufen atomar über .tmp und Rename.
// HOTSPOTS: persistence/mmap.rs (MmapIndex::open)

use super::{HnswHeader, NodeRecord};
use crate::error::Result;
use crate::error::VectorError;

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

    pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let file = std::fs::File::open(&path_buf)
            .map_err(|e| VectorError::Io(format!("Failed to open HNSW file: {}", e)))?;

        let mmap =
            map_file(&file).map_err(|e| VectorError::Io(format!("Failed to mmap HNSW: {}", e)))?;

        let header_slice = mmap
            .get(0..HnswHeader::SIZE)
            .or_else(|| mmap.get(0..76))
            .or_else(|| mmap.get(0..64))
            .ok_or_else(|| VectorError::Io("HNSW file too small for header".into()))?;
        let provisional_header = HnswHeader::try_from_bytes(header_slice)?;
        if provisional_header.version() == super::HNSW_VERSION_V3 {
            super::verify_v3_trailer(&mmap).map_err(|_| VectorError::Corrupt {
                section: crate::error::Section::Trailer,
                offset: mmap.len().saturating_sub(super::HNSW_V3_TRAILER_SIZE) as u64,
                kind: crate::error::CorruptKind::Checksum,
            })?;
        }

        let header = HnswHeader::try_from_bytes(header_slice)?;

        let index_obj = Self {
            mmap: std::sync::Arc::new(mmap),
            header,
            path: Some(path_buf),
        };

        if index_obj.header.node_count() > 0 {
            let node_count = crate::casting::u64_to_usize(index_obj.header.node_count())?;
            let expected_nodes_bytes = node_count
                .checked_mul(NodeRecord::SIZE)
                .ok_or_else(|| VectorError::Io("Node records total size overflow".into()))?;
            let connections_offset =
                crate::casting::u64_to_usize(index_obj.header.connections_offset())?;
            let nodes_offset = crate::casting::u64_to_usize(index_obj.header.nodes_offset())?;
            let actual_nodes_bytes =
                connections_offset
                    .checked_sub(nodes_offset)
                    .ok_or_else(|| {
                        VectorError::Io(
                            "Invalid nodes_offset / connections_offset relative position".into(),
                        )
                    })?;
            if actual_nodes_bytes < expected_nodes_bytes {
                return Err(VectorError::Io(format!(
                    "NodeRecord size mismatch / DocId bit-width mismatch: expected at least {} bytes for {} nodes ({} bytes per record), found {} bytes between nodes_offset and connections_offset",
                    expected_nodes_bytes,
                    index_obj.header.node_count(),
                    NodeRecord::SIZE,
                    actual_nodes_bytes
                )));
            }

            if index_obj.header.version() == 2 {
                let rec0 = index_obj.get_node_record(0)?;
                let expected_vector_offset = index_obj
                    .header
                    .nodes_offset()
                    .checked_add(
                        index_obj
                            .header
                            .node_count()
                            .checked_mul(NodeRecord::SIZE as u64)
                            .ok_or_else(|| {
                                VectorError::Io("Node records total size overflow".into())
                            })?,
                    )
                    .ok_or_else(|| VectorError::Io("Vector offset overflow".into()))?;
                if rec0.vector_offset != expected_vector_offset {
                    return Err(VectorError::Io(format!(
                        "NodeRecord layout mismatch or DocId bit-width mismatch: record 0 vector_offset is {}, expected {}",
                        rec0.vector_offset, expected_vector_offset
                    )));
                }
            }
        }

        Ok(index_obj)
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
