//! Plattenlayout der Textschicht: Festbreiten Little-Endian, Längen als `u64`.
//!
//! Byte-identisch zum früheren `bincode`-1.3-Format (`store_format = 7`, `D-175`), damit
//! bestehende Indizes lesbar bleiben. Längenfelder gelten als nicht vertrauenswürdig: Es wird
//! nie mehr reserviert, als Bytes vorliegen, und überzählige Bytes sind ein Fehler.

#[cfg(feature = "types-compat")]
use crate::inverted::TextIndexMetadata;
use crate::posting_list::{Posting, PostingBlockInfo};

/// Beschädigte oder abgeschnittene Daten.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub(crate) enum WireError {
    /// Weniger Bytes als das Layout verlangt.
    #[error("Daten abgeschnitten")]
    Truncated,
    /// Bytes hinter dem letzten Feld.
    #[error("überzählige Bytes")]
    Trailing,
    /// Term ist kein UTF-8.
    #[cfg(feature = "types-compat")]
    #[error("ungültiges UTF-8")]
    Utf8,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn array<const N: usize>(&mut self) -> Result<[u8; N], WireError> {
        let (head, rest) = self
            .0
            .split_first_chunk::<N>()
            .ok_or(WireError::Truncated)?;
        self.0 = rest;
        Ok(*head)
    }

    fn u32(&mut self) -> Result<u32, WireError> {
        self.array().map(u32::from_le_bytes)
    }

    fn u64(&mut self) -> Result<u64, WireError> {
        self.array().map(u64::from_le_bytes)
    }

    #[cfg(feature = "types-compat")]
    fn bytes(&mut self) -> Result<&'a [u8], WireError> {
        let len = usize::try_from(self.u64()?).map_err(|_| WireError::Truncated)?;
        let (head, rest) = self.0.split_at_checked(len).ok_or(WireError::Truncated)?;
        self.0 = rest;
        Ok(head)
    }

    /// Liest `u64`-Anzahl und so viele Elemente. Die Liste wächst nur mit gelesenen Daten.
    fn list<T>(
        &mut self,
        mut item: impl FnMut(&mut Self) -> Result<T, WireError>,
    ) -> Result<Vec<T>, WireError> {
        let count = self.u64()?;
        let mut out = Vec::new();
        for _ in 0..count {
            out.push(item(self)?);
        }
        Ok(out)
    }

    fn finish<T>(self, value: T) -> Result<T, WireError> {
        if self.0.is_empty() {
            Ok(value)
        } else {
            Err(WireError::Trailing)
        }
    }
}

#[cfg(feature = "types-compat")]
fn put_len(out: &mut Vec<u8>, len: usize) {
    out.extend_from_slice(&(len as u64).to_le_bytes());
}

/// Terme eines Dokuments (Vorwärtsindex `fw:`).
#[cfg(feature = "types-compat")]
pub(crate) fn encode_terms(terms: &[impl AsRef<str>]) -> Vec<u8> {
    let mut out = Vec::new();
    put_len(&mut out, terms.len());
    for term in terms.iter().map(AsRef::as_ref) {
        put_len(&mut out, term.len());
        out.extend_from_slice(term.as_bytes());
    }
    out
}

#[cfg(feature = "types-compat")]
pub(crate) fn decode_terms(bytes: &[u8]) -> Result<Vec<String>, WireError> {
    let mut reader = Reader(bytes);
    let terms = reader.list(|r| {
        std::str::from_utf8(r.bytes()?)
            .map(str::to_owned)
            .map_err(|_| WireError::Utf8)
    })?;
    reader.finish(terms)
}

/// Index-Statistik (`meta:stats`).
#[cfg(feature = "types-compat")]
pub(crate) fn encode_metadata(meta: &TextIndexMetadata) -> Vec<u8> {
    [meta.total_docs, meta.total_tokens, meta.avg_doc_len_x1000]
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .collect()
}

#[cfg(feature = "types-compat")]
pub(crate) fn decode_metadata(bytes: &[u8]) -> Result<TextIndexMetadata, WireError> {
    let mut reader = Reader(bytes);
    let meta = TextIndexMetadata {
        total_docs: reader.u64()?,
        total_tokens: reader.u64()?,
        avg_doc_len_x1000: reader.u64()?,
    };
    reader.finish(meta)
}

/// Posting-Liste im Altformat V1; wird nur noch gelesen.
pub(crate) fn decode_posting_list_v1(
    bytes: &[u8],
) -> Result<(Vec<Posting>, Vec<PostingBlockInfo>), WireError> {
    let mut reader = Reader(bytes);
    let postings = reader.list(|r| {
        Ok(Posting {
            doc_id: r.u64()?,
            tf: r.u32()?,
            doc_len: r.u32()?,
        })
    })?;
    let blocks = reader.list(|r| {
        Ok(PostingBlockInfo {
            max_doc_id: r.u64()?,
            max_tf: r.u32()?,
            min_doc_len: r.u32()?,
        })
    })?;
    reader.finish((postings, blocks))
}

#[cfg(all(test, feature = "types-compat"))]
mod tests {
    use super::*;

    fn le(values: &[u64]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    /// Golden-Bytes des früheren `bincode`-Formats.
    fn golden_terms() -> Vec<u8> {
        let mut bytes = le(&[2, 3]);
        bytes.extend_from_slice(b"abc");
        bytes.extend(le(&[3]));
        bytes.extend_from_slice("€".as_bytes());
        bytes
    }

    fn golden_posting_list() -> Vec<u8> {
        // 1 Posting (doc 10, tf 2, len 100), 1 Block (max_doc 10, max_tf 2, min_len 100)
        let pair = 2u64 | (100u64 << 32);
        le(&[1, 10, pair, 1, 10, pair])
    }

    #[test]
    fn golden_bytes_bleiben_lesbar_und_stabil() -> Result<(), WireError> {
        let terms = vec!["abc".to_string(), "€".to_string()];
        assert_eq!(encode_terms(&terms), golden_terms());
        assert_eq!(decode_terms(&golden_terms()), Ok(terms));

        let meta = TextIndexMetadata {
            total_docs: 1,
            total_tokens: 7,
            avg_doc_len_x1000: 7000,
        };
        assert_eq!(encode_metadata(&meta), le(&[1, 7, 7000]));
        let back = decode_metadata(&le(&[1, 7, 7000]))?;
        assert_eq!(
            (back.total_docs, back.total_tokens, back.avg_doc_len_x1000),
            (1, 7, 7000)
        );

        let (postings, blocks) = decode_posting_list_v1(&golden_posting_list())?;
        assert_eq!(postings.len(), 1);
        assert_eq!(blocks.first().map(|b| b.min_doc_len), Some(100));
        Ok(())
    }

    #[test]
    fn beschaedigte_daten_sind_fehler() {
        for bytes in [golden_terms(), golden_posting_list()] {
            for cut in 0..bytes.len() {
                let short = bytes.get(..cut).unwrap_or_default();
                assert!(decode_terms(short).is_err() || decode_posting_list_v1(short).is_err());
            }
        }
        let mut long = golden_terms();
        long.push(0);
        assert_eq!(decode_terms(&long), Err(WireError::Trailing));
        // Riesige Längenfelder dürfen nichts vorab reservieren.
        assert_eq!(decode_terms(&le(&[u64::MAX])), Err(WireError::Truncated));
        assert_eq!(decode_terms(&le(&[1, u64::MAX])), Err(WireError::Truncated));
        assert!(decode_posting_list_v1(&le(&[u64::MAX])).is_err());
        assert!(decode_metadata(&le(&[1, 2])).is_err());
    }
}
