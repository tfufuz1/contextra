// FILE-CONTEXT
// ZWECK: AVX-512 SIMD-Intrinsics für f32, f32_bytes und u8 VNNI Distanzberechnungen.
// INVARIANTEN: Target-Features guaranteed by caller or feature-checks.

//! # Modul `kernels::avx512`
//!
//! **Ring-Zugehörigkeit:** Ring 0 (Unsafe-Insel).
//!
//! **Zweck:**
//! Höchstleistungs-Vektordistanzberechnungen auf modernen x86_64-Serverprozessoren mittels
//! AVX-512 (AVX-512 Foundation `avx512f`, Byte and Word `avx512bw`, Vector Neural Network Instructions `avx512vnni`).
//! AVX-512 operiert auf 512-Bit breiten ZMM-Vektorregistern:
//! - Verarbeitet 16 x `f32` (16 x 32-Bit = 512 Bit) parallel pro SIMD-Befehl (`_mm512_loadu_ps`, `_mm512_fmadd_ps`).
//! - Verarbeitet bis zu 64 x `u8` parallel mittels VNNI dot-product Instruktionen (`_mm512_dpbusd_epi32`).
//!
//! **Sicherheitsgarantien (Safety-Invariante):**
//! Alle Funktionen in diesem Modul sind als `pub(crate) unsichere Funktionen` deklariert und erfordern
//! verifizierte CPU-Unterstützung für das jeweilige `target_feature`. Der Aufruf erfolgt
//! strikt über `dispatch.rs`.

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

#[cfg(target_arch = "x86_64")]
use crate::kernels::scalar::{
    add_tail_u8_u8_x4, batch_dot_u8_i8_x4_scalar, CosineSimilarityPartsF32U8,
    CosineSimilarityPartsU8,
};

