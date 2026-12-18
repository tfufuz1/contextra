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

/// Skalarprodukt: Der Rundungsfehler einer Summation skaliert mit Σ|aᵢ·bᵢ| (Higham: |Δ| ≤ n·u·Σ|aᵢbᵢ|),
/// nicht mit dem Ergebnis. Bei Auslöschung (Summe nahe 0) wäre eine rein relative Grenze
/// unerfüllbar. Zwei unabhängige Summationsreihenfolgen: Faktor 2·n·ε als Schranke.
fn dot_nah(a: &[f32], b: &[f32], x: f32, y: f32) -> bool {
    let betrag: f32 = a.iter().zip(b).map(|(p, q)| (p * q).abs()).sum();
    (x - y).abs() <= nah_grenze(x, y).max(2.0 * a.len() as f32 * f32::EPSILON * betrag)
}

fn nah_grenze(a: f32, b: f32) -> f32 {
    REL_TOL * a.abs().max(b.abs()).max(1.0)
}

/// Deterministische Auslöschung: Summe exakt 0, Beträge groß. Muss mit der Fehlerschranke bestehen.
#[test]
fn dot_auslöschung_bleibt_in_fehlerschranke() {
    let a: Vec<f32> = (0..385).map(|i| if i % 2 == 0 { 9.7 } else { -9.7 }).collect();
    let b: Vec<f32> = (0..385).map(|i| 3.3 + (i % 7) as f32 * 1.1).collect();
    let d = dot_product_distance(&a, &b).expect("gleiche Längen");
    let r = dot_product_scalar(&a, &b);
    assert!(dot_nah(&a, &b, d, r), "dot {d} vs {r}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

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
        prop_assert!(dot_nah(a, b, dot, dot_product_scalar(a, b)), "dot n={n}");
    }
}
