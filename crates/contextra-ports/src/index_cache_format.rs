//! Kopf und Prüfungen für die Nutzlast eines [`IndexCache`](crate::IndexCache) (`B-43e`,
//! `D-211` Nr. 4). Die Codecs von `contextra-vector` und `contextra-text` bauen darauf auf.
//!
//! Der Cache ist ersetzbar und nie Wahrheit: Jede Abweichung ist ein [`CacheMiss`] mit Grund,
//! der Aufrufer baut dann aus dem Store neu. Die Prüfsumme erkennt Beschädigung, keine
//! Manipulation; Verschlüsselung und Authentisierung sind Sache der Umsetzung des Ports.
//!
//! Layout (Little Endian): Magic 8, Version `u32`, Kind `u16`, Null `u16`, `covered_seq` `u64`,
//! Fingerabdruck 32, Rumpflänge `u64`, `BLAKE3(Kopf[0..64] ‖ Rumpf)` 32, Rumpf.

use crate::IndexCacheMeta;

const MAGIC: [u8; 8] = *b"CTXICPL1";
const VERSION: u32 = 1;
const DIGEST_AT: usize = 64;

/// Länge des Kopfes vor dem Rumpf.
pub const INDEX_CACHE_HEADER_LEN: usize = 96;

/// Größte Nutzlast samt Kopf, die geschrieben oder gelesen wird.
pub const MAX_INDEX_CACHE_BYTES: usize = 256 * 1024 * 1024;

/// Art des gespeicherten Index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum IndexCacheKind {
    /// Textsegment.
    Text = 4,
    /// Vektorsegmente (SQ8 und Graph).
    Vector = 5,
}

/// Grund, aus dem ein Cache nicht verwendet (oder nicht geschrieben) wird.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CacheMiss {
    /// Über [`MAX_INDEX_CACHE_BYTES`].
    #[error("Index-Cache ist größer als die Obergrenze")]
    TooLarge,
    /// Kürzer als Kopf oder angekündigter Inhalt.
    #[error("Index-Cache ist abgeschnitten")]
    Truncated,
    /// Keine Cache-Nutzlast.
    #[error("Index-Cache: falsche Magic")]
    Magic,
    /// Fremde Formatversion.
    #[error("Index-Cache: unbekannte Formatversion")]
    Version,
    /// Cache einer anderen Indexart.
    #[error("Index-Cache: andere Indexart")]
    Kind,
    /// Anderer Datenstand als erwartet.
    #[error("Index-Cache: Datenstand {found} statt {expected}")]
    Stale {
        /// Im Cache vermerkter Stand.
        found: u64,
        /// Vom Aufrufer erwarteter Stand.
        expected: u64,
    },
    /// Andere erzeugende Konfiguration.
    #[error("Index-Cache: anderer Fingerabdruck")]
    Fingerprint,
    /// Längenfeld passt nicht zur Datei.
    #[error("Index-Cache: Länge passt nicht")]
    Length,
    /// Inhalt beschädigt.
    #[error("Index-Cache: Prüfsumme falsch")]
    Digest,
    /// Parameter wie Dimension oder Metrik weichen ab.
    #[error("Index-Cache: Parameter weicht ab ({0})")]
    Params(&'static str),
    /// Inhalt ist in sich widersprüchlich.
    #[error("Index-Cache: ungültiger Inhalt ({0})")]
    Corrupt(&'static str),
}

fn digest(head: &[u8], body: &[u8]) -> blake3::Hash {
    let mut hasher = blake3::Hasher::new();
    hasher.update(head);
    hasher.update(body);
    hasher.finalize()
}

/// Versieht `body` mit dem Kopf. `meta` nennt den Datenstand, den der Rumpf abbildet.
///
/// # Errors
/// [`CacheMiss::TooLarge`] über [`MAX_INDEX_CACHE_BYTES`].
pub fn seal_index_cache(
    kind: IndexCacheKind,
    meta: &IndexCacheMeta,
    body: &[u8],
) -> Result<Vec<u8>, CacheMiss> {
    let total = body.len().saturating_add(INDEX_CACHE_HEADER_LEN);
    if total > MAX_INDEX_CACHE_BYTES {
        return Err(CacheMiss::TooLarge);
    }
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&(kind as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&meta.covered_seq.as_u64().to_le_bytes());
    out.extend_from_slice(&meta.fingerprint);
    out.extend_from_slice(&(body.len() as u64).to_le_bytes());
    let hash = digest(&out, body);
    out.extend_from_slice(hash.as_bytes());
    out.extend_from_slice(body);
    Ok(out)
}

/// Prüft Kopf und Prüfsumme gegen die Erwartung und liefert den Rumpf.
///
/// Der Datenstand muss exakt stimmen: Ein älterer Cache kennte spätere Löschungen nicht.
///
/// # Errors
/// [`CacheMiss`] mit dem ersten festgestellten Grund.
pub fn open_index_cache<'a>(
    kind: IndexCacheKind,
    expected: &IndexCacheMeta,
    bytes: &'a [u8],
) -> Result<&'a [u8], CacheMiss> {
    if bytes.len() > MAX_INDEX_CACHE_BYTES {
        return Err(CacheMiss::TooLarge);
    }
    let mut head = CacheReader::new(bytes);
    if head.take(MAGIC.len())? != MAGIC {
        return Err(CacheMiss::Magic);
    }
    if head.u32()? != VERSION {
        return Err(CacheMiss::Version);
    }
    let found_kind = head.u16()?;
    let reserved = head.u16()?;
    let found_seq = head.u64()?;
    let fingerprint = head.take(32)?;
    let body_len = head.u64()?;
    let stored = head.take(32)?;
    let body = head.rest();
    if body_len != body.len() as u64 {
        return Err(if body_len > body.len() as u64 {
            CacheMiss::Truncated
        } else {
            CacheMiss::Length
        });
    }
    let prefix = bytes.get(..DIGEST_AT).ok_or(CacheMiss::Truncated)?;
    if digest(prefix, body).as_bytes().as_slice() != stored {
        return Err(CacheMiss::Digest);
    }
    if found_kind != kind as u16 {
        return Err(CacheMiss::Kind);
    }
    if reserved != 0 {
        return Err(CacheMiss::Corrupt("reserviertes Feld"));
    }
    if found_seq != expected.covered_seq.as_u64() {
        return Err(CacheMiss::Stale {
            found: found_seq,
            expected: expected.covered_seq.as_u64(),
        });
    }
    if fingerprint != expected.fingerprint {
        return Err(CacheMiss::Fingerprint);
    }
    Ok(body)
}

