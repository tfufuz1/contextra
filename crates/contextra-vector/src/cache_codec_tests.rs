use contextra_types::CommitSeq;
use roaring::RoaringTreemap;

use super::*;
use crate::index::SearchRequest;
use crate::types::DistanceMetric;

const DIM: usize = 16;

fn meta() -> IndexCacheMeta {
    IndexCacheMeta {
        covered_seq: CommitSeq::from_wire(5),
        fingerprint: [3; 32],
    }
}

fn config() -> VectorConfig {
    VectorConfig {
        store_raw: false,
        flat_threshold: 8,
        tail_limit: usize::MAX,
        ..VectorConfig::new(DistanceMetric::Cosine)
    }
}

fn vector(seed: u32) -> Vec<f32> {
    (0..DIM as u32)
        .map(|d| ((seed * 31 + d * 17) as f32 * 0.13).sin() + 0.01)
        .collect()
}

fn fill(writer: &mut VectorWriter, slots: std::ops::Range<u32>) {
    for slot in slots {
        assert_eq!(
            writer.insert(ChunkSlot(slot), &vector(slot)).unwrap(),
            crate::index::InsertOutcome::Inserted
        );
    }
}

fn build(writer: &mut VectorWriter) {
    let job = writer.build_job(u32::MAX).unwrap();
    let built = job.run(&std::sync::atomic::AtomicBool::new(false)).unwrap();
    let _published = writer.publish_build(built).unwrap();
}

/// Zwei Segmente, Tail, zurückgezogene Slots und ein `ef`-Zertifikat.
fn sample(first: u32, second: u32, tail: u32) -> VectorWriter {
    let mut writer = VectorWriter::new(config());
    fill(&mut writer, 0..first);
    build(&mut writer);
    fill(&mut writer, first..first + second);
    build(&mut writer);
    fill(&mut writer, first + second..first + second + tail);
    writer.retire(ChunkSlot(1)).unwrap();
    writer.calibrate_ef(8, 1).unwrap();
    writer.publish();
    writer
}

fn results(writer: &VectorWriter, slots: u32) -> Vec<Vec<(u32, u32)>> {
    let allowed: RoaringBitmap = (0..slots).collect();
    let filtered: RoaringBitmap = (0..slots).filter(|s| s % 3 != 0).collect();
    let mut out = Vec::new();
    for q in 0..12 {
        let query = vector(1000 + q);
        for allowed in [&allowed, &filtered] {
            let hits = writer
                .reader()
                .search(&SearchRequest::new(&query, 10, allowed))
                .unwrap();
            out.push(hits.iter().map(|(s, d)| (s.0, d.to_bits())).collect());
        }
    }
    out
}

fn load(bytes: &[u8]) -> Result<VectorWriter, CacheMiss> {
    VectorWriter::from_cache(config(), DIM, &meta(), bytes)
}

fn miss(bytes: &[u8]) -> CacheMiss {
    match load(bytes) {
        Ok(_) => panic!("Cache angenommen"),
        Err(miss) => miss,
    }
}

#[test]
fn rundlauf_liefert_identische_suchergebnisse() {
    let writer = sample(600, 200, 40);
    assert!(!writer.work.segments.is_empty());
    let loaded = load(&writer.to_cache(&meta()).unwrap()).unwrap();
    assert_eq!(writer.reader().stats(), loaded.reader().stats());
    assert_eq!(
        writer.reader().ef_certificate(),
        loaded.reader().ef_certificate()
    );
    assert_eq!(results(&writer, 840), results(&loaded, 840));
    assert_eq!(
        writer.to_cache(&meta()).unwrap(),
        loaded.to_cache(&meta()).unwrap()
    );
}

