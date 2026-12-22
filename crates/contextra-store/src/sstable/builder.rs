//! # SSTable-Builder (Ring 1)
//!
//! Konstruiert neue SSTable-Dateien aus sortierten Sequenzen von Key-Value-Paaren,
//! generiert Datenbloecke, Block-Indizes und Bloom-Filter.

use super::block_cache::{BLOCK_SIZE, SSTABLE_MAGIC_MFSX};
use super::bloom::{BloomFilter, BloomHash};
use crate::wal::KeyManager;
use bytes::{BufMut, Bytes, BytesMut};
use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
use contextra_types::{ContextraError, Result, TOMBSTONE_BIT};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Aktuell geschriebene SSTable-Format-Version (V5 = V4-Layout + `bloom_hash_id` im Footer).
pub const SSTABLE_FORMAT_CURRENT: u16 = 5;

/// Länge des Footers der Formate V1–V4.
pub(super) const TRAILER_LEN_V4: u64 = 54;
/// Länge des V5-Footers (zusätzliches Byte `bloom_hash_id`).
pub(super) const TRAILER_LEN_V5: u64 = 55;

/// A builder for SSTable data blocks (Format v5 default, supports v3/v4).
pub struct BlockBuilder {
    data: BytesMut,
    offsets: Vec<u32>,
    pub(super) block_size: usize,
    key_hashes: Vec<(u64, u64)>,
    v3_bloom: [u64; 4],
    format_version: u16,
}

impl BlockBuilder {
    pub fn new(block_size: usize) -> Self {
        Self::new_with_version(block_size, SSTABLE_FORMAT_CURRENT)
    }

    pub fn new_with_version(block_size: usize, format_version: u16) -> Self {
        Self {
            data: BytesMut::new(),
            offsets: Vec::new(),
            block_size: block_size.clamp(512, 64 * 1024),
            key_hashes: Vec::new(),
            v3_bloom: [0u64; 4],
            format_version,
        }
    }

    fn update_bloom(&mut self, key: &[u8]) {
        if self.format_version >= 4 {
            self.key_hashes
                .push(BloomHash::for_format(self.format_version).pair(key));
        } else {
            let hash = blake3::hash(key);
            let bytes = hash.as_bytes();
            for i in 0..8 {
                let chunk = u16::from_le_bytes([
                    *bytes.get(i * 2).unwrap_or(&0),
                    *bytes.get(i * 2 + 1).unwrap_or(&0),
                ]);
                let bit_idx = usize::from(chunk) % 256;
                if let Some(word) = self.v3_bloom.get_mut(bit_idx / 64) {
                    *word |= 1u64 << (bit_idx % 64);
                }
            }
        }
    }

    pub fn add(&mut self, key: &[u8], value: &[u8], seq_no: u64, tx_id: u64) -> bool {
        let entry_header_and_meta_len = 22usize; // 2 + 8 + 8 + 4
        let projected_n = self.offsets.len().saturating_add(1);

        let projected_total_len = if self.format_version >= 4 {
            let projected_bits = projected_n.saturating_mul(10).next_multiple_of(64);
            let projected_bloom_bytes = projected_bits / 8;
            self.data
                .len()
                .saturating_add(key.len())
                .saturating_add(value.len())
                .saturating_add(entry_header_and_meta_len)
                .saturating_add(projected_bloom_bytes)
                .saturating_add(projected_n.saturating_mul(4))
                .saturating_add(8)
        } else {
            self.data
                .len()
                .saturating_add(key.len())
                .saturating_add(value.len())
                .saturating_add(entry_header_and_meta_len)
                .saturating_add(32) // v3 fixed bloom
                .saturating_add(projected_n.saturating_mul(4))
                .saturating_add(4)
        };

        if !self.data.is_empty() && projected_total_len > self.block_size {
            return false;
        }

        let key_len_u16 = match u16::try_from(key.len()) {
            Ok(l) => l,
            Err(_) => return false,
        };
        let val_len_u32 = match u32::try_from(value.len()) {
            Ok(l) => l,
            Err(_) => return false,
        };
        let offset_u32 = match u32::try_from(self.data.len()) {
            Ok(o) => o,
            Err(_) => return false,
        };

        self.update_bloom(key);
        self.offsets.push(offset_u32);
        self.data.put_u16_le(key_len_u16);
        self.data.put_slice(key);
        self.data.put_u64_le(seq_no);
        self.data.put_u64_le(tx_id);
        self.data.put_u32_le(val_len_u32);
        self.data.put_slice(value);
        true
    }

