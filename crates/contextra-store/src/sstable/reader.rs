//! # SSTable-Reader (Ring 1)
//!
//! Ermoeglicht wahlfreien und sequentiellen Lesezugriff auf unveraenderliche SSTables
//! mit Block-Caching und Bloom-Filter-Abfragen.

use super::block_cache::{BlockCache, SSTABLE_MAGIC_LEGACY, SSTABLE_MAGIC_MFSX};
use super::block_codec::BlockCodec;
use super::block_search::{
    binary_search_entry_in_block, binary_search_first_index_in_block, get_entry_at_index,
};
use super::bloom::{BloomFilter, BloomHash};
use super::builder::{
    trailer_tag, SstableMetadata, SSTABLE_FORMAT_CURRENT, TRAILER_LEN_V4, TRAILER_LEN_V5,
    TRAILER_LEN_V7, TRAILER_TAG_LEN,
};
use super::cursor::{decode_entry, SstableCursor};
use super::io::pread_exact;
use super::stream::SstableStream;
use crate::wal::KeyManager;
use bytes::Bytes;
use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
use contextra_types::{ContextraError, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Helper function to parse block trailer across format versions v0..v4.
/// Returns `(num_offsets, offsets_start, bloom_bytes)`.
pub fn parse_block_trailer(
    block_data: &[u8],
    format_version: u16,
) -> Result<(usize, usize, &[u8])> {
    let n = block_data.len();
    if format_version >= 4 {
        if n < 8 {
            return Err(ContextraError::Storage("block too small".into()));
        }
        let num_offsets = usize::try_from(u32::from_le_bytes(
            block_data
                .get(n.saturating_sub(4)..n)
                .ok_or_else(|| {
                    ContextraError::Storage("malformed block: missing num_offsets".into())
                })?
                .try_into()
                .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
        ))
        .map_err(|_| ContextraError::Storage("num_offsets exceeds platform usize".into()))?;

        let bloom_len = usize::try_from(u32::from_le_bytes(
            block_data
                .get(n.saturating_sub(8)..n.saturating_sub(4))
                .ok_or_else(|| {
                    ContextraError::Storage("malformed block: missing bloom_len".into())
                })?
                .try_into()
                .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
        ))
        .map_err(|_| ContextraError::Storage("bloom_len exceeds platform usize".into()))?;

        let offsets_len = num_offsets
            .checked_mul(4)
            .ok_or_else(|| ContextraError::Storage("overflow calculating offsets length".into()))?;

        let total_trailer_len = 8usize
            .checked_add(offsets_len)
            .and_then(|l| l.checked_add(bloom_len))
            .ok_or_else(|| ContextraError::Storage("overflow calculating trailer length".into()))?;

        if n < total_trailer_len {
            return Err(ContextraError::Storage(
                "malformed block: trailer length out of bounds".into(),
            ));
        }

        let offsets_start = n.saturating_sub(8).saturating_sub(offsets_len);
        let bloom_start = offsets_start.saturating_sub(bloom_len);
        let bloom_bytes = block_data.get(bloom_start..offsets_start).ok_or_else(|| {
            ContextraError::Storage("malformed block: missing bloom bytes".into())
        })?;

        Ok((num_offsets, offsets_start, bloom_bytes))
    } else if format_version == 3 {
        if n < 36 {
            return Err(ContextraError::Storage("block too small".into()));
        }
        let num_offsets = usize::try_from(u32::from_le_bytes(
            block_data
                .get(n.saturating_sub(4)..n)
                .ok_or_else(|| {
                    ContextraError::Storage("malformed block: missing num_offsets".into())
                })?
                .try_into()
                .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
        ))
        .map_err(|_| ContextraError::Storage("num_offsets exceeds platform usize".into()))?;

        let offsets_len = num_offsets
            .checked_mul(4)
            .ok_or_else(|| ContextraError::Storage("overflow calculating offsets length".into()))?;

        if n < offsets_len.saturating_add(36) {
            return Err(ContextraError::Storage(
                "malformed block: num_offsets too large".into(),
            ));
        }
        let offsets_start = n.saturating_sub(4).saturating_sub(offsets_len);
        let bloom_start = offsets_start.saturating_sub(32);
        let bloom_bytes = block_data.get(bloom_start..offsets_start).ok_or_else(|| {
            ContextraError::Storage("malformed block: missing bloom bytes".into())
        })?;

        Ok((num_offsets, offsets_start, bloom_bytes))
    } else {
        if n < 10 {
            return Err(ContextraError::Storage("block too small".into()));
        }
        let num_offsets = usize::from(u16::from_le_bytes(
            block_data
                .get(n.saturating_sub(2)..n)
                .ok_or_else(|| {
                    ContextraError::Storage("malformed block: missing num_offsets".into())
                })?
                .try_into()
                .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
        ));

        let offsets_len = num_offsets
            .checked_mul(2)
            .ok_or_else(|| ContextraError::Storage("overflow calculating offsets length".into()))?;

        if n < offsets_len.saturating_add(10) {
            return Err(ContextraError::Storage(
                "malformed block: num_offsets too large".into(),
            ));
        }
        let offsets_start = n.saturating_sub(2).saturating_sub(offsets_len);
        let bloom_start = offsets_start.saturating_sub(8);
        let bloom_bytes = block_data.get(bloom_start..offsets_start).ok_or_else(|| {
            ContextraError::Storage("malformed block: missing bloom bytes".into())
        })?;

        Ok((num_offsets, offsets_start, bloom_bytes))
    }
}

/// Evaluates per-block Bloom filter across format versions v0..v4.
pub(super) fn may_contain_key_in_block_bloom(
    bloom_bytes: &[u8],
    key: &[u8],
    format_version: u16,
    hash: BloomHash,
) -> bool {
    if format_version >= 4 {
        let m = bloom_bytes.len().saturating_mul(8);
        if m == 0 {
            return true;
        }
        let (h1, h2) = hash.pair(key);
        for i in 0..7u64 {
            let bit_idx = crate::util::hash_index(h1.wrapping_add(i.wrapping_mul(h2)), m);
            let byte_idx = bit_idx / 8;
            let bit_mask = 1u8 << (bit_idx % 8);
            if let Some(&byte) = bloom_bytes.get(byte_idx) {
                if (byte & bit_mask) == 0 {
                    return false;
                }
            } else {
                return false;
            }
        }
        true
    } else if format_version == 3 {
        if bloom_bytes.len() < 32 {
            return false;
        }
        let mut bloom_words = [0u64; 4];
        for (w, word) in bloom_words.iter_mut().enumerate().take(4) {
            if let Some(chunk) = bloom_bytes.get(w * 8..(w + 1) * 8) {
                if let Ok(arr) = chunk.try_into() {
                    *word = u64::from_le_bytes(arr);
                } else {
                    return false;
                }
            } else {
                return false;
            }
        }

        let hash = blake3::hash(key);
        let hash_bytes = hash.as_bytes();
        for i in 0..8 {
            let chunk = u16::from_le_bytes([
                *hash_bytes.get(i * 2).unwrap_or(&0),
                *hash_bytes.get(i * 2 + 1).unwrap_or(&0),
            ]);
            let bit_idx = usize::from(chunk) % 256;
            let word = bloom_words.get(bit_idx / 64).copied().unwrap_or(0);
            if (word & (1u64 << (bit_idx % 64))) == 0 {
                return false;
            }
        }
        true
    } else if format_version == 2 {
        if bloom_bytes.len() < 8 {
            return false;
        }
        let Ok(bloom) = crate::util::le_u64_at(bloom_bytes, 0, "v2 bloom") else {
            return false;
        };

        let hash = blake3::hash(key);
        let hash_bytes = hash.as_bytes();
        for i in 0..4 {
            let chunk = u16::from_le_bytes([
                *hash_bytes.get(i * 2).unwrap_or(&0),
                *hash_bytes.get(i * 2 + 1).unwrap_or(&0),
            ]);
            let bit = chunk % 64;
            if (bloom & (1 << bit)) == 0 {
                return false;
            }
        }
        true
    } else {
        // Format v0/v1 per-block bloom filters used a legacy hash incompatible with
        // blake3::hash; skip filtering and rely on binary search inside the block.
        true
    }
}

/// Byte-Quelle einer versiegelten SSTable (`INV-SEAL-1`: nach dem `rename` nie in-place
/// verändert oder gekürzt, Entfernen nur per `unlink`).
pub(super) enum BlockSource {
    /// Echtes Dateisystem (`D-196`, `B-546`): 4-KiB-ausgerichtetes `O_DIRECT`-Lesen ohne
    /// Double Buffering im Page Cache.
    Direct {
        file: Arc<crate::io_seam::DirectReadFile>,
        len: u64,
    },
    /// Test-/Fault-VFS (und Fallback bei `tmpfs` ohne `O_DIRECT`): synchrones `read_at`.
    File(Arc<dyn VfsFile>),
}

impl BlockSource {
    fn open(vfs: &dyn Vfs, path: &Path) -> Result<(Self, u64)> {
        let file_size = vfs.len(path)?;
        // D-196 / B-546: `O_DIRECT` ist Standard auf echten Dateisystemen, damit der
        // BlockCache der einzige Puffer bleibt.
        if !cfg!(miri) && !cfg!(windows) && file_size > 0 {
            if let Some(raw) = vfs.open_sealed_source(path)? {
                // Gepufferten FD vor dem `O_DIRECT`-Open verdrängen und schließen.
                crate::io_seam::DirectReadFile::evict_and_drop(raw, file_size);
                match crate::io_seam::DirectReadFile::open_readonly(path) {
                    Ok(direct) => {
                        return Ok((
                            Self::Direct {
                                file: Arc::new(direct),
                                len: file_size,
                            },
                            file_size,
                        ));
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::Unsupported => {
                        // z. B. `tmpfs` in Tests: lautlos auf gepuffertes `pread` zurückfallen.
                    }
                    Err(e) => {
                        tracing::warn!(
                            path = %path.display(),
                            "O_DIRECT open failed, falling back to buffered pread: {e}"
                        );
                    }
                }
            }
        }
        let file = vfs.open(path, &VfsOpenOptions::read_only())?;
        Ok((Self::File(Arc::from(file)), file_size))
    }

    /// Liest exakt `len` Bytes ab `offset` (direkt: 4-KiB-aligned).
    fn read(&self, offset: u64, len: usize) -> std::io::Result<Bytes> {
        match self {
            Self::Direct {
                file,
                len: file_size,
            } => {
                let end = offset.checked_add(len as u64).ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "read beyond end of SSTable",
                    )
                })?;
                if end > *file_size {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "read beyond end of SSTable",
                    ));
                }
                if len == 0 {
                    return Ok(Bytes::new());
                }
                let align = contextra_sys::IO_ALIGN as u64;
                let aligned_off = (offset / align) * align;
                let lead = usize::try_from(offset - aligned_off).map_err(|_| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "alignment offset overflow",
                    )
                })?;
                let need = lead.checked_add(len).ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "direct read length overflow",
                    )
                })?;
                let aligned_len =
                    contextra_sys::direct_io::round_up_align(need).ok_or_else(|| {
                        std::io::Error::new(
                            std::io::ErrorKind::InvalidInput,
                            "direct read aligned length overflow",
                        )
                    })?;
                let mut aligned_buf = contextra_sys::AlignedBuffer::new_zeroed(aligned_len)?;
                pread_aligned_exact(
                    aligned_off,
                    need,
                    contextra_sys::IO_ALIGN,
                    aligned_buf.as_mut_slice(),
                    |off, dst| {
                        // Safe slicing into aligned chunk: `off` and `dst.len()` stay aligned
                        // because `pread_aligned_exact` only advances by multiples of `IO_ALIGN`.
                        let len = dst.len();
                        let mut tmp = contextra_sys::AlignedBuffer::new_zeroed(len)?;
                        let n = file.pread_aligned(off, &mut tmp)?;
                        let src = tmp.as_slice().get(..n).ok_or_else(|| {
                            std::io::Error::new(
                                std::io::ErrorKind::InvalidData,
                                "direct read returned more bytes than buffer length",
                            )
                        })?;
                        let out = dst.get_mut(..n).ok_or_else(|| {
                            std::io::Error::new(
                                std::io::ErrorKind::InvalidData,
                                "direct read target slice out of bounds",
                            )
                        })?;
                        out.copy_from_slice(src);
                        Ok(n)
                    },
                )?;
                let slice = aligned_buf.as_slice().get(lead..need).ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "direct read slice out of bounds",
                    )
                })?;
                Ok(Bytes::copy_from_slice(slice))
            }
            Self::File(file) => {
                let mut buf = vec![0u8; len];
                pread_exact(file.as_ref(), &mut buf, offset)?;
                Ok(Bytes::from(buf))
            }
        }
    }
}

