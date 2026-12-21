// FILE-CONTEXT
// ZWECK: AVX2 SIMD-Intrinsics für f32, f32_bytes und u8 Distanzberechnungen.
// INVARIANTEN: Target-Feature "avx2", "fma" vor Aufruf via Feature-Check verifiziert.

//! # Modul `kernels::avx2`
//!
//! **Ring-Zugehörigkeit:** Ring 0 (Unsafe-Insel).
//!
//! **Zweck:**
//! Hochoptimierte Vektordistanzberechnung auf x86_64-Prozessoren mit AVX2 (Advanced Vector Extensions 2)
//! und FMA (Fused Multiply-Add).
//! AVX2 operiert auf 256-Bit YMM-Vektorregistern:
//! - Verarbeitet 8 x `f32` (8 x 32-Bit = 256 Bit) parallel pro Taktzyklus (`_mm256_loadu_ps`, `_mm256_fmadd_ps`).
//! - Verarbeitet bis zu 32 x `u8` parallel mit vorzeichenloser Multiplikation und Akkumulation (`_mm256_maddubs_epi16`).
//!
//! **Sicherheitsgarantien (Safety-Invariante):**
//! Alle Funktionen in diesem Modul sind als `pub(crate) unsichere Funktionen` deklariert und mit
//! `#[target_feature(enable = "avx2", enable = "fma")]` versehen. Der Aufruf darf ausschließlich
//! über das sichere Runtime-Dispatch-System in `dispatch.rs` nach Prüfung der CPU-Befehlssatzerweiterung erfolgen.

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[cfg(target_arch = "x86_64")]
use crate::kernels::scalar::{CosineSimilarityPartsF32U8, CosineSimilarityPartsU8};

// ANCHOR[contextra-simd:AVX2-COSINE-F32]
/// Calculates cosine distance between two float vectors using AVX2 and FMA instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx2` and `fma` instruction set extensions.
/// 2. `a` and `b` have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_distance_avx2(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // 2-fach entrollte Akkumulatoren (6 unabhängige __m256-Register, 16 f32/Iteration)
    // vermeiden FMA-Pipeline-Stalls ohne YMM-Register-Spilling.
    // SAFETY: Target features `avx2` and `fma` are verified by caller and enabled on function attribute.
    let mut dot_v0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut dot_v1 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut norm_a_v0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut norm_a_v1 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut norm_b_v0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut norm_b_v1 = unsafe { _mm256_setzero_ps() };

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` and `len == a.len() == b.len()` guarantee 16 readable `f32`s from `i`.
        let (va0, vb0, va1, vb1) = unsafe {
            (
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b.as_ptr().add(i)),
                _mm256_loadu_ps(a.as_ptr().add(i + 8)),
                _mm256_loadu_ps(b.as_ptr().add(i + 8)),
            )
        };

        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        dot_v0 = unsafe { _mm256_fmadd_ps(va0, vb0, dot_v0) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        dot_v1 = unsafe { _mm256_fmadd_ps(va1, vb1, dot_v1) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_a_v0 = unsafe { _mm256_fmadd_ps(va0, va0, norm_a_v0) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_a_v1 = unsafe { _mm256_fmadd_ps(va1, va1, norm_a_v1) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_b_v0 = unsafe { _mm256_fmadd_ps(vb0, vb0, norm_b_v0) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_b_v1 = unsafe { _mm256_fmadd_ps(vb1, vb1, norm_b_v1) };

        i += 16;
    }

    // SAFETY: Target feature `avx2` is enabled and all registers are valid `__m256`.
    let mut dot_v = unsafe { _mm256_add_ps(dot_v0, dot_v1) };
    // SAFETY: Target feature `avx2` is enabled and all registers are valid `__m256`.
    let mut norm_a_v = unsafe { _mm256_add_ps(norm_a_v0, norm_a_v1) };
    // SAFETY: Target feature `avx2` is enabled and all registers are valid `__m256`.
    let mut norm_b_v = unsafe { _mm256_add_ps(norm_b_v0, norm_b_v1) };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` where `len == a.len() == b.len()` guarantees 8 readable `f32`s from `i`.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b.as_ptr().add(i)),
            )
        };

        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        dot_v = unsafe { _mm256_fmadd_ps(va, vb, dot_v) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_a_v = unsafe { _mm256_fmadd_ps(va, va, norm_a_v) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_b_v = unsafe { _mm256_fmadd_ps(vb, vb, norm_b_v) };

        i += 8;
    }

    // SAFETY: Target feature `avx2` is enabled and `dot_v`, `norm_a_v`, `norm_b_v` are valid `__m256` vector registers.
    let (mut dot, mut norm_a, mut norm_b) = unsafe {
        (
            hsum256_ps_avx(dot_v),
            hsum256_ps_avx(norm_a_v),
            hsum256_ps_avx(norm_b_v),
        )
    };

    while i < len {
        // SAFETY: `i < len` where `len == a.len() == b.len()` guarantees `i` is within bounds of slices `a` and `b`.
        let (x, y) = unsafe { (*a.get_unchecked(i), *b.get_unchecked(i)) };
        dot += x * y;
        norm_a += x * x;
        norm_b += y * y;
        i += 1;
    }

    if norm_a == 0.0 || norm_b == 0.0 {
        return 1.0;
    }

    let denom = norm_a.sqrt() * norm_b.sqrt();
    let sim = (dot / denom).clamp(-1.0, 1.0);
    1.0 - sim
}

