// FILE-CONTEXT
// ZWECK: Fused Eingangsgrenzen-Validierung (NaN/±Inf-Bitmaske 0x7F80_0000) + L2-Normquadrat in einem Durchlauf (B-252).
// INVARIANTEN: Keine Distanzkernel-Logik; bewusst von `src/kernels/` und `src/dispatch.rs` getrennt,
// damit `tests/no_finite_check_in_kernels.rs` weiter strikt die Distanzkerne schützt.
// Die Norm geht in gespeicherte Vektoren ein: gleiche Bits auf jedem Befehlssatz (DR2-04).

//! # Modul `validate`
//!
//! **Ring-Zugehörigkeit:** Ring 0 (Unsafe-Insel).
//!
//! **Zweck:**
//! Prüft an der Einfügegrenze branchlos per IEEE-754-Exponentenmaske `0x7F80_0000`,
//! dass kein Element `NaN` oder `±Inf` ist, und berechnet im **selben** Speicherdurchlauf
//! das quadrierte L2-Normquadrat `‖v‖₂²`.
//!
//! **Feste Summationsreihenfolge (DR2-04):**
//! `contextra-vector` teilt Kosinus-Vektoren vor dem Quantisieren durch diese Norm. Weicht sie je
//! Befehlssatz ab, entstehen aus demselben Text andere SQ8-Parameter und Codes. Alle Pfade
//! rechnen deshalb dieselben gerundeten `f32`-Operationen in derselben Reihenfolge:
//! 1. Acht Bahnen: für jeden vollen Achterblock `sᵢ ← sᵢ + (xᵢ · xᵢ)`, Produkt und Summe einzeln
//!    gerundet (kein FMA).
//! 2. Endbaum: `tᵢ = sᵢ + sᵢ₊₄`, dann `(t₀ + t₂) + (t₁ + t₃)`.
//! 3. Reste (`len % 8`) der Reihe nach auf diese Summe.
//!
//! Befehlssatzspezifisch ist nur Schritt 1; 2 und 3 stehen einmal in [`NormState::finish`]. Die
//! Reihenfolge ist die des bisherigen AVX2-Pfads: Auf x86-64 mit AVX2 ändern sich keine Bits.
//! Eine andere Bahnzahl oder ein anderer Endbaum ändert gespeicherte Bytes und braucht eine neue
//! Version des Index-Formats.
//!
//! **Abgrenzung zu `src/kernels/` und `src/dispatch.rs`:**
//! Distanzkerne setzen endliche Eingaben voraus und enthalten bewusst keine Endlichkeitsprüfung
//! (`tests/no_finite_check_in_kernels.rs`). Dieses Modul gehört ausschließlich an die
//! Eingangsgrenze (z. B. `contextra-vector::distance::validate_and_norm_sq`).

use crate::dispatch::{detect_best_target, SimdTarget};

const EXP_MASK: u32 = 0x7F80_0000;

/// Bahnen der Normsumme, auf jedem Befehlssatz gleich.
const NORM_LANES: usize = 8;

type NormBlock = [f32; NORM_LANES];

#[inline]
fn is_non_finite(x: f32) -> bool {
    (x.to_bits() & EXP_MASK) == EXP_MASK
}

/// Zwischenstand der Normsumme nach einer Folge voller Achterblöcke.
#[derive(Clone, Copy)]
struct NormState {
    lanes: NormBlock,
    non_finite: bool,
}

impl NormState {
    const ZERO: Self = Self {
        lanes: [0.0; NORM_LANES],
        non_finite: false,
    };

    /// Schritt 1, skalar.
    #[inline]
    fn add_blocks(mut self, blocks: &[NormBlock]) -> Self {
        for block in blocks {
            for (lane, &x) in self.lanes.iter_mut().zip(block) {
                self.non_finite |= is_non_finite(x);
                *lane += x * x;
            }
        }
        self
    }

    /// Schritte 2 und 3: Endbaum und Reste, für alle Befehlssätze derselbe Code.
    #[inline]
    fn finish(mut self, rest: &[f32]) -> Option<f32> {
        let [s0, s1, s2, s3, s4, s5, s6, s7] = self.lanes;
        let (t0, t1, t2, t3) = (s0 + s4, s1 + s5, s2 + s6, s3 + s7);
        let mut sum = (t0 + t2) + (t1 + t3);
        for &x in rest {
            self.non_finite |= is_non_finite(x);
            sum += x * x;
        }
        (!self.non_finite).then_some(sum)
    }
}

