//! B-252 Differenztests für `batch_dot_u8_i8_x4`, `euclidean_distance_sq_f32_u8`
//! und fused `validate_and_norm_sq` (Exponentenmaske `0x7F80_0000` + L2-Norm).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_simd::{
    batch_dot_u8_i8_x4, batch_dot_u8_i8_x4_scalar, euclidean_distance_sq_f32_u8,
    validate_and_norm_sq, validate_and_norm_sq_scalar, Dispatcher, SimdTarget,
};

fn lcg(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

#[test]
fn batch_dot_u8_i8_x4_extremwerte_ohne_saettigung() {
    for n in [1usize, 7, 15, 16, 17, 31, 32, 64, 128, 384, 768, 1536] {
        let q_pos = vec![127i8; n];
        let q_neg = vec![-128i8; n];
        let v_max = vec![255u8; n];
        let v_zero = vec![0u8; n];
        let v_mid = vec![128u8; n];
        let v_one = vec![1u8; n];

        let mut got_pos = [0i32; 4];
        let mut ref_pos = [0i32; 4];
        batch_dot_u8_i8_x4(&q_pos, [&v_max, &v_zero, &v_mid, &v_one], &mut got_pos)
            .expect("gleiche Länge");
        batch_dot_u8_i8_x4_scalar(&q_pos, [&v_max, &v_zero, &v_mid, &v_one], &mut ref_pos);
        assert_eq!(got_pos, ref_pos, "pos extreme n={n}");
        assert_eq!(got_pos[0], (255 * 127) * n as i32, "exakte Summe pos n={n}");

        let mut got_neg = [0i32; 4];
        let mut ref_neg = [0i32; 4];
        batch_dot_u8_i8_x4(&q_neg, [&v_max, &v_zero, &v_mid, &v_one], &mut got_neg)
            .expect("gleiche Länge");
        batch_dot_u8_i8_x4_scalar(&q_neg, [&v_max, &v_zero, &v_mid, &v_one], &mut ref_neg);
        assert_eq!(got_neg, ref_neg, "neg extreme n={n}");
        assert_eq!(
            got_neg[0],
            (255 * -128) * n as i32,
            "exakte Summe neg n={n}"
        );
    }
}

#[test]
fn batch_dot_u8_i8_x4_differenz_gegen_skalar() {
    let mut seed = 0xB252_u64;
    let lens: Vec<usize> = (1..=130).chain([384, 768, 1536]).collect();
    for n in lens {
        let q: Vec<i8> = (0..n)
            .map(|_| ((lcg(&mut seed) >> 56) as u8) as i8)
            .collect();
        let v0: Vec<u8> = (0..n).map(|_| (lcg(&mut seed) >> 56) as u8).collect();
        let v1: Vec<u8> = (0..n).map(|_| (lcg(&mut seed) >> 56) as u8).collect();
        let v2: Vec<u8> = (0..n).map(|_| (lcg(&mut seed) >> 56) as u8).collect();
        let v3: Vec<u8> = (0..n).map(|_| (lcg(&mut seed) >> 56) as u8).collect();

        let mut ref_out = [0i32; 4];
        batch_dot_u8_i8_x4_scalar(&q, [&v0, &v1, &v2, &v3], &mut ref_out);

        let mut auto_out = [0i32; 4];
        batch_dot_u8_i8_x4(&q, [&v0, &v1, &v2, &v3], &mut auto_out).expect("ok");
        assert_eq!(auto_out, ref_out, "auto vs scalar n={n}");

        let scalar_out = {
            let mut out = [0i32; 4];
            Dispatcher::new(SimdTarget::Scalar)
                .batch_dot_u8_i8_x4(&q, [&v0, &v1, &v2, &v3], &mut out)
                .expect("ok");
            out
        };
        assert_eq!(scalar_out, ref_out, "dispatch scalar n={n}");
    }
}

#[test]
fn euclidean_sq_f32_u8_differenz_gegen_skalar() {
    let mut seed = 0xE0C1_u64;
    for n in [1usize, 3, 7, 8, 9, 15, 16, 17, 64, 384, 768] {
        let a: Vec<f32> = (0..n)
            .map(|_| ((lcg(&mut seed) >> 40) as f32) / 1e6 - 8.0)
            .collect();
        let b: Vec<u8> = (0..n).map(|_| (lcg(&mut seed) >> 56) as u8).collect();
        let alphas: Vec<f32> = (0..n)
            .map(|_| 0.001 + ((lcg(&mut seed) >> 48) as f32) / 1e6)
            .collect();
        let mins: Vec<f32> = (0..n)
            .map(|_| -1.0 + ((lcg(&mut seed) >> 48) as f32) / 1e5)
            .collect();

        let got = euclidean_distance_sq_f32_u8(&a, &b, &alphas, &mins);
        let expected =
            contextra_simd::kernels::scalar::euclidean_distance_sq_f32_u8(&a, &b, &alphas, &mins);
        let tol = 1e-4 * expected.abs().max(1.0);
        assert!(
            (got - expected).abs() <= tol,
            "n={n}: got={got} expected={expected} tol={tol}"
        );
    }
}

#[test]
fn validate_and_norm_sq_erkennt_nan_und_inf_und_berechnet_norm() {
    for n in [0usize, 1, 3, 4, 7, 8, 9, 15, 16, 17, 384, 768] {
        let v: Vec<f32> = (0..n).map(|i| (i as f32 * 0.13).sin()).collect();
        let got = validate_and_norm_sq(&v).expect("endlicher Vektor");
        let ref_v = validate_and_norm_sq_scalar(&v).expect("scalar endlich");
        let tol = 1e-5 * ref_v.abs().max(1.0);
        assert!((got - ref_v).abs() <= tol, "n={n}: got={got} ref={ref_v}");

        if n > 0 {
            for pos in [0, n / 2, n - 1] {
                for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
                    let mut vb = v.clone();
                    vb[pos] = bad;
                    assert_eq!(validate_and_norm_sq(&vb), None, "n={n} pos={pos} bad={bad}");
                    assert_eq!(validate_and_norm_sq_scalar(&vb), None);
                }
            }
        }
    }
}