/// A reader for existing SSTables.
// ANCHOR[contextra-store:SST-RDR-001]
/// Liest SSTable-Dateien mit Block-Cache und Bloom-Filter-Unterstuetzung.
pub struct SstableReader {
    pub(super) source: BlockSource,
    pub(super) index: Vec<(Bytes, u64)>,
    pub(super) metadata: SstableMetadata,
    /// Byte offset where the index data begins (= end of last block).
    pub(super) index_offset: u64,
    /// File path of this SSTable (for compaction cleanup).
    pub(super) file_path: PathBuf,
    /// Unique ID for this SSTable (for cache keys).
    pub(super) file_id: u64,
    /// Shared block cache.
    pub(super) block_cache: Arc<BlockCache>,
    pub(super) key_manager: Option<Arc<KeyManager>>,
    /// Optional whole-SSTable bloom filter for cross-block pre-checks.
    pub(super) bloom_filter: Option<BloomFilter>,
    /// Hash-Funktion der Bloom-Bits (V5: Footer-Byte, davor implizit BLAKE3).
    pub(super) bloom_hash: BloomHash,
    /// Whether blocks have CRC32 checksums.
    pub(super) has_crc: bool,
    /// Format version of the SSTable file (0 bis 6).
    pub format_version: u16,
    /// Verwerf-Horizont (ST-00b, `D-103`): Beim Erzeugen dieser Tabelle in diesem Prozess
    /// können Versionen mit `seq < history_floor` verworfen worden sein. Nur im Speicher;
    /// beim Öffnen 0, denn jeder Leser eines neuen Prozesses liegt über allen Altdaten.
    history_floor: AtomicU64,
    /// Entstehung des ältesten Grabsteins bzw. der ältesten Ablösung in ms seit 1970 (`B-593`),
    /// 0 ohne. Dauerhaft steht der Wert im `MANIFEST`, nicht in der Datei.
    oldest_tombstone_ms: AtomicU64,
    /// Zwischenspeicher für [`Self::first_data_key`].
    pub(super) first_data_key: std::sync::OnceLock<Option<Bytes>>,
}