/// Skalare Referenz: branchlose Exponentenmaske + L2-Normquadrat in einem Durchlauf.
///
/// Gibt `None` zurück, falls mindestens ein Element `NaN` oder `±Inf` ist.
#[inline]
pub fn validate_and_norm_sq_scalar(v: &[f32]) -> Option<f32> {
    let (blocks, rest) = v.as_chunks();
    NormState::ZERO.add_blocks(blocks).finish(rest)
}

/// Schritt 1 mit AVX2: ein Register trägt die acht Bahnen.
///
/// # Safety
/// CPU muss `avx2` unterstützen.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
// SAFETY: Aufrufer stellt `avx2` per Laufzeit-Erkennung sicher.
unsafe fn norm_blocks_avx2(blocks: &[NormBlock]) -> NormState {
    use core::arch::x86_64::*;
    let mut state = NormState::ZERO;
    // SAFETY: `avx2` ist per Attribut aktiv. Jeder Block hat genau acht `f32`, ebenso
    // `state.lanes`; `loadu`/`storeu` verlangen keine Ausrichtung.
    unsafe {
        let exp_mask = _mm256_set1_epi32(EXP_MASK.cast_signed());
        let mut bad = _mm256_setzero_si256();
        let mut sum = _mm256_setzero_ps();
        for block in blocks {
            let x = _mm256_loadu_ps(block.as_ptr());
            let exp = _mm256_and_si256(_mm256_castps_si256(x), exp_mask);
            bad = _mm256_or_si256(bad, _mm256_cmpeq_epi32(exp, exp_mask));
            sum = _mm256_add_ps(sum, _mm256_mul_ps(x, x));
        }
        _mm256_storeu_ps(state.lanes.as_mut_ptr(), sum);
        state.non_finite = _mm256_movemask_epi8(bad) != 0;
    }
    state
}

/// Schritt 1 mit AVX-512F: Prüfung und Quadrate auf 16 Elementen, die Summe bleibt bei acht
/// Bahnen (untere vor oberer Registerhälfte). Sechzehn Bahnen ergäben andere Bits.
///
/// # Safety
/// CPU muss `avx512f` unterstützen.
#[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]
#[target_feature(enable = "avx512f")]
// SAFETY: Aufrufer stellt `avx512f` per Laufzeit-Erkennung sicher.
unsafe fn norm_blocks_avx512(blocks: &[NormBlock]) -> NormState {
    use core::arch::x86_64::*;
    let (pairs, single) = blocks.as_chunks::<2>();
    let mut state = NormState::ZERO;
    // SAFETY: `avx512f` ist per Attribut aktiv und schließt `avx2` ein. Ein Paar sind 16
    // zusammenhängende `f32`, `state.lanes` hat acht; `loadu`/`storeu` verlangen keine
    // Ausrichtung. `_mm512_extractf64x4_pd` braucht nur `avx512f` (nicht `avx512dq`).
    unsafe {
        let exp_mask = _mm512_set1_epi32(EXP_MASK.cast_signed());
        let mut bad: __mmask16 = 0;
        let mut sum = _mm256_setzero_ps();
        for pair in pairs {
            let x = _mm512_loadu_ps(pair.as_ptr().cast::<f32>());
            let exp = _mm512_and_si512(_mm512_castps_si512(x), exp_mask);
            bad |= _mm512_cmpeq_epi32_mask(exp, exp_mask);
            let sq = _mm512_mul_ps(x, x);
            let upper = _mm256_castpd_ps(_mm512_extractf64x4_pd::<1>(_mm512_castps_pd(sq)));
            sum = _mm256_add_ps(sum, _mm512_castps512_ps256(sq));
            sum = _mm256_add_ps(sum, upper);
        }
        _mm256_storeu_ps(state.lanes.as_mut_ptr(), sum);
        state.non_finite = bad != 0;
    }
    state.add_blocks(single)
}

