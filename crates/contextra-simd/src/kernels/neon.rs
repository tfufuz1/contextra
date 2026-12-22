// FILE-CONTEXT
// ZWECK: ARM NEON SIMD-Intrinsics für f32 Distanzberechnungen.
// INVARIANTEN: Target-Architektur aarch64 / neon.

//! # Modul `kernels::neon`
//!
//! **Ring-Zugehörigkeit:** Ring 0 (Unsafe-Insel).
//!
//! **Zweck:**
//! Hardwarespezifische Distanzberechnung für ARM 64-Bit-Prozessoren (AArch64) mittels ARM NEON-Intrinsics.
//! NEON stellt 128-Bit breite Vektorregister (`float32x4_t`) bereit, womit vier 32-Bit Gleitkommazahlen
//! parallel in einem einzigen Befehlstakt verarbeitet werden (`vld1q_f32`, `vfmaq_f32`, etc.).
//!
//! **Architektur und Invarianten:**
//! - Nur aktiv unter `#[cfg(target_arch = "aarch64")]`.
//! - Alle Kernel sind `unsichere Funktionen`, da der Aufrufer sicherstellen muss, dass die NEON-Erweiterung
//!   vorhanden ist und die Vektorlängen übereinstimmen.
//! - Schleifen werden in 4-Element-Schritten durchlaufen (`i + 4 <= len`), der verbleibende Rest
//!   wird in einer skalaren Nachschleife (`while i < len`) abgearbeitet.

#[cfg(target_arch = "aarch64")]
use super::scalar::{add_tail_u8_u8_x4, CosineSimilarityPartsF32U8};
#[cfg(target_arch = "aarch64")]
use std::arch::aarch64::*;

// ANCHOR[contextra-simd:NEON-COSINE-F32]
/// Computes the cosine distance between two `f32` slices using ARM NEON intrinsics.
///
/// # Safety
///
/// - The caller must ensure that the CPU supports `aarch64` NEON instructions.
/// - Slices `a` and `b` must have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn cosine_distance_neon(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Initializing 128-bit vector register with 0.0 float values under NEON target feature.
    let mut dot_v = unsafe { vdupq_n_f32(0.0) };
    // SAFETY: Initializing 128-bit vector register with 0.0 float values under NEON target feature.
    let mut norm_a_v = unsafe { vdupq_n_f32(0.0) };
    // SAFETY: Initializing 128-bit vector register with 0.0 float values under NEON target feature.
    let mut norm_b_v = unsafe { vdupq_n_f32(0.0) };

    while i + 4 <= len {
        // SAFETY:
        // 1. Feature: Target feature `neon` is enabled via function attribute.
        // 2. Length/Tail: `i + 4 <= len` where `len == a.len() == b.len()` guarantees `a.as_ptr().add(i)` and `b.as_ptr().add(i)` are valid for reading 4 contiguous `f32` elements.
        // 3. Alignment: `vld1q_f32` handles unaligned float pointer reads safely.
        let (va, vb) = unsafe { (vld1q_f32(a.as_ptr().add(i)), vld1q_f32(b.as_ptr().add(i))) };

        // SAFETY: Target feature `neon` is enabled and vector registers are valid `float32x4_t`.
        dot_v = unsafe { vfmaq_f32(dot_v, va, vb) };
        // SAFETY: Target feature `neon` is enabled and vector registers are valid `float32x4_t`.
        norm_a_v = unsafe { vfmaq_f32(norm_a_v, va, va) };
        // SAFETY: Target feature `neon` is enabled and vector registers are valid `float32x4_t`.
        norm_b_v = unsafe { vfmaq_f32(norm_b_v, vb, vb) };

        i += 4;
    }

    // SAFETY: Target feature `neon` is enabled and vector registers are valid `float32x4_t`.
    let mut dot = unsafe { vaddvq_f32(dot_v) };
    // SAFETY: Target feature `neon` is enabled and vector registers are valid `float32x4_t`.
    let mut norm_a = unsafe { vaddvq_f32(norm_a_v) };
    // SAFETY: Target feature `neon` is enabled and vector registers are valid `float32x4_t`.
    let mut norm_b = unsafe { vaddvq_f32(norm_b_v) };

    while i < len {
        // SAFETY: Loop condition `i < len` guarantees index `i` is within bounds of slice `a` and `b` (`a.len() == b.len()`).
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

// ANCHOR[contextra-simd:NEON-EUCLIDEAN-F32]
/// Computes the Euclidean distance between two `f32` slices using ARM NEON intrinsics.
///
/// # Safety
///
/// - The caller must ensure that the CPU supports `aarch64` NEON instructions.
/// - Slices `a` and `b` must have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn euclidean_distance_neon(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Initializing 128-bit vector register with 0.0 float values under NEON target feature.
    let mut sum_v = unsafe { vdupq_n_f32(0.0) };

    while i + 4 <= len {
        // SAFETY:
        // 1. Feature: Target feature `neon` is enabled via function attribute.
        // 2. Length/Tail: `i + 4 <= len` where `len == a.len() == b.len()` guarantees 4 readable contiguous `f32` elements.
        // 3. Alignment: `vld1q_f32` handles unaligned float pointer reads safely.
        let (va, vb) = unsafe { (vld1q_f32(a.as_ptr().add(i)), vld1q_f32(b.as_ptr().add(i))) };
        // SAFETY: Target feature `neon` is enabled and registers are valid `float32x4_t`.
        let diff = unsafe { vsubq_f32(va, vb) };

        // SAFETY: Target feature `neon` is enabled and registers are valid `float32x4_t`.
        sum_v = unsafe { vfmaq_f32(sum_v, diff, diff) };

        i += 4;
    }

    // SAFETY: Target feature `neon` is enabled and register is valid `float32x4_t`.
    let mut sum = unsafe { vaddvq_f32(sum_v) };

    while i < len {
        // SAFETY: Loop condition `i < len` guarantees index `i` is within bounds of slices `a` and `b` (`a.len() == b.len()`).
        let (x, y) = unsafe { (*a.get_unchecked(i), *b.get_unchecked(i)) };
        let diff = x - y;
        sum += diff * diff;
        i += 1;
    }

    sum.sqrt()
}