// ANCHOR[contextra-simd:AVX512-COSINE-F32]
/// Calculates cosine distance between two float vectors using AVX-512 instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx512f` instruction set extension.
/// 2. `a` and `b` have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_distance_avx512(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut dot_v = unsafe { _mm512_setzero_ps() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut norm_a_v = unsafe { _mm512_setzero_ps() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut norm_b_v = unsafe { _mm512_setzero_ps() };

    while i + 16 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx512f` is enabled via function attribute.
        // 2. Length/Tail: `i + 16 <= len` where `len == a.len() == b.len()` guarantees `a.as_ptr().add(i)` and `b.as_ptr().add(i)` point to 16 readable `f32` elements.
        // 3. Alignment: `_mm512_loadu_ps` handles unaligned memory addresses safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_ps(a.as_ptr().add(i)),
                _mm512_loadu_ps(b.as_ptr().add(i)),
            )
        };

        // SAFETY: Target feature `avx512f` is enabled and vector registers are valid `__m512`.
        dot_v = unsafe { _mm512_fmadd_ps(va, vb, dot_v) };
        // SAFETY: Target feature `avx512f` is enabled and vector registers are valid `__m512`.
        norm_a_v = unsafe { _mm512_fmadd_ps(va, va, norm_a_v) };
        // SAFETY: Target feature `avx512f` is enabled and vector registers are valid `__m512`.
        norm_b_v = unsafe { _mm512_fmadd_ps(vb, vb, norm_b_v) };

        i += 16;
    }

    // SAFETY: Target feature `avx512f` is enabled and `dot_v`, `norm_a_v`, `norm_b_v` are valid `__m512` vector registers.
    let (mut dot, mut norm_a, mut norm_b) = unsafe {
        (
            hsum512_ps_avx(dot_v),
            hsum512_ps_avx(norm_a_v),
            hsum512_ps_avx(norm_b_v),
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

// ANCHOR[contextra-simd:AVX512-EUCLIDEAN-F32]
/// Calculates Euclidean distance between two float vectors using AVX-512 instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx512f` instruction set extension.
/// 2. `a` and `b` have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn euclidean_distance_avx512(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut sum_v = unsafe { _mm512_setzero_ps() };

    while i + 16 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx512f` is enabled via function attribute.
        // 2. Length/Tail: `i + 16 <= len` where `len == a.len() == b.len()` guarantees 16 readable `f32` elements.
        // 3. Alignment: `_mm512_loadu_ps` handles unaligned memory addresses safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_ps(a.as_ptr().add(i)),
                _mm512_loadu_ps(b.as_ptr().add(i)),
            )
        };
        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        let diff = unsafe { _mm512_sub_ps(va, vb) };

        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        sum_v = unsafe { _mm512_fmadd_ps(diff, diff, sum_v) };

        i += 16;
    }

    // SAFETY: Target feature `avx512f` is enabled and `sum_v` is a valid `__m512` vector register.
    let mut sum = unsafe { hsum512_ps_avx(sum_v) };

    while i < len {
        // SAFETY: `i < len` where `len == a.len() == b.len()` guarantees `i` is within bounds of both slices.
        let (x, y) = unsafe { (*a.get_unchecked(i), *b.get_unchecked(i)) };
        let diff = x - y;
        sum += diff * diff;
        i += 1;
    }

    sum.sqrt()
}

// ANCHOR[contextra-simd:AVX512-DOT-F32]
/// Calculates dot product between two float vectors using AVX-512 instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx512f` instruction set extension.
/// 2. `a` and `b` have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn dot_product_avx512(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut dot_v = unsafe { _mm512_setzero_ps() };

    while i + 16 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx512f` is enabled via function attribute.
        // 2. Length/Tail: `i + 16 <= len` where `len == a.len() == b.len()` guarantees 16 readable `f32` elements.
        // 3. Alignment: `_mm512_loadu_ps` handles unaligned memory addresses safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_ps(a.as_ptr().add(i)),
                _mm512_loadu_ps(b.as_ptr().add(i)),
            )
        };

        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        dot_v = unsafe { _mm512_fmadd_ps(va, vb, dot_v) };

        i += 16;
    }

    // SAFETY: Target feature `avx512f` is enabled and `dot_v` is a valid `__m512` vector register.
    let mut dot = unsafe { hsum512_ps_avx(dot_v) };

    while i < len {
        // SAFETY: `i < len` where `len == a.len() == b.len()` guarantees `i` is within bounds of both slices.
        let (x, y) = unsafe { (*a.get_unchecked(i), *b.get_unchecked(i)) };
        dot += x * y;
        i += 1;
    }

    -dot
}

// ANCHOR[contextra-simd:AVX512-COSINE-F32-BYTES]
/// Calculates cosine distance between an f32 vector and raw LE f32 bytes using AVX-512 instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx512f` instruction set extension.
/// 2. `b_bytes` contains at least `a.len() * 4` readable bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_distance_f32_bytes_avx512(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut dot_v = unsafe { _mm512_setzero_ps() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut norm_a_v = unsafe { _mm512_setzero_ps() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut norm_b_v = unsafe { _mm512_setzero_ps() };

    while i + 16 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx512f` is enabled via function attribute.
        // 2. Length/Tail: `i + 16 <= len` and `b_bytes.len() >= a.len() * 4` guarantee 16 readable `f32`s (64 bytes).
        // 3. Alignment: `_mm512_loadu_ps` handles unaligned memory addresses safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_ps(a.as_ptr().add(i)),
                _mm512_loadu_ps(b_bytes.as_ptr().add(i * 4) as *const f32),
            )
        };

        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        dot_v = unsafe { _mm512_fmadd_ps(va, vb, dot_v) };
        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        norm_a_v = unsafe { _mm512_fmadd_ps(va, va, norm_a_v) };
        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        norm_b_v = unsafe { _mm512_fmadd_ps(vb, vb, norm_b_v) };

        i += 16;
    }

    // SAFETY: Target feature `avx512f` is enabled and vector registers are valid `__m512`.
    let (mut dot, mut norm_a, mut norm_b) = unsafe {
        (
            hsum512_ps_avx(dot_v),
            hsum512_ps_avx(norm_a_v),
            hsum512_ps_avx(norm_b_v),
        )
    };

    while i < len {
        // SAFETY:
        // 1. Length/Tail: `i < len` and `b_bytes.len() >= a.len() * 4` guarantee indices are within bounds.
        // 2. Alignment: `from_le_bytes` constructs `f32` from unaligned byte slice.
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

// ANCHOR[contextra-simd:AVX512-EUCLIDEAN-F32-BYTES]
/// Calculates Euclidean distance between an f32 vector and raw LE f32 bytes using AVX-512 instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx512f` instruction set extension.
/// 2. `b_bytes` contains at least `a.len() * 4` readable bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn euclidean_distance_f32_bytes_avx512(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut sum_v = unsafe { _mm512_setzero_ps() };

    while i + 16 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx512f` is enabled via function attribute.
        // 2. Length/Tail: `i + 16 <= len` and `b_bytes.len() >= a.len() * 4` guarantee 16 readable `f32`s (64 bytes).
        // 3. Alignment: `_mm512_loadu_ps` handles unaligned memory addresses safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_ps(a.as_ptr().add(i)),
                _mm512_loadu_ps(b_bytes.as_ptr().add(i * 4) as *const f32),
            )
        };
        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        let diff = unsafe { _mm512_sub_ps(va, vb) };

        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        sum_v = unsafe { _mm512_fmadd_ps(diff, diff, sum_v) };

        i += 16;
    }

    // SAFETY: Target feature `avx512f` is enabled and `sum_v` is a valid `__m512` vector register.
    let mut sum = unsafe { hsum512_ps_avx(sum_v) };

    while i < len {
        // SAFETY:
        // 1. Length/Tail: `i < len` and `b_bytes.len() >= a.len() * 4` guarantee indices are within bounds.
        // 2. Alignment: `from_le_bytes` constructs `f32` from unaligned byte slice.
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

// ANCHOR[contextra-simd:AVX512-DOT-F32-BYTES]
/// Calculates dot product between an f32 vector and raw LE f32 bytes using AVX-512 instructions.
///
/// # Safety
/// Caller must ensure that:
/// 1. Target CPU supports `avx512f` instruction set extension.
/// 2. `b_bytes` contains at least `a.len() * 4` readable bytes.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn dot_product_f32_bytes_avx512(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut dot_v = unsafe { _mm512_setzero_ps() };

    while i + 16 <= len {
        // SAFETY:
        // 1. Feature: Target feature `avx512f` is enabled via function attribute.
        // 2. Length/Tail: `i + 16 <= len` and `b_bytes.len() >= a.len() * 4` guarantee readable memory for 16 `f32`s.
        // 3. Alignment: `_mm512_loadu_ps` handles unaligned memory loads safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_ps(a.as_ptr().add(i)),
                _mm512_loadu_ps(b_bytes.as_ptr().add(i * 4) as *const f32),
            )
        };

        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512`.
        dot_v = unsafe { _mm512_fmadd_ps(va, vb, dot_v) };

        i += 16;
    }

    // SAFETY: Target feature `avx512f` is enabled and `dot_v` is a valid `__m512` vector register.
    let mut dot = unsafe { hsum512_ps_avx(dot_v) };

    while i < len {
        // SAFETY:
        // 1. Length/Tail: `i < len` and `b_bytes.len() >= a.len() * 4` guarantee indices are within bounds.
        // 2. Alignment: `from_le_bytes` constructs `f32` from unaligned byte slice.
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

// ANCHOR[contextra-simd:AVX512-HSUM512-PS]
/// Horizontal sum of 16 x f32 values in a 512-bit AVX-512 vector register.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx512f` instruction set extension.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn hsum512_ps_avx(v: __m512) -> f32 {
    // SAFETY: Target feature `avx512f` is enabled. `_mm512_castps512_ps256`, `_mm512_castps_pd`,
    // `_mm512_extractf64x4_pd`, and `_mm256_castpd_ps` require only `avx512f` (avoiding `avx512dq`).
    let v256 = unsafe {
        let lo256 = _mm512_castps512_ps256(v);
        let hi256 = _mm256_castpd_ps(_mm512_extractf64x4_pd(_mm512_castps_pd(v), 1));
        _mm256_add_ps(lo256, hi256)
    };
    // SAFETY: Target feature `avx512f` is enabled and `v256` is a valid `__m256` register.
    let vlow = unsafe { _mm256_castps256_ps128(v256) };
    // SAFETY: Target feature `avx512f` is enabled and `v256` is a valid `__m256` register.
    let vhigh = unsafe { _mm256_extractf128_ps(v256, 1) };
    // SAFETY: Target feature `avx512f` is enabled and `vlow`, `vhigh` are valid `__m128` registers.
    let v128 = unsafe { _mm_add_ps(vlow, vhigh) };
    // SAFETY: Target feature `avx512f` is enabled and `v128` is a valid `__m128` register.
    let v64 = unsafe { _mm_add_ps(v128, _mm_movehl_ps(v128, v128)) };
    // SAFETY: Target feature `avx512f` is enabled and `v64` is a valid `__m128` register.
    let v32 = unsafe { _mm_add_ss(v64, _mm_shuffle_ps(v64, v64, 0x55)) };
    // SAFETY: Target feature `avx512f` is enabled and `v32` contains a valid scalar float at lane 0.
    unsafe { _mm_cvtss_f32(v32) }
}

