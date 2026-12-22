//! EXP-4 (DR2-04): feste Digests für alles, was zwischen Befehlssätzen bitgleich sein muss.
//!
//! Jeder Befehlssatz vergleicht mit denselben eingecheckten Zahlen. Auf einem Rechner läuft immer
//! nur der erkannte Pfad; den skalaren Pfad prüft ein zweiter Lauf mit `CONTEXTRA_SIMD_SCALAR=1`,
//! NEON ein Lauf auf `aarch64`.
//!
//! **Geprüft:** die Norm aus der Einfügegrenze (sie bestimmt die normalisierten Vektoren) und die
//! Rangfolge des [`FlatIndex`] (SQ8-Grobscan, kanonisches `f64`-Rescoring) je Metrik.
//! **Nicht geprüft:** HNSW. Sein Graph rechnet mit den schnellen `f32`-Kernen, die nicht zur
//! Bitgleichheitszusage gehören (SPEC §2.1).
// Integrationstest: expect/Indexierung/Casts erlaubt
#![allow(
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]

use contextra_vector::{ChunkSlot, DistanceMetric, FlatIndex, RoaringBitmap};

const DIM: usize = 384;
const CORPUS: u32 = 2_000;
const QUERIES: u32 = 50;
const SEED: u64 = 0xE404_2026;

const NORMALIZED_GOLDEN: &str = "3bc264f6d3da53af84ecf2d7820a0fc03c6ab96c2c1730344ecad60de8b2a72b";
const RANKING_GOLDEN: &str = "c593d6079ef8125523885313961815948a10ae2afc0680d5d4aa77a41386f2c4";

/// Reproduzierbare Werte in `[-1, 1)`, exakt in `f32` und ohne `sin`/`cos` erzeugt.
fn vector(index: u32) -> Vec<f32> {
    let mut state = SEED ^ u64::from(index).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (0..DIM)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((state >> 40) as i32 - (1 << 23)) as f32 / 8_388_608.0
        })
        .collect()
}

/// Normalisierung wie `l2_normalize_cosine`, mit austauschbarer Normsumme.
fn normalized_digest(norm_sq: impl Fn(&[f32]) -> f32) -> String {
    let mut hasher = blake3::Hasher::new();
    for index in 0..CORPUS {
        let v = vector(index);
        let inv = 1.0 / f64::from(norm_sq(&v)).sqrt();
        for &x in &v {
            let y = (f64::from(x) * inv) as f32;
            hasher.update(&y.to_bits().to_le_bytes());
        }
    }
    hasher.finalize().to_hex().to_string()
}

#[test]
fn normalized_corpus_matches_golden_digest() {
    let digest =
        normalized_digest(|v| contextra_simd::validate_and_norm_sq(v).expect("endliche Eingabe"));
    assert_eq!(digest, NORMALIZED_GOLDEN);
}

/// Gegenprobe: Eine Normsumme mit vier statt acht Bahnen ändert den Digest.
#[test]
fn a_different_lane_count_changes_the_digest() {
    let four_lanes = |v: &[f32]| {
        let mut lanes = [0.0f32; 4];
        for block in v.chunks_exact(4) {
            for (lane, &x) in lanes.iter_mut().zip(block) {
                *lane += x * x;
            }
        }
        (lanes[0] + lanes[1]) + (lanes[2] + lanes[3])
    };
    assert_ne!(normalized_digest(four_lanes), NORMALIZED_GOLDEN);
}

/// Der Sollwert ist der des kanonischen Pfads, auf AVX2 und Skalar gleich. Rot wird der Test, wenn
/// `FlatIndex::search` mit den schnellen `f32`-Kernen nachbewertet.
#[test]
fn flat_ranking_matches_golden_digest() {
    let mut hasher = blake3::Hasher::new();
    let allowed: RoaringBitmap = (0..CORPUS).collect();
    for metric in [
        DistanceMetric::Cosine,
        DistanceMetric::Euclidean,
        DistanceMetric::DotProduct,
    ] {
        let mut index = FlatIndex::new(DIM, metric).expect("Index");
        for slot in 0..CORPUS {
            index
                .insert(ChunkSlot(slot), &vector(slot))
                .expect("insert");
        }
        for query in 0..QUERIES {
            let hits = index
                .search(&vector(CORPUS + query), 10, &allowed)
                .expect("search");
            assert_eq!(hits.len(), 10);
            for (rank, (slot, distance)) in hits.iter().enumerate() {
                hasher.update(&query.to_le_bytes());
                hasher.update(&(rank as u32).to_le_bytes());
                hasher.update(&slot.0.to_le_bytes());
                hasher.update(&distance.to_bits().to_le_bytes());
            }
        }
    }
    assert_eq!(hasher.finalize().to_hex().to_string(), RANKING_GOLDEN);
}