// ANCHOR[contextra-simd:AVX2-EUCLIDEAN-F32]
/// Calculates Euclidean distance between two float vectors using AVX2 and FMA instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx2` and `fma` instruction set extensions.
/// 2. `a` and `b` have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn euclidean_distance_avx2(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // 4-fach entrollte Akkumulatoren (32 f32/Iteration) zur Sättigung beider FMA-Ports.
    // SAFETY: Target features `avx2` and `fma` are verified by caller and enabled on function attribute.
    let mut sum0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum1 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum2 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum3 = unsafe { _mm256_setzero_ps() };

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` where `len == a.len() == b.len()` guarantees 32 readable `f32`s from `i`.
        unsafe {
            let d0 = _mm256_sub_ps(
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b.as_ptr().add(i)),
            );
            let d1 = _mm256_sub_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 8)),
                _mm256_loadu_ps(b.as_ptr().add(i + 8)),
            );
            let d2 = _mm256_sub_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 16)),
                _mm256_loadu_ps(b.as_ptr().add(i + 16)),
            );
            let d3 = _mm256_sub_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 24)),
                _mm256_loadu_ps(b.as_ptr().add(i + 24)),
            );
            sum0 = _mm256_fmadd_ps(d0, d0, sum0);
            sum1 = _mm256_fmadd_ps(d1, d1, sum1);
            sum2 = _mm256_fmadd_ps(d2, d2, sum2);
            sum3 = _mm256_fmadd_ps(d3, d3, sum3);
        }
        i += 32;
    }

    // SAFETY: Target feature `avx2` is enabled and `sum0..sum3` are valid `__m256` registers.
    let mut sum_v = unsafe {
        let s01 = _mm256_add_ps(sum0, sum1);
        let s23 = _mm256_add_ps(sum2, sum3);
        _mm256_add_ps(s01, s23)
    };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` where `len == a.len() == b.len()` guarantees 8 readable `f32`s from `i`.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b.as_ptr().add(i)),
            )
        };
        // SAFETY: Target feature `avx2` is enabled and `va`, `vb` are valid `__m256` vector registers.
        let diff = unsafe { _mm256_sub_ps(va, vb) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        sum_v = unsafe { _mm256_fmadd_ps(diff, diff, sum_v) };

        i += 8;
    }

    // SAFETY: Target feature `avx2` is enabled and `sum_v` is a valid `__m256` vector register.
    let mut sum = unsafe { hsum256_ps_avx(sum_v) };

    while i < len {
        // SAFETY: `i < len` where `len == a.len() == b.len()` guarantees `i` is within bounds of slices `a` and `b`.
        let (x, y) = unsafe { (*a.get_unchecked(i), *b.get_unchecked(i)) };
        let diff = x - y;
        sum += diff * diff;
        i += 1;
    }

    sum.sqrt()
}

// ANCHOR[contextra-simd:AVX2-DOT-F32]
/// Calculates dot product between two float vectors using AVX2 and FMA instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx2` and `fma` instruction set extensions.
/// 2. `a` and `b` have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn dot_product_avx2(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // 4-fach entrollte Akkumulatoren (32 f32/Iteration) zur Sättigung beider FMA-Ports.
    // SAFETY: Target features `avx2` and `fma` are verified by caller and enabled on function attribute.
    let mut sum0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum1 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum2 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum3 = unsafe { _mm256_setzero_ps() };

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` where `len == a.len() == b.len()` guarantees 32 readable `f32`s from `i`.
        unsafe {
            sum0 = _mm256_fmadd_ps(
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b.as_ptr().add(i)),
                sum0,
            );
            sum1 = _mm256_fmadd_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 8)),
                _mm256_loadu_ps(b.as_ptr().add(i + 8)),
                sum1,
            );
            sum2 = _mm256_fmadd_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 16)),
                _mm256_loadu_ps(b.as_ptr().add(i + 16)),
                sum2,
            );
            sum3 = _mm256_fmadd_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 24)),
                _mm256_loadu_ps(b.as_ptr().add(i + 24)),
                sum3,
            );
        }
        i += 32;
    }

    // SAFETY: Target feature `avx2` is enabled and `sum0..sum3` are valid `__m256` registers.
    let mut dot_v = unsafe {
        let s01 = _mm256_add_ps(sum0, sum1);
        let s23 = _mm256_add_ps(sum2, sum3);
        _mm256_add_ps(s01, s23)
    };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` where `len == a.len() == b.len()` guarantees 8 readable `f32`s from `i`.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b.as_ptr().add(i)),
            )
        };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        dot_v = unsafe { _mm256_fmadd_ps(va, vb, dot_v) };

        i += 8;
    }

    // SAFETY: Target feature `avx2` is enabled and `dot_v` is a valid `__m256` vector register.
    let mut dot = unsafe { hsum256_ps_avx(dot_v) };

    while i < len {
        // SAFETY: `i < len` where `len == a.len() == b.len()` guarantees `i` is within bounds of slices `a` and `b`.
        let (x, y) = unsafe { (*a.get_unchecked(i), *b.get_unchecked(i)) };
        dot += x * y;
        i += 1;
    }

    -dot
}