// ANCHOR[contextra-simd:AVX512-DOT-U8-BW]
/// Calculates dot product between two byte vectors using AVX-512BW (`vpmovzxbw` + `vpmaddwd`).
///
/// # Safety
/// Caller must ensure that target CPU supports `avx512f` and `avx512bw` instruction set extensions.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn dot_product_u8_avx512bw(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut sum0 = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut sum1 = unsafe { _mm512_setzero_si512() };

    while i + 64 <= len {
        // SAFETY:
        // 1. Feature: `avx512f` and `avx512bw` (plus `avx` implied by `avx512f`) are enabled via function attribute.
        // 2. Length/Tail: `i + 64 <= len` guarantees 64 readable `u8` elements in `a` and `b`.
        // 3. Alignment: `_mm256_loadu_si256` handles unaligned byte loads safely.
        unsafe {
            let va0 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(a.as_ptr().add(i) as *const __m256i));
            let vb0 = _mm512_cvtepu8_epi16(_mm256_loadu_si256(b.as_ptr().add(i) as *const __m256i));
            let va1 =
                _mm512_cvtepu8_epi16(_mm256_loadu_si256(a.as_ptr().add(i + 32) as *const __m256i));
            let vb1 =
                _mm512_cvtepu8_epi16(_mm256_loadu_si256(b.as_ptr().add(i + 32) as *const __m256i));

            sum0 = _mm512_add_epi32(sum0, _mm512_madd_epi16(va0, vb0));
            sum1 = _mm512_add_epi32(sum1, _mm512_madd_epi16(va1, vb1));
        }
        i += 64;
    }

    // SAFETY: Target feature `avx512f` is enabled and `sum0`, `sum1` are valid `__m512i` registers.
    let mut sum_v = unsafe { _mm512_add_epi32(sum0, sum1) };

    while i + 32 <= len {
        // SAFETY: `i + 32 <= len` guarantees 32 readable `u8` elements in `a` and `b`.
        unsafe {
            let va = _mm512_cvtepu8_epi16(_mm256_loadu_si256(a.as_ptr().add(i) as *const __m256i));
            let vb = _mm512_cvtepu8_epi16(_mm256_loadu_si256(b.as_ptr().add(i) as *const __m256i));
            sum_v = _mm512_add_epi32(sum_v, _mm512_madd_epi16(va, vb));
        }
        i += 32;
    }

    // SAFETY: Target feature `avx512f` is enabled and `sum_v` is a valid `__m512i` vector register.
    let mut sum = u32::from_ne_bytes(unsafe { hsum512_epi32_avx512(sum_v) }.to_ne_bytes());

    while i < len {
        // SAFETY: `i < len` where `len = min(a.len(), b.len())` guarantees `i` is within bounds.
        let (x, y) = unsafe { (*a.get_unchecked(i) as u32, *b.get_unchecked(i) as u32) };
        sum = sum.wrapping_add(x * y);
        i += 1;
    }

    sum
}

// ANCHOR[contextra-simd:AVX512-DOT-U8-VNNI]
/// Calculates dot product between two byte vectors using AVX-512 VNNI instructions
/// with exact bias correction for unsigned-by-unsigned `u8` multiplication.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx512f`, `avx512bw`, and `avx512vnni` instruction set extensions.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw", enable = "avx512vnni")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn dot_product_u8_avx512vnni(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;

    // `_mm512_dpbusd_epi32(acc, u8_vec, i8_vec)` treats the second vector as signed `i8`.
    // Flipping the MSB (`b ^ 0x80`) maps `b` in `[0, 255]` to `b - 128` in `[-128, 127]`,
    // so `sum(a * b) == sum(a * (b - 128)) + 128 * sum(a) (mod 2^32)`.
    // SAFETY: Target features `avx512f` and `avx512bw` are enabled via function attribute.
    let sign_flip = unsafe { _mm512_set1_epi8(i8::MIN) };
    // SAFETY: Target features `avx512f` and `avx512bw` are enabled via function attribute.
    let ones = unsafe { _mm512_set1_epi8(1) };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut dot_v = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut sum_a_v = unsafe { _mm512_setzero_si512() };

    while i + 64 <= len {
        // SAFETY:
        // 1. Feature: Target features `avx512f`, `avx512bw`, `avx512vnni` are enabled via function attribute.
        // 2. Length/Tail: `i + 64 <= len` guarantees 64 readable `u8` elements in `a` and `b`.
        // 3. Alignment: `_mm512_loadu_si512` handles unaligned byte loads safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_si512(a.as_ptr().add(i) as *const __m512i),
                _mm512_loadu_si512(b.as_ptr().add(i) as *const __m512i),
            )
        };

        // SAFETY: Target features `avx512f` and `avx512vnni` are enabled and registers are valid `__m512i`.
        unsafe {
            let vb_signed = _mm512_xor_si512(vb, sign_flip);
            dot_v = _mm512_dpbusd_epi32(dot_v, va, vb_signed);
            sum_a_v = _mm512_dpbusd_epi32(sum_a_v, va, ones);
        }

        i += 64;
    }

    // SAFETY: Target feature `avx512f` is enabled and `dot_v`, `sum_a_v` are valid `__m512i` registers.
    let (dot_biased, sum_a) = unsafe {
        (
            u32::from_ne_bytes(hsum512_epi32_avx512(dot_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(sum_a_v).to_ne_bytes()),
        )
    };
    let mut sum = dot_biased.wrapping_add(sum_a.wrapping_shl(7));

    while i < len {
        // SAFETY: `i < len` where `len = min(a.len(), b.len())` guarantees `i` is within bounds.
        let (x, y) = unsafe { (*a.get_unchecked(i) as u32, *b.get_unchecked(i) as u32) };
        sum = sum.wrapping_add(x * y);
        i += 1;
    }

    sum
}

