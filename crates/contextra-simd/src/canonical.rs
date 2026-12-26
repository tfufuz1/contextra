// FILE-CONTEXT
// ZWECK: Kanonischer, ISA-unabhängiger, FMA-freier f64-Reduktionspfad und exakte i32-SQ8-Akkumulation (B-58a).
// INVARIANTEN: 8 interleavte f64-Akkumulatoren, fester Endbaum, kein `mul_add` (FMA-frei),
// bitgleiche Ergebnisse auf x86_64 (AVX-512, AVX2, Scalar) und aarch64 (NEON).

//! # Modul `canonical`
//!
//! **Ring-Zugehörigkeit:** Ring 0.
//!
//! **Zweck:**
//! Garantiert bit-identische Rankings zwischen allen ISAs (`B-58`, Produktversprechen 4):
//! 1. **SQ8-Bulk-Scan:** Exakte `i32`-Akkumulation (`u8 × i8 -> i32`); Ganzzahl-Addition ist
//!    assoziativ und daher bitgleich auf jeder Architektur.
//! 2. **Top-`3·k`-Rescoring (`f32`):** Feste 8 interleavte `f64`-Akkumulatoren ohne FMA
//!    (`f64::mul_add` verboten; Rust kontrahiert `*` und `+` standardmäßig nicht),
//!    mit festem binärem Endbaum `(((s0+s1)+(s2+s3))+((s4+s5)+(s6+s7)))`.
//!
//! **Hinweis:** Die schnellen `f32`-SIMD-Kernel (`src/kernels/`) sind nicht Teil der
//! Bitgleichheitszusage; die Zusage gilt für Rankings über diesen kanonischen Pfad.

use crate::metric::KernelMetric;

/// Fester binärer Endbaum für 8 `f64`-Akkumulatoren (ISA-unabhängig).
#[inline]
fn reduce8(s: [f64; 8]) -> f64 {
    let l = (s[0] + s[1]) + (s[2] + s[3]);
    let r = (s[4] + s[5]) + (s[6] + s[7]);
    l + r
}

/// Kanonisches, FMA-freies `f64`-Skalarprodukt `Σ aᵢ·bᵢ` über 8 interleavte Akkumulatoren.
///
/// Das Reststück (`len % 8`) wird deterministisch nach `i % 8` in dieselben 8 Bahnen gefaltet.
#[inline]
pub fn canonical_dot_f64(a: &[f32], b: &[f32]) -> f64 {
    let mut s = [0.0f64; 8];
    let len = a.len().min(b.len());
    let full = len - (len % 8);
    let mut i = 0usize;
    while i < full {
        if let (Some(ac), Some(bc)) = (a.get(i..i + 8), b.get(i..i + 8)) {
            if let (&[a0, a1, a2, a3, a4, a5, a6, a7], &[b0, b1, b2, b3, b4, b5, b6, b7]) = (ac, bc)
            {
                s[0] += f64::from(a0) * f64::from(b0);
                s[1] += f64::from(a1) * f64::from(b1);
                s[2] += f64::from(a2) * f64::from(b2);
                s[3] += f64::from(a3) * f64::from(b3);
                s[4] += f64::from(a4) * f64::from(b4);
                s[5] += f64::from(a5) * f64::from(b5);
                s[6] += f64::from(a6) * f64::from(b6);
                s[7] += f64::from(a7) * f64::from(b7);
            }
        }
        i += 8;
    }
    let mut lane = 0usize;
    while i < len {
        if let (Some(&x), Some(&y), Some(acc)) = (a.get(i), b.get(i), s.get_mut(lane)) {
            *acc += f64::from(x) * f64::from(y);
        }
        i += 1;
        lane += 1;
    }
    reduce8(s)
}

