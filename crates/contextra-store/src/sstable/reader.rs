//! # SSTable-Reader (Ring 1)
//!
//! Ermoeglicht wahlfreien und sequentiellen Lesezugriff auf unveraenderliche SSTables
//! mit Block-Caching und Bloom-Filter-Abfragen.

use super::block_cache::{BlockCache, SSTABLE_MAGIC_LEGACY, SSTABLE_MAGIC_MFSX};
use super::block_search::{
    binary_search_entry_in_block, binary_search_first_index_in_block, get_entry_at_index,
};
use super::bloom::BloomFilter;
use super::builder::SstableMetadata;
use super::io::pread_exact;
use super::stream::SstableStream;
use crate::io_seam::RealFs;
use crate::wal::KeyManager;
use bytes::Bytes;
use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
use contextra_types::{ContextraError, Result};
use std::path::{Path, PathBuf};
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
) -> bool {
    if format_version >= 4 {
        let m = bloom_bytes.len().saturating_mul(8);
        if m == 0 {
            return true;
        }
        let (h1, h2) = BloomFilter::hash_pair(key);
        for i in 0..7u64 {
            let bit_idx = (h1.wrapping_add(i.wrapping_mul(h2)) as usize) % m;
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
            let bit_idx = chunk as usize % 256;
            if (bloom_words[bit_idx / 64] & (1u64 << (bit_idx % 64))) == 0 {
                return false;
            }
        }
        true
    } else if format_version == 2 {
        if bloom_bytes.len() < 8 {
            return false;
        }
        let bloom = if let Ok(arr) = bloom_bytes[0..8].try_into() {
            u64::from_le_bytes(arr)
        } else {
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

/// A reader for existing SSTables.
// ANCHOR[contextra-store:SST-RDR-001]
/// Liest SSTable-Dateien mit Block-Cache und Bloom-Filter-Unterstuetzung.
pub struct SstableReader {
    pub(super) file: Arc<dyn VfsFile>,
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
    /// Whether blocks have CRC32 checksums.
    pub(super) has_crc: bool,
    /// Format version of the SSTable file (0, 1, 2, 3, or 4).
    pub format_version: u16,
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
        Self::open_with_vfs(path, block_cache, None, Arc::new(RealFs)).await
    }

    pub async fn open_with_key_manager(
        path: impl AsRef<Path>,
        block_cache: Arc<BlockCache>,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<Self> {
        Self::open_with_vfs(path, block_cache, key_manager, Arc::new(RealFs)).await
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

        let path_for_open = path_buf.clone();
        let vfs_clone = Arc::clone(&vfs);
        let (file, file_size) =
            tokio::task::spawn_blocking(move || -> Result<(Arc<dyn VfsFile>, u64)> {
                let file = vfs_clone.open(&path_for_open, &VfsOpenOptions::read_only())?;
                let file_size = file.len().map_err(ContextraError::Io)?;
                let file: Arc<dyn VfsFile> = Arc::from(file);
                Ok((file, file_size))
            })
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e)))??;

        if file_size < 12 {
            return Err(ContextraError::Storage("SSTable file too small".into()));
        }

        // Read trailer: last 54 bytes (v1..v4) or 52 bytes (v0)
        let trailer_data = {
            let f = Arc::clone(&file);
            let read_len = usize::try_from(54u64.min(file_size))
                .map_err(|_| ContextraError::Storage("File size conversion failed".into()))?;
            tokio::task::spawn_blocking(move || -> std::io::Result<Vec<u8>> {
                let mut buf = vec![0u8; read_len];
                let offset = file_size.saturating_sub(54);
                pread_exact(f.as_ref(), &mut buf, offset)?;
                Ok(buf)
            })
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e)))?
            .map_err(|e| ContextraError::Storage(format!("Trailer read failed: {}", e)))?
        };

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

        // Unknown format version error check (supports versions up to v4)
        if is_mfsx && format_version > 4 {
            return Err(ContextraError::Storage(format!(
                "Unsupported SSTable format version: {}",
                format_version
            )));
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
            let magic_legacy =
                u32::from_le_bytes(trailer_data[50..54].try_into().map_err(|_| {
                    ContextraError::checksum_mismatch(path_buf.to_string_lossy(), 0)
                })?);
            if magic_legacy == SSTABLE_MAGIC_LEGACY {
                u64::from_le_bytes(
                    trailer_data[42..50]
                        .try_into()
                        .map_err(|_| ContextraError::ParseError("Invalid index offset".into()))?,
                )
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

        let trailer_offset = file_size.saturating_sub(if is_mfsx {
            if format_version >= 1 {
                54
            } else {
                52
            }
        } else {
            12
        });

        if index_offset > trailer_offset
            || (has_bloom && (bloom_offset < index_offset || bloom_offset > trailer_offset))
        {
            return Err(ContextraError::Storage(
                "corrupted SSTable: invalid section offsets".into(),
            ));
        }

        let bloom_filter = if has_bloom {
            let bloom_end = if is_mfsx {
                file_size.saturating_sub(if format_version >= 1 { 54 } else { 52 })
            } else {
                file_size.saturating_sub(20)
            };

            let bloom_read_len =
                usize::try_from(bloom_end.saturating_sub(bloom_offset)).map_err(|_| {
                    ContextraError::Storage("Bloom filter read length conversion failed".into())
                })?;

            let bloom_data_raw = {
                let f = Arc::clone(&file);
                tokio::task::spawn_blocking(move || -> std::io::Result<Vec<u8>> {
                    let mut buf = vec![0u8; bloom_read_len];
                    pread_exact(f.as_ref(), &mut buf, bloom_offset)?;
                    Ok(buf)
                })
                .await
                .map_err(|e| ContextraError::Storage(format!("Join error: {}", e)))?
                .map_err(|e| ContextraError::Storage(format!("Bloom read failed: {}", e)))?
            };

            let bloom_data = if has_crc {
                if bloom_data_raw.len() < 4 {
                    return Err(ContextraError::Storage(
                        "Bloom filter data too short for CRC".into(),
                    ));
                }
                let stored_crc = u32::from_le_bytes(
                    bloom_data_raw[0..4]
                        .try_into()
                        .map_err(|_| ContextraError::Serialization("Invalid CRC".into()))?,
                );
                let payload = &bloom_data_raw[4..];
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

            let parsed_bloom = BloomFilter::from_bytes(bloom_data)?;
            // SSTable format v1 used a legacy probe-based bloom hash incompatible with
            // BloomFilter::may_contain (Blake3 double-hashing); skip filtering for v1 so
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
        let index_data_raw = {
            let f = Arc::clone(&file);
            let index_end = if has_bloom {
                bloom_offset
            } else {
                file_size.saturating_sub(if is_mfsx {
                    if format_version >= 1 {
                        54
                    } else {
                        52
                    }
                } else {
                    12
                })
            };

            let index_read_len =
                usize::try_from(index_end.saturating_sub(index_offset)).map_err(|_| {
                    ContextraError::Storage("Index read length conversion failed".into())
                })?;

            tokio::task::spawn_blocking(move || -> std::io::Result<Vec<u8>> {
                let mut buf = vec![0u8; index_read_len];
                pread_exact(f.as_ref(), &mut buf, index_offset)?;
                Ok(buf)
            })
            .await
            .map_err(|e| ContextraError::Storage(format!("Join error: {}", e)))?
            .map_err(|e| ContextraError::Storage(format!("Index read failed: {}", e)))?
        };

        let index_bytes_raw = Bytes::from(index_data_raw);
        let index_bytes = if has_crc {
            if index_bytes_raw.len() < 4 {
                return Err(ContextraError::Storage(
                    "Index data too short for CRC".into(),
                ));
            }
            let stored_crc = u32::from_le_bytes(
                index_bytes_raw[0..4]
                    .try_into()
                    .map_err(|_| ContextraError::Serialization("Invalid CRC".into()))?,
            );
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

        let mut index = Vec::new();
        let mut pos = 0;
        let index_len = index_bytes.len();

        while pos + 10 <= index_len {
            let key_len = usize::from(u16::from_le_bytes(
                index_bytes[pos..pos + 2]
                    .try_into()
                    .map_err(|_| ContextraError::ParseError("corrupted index: key_len".into()))?,
            ));
            pos += 2;

            if pos + key_len + 8 > index_len {
                return Err(ContextraError::ParseError(
                    "corrupted index: data too short".into(),
                ));
            }

            let key = index_bytes.slice(pos..pos + key_len);
            pos += key_len;

            let offset = u64::from_le_bytes(
                index_bytes[pos..pos + 8]
                    .try_into()
                    .map_err(|_| ContextraError::ParseError("corrupted index: offset".into()))?,
            );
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

        let first_key = if !index.is_empty() {
            let offset = index[0].1;
            let next_offset = if index.len() > 1 {
                index[1].1
            } else {
                index_offset
            };
            let block = Self::read_block_at_file(
                Arc::clone(&file),
                offset,
                next_offset,
                &derived_km,
                has_crc,
                &path_buf,
            )
            .await?;
            if block.len() < 2 {
                return Err(ContextraError::ParseError(
                    "corrupted block: header too short".into(),
                ));
            }
            let k_len =
                usize::from(u16::from_le_bytes(block[0..2].try_into().map_err(
                    |_| ContextraError::ParseError("corrupted block: k_len".into()),
                )?));
            let end_k = 2usize.checked_add(k_len).ok_or_else(|| {
                ContextraError::ParseError("corrupted block: k_len overflow".into())
            })?;
            if block.len() < end_k {
                return Err(ContextraError::ParseError(
                    "corrupted block: key truncated".into(),
                ));
            }
            block.slice(2..end_k)
        } else {
            Bytes::new()
        };

        Ok(Self {
            file,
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
                NEXT_FILE_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            },
            block_cache,
            key_manager: derived_km,
            bloom_filter,
            has_crc,
            format_version,
        })
    }

    fn read_block_at_file_sync(
        file: &dyn VfsFile,
        offset: u64,
        next_offset: u64,
        key_manager: &Option<Arc<KeyManager>>,
        has_crc: bool,
        path: &Path,
    ) -> Result<Bytes> {
        if next_offset <= offset {
            return Err(ContextraError::Storage(
                "corrupted SSTable block offsets: next_offset <= offset".into(),
            ));
        }

        let len = usize::try_from(next_offset - offset).map_err(|_| {
            ContextraError::Storage("Block offset difference exceeds platform usize".into())
        })?;

        if !(4..=16 * 1024 * 1024).contains(&len) {
            return Err(ContextraError::Storage(
                "SSTable block size invalid or exceeds maximum allowed size".into(),
            ));
        }

        let mut buf = vec![0u8; len];
        pread_exact(file, &mut buf, offset)
            .map_err(|e| ContextraError::Storage(format!("Block read failed: {e}")))?;

        let block_data = if let Some(km) = key_manager {
            let nonce_slice = buf
                .get(0..12)
                .ok_or_else(|| ContextraError::Storage("Block too small for nonce".into()))?;
            let mut nonce = [0u8; 12];
            nonce.copy_from_slice(nonce_slice);
            let cipher = buf
                .get(12..)
                .ok_or_else(|| ContextraError::Storage("Block too small for ciphertext".into()))?;
            let decrypted = km.decrypt_auto_nonce(cipher, &nonce)?;
            Bytes::from(decrypted)
        } else {
            Bytes::from(buf)
        };

        if has_crc {
            let crc_slice = block_data
                .get(0..4)
                .ok_or_else(|| ContextraError::Storage("Block too small for CRC".into()))?;
            let stored_crc = u32::from_le_bytes(
                crc_slice
                    .try_into()
                    .map_err(|_| ContextraError::Serialization("Invalid CRC format".into()))?,
            );
            let payload = block_data
                .get(4..)
                .ok_or_else(|| ContextraError::Storage("Block too small for payload".into()))?;
            let computed_crc = crc32fast::hash(payload);

            if stored_crc != computed_crc {
                return Err(ContextraError::checksum_mismatch(
                    path.to_string_lossy(),
                    offset,
                ));
            }
            Ok(block_data.slice(4..))
        } else {
            Ok(block_data)
        }
    }

    async fn read_block_at_file(
        file: Arc<dyn VfsFile>,
        offset: u64,
        next_offset: u64,
        key_manager: &Option<Arc<KeyManager>>,
        has_crc: bool,
        path: &Path,
    ) -> Result<Bytes> {
        let km = key_manager.clone();
        let path_owned = path.to_path_buf();
        tokio::task::spawn_blocking(move || {
            Self::read_block_at_file_sync(
                file.as_ref(),
                offset,
                next_offset,
                &km,
                has_crc,
                &path_owned,
            )
        })
        .await
        .map_err(|e| ContextraError::Storage(format!("Join error: {e}")))?
    }

    pub(super) fn get_block_sync(&self, offset: u64, next_offset: u64) -> Result<Bytes> {
        if let Some(cached) = self.block_cache.get(self.file_id, offset) {
            return Ok(cached);
        }
        let block = Self::read_block_at_file_sync(
            self.file.as_ref(),
            offset,
            next_offset,
            &self.key_manager,
            self.has_crc,
            &self.file_path,
        )?;
        self.block_cache.insert(self.file_id, offset, block.clone());
        Ok(block)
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

    pub(super) async fn get_block(&self, offset: u64, next_offset: u64) -> Result<Bytes> {
        if let Some(cached) = self.block_cache.get(self.file_id, offset) {
            return Ok(cached);
        }
        let block = Self::read_block_at_file(
            Arc::clone(&self.file),
            offset,
            next_offset,
            &self.key_manager,
            self.has_crc,
            &self.file_path,
        )
        .await?;
        self.block_cache.insert(self.file_id, offset, block.clone());
        Ok(block)
    }

    /// Retrieves a value, sequence number, and transaction ID from the SSTable by key
    /// bounded by maximum sequence number (`max_seq`) and maximum transaction ID (`max_tx`).
    pub async fn get_at(
        &self,
        key: &[u8],
        max_seq: u64,
        max_tx: u64,
    ) -> Result<Option<(Bytes, u64, u64)>> {
        // 1. Whole-SSTable Bloom Filter Pre-check
        if let Some(bloom) = &self.bloom_filter {
            if !bloom.may_contain(key) {
                return Ok(None);
            }
        }

        if key < self.metadata.first_key || key > self.metadata.last_key {
            return Ok(None);
        }

        let mut start_idx = match self.index.binary_search_by(|(k, _)| k.as_ref().cmp(key)) {
            Ok(i) => i,
            Err(i) => i,
        };

        // Rewind start_idx to the earliest block whose last_key >= key (handles multi-block key spans)
        while start_idx > 0 && self.index[start_idx - 1].0.as_ref() >= key {
            start_idx -= 1;
        }

        let max_seq_raw = max_seq & !contextra_types::TOMBSTONE_BIT;
        let is_v3 = self.format_version >= 3;

        for idx in start_idx..self.index.len() {
            let (block_last_key, offset) = &self.index[idx];
            let next_offset = if idx + 1 < self.index.len() {
                self.index[idx + 1].1
            } else {
                self.index_offset
            };

            let block_data = self.get_block(*offset, next_offset).await?;

            let (num_offsets, offsets_start, bloom_bytes) =
                parse_block_trailer(&block_data, self.format_version)?;

            let may_contain = may_contain_key_in_block_bloom(bloom_bytes, key, self.format_version);

            if may_contain {
                if let Some(first_entry_idx) = binary_search_first_index_in_block(
                    &block_data,
                    offsets_start,
                    num_offsets,
                    key,
                    is_v3,
                )? {
                    for entry_i in first_entry_idx..num_offsets {
                        let (entry_off, k_len) =
                            get_entry_at_index(&block_data, offsets_start, entry_i, is_v3)?;
                        let ep = entry_off.checked_add(2).ok_or_else(|| {
                            ContextraError::Storage("overflow calculating entry offset".into())
                        })?;
                        let end_k = ep.checked_add(k_len).ok_or_else(|| {
                            ContextraError::Storage("overflow calculating entry key length".into())
                        })?;
                        let entry_key = block_data
                            .get(ep..end_k)
                            .ok_or_else(|| ContextraError::Storage("malformed block".into()))?;
                        if entry_key != key {
                            break;
                        }

                        let ep_seq = end_k;
                        let end_seq = ep_seq.checked_add(8).ok_or_else(|| {
                            ContextraError::Storage("overflow calculating seq position".into())
                        })?;
                        let seq_no = u64::from_le_bytes(
                            block_data
                                .get(ep_seq..end_seq)
                                .ok_or_else(|| {
                                    ContextraError::Storage("malformed block: seq_no".into())
                                })?
                                .try_into()
                                .map_err(|_| ContextraError::Storage("invalid slice".into()))?,
                        );

                        let ep_tx = end_seq;
                        let end_tx = ep_tx.checked_add(8).ok_or_else(|| {
                            ContextraError::Storage("overflow calculating tx position".into())
                        })?;
                        let tx_id = u64::from_le_bytes(
                            block_data
                                .get(ep_tx..end_tx)
                                .ok_or_else(|| {
                                    ContextraError::Storage("malformed block: tx_id".into())
                                })?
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
                                .ok_or_else(|| {
                                    ContextraError::Storage("malformed block: v_len".into())
                                })?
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

                        let raw_seq = seq_no & !contextra_types::TOMBSTONE_BIT;
                        if raw_seq <= max_seq_raw
                            && (tx_id <= max_tx || tx_id >= contextra_types::TxId::INTERNAL_BASE)
                        {
                            let entry_val = block_data.slice(ep_val..end_val);
                            return Ok(Some((entry_val, seq_no, tx_id)));
                        }
                    }
                }
            }

            if block_last_key.as_ref() != key {
                break;
            }
        }

        Ok(None)
    }

    /// Retrieves a value from the SSTable by key.
    pub async fn get(&self, key: &[u8]) -> Result<Option<(Bytes, u64, u64)>> {
        self.get_at(key, u64::MAX, u64::MAX).await
    }

    /// Metrics result for point lookup instrumentation.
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

        let block_data = match self.get_block(offset, next_offset).await {
            Ok(b) => b,
            Err(_) => return (whole_bloom_passed, true, false, false),
        };

        let is_v3 = self.format_version >= 3;
        let (num_offsets, offsets_start, bloom_bytes) =
            match parse_block_trailer(&block_data, self.format_version) {
                Ok(t) => t,
                Err(_) => return (whole_bloom_passed, true, false, false),
            };

        let may_contain = may_contain_key_in_block_bloom(bloom_bytes, key, self.format_version);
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

    #[allow(clippy::unused_async)]
    pub async fn stream(self: &Arc<Self>) -> Result<SstableStream> {
        Ok(SstableStream {
            reader: Arc::clone(self),
            block_idx: 0,
            entry_idx: 0,
            current_block: None,
            num_offsets: 0,
            offsets_start: 0,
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

            let block_data = self.get_block(offset, next_offset).await?;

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