impl SstableReader {
    pub fn first_key(&self) -> &Bytes {
        &self.metadata.first_key
    }

    pub fn last_key(&self) -> &Bytes {
        &self.metadata.last_key
    }

    pub fn min_tx_id(&self) -> u64 {
        self.metadata.min_tx_id
    }

    pub fn max_tx_id(&self) -> u64 {
        self.metadata.max_tx_id
    }

    pub fn file_path(&self) -> &Path {
        &self.file_path
    }

    /// Returns the internal cache file identifier for this SSTable.
    pub fn file_id(&self) -> u64 {
        self.file_id
    }

    /// Opens an existing SSTable file for reading.
    pub async fn open(path: impl AsRef<Path>, block_cache: Arc<BlockCache>) -> Result<Self> {
        Self::open_with_vfs(
            path,
            block_cache,
            None,
            Arc::clone(crate::io_seam::StoreEnv::system().io.vfs()),
        )
        .await
    }

    pub async fn open_with_key_manager(
        path: impl AsRef<Path>,
        block_cache: Arc<BlockCache>,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<Self> {
        Self::open_with_vfs(
            path,
            block_cache,
            key_manager,
            Arc::clone(crate::io_seam::StoreEnv::system().io.vfs()),
        )
        .await
    }

    pub async fn open_with_vfs(
        path: impl AsRef<Path>,
        block_cache: Arc<BlockCache>,
        key_manager: Option<Arc<KeyManager>>,
        vfs: Arc<dyn Vfs>,
    ) -> Result<Self> {
        let path_buf = path.as_ref().to_path_buf();
        let derived_km = if let Some(ref km) = key_manager {
            let file_id = path_buf
                .file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_default();
            Some(Arc::new(km.derive_file_key(file_id.as_bytes())?))
        } else {
            None
        };

        let (source, file_size) = BlockSource::open(vfs.as_ref(), &path_buf)?;

        if file_size < 12 {
            return Err(ContextraError::Storage("SSTable file too small".into()));
        }

        // Footer: 71 Bytes (ab V7), 55 (V5, V6), 54 (V1..V4) oder 52 (V0) am Dateiende.
        let mut trailer_data = {
            let read_len = usize::try_from(TRAILER_LEN_V7.min(file_size))
                .map_err(|_| ContextraError::Storage("File size conversion failed".into()))?;
            source
                .read(file_size.saturating_sub(read_len as u64), read_len)
                .map_err(|e| ContextraError::Storage(format!("Trailer read failed: {}", e).into()))?
                .to_vec()
        };

        // Ab V5 stehen vor Version und Magic weitere Felder. Sie werden geprüft und
        // herausgelöst, der Rest hat dann das 54-Byte-Layout, das V1–V4 teilen.
        let tail = trailer_data.len().saturating_sub(6);
        let tail_version = if crate::util::le_u32_at(&trailer_data, tail + 2, "trailer magic")?
            == SSTABLE_MAGIC_MFSX
        {
            crate::util::le_u16_at(&trailer_data, tail, "trailer version")?
        } else {
            0
        };
        if tail_version > SSTABLE_FORMAT_CURRENT {
            return Err(ContextraError::Storage(
                format!("Unsupported SSTable format version: {tail_version}").into(),
            ));
        }
        let mut bloom_hash = BloomHash::Blake3Legacy;
        if tail_version >= 5 {
            // `bloom_hash_id` und ab V7 der Prüfwert liegen unmittelbar vor der Version.
            let id_at = tail
                .checked_sub(if tail_version >= 7 {
                    1 + TRAILER_TAG_LEN
                } else {
                    1
                })
                .filter(|at| *at >= 48)
                .ok_or_else(|| ContextraError::Storage("Invalid trailer".into()))?;
            let fields = trailer_data
                .get(id_at - 48..=id_at)
                .ok_or_else(|| ContextraError::Storage("Invalid trailer".into()))?;
            if tail_version >= 7 {
                let stored: [u8; TRAILER_TAG_LEN] =
                    crate::util::array_at(&trailer_data, id_at + 1, "trailer tag")?;
                if trailer_tag(derived_km.as_deref(), fields, tail_version)? != stored {
                    return Err(match derived_km {
                        Some(_) => ContextraError::Crypto(
                            format!("SSTable-Footer nicht authentisch: {}", path_buf.display())
                                .into(),
                        ),
                        None => ContextraError::checksum_mismatch(
                            path_buf.to_string_lossy(),
                            file_size.saturating_sub(TRAILER_LEN_V7),
                        ),
                    });
                }
            }
            bloom_hash = BloomHash::from_id(fields.last().copied().unwrap_or(u8::MAX))?;
            trailer_data.drain(id_at..tail);
        }
        let surplus = trailer_data.len().saturating_sub(54);
        trailer_data.drain(..surplus);

        let trailer_len = trailer_data.len();
        if trailer_len < 12 {
            return Err(ContextraError::Storage("Invalid trailer".into()));
        }

        let mut format_version = 0u16;
        let mut is_mfsx = false;

        if trailer_len >= 54 {
            if let Some(slice) = trailer_data.get(50..54) {
                let magic_v1 = u32::from_le_bytes(
                    slice
                        .try_into()
                        .map_err(|_| ContextraError::Storage("Invalid trailer".into()))?,
                );
                if magic_v1 == SSTABLE_MAGIC_MFSX {
                    if let Some(ver_slice) = trailer_data.get(48..50) {
                        format_version = u16::from_le_bytes(
                            ver_slice
                                .try_into()
                                .map_err(|_| ContextraError::Storage("Invalid trailer".into()))?,
                        );
                        is_mfsx = true;
                    }
                }
            }
        }

        if !is_mfsx && trailer_len >= 52 {
            if let Some(slice) = trailer_data.get(48..52) {
                let magic_v0 = u32::from_le_bytes(
                    slice
                        .try_into()
                        .map_err(|_| ContextraError::Storage("Invalid trailer".into()))?,
                );
                if magic_v0 == SSTABLE_MAGIC_MFSX {
                    is_mfsx = true;
                    format_version = 0;
                }
            }
        }

        let mut has_bloom = false;
        let has_crc = is_mfsx;
        let mut bloom_offset = 0;
        let mut min_tx_id = 0;
        let mut max_tx_id = 0;
        let mut min_seq = 0;
        let mut max_seq = 0;

        let index_offset = if is_mfsx {
            let base = if format_version >= 1 { 0 } else { 2 };
            min_tx_id = u64::from_le_bytes(
                trailer_data
                    .get(base..base + 8)
                    .ok_or_else(|| ContextraError::ParseError("Invalid min_tx_id".into()))?
                    .try_into()
                    .map_err(|_| ContextraError::ParseError("Invalid min_tx_id".into()))?,
            );
            max_tx_id = u64::from_le_bytes(
                trailer_data
                    .get(base + 8..base + 16)
                    .ok_or_else(|| ContextraError::ParseError("Invalid max_tx_id".into()))?
                    .try_into()
                    .map_err(|_| ContextraError::ParseError("Invalid max_tx_id".into()))?,
            );
            min_seq = u64::from_le_bytes(
                trailer_data
                    .get(base + 16..base + 24)
                    .ok_or_else(|| ContextraError::ParseError("Invalid min_seq".into()))?
                    .try_into()
                    .map_err(|_| ContextraError::ParseError("Invalid min_seq".into()))?,
            );
            max_seq = u64::from_le_bytes(
                trailer_data
                    .get(base + 24..base + 32)
                    .ok_or_else(|| ContextraError::ParseError("Invalid max_seq".into()))?
                    .try_into()
                    .map_err(|_| ContextraError::ParseError("Invalid max_seq".into()))?,
            );
            bloom_offset = u64::from_le_bytes(
                trailer_data
                    .get(base + 32..base + 40)
                    .ok_or_else(|| ContextraError::ParseError("Invalid bloom_offset".into()))?
                    .try_into()
                    .map_err(|_| ContextraError::ParseError("Invalid bloom_offset".into()))?,
            );
            if bloom_offset > 0 {
                has_bloom = true;
            }
            u64::from_le_bytes(
                trailer_data
                    .get(base + 40..base + 48)
                    .ok_or_else(|| ContextraError::ParseError("Invalid index_offset".into()))?
                    .try_into()
                    .map_err(|_| ContextraError::ParseError("Invalid index_offset".into()))?,
            )
        } else if trailer_len >= 54 {
            let magic_legacy = u32::from_le_bytes(
                crate::util::array_at::<4>(&trailer_data, 50, "legacy magic").map_err(|_| {
                    ContextraError::checksum_mismatch(path_buf.to_string_lossy(), 0)
                })?,
            );
            if magic_legacy == SSTABLE_MAGIC_LEGACY {
                crate::util::le_u64_at(&trailer_data, 42, "legacy index offset")?
            } else {
                return Err(ContextraError::Storage(
                    "Invalid SSTable magic number".into(),
                ));
            }
        } else {
            return Err(ContextraError::Storage(
                "Invalid SSTable trailer length".into(),
            ));
        };

        // Länge des Footers in der Datei (Ende des Bloom- bzw. Index-Abschnitts).
        let trailer_disk_len = if !is_mfsx {
            12
        } else if format_version >= 7 {
            TRAILER_LEN_V7
        } else if format_version >= 5 {
            TRAILER_LEN_V5
        } else if format_version >= 1 {
            TRAILER_LEN_V4
        } else {
            52
        };
        let trailer_offset = file_size.saturating_sub(trailer_disk_len);

        if index_offset > trailer_offset
            || (has_bloom && (bloom_offset < index_offset || bloom_offset > trailer_offset))
        {
            return Err(ContextraError::Storage(
                "corrupted SSTable: invalid section offsets".into(),
            ));
        }

        let bloom_filter = if has_bloom {
            let bloom_end = if is_mfsx {
                trailer_offset
            } else {
                file_size.saturating_sub(20)
            };

            let bloom_read_len =
                usize::try_from(bloom_end.saturating_sub(bloom_offset)).map_err(|_| {
                    ContextraError::Storage("Bloom filter read length conversion failed".into())
                })?;

            let bloom_data_raw = source
                .read(bloom_offset, bloom_read_len)
                .map_err(|e| ContextraError::Storage(format!("Bloom read failed: {}", e).into()))?;

            let bloom_data = if has_crc {
                if bloom_data_raw.len() < 4 {
                    return Err(ContextraError::Storage(
                        "Bloom filter data too short for CRC".into(),
                    ));
                }
                let stored_crc = crate::util::le_u32_at(&bloom_data_raw, 0, "bloom crc")?;
                let payload = bloom_data_raw.get(4..).unwrap_or_default();
                if crc32fast::hash(payload) != stored_crc {
                    return Err(ContextraError::checksum_mismatch(
                        path_buf.to_string_lossy(),
                        bloom_offset,
                    ));
                }
                payload
            } else {
                &bloom_data_raw
            };

            let bloom_plain = crate::sealed_blob::open(
                derived_km.as_deref(),
                crate::sealed_blob::BlobClass::SstBloom,
                bloom_data,
            )?;
            let parsed_bloom = BloomFilter::from_bytes(&bloom_plain)?.with_hash(bloom_hash);
            // SSTable format v1 used a legacy probe-based bloom hash incompatible with
            // BloomFilter::may_contain (double hashing); skip filtering for v1 so
            // legacy fixtures never suffer false negatives while still validating bytes.
            if format_version >= 2 {
                Some(parsed_bloom)
            } else {
                None
            }
        } else {
            None
        };

        // Read index
        let index_bytes_raw = {
            let index_end = if has_bloom {
                bloom_offset
            } else {
                trailer_offset
            };
            let index_read_len =
                usize::try_from(index_end.saturating_sub(index_offset)).map_err(|_| {
                    ContextraError::Storage("Index read length conversion failed".into())
                })?;
            source
                .read(index_offset, index_read_len)
                .map_err(|e| ContextraError::Storage(format!("Index read failed: {}", e).into()))?
        };
        let index_bytes = if has_crc {
            if index_bytes_raw.len() < 4 {
                return Err(ContextraError::Storage(
                    "Index data too short for CRC".into(),
                ));
            }
            let stored_crc = crate::util::le_u32_at(&index_bytes_raw, 0, "index crc")?;
            let payload = index_bytes_raw.slice(4..);
            if crc32fast::hash(&payload) != stored_crc {
                return Err(ContextraError::checksum_mismatch(
                    path_buf.to_string_lossy(),
                    index_offset,
                ));
            }
            payload
        } else {
            index_bytes_raw
        };

        let index_bytes = Bytes::from(crate::sealed_blob::open(
            derived_km.as_deref(),
            crate::sealed_blob::BlobClass::SstIndex,
            &index_bytes,
        )?);
        let mut index = Vec::new();
        let mut pos = 0;
        let index_len = index_bytes.len();

        while pos + 10 <= index_len {
            let key_len = usize::from(crate::util::le_u16_at(&index_bytes, pos, "index key_len")?);
            pos += 2;

            if pos + key_len + 8 > index_len {
                return Err(ContextraError::ParseError(
                    "corrupted index: data too short".into(),
                ));
            }

            // Eigene Kopie: Schlüssel wandern in Metadaten und dürfen die Abbildung
            // nicht über die Lebensdauer des Readers hinaus festhalten.
            let key = Bytes::copy_from_slice(
                index_bytes
                    .get(pos..pos + key_len)
                    .ok_or_else(|| ContextraError::ParseError("corrupted index: key".into()))?,
            );
            pos += key_len;

            let offset = crate::util::le_u64_at(&index_bytes, pos, "index offset")?;
            pos += 8;

            if offset > index_offset {
                return Err(ContextraError::Storage(
                    "corrupted SSTable index: block offset exceeds index offset".into(),
                ));
            }

            if let Some((prev_key, prev_offset)) = index.last() {
                if key < *prev_key {
                    return Err(ContextraError::Storage(
                        "corrupted SSTable index: keys out of order".into(),
                    ));
                }
                if offset < *prev_offset {
                    return Err(ContextraError::Storage(
                        "corrupted SSTable index: block offsets out of order".into(),
                    ));
                }
            }

            index.push((key, offset));
        }

        if pos != index_len {
            return Err(ContextraError::ParseError(
                "corrupted index: trailing invalid bytes".into(),
            ));
        }

        let first_key = if let Some(&(_, offset)) = index.first() {
            let next_offset = index.get(1).map_or(index_offset, |(_, o)| *o);
            let block = BlockCodec {
                key: derived_km.as_deref(),
                format_version,
                has_crc,
                path: &path_buf,
            }
            .open(
                Self::read_stored_block(&source, offset, next_offset)?,
                offset,
            )?;
            if block.len() < 2 {
                return Err(ContextraError::ParseError(
                    "corrupted block: header too short".into(),
                ));
            }
            let k_len = usize::from(crate::util::le_u16_at(&block, 0, "block k_len")?);
            let end_k = 2usize.checked_add(k_len).ok_or_else(|| {
                ContextraError::ParseError("corrupted block: k_len overflow".into())
            })?;
            if block.len() < end_k {
                return Err(ContextraError::ParseError(
                    "corrupted block: key truncated".into(),
                ));
            }
            Bytes::copy_from_slice(
                block
                    .get(2..end_k)
                    .ok_or_else(|| ContextraError::ParseError("corrupted block: key".into()))?,
            )
        } else {
            Bytes::new()
        };

        // Bis V6 trägt der Footer keinen Prüfwert: ein verfälschtes `bloom_hash_id` (0 ↔ 1)
        // würde vorhandene Schlüssel still verstecken. Erster und letzter Schlüssel müssen
        // passieren (Restrisiko einer unerkannten Verwechslung ≈ FPR²).
        if let (Some(bloom), Some((last_key, _))) = (&bloom_filter, index.last()) {
            if matches!(format_version, 5 | 6)
                && !(bloom.may_contain(&first_key) && bloom.may_contain(last_key))
            {
                return Err(ContextraError::Storage(
                    format!(
                        "corrupted SSTable: bloom_hash_id does not match bloom bits: {}",
                        path_buf.display()
                    )
                    .into(),
                ));
            }
        }

        Ok(Self {
            source,
            metadata: SstableMetadata {
                first_key,
                last_key: index.last().map(|(k, _)| k.clone()).unwrap_or_default(),
                file_size,
                min_tx_id,
                max_tx_id,
                min_seq,
                max_seq,
            },
            index,
            index_offset,
            file_path: path_buf,
            file_id: {
                static NEXT_FILE_ID: std::sync::atomic::AtomicU64 =
                    std::sync::atomic::AtomicU64::new(1);
                NEXT_FILE_ID.fetch_add(1, Ordering::Relaxed)
            },
            block_cache,
            key_manager: derived_km,
            bloom_filter,
            bloom_hash,
            has_crc,
            format_version,
            history_floor: AtomicU64::new(0),
            oldest_tombstone_ms: AtomicU64::new(0),
            first_data_key: std::sync::OnceLock::new(),
        })
    }

    /// Bytes eines Blocks, wie sie auf der Platte stehen.
    fn read_stored_block(source: &BlockSource, offset: u64, next_offset: u64) -> Result<Bytes> {
        if next_offset <= offset {
            return Err(ContextraError::Storage(
                "corrupted SSTable block offsets: next_offset <= offset".into(),
            ));
        }

        let len = usize::try_from(next_offset - offset).map_err(|_| {
            ContextraError::Storage("Block offset difference exceeds platform usize".into())
        })?;

        if !(4..=crate::limits::MAX_SST_BLOCK_SIZE).contains(&len) {
            return Err(ContextraError::Storage(
                "SSTable block size invalid or exceeds maximum allowed size".into(),
            ));
        }

        source
            .read(offset, len)
            .map_err(|e| ContextraError::Storage(format!("Block read failed: {e}").into()))
    }

    fn codec(&self) -> BlockCodec<'_> {
        BlockCodec {
            key: self.key_manager.as_deref(),
            format_version: self.format_version,
            has_crc: self.has_crc,
            path: &self.file_path,
        }
    }

