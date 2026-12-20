// FILE-CONTEXT
// ZWECK: Fused Eingangsgrenzen-Validierung (NaN/±Inf-Bitmaske 0x7F80_0000) + L2-Normquadrat in einem Durchlauf (B-252).
// INVARIANTEN: Keine Distanzkernel-Logik; bewusst von `src/kernels/` und `src/dispatch.rs` getrennt,
// damit `tests/no_finite_check_in_kernels.rs` weiter strikt die Distanzkerne schützt.

//! # Modul `validate`
//!
//! **Ring-Zugehörigkeit:** Ring 0 (Unsafe-Insel).
//!
//! **Zweck:**
//! Prüft an der Einfügegrenze branchlos per IEEE-754-Exponentenmaske `0x7F80_0000`,
//! dass kein Element `NaN` oder `±Inf` ist, und berechnet im **selben** Speicherdurchlauf
//! das quadrierte L2-Normquadrat `‖v‖₂²`.
//!
//! **Abgrenzung zu `src/kernels/` und `src/dispatch.rs`:**
//! Distanzkerne setzen endliche Eingaben voraus und enthalten bewusst keine Endlichkeitsprüfung
//! (`tests/no_finite_check_in_kernels.rs`). Dieses Modul gehört ausschließlich an die
//! Eingangsgrenze (z. B. `contextra-vector::distance::validate_and_norm_sq`).

const EXP_MASK: u32 = 0x7F80_0000;