    pub fn current_size(&self) -> usize {
        let n = self.offsets.len();
        if self.format_version >= 4 {
            let num_bits = if n == 0 {
                64
            } else {
                n.saturating_mul(10).next_multiple_of(64)
            };
            let bloom_bytes = num_bits / 8;

            self.data
                .len()
                .saturating_add(bloom_bytes)
                .saturating_add(n.saturating_mul(4))
                .saturating_add(8)
        } else {
            self.data
                .len()
                .saturating_add(32)
                .saturating_add(n.saturating_mul(4))
                .saturating_add(4)
        }
    }

    pub fn is_empty(&self) -> bool {
        self.offsets.is_empty()
    }

    /// Finalizes the block and returns the bytes.
    pub fn build(mut self) -> Bytes {
        let n = self.offsets.len();
        if self.format_version >= 4 {
            let num_bits = if n == 0 {
                64
            } else {
                n.saturating_mul(10).next_multiple_of(64)
            };
            let bloom_len = num_bits / 8;
            let mut bloom_vec = vec![0u8; bloom_len];

            if num_bits > 0 {
                for &(h1, h2) in &self.key_hashes {
                    for i in 0..7u64 {
                        let bit_idx =
                            crate::util::hash_index(h1.wrapping_add(i.wrapping_mul(h2)), num_bits);
                        if let Some(byte) = bloom_vec.get_mut(bit_idx / 8) {
                            *byte |= 1u8 << (bit_idx % 8);
                        }
                    }
                }
            }

            self.data.put_slice(&bloom_vec);

            for &offset in &self.offsets {
                self.data.put_u32_le(offset);
            }

            let bloom_len_u32 = u32::try_from(bloom_len).unwrap_or(u32::MAX);
            self.data.put_u32_le(bloom_len_u32);

            let num_offsets_u32 = u32::try_from(n).unwrap_or(u32::MAX);
            self.data.put_u32_le(num_offsets_u32);
        } else {
            for word in &self.v3_bloom {
                self.data.put_u64_le(*word);
            }
            for &offset in &self.offsets {
                self.data.put_u32_le(offset);
            }
            let num_offsets_u32 = u32::try_from(n).unwrap_or(u32::MAX);
            self.data.put_u32_le(num_offsets_u32);
        }

        self.data.freeze()
    }
}

/// Metadata for an SSTable.
#[derive(Debug, Clone)]
pub struct SstableMetadata {
    pub first_key: Bytes,
    pub last_key: Bytes,
    pub file_size: u64,
    pub min_tx_id: u64,
    pub max_tx_id: u64,
    pub min_seq: u64,
    pub max_seq: u64,
}

/// A builder for creating new SSTables.
///
/// Note: Uses a whole-SSTable Bloom filter with a default FPR. The Bloom filter FPR should be
/// treated as a tunable parameter and configured via [`crate::lsm::LsmConfig`].
// ANCHOR[contextra-store:SST-BLD-001]
/// Erzeugt deterministisch geordnete SSTable-Dateien mit Datenbloecken und Index.
pub struct SstableBuilder {
    path: PathBuf,
    tmp_path: PathBuf,
    file: Option<Box<dyn VfsFile>>,
    vfs: Arc<dyn Vfs>,
    block_builder: BlockBuilder,
    block_size: usize,
    index: Vec<(Bytes, u64)>, // (last_key, offset)
    first_key: Option<Bytes>,
    last_key: Option<Bytes>,
    prev_key_last_seq: Option<u64>,
    offset: u64,
    key_manager: Option<Arc<KeyManager>>,
    /// Hash-Paare aller verschiedenen Schlüssel (16 B je Schlüssel). Der Whole-SSTable-Bloom
    /// wird erst in `finish` auf die echte Schlüsselzahl bemessen.
    bloom_pairs: Vec<(u64, u64)>,
    key_count: usize,
    min_tx_id: u64,
    max_tx_id: u64,
    min_seq: u64,
    max_seq: u64,
    max_seq_override: Option<u64>,
    max_tx_override: Option<u64>,
    format_version: u16,
    poisoned: bool,
    finished: bool,
}