#[test]
fn rundlauf_nach_kompaktierung_und_ohne_daten() {
    let writer = sample(300, 100, 20);
    let map: Vec<u32> = (0..420u32)
        .map(|s| {
            if s % 17 == 0 {
                u32::MAX
            } else {
                s - s / 17 - 1
            }
        })
        .collect();
    let keep: RoaringBitmap = (0..420).filter(|s| s % 17 != 0).collect();
    let compacted = writer.compact_into(&map, &keep).unwrap();
    let loaded = load(&compacted.to_cache(&meta()).unwrap()).unwrap();
    assert_eq!(compacted.reader().stats(), loaded.reader().stats());
    assert_eq!(results(&compacted, 420), results(&loaded, 420));

    let empty = VectorWriter::new(config());
    let loaded = load(&empty.to_cache(&meta()).unwrap()).unwrap();
    assert!(loaded.reader().is_empty());
}

#[test]
fn abweichende_parameter_sind_kein_treffer() {
    let writer = sample(20, 0, 4);
    let bytes = writer.to_cache(&meta()).unwrap();
    let load_with = |config, dim| VectorWriter::from_cache(config, dim, &meta(), &bytes).err();
    assert_eq!(
        load_with(config(), DIM + 1),
        Some(CacheMiss::Params("Dimension"))
    );
    let euclid = VectorConfig {
        metric: DistanceMetric::Euclidean,
        ..config()
    };
    assert_eq!(load_with(euclid, DIM), Some(CacheMiss::Params("Metrik")));
    let raw = VectorConfig {
        store_raw: true,
        ..config()
    };
    assert_eq!(load_with(raw, DIM), Some(CacheMiss::Params("store_raw")));
    assert_eq!(
        VectorWriter::new(raw).to_cache(&meta()),
        Err(CacheMiss::Params("store_raw"))
    );
    let newer = IndexCacheMeta {
        covered_seq: CommitSeq::from_wire(6),
        ..meta()
    };
    assert!(matches!(
        VectorWriter::from_cache(config(), DIM, &newer, &bytes),
        Err(CacheMiss::Stale { .. })
    ));
}

/// Der Cache trägt keine `f32`-Rohvektoren und ist entsprechend klein.
#[test]
fn keine_vollvektoren_im_cache() {
    let writer = sample(40, 0, 0);
    let bytes = writer.to_cache(&meta()).unwrap();
    let raw: Vec<u8> = vector(7).iter().flat_map(|v| v.to_le_bytes()).collect();
    assert!(!bytes.windows(raw.len()).any(|w| w == raw));
}

#[test]
fn jedes_bit_und_jede_kuerzung_ist_kein_treffer() {
    let good = sample(12, 0, 2).to_cache(&meta()).unwrap();
    assert!(load(&good).is_ok());
    for bit in 0..good.len() * 8 {
        let mut bad = good.clone();
        bad[bit / 8] ^= 1 << (bit % 8);
        assert!(load(&bad).is_err(), "Bit {bit}");
    }
    for cut in 0..good.len() {
        assert!(load(&good[..cut]).is_err(), "Länge {cut}");
    }
}

/// Gültige Prüfsumme, aber beliebig verfälschter Rumpf: nie ein Absturz.
#[test]
fn verfaelschter_rumpf_mit_gueltiger_pruefsumme_stuerzt_nicht_ab() {
    let good = sample(12, 0, 2).to_cache(&meta()).unwrap();
    let body = open_index_cache(IndexCacheKind::Vector, &meta(), &good).unwrap();
    for at in 0..body.len() {
        for byte in [0, 1, 0x7f, 0xff] {
            let mut bad = body.to_vec();
            bad[at] = byte;
            let sealed = seal_index_cache(IndexCacheKind::Vector, &meta(), &bad).unwrap();
            if let Ok(writer) = load(&sealed) {
                let _hits =
                    writer
                        .reader()
                        .search(&SearchRequest::new(&vector(1), 3, &(0..14).collect()));
            }
        }
    }
}