// ANCHOR[contextra-simd:AVX2-COSINE-F32-BYTES]
/// Calculates cosine distance between an f32 vector and raw LE f32 bytes using AVX2 and FMA instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx2` and `fma` instruction set extensions.
/// 2. `b_bytes` contains at least `a.len() * 4` readable bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_distance_f32_bytes_avx2(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // 2-fach entrollte Akkumulatoren (6 unabhängige __m256-Register, 16 f32/Iteration).
    // SAFETY: Target features `avx2` and `fma` are verified by caller and enabled on function attribute.
    let mut dot_v0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut dot_v1 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut norm_a_v0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut norm_a_v1 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut norm_b_v0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut norm_b_v1 = unsafe { _mm256_setzero_ps() };

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` and `b_bytes.len() >= a.len() * 4` guarantee 64 readable bytes in `b_bytes` from `i * 4`.
        let (va0, vb0, va1, vb1) = unsafe {
            (
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b_bytes.as_ptr().add(i * 4) as *const f32),
                _mm256_loadu_ps(a.as_ptr().add(i + 8)),
                _mm256_loadu_ps(b_bytes.as_ptr().add((i + 8) * 4) as *const f32),
            )
        };

        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        dot_v0 = unsafe { _mm256_fmadd_ps(va0, vb0, dot_v0) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        dot_v1 = unsafe { _mm256_fmadd_ps(va1, vb1, dot_v1) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_a_v0 = unsafe { _mm256_fmadd_ps(va0, va0, norm_a_v0) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_a_v1 = unsafe { _mm256_fmadd_ps(va1, va1, norm_a_v1) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_b_v0 = unsafe { _mm256_fmadd_ps(vb0, vb0, norm_b_v0) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_b_v1 = unsafe { _mm256_fmadd_ps(vb1, vb1, norm_b_v1) };

        i += 16;
    }

    // SAFETY: Target feature `avx2` is enabled and all registers are valid `__m256`.
    let mut dot_v = unsafe { _mm256_add_ps(dot_v0, dot_v1) };
    // SAFETY: Target feature `avx2` is enabled and all registers are valid `__m256`.
    let mut norm_a_v = unsafe { _mm256_add_ps(norm_a_v0, norm_a_v1) };
    // SAFETY: Target feature `avx2` is enabled and all registers are valid `__m256`.
    let mut norm_b_v = unsafe { _mm256_add_ps(norm_b_v0, norm_b_v1) };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` and `b_bytes.len() >= a.len() * 4` guarantee 32 readable bytes from `i * 4`.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b_bytes.as_ptr().add(i * 4) as *const f32),
            )
        };

        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        dot_v = unsafe { _mm256_fmadd_ps(va, vb, dot_v) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_a_v = unsafe { _mm256_fmadd_ps(va, va, norm_a_v) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        norm_b_v = unsafe { _mm256_fmadd_ps(vb, vb, norm_b_v) };

        i += 8;
    }

    // SAFETY: Target feature `avx2` is enabled and `dot_v`, `norm_a_v`, `norm_b_v` are valid `__m256` vector registers.
    let (mut dot, mut norm_a, mut norm_b) = unsafe {
        (
            hsum256_ps_avx(dot_v),
            hsum256_ps_avx(norm_a_v),
            hsum256_ps_avx(norm_b_v),
        )
    };

    while i < len {
        // SAFETY: `i < len` and `b_bytes.len() >= a.len() * 4` guarantee indices are within bounds of `a` and `b_bytes`.
        let (x, b_val) = unsafe {
            (
                *a.get_unchecked(i),
                f32::from_le_bytes([
                    *b_bytes.get_unchecked(i * 4),
                    *b_bytes.get_unchecked(i * 4 + 1),
                    *b_bytes.get_unchecked(i * 4 + 2),
                    *b_bytes.get_unchecked(i * 4 + 3),
                ]),
            )
        };
        dot += x * b_val;
        norm_a += x * x;
        norm_b += b_val * b_val;
        i += 1;
    }

    if norm_a == 0.0 || norm_b == 0.0 {
        return 1.0;
    }

    let denom = norm_a.sqrt() * norm_b.sqrt();
    let sim = (dot / denom).clamp(-1.0, 1.0);
    1.0 - sim
}

// ANCHOR[contextra-simd:AVX2-EUCLIDEAN-F32-BYTES]
/// Calculates Euclidean distance between an f32 vector and raw LE f32 bytes using AVX2 and FMA instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx2` and `fma` instruction set extensions.
/// 2. `b_bytes` contains at least `a.len() * 4` readable bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn euclidean_distance_f32_bytes_avx2(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // 4-fach entrollte Akkumulatoren (32 f32/Iteration), identische Schleifenstruktur wie euclidean_distance_avx2.
    // SAFETY: Target features `avx2` and `fma` are verified by caller and enabled on function attribute.
    let mut sum0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum1 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum2 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum3 = unsafe { _mm256_setzero_ps() };

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` and `b_bytes.len() >= a.len() * 4` guarantee 128 readable bytes in `b_bytes` from `i * 4`.
        unsafe {
            let bp = b_bytes.as_ptr().add(i * 4);
            let d0 = _mm256_sub_ps(
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(bp as *const f32),
            );
            let d1 = _mm256_sub_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 8)),
                _mm256_loadu_ps(bp.add(32) as *const f32),
            );
            let d2 = _mm256_sub_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 16)),
                _mm256_loadu_ps(bp.add(64) as *const f32),
            );
            let d3 = _mm256_sub_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 24)),
                _mm256_loadu_ps(bp.add(96) as *const f32),
            );
            sum0 = _mm256_fmadd_ps(d0, d0, sum0);
            sum1 = _mm256_fmadd_ps(d1, d1, sum1);
            sum2 = _mm256_fmadd_ps(d2, d2, sum2);
            sum3 = _mm256_fmadd_ps(d3, d3, sum3);
        }
        i += 32;
    }

    // SAFETY: Target feature `avx2` is enabled and `sum0..sum3` are valid `__m256` registers.
    let mut sum_v = unsafe {
        let s01 = _mm256_add_ps(sum0, sum1);
        let s23 = _mm256_add_ps(sum2, sum3);
        _mm256_add_ps(s01, s23)
    };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` and `b_bytes.len() >= a.len() * 4` guarantee 32 readable bytes from `i * 4`.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b_bytes.as_ptr().add(i * 4) as *const f32),
            )
        };
        // SAFETY: Target feature `avx2` is enabled and `va`, `vb` are valid `__m256` vector registers.
        let diff = unsafe { _mm256_sub_ps(va, vb) };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        sum_v = unsafe { _mm256_fmadd_ps(diff, diff, sum_v) };

        i += 8;
    }

    // SAFETY: Target feature `avx2` is enabled and `sum_v` is a valid `__m256` vector register.
    let mut sum = unsafe { hsum256_ps_avx(sum_v) };

    while i < len {
        // SAFETY: `i < len` and `b_bytes.len() >= a.len() * 4` guarantee indices are within bounds.
        let (x, b_val) = unsafe {
            (
                *a.get_unchecked(i),
                f32::from_le_bytes([
                    *b_bytes.get_unchecked(i * 4),
                    *b_bytes.get_unchecked(i * 4 + 1),
                    *b_bytes.get_unchecked(i * 4 + 2),
                    *b_bytes.get_unchecked(i * 4 + 3),
                ]),
            )
        };
        let diff = x - b_val;
        sum += diff * diff;
        i += 1;
    }

    sum.sqrt()
}