/// Kanonisches, FMA-freies `f64`-Normquadrat `‖a‖₂²` über 8 interleavte Akkumulatoren.
#[inline]
pub fn canonical_norm_sq_f64(a: &[f32]) -> f64 {
    let mut s = [0.0f64; 8];
    let len = a.len();
    let full = len - (len % 8);
    let mut i = 0usize;
    while i < full {
        if let Some(&[a0, a1, a2, a3, a4, a5, a6, a7]) = a.get(i..i + 8) {
            let (d0, d1, d2, d3) = (f64::from(a0), f64::from(a1), f64::from(a2), f64::from(a3));
            let (d4, d5, d6, d7) = (f64::from(a4), f64::from(a5), f64::from(a6), f64::from(a7));
            s[0] += d0 * d0;
            s[1] += d1 * d1;
            s[2] += d2 * d2;
            s[3] += d3 * d3;
            s[4] += d4 * d4;
            s[5] += d5 * d5;
            s[6] += d6 * d6;
            s[7] += d7 * d7;
        }
        i += 8;
    }
    let mut lane = 0usize;
    while i < len {
        if let (Some(&x), Some(acc)) = (a.get(i), s.get_mut(lane)) {
            let d = f64::from(x);
            *acc += d * d;
        }
        i += 1;
        lane += 1;
    }
    reduce8(s)
}

/// Kanonische, FMA-freie quadrierte euklidische Distanz `‖a − b‖₂²` in `f64`.
#[inline]
pub fn canonical_euclidean_sq_f64(a: &[f32], b: &[f32]) -> f64 {
    let mut s = [0.0f64; 8];
    let len = a.len().min(b.len());
    let full = len - (len % 8);
    let mut i = 0usize;
    while i < full {
        if let (Some(ac), Some(bc)) = (a.get(i..i + 8), b.get(i..i + 8)) {
            if let (&[a0, a1, a2, a3, a4, a5, a6, a7], &[b0, b1, b2, b3, b4, b5, b6, b7]) = (ac, bc)
            {
                let d0 = f64::from(a0) - f64::from(b0);
                let d1 = f64::from(a1) - f64::from(b1);
                let d2 = f64::from(a2) - f64::from(b2);
                let d3 = f64::from(a3) - f64::from(b3);
                let d4 = f64::from(a4) - f64::from(b4);
                let d5 = f64::from(a5) - f64::from(b5);
                let d6 = f64::from(a6) - f64::from(b6);
                let d7 = f64::from(a7) - f64::from(b7);
                s[0] += d0 * d0;
                s[1] += d1 * d1;
                s[2] += d2 * d2;
                s[3] += d3 * d3;
                s[4] += d4 * d4;
                s[5] += d5 * d5;
                s[6] += d6 * d6;
                s[7] += d7 * d7;
            }
        }
        i += 8;
    }
    let mut lane = 0usize;
    while i < len {
        if let (Some(&x), Some(&y), Some(acc)) = (a.get(i), b.get(i), s.get_mut(lane)) {
            let d = f64::from(x) - f64::from(y);
            *acc += d * d;
        }
        i += 1;
        lane += 1;
    }
    reduce8(s)
}

/// Kanonische, FMA-freie `f64`-Distanz für das Top-`3·k`-Rescoring (bitgleich über alle ISAs).
///
/// Bei ungleichen Längen zählt der gemeinsame Anfang; die Dimensionsprüfung liegt beim Aufrufer.
#[inline]
pub fn canonical_distance_f64(a: &[f32], b: &[f32], metric: KernelMetric) -> f64 {
    // Alle Metriken rechnen über denselben gemeinsamen Anfang; sonst gingen bei Cosine die
    // Normen über andere Elemente als das Skalarprodukt.
    let len = a.len().min(b.len());
    let (a, b) = (
        a.get(..len).unwrap_or_default(),
        b.get(..len).unwrap_or_default(),
    );
    match metric {
        KernelMetric::DotProduct => -canonical_dot_f64(a, b),
        KernelMetric::Euclidean => canonical_euclidean_sq_f64(a, b).sqrt(),
        KernelMetric::Cosine => {
            let na = canonical_norm_sq_f64(a);
            let nb = canonical_norm_sq_f64(b);
            if na == 0.0 || nb == 0.0 {
                return 1.0;
            }
            let dot = canonical_dot_f64(a, b);
            let denom = na.sqrt() * nb.sqrt();
            1.0 - (dot / denom).clamp(-1.0, 1.0)
        }
    }
}

/// Kanonisches, exaktes `u8 × i8 -> i32`-Skalarprodukt für den SQ8-Bulk-Scan.
#[inline]
pub fn canonical_dot_u8_i8_i32(query_i8: &[i8], code_u8: &[u8]) -> i32 {
    let mut acc = 0i32;
    for (&q, &c) in query_i8.iter().zip(code_u8.iter()) {
        acc = acc.wrapping_add(i32::from(c) * i32::from(q));
    }
    acc
}