    /// Block aus dem Cache. Bei Verschlüsselung liegt dort das Chiffrat (`D-196` Nr. 1): Der
    /// Cache überlebt jede Anfrage, Klartext nur die eigene. Jeder Treffer entschlüsselt neu.
    fn cached_block(&self, offset: u64) -> Result<Option<Bytes>> {
        match self.block_cache.get(self.file_id, offset) {
            Some(stored) if self.key_manager.is_some() => {
                self.codec().open(stored, offset).map(Some)
            }
            hit => Ok(hit),
        }
    }

    /// Liest und prüft einen Block; in den Cache kommt er erst nach bestandener Prüfung.
    fn load_block(&self, offset: u64, next_offset: u64) -> Result<Bytes> {
        let stored = Self::read_stored_block(&self.source, offset, next_offset)?;
        let block = self.codec().open(stored.clone(), offset)?;
        let entry = if self.key_manager.is_some() {
            stored
        } else {
            block.clone()
        };
        self.block_cache.insert(self.file_id, offset, entry);
        Ok(block)
    }

    pub(super) fn get_block_sync(&self, offset: u64, next_offset: u64) -> Result<Bytes> {
        match self.cached_block(offset)? {
            Some(block) => Ok(block),
            None => self.load_block(offset, next_offset),
        }
    }