/// Schritt 1 mit NEON: zwei Register tragen die Bahnen 0..4 und 4..8.
///
/// # Safety
/// CPU muss `neon` unterstützen.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
// SAFETY: Aufrufer stellt `neon` per Laufzeit-Erkennung sicher.
unsafe fn norm_blocks_neon(blocks: &[NormBlock]) -> NormState {
    use core::arch::aarch64::*;
    let mut state = NormState::ZERO;
    // SAFETY: `neon` ist per Attribut aktiv. Jeder Block und `state.lanes` haben acht `f32`,
    // `add(4)` lässt also vier lesbare bzw. schreibbare Elemente übrig.
    unsafe {
        let exp_mask = vdupq_n_u32(EXP_MASK);
        let mut bad = vdupq_n_u32(0);
        let (mut sum_lo, mut sum_hi) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0));
        for block in blocks {
            let lo = vld1q_f32(block.as_ptr());
            let hi = vld1q_f32(block.as_ptr().add(4));
            for x in [lo, hi] {
                let exp = vandq_u32(vreinterpretq_u32_f32(x), exp_mask);
                bad = vorrq_u32(bad, vceqq_u32(exp, exp_mask));
            }
            sum_lo = vaddq_f32(sum_lo, vmulq_f32(lo, lo));
            sum_hi = vaddq_f32(sum_hi, vmulq_f32(hi, hi));
        }
        vst1q_f32(state.lanes.as_mut_ptr(), sum_lo);
        vst1q_f32(state.lanes.as_mut_ptr().add(4), sum_hi);
        state.non_finite = vmaxvq_u32(bad) != 0;
    }
    state
}

/// Fused Eingangsgrenzen-Prüfung (`NaN`/`±Inf` über Exponentenmaske `0x7F80_0000`)
/// und L2-Normquadrat `‖v‖₂²` in einem Durchlauf.
///
/// Das Ergebnis ist auf jedem Befehlssatz bitgleich zu [`validate_and_norm_sq_scalar`]
/// (Reihenfolge: Moduldokumentation). Der Pfad folgt [`detect_best_target`], also auch
/// `CONTEXTRA_SIMD_SCALAR`.
#[inline]
pub fn validate_and_norm_sq(v: &[f32]) -> Option<f32> {
    let (blocks, rest) = v.as_chunks();
    let state = match detect_best_target() {
        #[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]
        // SAFETY: `detect_best_target` meldet `Avx512` nur nach Erkennung von `avx512f`.
        SimdTarget::Avx512 => unsafe { norm_blocks_avx512(blocks) },
        #[cfg(target_arch = "x86_64")]
        // SAFETY: `detect_best_target` meldet `Avx2` nur nach Erkennung von `avx2`.
        SimdTarget::Avx2 => unsafe { norm_blocks_avx2(blocks) },
        #[cfg(target_arch = "aarch64")]
        // SAFETY: `detect_best_target` meldet `Neon` nur nach Erkennung von `neon`.
        SimdTarget::Neon => unsafe { norm_blocks_neon(blocks) },
        _ => NormState::ZERO.add_blocks(blocks),
    };
    state.finish(rest)
}