// ANCHOR[contextra-simd:NEON-DOT-F32]
/// Computes the dot product distance between two `f32` slices using ARM NEON intrinsics.
///
/// # Safety
///
/// - The caller must ensure that the CPU supports `aarch64` NEON instructions.
/// - Slices `a` and `b` must have equal lengths (`a.len() == b.len()`).
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
pub(crate) unsafe fn dot_product_neon(a: &[f32], b: &[f32]) -> f32 {
    let len = a.len();
    let mut i = 0;

    // SAFETY: Initializing 128-bit vector register with 0.0 float values under NEON target feature.
    let mut dot_v = unsafe { vdupq_n_f32(0.0) };

    while i + 4 <= len {
        // SAFETY:
        // 1. Feature: Target feature `neon` is enabled via function attribute.
        // 2. Length/Tail: `i + 4 <= len` where `len == a.len() == b.len()` guarantees 4 readable contiguous `f32` elements.
        // 3. Alignment: `vld1q_f32` handles unaligned float pointer reads safely.
        let (va, vb) = unsafe { (vld1q_f32(a.as_ptr().add(i)), vld1q_f32(b.as_ptr().add(i))) };

        // SAFETY: Target feature `neon` is enabled and registers are valid `float32x4_t`.
        dot_v = unsafe { vfmaq_f32(dot_v, va, vb) };

        i += 4;
    }

    // SAFETY: Target feature `neon` is enabled and register is valid `float32x4_t`.
    let mut dot = unsafe { vaddvq_f32(dot_v) };

    while i < len {
        // SAFETY: Loop condition `i < len` guarantees index `i` is within bounds of slices `a` and `b` (`a.len() == b.len()`).
        let (x, y) = unsafe { (*a.get_unchecked(i), *b.get_unchecked(i)) };
        dot += x * y;
        i += 1;
    }

    -dot
}

// ANCHOR[contextra-simd:NEON-UDOT]
/// `UDOT`-Befehl per Inline-Assembler (`vdotq_u32` ist in Rust 1.89 noch instabil).
///
/// # Safety
/// CPU muss `dotprod` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon,dotprod")]
#[inline]
// SAFETY: Preconditions (target feature availability) verified by caller.
unsafe fn udot_u32(mut acc: uint32x4_t, a: uint8x16_t, b: uint8x16_t) -> uint32x4_t {
    // SAFETY: Reiner Registerbefehl ohne Speicherzugriff; `dotprod` ist per Attribut aktiv.
    unsafe {
        core::arch::asm!(
            "udot {acc:v}.4s, {a:v}.16b, {b:v}.16b",
            acc = inout(vreg) acc,
            a = in(vreg) a,
            b = in(vreg) b,
            options(pure, nomem, nostack),
        );
    }
    acc
}