    /// `true`, wenn diese SSTable direkt ohne Page Cache (`O_DIRECT`) gelesen wird (`B-546`).
    pub fn is_direct_io(&self) -> bool {
        matches!(self.source, BlockSource::Direct { .. })
    }

    /// Liefert `(offset, next_offset)`-Paare aller Datenblöcke dieser SSTable (für QD4-Prefetch).
    pub fn block_ranges(&self) -> Vec<(u64, u64)> {
        let mut ranges = Vec::with_capacity(self.index.len());
        for idx in 0..self.index.len() {
            let Some(&(_, offset)) = self.index.get(idx) else {
                continue;
            };
            let next_offset = self
                .index
                .get(idx + 1)
                .map_or(self.index_offset, |&(_, o)| o);
            ranges.push((offset, next_offset));
        }
        ranges
    }

    /// Liest mehrere Blöcke mit bis zu `QD = 4` parallelen I/O-Anforderungen (`B-546`).
    ///
    /// Cache-Treffer werden sofort in `out` abgelegt (ohne Allokation für `out`).
    pub fn get_blocks_sync(&self, ranges: &[(u64, u64)], out: &mut [Option<Bytes>]) -> Result<()> {
        self.get_blocks_sync_with_qd(ranges, out, 4)
    }

    /// Wie [`Self::get_blocks_sync`], mit begrenzter Queue-Tiefe `max_qd` (`1..=4`,
    /// auf `Micro`/`Edge` mit halbduplexer eMMC auf `1` setzbar).
    pub fn get_blocks_sync_with_qd(
        &self,
        ranges: &[(u64, u64)],
        out: &mut [Option<Bytes>],
        max_qd: usize,
    ) -> Result<()> {
        let count = ranges.len().min(out.len());
        let mut misses: Vec<(usize, u64, u64)> = Vec::new();
        for idx in 0..count {
            let Some(&(offset, next_offset)) = ranges.get(idx) else {
                continue;
            };
            if let Some(cached) = self.cached_block(offset)? {
                if let Some(slot) = out.get_mut(idx) {
                    *slot = Some(cached);
                }
            } else {
                misses.push((idx, offset, next_offset));
            }
        }
        let qd = max_qd.clamp(1, 4);
        if qd <= 1 || misses.len() <= 1 {
            for (idx, offset, next_offset) in misses {
                let block = self.load_block(offset, next_offset)?;
                if let Some(slot) = out.get_mut(idx) {
                    *slot = Some(block);
                }
            }
            return Ok(());
        }

        for chunk in misses.chunks(qd) {
            let fetched: Vec<Result<(usize, Bytes)>> = std::thread::scope(|scope| {
                let handles: Vec<_> = chunk
                    .iter()
                    .copied()
                    .map(|(idx, offset, next_offset)| {
                        scope.spawn(move || Ok((idx, self.load_block(offset, next_offset)?)))
                    })
                    .collect();
                handles
                    .into_iter()
                    .map(|h| {
                        h.join().map_err(|_| {
                            ContextraError::Storage("QD4 block prefetch worker panicked".into())
                        })?
                    })
                    .collect()
            });
            for res in fetched {
                let (idx, block) = res?;
                if let Some(slot) = out.get_mut(idx) {
                    *slot = Some(block);
                }
            }
        }
        Ok(())
    }

