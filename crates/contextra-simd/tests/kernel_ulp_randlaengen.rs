//! I-SIMD-1: Dispatch-Kernel = Skalar-Referenz innerhalb fester Toleranz, inklusive der
//! Randlängen um die Registerbreiten (16) und die Zieldimension 384. Eingaben sind endlich
//! (Vorbedingung der Kernels, Prüfung liegt an der Einfügegrenze in `contextra-vector`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]

use contextra_simd::{
    cosine_distance, cosine_distance_scalar, dot_product_distance, dot_product_scalar,
    euclidean_distance, euclidean_distance_scalar,
};
use proptest::prelude::*;

const RAND_LAENGEN: [usize; 7] = [1, 15, 16, 17, 383, 384, 385];
/// Feste Grenze: FMA und Baumreduktion weichen vom skalaren Summationspfad nur minimal ab.
const REL_TOL: f32 = 1e-4;

fn nah(a: f32, b: f32) -> bool {
    (a - b).abs() <= REL_TOL * a.abs().max(b.abs()).max(1.0)
}

/// Skalarprodukt gegen exaktes `f64`-Orakel: Der Rundungsfehler einer Summation skaliert mit
/// der Konditionszahl Σ|aᵢ·bᵢ| (Higham-Mary-Schranke: |Δ| ∝ √n · u · Σ|aᵢbᵢ|, u = 2⁻²⁴),
/// nicht mit dem Auslöschungsergebnis.
fn dot_in_higham_schranke(a: &[f32], b: &[f32], gemessen: f32) -> bool {
    let exact: f64 = -a
        .iter()
        .zip(b)
        .map(|(p, q)| f64::from(*p) * f64::from(*q))
        .sum::<f64>();
    let abs_sum: f64 = a
        .iter()
        .zip(b)
        .map(|(p, q)| (f64::from(*p) * f64::from(*q)).abs())
        .sum();
    let u = f64::from(f32::EPSILON) * 0.5;
    let n_f = (a.len().max(1)) as f64;
    // Konservative Higham-Schranke für parallele Baumreduktion + FMA-Differenz
    let schranke = (4.0 * n_f.sqrt() * u * abs_sum).max(1e-6 * exact.abs()) + 1e-6;
    (f64::from(gemessen) - exact).abs() <= schranke
}

/// Deterministische Auslöschung: Summe nahe 0, Beträge groß. Muss gegen f64-Orakel bestehen.
#[test]
fn dot_auslöschung_bleibt_in_fehlerschranke() {
    let a: Vec<f32> = (0..385)
        .map(|i| if i % 2 == 0 { 9.7 } else { -9.7 })
        .collect();
    let b: Vec<f32> = (0..385).map(|i| 3.3 + (i % 7) as f32 * 1.1).collect();
    let d = dot_product_distance(&a, &b).expect("gleiche Längen");
    let r = dot_product_scalar(&a, &b);
    assert!(dot_in_higham_schranke(&a, &b, d), "dispatch dot={d}");
    assert!(dot_in_higham_schranke(&a, &b, r), "scalar dot={r}");
}

/// Expliziter 0-ULP-Tail-Test für Index `n - 1` auf allen Randlängen:
/// Isoliert das letzte Tail-Element und prüft bit-exakte Gleichheit (0 ULP) zum Skalar-Kernel.
#[test]
fn dot_tail_null_ulp_fuer_n_minus_1() {
    for &n in &RAND_LAENGEN {
        let mut a = vec![0.0f32; n];
        let mut b = vec![0.0f32; n];
        a[n - 1] = 3.25;
        b[n - 1] = -7.5;
        let d = dot_product_distance(&a, &b).expect("gleiche Längen");
        let r = dot_product_scalar(&a, &b);
        assert_eq!(
            d.to_bits(),
            r.to_bits(),
            "0-ULP-Tail-Abweichung bei n={n} (Index {}): dispatch={d} vs scalar={r}",
            n - 1
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn kernels_stimmen_mit_skalar_auf_randlaengen(
        idx in 0..RAND_LAENGEN.len(),
        buf_a in prop::collection::vec(-10.0f32..10.0, 385),
        buf_b in prop::collection::vec(-10.0f32..10.0, 385),
    ) {
        let n = RAND_LAENGEN[idx];
        let (a, b) = (&buf_a[..n], &buf_b[..n]);
        let cos = cosine_distance(a, b).expect("gleiche Längen");
        let euc = euclidean_distance(a, b).expect("gleiche Längen");
        let dot = dot_product_distance(a, b).expect("gleiche Längen");
        prop_assert!(nah(cos, cosine_distance_scalar(a, b)), "cos n={n}");
        prop_assert!(nah(euc, euclidean_distance_scalar(a, b)), "euc n={n}");
        prop_assert!(dot_in_higham_schranke(a, b, dot), "dot dispatch n={n}: {dot}");
        prop_assert!(dot_in_higham_schranke(a, b, dot_product_scalar(a, b)), "dot scalar n={n}");
    }
}