// ANCHOR[contextra-simd:NEON-U8]
// Ganzzahl-Kerne (u8): Ergebnis exakt gleich dem Skalar (D-208 §4.1). Beide Varianten (Basis mit
// `vmull_u8` + `vpadalq_u16`, `dotprod` mit `vdotq_u32`) summieren in `u32` ohne Zwischenrundung.

/// Skalarer Rest für die u8-Kerne: Summe über `a[i]*b[i]` ab Index `from`.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn tail_u8(a: &[u8], b: &[u8], from: usize, len: usize) -> (u32, u32, u32) {
    let (mut dot, mut na, mut nb) = (0u32, 0u32, 0u32);
    let ta = a.get(from..len).unwrap_or_default();
    let tb = b.get(from..len).unwrap_or_default();
    for (&x, &y) in ta.iter().zip(tb) {
        let (x, y) = (u32::from(x), u32::from(y));
        dot = dot.wrapping_add(x * y);
        na = na.wrapping_add(x * x);
        nb = nb.wrapping_add(y * y);
    }
    (dot, na, nb)
}

/// Quadrierte euklidische Distanz, skalarer Rest.
#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn tail_euc_u8(a: &[u8], b: &[u8], from: usize, len: usize) -> u32 {
    let mut s = 0u32;
    let ta = a.get(from..len).unwrap_or_default();
    let tb = b.get(from..len).unwrap_or_default();
    for (&x, &y) in ta.iter().zip(tb) {
        let d = u32::from(x.abs_diff(y));
        s = s.wrapping_add(d * d);
    }
    s
}

/// Dot-Produkt `u8` (Basis-NEON).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn dot_product_u8_neon(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut acc = unsafe { vdupq_n_u32(0) };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len <= a.len(), b.len()`; `vld1q_u8` liest unausgerichtet 16 Bytes.
        let (va, vb) = unsafe { (vld1q_u8(a.as_ptr().add(i)), vld1q_u8(b.as_ptr().add(i))) };
        // SAFETY: `neon` aktiv, Operanden gültige Vektorregister; u8*u8 passt in u16.
        acc = unsafe {
            let lo = vmull_u8(vget_low_u8(va), vget_low_u8(vb));
            let hi = vmull_high_u8(va, vb);
            vpadalq_u16(vpadalq_u16(acc, lo), hi)
        };
        i += 16;
    }
    // SAFETY: `neon` aktiv, `acc` gültiges Register.
    let head = unsafe { vaddvq_u32(acc) };
    head.wrapping_add(tail_u8(a, b, i, len).0)
}

/// Dot-Produkt `u8` mit `dotprod` (`vdotq_u32`).
///
/// # Safety
/// CPU muss `neon` und `dotprod` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon,dotprod")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn dot_product_u8_neon_dotprod(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut acc = unsafe { vdupq_n_u32(0) };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len <= a.len(), b.len()`; unausgerichtetes Laden ist erlaubt.
        let (va, vb) = unsafe { (vld1q_u8(a.as_ptr().add(i)), vld1q_u8(b.as_ptr().add(i))) };
        // SAFETY: `dotprod` per Attribut aktiv, Operanden gültige Register.
        acc = unsafe { udot_u32(acc, va, vb) };
        i += 16;
    }
    // SAFETY: `neon` aktiv, `acc` gültiges Register.
    let head = unsafe { vaddvq_u32(acc) };
    head.wrapping_add(tail_u8(a, b, i, len).0)
}

/// Quadrierte euklidische Distanz `u8` (Basis-NEON).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn euclidean_distance_sq_u8_neon(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut acc = unsafe { vdupq_n_u32(0) };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len <= a.len(), b.len()`; unausgerichtetes Laden ist erlaubt.
        let (va, vb) = unsafe { (vld1q_u8(a.as_ptr().add(i)), vld1q_u8(b.as_ptr().add(i))) };
        // SAFETY: `neon` aktiv; |a-b| <= 255, Quadrat passt in u16.
        acc = unsafe {
            let d = vabdq_u8(va, vb);
            let lo = vmull_u8(vget_low_u8(d), vget_low_u8(d));
            let hi = vmull_high_u8(d, d);
            vpadalq_u16(vpadalq_u16(acc, lo), hi)
        };
        i += 16;
    }
    // SAFETY: `neon` aktiv, `acc` gültiges Register.
    let head = unsafe { vaddvq_u32(acc) };
    head.wrapping_add(tail_euc_u8(a, b, i, len))
}