// ANCHOR[contextra-simd:AVX512-EUCLIDEAN-SQ-U8]
/// Calculates squared Euclidean distance between two byte vectors using AVX-512 instructions.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx512f` and `avx512bw` instruction set extensions.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn euclidean_distance_sq_u8_avx512(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut sum_v = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let zero = unsafe { _mm512_setzero_si512() };

    while i + 64 <= len {
        // SAFETY:
        // 1. Feature: Target features `avx512f` and `avx512bw` are enabled via function attribute.
        // 2. Length/Tail: `i + 64 <= len` guarantees 64 readable `u8` elements in `a` and `b`.
        // 3. Alignment: `_mm512_loadu_si512` handles unaligned byte loads safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_si512(a.as_ptr().add(i) as *const __m512i),
                _mm512_loadu_si512(b.as_ptr().add(i) as *const __m512i),
            )
        };

        // SAFETY: Target feature `avx512bw` is enabled and registers are valid `__m512i`.
        let va_lo = unsafe { _mm512_unpacklo_epi8(va, zero) };
        // SAFETY: Target feature `avx512bw` is enabled and registers are valid `__m512i`.
        let vb_lo = unsafe { _mm512_unpacklo_epi8(vb, zero) };
        // SAFETY: Target feature `avx512bw` is enabled and registers are valid `__m512i`.
        let diff_lo = unsafe { _mm512_sub_epi16(va_lo, vb_lo) };
        // SAFETY: Target feature `avx512bw` is enabled and registers are valid `__m512i`.
        let prod_lo = unsafe { _mm512_madd_epi16(diff_lo, diff_lo) };

        // SAFETY: Target feature `avx512bw` is enabled and registers are valid `__m512i`.
        let va_hi = unsafe { _mm512_unpackhi_epi8(va, zero) };
        // SAFETY: Target feature `avx512bw` is enabled and registers are valid `__m512i`.
        let vb_hi = unsafe { _mm512_unpackhi_epi8(vb, zero) };
        // SAFETY: Target feature `avx512bw` is enabled and registers are valid `__m512i`.
        let diff_hi = unsafe { _mm512_sub_epi16(va_hi, vb_hi) };
        // SAFETY: Target feature `avx512bw` is enabled and registers are valid `__m512i`.
        let prod_hi = unsafe { _mm512_madd_epi16(diff_hi, diff_hi) };

        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512i`.
        sum_v = unsafe { _mm512_add_epi32(sum_v, prod_lo) };
        // SAFETY: Target feature `avx512f` is enabled and registers are valid `__m512i`.
        sum_v = unsafe { _mm512_add_epi32(sum_v, prod_hi) };

        i += 64;
    }

    // SAFETY: Target feature `avx512f` is enabled and `sum_v` is a valid `__m512i` vector register.
    let mut sum = u32::from_ne_bytes(unsafe { hsum512_epi32_avx512(sum_v) }.to_ne_bytes());

    while i < len {
        // SAFETY: `i < len` where `len = min(a.len(), b.len())` guarantees `i` is within bounds.
        let diff = unsafe { (*a.get_unchecked(i) as i32) - (*b.get_unchecked(i) as i32) };
        let abs_diff = diff.unsigned_abs();
        sum = sum.wrapping_add(abs_diff * abs_diff);
        i += 1;
    }

    sum
}

// ANCHOR[contextra-simd:AVX512-COSINE-PARTS-U8-BW]
/// Calculates cosine similarity parts (dot, norm_a_sq, norm_b_sq) for byte vectors using AVX-512BW.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx512f` and `avx512bw` instruction set extensions.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_similarity_parts_u8_avx512bw(
    a: &[u8],
    b: &[u8],
) -> CosineSimilarityPartsU8 {
    let len = a.len().min(b.len());
    let mut i = 0;

    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut dot_v = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut norm_a_v = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut norm_b_v = unsafe { _mm512_setzero_si512() };

    while i + 32 <= len {
        // SAFETY:
        // 1. Feature: `avx512f` and `avx512bw` are enabled via function attribute.
        // 2. Length/Tail: `i + 32 <= len` guarantees 32 readable `u8` elements in `a` and `b`.
        // 3. Alignment: `_mm256_loadu_si256` handles unaligned byte loads safely.
        unsafe {
            let va = _mm512_cvtepu8_epi16(_mm256_loadu_si256(a.as_ptr().add(i) as *const __m256i));
            let vb = _mm512_cvtepu8_epi16(_mm256_loadu_si256(b.as_ptr().add(i) as *const __m256i));

            dot_v = _mm512_add_epi32(dot_v, _mm512_madd_epi16(va, vb));
            norm_a_v = _mm512_add_epi32(norm_a_v, _mm512_madd_epi16(va, va));
            norm_b_v = _mm512_add_epi32(norm_b_v, _mm512_madd_epi16(vb, vb));
        }

        i += 32;
    }

    // SAFETY: Target feature `avx512f` is enabled and vector registers are valid `__m512i`.
    let (mut dot, mut norm_a_sq, mut norm_b_sq) = unsafe {
        (
            u32::from_ne_bytes(hsum512_epi32_avx512(dot_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(norm_a_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(norm_b_v).to_ne_bytes()),
        )
    };

    while i < len {
        // SAFETY: `i < len` where `len = min(a.len(), b.len())` guarantees `i` is within bounds.
        let (x, y) = unsafe { (*a.get_unchecked(i) as u32, *b.get_unchecked(i) as u32) };
        dot = dot.wrapping_add(x * y);
        norm_a_sq = norm_a_sq.wrapping_add(x * x);
        norm_b_sq = norm_b_sq.wrapping_add(y * y);
        i += 1;
    }

    CosineSimilarityPartsU8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

// ANCHOR[contextra-simd:AVX512-COSINE-PARTS-U8]
/// Calculates cosine similarity parts (dot, norm_a_sq, norm_b_sq) for byte vectors using AVX-512 VNNI instructions
/// with exact bias correction for unsigned-by-unsigned `u8` multiplication.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx512f`, `avx512bw`, and `avx512vnni` instruction set extensions.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw", enable = "avx512vnni")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_similarity_parts_u8_avx512vnni(
    a: &[u8],
    b: &[u8],
) -> CosineSimilarityPartsU8 {
    let len = a.len().min(b.len());
    let mut i = 0;

    // SAFETY: Target features `avx512f` and `avx512bw` are enabled via function attribute.
    let sign_flip = unsafe { _mm512_set1_epi8(i8::MIN) };
    // SAFETY: Target features `avx512f` and `avx512bw` are enabled via function attribute.
    let ones = unsafe { _mm512_set1_epi8(1) };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut dot_v = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut norm_a_v = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut norm_b_v = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut sum_a_v = unsafe { _mm512_setzero_si512() };
    // SAFETY: Target feature `avx512f` is verified by caller and enabled on function attribute.
    let mut sum_b_v = unsafe { _mm512_setzero_si512() };

    while i + 64 <= len {
        // SAFETY:
        // 1. Feature: Target features `avx512f`, `avx512bw`, `avx512vnni` are enabled via function attribute.
        // 2. Length/Tail: `i + 64 <= len` guarantees 64 readable `u8` elements in `a` and `b`.
        // 3. Alignment: `_mm512_loadu_si512` handles unaligned byte loads safely.
        let (va, vb) = unsafe {
            (
                _mm512_loadu_si512(a.as_ptr().add(i) as *const __m512i),
                _mm512_loadu_si512(b.as_ptr().add(i) as *const __m512i),
            )
        };

        // SAFETY: Target features `avx512f` and `avx512vnni` are enabled and registers are valid `__m512i`.
        unsafe {
            let va_signed = _mm512_xor_si512(va, sign_flip);
            let vb_signed = _mm512_xor_si512(vb, sign_flip);
            dot_v = _mm512_dpbusd_epi32(dot_v, va, vb_signed);
            norm_a_v = _mm512_dpbusd_epi32(norm_a_v, va, va_signed);
            norm_b_v = _mm512_dpbusd_epi32(norm_b_v, vb, vb_signed);
            sum_a_v = _mm512_dpbusd_epi32(sum_a_v, va, ones);
            sum_b_v = _mm512_dpbusd_epi32(sum_b_v, vb, ones);
        }

        i += 64;
    }

    // SAFETY: Target feature `avx512f` is enabled and vector registers are valid `__m512i`.
    let (dot_biased, norm_a_biased, norm_b_biased, sum_a, sum_b) = unsafe {
        (
            u32::from_ne_bytes(hsum512_epi32_avx512(dot_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(norm_a_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(norm_b_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(sum_a_v).to_ne_bytes()),
            u32::from_ne_bytes(hsum512_epi32_avx512(sum_b_v).to_ne_bytes()),
        )
    };
    let bias_a = sum_a.wrapping_shl(7);
    let bias_b = sum_b.wrapping_shl(7);
    let mut dot = dot_biased.wrapping_add(bias_a);
    let mut norm_a_sq = norm_a_biased.wrapping_add(bias_a);
    let mut norm_b_sq = norm_b_biased.wrapping_add(bias_b);

    while i < len {
        // SAFETY: `i < len` where `len = min(a.len(), b.len())` guarantees `i` is within bounds.
        let (x, y) = unsafe { (*a.get_unchecked(i) as u32, *b.get_unchecked(i) as u32) };
        dot = dot.wrapping_add(x * y);
        norm_a_sq = norm_a_sq.wrapping_add(x * x);
        norm_b_sq = norm_b_sq.wrapping_add(y * y);
        i += 1;
    }

    CosineSimilarityPartsU8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

// ANCHOR[contextra-simd:AVX512-HSUM512-EPI32]
/// Horizontal sum of 16 x 32-bit signed integers in a 512-bit AVX-512 vector register.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx512f` instruction set extension.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn hsum512_epi32_avx512(v: __m512i) -> i32 {
    let v256 =
        // SAFETY: `avx512f` ist per `target_feature` aktiv; `_mm512_extracti64x4_epi64` braucht
        // nur `avx512f` (nicht `avx512dq`), beide Operationen arbeiten allein auf Registern.
        unsafe { _mm256_add_epi32(_mm512_castsi512_si256(v), _mm512_extracti64x4_epi64(v, 1)) };
    // SAFETY: Target feature `avx512f` is enabled and `v256` is a valid `__m256i` register.
    let vlow = unsafe { _mm256_castsi256_si128(v256) };
    // SAFETY: Target feature `avx512f` is enabled and `v256` is a valid `__m256i` register.
    let vhigh = unsafe { _mm256_extracti128_si256(v256, 1) };
    // SAFETY: Target feature `avx512f` is enabled and `vlow`, `vhigh` are valid `__m128i` registers.
    let v128 = unsafe { _mm_add_epi32(vlow, vhigh) };
    // SAFETY: Target feature `avx512f` is enabled and `v128` is a valid `__m128i` register.
    let v64 = unsafe { _mm_add_epi32(v128, _mm_srli_si128(v128, 8)) };
    // SAFETY: Target feature `avx512f` is enabled and `v64` is a valid `__m128i` register.
    let v32 = unsafe { _mm_add_epi32(v64, _mm_srli_si128(v64, 4)) };
    // SAFETY: Target feature `avx512f` is enabled and `v32` contains a valid 32-bit int at lane 0.
    unsafe { _mm_cvtsi128_si32(v32) }
}

// ANCHOR[contextra-simd:AVX512-BATCH-DOT-U8-I8-X4]
/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × i8 -> i32` mit AVX-512-VNNI (`vpdpbusd`).
///
/// `_mm512_dpbusd_epi32` akkumuliert `u8 * i8` direkt in `i32` ohne `i16`-Sättigung.
///
/// # Safety
/// Caller must ensure that target CPU supports `avx512f`, `avx512bw`, and `avx512vnni`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw", enable = "avx512vnni")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn batch_dot_u8_i8_x4_avx512vnni(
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

    // SAFETY: `avx512f` ist per Attribut aktiv; reine Registerinitialisierung.
    let (mut acc0, mut acc1, mut acc2, mut acc3) = unsafe {
        (
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
            _mm512_setzero_si512(),
        )
    };

    while i + 64 <= len {
        // SAFETY: `i + 64 <= len` garantiert 64 lesbare Bytes in allen fünf Slices.
        unsafe {
            let q = _mm512_loadu_si512(query_i8.as_ptr().add(i) as *const __m512i);
            let v0 = _mm512_loadu_si512(vecs_u8[0].as_ptr().add(i) as *const __m512i);
            let v1 = _mm512_loadu_si512(vecs_u8[1].as_ptr().add(i) as *const __m512i);
            let v2 = _mm512_loadu_si512(vecs_u8[2].as_ptr().add(i) as *const __m512i);
            let v3 = _mm512_loadu_si512(vecs_u8[3].as_ptr().add(i) as *const __m512i);

            acc0 = _mm512_dpbusd_epi32(acc0, v0, q);
            acc1 = _mm512_dpbusd_epi32(acc1, v1, q);
            acc2 = _mm512_dpbusd_epi32(acc2, v2, q);
            acc3 = _mm512_dpbusd_epi32(acc3, v3, q);
        }
        i += 64;
    }

    // SAFETY: `avx512f` ist aktiv; alle Akkumulatoren sind gültige `__m512i`-Register.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            hsum512_epi32_avx512(acc0),
            hsum512_epi32_avx512(acc1),
            hsum512_epi32_avx512(acc2),
            hsum512_epi32_avx512(acc3),
        )
    };

    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen fünf Slices.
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

// ANCHOR[contextra-simd:AVX512-BATCH-X4]
/// Horizontale Summe über vier Akkumulatoren.
///
/// # Safety
/// CPU muss `avx512f` unterstützen.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
#[inline]
// SAFETY: Vorbedingung (`avx512f`) sichert der aufrufende Kernel zu.
unsafe fn hsum_x4(acc: [__m512i; 4]) -> [i32; 4] {
    let [a0, a1, a2, a3] = acc;
    // SAFETY: `avx512f` ist per Attribut aktiv; reine Registeroperationen.
    unsafe {
        [
            hsum512_epi32_avx512(a0),
            hsum512_epi32_avx512(a1),
            hsum512_epi32_avx512(a2),
            hsum512_epi32_avx512(a3),
        ]
    }
}

/// `Σ v[i] · q[i]` für vier `u8`-Vektoren mit AVX-512BW über `i < full` (`full` durch 32 teilbar).
///
/// `load_q(i)` liefert 32 auf `i16` erweiterte Anfragewerte ab `i`. `vpmaddwd` summiert je zwei
/// Produkte direkt in `i32`; der Betrag eines Paars bleibt unter `2 · 255 · 255`, nichts sättigt.
///
/// # Safety
/// CPU muss `avx512f` und `avx512bw` unterstützen; `full <= v.len()` für alle vier Vektoren, und
/// `load_q(i)` muss für jedes durch 32 teilbare `i < full` gültig sein.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw")]
#[inline]
// SAFETY: Vorbedingungen (CPU-Features, Längen) sichert der aufrufende Kernel zu.
unsafe fn madd_x4_avx512bw(
    vecs_u8: [&[u8]; 4],
    full: usize,
    load_q: impl Fn(usize) -> __m512i,
) -> [i32; 4] {
    // SAFETY: `avx512f` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut acc = unsafe { [_mm512_setzero_si512(); 4] };
    let mut i = 0usize;
    while i < full {
        let q = load_q(i);
        for (sum, v) in acc.iter_mut().zip(vecs_u8) {
            // SAFETY: `i + 32 <= full <= v.len()`, weil `i` und `full` durch 32 teilbar sind;
            // `_mm256_loadu_si256` verlangt keine Ausrichtung. `avx512bw` ist aktiv.
            unsafe {
                let v = _mm512_cvtepu8_epi16(_mm256_loadu_si256(v.as_ptr().add(i).cast()));
                *sum = _mm512_add_epi32(*sum, _mm512_madd_epi16(v, q));
            }
        }
        i += 32;
    }
    // SAFETY: `avx512f` ist per Attribut aktiv.
    unsafe { hsum_x4(acc) }
}

/// Reste ab `from` für den `u8 × i8`-Batch (exakte Ganzzahlen, daher Skalarreferenz).
#[cfg(target_arch = "x86_64")]
#[inline]
fn add_tail_u8_i8_x4(
    head: [i32; 4],
    query_i8: &[i8],
    vecs_u8: [&[u8]; 4],
    from: usize,
    out_i32: &mut [i32; 4],
) {
    let query = query_i8.get(from..).unwrap_or_default();
    batch_dot_u8_i8_x4_scalar(
        query,
        vecs_u8.map(|v| v.get(from..).unwrap_or_default()),
        out_i32,
    );
    for (out, head) in out_i32.iter_mut().zip(head) {
        *out = out.wrapping_add(head);
    }
}

/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × i8 -> i32` mit AVX-512BW (CPU ohne VNNI).
///
/// # Safety
/// CPU muss `avx512f` und `avx512bw` unterstützen.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw")]
// SAFETY: Vorbedingungen (CPU-Features) prüft der Dispatch.
pub(crate) unsafe fn batch_dot_u8_i8_x4_avx512bw(
    query_i8: &[i8],
    vecs_u8: [&[u8]; 4],
    out_i32: &mut [i32; 4],
) {
    let len = vecs_u8
        .iter()
        .fold(query_i8.len(), |len, v| len.min(v.len()));
    let full = len - len % 32;
    // SAFETY: `full <= len` begrenzt alle Zugriffe; `madd_x4_avx512bw` ruft `load_q` nur für
    // `i + 32 <= full <= query_i8.len()`. Vorzeichen: `vpmovsxbw` für die `i8`-Anfrage.
    let head = unsafe {
        madd_x4_avx512bw(vecs_u8, full, |i| {
            _mm512_cvtepi8_epi16(_mm256_loadu_si256(query_i8.as_ptr().add(i).cast()))
        })
    };
    add_tail_u8_i8_x4(head, query_i8, vecs_u8, full, out_i32);
}

/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` mit AVX-512BW (CPU ohne VNNI).
///
/// # Safety
/// CPU muss `avx512f` und `avx512bw` unterstützen.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw")]
// SAFETY: Vorbedingungen (CPU-Features) prüft der Dispatch.
pub(crate) unsafe fn batch_dot_u8_u8_x4_avx512bw(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let len = vecs_u8
        .iter()
        .fold(query_u8.len(), |len, v| len.min(v.len()));
    let full = len - len % 32;
    // SAFETY: wie `batch_dot_u8_i8_x4_avx512bw`; `vpmovzxbw`, weil die Anfrage vorzeichenlos ist.
    let head = unsafe {
        madd_x4_avx512bw(vecs_u8, full, |i| {
            _mm512_cvtepu8_epi16(_mm256_loadu_si256(query_u8.as_ptr().add(i).cast()))
        })
    };
    add_tail_u8_u8_x4(
        head.map(i32::cast_unsigned),
        query_u8,
        vecs_u8,
        full,
        out_u32,
    );
}

/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` mit AVX-512-VNNI (`vpdpbusd`).
///
/// `vpdpbusd` multipliziert `u8` (zweites Argument) mit `i8` (drittes) und addiert modulo 2³².
/// Die Anfrage steht vorzeichenlos, die Vektoren werden mit `v ^ 0x80 = v − 128` verschoben:
/// `Σ q·v = Σ q·(v − 128) + 128 · Σ q`. So genügt eine Korrektursumme für alle vier Vektoren.
///
/// # Safety
/// CPU muss `avx512f`, `avx512bw` und `avx512vnni` unterstützen.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f", enable = "avx512bw", enable = "avx512vnni")]
// SAFETY: Vorbedingungen (CPU-Features) prüft der Dispatch.
pub(crate) unsafe fn batch_dot_u8_u8_x4_avx512vnni(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let len = vecs_u8
        .iter()
        .fold(query_u8.len(), |len, v| len.min(v.len()));
    let mut i = 0usize;
    // SAFETY: `avx512f` ist per Attribut aktiv; reine Registerinitialisierung.
    let (sign_flip, ones, mut sum_q, mut acc) = unsafe {
        (
            _mm512_set1_epi8(i8::MIN),
            _mm512_set1_epi8(1),
            _mm512_setzero_si512(),
            [_mm512_setzero_si512(); 4],
        )
    };
    while i + 64 <= len {
        // SAFETY: `i + 64 <= len` garantiert 64 lesbare Bytes in der Anfrage und allen Vektoren;
        // `_mm512_loadu_si512` verlangt keine Ausrichtung. `avx512vnni` ist aktiv.
        unsafe {
            let q = _mm512_loadu_si512(query_u8.as_ptr().add(i).cast());
            sum_q = _mm512_dpbusd_epi32(sum_q, q, ones);
            for (sum, v) in acc.iter_mut().zip(vecs_u8) {
                let v = _mm512_loadu_si512(v.as_ptr().add(i).cast());
                *sum = _mm512_dpbusd_epi32(*sum, q, _mm512_xor_si512(v, sign_flip));
            }
        }
        i += 64;
    }
    // SAFETY: `avx512f` ist per Attribut aktiv; alle Register sind gültig.
    let (biased, bias) = unsafe { (hsum_x4(acc), hsum512_epi32_avx512(sum_q).wrapping_mul(128)) };
    let head = biased.map(|sum| sum.wrapping_add(bias).cast_unsigned());
    add_tail_u8_u8_x4(head, query_u8, vecs_u8, i, out_u32);
}

// ANCHOR[contextra-simd:AVX512-F32-U8-SCALED]
// Gemischte Kerne für den Grobscan: 16 `f32`-Bahnen ohne FMA. Die dequantisierten Werte
// `c · scale + min` sind damit bitgleich zum Skalar; die Summen nicht, weil Bahnzahl und
// Endbaum abweichen. Diese Kerne gehören nicht zur Bitgleichheitszusage (SPEC §2.1).

/// Sechzehn dequantisierte Werte `code · scale + min` ab `off`.
///
/// # Safety
/// CPU muss `avx512f` unterstützen; `off + 16` darf keine der drei Slices überschreiten.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
#[inline]
// SAFETY: Vorbedingungen (CPU-Feature, Längen) sichert der aufrufende Kernel zu.
unsafe fn dequant16(code: &[u8], scales: &[f32], mins: &[f32], off: usize) -> __m512 {
    // SAFETY: Aufrufer garantiert `off + 16 <= len` aller Slices; `loadu` verlangt keine
    // Ausrichtung, die Umwandlung `u8 -> i32 -> f32` ist exakt.
    unsafe {
        let c = _mm512_cvtepi32_ps(_mm512_cvtepu8_epi32(_mm_loadu_si128(
            code.as_ptr().add(off).cast(),
        )));
        _mm512_add_ps(
            _mm512_mul_ps(c, _mm512_loadu_ps(scales.as_ptr().add(off))),
            _mm512_loadu_ps(mins.as_ptr().add(off)),
        )
    }
}

/// Quadrierte euklidische Distanz `f32` gegen dequantisierte `u8`-Codes (AVX-512F).
///
/// # Safety
/// CPU muss `avx512f` unterstützen.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Vorbedingung (CPU-Feature) prüft der Dispatch.
pub(crate) unsafe fn euclidean_distance_sq_f32_u8_avx512(
    a: &[f32],
    b: &[u8],
    alphas: &[f32],
    mins: &[f32],
) -> f32 {
    let len = a.len().min(b.len()).min(alphas.len()).min(mins.len());
    let mut i = 0usize;
    // SAFETY: `avx512f` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut sum_v = unsafe { _mm512_setzero_ps() };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` garantiert 16 lesbare Elemente in allen vier Slices.
        unsafe {
            let x = _mm512_loadu_ps(a.as_ptr().add(i));
            let diff = _mm512_sub_ps(x, dequant16(b, alphas, mins, i));
            sum_v = _mm512_add_ps(sum_v, _mm512_mul_ps(diff, diff));
        }
        i += 16;
    }
    // SAFETY: `avx512f` ist per Attribut aktiv.
    let mut sum = unsafe { hsum512_ps_avx(sum_v) };
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let y =
                f32::from(*b.get_unchecked(i)) * *alphas.get_unchecked(i) + *mins.get_unchecked(i);
            let diff = *a.get_unchecked(i) - y;
            sum += diff * diff;
        }
        i += 1;
    }
    sum
}

/// Summiert `dot`, `‖x‖²`, `‖y‖²` über je 16 `f32`-Bahnen, danach den Rest.
///
/// # Safety
/// CPU muss `avx512f` unterstützen; `load(i)` muss für `i + 16 <= len` gültig sein, `scalar(i)`
/// für `i < len`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
#[inline]
// SAFETY: Vorbedingungen (CPU-Feature, Längen) sichert der aufrufende Kernel zu.
unsafe fn cosine_parts_avx512(
    len: usize,
    load: impl Fn(usize) -> (__m512, __m512),
    scalar: impl Fn(usize) -> (f32, f32),
) -> CosineSimilarityPartsF32U8 {
    // SAFETY: `avx512f` ist per Attribut aktiv; reine Registerinitialisierung.
    let (mut dot_v, mut na_v, mut nb_v) = unsafe {
        (
            _mm512_setzero_ps(),
            _mm512_setzero_ps(),
            _mm512_setzero_ps(),
        )
    };
    let mut i = 0usize;
    while i + 16 <= len {
        let (x, y) = load(i);
        // SAFETY: `avx512f` ist per Attribut aktiv; reine Registeroperationen.
        unsafe {
            dot_v = _mm512_add_ps(dot_v, _mm512_mul_ps(x, y));
            na_v = _mm512_add_ps(na_v, _mm512_mul_ps(x, x));
            nb_v = _mm512_add_ps(nb_v, _mm512_mul_ps(y, y));
        }
        i += 16;
    }
    // SAFETY: `avx512f` ist per Attribut aktiv; alle Register sind gültig.
    let (mut dot, mut norm_a_sq, mut norm_b_sq) = unsafe {
        (
            hsum512_ps_avx(dot_v),
            hsum512_ps_avx(na_v),
            hsum512_ps_avx(nb_v),
        )
    };
    while i < len {
        let (x, y) = scalar(i);
        dot += x * y;
        norm_a_sq += x * x;
        norm_b_sq += y * y;
        i += 1;
    }
    CosineSimilarityPartsF32U8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

/// Kosinus-Komponenten `f32` gegen dequantisierte `u8`-Codes (AVX-512F).
///
/// # Safety
/// CPU muss `avx512f` unterstützen.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Vorbedingung (CPU-Feature) prüft der Dispatch.
pub(crate) unsafe fn cosine_parts_f32_u8_scaled_avx512(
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
    // SAFETY: `avx512f` ist per Attribut aktiv; `len` ist die kürzeste Länge, beide Closures
    // greifen nur unterhalb davon zu.
    unsafe {
        cosine_parts_avx512(
            len,
            |i| {
                (
                    _mm512_loadu_ps(query.as_ptr().add(i)),
                    dequant16(code, inv_scales, mins, i),
                )
            },
            |i| {
                (
                    *query.get_unchecked(i),
                    f32::from(*code.get_unchecked(i)) * *inv_scales.get_unchecked(i)
                        + *mins.get_unchecked(i),
                )
            },
        )
    }
}

/// Kosinus-Komponenten zwischen zwei dequantisierten `u8`-Codes (AVX-512F).
///
/// # Safety
/// CPU muss `avx512f` unterstützen.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f")]
// SAFETY: Vorbedingung (CPU-Feature) prüft der Dispatch.
pub(crate) unsafe fn cosine_parts_u8_u8_scaled_avx512(
    a: &[u8],
    b: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    let len = a.len().min(b.len()).min(inv_scales.len()).min(mins.len());
    // SAFETY: wie `cosine_parts_f32_u8_scaled_avx512`.
    unsafe {
        cosine_parts_avx512(
            len,
            |i| {
                (
                    dequant16(a, inv_scales, mins, i),
                    dequant16(b, inv_scales, mins, i),
                )
            },
            |i| {
                let (s, m) = (*inv_scales.get_unchecked(i), *mins.get_unchecked(i));
                (
                    f32::from(*a.get_unchecked(i)) * s + m,
                    f32::from(*b.get_unchecked(i)) * s + m,
                )
            },
        )
    }
}
