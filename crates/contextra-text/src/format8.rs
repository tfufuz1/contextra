//! Versionierter Codec der Textschicht für `store_format = 8` (B-03, `D-175`).
//!
//! **Noch nicht verdrahtet.** Geschrieben und gelesen wird weiter das Format 7; die
//! Umschaltung gehört zum gebündelten Format-8-Schnitt zusammen mit dem Store.
//!
//! # Layout
//!
//! | Feld | Bytes |
//! |---|---|
//! | Magic `CTXT` | 4 |
//! | Codec-Version (`1`) | 1 |
//! | Art (`1` Terme, `2` Statistik, `3` Posting-Liste) | 1 |
//! | Nutzlast | variabel |
//! | CRC-32 (IEEE) über alles davor, Little-Endian | 4 |
//!
//! Nutzlasten: Terme = Anzahl, dann je Term Länge und UTF-8; Längen und Anzahl als minimal
//! kodierte LEB128-Varints. Statistik = `total_docs`, `total_tokens`, `avg_doc_len_x1000` als
//! `u64` Little-Endian. Posting-Liste = [`PostingList::encode_compact`].
//!
//! Jede Abweichung ist ein Fehler. Längenfelder gelten als nicht vertrauenswürdig: Es wird nie
//! mehr reserviert, als Bytes vorliegen.

use crate::error::{Result, TextError};
use crate::inverted::TextIndexMetadata;
use crate::posting_list::{PostingList, POSTING_LIST_V2_MAGIC};

const MAGIC: &[u8; 4] = b"CTXT";
const VERSION: u8 = 1;
const KIND_TERMS: u8 = 1;
const KIND_METADATA: u8 = 2;
const KIND_POSTINGS: u8 = 3;

const TRUNCATED: TextError = TextError::Corrupt("Daten abgeschnitten");

/// Bitweise CRC-32 (IEEE 802.3). Die Werte sind kurz, eine Tabelle lohnt nicht.
fn crc32(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |crc, &byte| {
        (0..8).fold(crc ^ u32::from(byte), |c, _| {
            (c >> 1) ^ (0xEDB8_8320 & (c & 1).wrapping_neg())
        })
    })
}

fn frame(kind: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len().saturating_add(10));
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&[VERSION, kind]);
    out.extend_from_slice(payload);
    let crc = crc32(&out);
    out.extend_from_slice(&crc.to_le_bytes());
    out
}

fn unframe(kind: u8, bytes: &[u8]) -> Result<&[u8]> {
    let (body, crc) = bytes.split_last_chunk::<4>().ok_or(TRUNCATED)?;
    let (magic, rest) = body.split_first_chunk::<4>().ok_or(TRUNCATED)?;
    let (&[version, found], payload) = rest.split_first_chunk::<2>().ok_or(TRUNCATED)?;
    if magic != MAGIC {
        return Err(TextError::Corrupt("falsches Magic"));
    }
    if crc32(body) != u32::from_le_bytes(*crc) {
        return Err(TextError::Corrupt("CRC-32 stimmt nicht"));
    }
    if version != VERSION {
        return Err(TextError::Corrupt("unbekannte Codec-Version"));
    }
    if found != kind {
        return Err(TextError::Corrupt("falsche Satzart"));
    }
    Ok(payload)
}

fn put_varint(out: &mut Vec<u8>, mut value: u64) {
    while value >= 0x80 {
        let [low, ..] = value.to_le_bytes();
        out.push(low | 0x80);
        value >>= 7;
    }
    let [low, ..] = value.to_le_bytes();
    out.push(low);
}

fn take_varint(input: &mut &[u8]) -> Result<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let (&byte, rest) = input.split_first().ok_or(TRUNCATED)?;
        *input = rest;
        let part = u64::from(byte & 0x7F);
        if shift == 63 && part > 1 {
            break;
        }
        value |= part << shift;
        if byte & 0x80 == 0 {
            if byte == 0 && shift > 0 {
                return Err(TextError::Corrupt("Varint nicht minimal"));
            }
            return Ok(value);
        }
    }
    Err(TextError::Corrupt("Varint läuft über"))
}

/// Kodiert die Terme eines Dokuments (Vorwärtsindex `fw:`).
pub fn encode_terms(terms: &[impl AsRef<str>]) -> Vec<u8> {
    let mut payload = Vec::new();
    put_varint(&mut payload, terms.len() as u64);
    for term in terms.iter().map(AsRef::as_ref) {
        put_varint(&mut payload, term.len() as u64);
        payload.extend_from_slice(term.as_bytes());
    }
    frame(KIND_TERMS, &payload)
}