#[test]
fn groessenbomben() {
    // covered, drei Zähler, kein Zertifikat, dann eine riesige Lochliste.
    let mut body = vec![0u8; 4 + 24 + 1];
    body.extend_from_slice(&u32::MAX.to_le_bytes());
    let sealed = seal_index_cache(IndexCacheKind::Vector, &meta(), &body).unwrap();
    assert_eq!(miss(&sealed), CacheMiss::Truncated);
}

fn topology() -> (HnswTopologyCodec, FlatIndex) {
    let writer = sample(12, 0, 0);
    let flat = writer.work.flat.clone().unwrap();
    (writer.work.segments[0].index.export_topology(), flat)
}

#[test]
fn ungueltige_graphen_werden_abgewiesen() {
    let (good, flat) = topology();
    let check = |change: &dyn Fn(&mut HnswTopologyCodec)| {
        let mut bad = good.clone();
        change(&mut bad);
        load_segment(&bad, &flat, 1).err()
    };
    let corrupt = |what| Some(CacheMiss::Corrupt(what));
    assert_eq!(check(&|_| {}), None);
    assert_eq!(
        check(&|t| t.dimension += 1),
        Some(CacheMiss::Params("Dimension"))
    );
    assert_eq!(
        check(&|t| t.metric = DistanceMetric::Euclidean),
        Some(CacheMiss::Params("Metrik"))
    );
    assert_eq!(
        check(&|t| t.m += 1),
        Some(CacheMiss::Params("Graphparameter"))
    );
    assert_eq!(check(&|t| t.max_layer = u64::MAX), corrupt("Ebenenzahl"));
    assert_eq!(check(&|t| t.entry_point = 12), corrupt("Einstiegsknoten"));
    assert_eq!(
        check(&|t| t.ram_entry_point = 12),
        corrupt("Einstiegsknoten")
    );
    assert_eq!(
        check(&|t| t.deleted_nodes = RoaringTreemap::from_iter([12u64])),
        corrupt("gelöschter Knoten")
    );
    assert_eq!(
        check(&|t| t.node_slots[0] = u32::MAX),
        corrupt("toter Knoten ohne Löschmarke")
    );
    assert_eq!(check(&|t| t.node_slots[0] = 99), corrupt("Knoten-Slot"));
    assert_eq!(check(&|t| t.node_slots[0] = 1), corrupt("Knoten-Slot"));
    assert_eq!(
        check(&|t| {
            let layers = t.max_layer as usize + 2;
            t.node_layers[0] = vec![Vec::new(); layers];
        }),
        corrupt("Ebenenzahl")
    );
    assert_eq!(
        check(&|t| t.node_layers[0][0] = (0..33).collect()),
        corrupt("Nachbarzahl")
    );
    assert_eq!(
        check(&|t| t.node_layers[0][0] = vec![12]),
        corrupt("Nachbar")
    );
    assert_eq!(
        check(&|t| t.node_layers[0][0] = vec![0]),
        corrupt("Nachbar")
    );
    assert_eq!(
        check(&|t| t.node_layers[0][0] = vec![1, 1]),
        corrupt("Nachbar")
    );
}