/// Skalare Referenz: branchlose Exponentenmaske + L2-Normquadrat in einem Durchlauf.
///
/// Gibt `None` zurück, falls mindestens ein Element `NaN` oder `±Inf` ist.
#[inline]
pub fn validate_and_norm_sq_scalar(v: &[f32]) -> Option<f32> {
    let mut bad = 0u32;
    let mut acc = [0.0f32; 4];
    let chunks = v.chunks_exact(4);
    let rem = chunks.remainder();
    for c in chunks {
        if let &[x0, x1, x2, x3] = c {
            bad |= u32::from((x0.to_bits() & EXP_MASK) == EXP_MASK);
            bad |= u32::from((x1.to_bits() & EXP_MASK) == EXP_MASK);
            bad |= u32::from((x2.to_bits() & EXP_MASK) == EXP_MASK);
            bad |= u32::from((x3.to_bits() & EXP_MASK) == EXP_MASK);
            acc[0] += x0 * x0;
            acc[1] += x1 * x1;
            acc[2] += x2 * x2;
            acc[3] += x3 * x3;
        }
    }
    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    for &x in rem {
        bad |= u32::from((x.to_bits() & EXP_MASK) == EXP_MASK);
        sum += x * x;
    }
    if bad != 0 {
        None
    } else {
        Some(sum)
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Aufrufer stellt `avx2` per Laufzeit-Erkennung sicher.
unsafe fn validate_and_norm_sq_avx2(v: &[f32]) -> Option<f32> {
    use core::arch::x86_64::*;
    let len = v.len();
    let mut i = 0usize;
    let mut bad = 0u32;

    // SAFETY: `avx2` ist per Attribut aktiv; reine Registerinitialisierung.
    let exp_mask = unsafe { _mm256_set1_epi32(EXP_MASK as i32) };
    // SAFETY: `avx2` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut bad_v = unsafe { _mm256_setzero_si256() };
    // SAFETY: `avx2` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut sum_v = unsafe { _mm256_setzero_ps() };

    while i + 8 <= len {
        // SAFETY: `i + 8 <= len` garantiert 8 lesbare `f32`; unaligned Load ist erlaubt.
        let vx = unsafe { _mm256_loadu_ps(v.as_ptr().add(i)) };
        // SAFETY: `avx2` ist aktiv; alle Operanden sind gültige Register.
        unsafe {
            let vi = _mm256_castps_si256(vx);
            let masked = _mm256_and_si256(vi, exp_mask);
            let is_nf = _mm256_cmpeq_epi32(masked, exp_mask);
            bad_v = _mm256_or_si256(bad_v, is_nf);
            sum_v = _mm256_add_ps(sum_v, _mm256_mul_ps(vx, vx));
        }
        i += 8;
    }

    // SAFETY: `avx2` ist aktiv; `bad_v` und `sum_v` sind gültige Register.
    let (bad_mask, mut sum) = unsafe {
        let m = _mm256_movemask_epi8(bad_v);
        let lo = _mm256_castps256_ps128(sum_v);
        let hi = _mm256_extractf128_ps(sum_v, 1);
        let s128 = _mm_add_ps(lo, hi);
        let s64 = _mm_add_ps(s128, _mm_movehl_ps(s128, s128));
        let s32 = _mm_add_ss(s64, _mm_shuffle_ps(s64, s64, 1));
        (m, _mm_cvtss_f32(s32))
    };
    bad |= u32::from(bad_mask != 0);

    while i < len {
        if let Some(&x) = v.get(i) {
            bad |= u32::from((x.to_bits() & EXP_MASK) == EXP_MASK);
            sum += x * x;
        }
        i += 1;
    }

    if bad != 0 {
        None
    } else {
        Some(sum)
    }
}

#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Aufrufer stellt `neon` per Laufzeit-Erkennung sicher.
unsafe fn validate_and_norm_sq_neon(v: &[f32]) -> Option<f32> {
    use core::arch::aarch64::*;
    let len = v.len();
    let mut i = 0usize;
    let mut bad = 0u32;

    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let exp_mask = unsafe { vdupq_n_u32(EXP_MASK) };
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut bad_v = unsafe { vdupq_n_u32(0) };
    // SAFETY: `neon` ist per Attribut aktiv; reine Registerinitialisierung.
    let mut sum_v = unsafe { vdupq_n_f32(0.0) };

    while i + 4 <= len {
        // SAFETY: `i + 4 <= len` garantiert 4 lesbare `f32`; unaligned Load ist erlaubt.
        let vx = unsafe { vld1q_f32(v.as_ptr().add(i)) };
        // SAFETY: `neon` ist aktiv; alle Operanden sind gültige Register.
        unsafe {
            let vi = vreinterpretq_u32_f32(vx);
            let masked = vandq_u32(vi, exp_mask);
            let is_nf = vceqq_u32(masked, exp_mask);
            bad_v = vorrq_u32(bad_v, is_nf);
            sum_v = vaddq_f32(sum_v, vmulq_f32(vx, vx));
        }
        i += 4;
    }

    // SAFETY: `neon` ist aktiv; `bad_v` und `sum_v` sind gültige Register.
    let (bad_any, mut sum) = unsafe { (vmaxvq_u32(bad_v), vaddvq_f32(sum_v)) };
    bad |= u32::from(bad_any != 0);

    while i < len {
        if let Some(&x) = v.get(i) {
            bad |= u32::from((x.to_bits() & EXP_MASK) == EXP_MASK);
            sum += x * x;
        }
        i += 1;
    }

    if bad != 0 {
        None
    } else {
        Some(sum)
    }
}

/// Fused Eingangsgrenzen-Prüfung (`NaN`/`±Inf` über Exponentenmaske `0x7F80_0000`)
/// und L2-Normquadrat `‖v‖₂²` in einem Durchlauf.
///
/// Nutzt per Laufzeit-Erkennung AVX2 (`x86_64`), NEON (`aarch64`) oder die skalare Referenz.
#[inline]
pub fn validate_and_norm_sq(v: &[f32]) -> Option<f32> {
    #[cfg(target_arch = "x86_64")]
    {
        if std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: `avx2` wurde oben per Laufzeit-Erkennung bestätigt.
            return unsafe { validate_and_norm_sq_avx2(v) };
        }
    }
    #[cfg(target_arch = "aarch64")]
    {
        if std::arch::is_aarch64_feature_detected!("neon") {
            // SAFETY: `neon` wurde oben per Laufzeit-Erkennung bestätigt.
            return unsafe { validate_and_norm_sq_neon(v) };
        }
    }
    validate_and_norm_sq_scalar(v)
}