/// Dekodiert [`encode_terms`].
///
/// # Errors
/// [`TextError::Corrupt`] bei jeder Abweichung vom Layout.
pub fn decode_terms(bytes: &[u8]) -> Result<Vec<String>> {
    let mut input = unframe(KIND_TERMS, bytes)?;
    let count = take_varint(&mut input)?;
    let mut terms = Vec::new();
    for _ in 0..count {
        let len = usize::try_from(take_varint(&mut input)?).map_err(|_| TRUNCATED)?;
        let (term, rest) = input.split_at_checked(len).ok_or(TRUNCATED)?;
        input = rest;
        let term =
            std::str::from_utf8(term).map_err(|_| TextError::Corrupt("Term ist kein UTF-8"))?;
        terms.push(term.to_owned());
    }
    if !input.is_empty() {
        return Err(TextError::Corrupt("überzählige Bytes"));
    }
    Ok(terms)
}

/// Kodiert die Index-Statistik (`meta:stats`).
pub fn encode_metadata(meta: &TextIndexMetadata) -> Vec<u8> {
    let payload: Vec<u8> = [meta.total_docs, meta.total_tokens, meta.avg_doc_len_x1000]
        .into_iter()
        .flat_map(u64::to_le_bytes)
        .collect();
    frame(KIND_METADATA, &payload)
}

/// Dekodiert [`encode_metadata`].
///
/// # Errors
/// [`TextError::Corrupt`] bei jeder Abweichung vom Layout.
pub fn decode_metadata(bytes: &[u8]) -> Result<TextIndexMetadata> {
    let payload = unframe(KIND_METADATA, bytes)?;
    let wrong_len = TextError::Corrupt("Statistik hat falsche Länge");
    let (&[docs, tokens, avg], []) = payload.as_chunks::<8>() else {
        return Err(wrong_len);
    };
    Ok(TextIndexMetadata {
        total_docs: u64::from_le_bytes(docs),
        total_tokens: u64::from_le_bytes(tokens),
        avg_doc_len_x1000: u64::from_le_bytes(avg),
    })
}

/// Kodiert eine Posting-Liste.
///
/// # Errors
/// [`TextError::Corrupt`], wenn die Liste nicht nach Dokument-ID sortiert ist.
pub fn encode_postings(list: &PostingList) -> Result<Vec<u8>> {
    let payload = list
        .encode_compact()
        .map_err(|_| TextError::Corrupt("Posting-Liste unsortiert"))?;
    Ok(frame(KIND_POSTINGS, &payload))
}