impl SstableBuilder {
    /// Creates a new SstableBuilder that writes to the given file path.
    pub async fn create(path: impl AsRef<Path>) -> Result<Self> {
        Self::create_with_key_manager(path, None).await
    }

    pub async fn create_with_key_manager(
        path: impl AsRef<Path>,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<Self> {
        Self::create_with_vfs(
            path,
            key_manager,
            Arc::clone(crate::io_seam::StoreEnv::system().io.vfs()),
        )
        .await
    }

    pub async fn create_with_vfs(
        path: impl AsRef<Path>,
        key_manager: Option<Arc<KeyManager>>,
        vfs: Arc<dyn Vfs>,
    ) -> Result<Self> {
        let path_ref = path.as_ref();
        let derived_km = if let Some(km) = key_manager {
            let file_id = path_ref
                .file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_default();
            Some(Arc::new(km.derive_file_key(file_id.as_bytes())?))
        } else {
            None
        };

        let parent = path_ref.parent().unwrap_or_else(|| Path::new("."));
        let file_name = path_ref
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("sstable");
        let tmp_path = parent.join(format!("{}.tmp.{}", file_name, std::process::id()));

        let open_opts = VfsOpenOptions {
            read: true,
            write: true,
            create_new: true,
            ..Default::default()
        };

        let file = Some(vfs.open(&tmp_path, &open_opts)?);

        Ok(Self {
            path: path_ref.to_path_buf(),
            tmp_path,
            file,
            vfs,
            block_builder: BlockBuilder::new_with_version(BLOCK_SIZE, SSTABLE_FORMAT_CURRENT),
            block_size: BLOCK_SIZE,
            index: Vec::new(),
            first_key: None,
            last_key: None,
            prev_key_last_seq: None,
            offset: 0,
            key_manager: derived_km,
            bloom_pairs: Vec::new(),
            key_count: 0,
            min_tx_id: u64::MAX,
            max_tx_id: 0,
            min_seq: u64::MAX,
            max_seq: 0,
            max_seq_override: None,
            max_tx_override: None,
            format_version: SSTABLE_FORMAT_CURRENT,
            poisoned: false,
            finished: false,
        })
    }

    /// Überschreibt `max_seq` im Trailer (Positionstreue bei Erase-Compaction, §7.3.4).
    pub fn with_max_seq_override(mut self, max_seq: u64) -> Self {
        self.max_seq_override = Some(max_seq & !TOMBSTONE_BIT);
        self
    }

    /// Überschreibt `max_tx_id` im Trailer (Positionstreue bei Erase-Compaction, §7.3.4).
    pub fn with_max_tx_override(mut self, max_tx: u64) -> Self {
        self.max_tx_override = Some(max_tx);
        self
    }

    fn write_to_file(&mut self, buf: &[u8], offset: u64) -> Result<()> {
        if self.poisoned {
            return Err(ContextraError::Storage(
                "SstableBuilder handle is poisoned after IO failure (INV-FSYNC-1)".into(),
            ));
        }
        let mut written = 0;
        let file = self.file.as_mut().ok_or_else(|| {
            ContextraError::Storage("SstableBuilder file handle already closed".into())
        })?;
        while written < buf.len() {
            let rest = buf.get(written..).unwrap_or_default();
            let res = file.write_at_dontcache(rest, offset.saturating_add(written as u64));
            match res {
                Ok(0) => {
                    self.poisoned = true;
                    return Err(ContextraError::Storage(
                        "Failed to write to SSTable tmp file (0 bytes written)".into(),
                    ));
                }
                Ok(n) => written += n,
                Err(e) => {
                    self.poisoned = true;
                    return Err(ContextraError::Io(e));
                }
            }
        }
        Ok(())
    }

    /// Explicitly configures the SSTable format version to write (default: 5).
    ///
    /// Nur vor dem ersten [`Self::add`] wirksam: ein späterer Wechsel würde Bloom-Bits
    /// verschiedener Hash-Funktionen mischen und wird deshalb ignoriert.
    pub fn set_format_version(&mut self, version: u16) {
        if self.key_count > 0 {
            return;
        }
        self.format_version = version;
        self.block_builder = BlockBuilder::new_with_version(self.block_size, version);
    }

    /// Adds a key-value pair to the SSTable being built.
    pub async fn add(&mut self, key: &[u8], value: &[u8], seq_no: u64, tx_id: u64) -> Result<()> {
        if self.poisoned {
            return Err(ContextraError::Storage(
                "SstableBuilder handle is poisoned after IO failure (INV-FSYNC-1)".into(),
            ));
        }
        if key.is_empty() {
            return Err(ContextraError::InvalidInput(
                "SSTable key cannot be empty".to_string().into(),
            ));
        }
        if key.len() > crate::limits::MAX_KEY_SIZE
            || value.len() > crate::limits::MAX_STORED_VALUE_SIZE
        {
            return Err(ContextraError::InvalidInput(
                format!(
                "Key ({} bytes) exceeds 65535 limit or value ({} bytes) exceeds stored value limit",
                key.len(),
                value.len()
            )
                .into(),
            ));
        }

        let raw_seq = seq_no & !contextra_types::TOMBSTONE_BIT;

        if let Some(prev_k) = &self.last_key {
            if key < prev_k.as_ref() {
                return Err(ContextraError::InvalidInput(
                    format!(
                        "Keys added to SSTable out of order: previous '{:?}', current '{:?}'",
                        prev_k.as_ref(),
                        key
                    )
                    .into(),
                ));
            } else if key == prev_k.as_ref() {
                if let Some(prev_s) = self.prev_key_last_seq {
                    if raw_seq >= prev_s {
                        return Err(ContextraError::InvalidInput(format!(
                            "Duplicate key versions must be added in strictly descending sequence order: previous seq {}, current seq {}",
                            prev_s, raw_seq
                        ).into()));
                    }
                }
            }
        }

        if self.first_key.is_none() {
            self.first_key = Some(Bytes::copy_from_slice(key));
        }

        if !self.block_builder.add(key, value, seq_no, tx_id) {
            self.flush_block().await?;
            if !self.block_builder.add(key, value, seq_no, tx_id) {
                return Err(ContextraError::Storage(
                    format!(
                    "Key-value entry too large for SSTable block (key: {} bytes, val: {} bytes)",
                    key.len(),
                    value.len()
                )
                    .into(),
                ));
            }
        }

        if self.last_key.as_deref() != Some(key) {
            self.bloom_pairs
                .push(BloomHash::for_format(self.format_version).pair(key));
        }
        self.key_count += 1;
        self.min_tx_id = self.min_tx_id.min(tx_id);
        self.max_tx_id = self.max_tx_id.max(tx_id);
        self.min_seq = self.min_seq.min(raw_seq);
        self.max_seq = self.max_seq.max(raw_seq);
        self.last_key = Some(Bytes::copy_from_slice(key));
        self.prev_key_last_seq = Some(raw_seq);
        Ok(())
    }

    async fn flush_block(&mut self) -> Result<()> {
        if self.block_builder.is_empty() {
            return Ok(());
        }

        let last_key = self
            .last_key
            .clone()
            .ok_or_else(|| ContextraError::Storage("Missing last_key".into()))?;
        let block_data = std::mem::replace(
            &mut self.block_builder,
            BlockBuilder::new_with_version(self.block_size, self.format_version),
        )
        .build();

        // Compute CRC before encryption
        let crc = crc32fast::hash(&block_data);
        let mut block_with_crc = Vec::with_capacity(4 + block_data.len());
        block_with_crc.extend_from_slice(&crc.to_le_bytes());
        block_with_crc.extend_from_slice(&block_data);

        let mut block = Bytes::from(block_with_crc);

        if let Some(km) = &self.key_manager {
            let (encrypted, nonce) = km.encrypt_auto_nonce(&block)?;
            let mut new_block = BytesMut::with_capacity(12 + encrypted.len());
            new_block.put_slice(&nonce);
            new_block.put_slice(&encrypted);
            block = new_block.freeze();
        }

        let block_len = u64::try_from(block.len())
            .map_err(|_| ContextraError::Storage("Block size exceeds u64::MAX".into()))?;

        self.write_to_file(&block, self.offset)?;

        self.index.push((last_key, self.offset));
        self.offset = self
            .offset
            .checked_add(block_len)
            .ok_or_else(|| ContextraError::Storage("SSTable offset overflow".into()))?;
        Ok(())
    }

    /// Entfernt die Temp-Datei nach einem Fehlschlag; der Primärfehler hat Vorrang.
    fn discard_tmp(&self) {
        #[expect(
            clippy::let_underscore_must_use,
            reason = "D-93/none-is-meaning: Aufräumen nach Fehlschlag; Recovery löscht verwaiste .tmp beim nächsten Öffnen"
        )]
        let _ = self.vfs.remove_file(&self.tmp_path);
    }

    /// Versiegelt einen Metadatenabschnitt (ohne Schlüssel unverändert); bei Fehler wird der
    /// Builder vergiftet und die Temp-Datei entfernt.
    fn seal_section(
        &mut self,
        class: crate::sealed_blob::BlobClass,
        plain: &[u8],
    ) -> Result<Vec<u8>> {
        match crate::sealed_blob::seal(self.key_manager.as_deref(), class, plain) {
            Ok(v) => Ok(v),
            Err(e) => {
                self.poisoned = true;
                self.discard_tmp();
                Err(e)
            }
        }
    }

    /// Finalizes the SSTable and returns metadata.
    pub async fn finish(mut self) -> Result<SstableMetadata> {
        if self.poisoned {
            self.discard_tmp();
            return Err(ContextraError::Storage(
                "Cannot finish poisoned SstableBuilder (INV-FSYNC-1)".into(),
            ));
        }

        if let Err(e) = self.flush_block().await {
            self.poisoned = true;
            self.discard_tmp();
            return Err(e);
        }

        let index_offset = self.offset;
        let mut index_builder = BytesMut::new();

        for (key, offset) in &self.index {
            let key_len_u16 = u16::try_from(key.len()).map_err(|_| {
                ContextraError::InvalidInput("Index key length exceeds u16::MAX".into())
            })?;
            index_builder.put_u16_le(key_len_u16);
            index_builder.put_slice(key);
            index_builder.put_u64_le(*offset);
        }

        // `B-21`/`SB-22`: Mit Schlüssel liegen Blockgrenzen nicht im Klartext (CRC über die Hülle).
        let index_bytes = Bytes::from(self.seal_section(
            crate::sealed_blob::BlobClass::SstIndex,
            &index_builder.freeze(),
        )?);

        // Add CRC to index
        let index_crc = crc32fast::hash(&index_bytes);
        let mut index_with_crc = Vec::with_capacity(4 + index_bytes.len());
        index_with_crc.extend_from_slice(&index_crc.to_le_bytes());
        index_with_crc.extend_from_slice(&index_bytes);
        let index_to_write = index_with_crc;

        if let Err(e) = self.write_to_file(&index_to_write, self.offset) {
            self.poisoned = true;
            self.discard_tmp();
            return Err(e);
        }
        let index_write_len = u64::try_from(index_to_write.len())
            .map_err(|_| ContextraError::Storage("Index bytes length overflow".into()))?;
        self.offset += index_write_len;

        // SPECCED: Write the whole-SSTable Bloom filter
        let bloom_offset = self.offset;
        let bloom_hash = BloomHash::for_format(self.format_version);
        let mut bloom = BloomFilter::new(self.bloom_pairs.len(), 0.01).with_hash(bloom_hash);
        for pair in std::mem::take(&mut self.bloom_pairs) {
            bloom.insert_pair(pair);
        }
        let bloom_plain = bloom.to_bytes();
        let bloom_data =
            self.seal_section(crate::sealed_blob::BlobClass::SstBloom, &bloom_plain)?;

        // Add CRC to bloom
        let bloom_crc = crc32fast::hash(&bloom_data);
        let mut bloom_with_crc = Vec::with_capacity(4 + bloom_data.len());
        bloom_with_crc.extend_from_slice(&bloom_crc.to_le_bytes());
        bloom_with_crc.extend_from_slice(&bloom_data);
        let bloom_to_write = bloom_with_crc;

        if let Err(e) = self.write_to_file(&bloom_to_write, self.offset) {
            self.poisoned = true;
            self.discard_tmp();
            return Err(e);
        }
        let bloom_write_len = u64::try_from(bloom_to_write.len())
            .map_err(|_| ContextraError::Storage("Bloom bytes length overflow".into()))?;
        self.offset += bloom_write_len;

        if let Some(ov_seq) = self.max_seq_override {
            self.max_seq = self.max_seq.max(ov_seq);
        }
        if let Some(ov_tx) = self.max_tx_override {
            self.max_tx_id = self.max_tx_id.max(ov_tx);
        }

        // Trailer V4: [min_tx][max_tx][min_seq][max_seq][bloom_offset][index_offset][version][magic]
        // (54 B). V5 schiebt `bloom_hash_id: u8` vor die Version (55 B).
        let mut trailer = BytesMut::with_capacity(55);
        trailer.put_u64_le(self.min_tx_id);
        trailer.put_u64_le(self.max_tx_id);
        trailer.put_u64_le(self.min_seq);
        trailer.put_u64_le(self.max_seq);
        trailer.put_u64_le(bloom_offset);
        trailer.put_u64_le(index_offset);
        if self.format_version >= 5 {
            trailer.put_u8(bloom_hash.id());
        }
        trailer.put_u16_le(self.format_version);
        trailer.put_u32_le(SSTABLE_MAGIC_MFSX);

        if let Err(e) = self.write_to_file(&trailer, self.offset) {
            self.poisoned = true;
            self.discard_tmp();
            return Err(e);
        }
        self.offset += if self.format_version >= 5 {
            TRAILER_LEN_V5
        } else {
            TRAILER_LEN_V4
        };

        // 1. sync_all on written handle
        let file = self.file.as_mut().ok_or_else(|| {
            ContextraError::Storage("SstableBuilder file handle already closed".into())
        })?;
        if let Err(e) = file.sync_all() {
            self.poisoned = true;
            self.discard_tmp();
            return Err(ContextraError::Io(e));
        }

        let file_size = match file.len() {
            Ok(s) => s,
            Err(e) => {
                self.poisoned = true;
                self.discard_tmp();
                return Err(ContextraError::Io(e));
            }
        };

        // B-546: Versiegelte SSTable-Seiten aus dem Page Cache verdrängen, bevor der
        // Writer-FD geschlossen und anschließend über `O_DIRECT` gelesen wird.
        if let Err(e) = file.advise_dontneed(0, file_size) {
            tracing::debug!("fadvise(dontneed) after SSTable sync failed: {e}");
        }

        // Drop file handle before renaming (critical on Windows)
        drop(self.file.take());

        // 2. Atomic rename from tmp_path to path
        if let Err(e) = self.vfs.rename(&self.tmp_path, &self.path) {
            self.poisoned = true;
            self.discard_tmp();
            return Err(e);
        }

        // 3. sync_dir on parent directory
        let parent = crate::io_seam::parent_dir(&self.path);
        if let Err(e) = self.vfs.sync_dir(parent) {
            self.poisoned = true;
            // Failure on sync_dir after rename: fail-closed (INV-FSYNC-1, B-55c)
            return Err(crate::io_seam::wrap_replaced_sync_open(&self.path, e));
        }

        self.finished = true;

        if self.key_count == 0 {
            self.min_tx_id = 0;
            self.max_tx_id = 0;
            self.min_seq = 0;
            self.max_seq = 0;
        }

        Ok(SstableMetadata {
            first_key: self.first_key.clone().unwrap_or_default(),
            last_key: self.last_key.clone().unwrap_or_default(),
            file_size,
            min_tx_id: self.min_tx_id,
            max_tx_id: self.max_tx_id,
            min_seq: self.min_seq,
            max_seq: self.max_seq,
        })
    }
}

impl Drop for SstableBuilder {
    fn drop(&mut self) {
        if !self.finished {
            self.discard_tmp();
        }
    }
}