/// Panikfreier Leser für Rümpfe. Zähler aus den Daten gehen vor jeder Schleife und
/// Allokation durch [`CacheReader::count`].
#[derive(Debug)]
pub struct CacheReader<'a> {
    rest: &'a [u8],
}

impl<'a> CacheReader<'a> {
    /// Leser am Anfang von `bytes`.
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { rest: bytes }
    }

    /// Die nächsten `n` Bytes.
    ///
    /// # Errors
    /// [`CacheMiss::Truncated`].
    pub fn take(&mut self, n: usize) -> Result<&'a [u8], CacheMiss> {
        let (head, rest) = self.rest.split_at_checked(n).ok_or(CacheMiss::Truncated)?;
        self.rest = rest;
        Ok(head)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], CacheMiss> {
        let (head, rest) = self
            .rest
            .split_first_chunk::<N>()
            .ok_or(CacheMiss::Truncated)?;
        self.rest = rest;
        Ok(*head)
    }

    /// Ein Byte.
    ///
    /// # Errors
    /// [`CacheMiss::Truncated`].
    pub fn u8(&mut self) -> Result<u8, CacheMiss> {
        Ok(u8::from_le_bytes(self.array()?))
    }

    /// `u16`, Little Endian.
    ///
    /// # Errors
    /// [`CacheMiss::Truncated`].
    pub fn u16(&mut self) -> Result<u16, CacheMiss> {
        Ok(u16::from_le_bytes(self.array()?))
    }

    /// `u32`, Little Endian.
    ///
    /// # Errors
    /// [`CacheMiss::Truncated`].
    pub fn u32(&mut self) -> Result<u32, CacheMiss> {
        Ok(u32::from_le_bytes(self.array()?))
    }

    /// `u64`, Little Endian.
    ///
    /// # Errors
    /// [`CacheMiss::Truncated`].
    pub fn u64(&mut self) -> Result<u64, CacheMiss> {
        Ok(u64::from_le_bytes(self.array()?))
    }

    /// Ein `u32`-Zähler für Einträge von mindestens `min_entry_bytes`: Mehr, als in den Rest
    /// passen, wird abgewiesen.
    ///
    /// # Errors
    /// [`CacheMiss::Truncated`].
    pub fn count(&mut self, min_entry_bytes: usize) -> Result<usize, CacheMiss> {
        let n = usize::try_from(self.u32()?).map_err(|_| CacheMiss::Truncated)?;
        match n.checked_mul(min_entry_bytes.max(1)) {
            Some(need) if need <= self.rest.len() => Ok(n),
            _ => Err(CacheMiss::Truncated),
        }
    }

    /// Alles Ungelesene.
    pub fn rest(&self) -> &'a [u8] {
        self.rest
    }

    /// Weist ungelesene Bytes ab.
    ///
    /// # Errors
    /// [`CacheMiss::Length`].
    pub fn finish(self) -> Result<(), CacheMiss> {
        if self.rest.is_empty() {
            Ok(())
        } else {
            Err(CacheMiss::Length)
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use contextra_types::CommitSeq;

    use super::*;

    const KIND: IndexCacheKind = IndexCacheKind::Text;

    fn meta(seq: u64) -> IndexCacheMeta {
        IndexCacheMeta {
            covered_seq: CommitSeq::from_wire(seq),
            fingerprint: [7; 32],
        }
    }

    fn sealed() -> Vec<u8> {
        seal_index_cache(KIND, &meta(9), b"rumpf").unwrap()
    }

    /// Ändert ein Kopffeld und rechnet die Prüfsumme neu, damit die Feldprüfung greift.
    fn resealed(at: usize, byte: u8) -> Vec<u8> {
        let mut bytes = sealed();
        bytes[at] = byte;
        let hash = digest(&bytes[..DIGEST_AT], &bytes[INDEX_CACHE_HEADER_LEN..]);
        bytes[DIGEST_AT..INDEX_CACHE_HEADER_LEN].copy_from_slice(hash.as_bytes());
        bytes
    }

    fn open(bytes: &[u8]) -> Result<&[u8], CacheMiss> {
        open_index_cache(KIND, &meta(9), bytes)
    }

    #[test]
    fn rundlauf_und_jeder_grund() {
        assert_eq!(open(&sealed()).unwrap(), b"rumpf");
        assert_eq!(open(&resealed(0, 0)), Err(CacheMiss::Magic));
        assert_eq!(open(&resealed(8, 2)), Err(CacheMiss::Version));
        assert_eq!(open(&resealed(12, 5)), Err(CacheMiss::Kind));
        assert!(matches!(open(&resealed(14, 1)), Err(CacheMiss::Corrupt(_))));
        assert_eq!(
            open(&resealed(16, 8)),
            Err(CacheMiss::Stale {
                found: 8,
                expected: 9
            })
        );
        assert_eq!(open(&resealed(24, 0)), Err(CacheMiss::Fingerprint));
        let mut longer = sealed();
        longer.push(0);
        assert_eq!(open(&longer), Err(CacheMiss::Length));
        let mut flipped = sealed();
        *flipped.last_mut().unwrap() ^= 1;
        assert_eq!(open(&flipped), Err(CacheMiss::Digest));
    }

    #[test]
    fn jedes_bit_und_jede_kuerzung() {
        let good = sealed();
        for bit in 0..good.len() * 8 {
            let mut bad = good.clone();
            bad[bit / 8] ^= 1 << (bit % 8);
            assert!(open(&bad).is_err(), "Bit {bit}");
        }
        for cut in 0..good.len() {
            assert!(open(&good[..cut]).is_err(), "Länge {cut}");
        }
    }

    #[test]
    fn groessenbomben() {
        let huge = vec![0u8; MAX_INDEX_CACHE_BYTES + 1];
        assert_eq!(open(&huge), Err(CacheMiss::TooLarge));
        assert_eq!(
            seal_index_cache(KIND, &meta(9), &huge),
            Err(CacheMiss::TooLarge)
        );
        let mut bomb = sealed();
        bomb[56..64].copy_from_slice(&u64::MAX.to_le_bytes());
        assert_eq!(open(&bomb), Err(CacheMiss::Truncated));
        // Zehn angekündigte Einträge, kein Byte dafür; und ein überlaufendes Produkt.
        for (n, size) in [(10u32, 8), (u32::MAX, usize::MAX)] {
            let counted = n.to_le_bytes();
            assert_eq!(
                CacheReader::new(&counted).count(size),
                Err(CacheMiss::Truncated)
            );
        }
    }

    proptest::proptest! {
        #[test]
        fn zufallsbytes_sind_nie_ein_treffer(bytes in proptest::collection::vec(proptest::num::u8::ANY, 0..256)) {
            proptest::prop_assert!(open(&bytes).is_err());
        }
    }
}
