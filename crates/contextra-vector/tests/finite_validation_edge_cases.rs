// FILE-CONTEXT
// ZWECK: Randfall-Matrix für die NaN/Inf-Prüfung (INV-SIMD-FINITE-1) in contextra-vector.
// INVARIANTEN: Fehlertext "NaN or Infinity detected in vector" bleibt unverändert;
//              jede Position 0..len und jede Längenklasse (Tail, Blockgrenzen) wird geprüft.
// HOTSPOTS: validate_vector (distance.rs), compute_distance (distance.rs)

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]

use contextra_vector::distance::{compute_distance, validate_vector};
use contextra_vector::types::DistanceMetric;
use contextra_vector::VectorError;

/// Längen an Block- und Tail-Grenzen von 8-, 16- und 32-Lane-Kernen sowie Produktionsdimensionen.
const LENGTHS: &[usize] = &[0, 1, 7, 8, 15, 16, 17, 31, 32, 33, 1535, 1536, 1537];

const EXPECTED_MSG: &str = "NaN or Infinity detected in vector";

/// Ungültige Werte mit unterschiedlichen NaN-Payloads (quiet, signaling, negativ, alle Bits gesetzt).
fn bad_values() -> Vec<f32> {
    vec![
        f32::NAN,
        f32::from_bits(0x7FC0_0001),
        f32::from_bits(0x7F80_0001),
        f32::from_bits(0xFFC0_0000),
        f32::from_bits(0xFFFF_FFFF),
        f32::INFINITY,
        f32::NEG_INFINITY,
    ]
}

/// Gültige Randwerte: Null, negative Null, Subnormale, Extremwerte, kleinste Normalzahl.
fn good_values() -> Vec<f32> {
    vec![
        0.0,
        -0.0,
        f32::from_bits(1),
        f32::from_bits(0x007F_FFFF),
        f32::MIN_POSITIVE,
        f32::MAX,
        f32::MIN,
        1.5,
    ]
}

/// Erzeugt einen gültigen Vektor der Länge `len`, dessen Werte die Randwerte zyklisch durchlaufen.
fn clean_vector(len: usize) -> Vec<f32> {
    let good = good_values();
    (0..len).map(|i| good[i % good.len()]).collect()
}

fn assert_rejected(result: contextra_vector::error::Result<()>) {
    match result {
        Err(VectorError::InvalidInput(msg)) => assert_eq!(msg, EXPECTED_MSG),
        other => panic!("expected InvalidInput rejection, got {other:?}"),
    }
}

#[test]
fn clean_vectors_pass_for_all_lengths_and_alignments() {
    for &len in LENGTHS {
        // Versatz 0..4 erzwingt unausgerichtete Slices (f32-Alignment 4 Byte).
        for offset in 0..4usize {
            let mut buf = vec![0.0f32; len + offset];
            buf[offset..].copy_from_slice(&clean_vector(len));
            let slice = &buf[offset..];
            assert!(
                validate_vector(slice).is_ok(),
                "clean vector rejected: len={len} offset={offset}"
            );
        }
    }
}

#[test]
fn empty_slice_is_valid() {
    assert!(validate_vector(&[]).is_ok());
}

#[test]
fn bad_value_at_every_position_is_rejected() {
    for &len in LENGTHS {
        for pos in 0..len {
            for bad in bad_values() {
                let mut v = clean_vector(len);
                v[pos] = bad;
                let result = validate_vector(&v);
                assert!(
                    result.is_err(),
                    "non-finite {bad:?} at pos {pos} of len {len} was accepted"
                );
                assert_rejected(result);
            }
        }
    }
}

#[test]
fn error_text_is_unchanged() {
    let v = [1.0f32, f32::NAN, 2.0];
    assert_rejected(validate_vector(&v));
}

#[test]
fn compute_distance_rejects_bad_input_in_either_argument() {
    let clean = clean_vector(1536);
    for metric in [
        DistanceMetric::Cosine,
        DistanceMetric::Euclidean,
        DistanceMetric::DotProduct,
    ] {
        for bad in bad_values() {
            let mut bad_a = clean.clone();
            bad_a[1535] = bad;
            let mut bad_b = clean.clone();
            bad_b[0] = bad;
            assert_rejected(compute_distance(&bad_a, &clean, metric).map(|_| ()));
            assert_rejected(compute_distance(&clean, &bad_b, metric).map(|_| ()));
        }
        assert!(compute_distance(&clean, &clean, metric).is_ok());
    }
}