// ANCHOR[contextra-simd:AVX2-DOT-F32-BYTES]
/// Calculates dot product between an f32 vector and raw LE f32 bytes using AVX2 and FMA instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx2` and `fma` instruction set extensions.
/// 2. `b_bytes` contains at least `a.len() * 4` readable bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn dot_product_f32_bytes_avx2(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // 4-fach entrollte Akkumulatoren (32 f32/Iteration).
    // SAFETY: Target features `avx2` and `fma` are verified by caller and enabled on function attribute.
    let mut sum0 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum1 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum2 = unsafe { _mm256_setzero_ps() };
    // SAFETY: Target features `avx2` and `fma` are enabled via function attribute.
    let mut sum3 = unsafe { _mm256_setzero_ps() };

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` and `b_bytes.len() >= a.len() * 4` guarantee 128 readable bytes from `i * 4`.
        unsafe {
            let bp = b_bytes.as_ptr().add(i * 4);
            sum0 = _mm256_fmadd_ps(
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(bp as *const f32),
                sum0,
            );
            sum1 = _mm256_fmadd_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 8)),
                _mm256_loadu_ps(bp.add(32) as *const f32),
                sum1,
            );
            sum2 = _mm256_fmadd_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 16)),
                _mm256_loadu_ps(bp.add(64) as *const f32),
                sum2,
            );
            sum3 = _mm256_fmadd_ps(
                _mm256_loadu_ps(a.as_ptr().add(i + 24)),
                _mm256_loadu_ps(bp.add(96) as *const f32),
                sum3,
            );
        }
        i += 32;
    }

    // SAFETY: Target feature `avx2` is enabled and `sum0..sum3` are valid `__m256` registers.
    let mut dot_v = unsafe {
        let s01 = _mm256_add_ps(sum0, sum1);
        let s23 = _mm256_add_ps(sum2, sum3);
        _mm256_add_ps(s01, s23)
    };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` and `b_bytes.len() >= a.len() * 4` guarantee 32 readable bytes from `i * 4`.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_ps(a.as_ptr().add(i)),
                _mm256_loadu_ps(b_bytes.as_ptr().add(i * 4) as *const f32),
            )
        };
        // SAFETY: Target features `avx2` and `fma` are enabled and vector registers are valid `__m256`.
        dot_v = unsafe { _mm256_fmadd_ps(va, vb, dot_v) };

        i += 8;
    }

    // SAFETY: Target feature `avx2` is enabled and `dot_v` is a valid `__m256` vector register.
    let mut dot = unsafe { hsum256_ps_avx(dot_v) };

    while i < len {
        // SAFETY: `i < len` and `b_bytes.len() >= a.len() * 4` guarantee indices are within bounds.
        let (x, b_val) = unsafe {
            (
                *a.get_unchecked(i),
                f32::from_le_bytes([
                    *b_bytes.get_unchecked(i * 4),
                    *b_bytes.get_unchecked(i * 4 + 1),
                    *b_bytes.get_unchecked(i * 4 + 2),
                    *b_bytes.get_unchecked(i * 4 + 3),
                ]),
            )
        };
        dot += x * b_val;
        i += 1;
    }

    -dot
}

// ANCHOR[contextra-simd:AVX2-HSUM256-PS]
/// Horizontal sum of 8 x f32 values in a 256-bit AVX vector register.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2` instruction set extension.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn hsum256_ps_avx(v: __m256) -> f32 {
    // SAFETY: Target feature `avx2` is enabled and `v` is a valid `__m256` register.
    let vlow = unsafe { _mm256_castps256_ps128(v) };
    // SAFETY: Target feature `avx2` is enabled and `v` is a valid `__m256` register.
    let vhigh = unsafe { _mm256_extractf128_ps(v, 1) };
    // SAFETY: Target feature `avx2` is enabled and `vlow`, `vhigh` are valid `__m128` registers.
    let v128 = unsafe { _mm_add_ps(vlow, vhigh) };
    // SAFETY: Target feature `avx2` is enabled and `v128` is a valid `__m128` register.
    let v64 = unsafe { _mm_add_ps(v128, _mm_movehl_ps(v128, v128)) };
    // SAFETY: Target feature `avx2` is enabled and `v64` is a valid `__m128` register.
    let v32 = unsafe { _mm_add_ss(v64, _mm_shuffle_ps(v64, v64, 0x55)) };
    // SAFETY: Target feature `avx2` is enabled and `v32` contains a valid scalar float at lane 0.
    unsafe { _mm_cvtss_f32(v32) }
}

