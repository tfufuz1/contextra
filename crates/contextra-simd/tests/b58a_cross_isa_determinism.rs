//! B-58a: Cross-ISA-Determinismus für den kanonischen SQ8-`i32`- und FMA-freien `f64`-Rescoring-Pfad.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_simd::{
    canonical_distance_f64, canonical_dot_f64, canonical_dot_u8_i8_i32, Dispatcher, KernelMetric,
    SimdTarget,
};

fn lcg(seed: &mut u64) -> u64 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *seed
}

/// Minimaler, abhängigkeitsfreier SHA-256 (FIPS 180-4) für bitgleiche Ranking-Digests.
fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                chunk[4 * i],
                chunk[4 * i + 1],
                chunk[4 * i + 2],
                chunk[4 * i + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn target_verfuegbar(t: SimdTarget) -> bool {
    match t {
        SimdTarget::Scalar => true,
        #[cfg(target_arch = "x86_64")]
        SimdTarget::Avx2 => is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma"),
        #[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]
        SimdTarget::Avx512 => is_x86_feature_detected!("avx512f"),
        #[cfg(target_arch = "aarch64")]
        SimdTarget::Neon => std::arch::is_aarch64_feature_detected!("neon"),
        _ => false,
    }
}

#[test]
fn canonical_dot_ist_fma_frei_bitgleich() {
    // Werte, bei denen FMA vs. getrenntes Runden (mul dann add) nachweislich abweichen:
    let a = [
        1.0f32 + f32::EPSILON,
        1.0,
        -1.0,
        0.3,
        0.7,
        -1.1,
        2.3,
        -0.5,
        0.1,
    ];
    let b = [
        1.0f32 - f32::EPSILON,
        1e-16,
        1.0,
        0.9,
        -0.4,
        1.7,
        -0.2,
        0.8,
        0.3,
    ];
    let got = canonical_dot_f64(&a, &b);
    let mut s = [0.0f64; 8];
    for (i, (&x, &y)) in a.iter().zip(b.iter()).enumerate() {
        s[i % 8] += f64::from(x) * f64::from(y);
    }
    let expected = ((s[0] + s[1]) + (s[2] + s[3])) + ((s[4] + s[5]) + (s[6] + s[7]));
    assert_eq!(got.to_bits(), expected.to_bits());
}

#[test]
fn ranking_sha256_gleich_ueber_alle_isas() {
    let targets = [
        SimdTarget::Scalar,
        SimdTarget::Avx2,
        SimdTarget::Avx512,
        SimdTarget::Neon,
    ];
    let k = 10usize;
    let mut baseline: Option<[u8; 32]> = None;

    for target in targets {
        if !target_verfuegbar(target) {
            eprintln!("Ungeprüft: {target:?} (auf diesem Host nicht verfügbar)");
            continue;
        }
        let disp = Dispatcher::new(target);
        let mut digest_input = Vec::new();
        for &dim in &[384usize, 768, 1536] {
            let mut seed = 0x58A0_u64 ^ dim as u64;
            let n_docs = 64usize;
            let q_i8: Vec<i8> = (0..dim)
                .map(|_| ((lcg(&mut seed) >> 56) as u8) as i8)
                .collect();
            let q_f32: Vec<f32> = (0..dim)
                .map(|_| ((lcg(&mut seed) >> 40) as f32) / 1e6 - 8.0)
                .collect();
            let mut docs_u8 = Vec::with_capacity(n_docs);
            let mut docs_f32 = Vec::with_capacity(n_docs);
            for _ in 0..n_docs {
                docs_u8.push(
                    (0..dim)
                        .map(|_| (lcg(&mut seed) >> 56) as u8)
                        .collect::<Vec<_>>(),
                );
                docs_f32.push(
                    (0..dim)
                        .map(|_| ((lcg(&mut seed) >> 40) as f32) / 1e6 - 8.0)
                        .collect::<Vec<_>>(),
                );
            }

            // 1. SQ8-Bulk-Scan: exakt i32 über Dispatcher::batch_dot_u8_i8_x4
            let mut coarse: Vec<(i32, u32)> = Vec::with_capacity(n_docs);
            let mut batch_idx = 0usize;
            while batch_idx + 4 <= n_docs {
                let mut out = [0i32; 4];
                disp.batch_dot_u8_i8_x4(
                    &q_i8,
                    [
                        &docs_u8[batch_idx],
                        &docs_u8[batch_idx + 1],
                        &docs_u8[batch_idx + 2],
                        &docs_u8[batch_idx + 3],
                    ],
                    &mut out,
                )
                .expect("batch_dot");
                for j in 0..4 {
                    let expected = canonical_dot_u8_i8_i32(&q_i8, &docs_u8[batch_idx + j]);
                    assert_eq!(
                        out[j],
                        expected,
                        "{target:?} dim={dim} doc={}",
                        batch_idx + j
                    );
                    coarse.push((-out[j], (batch_idx + j) as u32));
                }
                batch_idx += 4;
            }
            coarse.sort_unstable_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
            coarse.truncate(3 * k);

            // 2. Top-3k-Rescoring über kanonischen FMA-freien f64-Pfad + Tie-Break (Distanz, Slot)
            for metric in [
                KernelMetric::Cosine,
                KernelMetric::Euclidean,
                KernelMetric::DotProduct,
            ] {
                let mut ranked: Vec<(f64, u32)> = coarse
                    .iter()
                    .map(|&(_, slot)| {
                        let d = canonical_distance_f64(&q_f32, &docs_f32[slot as usize], metric);
                        (d, slot)
                    })
                    .collect();
                ranked.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
                ranked.truncate(k);
                for (d, slot) in ranked {
                    digest_input.extend_from_slice(&slot.to_le_bytes());
                    digest_input.extend_from_slice(&d.to_bits().to_le_bytes());
                }
            }
        }
        let hash = sha256(&digest_input);
        match baseline {
            None => baseline = Some(hash),
            Some(ref exp) => assert_eq!(&hash, exp, "SHA-256-Abweichung für {target:?}"),
        }
    }
    assert!(baseline.is_some());
}

#[test]
fn batch_dot_u8_u8_x4_bitgleich_und_cosine_parts_paritaet() {
    let scalar = Dispatcher::new(SimdTarget::Scalar);
    let targets = [SimdTarget::Avx2, SimdTarget::Avx512, SimdTarget::Neon];

    for &dim in &[0usize, 1, 15, 16, 17, 31, 32, 33, 384, 1536] {
        let mut seed = 0xB004_u64 ^ dim as u64;
        let q_u8: Vec<u8> = (0..dim).map(|_| (lcg(&mut seed) >> 56) as u8).collect();
        let v0: Vec<u8> = (0..dim).map(|_| (lcg(&mut seed) >> 56) as u8).collect();
        let v1: Vec<u8> = (0..dim).map(|_| (lcg(&mut seed) >> 56) as u8).collect();
        let v2: Vec<u8> = vec![255u8; dim];
        let v3: Vec<u8> = vec![0u8; dim];
        let q_f32: Vec<f32> = (0..dim)
            .map(|_| ((lcg(&mut seed) >> 40) as f32) / 1e7 - 0.5)
            .collect();
        let inv_s: Vec<f32> = (0..dim)
            .map(|_| 0.001 + ((lcg(&mut seed) >> 48) as f32) / 1e7)
            .collect();
        let mins: Vec<f32> = (0..dim)
            .map(|_| ((lcg(&mut seed) >> 48) as f32) / 1e6 - 0.5)
            .collect();

        let mut exp_u32 = [0u32; 4];
        scalar
            .batch_dot_u8_u8_x4(&q_u8, [&v0, &v1, &v2, &v3], &mut exp_u32)
            .expect("scalar batch_dot_u8_u8_x4");
        let exp_asym = scalar
            .cosine_parts_f32_u8_scaled(&q_f32, &v0, &inv_s, &mins)
            .expect("scalar cosine_parts_f32_u8_scaled");
        let exp_sym = scalar
            .cosine_parts_u8_u8_scaled(&q_u8, &v0, &inv_s, &mins)
            .expect("scalar cosine_parts_u8_u8_scaled");

        // Extremwerttest: alle 255 × 255
        let q_max = vec![255u8; dim];
        let mut exp_max = [0u32; 4];
        scalar
            .batch_dot_u8_u8_x4(&q_max, [&v2, &v2, &v2, &v2], &mut exp_max)
            .expect("scalar max");

        for target in targets {
            if !target_verfuegbar(target) {
                continue;
            }
            let disp = Dispatcher::new(target);
            let mut got = [0u32; 4];
            disp.batch_dot_u8_u8_x4(&q_u8, [&v0, &v1, &v2, &v3], &mut got)
                .expect("target batch_dot_u8_u8_x4");
            assert_eq!(got, exp_u32, "{target:?} dim={dim}");

            let mut got_max = [0u32; 4];
            disp.batch_dot_u8_u8_x4(&q_max, [&v2, &v2, &v2, &v2], &mut got_max)
                .expect("target max");
            assert_eq!(got_max, exp_max, "{target:?} max dim={dim}");

            let got_asym = disp
                .cosine_parts_f32_u8_scaled(&q_f32, &v0, &inv_s, &mins)
                .expect("target cosine_parts_f32_u8_scaled");
            let tol = 1e-4 * (dim.max(1) as f32).sqrt();
            assert!(
                (got_asym.dot - exp_asym.dot).abs() <= tol,
                "{target:?} asym dot dim={dim}: {} vs {}",
                got_asym.dot,
                exp_asym.dot
            );
            assert!(
                (got_asym.norm_a_sq - exp_asym.norm_a_sq).abs() <= tol,
                "{target:?} asym na dim={dim}: {} vs {}",
                got_asym.norm_a_sq,
                exp_asym.norm_a_sq
            );
            assert!(
                (got_asym.norm_b_sq - exp_asym.norm_b_sq).abs() <= tol,
                "{target:?} asym nb dim={dim}: {} vs {}",
                got_asym.norm_b_sq,
                exp_asym.norm_b_sq
            );

            let got_sym = disp
                .cosine_parts_u8_u8_scaled(&q_u8, &v0, &inv_s, &mins)
                .expect("target cosine_parts_u8_u8_scaled");
            assert!(
                (got_sym.dot - exp_sym.dot).abs() <= tol,
                "{target:?} sym dot dim={dim}: {} vs {}",
                got_sym.dot,
                exp_sym.dot
            );
            assert!(
                (got_sym.norm_a_sq - exp_sym.norm_a_sq).abs() <= tol,
                "{target:?} sym na dim={dim}: {} vs {}",
                got_sym.norm_a_sq,
                exp_sym.norm_a_sq
            );
            assert!(
                (got_sym.norm_b_sq - exp_sym.norm_b_sq).abs() <= tol,
                "{target:?} sym nb dim={dim}: {} vs {}",
                got_sym.norm_b_sq,
                exp_sym.norm_b_sq
            );
        }
    }
}