    /// Synchronously scans all keys and raw sequence numbers in this SSTable without blocking an async runtime.
    pub(crate) fn scan_keys_sync(
        &self,
        mut on_key: impl FnMut(&[u8], u64) -> Result<bool>,
    ) -> Result<()> {
        if self.index.is_empty() {
            return Ok(());
        }
        let is_v3 = self.format_version >= 3;
        for idx in 0..self.index.len() {
            let offset = self
                .index
                .get(idx)
                .ok_or_else(|| ContextraError::Storage("index out of bounds".into()))?
                .1;
            let next_offset = if let Some((_, off)) = self.index.get(idx + 1) {
                *off
            } else {
                self.index_offset
            };
            let block_data = self.get_block_sync(offset, next_offset)?;
            let (num_offsets, offsets_start, _) =
                parse_block_trailer(&block_data, self.format_version)?;
            for i in 0..num_offsets {
                let (entry_off, k_len) = get_entry_at_index(&block_data, offsets_start, i, is_v3)?;
                let ep = entry_off.checked_add(2).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating entry offset".into())
                })?;
                let end_k = ep.checked_add(k_len).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating entry key length".into())
                })?;
                let entry_key = block_data
                    .get(ep..end_k)
                    .ok_or_else(|| ContextraError::Storage("malformed block: entry_key".into()))?;
                let end_seq = end_k.checked_add(8).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating seq position".into())
                })?;
                let seq_no = u64::from_le_bytes(
                    block_data
                        .get(end_k..end_seq)
                        .ok_or_else(|| ContextraError::Storage("malformed block: seq_no".into()))?
                        .try_into()
                        .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
                );
                if !on_key(entry_key, seq_no)? {
                    return Ok(());
                }
            }
        }
        Ok(())
    }

    /// Retrieves a value, sequence number, and transaction ID from the SSTable by key
    /// bounded by maximum sequence number (`max_seq`) and maximum transaction ID (`max_tx`).
    #[allow(clippy::unused_async)] // öffentliche Signatur bleibt asynchron
    pub async fn get_at(
        &self,
        key: &[u8],
        max_seq: u64,
        max_tx: u64,
    ) -> Result<Option<(Bytes, u64, u64)>> {
        self.get_at_sync(key, max_seq, max_tx)
    }

    /// Synchroner Punktzugriff: versiegelte Dateien brauchen keinen Thread-Hop (`INV-SEAL-1`).
    pub(crate) fn get_at_sync(
        &self,
        key: &[u8],
        max_seq: u64,
        max_tx: u64,
    ) -> Result<Option<(Bytes, u64, u64)>> {
        let Some(start) = self.first_candidate_block(key) else {
            return Ok(None);
        };
        for (idx, (block_last_key, offset)) in self.index.iter().enumerate().skip(start) {
            let next_offset = self
                .index
                .get(idx + 1)
                .map_or(self.index_offset, |(_, o)| *o);
            let block = self.get_block_sync(*offset, next_offset)?;
            let hit = self.search_block(&block, key, max_seq, max_tx)?;
            if hit.is_some() || block_last_key.as_ref() != key {
                return Ok(hit);
            }
        }
        Ok(None)
    }

    /// Wie [`Self::get_at_sync`] für viele Schlüssel: Die Blöcke kommen mit bis zu `qd`
    /// gleichzeitigen Lesezugriffen, jeder Block einer Gruppe nur einmal (`B-545`).
    ///
    /// `keys` ist aufsteigend sortiert; das Ergebnis hat dieselbe Reihenfolge.
    pub(crate) fn get_many_at_sync(
        &self,
        keys: &[&[u8]],
        max_seq: u64,
        max_tx: u64,
        qd: usize,
    ) -> Result<Vec<Option<(Bytes, u64, u64)>>> {
        /// Begrenzt die gleichzeitig gehaltenen Blöcke.
        const KEYS_PER_GROUP: usize = 32;

        let mut out: Vec<Option<(Bytes, u64, u64)>> = vec![None; keys.len()];
        let wanted: Vec<(usize, &[u8], usize)> = keys
            .iter()
            .enumerate()
            .filter_map(|(i, key)| Some((i, *key, self.first_candidate_block(key)?)))
            .collect();
        for group in wanted.chunks(KEYS_PER_GROUP) {
            let mut blocks: Vec<usize> = group.iter().map(|(_, _, block)| *block).collect();
            blocks.dedup();
            let ranges: Vec<(u64, u64)> = blocks
                .iter()
                .filter_map(|&block| {
                    let (_, offset) = self.index.get(block)?;
                    let next = self
                        .index
                        .get(block + 1)
                        .map_or(self.index_offset, |(_, o)| *o);
                    Some((*offset, next))
                })
                .collect();
            let mut loaded: Vec<Option<Bytes>> = vec![None; ranges.len()];
            self.get_blocks_sync_with_qd(&ranges, &mut loaded, qd)?;

            for &(i, key, block) in group {
                let data = blocks
                    .iter()
                    .position(|b| *b == block)
                    .and_then(|pos| loaded.get(pos)?.as_ref())
                    .ok_or_else(|| ContextraError::Storage("prefetched block missing".into()))?;
                let mut hit = self.search_block(data, key, max_seq, max_tx)?;
                if hit.is_none()
                    && self
                        .index
                        .get(block)
                        .is_some_and(|(last_key, _)| last_key.as_ref() == key)
                {
                    // Die Versionen des Schlüssels reichen in den nächsten Block.
                    hit = self.get_at_sync(key, max_seq, max_tx)?;
                }
                if let Some(slot) = out.get_mut(i) {
                    *slot = hit;
                }
            }
        }
        Ok(out)
    }

    /// Ob Bloom-Filter und Schlüsselbereich `key` zulassen (Fehltreffer möglich).
    pub(crate) fn may_contain_key(&self, key: &[u8]) -> bool {
        self.first_candidate_block(key).is_some()
    }

    pub(crate) fn oldest_tombstone_ms(&self) -> u64 {
        self.oldest_tombstone_ms.load(Ordering::Acquire)
    }

    /// Vor der Veröffentlichung im Katalog aufrufen.
    pub(crate) fn set_oldest_tombstone_ms(&self, unix_ms: u64) {
        self.oldest_tombstone_ms.store(unix_ms, Ordering::Release);
    }

    /// Erster Block, der `key` enthalten kann; `None`, wenn Bloom-Filter oder
    /// Schlüsselbereich ihn ausschließen.
    fn first_candidate_block(&self, key: &[u8]) -> Option<usize> {
        if self
            .bloom_filter
            .as_ref()
            .is_some_and(|bloom| !bloom.may_contain(key))
            || key < self.metadata.first_key
            || key > self.metadata.last_key
        {
            return None;
        }
        // `partition_point` trifft den frühesten Block, auch wenn ein Schlüssel mehrere füllt.
        Some(
            self.index
                .partition_point(|(last_key, _)| last_key.as_ref() < key),
        )
    }

    /// Neueste Version von `key` in einem Block, die der Snapshot sieht.
    fn search_block(
        &self,
        block: &Bytes,
        key: &[u8],
        max_seq: u64,
        max_tx: u64,
    ) -> Result<Option<(Bytes, u64, u64)>> {
        let max_seq_raw = max_seq & !contextra_types::TOMBSTONE_BIT;
        let is_v3 = self.format_version >= 3;
        let (num_offsets, offsets_start, bloom_bytes) =
            parse_block_trailer(block, self.format_version)?;
        if !may_contain_key_in_block_bloom(bloom_bytes, key, self.format_version, self.bloom_hash) {
            return Ok(None);
        }
        let Some(first) =
            binary_search_first_index_in_block(block, offsets_start, num_offsets, key, is_v3)?
        else {
            return Ok(None);
        };
        for i in first..num_offsets {
            let entry = decode_entry(block, offsets_start, i, is_v3)?;
            if block.get(entry.key) != Some(key) {
                break;
            }
            if entry.seq & !contextra_types::TOMBSTONE_BIT <= max_seq_raw
                && (entry.tx <= max_tx || entry.tx >= contextra_types::TxId::INTERNAL_BASE)
            {
                return Ok(Some((block.slice(entry.value), entry.seq, entry.tx)));
            }
        }
        Ok(None)
    }

    /// Retrieves a value from the SSTable by key (nur für Tests/Inspektion; Produktionspfade
    /// rufen `get_at` mit explizitem `CommitSeq`-Snapshot).
    pub async fn get(&self, key: &[u8]) -> Result<Option<(Bytes, u64, u64)>> {
        self.get_at(
            key,
            !contextra_types::TOMBSTONE_BIT,
            contextra_types::TxId::INTERNAL_BASE.saturating_sub(1),
        )
        .await
    }

    /// Metrics result for point lookup instrumentation.
    #[allow(clippy::unused_async)]
    pub async fn lookup_metrics(&self, key: &[u8]) -> (bool, bool, bool, bool) {
        let whole_bloom_passed = match &self.bloom_filter {
            Some(bloom) => bloom.may_contain(key),
            None => true,
        };

        if key < self.metadata.first_key.as_ref() || key > self.metadata.last_key.as_ref() {
            return (whole_bloom_passed, false, false, false);
        }

        let idx = match self.index.binary_search_by(|(k, _)| k.as_ref().cmp(key)) {
            Ok(i) => i,
            Err(i) => i,
        };

        if idx >= self.index.len() {
            return (whole_bloom_passed, true, false, false);
        }

        let offset = match self.index.get(idx) {
            Some((_, off)) => *off,
            None => return (whole_bloom_passed, true, false, false),
        };
        let next_offset = if idx + 1 < self.index.len() {
            match self.index.get(idx + 1) {
                Some((_, off)) => *off,
                None => self.index_offset,
            }
        } else {
            self.index_offset
        };

        let block_data = match self.get_block_sync(offset, next_offset) {
            Ok(b) => b,
            Err(_) => return (whole_bloom_passed, true, false, false),
        };

        let is_v3 = self.format_version >= 3;
        let (num_offsets, offsets_start, bloom_bytes) =
            match parse_block_trailer(&block_data, self.format_version) {
                Ok(t) => t,
                Err(_) => return (whole_bloom_passed, true, false, false),
            };

        let may_contain =
            may_contain_key_in_block_bloom(bloom_bytes, key, self.format_version, self.bloom_hash);
        if !may_contain {
            return (whole_bloom_passed, true, false, false);
        }

        match binary_search_entry_in_block(&block_data, offsets_start, num_offsets, key, is_v3) {
            Ok(Some(_)) => (whole_bloom_passed, true, true, true),
            _ => (whole_bloom_passed, true, true, false),
        }
    }

    pub fn metadata(&self) -> &SstableMetadata {
        &self.metadata
    }

    /// Obere Schranke der verschiedenen Schlüssel: Der Whole-SSTable-Bloom hat je Schlüssel
    /// rund 9,6 Bit. Ohne ihn zählt die kleinste Eintragsgröße (23 Byte).
    pub(crate) fn key_count_bound(&self) -> u64 {
        match &self.bloom_filter {
            Some(bloom) => bloom.num_bits as u64 / 9,
            None => self.metadata.file_size / 23,
        }
    }

    /// Verwerf-Horizont dieser Tabelle (ST-00b); siehe Feld `history_floor`.
    pub(crate) fn history_floor(&self) -> u64 {
        self.history_floor.load(Ordering::Acquire)
    }

    /// Hebt den Verwerf-Horizont an (nie ab). Vor der Veröffentlichung im Katalog aufrufen.
    pub(crate) fn raise_history_floor(&self, floor: u64) {
        self.history_floor.fetch_max(floor, Ordering::AcqRel);
    }

    #[allow(clippy::unused_async)]
    pub async fn stream(self: &Arc<Self>) -> Result<SstableStream> {
        Ok(SstableStream {
            cursor: SstableCursor::new(Arc::clone(self), std::ops::Bound::Unbounded),
            since_budget: 0,
        })
    }

    /// Iterates over all entries in sorted key order (allocates memory for all entries).
    pub async fn iter(&self) -> Result<Vec<(Bytes, Bytes, u64)>> {
        let mut results = Vec::new();
        if self.index.is_empty() {
            return Ok(results);
        }

        let is_v3 = self.format_version >= 3;

        for idx in 0..self.index.len() {
            let offset = self
                .index
                .get(idx)
                .ok_or_else(|| ContextraError::Storage("index out of bounds".into()))?
                .1;
            let next_offset = if idx + 1 < self.index.len() {
                self.index
                    .get(idx + 1)
                    .ok_or_else(|| ContextraError::Storage("index out of bounds".into()))?
                    .1
            } else {
                self.index_offset
            };

            // Kein Thread-Hop mehr, der implizit Fairness lieferte.
            tokio::task::consume_budget().await;
            let block_data = self.get_block_sync(offset, next_offset)?;

            let (num_offsets, offsets_start, _) =
                parse_block_trailer(&block_data, self.format_version)?;

            for i in 0..num_offsets {
                let (entry_off, k_len) = get_entry_at_index(&block_data, offsets_start, i, is_v3)?;

                let ep = entry_off.checked_add(2).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating entry offset".into())
                })?;
                let end_k = ep.checked_add(k_len).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating entry key length".into())
                })?;
                let _entry_key = block_data
                    .get(ep..end_k)
                    .ok_or_else(|| ContextraError::Storage("malformed block: entry_key".into()))?;

                let ep_seq = end_k;
                let end_seq = ep_seq.checked_add(8).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating seq position".into())
                })?;
                let seq_no = u64::from_le_bytes(
                    block_data
                        .get(ep_seq..end_seq)
                        .ok_or_else(|| ContextraError::Storage("malformed block: seq_no".into()))?
                        .try_into()
                        .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
                );

                let ep_tx = end_seq;
                let end_tx = ep_tx.checked_add(8).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating tx position".into())
                })?;
                let _tx_id = u64::from_le_bytes(
                    block_data
                        .get(ep_tx..end_tx)
                        .ok_or_else(|| ContextraError::Storage("malformed block: tx_id".into()))?
                        .try_into()
                        .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
                );

                let ep_vlen = end_tx;
                let end_vlen = ep_vlen.checked_add(4).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating v_len position".into())
                })?;
                let v_len = usize::try_from(u32::from_le_bytes(
                    block_data
                        .get(ep_vlen..end_vlen)
                        .ok_or_else(|| ContextraError::Storage("malformed block: v_len".into()))?
                        .try_into()
                        .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
                ))
                .map_err(|_| {
                    ContextraError::Storage("value length exceeds platform usize".into())
                })?;

                let ep_val = end_vlen;
                let end_val = ep_val.checked_add(v_len).ok_or_else(|| {
                    ContextraError::Storage("overflow calculating value position".into())
                })?;
                if end_val > offsets_start {
                    return Err(ContextraError::Storage(
                        "malformed block: value length out of bounds".into(),
                    ));
                }
                let key_bytes = block_data.slice(ep..end_k);
                let val_bytes = block_data.slice(ep_val..end_val);

                results.push((key_bytes, val_bytes, seq_no));
            }
        }

        Ok(results)
    }
}

