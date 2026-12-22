//! Synchrone, I/O-freie Rechenteile der Speicherpfade (Vorarbeit `B-405`).

use crate::inverted::{RemovedDocStats, TextIndexMetadata};
use crate::posting_list::PostingList;
use contextra_types::{DocId, Result};
use std::collections::BTreeSet;

/// Dezimale Dokument-ID am Ende eines Schlüssels; `None` heißt fremder oder korrupter Schlüssel.
pub(crate) fn doc_id_aus_suffix(suffix: &[u8]) -> Option<u64> {
    match std::str::from_utf8(suffix).map(str::parse::<u64>) {
        Ok(Ok(id)) => Some(id),
        _ => None,
    }
}

/// Teilt das Suffix `{doc_id}:{term}` eines Tombstone-Schlüssels am ersten ':' (`B-409`).
pub(crate) fn tombstone_suffix(suffix: &[u8]) -> Option<(DocId, &[u8])> {
    let mut teile = suffix.splitn(2, |&b| b == b':');
    let (id, term) = (teile.next()?, teile.next()?);
    Some((DocId::new(doc_id_aus_suffix(id)?), term))
}

/// Einzel-Posting des Altformats `pl:{term}:{doc_id}`: Dokument und Termfrequenz.
pub(crate) fn altes_posting(prefix_len: usize, key: &[u8], value: &[u8]) -> Option<(DocId, u32)> {
    let id = doc_id_aus_suffix(key.get(prefix_len..)?)?;
    let tf: [u8; 4] = match value.try_into() {
        Ok(tf) => tf,
        Err(_) => return None,
    };
    Some((DocId::new(id), u32::from_le_bytes(tf)))
}

/// Schlüssel der gebündelten Liste (`plb:{term}`) zum Präfix der Einzel-Postings (`pl:{term}:`).
pub(crate) fn batch_key_aus_prefix(prefix: &[u8]) -> Vec<u8> {
    let Some(pos) = prefix.windows(3).position(|w| w == b"pl:") else {
        return prefix.to_vec();
    };
    let kopf = prefix.get(..pos).unwrap_or(&[]);
    let rest = prefix.get(pos.saturating_add(3)..).unwrap_or(&[]);
    let rest = rest.strip_suffix(b":").unwrap_or(rest);
    [kopf, b"plb:", rest].concat()
}

/// Zahl der Tombstones von `term`, deren Dokument noch in `list` steht (mindert das `df`).
pub(crate) fn tombstones_in_liste<'a>(
    keys: impl Iterator<Item = &'a [u8]>,
    prefix_len: usize,
    term: &str,
    list: &PostingList,
) -> u32 {
    let treffer = keys
        .filter_map(|key| tombstone_suffix(key.get(prefix_len..)?))
        .filter(|(doc, t)| {
            *t == term.as_bytes()
                && list
                    .as_slice()
                    .binary_search_by_key(&doc.inner(), |p| p.doc_id)
                    .is_ok()
        })
        .count();
    u32::try_from(treffer).unwrap_or(u32::MAX)
}

/// Entfernt `docs` (oder alles) aus einer kodierten Liste. Liefert den neuen Wert (`None` =
/// Schlüssel löschen) und die Zahl der frei gewordenen Wertbytes.
pub(crate) fn liste_ohne_dokumente(
    raw: &[u8],
    docs: &BTreeSet<DocId>,
    remove_all: bool,
) -> Result<(Option<Vec<u8>>, u64)> {
    let mut list = PostingList::decode_compact(raw)?;
    if remove_all {
        list = PostingList::empty();
    } else {
        for doc in docs {
            list = list.remove(*doc);
        }
    }
    if list.is_empty() {
        return Ok((None, raw.len() as u64));
    }
    let encoded = list.encode_compact()?;
    let freed = raw.len().saturating_sub(encoded.len()) as u64;
    Ok((Some(encoded), freed))
}

/// Statistik nach dem Entfernen von Dokumenten; der Mittelwert wird abgeschnitten.
pub(crate) fn statistik_ohne(
    meta: TextIndexMetadata,
    removed: &RemovedDocStats,
) -> TextIndexMetadata {
    let total_docs = meta.total_docs.saturating_sub(removed.docs);
    let total_tokens = meta.total_tokens.saturating_sub(removed.tokens);
    TextIndexMetadata {
        total_docs,
        total_tokens,
        avg_doc_len_x1000: total_tokens
            .saturating_mul(1000)
            .checked_div(total_docs)
            .unwrap_or(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::posting_list::Posting;

    #[test]
    fn schluesselteile() {
        assert_eq!(doc_id_aus_suffix(b"42"), Some(42));
        assert_eq!(doc_id_aus_suffix(b"x"), None);
        assert_eq!(
            tombstone_suffix(b"7:https://a.de"),
            Some((DocId::new(7), b"https://a.de".as_slice()))
        );
        assert_eq!(tombstone_suffix(b"7"), None);
        assert_eq!(
            altes_posting(3, b"pl:9", &[2, 0, 0, 0]),
            Some((DocId::new(9), 2))
        );
        assert_eq!(altes_posting(3, b"pl:9", &[2]), None);
        assert_eq!(batch_key_aus_prefix(b"__txt:n:pl:a:b:"), b"__txt:n:plb:a:b");
        assert_eq!(batch_key_aus_prefix(b"ohne"), b"ohne");
    }

    #[test]
    fn liste_und_statistik() -> Result<()> {
        let list = PostingList::new(vec![
            Posting::new(DocId::new(1), 1, 3),
            Posting::new(DocId::new(2), 1, 3),
        ]);
        let keys: [&[u8]; 3] = [b"p1:t", b"p3:t", b"p2:u"];
        assert_eq!(tombstones_in_liste(keys.into_iter(), 1, "t", &list), 1);

        let raw = list.encode_compact()?;
        let docs = BTreeSet::from([DocId::new(1)]);
        let (neu, frei) = liste_ohne_dokumente(&raw, &docs, false)?;
        let neu = neu.unwrap_or_default();
        assert_eq!(PostingList::decode_compact(&neu)?.len(), 1);
        assert_eq!(frei, (raw.len() - neu.len()) as u64);
        assert_eq!(
            liste_ohne_dokumente(&raw, &docs, true)?,
            (None, raw.len() as u64)
        );

        let meta = TextIndexMetadata {
            total_docs: 3,
            total_tokens: 11,
            avg_doc_len_x1000: 3667,
        };
        let weg = RemovedDocStats { docs: 1, tokens: 3 };
        assert_eq!(statistik_ohne(meta, &weg).avg_doc_len_x1000, 4000);
        Ok(())
    }
}