// ANCHOR[contextra-simd:AVX2-DOT-U8]
/// Calculates dot product between two byte vectors using AVX2 instructions.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2` instruction set extension.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn dot_product_u8_avx2(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;

    // SAFETY: Target feature `avx2` is verified by caller and enabled on function attribute.
    let mut sum_v = unsafe { _mm256_setzero_si256() };
    // SAFETY: Target feature `avx2` is verified by caller and enabled on function attribute.
    let zero = unsafe { _mm256_setzero_si256() };

    while i + 32 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx2` is enabled via function attribute.
        // 2. Length/Tail: `i + 32 <= len` where `len = min(a.len(), b.len())` guarantees 32 readable `u8` elements.
        // 3. Alignment: `_mm256_loadu_si256` handles unaligned byte loads safely.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_si256(a.as_ptr().add(i) as *const __m256i),
                _mm256_loadu_si256(b.as_ptr().add(i) as *const __m256i),
            )
        };

        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let va_lo = unsafe { _mm256_unpacklo_epi8(va, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let vb_lo = unsafe { _mm256_unpacklo_epi8(vb, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let prod_lo = unsafe { _mm256_madd_epi16(va_lo, vb_lo) };

        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let va_hi = unsafe { _mm256_unpackhi_epi8(va, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let vb_hi = unsafe { _mm256_unpackhi_epi8(vb, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let prod_hi = unsafe { _mm256_madd_epi16(va_hi, vb_hi) };

        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        sum_v = unsafe { _mm256_add_epi32(sum_v, prod_lo) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        sum_v = unsafe { _mm256_add_epi32(sum_v, prod_hi) };

        i += 32;
    }

    // SAFETY: Target feature `avx2` is enabled and `sum_v` is a valid `__m256i` vector register.
    let mut sum = u32::from_ne_bytes(unsafe { hsum256_epi32_avx2(sum_v) }.to_ne_bytes());

    while i < len {
        // SAFETY: `i < len` where `len = min(a.len(), b.len())` guarantees `i` is within bounds.
        let (x, y) = unsafe { (*a.get_unchecked(i) as u32, *b.get_unchecked(i) as u32) };
        sum += x * y;
        i += 1;
    }

    sum
}

// ANCHOR[contextra-simd:AVX2-EUCLIDEAN-SQ-U8]
/// Calculates squared Euclidean distance between two byte vectors using AVX2 instructions.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2` instruction set extension.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn euclidean_distance_sq_u8_avx2(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;

    // SAFETY: Target feature `avx2` is verified by caller and enabled on function attribute.
    let mut sum_v = unsafe { _mm256_setzero_si256() };
    // SAFETY: Target feature `avx2` is verified by caller and enabled on function attribute.
    let zero = unsafe { _mm256_setzero_si256() };

    while i + 32 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx2` is enabled via function attribute.
        // 2. Length/Tail: `i + 32 <= len` guarantees 32 readable `u8` elements in `a` and `b`.
        // 3. Alignment: `_mm256_loadu_si256` handles unaligned byte loads safely.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_si256(a.as_ptr().add(i) as *const __m256i),
                _mm256_loadu_si256(b.as_ptr().add(i) as *const __m256i),
            )
        };

        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let va_lo = unsafe { _mm256_unpacklo_epi8(va, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let vb_lo = unsafe { _mm256_unpacklo_epi8(vb, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let diff_lo = unsafe { _mm256_sub_epi16(va_lo, vb_lo) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let prod_lo = unsafe { _mm256_madd_epi16(diff_lo, diff_lo) };

        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let va_hi = unsafe { _mm256_unpackhi_epi8(va, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let vb_hi = unsafe { _mm256_unpackhi_epi8(vb, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let diff_hi = unsafe { _mm256_sub_epi16(va_hi, vb_hi) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let prod_hi = unsafe { _mm256_madd_epi16(diff_hi, diff_hi) };

        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        sum_v = unsafe { _mm256_add_epi32(sum_v, prod_lo) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        sum_v = unsafe { _mm256_add_epi32(sum_v, prod_hi) };

        i += 32;
    }

    // SAFETY: Target feature `avx2` is enabled and `sum_v` is a valid `__m256i` vector register.
    let mut sum = u32::from_ne_bytes(unsafe { hsum256_epi32_avx2(sum_v) }.to_ne_bytes());

    while i < len {
        // SAFETY: `i < len` where `len = min(a.len(), b.len())` guarantees `i` is within bounds.
        let diff = unsafe { (*a.get_unchecked(i) as i32) - (*b.get_unchecked(i) as i32) };
        let abs_diff = diff.unsigned_abs();
        sum += abs_diff * abs_diff;
        i += 1;
    }

    sum
}

// ANCHOR[contextra-simd:AVX2-COSINE-PARTS-U8]
/// Calculates cosine similarity parts (dot, norm_a_sq, norm_b_sq) for byte vectors using AVX2 instructions.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2` instruction set extension.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_similarity_parts_u8_avx2(
    a: &[u8],
    b: &[u8],
) -> CosineSimilarityPartsU8 {
    let len = a.len().min(b.len());
    let mut i = 0;

    // SAFETY: Target feature `avx2` is verified by caller and enabled on function attribute.
    let mut dot_v = unsafe { _mm256_setzero_si256() };
    // SAFETY: Target feature `avx2` is verified by caller and enabled on function attribute.
    let mut norm_a_v = unsafe { _mm256_setzero_si256() };
    // SAFETY: Target feature `avx2` is verified by caller and enabled on function attribute.
    let mut norm_b_v = unsafe { _mm256_setzero_si256() };
    // SAFETY: Target feature `avx2` is verified by caller and enabled on function attribute.
    let zero = unsafe { _mm256_setzero_si256() };

    while i + 32 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx2` is enabled via function attribute.
        // 2. Length/Tail: `i + 32 <= len` guarantees 32 readable `u8` elements in `a` and `b`.
        // 3. Alignment: `_mm256_loadu_si256` handles unaligned byte loads safely.
        let (va, vb) = unsafe {
            (
                _mm256_loadu_si256(a.as_ptr().add(i) as *const __m256i),
                _mm256_loadu_si256(b.as_ptr().add(i) as *const __m256i),
            )
        };

        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let va_lo = unsafe { _mm256_unpacklo_epi8(va, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let vb_lo = unsafe { _mm256_unpacklo_epi8(vb, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        dot_v = unsafe { _mm256_add_epi32(dot_v, _mm256_madd_epi16(va_lo, vb_lo)) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        norm_a_v = unsafe { _mm256_add_epi32(norm_a_v, _mm256_madd_epi16(va_lo, va_lo)) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        norm_b_v = unsafe { _mm256_add_epi32(norm_b_v, _mm256_madd_epi16(vb_lo, vb_lo)) };

        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let va_hi = unsafe { _mm256_unpackhi_epi8(va, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        let vb_hi = unsafe { _mm256_unpackhi_epi8(vb, zero) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        dot_v = unsafe { _mm256_add_epi32(dot_v, _mm256_madd_epi16(va_hi, vb_hi)) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        norm_a_v = unsafe { _mm256_add_epi32(norm_a_v, _mm256_madd_epi16(va_hi, va_hi)) };
        // SAFETY: Target feature `avx2` is enabled and registers are valid `__m256i`.
        norm_b_v = unsafe { _mm256_add_epi32(norm_b_v, _mm256_madd_epi16(vb_hi, vb_hi)) };

        i += 32;
    }

    // SAFETY: Target feature `avx2` is enabled and vector registers are valid `__m256i`.
    let (mut dot, mut norm_a_sq, mut norm_b_sq) = unsafe {
        (
            u32::from_ne_bytes(hsum256_epi32_avx2(dot_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum256_epi32_avx2(norm_a_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum256_epi32_avx2(norm_b_v).to_ne_bytes()),
        )
    };

    while i < len {
        // SAFETY: `i < len` where `len = min(a.len(), b.len())` guarantees `i` is within bounds.
        let (x, y) = unsafe { (*a.get_unchecked(i) as u32, *b.get_unchecked(i) as u32) };
        dot += x * y;
        norm_a_sq += x * x;
        norm_b_sq += y * y;
        i += 1;
    }

    CosineSimilarityPartsU8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

// ANCHOR[contextra-simd:AVX2-HSUM256-EPI32]
/// Horizontal sum of 8 x 32-bit signed integers in a 256-bit AVX2 vector register.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2` instruction set extension.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn hsum256_epi32_avx2(v: __m256i) -> i32 {
    // SAFETY: Target feature `avx2` is enabled and `v` is a valid `__m256i` register.
    let vlow = unsafe { _mm256_castsi256_si128(v) };
    // SAFETY: Target feature `avx2` is enabled and `v` is a valid `__m256i` register.
    let vhigh = unsafe { _mm256_extracti128_si256(v, 1) };
    // SAFETY: Target feature `avx2` is enabled and `vlow`, `vhigh` are valid `__m128i` registers.
    let v128 = unsafe { _mm_add_epi32(vlow, vhigh) };
    // SAFETY: Target feature `avx2` is enabled and `v128` is a valid `__m128i` register.
    let v64 = unsafe { _mm_add_epi32(v128, _mm_srli_si128(v128, 8)) };
    // SAFETY: Target feature `avx2` is enabled and `v64` is a valid `__m128i` register.
    let v32 = unsafe { _mm_add_epi32(v64, _mm_srli_si128(v64, 4)) };
    // SAFETY: Target feature `avx2` is enabled and `v32` contains a valid 32-bit int at lane 0.
    unsafe { _mm_cvtsi128_si32(v32) }
}

// ANCHOR[contextra-simd:AVX2-BATCH-DOT-U8-I8-X4]
/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × i8 -> i32` mit AVX2.
///
/// Nutzt bewusst `_mm256_cvtepu8_epi16` + `_mm256_cvtepi8_epi16` + `_mm256_madd_epi16`
/// statt `vpmaddubsw`: `vpmaddubsw` sättigt `i16` bei `255 * 127 * 2 > 32767`,
/// während `madd_epi16` auf `i16`-erweiterten Operanden direkt exakt in `i32` akkumuliert
/// (`255 * 128 * 2 = 65280`, null Sättigung für alle `u8 ∈ [0,255]`, `i8 ∈ [-128,127]`).
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn batch_dot_u8_i8_x4_avx2(
    query_i8: &[i8],
    vecs_u8: [&[u8]; 4],
    out_i32: &mut [i32; 4],
) {
    let len = query_i8
        .len()
        .min(vecs_u8[0].len())
        .min(vecs_u8[1].len())
        .min(vecs_u8[2].len())
        .min(vecs_u8[3].len());
    let mut i = 0usize;

    // SAFETY: `avx2` ist per Attribut aktiv; reine Registerinitialisierung.
    let (mut acc0, mut acc1, mut acc2, mut acc3) = unsafe {
        (
            _mm256_setzero_si256(),
            _mm256_setzero_si256(),
            _mm256_setzero_si256(),
            _mm256_setzero_si256(),
        )
    };

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` garantiert 16 lesbare Elemente in allen fünf Slices;
        // `_mm_loadu_si128` erlaubt unausgerichtete Zugriffe.
        unsafe {
            let q128 = _mm_loadu_si128(query_i8.as_ptr().add(i) as *const __m128i);
            let q16 = _mm256_cvtepi8_epi16(q128);

            let v0 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(vecs_u8[0].as_ptr().add(i) as *const __m128i));
            let v1 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(vecs_u8[1].as_ptr().add(i) as *const __m128i));
            let v2 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(vecs_u8[2].as_ptr().add(i) as *const __m128i));
            let v3 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(vecs_u8[3].as_ptr().add(i) as *const __m128i));

            acc0 = _mm256_add_epi32(acc0, _mm256_madd_epi16(v0, q16));
            acc1 = _mm256_add_epi32(acc1, _mm256_madd_epi16(v1, q16));
            acc2 = _mm256_add_epi32(acc2, _mm256_madd_epi16(v2, q16));
            acc3 = _mm256_add_epi32(acc3, _mm256_madd_epi16(v3, q16));
        }
        i += 16;
    }

    // SAFETY: `avx2` ist aktiv; alle Akkumulatoren sind gültige `__m256i`-Register.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            hsum256_epi32_avx2(acc0),
            hsum256_epi32_avx2(acc1),
            hsum256_epi32_avx2(acc2),
            hsum256_epi32_avx2(acc3),
        )
    };

    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in `query_i8` und allen vier `vecs_u8`.
        unsafe {
            let q = i32::from(*query_i8.get_unchecked(i));
            s0 = s0.wrapping_add(i32::from(*vecs_u8[0].get_unchecked(i)) * q);
            s1 = s1.wrapping_add(i32::from(*vecs_u8[1].get_unchecked(i)) * q);
            s2 = s2.wrapping_add(i32::from(*vecs_u8[2].get_unchecked(i)) * q);
            s3 = s3.wrapping_add(i32::from(*vecs_u8[3].get_unchecked(i)) * q);
        }
        i += 1;
    }

    *out_i32 = [s0, s1, s2, s3];
}