/// Quadrierte euklidische Distanz `u8` mit `dotprod`.
///
/// # Safety
/// CPU muss `neon` und `dotprod` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon,dotprod")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn euclidean_distance_sq_u8_neon_dotprod(a: &[u8], b: &[u8]) -> u32 {
    let len = a.len().min(b.len());
    let mut i = 0;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut acc = unsafe { vdupq_n_u32(0) };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len <= a.len(), b.len()`; unausgerichtetes Laden ist erlaubt.
        let (va, vb) = unsafe { (vld1q_u8(a.as_ptr().add(i)), vld1q_u8(b.as_ptr().add(i))) };
        // SAFETY: `dotprod` per Attribut aktiv, Operanden gültige Register.
        acc = unsafe {
            let d = vabdq_u8(va, vb);
            udot_u32(acc, d, d)
        };
        i += 16;
    }
    // SAFETY: `neon` aktiv, `acc` gültiges Register.
    let head = unsafe { vaddvq_u32(acc) };
    head.wrapping_add(tail_euc_u8(a, b, i, len))
}

/// Cosinus-Teilsummen `u8` (Basis-NEON).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn cosine_similarity_parts_u8_neon(
    a: &[u8],
    b: &[u8],
) -> super::scalar::CosineSimilarityPartsU8 {
    let len = a.len().min(b.len());
    let mut i = 0;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let (mut d, mut na, mut nb) = unsafe { (vdupq_n_u32(0), vdupq_n_u32(0), vdupq_n_u32(0)) };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len <= a.len(), b.len()`; unausgerichtetes Laden ist erlaubt.
        let (va, vb) = unsafe { (vld1q_u8(a.as_ptr().add(i)), vld1q_u8(b.as_ptr().add(i))) };
        // SAFETY: `neon` aktiv, Operanden gültige Register; u8*u8 passt in u16.
        unsafe {
            d = vpadalq_u16(
                vpadalq_u16(d, vmull_u8(vget_low_u8(va), vget_low_u8(vb))),
                vmull_high_u8(va, vb),
            );
            na = vpadalq_u16(
                vpadalq_u16(na, vmull_u8(vget_low_u8(va), vget_low_u8(va))),
                vmull_high_u8(va, va),
            );
            nb = vpadalq_u16(
                vpadalq_u16(nb, vmull_u8(vget_low_u8(vb), vget_low_u8(vb))),
                vmull_high_u8(vb, vb),
            );
        }
        i += 16;
    }
    let (t_d, t_a, t_b) = tail_u8(a, b, i, len);
    // SAFETY: `neon` aktiv, Akkumulatoren gültige Register.
    let (h_d, h_a, h_b) = unsafe { (vaddvq_u32(d), vaddvq_u32(na), vaddvq_u32(nb)) };
    super::scalar::CosineSimilarityPartsU8 {
        dot: h_d.wrapping_add(t_d),
        norm_a_sq: h_a.wrapping_add(t_a),
        norm_b_sq: h_b.wrapping_add(t_b),
    }
}

