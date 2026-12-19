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