// ANCHOR[contextra-simd:AVX2-EUCLIDEAN-SQ-F32-U8]
/// Vektorisierte quadrierte euklidische Distanz `f32` vs. SQ8-dequantisierte `u8` (AVX2).
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2` and `fma`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn euclidean_distance_sq_f32_u8_avx2(
    a: &[f32],
    b: &[u8],
    alphas: &[f32],
    mins: &[f32],
) -> f32 {
    let len = a.len().min(b.len()).min(alphas.len()).min(mins.len());
    let mut i = 0usize;

    // SAFETY: `avx2` ist aktiv; reine Registerinitialisierung.
    let mut sum_v = unsafe { _mm256_setzero_ps() };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` garantiert 8 lesbare Elemente in `a`, `b`, `alphas`, `mins`.
        unsafe {
            let va = _mm256_loadu_ps(a.as_ptr().add(i));
            let vb_u8 = _mm_loadl_epi64(b.as_ptr().add(i) as *const __m128i);
            let vb_i32 = _mm256_cvtepu8_epi32(vb_u8);
            let vb = _mm256_cvtepi32_ps(vb_i32);
            let valpha = _mm256_loadu_ps(alphas.as_ptr().add(i));
            let vmin = _mm256_loadu_ps(mins.as_ptr().add(i));
            let y = _mm256_fmadd_ps(vb, valpha, vmin);
            let diff = _mm256_sub_ps(va, y);
            sum_v = _mm256_fmadd_ps(diff, diff, sum_v);
        }
        i += 8;
    }

    // SAFETY: `avx2` ist aktiv; `sum_v` ist ein gültiges `__m256`-Register.
    let mut sum = unsafe {
        let lo = _mm256_castps256_ps128(sum_v);
        let hi = _mm256_extractf128_ps(sum_v, 1);
        let s128 = _mm_add_ps(lo, hi);
        let s64 = _mm_add_ps(s128, _mm_movehl_ps(s128, s128));
        let s32 = _mm_add_ss(s64, _mm_shuffle_ps(s64, s64, 1));
        _mm_cvtss_f32(s32)
    };

    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let x = *a.get_unchecked(i);
            let y_u8 = *b.get_unchecked(i);
            let alpha = *alphas.get_unchecked(i);
            let min_val = *mins.get_unchecked(i);
            let y_f32 = (y_u8 as f32) * alpha + min_val;
            let diff = x - y_f32;
            sum += diff * diff;
        }
        i += 1;
    }

    sum
}