#[cfg(test)]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;
    use crate::test_support::report_unchecked;

    type Path = (&'static str, fn(&[f32]) -> Option<f32>);

    /// Alle hier ausführbaren Pfade; nicht ausführbare werden sichtbar gemeldet.
    fn executable_paths(test: &str) -> Vec<Path> {
        let mut paths: Vec<Path> = vec![
            ("skalar", validate_and_norm_sq_scalar),
            ("dispatch", validate_and_norm_sq),
        ];
        #[cfg(target_arch = "x86_64")]
        if is_x86_feature_detected!("avx2") {
            paths.push(("avx2", |v| {
                let (blocks, rest) = v.as_chunks();
                // SAFETY: `avx2` wurde oben erkannt.
                unsafe { norm_blocks_avx2(blocks) }.finish(rest)
            }));
        } else {
            report_unchecked(test, "avx2");
        }
        #[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]
        if is_x86_feature_detected!("avx512f") {
            paths.push(("avx512f", |v| {
                let (blocks, rest) = v.as_chunks();
                // SAFETY: `avx512f` wurde oben erkannt.
                unsafe { norm_blocks_avx512(blocks) }.finish(rest)
            }));
        } else {
            report_unchecked(test, "avx512f");
        }
        #[cfg(not(target_arch = "x86_64"))]
        report_unchecked(test, "avx2");
        #[cfg(target_arch = "aarch64")]
        paths.push(("neon", |v| {
            let (blocks, rest) = v.as_chunks();
            // SAFETY: `neon` gehört zur Grundausstattung des Ziels `aarch64`.
            unsafe { norm_blocks_neon(blocks) }.finish(rest)
        }));
        #[cfg(not(target_arch = "aarch64"))]
        report_unchecked(test, "neon");
        paths
    }

    /// Alle Längen 0..=1025; unter Miri nur die Umgebung der Blockgrenzen.
    fn lengths() -> impl Iterator<Item = usize> {
        (0..=1025).filter(|n| !cfg!(miri) || *n <= 34 || [63, 64, 65, 1025].contains(n))
    }

    /// Reproduzierbare Werte in `[-1, 1)`, exakt in `f32` und ohne `sin`/`cos` erzeugt.
    fn input(n: usize) -> Vec<f32> {
        let mut seed = 0xD204_u64 ^ n as u64;
        (0..n)
            .map(|_| {
                seed = seed
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                ((seed >> 40) as i32 - (1 << 23)) as f32 / 8_388_608.0
            })
            .collect()
    }

    /// Normsumme mit anderer Bahnzahl: Gegenprobe und Beleg, dass die Bahnzahl Bits ändert.
    fn norm_with_lanes<const N: usize>(v: &[f32]) -> f32 {
        let (blocks, rest) = v.as_chunks::<N>();
        let mut lanes = [0.0f32; N];
        for block in blocks {
            for (lane, &x) in lanes.iter_mut().zip(block) {
                *lane += x * x;
            }
        }
        rest.iter()
            .fold(lanes.iter().sum(), |sum: f32, &x| sum + x * x)
    }

    /// Alle Pfade liefern für alle Längen und Sonderwerte dieselben Bits.
    #[test]
    fn norm_is_bit_identical_on_all_paths() {
        const SPECIAL: [f32; 10] = [
            0.0,
            -0.0,
            f32::from_bits(1),
            -f32::MIN_POSITIVE,
            f32::EPSILON,
            1.0e-23,
            -3.0e18,
            1.9e19,
            f32::MAX,
            f32::MIN,
        ];
        let paths = executable_paths("norm_is_bit_identical_on_all_paths");
        for n in lengths() {
            let plain = input(n);
            let mut special = plain.clone();
            for (i, x) in special.iter_mut().enumerate() {
                // Jede Bahn und die Reste sehen jeden Sonderwert; große erst ab Länge 512, damit
                // die Summe darunter endlich bleibt.
                let pool = if n < 512 { 6 } else { SPECIAL.len() };
                if i % 3 == n % 3 {
                    *x = SPECIAL[(i / 3 + n) % pool];
                }
            }
            for v in [&plain, &special] {
                let expected = validate_and_norm_sq_scalar(v).map(f32::to_bits);
                assert!(expected.is_some(), "n={n}: endliche Eingabe abgelehnt");
                for (name, path) in &paths {
                    assert_eq!(path(v).map(f32::to_bits), expected, "{name} n={n}");
                }
            }
        }
    }

    /// `NaN` und `±Inf` werden auf jedem Pfad an jeder Position erkannt.
    #[test]
    fn non_finite_is_rejected_on_all_paths_at_every_position() {
        let paths = executable_paths("non_finite_is_rejected_on_all_paths_at_every_position");
        let bad = [
            f32::NAN,
            -f32::NAN,
            f32::from_bits(0x7F80_0001),
            f32::INFINITY,
            f32::NEG_INFINITY,
        ];
        for n in 1..=34usize {
            for pos in 0..n {
                let mut v = input(n);
                v[pos] = bad[(n + pos) % bad.len()];
                for (name, path) in &paths {
                    assert_eq!(path(&v), None, "{name} n={n} pos={pos}");
                }
            }
        }
    }

    /// Fester Digest über alle Längen: jede Plattform vergleicht mit derselben Zahl, und eine
    /// geänderte Reihenfolge fällt auch dann auf, wenn alle Pfade gemeinsam geändert werden.
    /// Der Wert stammt vom AVX2-Pfad vor DR2-04 (gespeicherte Bytes bleiben auf x86-64 gleich).
    #[test]
    #[cfg_attr(miri, ignore = "zu langsam; Miri prüft die Pfade gegeneinander")]
    fn norm_bits_match_golden_digest() {
        for (name, path) in executable_paths("norm_bits_match_golden_digest") {
            let digest = (0..=1025).fold(0xCBF2_9CE4_8422_2325u64, |digest, n| {
                let bits = path(&input(n)).map_or(0, f32::to_bits);
                (digest ^ u64::from(bits)).wrapping_mul(0x0000_0100_0000_01B3)
            });
            assert_eq!(digest, 0x5099_BF77_29B6_2D96, "{name}: {digest:#x}");
        }
    }

    /// Gegenprobe: Die Eingaben der Bitgleichheitstests unterscheiden 4, 8 und 16 Bahnen.
    #[test]
    fn a_different_lane_count_changes_the_bits() {
        let differs = |other: fn(&[f32]) -> f32| {
            lengths().any(|n| {
                let v = input(n);
                validate_and_norm_sq_scalar(&v).map(f32::to_bits) != Some(other(&v).to_bits())
            })
        };
        assert!(differs(norm_with_lanes::<1>));
        assert!(differs(norm_with_lanes::<4>));
        assert!(differs(norm_with_lanes::<16>));
    }
}