/// Cosinus-Teilsummen `u8` mit `dotprod`.
///
/// # Safety
/// CPU muss `neon` und `dotprod` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon,dotprod")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn cosine_similarity_parts_u8_neon_dotprod(
    a: &[u8],
    b: &[u8],
) -> super::scalar::CosineSimilarityPartsU8 {
    let len = a.len().min(b.len());
    let mut i = 0;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let (mut d, mut na, mut nb) = unsafe { (vdupq_n_u32(0), vdupq_n_u32(0), vdupq_n_u32(0)) };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len <= a.len(), b.len()`; unausgerichtetes Laden ist erlaubt.
        let (va, vb) = unsafe { (vld1q_u8(a.as_ptr().add(i)), vld1q_u8(b.as_ptr().add(i))) };
        // SAFETY: `dotprod` per Attribut aktiv, Operanden gültige Register.
        unsafe {
            d = udot_u32(d, va, vb);
            na = udot_u32(na, va, va);
            nb = udot_u32(nb, vb, vb);
        }
        i += 16;
    }
    let (t_d, t_a, t_b) = tail_u8(a, b, i, len);
    // SAFETY: `neon` aktiv, Akkumulatoren gültige Register.
    let (h_d, h_a, h_b) = unsafe { (vaddvq_u32(d), vaddvq_u32(na), vaddvq_u32(nb)) };
    super::scalar::CosineSimilarityPartsU8 {
        dot: h_d.wrapping_add(t_d),
        norm_a_sq: h_a.wrapping_add(t_a),
        norm_b_sq: h_b.wrapping_add(t_b),
    }
}

// ANCHOR[contextra-simd:NEON-F32-BYTES]
/// Lädt 4 LE-`f32` aus `b_bytes` ab Byte `off` (little-endian Host: Bytes = f32-Layout).
///
/// # Safety
/// `neon` aktiv; `off + 16 <= b_bytes.len()`.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
#[inline]
// SAFETY: Preconditions verified by caller.
unsafe fn load_f32x4_le(b_bytes: &[u8], off: usize) -> float32x4_t {
    // SAFETY: Aufrufer garantiert 16 lesbare Bytes ab `off`; aarch64-Linux ist little-endian,
    // `vld1q_u8` + Reinterpret liest unausgerichtet und entspricht `f32::from_le_bytes`.
    unsafe { vreinterpretq_f32_u8(vld1q_u8(b_bytes.as_ptr().add(off))) }
}

/// Liest das `i`-te LE-`f32` aus `b_bytes` (nur für `i*4+4 <= len`).
#[cfg(target_arch = "aarch64")]
#[inline(always)]
fn le_f32_at(b_bytes: &[u8], i: usize) -> Option<f32> {
    let chunk = b_bytes.get(i * 4..)?;
    let arr = chunk.first_chunk::<4>()?;
    Some(f32::from_le_bytes(*arr))
}

/// Cosinus-Distanz `f32` gegen rohe LE-`f32`-Bytes (NEON).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn cosine_distance_f32_bytes_neon(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len().min(b_bytes.len() / 4);
    let mut i = 0;
    let (mut dv, mut av, mut bv) =
        // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
        unsafe { (vdupq_n_f32(0.0), vdupq_n_f32(0.0), vdupq_n_f32(0.0)) };
    while i + 4 <= len {
        // SAFETY: `i + 4 <= len <= a.len()` und `(i+4)*4 <= b_bytes.len()`.
        let (va, vb) = unsafe { (vld1q_f32(a.as_ptr().add(i)), load_f32x4_le(b_bytes, i * 4)) };
        // SAFETY: `neon` aktiv, Operanden gültige `float32x4_t`.
        unsafe {
            dv = vfmaq_f32(dv, va, vb);
            av = vfmaq_f32(av, va, va);
            bv = vfmaq_f32(bv, vb, vb);
        }
        i += 4;
    }
    // SAFETY: `neon` aktiv, Akkumulatoren gültige Register.
    let (mut dot, mut na, mut nb) = unsafe { (vaddvq_f32(dv), vaddvq_f32(av), vaddvq_f32(bv)) };
    while i < len {
        if let (Some(&x), Some(y)) = (a.get(i), le_f32_at(b_bytes, i)) {
            dot += x * y;
            na += x * x;
            nb += y * y;
        }
        i += 1;
    }
    if na == 0.0 || nb == 0.0 {
        return 1.0;
    }
    1.0 - (dot / (na.sqrt() * nb.sqrt())).clamp(-1.0, 1.0)
}

/// Euklidische Distanz `f32` gegen rohe LE-`f32`-Bytes (NEON).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn euclidean_distance_f32_bytes_neon(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len().min(b_bytes.len() / 4);
    let mut i = 0;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut sv = unsafe { vdupq_n_f32(0.0) };
    while i + 4 <= len {
        // SAFETY: `i + 4 <= len <= a.len()` und `(i+4)*4 <= b_bytes.len()`.
        let (va, vb) = unsafe { (vld1q_f32(a.as_ptr().add(i)), load_f32x4_le(b_bytes, i * 4)) };
        // SAFETY: `neon` aktiv, Operanden gültige `float32x4_t`.
        sv = unsafe {
            let d = vsubq_f32(va, vb);
            vfmaq_f32(sv, d, d)
        };
        i += 4;
    }
    // SAFETY: `neon` aktiv, `sv` gültiges Register.
    let mut sum = unsafe { vaddvq_f32(sv) };
    while i < len {
        if let (Some(&x), Some(y)) = (a.get(i), le_f32_at(b_bytes, i)) {
            let d = x - y;
            sum += d * d;
        }
        i += 1;
    }
    sum.sqrt()
}

/// Dot-Produkt-Distanz (`-dot`) `f32` gegen rohe LE-`f32`-Bytes (NEON).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn dot_product_f32_bytes_neon(a: &[f32], b_bytes: &[u8]) -> f32 {
    let len = a.len().min(b_bytes.len() / 4);
    let mut i = 0;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut dv = unsafe { vdupq_n_f32(0.0) };
    while i + 4 <= len {
        // SAFETY: `i + 4 <= len <= a.len()` und `(i+4)*4 <= b_bytes.len()`.
        let (va, vb) = unsafe { (vld1q_f32(a.as_ptr().add(i)), load_f32x4_le(b_bytes, i * 4)) };
        // SAFETY: `neon` aktiv, Operanden gültige `float32x4_t`.
        dv = unsafe { vfmaq_f32(dv, va, vb) };
        i += 4;
    }
    // SAFETY: `neon` aktiv, `dv` gültiges Register.
    let mut dot = unsafe { vaddvq_f32(dv) };
    while i < len {
        if let (Some(&x), Some(y)) = (a.get(i), le_f32_at(b_bytes, i)) {
            dot += x * y;
        }
        i += 1;
    }
    -dot
}

// ANCHOR[contextra-simd:NEON-BATCH-DOT-U8-I8-X4]
/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × i8 -> i32` mit ARM NEON.
///
/// Erweitert `u8 → u16 → i16` und `i8 → i16` ohne Sättigung (`vmull_s16` + `vpadalq_s32`).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn batch_dot_u8_i8_x4_neon(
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

    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let (mut acc0, mut acc1, mut acc2, mut acc3) = unsafe {
        (
            vdupq_n_s32(0),
            vdupq_n_s32(0),
            vdupq_n_s32(0),
            vdupq_n_s32(0),
        )
    };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` garantiert 8 lesbare Elemente in allen fünf Slices.
        unsafe {
            let q = vmovl_s8(vld1_s8(query_i8.as_ptr().add(i)));
            let ql = vget_low_s16(q);
            let qh = vget_high_s16(q);

            let v0 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(vecs_u8[0].as_ptr().add(i))));
            let v1 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(vecs_u8[1].as_ptr().add(i))));
            let v2 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(vecs_u8[2].as_ptr().add(i))));
            let v3 = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(vecs_u8[3].as_ptr().add(i))));

            acc0 = vaddq_s32(
                acc0,
                vaddq_s32(
                    vmull_s16(vget_low_s16(v0), ql),
                    vmull_s16(vget_high_s16(v0), qh),
                ),
            );
            acc1 = vaddq_s32(
                acc1,
                vaddq_s32(
                    vmull_s16(vget_low_s16(v1), ql),
                    vmull_s16(vget_high_s16(v1), qh),
                ),
            );
            acc2 = vaddq_s32(
                acc2,
                vaddq_s32(
                    vmull_s16(vget_low_s16(v2), ql),
                    vmull_s16(vget_high_s16(v2), qh),
                ),
            );
            acc3 = vaddq_s32(
                acc3,
                vaddq_s32(
                    vmull_s16(vget_low_s16(v3), ql),
                    vmull_s16(vget_high_s16(v3), qh),
                ),
            );
        }
        i += 8;
    }

    // SAFETY: `neon` ist aktiv; alle Akkumulatoren sind gültige Register.
    let (mut s0, mut s1, mut s2, mut s3) = unsafe {
        (
            vaddvq_s32(acc0),
            vaddvq_s32(acc1),
            vaddvq_s32(acc2),
            vaddvq_s32(acc3),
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

// ANCHOR[contextra-simd:NEON-EUCLIDEAN-SQ-F32-U8]
/// Vektorisierte quadrierte euklidische Distanz `f32` vs. SQ8-dequantisierte `u8` (NEON).
///
/// Ohne FMA: Die dequantisierten Werte sind bitgleich zum Skalar. Die Summe über vier Bahnen
/// (Endbaum `(s₀ + s₁) + (s₂ + s₃)`) ist es nicht und gehört nicht zur Bitgleichheitszusage.
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn euclidean_distance_sq_f32_u8_neon(
    a: &[f32],
    b: &[u8],
    alphas: &[f32],
    mins: &[f32],
) -> f32 {
    let len = a.len().min(b.len()).min(alphas.len()).min(mins.len());
    let mut i = 0usize;
    // SAFETY: `neon` ist aktiv; reine Registerinitialisierung.
    let mut sum_v = unsafe { vdupq_n_f32(0.0) };
    while i + 4 <= len {
        // SAFETY: `i + 4 <= len` garantiert 4 lesbare Elemente in allen vier Slices.
        unsafe {
            let d = vsubq_f32(vld1q_f32(a.as_ptr().add(i)), dequant4(b, alphas, mins, i));
            sum_v = vaddq_f32(sum_v, vmulq_f32(d, d));
        }
        i += 4;
    }
    let mut lanes = [0.0f32; 4];
    // SAFETY: `neon` ist aktiv; `lanes` nimmt genau vier `f32` auf.
    unsafe { vst1q_f32(lanes.as_mut_ptr(), sum_v) };
    let [s0, s1, s2, s3] = lanes;
    let mut sum = (s0 + s1) + (s2 + s3);
    while i < len {
        // SAFETY: `i < len` garantiert gültige Indizes in allen vier Slices.
        unsafe {
            let y =
                f32::from(*b.get_unchecked(i)) * *alphas.get_unchecked(i) + *mins.get_unchecked(i);
            let d = *a.get_unchecked(i) - y;
            sum += d * d;
        }
        i += 1;
    }
    sum
}

// ANCHOR[contextra-simd:NEON-BATCH-U8-U8]
/// 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` (Basis-NEON), bitgleich zum Skalar.
///
/// Die Anfrage wird je 16 Bytes einmal geladen und mit allen vier Vektoren verrechnet.
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn batch_dot_u8_u8_x4_neon(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let len = vecs_u8
        .iter()
        .fold(query_u8.len(), |len, v| len.min(v.len()));
    let mut i = 0usize;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut acc = unsafe { [vdupq_n_u32(0); 4] };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` garantiert 16 lesbare Bytes in allen fünf Slices;
        // unausgerichtetes Laden ist erlaubt. `u8 · u8` passt in `u16`.
        unsafe {
            let q = vld1q_u8(query_u8.as_ptr().add(i));
            for (sum, v) in acc.iter_mut().zip(vecs_u8) {
                let v = vld1q_u8(v.as_ptr().add(i));
                let lo = vmull_u8(vget_low_u8(q), vget_low_u8(v));
                *sum = vpadalq_u16(vpadalq_u16(*sum, lo), vmull_high_u8(q, v));
            }
        }
        i += 16;
    }
    // SAFETY: `neon` ist per Attribut aktiv.
    let head = unsafe { hsum_u32_x4(acc) };
    add_tail_u8_u8_x4(head, query_u8, vecs_u8, i, out_u32);
}

/// Wie [`batch_dot_u8_u8_x4_neon`] mit `dotprod`.
///
/// # Safety
/// CPU muss `neon` und `dotprod` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon,dotprod")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn batch_dot_u8_u8_x4_neon_dotprod(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) {
    let len = vecs_u8
        .iter()
        .fold(query_u8.len(), |len, v| len.min(v.len()));
    let mut i = 0usize;
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut acc = unsafe { [vdupq_n_u32(0); 4] };
    while i + 16 <= len {
        // SAFETY: `i + 16 <= len` garantiert 16 lesbare Bytes in allen fünf Slices;
        // unausgerichtetes Laden ist erlaubt. `dotprod` ist per Attribut aktiv.
        unsafe {
            let q = vld1q_u8(query_u8.as_ptr().add(i));
            for (sum, v) in acc.iter_mut().zip(vecs_u8) {
                *sum = udot_u32(*sum, q, vld1q_u8(v.as_ptr().add(i)));
            }
        }
        i += 16;
    }
    // SAFETY: `neon` ist per Attribut aktiv.
    let head = unsafe { hsum_u32_x4(acc) };
    add_tail_u8_u8_x4(head, query_u8, vecs_u8, i, out_u32);
}

/// Horizontale Summen von vier `u32`-Akkumulatoren.
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
#[inline]
// SAFETY: Preconditions (target feature availability) verified by caller.
unsafe fn hsum_u32_x4(acc: [uint32x4_t; 4]) -> [u32; 4] {
    let [a0, a1, a2, a3] = acc;
    // SAFETY: `neon` ist per Attribut aktiv; alle Register sind gültig.
    unsafe {
        [
            vaddvq_u32(a0),
            vaddvq_u32(a1),
            vaddvq_u32(a2),
            vaddvq_u32(a3),
        ]
    }
}

// ANCHOR[contextra-simd:NEON-COSINE-PARTS-SCALED]
// Dequantisiert wird in `f32` wie im Skalar (`c * inv_scale + min`), summiert wird FMA-frei
// in `f64` (kein `vfmaq`), damit die Summen nicht von der Lane-Reihenfolge abhängen.

/// Vier dequantisierte Werte `c_i * inv_i + min_i` ab `off`.
///
/// # Safety
/// `off + 4` darf keine der drei Slices überschreiten.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
#[inline]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
unsafe fn dequant4(code: &[u8], inv_scales: &[f32], mins: &[f32], off: usize) -> float32x4_t {
    // SAFETY: Aufrufer garantiert `off + 4 <= len` aller Slices.
    unsafe {
        let lanes = [
            f32::from(*code.get_unchecked(off)),
            f32::from(*code.get_unchecked(off + 1)),
            f32::from(*code.get_unchecked(off + 2)),
            f32::from(*code.get_unchecked(off + 3)),
        ];
        vaddq_f32(
            vmulq_f32(
                vld1q_f32(lanes.as_ptr()),
                vld1q_f32(inv_scales.as_ptr().add(off)),
            ),
            vld1q_f32(mins.as_ptr().add(off)),
        )
    }
}

/// Summiert `dot`, `‖a‖²`, `‖b‖²` über je vier `f32`-Lanes in `f64`, danach den Rest.
///
/// # Safety
/// CPU muss `neon` unterstützen; `load(i)` muss für `i + 4 <= len` gültig sein.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability, buffer bounds) verified by caller.
unsafe fn cosine_parts_f64_neon(
    len: usize,
    load: impl Fn(usize) -> (float32x4_t, float32x4_t),
    scalar: impl Fn(usize) -> (f32, f32),
) -> CosineSimilarityPartsF32U8 {
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut acc = unsafe { [vdupq_n_f64(0.0); 6] };
    let mut i = 0usize;
    while i + 4 <= len {
        let (a, b) = load(i);
        // SAFETY: `neon` ist aktiv; reine Registeroperationen.
        unsafe {
            let (al, ah) = (vcvt_f64_f32(vget_low_f32(a)), vcvt_high_f64_f32(a));
            let (bl, bh) = (vcvt_f64_f32(vget_low_f32(b)), vcvt_high_f64_f32(b));
            let products = [
                vmulq_f64(al, bl),
                vmulq_f64(ah, bh),
                vmulq_f64(al, al),
                vmulq_f64(ah, ah),
                vmulq_f64(bl, bl),
                vmulq_f64(bh, bh),
            ];
            for (sum, p) in acc.iter_mut().zip(products) {
                *sum = vaddq_f64(*sum, p);
            }
        }
        i += 4;
    }
    let [d0, d1, a0, a1, b0, b1] = acc;
    // Wie `vaddvq_f64`, nur ohne LLVM-Intrinsic: So kann Miri den Kern ausführen.
    let hsum = |v: float64x2_t| {
        // SAFETY: `neon` ist per Funktionsattribut aktiv; `v` hat die Bahnen 0 und 1.
        unsafe { vgetq_lane_f64::<0>(v) + vgetq_lane_f64::<1>(v) }
    };
    // SAFETY: `neon` ist aktiv; alle Register sind gültig.
    let (mut dot, mut na, mut nb) = unsafe {
        (
            hsum(vaddq_f64(d0, d1)),
            hsum(vaddq_f64(a0, a1)),
            hsum(vaddq_f64(b0, b1)),
        )
    };
    while i < len {
        let (x, y) = scalar(i);
        let (x, y) = (f64::from(x), f64::from(y));
        dot += x * y;
        na += x * x;
        nb += y * y;
        i += 1;
    }
    #[allow(clippy::cast_possible_truncation)]
    CosineSimilarityPartsF32U8 {
        dot: dot as f32,
        norm_a_sq: na as f32,
        norm_b_sq: nb as f32,
    }
}

/// Kosinus-Komponenten `f32` gegen dequantisierte `u8`-Codes (NEON).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn cosine_parts_f32_u8_scaled_neon(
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
    // SAFETY: Aufrufer garantiert `neon`; beide Closures greifen nur unterhalb von `len` zu.
    unsafe {
        cosine_parts_f64_neon(
            len,
            |i| {
                (
                    vld1q_f32(query.as_ptr().add(i)),
                    dequant4(code, inv_scales, mins, i),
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

/// Kosinus-Komponenten zwischen zwei dequantisierten `u8`-Codes (NEON).
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Preconditions (target feature availability) verified by caller.
pub(crate) unsafe fn cosine_parts_u8_u8_scaled_neon(
    a: &[u8],
    b: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    let len = a.len().min(b.len()).min(inv_scales.len()).min(mins.len());
    // SAFETY: Aufrufer garantiert `neon`; beide Closures greifen nur unterhalb von `len` zu.
    unsafe {
        cosine_parts_f64_neon(
            len,
            |i| {
                (
                    dequant4(a, inv_scales, mins, i),
                    dequant4(b, inv_scales, mins, i),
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
