// FILE-CONTEXT
// ZWECK: Differentialtest der Finitheitsprüfung gegen die alte Referenzimplementierung
//        (`iter().any(|v| !v.is_finite())`), Aufgabe A der Distanz-Validierung.
// INVARIANTEN: Semantik identisch zu f32::is_finite; unausgerichtete Slices; Dimensionen 1..=4097.
// HOTSPOTS: validate_vector (lib.rs), KernelTable::all_finite (dispatch.rs)

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use proptest::prelude::*;

const EXP_MASK: u32 = 0x7F80_0000;

/// Alte Referenz: exakt die vor der Optimierung verwendete Semantik.
fn reference_rejects(v: &[f32]) -> bool {
    v.iter().any(|x| !x.is_finite())
}

/// Macht einen beliebigen Bitmuster-Wert endlich, indem ein Exponentenbit gelöscht wird,
/// falls alle Exponentenbits gesetzt sind (NaN und Inf haben Exponent 0xFF).
fn force_finite(bits: u32) -> u32 {
    if bits & EXP_MASK == EXP_MASK {
        bits & !0x0080_0000
    } else {
        bits
    }
}

/// Ungültige Werte mit verschiedenen NaN-Payloads und ±Inf.
fn non_finite_bits() -> impl Strategy<Value = u32> {
    prop_oneof![
        Just(f32::NAN.to_bits()),
        Just(0x7F80_0001u32),
        Just(0xFFC0_0000u32),
        Just(0xFFFF_FFFFu32),
        Just(f32::INFINITY.to_bits()),
        Just(f32::NEG_INFINITY.to_bits()),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Zufällige Längen 1..=4097, zufälliger Versatz (unausgerichtete Slices),
    /// optional ein ungültiger Wert an beliebiger Position.
    #[test]
    fn validate_vector_matches_is_finite_reference(
        bits in proptest::collection::vec(any::<u32>(), 1..=4097),
        offset in 0usize..8,
        inject_bad in any::<bool>(),
        bad_pos_seed in any::<usize>(),
        bad_bits in non_finite_bits(),
    ) {
        let mut buf: Vec<f32> = vec![0.0; offset];
        buf.extend(bits.iter().map(|&b| f32::from_bits(force_finite(b))));
        if inject_bad {
            let len = buf.len() - offset;
            let pos = offset + bad_pos_seed % len;
            buf[pos] = f32::from_bits(bad_bits);
        }
        let slice = buf.get(offset..).unwrap();

        let expected_rejected = reference_rejects(slice);
        let actual = contextra_simd::validate_vector(slice);
        prop_assert_eq!(actual.is_err(), expected_rejected);
        if let Err(err) = actual {
            prop_assert_eq!(
                err,
                contextra_simd::SimdError::InvalidInput("NaN or Infinity detected in vector")
            );
        }
    }

    /// Reine Zufallsbitmuster (Mehrheit ungültig) — prüft Gleichheit der Entscheidung.
    #[test]
    fn validate_vector_matches_reference_on_random_bits(
        bits in proptest::collection::vec(any::<u32>(), 1..=4097),
        offset in 0usize..8,
    ) {
        let mut buf: Vec<f32> = vec![0.0; offset];
        buf.extend(bits.iter().map(|&b| f32::from_bits(b)));
        let slice = buf.get(offset..).unwrap();
        prop_assert_eq!(
            contextra_simd::validate_vector(slice).is_err(),
            reference_rejects(slice)
        );
    }
}

#[test]
fn reference_and_bit_predicate_agree_on_all_exponent_classes() {
    // Die Bit-Prädikate müssen exakt den Klassen NaN und Inf entsprechen.
    for bits in [
        0x0000_0000u32,
        0x8000_0000,
        0x0000_0001,
        0x007F_FFFF,
        0x0080_0000,
        0x7F7F_FFFF,
        0x7F80_0000,
        0xFF80_0000,
        0x7F80_0001,
        0x7FC0_0000,
        0xFFFF_FFFF,
    ] {
        let v = [f32::from_bits(bits)];
        assert_eq!(
            contextra_simd::validate_vector(&v).is_err(),
            !v[0].is_finite(),
            "bits {bits:#010x}"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// Jeder Dispatch-Zielpfad (Skalar, AVX2, AVX-512) muss dieselbe Entscheidung treffen wie die
    /// Referenz. Ein nicht unterstützter Pfad fällt auf den Skalarpfad zurück (ebenfalls geprüft).
    #[test]
    fn every_forced_target_matches_reference(
        bits in proptest::collection::vec(any::<u32>(), 1..=4097),
        offset in 0usize..8,
        inject_bad in any::<bool>(),
        bad_pos_seed in any::<usize>(),
        bad_bits in non_finite_bits(),
    ) {
        let mut buf: Vec<f32> = vec![0.0; offset];
        buf.extend(bits.iter().map(|&b| f32::from_bits(force_finite(b))));
        if inject_bad {
            let len = buf.len() - offset;
            let pos = offset + bad_pos_seed % len;
            buf[pos] = f32::from_bits(bad_bits);
        }
        let slice = buf.get(offset..).unwrap();
        let expected_finite = !reference_rejects(slice);
        for target in [
            contextra_simd::SimdTarget::Scalar,
            contextra_simd::SimdTarget::Avx2,
            contextra_simd::SimdTarget::Avx512,
        ] {
            prop_assert_eq!(
                contextra_simd::Dispatcher::new(target).all_finite(slice),
                expected_finite,
                "target {:?}", target
            );
        }
    }
}

/// Exhaustive Randfallmatrix: NaN/Inf an jeder Position für Längen um die Blockgrenzen (16 und 64).
#[test]
fn bad_value_at_every_position_for_all_targets() {
    let lengths = [
        1usize, 7, 8, 15, 16, 17, 31, 32, 33, 63, 64, 65, 127, 128, 129, 1536, 1537,
    ];
    let bad = [
        f32::NAN,
        f32::from_bits(0x7F80_0001),
        f32::from_bits(0xFFC0_0000),
        f32::INFINITY,
        f32::NEG_INFINITY,
    ];
    for &len in &lengths {
        for pos in 0..len {
            for &b in &bad {
                let mut v = vec![0.5f32; len];
                v[pos] = b;
                for target in [
                    contextra_simd::SimdTarget::Scalar,
                    contextra_simd::SimdTarget::Avx2,
                    contextra_simd::SimdTarget::Avx512,
                ] {
                    assert!(
                        !contextra_simd::Dispatcher::new(target).all_finite(&v),
                        "target {target:?} accepted {b:?} at pos {pos} of len {len}"
                    );
                }
            }
        }
    }
}