// ANCHOR[contextra-simd:AVX2-BATCH-DOT-U8-U8-X4]
/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` mit AVX2 (V-04).
///
/// Nutzt `_mm256_cvtepu8_epi16` + `_mm256_madd_epi16`: jedes Produkt liegt in `[0, 65025]`,
/// jede Paarsumme in `[0, 130050] << i32::MAX` — null Sättigung, bitgleich zur Skalarreferenz.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn batch_dot_u8_u8_x4_avx2(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let len = query_u8
        .len()
        .min(vecs_u8[0].len())
        .min(vecs_u8[1].len())
        .min(vecs_u8[2].len())
        .min(vecs_u8[3].len());
    let mut i = 0usize;

    // SAFETY: `avx2` ist per Attribut aktiv; reine Registerinitialisierung.
    let (mut acc0, mut acc1, mut acc2, mut acc3) = unsafe {
        (
            _mm256_setzero_si256(),
            _mm256_setzero_si256(),
            _mm256_setzero_si256(),
            _mm256_setzero_si256(),
        )
    };

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` garantiert 32 lesbare Bytes in allen fünf Slices;
        // `_mm256_loadu_si256` erlaubt unausgerichtete Zugriffe.
        unsafe {
            let zero = _mm256_setzero_si256();
            let q = _mm256_loadu_si256(query_u8.as_ptr().add(i) as *const __m256i);
            let q_lo = _mm256_unpacklo_epi8(q, zero);
            let q_hi = _mm256_unpackhi_epi8(q, zero);

            let v0 = _mm256_loadu_si256(vecs_u8[0].as_ptr().add(i) as *const __m256i);
            acc0 = _mm256_add_epi32(
                acc0,
                _mm256_madd_epi16(_mm256_unpacklo_epi8(v0, zero), q_lo),
            );
            acc0 = _mm256_add_epi32(
                acc0,
                _mm256_madd_epi16(_mm256_unpackhi_epi8(v0, zero), q_hi),
            );

            let v1 = _mm256_loadu_si256(vecs_u8[1].as_ptr().add(i) as *const __m256i);
            acc1 = _mm256_add_epi32(
                acc1,
                _mm256_madd_epi16(_mm256_unpacklo_epi8(v1, zero), q_lo),
            );
            acc1 = _mm256_add_epi32(
                acc1,
                _mm256_madd_epi16(_mm256_unpackhi_epi8(v1, zero), q_hi),
            );

            let v2 = _mm256_loadu_si256(vecs_u8[2].as_ptr().add(i) as *const __m256i);
            acc2 = _mm256_add_epi32(
                acc2,
                _mm256_madd_epi16(_mm256_unpacklo_epi8(v2, zero), q_lo),
            );
            acc2 = _mm256_add_epi32(
                acc2,
                _mm256_madd_epi16(_mm256_unpackhi_epi8(v2, zero), q_hi),
            );

            let v3 = _mm256_loadu_si256(vecs_u8[3].as_ptr().add(i) as *const __m256i);
            acc3 = _mm256_add_epi32(
                acc3,
                _mm256_madd_epi16(_mm256_unpacklo_epi8(v3, zero), q_lo),
            );
            acc3 = _mm256_add_epi32(
                acc3,
                _mm256_madd_epi16(_mm256_unpackhi_epi8(v3, zero), q_hi),
            );
        }
        i += 32;
    }

    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` garantiert 16 lesbare Bytes in allen fünf Slices;
        // `_mm_loadu_si128` erlaubt unausgerichtete Zugriffe.
        unsafe {
            let q16 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(query_u8.as_ptr().add(i) as *const __m128i));

            let v0 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(vecs_u8[0].as_ptr().add(i) as *const __m128i));
            let v1 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(vecs_u8[1].as_ptr().add(i) as *const __m128i));
            let v2 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(vecs_u8[2].as_ptr().add(i) as *const __m128i));
            let v3 =
                _mm256_cvtepu8_epi16(_mm_loadu_si128(vecs_u8[3].as_ptr().add(i) as *const __m128i));

            acc0 = _mm256_add_epi32(acc0, _mm256_madd_epi16(v0, q16));
            acc1 = _mm256_add_epi32(acc1, _mm256_madd_epi16(v1, q16));
            acc2 = _mm256_add_epi32(acc2, _mm256_madd_epi16(v2, q16));
            acc3 = _mm256_add_epi32(acc3, _mm256_madd_epi16(v3, q16));
        }
        i += 16;
    }

    // SAFETY: `avx2` ist aktiv; alle Akkumulatoren sind gültige `__m256i`-Register.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            u32::from_ne_bytes(hsum256_epi32_avx2(acc0).to_ne_bytes()),
            u32::from_ne_bytes(hsum256_epi32_avx2(acc1).to_ne_bytes()),
            u32::from_ne_bytes(hsum256_epi32_avx2(acc2).to_ne_bytes()),
            u32::from_ne_bytes(hsum256_epi32_avx2(acc3).to_ne_bytes()),
        )
    };

    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in `query_u8` und allen vier `vecs_u8`.
        unsafe {
            let q = u32::from(*query_u8.get_unchecked(i));
            s0 = s0.wrapping_add(u32::from(*vecs_u8[0].get_unchecked(i)) * q);
            s1 = s1.wrapping_add(u32::from(*vecs_u8[1].get_unchecked(i)) * q);
            s2 = s2.wrapping_add(u32::from(*vecs_u8[2].get_unchecked(i)) * q);
            s3 = s3.wrapping_add(u32::from(*vecs_u8[3].get_unchecked(i)) * q);
        }
        i += 1;
    }

    *out_u32 = [s0, s1, s2, s3];
}

// ANCHOR[contextra-simd:AVX2-COSINE-PARTS-F32-U8-SCALED]
/// Vektorisierte Kosinus-Komponenten (`f32` vs. pro-Dimension dequantisierte `u8`, AVX2+FMA, V-04).
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2` and `fma`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_parts_f32_u8_scaled_avx2(
    query: &[f32],
    code: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    let len = query
        .len()
        .min(code.len())
        .min(inv_scales.len())
        .min(mins.len());
    let mut i = 0usize;

    // SAFETY: `avx2` ist aktiv; reine Registerinitialisierung.
    let (mut dot_v, mut na_v, mut nb_v) = unsafe {
        (
            _mm256_setzero_ps(),
            _mm256_setzero_ps(),
            _mm256_setzero_ps(),
        )
    };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` garantiert 8 lesbare Elemente in allen vier Slices.
        unsafe {
            let vq = _mm256_loadu_ps(query.as_ptr().add(i));
            let vc_u8 = _mm_loadl_epi64(code.as_ptr().add(i) as *const __m128i);
            let vc = _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(vc_u8));
            let vis = _mm256_loadu_ps(inv_scales.as_ptr().add(i));
            let vmin = _mm256_loadu_ps(mins.as_ptr().add(i));
            let vd = _mm256_fmadd_ps(vc, vis, vmin);
            dot_v = _mm256_fmadd_ps(vq, vd, dot_v);
            na_v = _mm256_fmadd_ps(vq, vq, na_v);
            nb_v = _mm256_fmadd_ps(vd, vd, nb_v);
        }
        i += 8;
    }

    // SAFETY: `avx2` ist aktiv; alle Vektorregister sind gültig.
    let hsum = |v: __m256| -> f32 {
        // SAFETY: `avx2` ist per Funktionsattribut aktiv; `v` ist ein gültiges `__m256`-Register.
        unsafe {
            let lo = _mm256_castps256_ps128(v);
            let hi = _mm256_extractf128_ps(v, 1);
            let s128 = _mm_add_ps(lo, hi);
            let s64 = _mm_add_ps(s128, _mm_movehl_ps(s128, s128));
            let s32 = _mm_add_ss(s64, _mm_shuffle_ps(s64, s64, 1));
            _mm_cvtss_f32(s32)
        }
    };
    let mut dot = hsum(dot_v);
    let mut norm_a_sq = hsum(na_v);
    let mut norm_b_sq = hsum(nb_v);

    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let q = *query.get_unchecked(i);
            let d = (*code.get_unchecked(i) as f32) * *inv_scales.get_unchecked(i)
                + *mins.get_unchecked(i);
            dot += q * d;
            norm_a_sq += q * q;
            norm_b_sq += d * d;
        }
        i += 1;
    }

    CosineSimilarityPartsF32U8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

// ANCHOR[contextra-simd:AVX2-COSINE-PARTS-U8-U8-SCALED]
/// Vektorisierte Kosinus-Komponenten zwischen zwei pro-Dimension dequantisierten `u8`-Codes
/// (AVX2+FMA, V-04).
///
/// # Safety
/// Caller must ensure that target CPU supports `avx2` and `fma`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2", enable = "fma")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_parts_u8_u8_scaled_avx2(
    a: &[u8],
    b: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    let len = a.len().min(b.len()).min(inv_scales.len()).min(mins.len());
    let mut i = 0usize;

    // SAFETY: `avx2` ist aktiv; reine Registerinitialisierung.
    let (mut dot_v, mut na_v, mut nb_v) = unsafe {
        (
            _mm256_setzero_ps(),
            _mm256_setzero_ps(),
            _mm256_setzero_ps(),
        )
    };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` garantiert 8 lesbare Elemente in allen vier Slices.
        unsafe {
            let va_u8 = _mm_loadl_epi64(a.as_ptr().add(i) as *const __m128i);
            let vb_u8 = _mm_loadl_epi64(b.as_ptr().add(i) as *const __m128i);
            let va = _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(va_u8));
            let vb = _mm256_cvtepi32_ps(_mm256_cvtepu8_epi32(vb_u8));
            let vis = _mm256_loadu_ps(inv_scales.as_ptr().add(i));
            let vmin = _mm256_loadu_ps(mins.as_ptr().add(i));
            let v1 = _mm256_fmadd_ps(va, vis, vmin);
            let v2 = _mm256_fmadd_ps(vb, vis, vmin);
            dot_v = _mm256_fmadd_ps(v1, v2, dot_v);
            na_v = _mm256_fmadd_ps(v1, v1, na_v);
            nb_v = _mm256_fmadd_ps(v2, v2, nb_v);
        }
        i += 8;
    }

    // SAFETY: `avx2` ist aktiv; alle Vektorregister sind gültig.
    let hsum = |v: __m256| -> f32 {
        // SAFETY: `avx2` ist per Funktionsattribut aktiv; `v` ist ein gültiges `__m256`-Register.
        unsafe {
            let lo = _mm256_castps256_ps128(v);
            let hi = _mm256_extractf128_ps(v, 1);
            let s128 = _mm_add_ps(lo, hi);
            let s64 = _mm_add_ps(s128, _mm_movehl_ps(s128, s128));
            let s32 = _mm_add_ss(s64, _mm_shuffle_ps(s64, s64, 1));
            _mm_cvtss_f32(s32)
        }
    };
    let mut dot = hsum(dot_v);
    let mut norm_a_sq = hsum(na_v);
    let mut norm_b_sq = hsum(nb_v);

    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let inv_s = *inv_scales.get_unchecked(i);
            let min_v = *mins.get_unchecked(i);
            let v1 = (*a.get_unchecked(i) as f32) * inv_s + min_v;
            let v2 = (*b.get_unchecked(i) as f32) * inv_s + min_v;
            dot += v1 * v2;
            norm_a_sq += v1 * v1;
            norm_b_sq += v2 * v2;
        }
        i += 1;
    }

    CosineSimilarityPartsF32U8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}
