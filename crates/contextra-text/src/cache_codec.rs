//! `IndexCache`-Nutzlast eines Textsegments (`B-43e`).
//!
//! **Löschpflicht:** Der Cache enthält die **Terme im Klartext** (aus den Dokumenten, also auch
//! Namen und Kennungen), dazu Slots, Termhäufigkeiten und Dokumentlängen. Rohtext und
//! Dokumentschlüssel stehen nicht darin. Die Terme braucht die Suche; Verschlüsselung ist Sache
//! der Umsetzung des `IndexCache`-Ports. Die Engine muss den Cache beim Löschen verwerfen
//! (`IndexCache::invalidate`), nicht erst beim nächsten Schreiben ersetzen.
//!
//! Der Cache ist nie Wahrheit: Jede Abweichung ist ein [`CacheMiss`], nie ein Teilstand.

use contextra_ports::{
    open_index_cache, seal_index_cache, CacheMiss, CacheReader, IndexCacheKind, IndexCacheMeta,
    MAX_INDEX_CACHE_BYTES,
};
use contextra_types::ChunkSlot;

use crate::tail::SegmentPostings;

fn put_u32(out: &mut Vec<u8>, value: usize) -> Result<(), CacheMiss> {
    let value = u32::try_from(value).map_err(|_| CacheMiss::TooLarge)?;
    out.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn put_pairs(out: &mut Vec<u8>, pairs: &[(ChunkSlot, u32)]) -> Result<(), CacheMiss> {
    put_u32(out, pairs.len())?;
    for &(slot, value) in pairs {
        out.extend_from_slice(&slot.0.to_le_bytes());
        out.extend_from_slice(&value.to_le_bytes());
    }
    // Früh abbrechen, statt einen Puffer zu füllen, den der Kopf ohnehin ablehnt.
    if out.len() > MAX_INDEX_CACHE_BYTES {
        return Err(CacheMiss::TooLarge);
    }
    Ok(())
}

fn get_pairs(r: &mut CacheReader<'_>) -> Result<Vec<(ChunkSlot, u32)>, CacheMiss> {
    let n = r.count(8)?;
    let mut pairs = Vec::with_capacity(n);
    for _ in 0..n {
        pairs.push((ChunkSlot(r.u32()?), r.u32()?));
    }
    Ok(pairs)
}

/// Kodiert eingefrorene Listen, wie [`SegmentPostings::freeze`] und `TextTail::freeze` sie
/// liefern. `analyzer` ist [`analyzer_fingerprint`](crate::analyzer_fingerprint) der
/// Konfiguration, mit der indexiert wurde.
///
/// # Errors
/// [`CacheMiss::TooLarge`] über [`MAX_INDEX_CACHE_BYTES`].
pub fn encode_text_cache(
    meta: &IndexCacheMeta,
    analyzer: [u8; 16],
    postings: &[(String, Vec<(ChunkSlot, u32)>)],
    doc_lengths: &[(ChunkSlot, u32)],
) -> Result<Vec<u8>, CacheMiss> {
    let mut out = analyzer.to_vec();
    put_pairs(&mut out, doc_lengths)?;
    put_u32(&mut out, postings.len())?;
    for (term, list) in postings {
        put_u32(&mut out, term.len())?;
        out.extend_from_slice(term.as_bytes());
        put_pairs(&mut out, list)?;
    }
    seal_index_cache(IndexCacheKind::Text, meta, &out)
}

/// Lädt ein Segment aus [`encode_text_cache`].
///
/// # Errors
/// [`CacheMiss`]: kein Treffer, der Aufrufer baut aus dem Store neu.
pub fn decode_text_cache(
    expected: &IndexCacheMeta,
    analyzer: [u8; 16],
    bytes: &[u8],
) -> Result<SegmentPostings, CacheMiss> {
    let mut r = CacheReader::new(open_index_cache(IndexCacheKind::Text, expected, bytes)?);
    if r.take(analyzer.len())? != analyzer {
        return Err(CacheMiss::Params("Analyzer"));
    }
    let doc_lengths = get_pairs(&mut r)?;
    // Je Term mindestens Längenfeld und Listenzähler.
    let terms = r.count(8)?;
    let mut postings = Vec::with_capacity(terms);
    for _ in 0..terms {
        let len = r.count(1)?;
        let term = std::str::from_utf8(r.take(len)?)
            .map_err(|_| CacheMiss::Corrupt("Term ist kein UTF-8"))?;
        postings.push((term.to_owned(), get_pairs(&mut r)?));
    }
    r.finish()?;
    SegmentPostings::from_decoded(&doc_lengths, &postings)
        .map_err(|_| CacheMiss::Corrupt("Postings"))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod tests {
    use contextra_types::CommitSeq;
    use roaring::RoaringBitmap;

    use super::*;
    use crate::{
        analyze, analyze_query, analyzer_fingerprint, search, Analysis, AnalyzerConfig, Bm25Params,
        CorpusStats, PostingSource, TextTail, TextTailLimits,
    };

    fn meta() -> IndexCacheMeta {
        IndexCacheMeta {
            covered_seq: CommitSeq::from_wire(5),
            fingerprint: [3; 32],
        }
    }

    const FP: [u8; 16] = [9; 16];

    fn tail(texts: &[&str]) -> TextTail {
        let mut tail = TextTail::new(TextTailLimits::default());
        let mut analysis = Analysis::default();
        for (slot, text) in (0u32..).zip(texts) {
            analyze(text, &AnalyzerConfig::default(), &mut analysis).unwrap();
            tail.insert(ChunkSlot(slot), &analysis).unwrap();
        }
        tail
    }

    fn sample() -> Vec<u8> {
        let (postings, lengths) = tail(&[
            "Der Speicher ist dauerhaft und dauerhaft",
            "",
            "Volltextsuche im Speicher ERR-4021",
        ])
        .freeze(|_| true);
        encode_text_cache(&meta(), FP, &postings, &lengths).unwrap()
    }

    fn load(bytes: &[u8]) -> Result<SegmentPostings, CacheMiss> {
        decode_text_cache(&meta(), FP, bytes)
    }

    fn hits(source: &dyn PostingSource, query: &str) -> Vec<(u32, u64)> {
        let terms = analyze_query(query, &AnalyzerConfig::default()).unwrap();
        let allowed: RoaringBitmap = (0..3).collect();
        let sources = [source];
        let stats = CorpusStats::over(&allowed, &sources);
        search(
            &sources,
            &terms,
            &allowed,
            &stats,
            &Bm25Params::default(),
            10,
        )
        .unwrap()
        .iter()
        .map(|h| (h.slot.0, h.score.to_bits()))
        .collect()
    }

    #[test]
    fn rundlauf_liefert_identische_suchergebnisse() {
        let original = tail(&[
            "Der Speicher ist dauerhaft und dauerhaft",
            "",
            "Volltextsuche im Speicher ERR-4021",
        ]);
        let loaded = load(&sample()).unwrap();
        for query in ["Speicher", "dauerhaft Volltextsuche", "ERR-4021", "nichts"] {
            assert_eq!(hits(&original, query), hits(&loaded, query), "{query}");
        }
        assert!(!hits(&loaded, "Speicher").is_empty());
        assert_eq!(loaded.totals(), original.totals());
        let (postings, lengths) = loaded.freeze(|_| true);
        assert_eq!(
            encode_text_cache(&meta(), FP, &postings, &lengths).unwrap(),
            sample()
        );
    }

    #[test]
    fn anderer_analyzer_oder_datenstand_ist_kein_treffer() {
        let other = analyzer_fingerprint(&AnalyzerConfig::default());
        assert_eq!(
            decode_text_cache(&meta(), other, &sample()).err(),
            Some(CacheMiss::Params("Analyzer"))
        );
        let newer = IndexCacheMeta {
            covered_seq: CommitSeq::from_wire(6),
            ..meta()
        };
        assert!(matches!(
            decode_text_cache(&newer, FP, &sample()),
            Err(CacheMiss::Stale { .. })
        ));
    }

    #[test]
    fn jedes_bit_und_jede_kuerzung_ist_kein_treffer() {
        let good = sample();
        for bit in 0..good.len() * 8 {
            let mut bad = good.clone();
            bad[bit / 8] ^= 1 << (bit % 8);
            assert!(load(&bad).is_err(), "Bit {bit}");
        }
        for cut in 0..good.len() {
            assert!(load(&good[..cut]).is_err(), "Länge {cut}");
        }
    }

    fn sealed(body: &[u8]) -> Vec<u8> {
        seal_index_cache(IndexCacheKind::Text, &meta(), body).unwrap()
    }

    #[test]
    fn groessenbomben_und_widerspruechlicher_inhalt() {
        let mut bomb = FP.to_vec();
        bomb.extend_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(load(&sealed(&bomb)).err(), Some(CacheMiss::Truncated));
        // Leere Längenliste, dann eine Termzahl, für die nie Speicher reserviert werden darf.
        let mut terms = FP.to_vec();
        terms.extend_from_slice(&0u32.to_le_bytes());
        terms.extend_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(load(&sealed(&terms)).err(), Some(CacheMiss::Truncated));

        let slot = ChunkSlot(1);
        let bad = encode_text_cache(&meta(), FP, &[("a".into(), vec![(slot, 1)])], &[]).unwrap();
        assert_eq!(load(&bad).err(), Some(CacheMiss::Corrupt("Postings")));

        let mut utf8 = FP.to_vec();
        for n in [0u32, 1, 1] {
            utf8.extend_from_slice(&n.to_le_bytes());
        }
        utf8.push(0xff);
        utf8.extend_from_slice(&0u32.to_le_bytes());
        assert_eq!(
            load(&sealed(&utf8)).err(),
            Some(CacheMiss::Corrupt("Term ist kein UTF-8"))
        );

        let mut trailing = open_index_cache(IndexCacheKind::Text, &meta(), &sample())
            .unwrap()
            .to_vec();
        trailing.push(0);
        assert_eq!(load(&sealed(&trailing)).err(), Some(CacheMiss::Length));
    }

    proptest::proptest! {
        #[test]
        fn zufallsbytes_stuerzen_nicht_ab(bytes in proptest::collection::vec(proptest::num::u8::ANY, 0..512)) {
            proptest::prop_assert!(load(&bytes).is_err());
            let mut body = FP.to_vec();
            body.extend_from_slice(&bytes);
            let _result = load(&sealed(&body));
        }
    }
}