/// Liest mindestens `need` Bytes aus einer `O_DIRECT`-Datei ab `aligned_off` in `buf`.
/// Wiederholt bei `EINTR` und bei ausgerichteten Kurzreads (`0 < n < need`, `n % align == 0`).
fn pread_aligned_exact<F>(
    aligned_off: u64,
    need: usize,
    align: usize,
    buf: &mut [u8],
    mut read_chunk: F,
) -> std::io::Result<()>
where
    F: FnMut(u64, &mut [u8]) -> std::io::Result<usize>,
{
    let mut done = 0usize;
    while done < need {
        let off = aligned_off
            .checked_add(u64::try_from(done).map_err(|_| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "direct read offset overflow",
                )
            })?)
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::InvalidInput,
                    "direct read offset overflow",
                )
            })?;
        let tail = buf.get_mut(done..).ok_or_else(|| {
            std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                "short direct read on SSTable",
            )
        })?;
        match read_chunk(off, tail) {
            Ok(0) => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::UnexpectedEof,
                    "short direct read on SSTable",
                ));
            }
            Ok(n) if n > tail.len() => {
                return Err(std::io::Error::new(
                    std::io::ErrorKind::InvalidData,
                    "direct read returned more bytes than buffer length",
                ));
            }
            Ok(n) => {
                done = done.checked_add(n).ok_or_else(|| {
                    std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "direct read progress overflow",
                    )
                })?;
                if done < need && (align == 0 || n % align != 0) {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::UnexpectedEof,
                        "unaligned short direct read on SSTable",
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(test)]
mod b546_tests {
    use super::pread_aligned_exact;

