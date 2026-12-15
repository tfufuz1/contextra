// FILE-CONTEXT
// ZWECK: Byte-Quelle einer Indexdatei — `pread` mit Block-Cache (Standard, D-174) oder
// Speicherabbildung (Feature `mmap`).
// INVARIANTEN: Bereichsprüfung vor jedem Zugriff; E/A-Fehler werden weitergereicht.

use std::fs::File;
use std::ops::Deref;
use std::sync::Arc;

use super::cache::{Block, BlockCache, BlockCacheStats, BLOCK_SIZE};
use crate::error::{Result, VectorError};

/// Puffergröße für die Prüfsumme über die ganze Datei (läuft am Cache vorbei).
const HASH_CHUNK: usize = 64 * 1024;

/// Gelesener Bereich: aus dem Mapping geliehen, Ausschnitt eines Blocks oder zusammengesetzt.
pub(crate) enum Bytes<'a> {
    #[cfg(feature = "mmap")]
    Mapped(&'a [u8]),
    Block {
        block: Arc<Block>,
        start: usize,
        end: usize,
    },
    Owned(
        zeroize::Zeroizing<Vec<u8>>,
        std::marker::PhantomData<&'a ()>,
    ),
}

impl Deref for Bytes<'_> {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            #[cfg(feature = "mmap")]
            Bytes::Mapped(slice) => slice,
            // Grenzen sind bei der Konstruktion geprüft.
            Bytes::Block { block, start, end } => block.get(*start..*end).unwrap_or_default(),
            Bytes::Owned(buf, _) => buf,
        }
    }
}

#[cfg(unix)]
fn read_exact_at(file: &File, buf: &mut [u8], offset: u64) -> std::io::Result<()> {
    std::os::unix::fs::FileExt::read_exact_at(file, buf, offset)
}

#[cfg(windows)]
fn read_exact_at(file: &File, mut buf: &mut [u8], mut offset: u64) -> std::io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        match file.seek_read(buf, offset) {
            Ok(0) => return Err(std::io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => {
                buf = std::mem::take(&mut buf).get_mut(n..).unwrap_or_default();
                offset = offset.saturating_add(crate::casting::to_u64(n));
            }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn read_exact_at(_file: &File, _buf: &mut [u8], _offset: u64) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

/// Datei, die über `pread` und den Block-Cache gelesen wird.
pub(crate) struct PagedFile {
    file: File,
    len: usize,
    cache: BlockCache,
}

impl PagedFile {
    fn io_error(offset: usize, e: &std::io::Error) -> VectorError {
        VectorError::Io(format!("HNSW pread at offset {offset} failed: {e}"))
    }

    fn block(&self, number: usize) -> Result<Arc<Block>> {
        let offset = number.saturating_mul(BLOCK_SIZE);
        let want = BLOCK_SIZE.min(self.len.saturating_sub(offset));
        self.cache.get_or_load(crate::casting::to_u64(number), || {
            let mut buf = vec![0u8; want];
            read_exact_at(&self.file, &mut buf, crate::casting::to_u64(offset))
                .map_err(|e| Self::io_error(offset, &e))?;
            Ok(buf)
        })
    }

    fn read(&self, offset: usize, end: usize) -> Result<Bytes<'_>> {
        let first = offset / BLOCK_SIZE;
        let start = offset % BLOCK_SIZE;
        let len = end.saturating_sub(offset);
        if len <= BLOCK_SIZE.saturating_sub(start) {
            if len == 0 {
                return Ok(Bytes::Owned(Default::default(), Default::default()));
            }
            let block = self.block(first)?;
            return Ok(Bytes::Block {
                block,
                start,
                end: start.saturating_add(len),
            });
        }
        let mut out = zeroize::Zeroizing::new(Vec::with_capacity(len));
        let mut number = first;
        let mut skip = start;
        while out.len() < len {
            let block = self.block(number)?;
            let part = block.get(skip..).unwrap_or_default();
            let take = part.len().min(len - out.len());
            if take == 0 {
                return Err(VectorError::Io("HNSW block shorter than expected".into()));
            }
            out.extend_from_slice(part.get(..take).unwrap_or_default());
            number = number.saturating_add(1);
            skip = 0;
        }
        Ok(Bytes::Owned(out, Default::default()))
    }
}

/// Lesequelle einer geöffneten Indexdatei.
pub(crate) enum ByteSource {
    #[cfg(feature = "mmap")]
    Mapped(contextra_sys::ReadOnlyMap),
    Paged(PagedFile),
}

impl ByteSource {
    /// `pread`-Quelle mit eigenem Block-Cache.
    pub(crate) fn paged(file: File, cache_budget_bytes: usize) -> Result<Self> {
        let len = crate::casting::u64_to_usize(file.metadata()?.len())?;
        Ok(Self::Paged(PagedFile {
            file,
            len,
            cache: BlockCache::new(cache_budget_bytes),
        }))
    }

    /// Speicherabbildung über `contextra-sys`.
    #[cfg(feature = "mmap")]
    pub(crate) fn mapped(file: &File) -> Result<Self> {
        contextra_sys::mmap_readonly(file)
            .map(Self::Mapped)
            .map_err(|e| VectorError::Io(format!("Failed to mmap HNSW: {e}")))
    }

    pub(crate) fn len(&self) -> usize {
        match self {
            #[cfg(feature = "mmap")]
            Self::Mapped(map) => map.len(),
            Self::Paged(paged) => paged.len,
        }
    }

    /// Liest `len` Bytes ab `offset`. `Ok(None)`, wenn der Bereich nicht in der Datei liegt.
    pub(crate) fn read(&self, offset: usize, len: usize) -> Result<Option<Bytes<'_>>> {
        let Some(end) = offset.checked_add(len).filter(|end| *end <= self.len()) else {
            return Ok(None);
        };
        match self {
            #[cfg(feature = "mmap")]
            Self::Mapped(map) => Ok(map.get(offset..end).map(Bytes::Mapped)),
            Self::Paged(paged) => paged.read(offset, end).map(Some),
        }
    }

    /// BLAKE3 über die ersten `len` Bytes, ohne den Block-Cache zu belegen.
    pub(crate) fn hash_prefix(&self, len: usize) -> Result<blake3::Hash> {
        match self {
            #[cfg(feature = "mmap")]
            Self::Mapped(map) => map
                .get(..len)
                .map(blake3::hash)
                .ok_or_else(|| VectorError::Io("HNSW payload out of bounds".into())),
            Self::Paged(paged) => {
                let mut hasher = blake3::Hasher::new();
                let mut buf = zeroize::Zeroizing::new(vec![0u8; HASH_CHUNK]);
                let mut offset = 0usize;
                while offset < len {
                    let take = HASH_CHUNK.min(len - offset);
                    let chunk = buf.get_mut(..take).unwrap_or_default();
                    read_exact_at(&paged.file, chunk, crate::casting::to_u64(offset))
                        .map_err(|e| PagedFile::io_error(offset, &e))?;
                    hasher.update(chunk);
                    offset = offset.saturating_add(take);
                }
                Ok(hasher.finalize())
            }
        }
    }

    /// Zähler des Block-Cache; `None` bei Speicherabbildung.
    pub(crate) fn cache_stats(&self) -> Option<BlockCacheStats> {
        match self {
            #[cfg(feature = "mmap")]
            Self::Mapped(_) => None,
            Self::Paged(paged) => Some(paged.cache.stats()),
        }
    }
}
