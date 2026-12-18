// FILE-CONTEXT
// ZWECK: B-250 Differenztest NEON-u8-/f32_bytes-Kerne gegen Skalar (nur aarch64).
#![cfg(target_arch = "aarch64")]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_simd::{Dispatcher, SimdTarget};

fn gen(seed: &mut u64, n: usize) -> Vec<u8> {
    (0..n)
        .map(|_| {
            *seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((*seed >> 33) & 0xff) as u8
        })
        .collect()
}

#[test]
fn neon_u8_exakt_gleich_skalar() {
    if !std::arch::is_aarch64_feature_detected!("neon") {
        return;
    }
    let neon = Dispatcher::new(SimdTarget::Neon);
    let scalar = Dispatcher::new(SimdTarget::Scalar);
    let mut seed = 0x5eed_u64;
    let lens: Vec<usize> = (1..=512).chain([768, 1536]).collect();
    for n in lens {
        for extreme in [false, true] {
            let (a, b) = if extreme {
                (vec![255u8; n], vec![0u8; n])
            } else {
                (gen(&mut seed, n), gen(&mut seed, n))
            };
            assert_eq!(
                neon.dot_product_u8(&a, &b).expect("n"),
                scalar.dot_product_u8(&a, &b).expect("s"),
                "dot n={n}"
            );
            assert_eq!(
                neon.euclidean_distance_sq_u8(&a, &b).expect("n"),
                scalar.euclidean_distance_sq_u8(&a, &b).expect("s"),
                "euc n={n}"
            );
            assert_eq!(
                neon.cosine_similarity_parts_u8(&a, &b).expect("n"),
                scalar.cosine_similarity_parts_u8(&a, &b).expect("s"),
                "cos n={n}"
            );
        }
    }
}

#[test]
fn neon_f32_bytes_nahe_skalar() {
    if !std::arch::is_aarch64_feature_detected!("neon") {
        return;
    }
    let neon = Dispatcher::new(SimdTarget::Neon);
    let scalar = Dispatcher::new(SimdTarget::Scalar);
    let mut seed = 7_u64;
    for n in (1..=130).chain([384, 768]) {
        let a: Vec<f32> = gen(&mut seed, n)
            .iter()
            .map(|&x| f32::from(x) / 64.0 - 2.0)
            .collect();
        let bv: Vec<f32> = gen(&mut seed, n)
            .iter()
            .map(|&x| f32::from(x) / 64.0 - 2.0)
            .collect();
        let bytes: Vec<u8> = bv.iter().flat_map(|x| x.to_le_bytes()).collect();
        let close = |x: f32, y: f32| (x - y).abs() <= 1e-3 * (1.0 + y.abs());
        assert!(
            close(
                neon.cosine_distance_f32_bytes(&a, &bytes).expect("n"),
                scalar.cosine_distance_f32_bytes(&a, &bytes).expect("s")
            ),
            "cos n={n}"
        );
        assert!(
            close(
                neon.euclidean_distance_f32_bytes(&a, &bytes).expect("n"),
                scalar.euclidean_distance_f32_bytes(&a, &bytes).expect("s")
            ),
            "euc n={n}"
        );
        assert!(
            close(
                neon.dot_product_distance_f32_bytes(&a, &bytes).expect("n"),
                scalar
                    .dot_product_distance_f32_bytes(&a, &bytes)
                    .expect("s")
            ),
            "dot n={n}"
        );
    }
}