    #[test]
    fn b546_direct_read_handles_eintr_and_partial_aligned_reads() {
        let align = 4096usize;
        let mut buf = vec![0u8; align * 2];
        let mut step = 0usize;
        let res = pread_aligned_exact(0, align * 2, align, &mut buf, |off, dst| {
            step += 1;
            match step {
                1 => Err(std::io::Error::new(
                    std::io::ErrorKind::Interrupted,
                    "EINTR",
                )),
                2 => {
                    assert_eq!(off, 0);
                    dst.iter_mut().take(align).for_each(|b| *b = 0xAA);
                    Ok(align)
                }
                3 => {
                    assert_eq!(off, align as u64);
                    dst.iter_mut().take(align).for_each(|b| *b = 0xBB);
                    Ok(align)
                }
                _ => Ok(0),
            }
        });
        assert!(res.is_ok(), "EINTR + Teil-Reads müssen gelingen: {res:?}");
        assert!(buf
            .get(..align)
            .is_some_and(|s| s.iter().all(|&b| b == 0xAA)));
        assert!(buf
            .get(align..align * 2)
            .is_some_and(|s| s.iter().all(|&b| b == 0xBB)));

        // Echtes EOF vor `need` muss weiter UnexpectedEof liefern.
        let mut eof_buf = vec![0u8; align * 2];
        let eof_res = pread_aligned_exact(0, align * 2, align, &mut eof_buf, |_off, _dst| Ok(0));
        assert!(matches!(
            eof_res,
            Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof
        ));
    }
}