/// Dekodiert [`encode_postings`].
///
/// # Errors
/// [`TextError::Corrupt`] bei jeder Abweichung vom Layout; das Altformat V1 wird abgelehnt.
pub fn decode_postings(bytes: &[u8]) -> Result<PostingList> {
    let payload = unframe(KIND_POSTINGS, bytes)?;
    if !payload.starts_with(POSTING_LIST_V2_MAGIC) {
        return Err(TextError::Corrupt("Posting-Liste ohne V2-Magic"));
    }
    PostingList::decode_compact(payload).map_err(|_| TextError::Corrupt("Posting-Liste beschädigt"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::posting_list::Posting;
    use contextra_types::DocId;
    use proptest::prelude::*;

    const GOLDEN_TERMS: &[u8] = &[
        0x43, 0x54, 0x58, 0x54, 0x01, 0x01, 0x02, 0x03, 0x61, 0x62, 0x63, 0x03, 0xe2, 0x82, 0xac,
        0x26, 0x12, 0x5a, 0x08,
    ];
    const GOLDEN_METADATA: &[u8] = &[
        0x43, 0x54, 0x58, 0x54, 0x01, 0x02, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x07,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x58, 0x1b, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x45, 0x14, 0xd7, 0xf5,
    ];

    /// Alle drei Dekoder; ein Satz darf höchstens von einem angenommen werden.
    fn angenommen(bytes: &[u8]) -> usize {
        usize::from(decode_terms(bytes).is_ok())
            + usize::from(decode_metadata(bytes).is_ok())
            + usize::from(decode_postings(bytes).is_ok())
    }

    fn beispiele() -> Vec<Vec<u8>> {
        let list = PostingList::new(vec![
            Posting::new(DocId::new(10), 2, 100),
            Posting::new(DocId::new(u64::MAX), 1, 3),
        ]);
        vec![
            GOLDEN_TERMS.to_vec(),
            GOLDEN_METADATA.to_vec(),
            encode_postings(&list).expect("sortiert"),
        ]
    }

    #[test]
    fn crc32_prüfwert() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn golden_bytes_sind_stabil() {
        assert_eq!(encode_terms(&["abc", "€"]), GOLDEN_TERMS);
        assert_eq!(decode_terms(GOLDEN_TERMS).expect("golden"), ["abc", "€"]);
        let meta = TextIndexMetadata {
            total_docs: 1,
            total_tokens: 7,
            avg_doc_len_x1000: 7000,
        };
        assert_eq!(encode_metadata(&meta), GOLDEN_METADATA);
        let back = decode_metadata(GOLDEN_METADATA).expect("golden");
        assert_eq!(
            (back.total_docs, back.total_tokens, back.avg_doc_len_x1000),
            (1, 7, 7000)
        );
    }

    #[test]
    fn abgeschnitten_und_verfälscht_ist_fehler() {
        for bytes in beispiele() {
            assert_eq!(angenommen(&bytes), 1);
            for cut in 0..bytes.len() {
                assert_eq!(angenommen(bytes.get(..cut).unwrap_or_default()), 0);
            }
            for bit in 0..bytes.len() * 8 {
                let mut bad = bytes.clone();
                if let Some(b) = bad.get_mut(bit / 8) {
                    *b ^= 1 << (bit % 8);
                }
                assert_eq!(angenommen(&bad), 0, "Bit {bit}");
            }
        }
    }

    #[test]
    fn gültige_crc_schützt_nicht_vor_unsinn() {
        let riesig = |kind, payload: &[u8]| angenommen(&frame(kind, payload));
        let mut max = Vec::new();
        put_varint(&mut max, u64::MAX);
        // Riesige Längen reservieren nichts vorab.
        assert_eq!(riesig(KIND_TERMS, &max), 0);
        assert_eq!(riesig(KIND_TERMS, &[&[1], max.as_slice()].concat()), 0);
        // Nicht minimal, übergelaufen, überzählig, kein UTF-8.
        assert_eq!(riesig(KIND_TERMS, &[0x80, 0x00]), 0);
        assert_eq!(riesig(KIND_TERMS, &[0xFF; 11]), 0);
        assert_eq!(riesig(KIND_TERMS, &[0, 0]), 0);
        assert_eq!(riesig(KIND_TERMS, &[1, 1, 0xFF]), 0);
        assert_eq!(riesig(KIND_METADATA, &[0; 23]), 0);
        assert_eq!(riesig(KIND_METADATA, &[0; 32]), 0);
        assert_eq!(riesig(KIND_POSTINGS, &[0; 40]), 0);
    }

    proptest! {
        #[test]
        fn terme_roundtrip(terms in proptest::collection::vec(".{0,40}", 0..50)) {
            prop_assert_eq!(decode_terms(&encode_terms(&terms)).expect("roundtrip"), terms);
        }

        #[test]
        fn statistik_roundtrip(docs: u64, tokens: u64, avg: u64) {
            let meta = TextIndexMetadata {
                total_docs: docs,
                total_tokens: tokens,
                avg_doc_len_x1000: avg,
            };
            let m = decode_metadata(&encode_metadata(&meta)).expect("roundtrip");
            prop_assert_eq!(
                (m.total_docs, m.total_tokens, m.avg_doc_len_x1000),
                (docs, tokens, avg)
            );
        }

        #[test]
        fn postings_roundtrip(
            docs in proptest::collection::btree_map(any::<u64>(), (any::<u32>(), any::<u32>()), 0..300)
        ) {
            let list = PostingList::new(
                docs.iter()
                    .map(|(&id, &(tf, len))| Posting::new(DocId::new(id), tf, len))
                    .collect(),
            );
            let bytes = encode_postings(&list).expect("sortiert");
            let back = decode_postings(&bytes).expect("roundtrip");
            prop_assert_eq!(back.as_slice(), list.as_slice());
        }

        #[test]
        fn beliebige_bytes_ohne_panic(bytes in proptest::collection::vec(any::<u8>(), 0..200)) {
            let _ = angenommen(&bytes);
            for kind in [KIND_TERMS, KIND_METADATA, KIND_POSTINGS] {
                let _ = angenommen(&frame(kind, &bytes));
            }
        }
    }
}