#[test]
fn flat_decoder_weist_unsortierte_und_weit_verstreute_slots_ab() {
    let frame = |dim: u32, slots: &[u32]| {
        let mut buf = Vec::from(*b"CTXF");
        buf.extend_from_slice(&1u32.to_le_bytes());
        buf.extend_from_slice(&dim.to_le_bytes());
        buf.push(0);
        buf.extend_from_slice(&(slots.len() as u32).to_le_bytes());
        for slot in slots {
            buf.extend_from_slice(&slot.to_le_bytes());
            buf.resize(buf.len() + 16 + dim as usize, 0);
        }
        let hash = blake3::hash(&buf);
        buf.extend_from_slice(hash.as_bytes());
        FlatIndex::decode(&buf).is_ok()
    };
    assert!(frame(4, &[1, 2]));
    assert!(!frame(4, &[2, 2]), "doppelt");
    // In Schritten von 1 Mio. bleibt jeder Abstand erlaubt; erst die Obergrenze greift.
    let steps: Vec<u32> = (1..=16).map(|i| i << 20).collect();
    assert_eq!(steps.last(), Some(&crate::codec::MAX_CODEC_SLOT));
    assert!(frame(4, &steps[..15]));
    assert!(!frame(4, &steps), "Slot-Obergrenze");
    // 600 Slots auf 600 Seiten zu je 2 MiB: über dem Seitenbudget, der Rumpf ist 10 MiB.
    let scattered: Vec<u32> = (0..600).map(|i| i * 128).collect();
    assert!(!frame(16_384, &scattered), "Seitenbudget");
}

proptest::proptest! {
    #[test]
    fn zufallsbytes_sind_nie_ein_treffer(bytes in proptest::collection::vec(proptest::num::u8::ANY, 0..512)) {
        proptest::prop_assert!(load(&bytes).is_err());
        let sealed = seal_index_cache(IndexCacheKind::Vector, &meta(), &bytes).unwrap();
        if let Ok(writer) = load(&sealed) {
            proptest::prop_assert!(writer.reader().len() <= bytes.len());
        }
    }
}

/// Gültig versiegelte, aber in sich widersprüchliche Arbeitsstände.
#[test]
fn widerspruechliche_verwaltungsfelder_werden_abgewiesen() {
    let check = |change: &dyn Fn(&mut VectorWriter)| {
        let mut writer = sample(12, 0, 2);
        change(&mut writer);
        load(&writer.to_cache(&meta()).unwrap()).err()
    };
    let coverage = Some(CacheMiss::Corrupt("Abdeckung"));
    assert_eq!(check(&|_| {}), None);
    assert_eq!(check(&|w| w.work.covered = 15), coverage);
    assert_eq!(check(&|w| w.work.tail_len = 15), coverage);
    assert_eq!(
        check(&|w| w.work.holes = Arc::new(std::iter::once(w.work.covered).collect())),
        coverage
    );
    assert_eq!(check(&|w| w.work.graph_len = MAX_CODEC_NODES + 1), coverage);
    assert_eq!(check(&|w| w.work.retired_in_graph = 13), coverage);
    assert_eq!(
        check(&|w| w.work.segments.push(Arc::clone(&w.work.segments[0]))),
        Some(CacheMiss::Corrupt("Segmentfolge"))
    );
    assert_eq!(
        check(&|w| w.work.segments = vec![Arc::clone(&w.work.segments[0]); 17]),
        Some(CacheMiss::Corrupt("Segmentzahl"))
    );
}

#[test]
fn ueberzaehlige_bytes_und_ungueltige_felder_im_rumpf() {
    let good = sample(12, 0, 2).to_cache(&meta()).unwrap();
    let body = open_index_cache(IndexCacheKind::Vector, &meta(), &good).unwrap();
    let load_body =
        |body: &[u8]| miss(&seal_index_cache(IndexCacheKind::Vector, &meta(), body).unwrap());
    let mut longer = body.to_vec();
    longer.push(0);
    assert_eq!(load_body(&longer), CacheMiss::Length);
    // Offset 28: Kennzeichen des Zertifikats nach `covered` und drei Zählern.
    let mut flag = body.to_vec();
    flag[28] = 2;
    assert_eq!(load_body(&flag), CacheMiss::Corrupt("Wahrheitswert"));
    // Lochliste mit zwei gleichen Slots.
    let mut holes = vec![0u8; 4 + 24 + 1];
    for value in [2u32, 3, 3] {
        holes.extend_from_slice(&value.to_le_bytes());
    }
    assert_eq!(
        load_body(&holes),
        CacheMiss::Corrupt("Slotliste nicht aufsteigend")
    );
}
