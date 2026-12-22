// FILE-CONTEXT
// ZWECK: Runtime Hardware Feature Detection & Dispatcher.
// INVARIANTEN: Zero-Panic, sicherer Fallback auf Skalar, wenn CPU-Features fehlen.

//! # Modul `dispatch`
//!
//! **Ring-Zugehörigkeit:** Ring 0 (Unsafe-Insel).
//!
//! **Zweck:**
//! Laufzeit-Erkennung von Hardware-Eigenschaften (CPU Feature Detection) und dynamische Weiterleitung (Dispatch)
//! an den optimalen Kernel.
//!
//! **Funktionsweise:**
//! 1. Beim ersten Aufruf initialisiert `kernel_table()` eine globale `OnceLock<KernelTable>`
//!    mit Funktionszeigern auf die höchstwertigen unterstützten CPU-Kernel (branch-freier Dispatch
//!    ohne wiederholte `is_x86_feature_detected!`-Abfragen im Hot-Path).
//! 2. `Dispatcher` nutzt dieselbe `KernelTable::for_target`-Logik als einzige Quelle der Wahrheit,
//!    sodass freie Funktionen und `Dispatcher::auto()` garantiert identische Kernel wählen.
//! 3. Hierarchie:
//!    - x86_64: AVX-512 (`avx512f`, für `u8` zusätzlich `avx512bw` + optional `avx512vnni`, sonst Fallback auf `avx2`) -> AVX2+FMA -> Skalarer Fallback.
//!    - AArch64: NEON -> Skalarer Fallback.
//! 4. Sämtliche Vorbedingungen (z. B. identische Vektorlängen, Puffergrößen bei Bytes) werden
//!    vor dem Betreten von `unsafe`-Blöcken strikt validiert.
//! 5. Für Testläufe und Benchmarks existiert ein Thread-lokaler Überschreibungsmechanismus
//!    (`SimdPathOverride`), um gezielt einzelne Pfade zu isolieren.

use crate::error::Result;
use crate::error::SimdError;
use crate::kernels::*;

// ANCHOR[contextra-simd:DISP-TARGET-ENUM]
/// Explicit hardware target configuration for the SIMD dispatcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SimdTarget {
    /// Automatically detects CPU features at runtime (default).
    #[default]
    Auto,
    /// Forces scalar fallback execution without unsafe SIMD intrinsics.
    Scalar,
    /// Forces AVX2 + FMA SIMD execution path on x86_64.
    Avx2,
    /// Forces AVX-512 SIMD execution path on x86_64.
    Avx512,
    /// Forces ARM NEON SIMD execution path on aarch64.
    Neon,
}

// ANCHOR[contextra-simd:DISP-OVERRIDE-ENUM]
/// SIMD path override options for testing purposes.
#[cfg(test)]
pub type SimdPathOverride = SimdTarget;

#[cfg(test)]
std::thread_local! {
    static OVERRIDE_PATH: std::cell::Cell<Option<SimdPathOverride>> = const { std::cell::Cell::new(None) };
}

// ANCHOR[contextra-simd:DISP-SET-OVERRIDE]
/// Sets thread-local SIMD dispatch path override for testing.
#[cfg(test)]
pub fn set_dispatch_override(path: Option<SimdPathOverride>) {
    OVERRIDE_PATH.with(|p| p.set(path));
}

// ANCHOR[contextra-simd:DISP-GET-OVERRIDE]
/// Retrieves the current thread-local SIMD dispatch path override.
#[cfg(test)]
pub fn get_dispatch_override() -> Option<SimdPathOverride> {
    OVERRIDE_PATH.with(|p| p.get())
}

// ANCHOR[contextra-simd:DISP-STRUCT]
/// Injectable and thread-safe SIMD dispatcher (Design by Contract).
///
/// Encapsulates SIMD hardware target selection and execution without relying
/// on mutable global state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Dispatcher {
    target: SimdTarget,
}

#[cfg(feature = "std")]
static DETECTED_TARGET: std::sync::OnceLock<SimdTarget> = std::sync::OnceLock::new();

/// Backend-Auswahlmetadaten für Miri-sichere Paritätsprüfungen zwischen `kernel_table()` und `Dispatcher`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct KernelSelection {
    pub f32_backend: &'static str,
    pub f32_bytes_backend: &'static str,
    pub u8_dot_backend: &'static str,
    pub u8_euc_backend: &'static str,
    pub u8_cos_backend: &'static str,
}

// SAFETY (alle Funktionszeigertypen): `unsafe`, weil der Kernel ein CPU-Feature voraussetzt.
// `KernelTable` wird nur nach Laufzeit-Erkennung dieses Features befüllt.

// SAFETY: siehe oben; der Kernel liest höchstens `min`-Länge aller vier Slices.
type EuclideanSqF32U8Fn = unsafe fn(&[f32], &[u8], &[f32], &[f32]) -> f32;
// SAFETY: wie `EuclideanSqF32U8Fn`.
type CosinePartsF32U8ScaledFn =
    unsafe fn(&[f32], &[u8], &[f32], &[f32]) -> CosineSimilarityPartsF32U8;
// SAFETY: wie `EuclideanSqF32U8Fn`.
type CosinePartsU8U8ScaledFn =
    unsafe fn(&[u8], &[u8], &[f32], &[f32]) -> CosineSimilarityPartsF32U8;

/// Einmalig initialisierte Funktionszeiger-Tabelle für branch-freien SIMD-Dispatch (WP-14).
#[derive(Clone, Copy)]
pub struct KernelTable {
    pub(crate) selection: KernelSelection,
    // SAFETY: CPU-Feature erkannt; beide Slices gleich lang (vom Aufrufer geprüft).
    pub cosine_f32: unsafe fn(&[f32], &[f32]) -> f32,
    // SAFETY: CPU-Feature erkannt; beide Slices gleich lang.
    pub euclidean_f32: unsafe fn(&[f32], &[f32]) -> f32,
    // SAFETY: CPU-Feature erkannt; beide Slices gleich lang.
    pub dot_f32: unsafe fn(&[f32], &[f32]) -> f32,
    // SAFETY: CPU-Feature erkannt; `b_bytes` hat mindestens `4 * a.len()` Bytes.
    pub cosine_f32_bytes: unsafe fn(&[f32], &[u8]) -> f32,
    // SAFETY: CPU-Feature erkannt; `b_bytes` hat mindestens `4 * a.len()` Bytes.
    pub euclidean_f32_bytes: unsafe fn(&[f32], &[u8]) -> f32,
    // SAFETY: CPU-Feature erkannt; `b_bytes` hat mindestens `4 * a.len()` Bytes.
    pub dot_f32_bytes: unsafe fn(&[f32], &[u8]) -> f32,
    // SAFETY: CPU-Feature erkannt; beide Slices gleich lang.
    pub dot_u8: unsafe fn(&[u8], &[u8]) -> u32,
    // SAFETY: CPU-Feature erkannt; beide Slices gleich lang.
    pub euclidean_sq_u8: unsafe fn(&[u8], &[u8]) -> u32,
    // SAFETY: CPU-Feature erkannt; beide Slices gleich lang.
    pub cosine_parts_u8: unsafe fn(&[u8], &[u8]) -> CosineSimilarityPartsU8,
    // SAFETY: CPU-Feature erkannt; alle fünf Slices gleich lang.
    pub batch_dot_u8_i8_x4: unsafe fn(&[i8], [&[u8]; 4], &mut [i32; 4]),
    // SAFETY: CPU-Feature erkannt; alle fünf Slices gleich lang.
    pub batch_dot_u8_u8_x4: unsafe fn(&[u8], [&[u8]; 4], &mut [u32; 4]),
    pub euclidean_sq_f32_u8: EuclideanSqF32U8Fn,
    pub cosine_parts_f32_u8_scaled: CosinePartsF32U8ScaledFn,
    pub cosine_parts_u8_u8_scaled: CosinePartsU8U8ScaledFn,
}

impl KernelTable {
    const fn scalar() -> Self {
        Self {
            selection: KernelSelection {
                f32_backend: "scalar",
                f32_bytes_backend: "scalar",
                u8_dot_backend: "scalar",
                u8_euc_backend: "scalar",
                u8_cos_backend: "scalar",
            },
            cosine_f32: scalar::cosine_distance_scalar,
            euclidean_f32: scalar::euclidean_distance_scalar,
            dot_f32: scalar::dot_product_scalar,
            cosine_f32_bytes: scalar::cosine_distance_f32_bytes_scalar,
            euclidean_f32_bytes: scalar::euclidean_distance_f32_bytes_scalar,
            dot_f32_bytes: scalar::dot_product_f32_bytes_scalar,
            dot_u8: scalar::dot_product_u8_scalar,
            euclidean_sq_u8: scalar::euclidean_distance_sq_u8_scalar,
            cosine_parts_u8: scalar::cosine_similarity_parts_u8_scalar,
            batch_dot_u8_i8_x4: scalar::batch_dot_u8_i8_x4_scalar,
            batch_dot_u8_u8_x4: scalar::batch_dot_u8_u8_x4_scalar,
            euclidean_sq_f32_u8: scalar::euclidean_distance_sq_f32_u8,
            cosine_parts_f32_u8_scaled: scalar::cosine_parts_f32_u8_scaled_scalar,
            cosine_parts_u8_u8_scaled: scalar::cosine_parts_u8_u8_scaled_scalar,
        }
    }

    /// Kernel für AVX2+FMA; nur nach Erkennung beider Features aufrufen oder ausführen.
    #[cfg(target_arch = "x86_64")]
    fn avx2_table() -> Self {
        let mut table = Self::scalar();
        table.selection = KernelSelection {
            f32_backend: "avx2",
            f32_bytes_backend: "avx2",
            u8_dot_backend: "avx2",
            u8_euc_backend: "avx2",
            u8_cos_backend: "avx2",
        };
        table.cosine_f32 = avx2::cosine_distance_avx2;
        table.euclidean_f32 = avx2::euclidean_distance_avx2;
        table.dot_f32 = avx2::dot_product_avx2;
        table.cosine_f32_bytes = avx2::cosine_distance_f32_bytes_avx2;
        table.euclidean_f32_bytes = avx2::euclidean_distance_f32_bytes_avx2;
        table.dot_f32_bytes = avx2::dot_product_f32_bytes_avx2;
        table.dot_u8 = avx2::dot_product_u8_avx2;
        table.euclidean_sq_u8 = avx2::euclidean_distance_sq_u8_avx2;
        table.cosine_parts_u8 = avx2::cosine_similarity_parts_u8_avx2;
        table.batch_dot_u8_i8_x4 = avx2::batch_dot_u8_i8_x4_avx2;
        table.batch_dot_u8_u8_x4 = avx2::batch_dot_u8_u8_x4_avx2;
        table.euclidean_sq_f32_u8 = avx2::euclidean_distance_sq_f32_u8_avx2;
        table.cosine_parts_f32_u8_scaled = avx2::cosine_parts_f32_u8_scaled_avx2;
        table.cosine_parts_u8_u8_scaled = avx2::cosine_parts_u8_u8_scaled_avx2;
        table
    }

    /// Kernel für AVX-512F. Ohne `bw` bleiben die Ganzzahl-Kerne auf AVX2, falls `avx2_fma`
    /// erkannt ist, sonst auf Skalar. Reine Zuordnung: Die Erkennung liegt beim Aufrufer.
    #[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]
    fn avx512_table(avx2_fma: bool, bw: bool, vnni: bool) -> Self {
        let mut table = if avx2_fma {
            Self::avx2_table()
        } else {
            Self::scalar()
        };
        table.selection.f32_backend = "avx512";
        table.selection.f32_bytes_backend = "avx512";
        table.cosine_f32 = avx512::cosine_distance_avx512;
        table.euclidean_f32 = avx512::euclidean_distance_avx512;
        table.dot_f32 = avx512::dot_product_avx512;
        table.cosine_f32_bytes = avx512::cosine_distance_f32_bytes_avx512;
        table.euclidean_f32_bytes = avx512::euclidean_distance_f32_bytes_avx512;
        table.dot_f32_bytes = avx512::dot_product_f32_bytes_avx512;
        table.euclidean_sq_f32_u8 = avx512::euclidean_distance_sq_f32_u8_avx512;
        table.cosine_parts_f32_u8_scaled = avx512::cosine_parts_f32_u8_scaled_avx512;
        table.cosine_parts_u8_u8_scaled = avx512::cosine_parts_u8_u8_scaled_avx512;
        if bw {
            table.selection.u8_euc_backend = "avx512bw";
            table.euclidean_sq_u8 = avx512::euclidean_distance_sq_u8_avx512;
            if vnni {
                table.selection.u8_dot_backend = "avx512vnni";
                table.selection.u8_cos_backend = "avx512vnni";
                table.dot_u8 = avx512::dot_product_u8_avx512vnni;
                table.cosine_parts_u8 = avx512::cosine_similarity_parts_u8_avx512vnni;
                table.batch_dot_u8_i8_x4 = avx512::batch_dot_u8_i8_x4_avx512vnni;
                table.batch_dot_u8_u8_x4 = avx512::batch_dot_u8_u8_x4_avx512vnni;
            } else {
                table.selection.u8_dot_backend = "avx512bw";
                table.selection.u8_cos_backend = "avx512bw";
                table.dot_u8 = avx512::dot_product_u8_avx512bw;
                table.cosine_parts_u8 = avx512::cosine_similarity_parts_u8_avx512bw;
                table.batch_dot_u8_i8_x4 = avx512::batch_dot_u8_i8_x4_avx512bw;
                table.batch_dot_u8_u8_x4 = avx512::batch_dot_u8_u8_x4_avx512bw;
            }
        }
        table
    }

    /// Kernel für NEON; `dotprod` wählt die `udot`-Fassungen. Reine Zuordnung: Die Erkennung
    /// liegt beim Aufrufer.
    #[cfg(target_arch = "aarch64")]
    fn neon_table(dotprod: bool) -> Self {
        let mut table = Self::scalar();
        table.selection.f32_backend = "neon";
        table.cosine_f32 = neon::cosine_distance_neon;
        table.euclidean_f32 = neon::euclidean_distance_neon;
        table.dot_f32 = neon::dot_product_neon;
        table.selection.f32_bytes_backend = "neon";
        table.cosine_f32_bytes = neon::cosine_distance_f32_bytes_neon;
        table.euclidean_f32_bytes = neon::euclidean_distance_f32_bytes_neon;
        table.dot_f32_bytes = neon::dot_product_f32_bytes_neon;
        table.batch_dot_u8_i8_x4 = neon::batch_dot_u8_i8_x4_neon;
        table.euclidean_sq_f32_u8 = neon::euclidean_distance_sq_f32_u8_neon;
        table.cosine_parts_f32_u8_scaled = neon::cosine_parts_f32_u8_scaled_neon;
        table.cosine_parts_u8_u8_scaled = neon::cosine_parts_u8_u8_scaled_neon;
        if dotprod {
            table.selection.u8_dot_backend = "neon-dotprod";
            table.selection.u8_euc_backend = "neon-dotprod";
            table.selection.u8_cos_backend = "neon-dotprod";
            table.dot_u8 = neon::dot_product_u8_neon_dotprod;
            table.batch_dot_u8_u8_x4 = neon::batch_dot_u8_u8_x4_neon_dotprod;
            table.euclidean_sq_u8 = neon::euclidean_distance_sq_u8_neon_dotprod;
            table.cosine_parts_u8 = neon::cosine_similarity_parts_u8_neon_dotprod;
        } else {
            table.selection.u8_dot_backend = "neon";
            table.selection.u8_euc_backend = "neon";
            table.selection.u8_cos_backend = "neon";
            table.dot_u8 = neon::dot_product_u8_neon;
            table.batch_dot_u8_u8_x4 = neon::batch_dot_u8_u8_x4_neon;
            table.euclidean_sq_u8 = neon::euclidean_distance_sq_u8_neon;
            table.cosine_parts_u8 = neon::cosine_similarity_parts_u8_neon;
        }
        table
    }

    pub(crate) fn for_target(target: SimdTarget) -> Result<Self> {
        let resolved = match target {
            SimdTarget::Auto => detect_best_target(),
            other => other,
        };

        match resolved {
            SimdTarget::Scalar => Ok(Self::scalar()),
            #[cfg(target_arch = "x86_64")]
            SimdTarget::Avx2
                if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") =>
            {
                Ok(Self::avx2_table())
            }
            #[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]
            SimdTarget::Avx512 if is_x86_feature_detected!("avx512f") => Ok(Self::avx512_table(
                is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma"),
                is_x86_feature_detected!("avx512bw"),
                is_x86_feature_detected!("avx512vnni"),
            )),
            #[cfg(target_arch = "aarch64")]
            SimdTarget::Neon if std::arch::is_aarch64_feature_detected!("neon") => Ok(
                Self::neon_table(std::arch::is_aarch64_feature_detected!("dotprod")),
            ),
            _ => Err(SimdError::InvalidInput(
                "Requested SIMD target is not supported on this host CPU",
            )),
        }
    }
}

#[cfg(feature = "std")]
static KERNELS: std::sync::OnceLock<KernelTable> = std::sync::OnceLock::new();

#[cfg(feature = "std")]
#[inline]
fn kernel_table() -> &'static KernelTable {
    KERNELS.get_or_init(|| {
        KernelTable::for_target(detect_best_target()).unwrap_or_else(|_| KernelTable::scalar())
    })
}

/// Detects the best supported SIMD target on the host CPU, with support for caching and env override.
#[allow(clippy::disallowed_methods)]
pub fn detect_best_target() -> SimdTarget {
    #[cfg(feature = "std")]
    {
        *DETECTED_TARGET.get_or_init(|| {
            if std::env::var("CONTEXTRA_SIMD_SCALAR")
                .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
                .unwrap_or(false)
            {
                return SimdTarget::Scalar;
            }

            #[cfg(target_arch = "x86_64")]
            {
                #[cfg(feature = "simd-avx512")]
                if is_x86_feature_detected!("avx512f") {
                    return SimdTarget::Avx512;
                }
                if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                    return SimdTarget::Avx2;
                }
            }

            #[cfg(target_arch = "aarch64")]
            {
                if std::arch::is_aarch64_feature_detected!("neon") {
                    return SimdTarget::Neon;
                }
            }

            SimdTarget::Scalar
        })
    }

    #[cfg(not(feature = "std"))]
    {
        #[cfg(target_arch = "x86_64")]
        {
            #[cfg(feature = "simd-avx512")]
            if is_x86_feature_detected!("avx512f") {
                return SimdTarget::Avx512;
            }
            if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
                return SimdTarget::Avx2;
            }
        }

        #[cfg(target_arch = "aarch64")]
        {
            if std::arch::is_aarch64_feature_detected!("neon") {
                return SimdTarget::Neon;
            }
        }

        SimdTarget::Scalar
    }
}

impl Dispatcher {
    /// Creates a new `Dispatcher` with automatic CPU feature detection.
    #[inline]
    pub fn auto() -> Self {
        Self {
            target: detect_best_target(),
        }
    }

    /// Creates a new `Dispatcher` forcing scalar reference execution.
    #[inline]
    pub const fn scalar() -> Self {
        Self {
            target: SimdTarget::Scalar,
        }
    }

    /// Creates a new `Dispatcher` with a specific target configuration.
    #[inline]
    pub const fn new(target: SimdTarget) -> Self {
        Self { target }
    }

    /// Returns the configured SIMD target.
    #[inline]
    pub const fn target(&self) -> SimdTarget {
        self.target
    }

    #[inline]
    fn resolve_table(&self) -> Result<KernelTable> {
        #[cfg(feature = "std")]
        if self.target == SimdTarget::Auto || self.target == detect_best_target() {
            return Ok(*kernel_table());
        }
        KernelTable::for_target(self.target)
    }

    /// Computes cosine distance ($1.0 - \text{cosine\_similarity}$) between two `f32` vectors.
    #[inline]
    pub fn cosine_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: Slice lengths `a` and `b` are validated equal above, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.cosine_f32)(a, b) })
    }

    /// Computes Euclidean distance ($\|a - b\|_2$) between two `f32` vectors.
    #[inline]
    pub fn euclidean_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: Slice lengths `a` and `b` are validated equal above, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.euclidean_f32)(a, b) })
    }

    /// Computes dot product distance (negated dot product $-a \cdot b$) between two `f32` vectors.
    #[inline]
    pub fn dot_product_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: Slice lengths `a` and `b` are validated equal above, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.dot_f32)(a, b) })
    }

    /// Computes cosine distance between an `f32` slice and raw little-endian `f32` byte slice.
    #[inline]
    pub fn cosine_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32> {
        let required_bytes = a.len().checked_mul(4).ok_or(SimdError::DimensionMismatch {
            left: a.len(),
            right: b_bytes.len() / 4,
        })?;
        if b_bytes.len() < required_bytes {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b_bytes.len() / 4,
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: `b_bytes` has at least `a.len() * 4` bytes, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.cosine_f32_bytes)(a, b_bytes) })
    }

    /// Computes Euclidean distance between an `f32` slice and raw little-endian `f32` byte slice.
    #[inline]
    pub fn euclidean_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32> {
        let required_bytes = a.len().checked_mul(4).ok_or(SimdError::DimensionMismatch {
            left: a.len(),
            right: b_bytes.len() / 4,
        })?;
        if b_bytes.len() < required_bytes {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b_bytes.len() / 4,
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: `b_bytes` has at least `a.len() * 4` bytes, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.euclidean_f32_bytes)(a, b_bytes) })
    }

    /// Computes dot product distance between an `f32` slice and raw little-endian `f32` byte slice.
    #[inline]
    pub fn dot_product_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32> {
        let required_bytes = a.len().checked_mul(4).ok_or(SimdError::DimensionMismatch {
            left: a.len(),
            right: b_bytes.len() / 4,
        })?;
        if b_bytes.len() < required_bytes {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b_bytes.len() / 4,
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: `b_bytes` has at least `a.len() * 4` bytes, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.dot_f32_bytes)(a, b_bytes) })
    }

    /// Computes integer dot product between two `u8` byte slices.
    #[inline]
    pub fn dot_product_u8(&self, a: &[u8], b: &[u8]) -> Result<u32> {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: Slice lengths `a` and `b` are validated equal above, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.dot_u8)(a, b) })
    }

    /// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × i8 -> i32` (B-252).
    #[inline]
    pub fn batch_dot_u8_i8_x4(
        &self,
        query_i8: &[i8],
        vecs_u8: [&[u8]; 4],
        out_i32: &mut [i32; 4],
    ) -> Result<()> {
        let qlen = query_i8.len();
        for v in vecs_u8 {
            if v.len() != qlen {
                return Err(SimdError::DimensionMismatch {
                    left: qlen,
                    right: v.len(),
                });
            }
        }
        let table = self.resolve_table()?;
        // SAFETY: Alle fünf Slices haben identische Länge; `KernelTable` hält nur geprüfte Kernel.
        unsafe { (table.batch_dot_u8_i8_x4)(query_i8, vecs_u8, out_i32) };
        Ok(())
    }

    /// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` (V-04).
    #[inline]
    pub fn batch_dot_u8_u8_x4(
        &self,
        query_u8: &[u8],
        vecs_u8: [&[u8]; 4],
        out_u32: &mut [u32; 4],
    ) -> Result<()> {
        let qlen = query_u8.len();
        for v in vecs_u8 {
            if v.len() != qlen {
                return Err(SimdError::DimensionMismatch {
                    left: qlen,
                    right: v.len(),
                });
            }
        }
        let table = self.resolve_table()?;
        // SAFETY: Alle fünf Slices haben identische Länge; `KernelTable` hält nur geprüfte Kernel.
        unsafe { (table.batch_dot_u8_u8_x4)(query_u8, vecs_u8, out_u32) };
        Ok(())
    }

    /// Vektorisierte Kosinus-Komponenten (`f32` vs. pro-Dimension dequantisierte `u8`, V-04).
    #[inline]
    pub fn cosine_parts_f32_u8_scaled(
        &self,
        query: &[f32],
        code: &[u8],
        inv_scales: &[f32],
        mins: &[f32],
    ) -> Result<CosineSimilarityPartsF32U8> {
        let table = self.resolve_table()?;
        // SAFETY: `KernelTable` hält nur geprüfte Kernel; Kernel beschränken sich auf `min`-Länge.
        Ok(unsafe { (table.cosine_parts_f32_u8_scaled)(query, code, inv_scales, mins) })
    }

    /// Vektorisierte Kosinus-Komponenten zwischen zwei pro-Dimension dequantisierten `u8`-Codes (V-04).
    #[inline]
    pub fn cosine_parts_u8_u8_scaled(
        &self,
        a: &[u8],
        b: &[u8],
        inv_scales: &[f32],
        mins: &[f32],
    ) -> Result<CosineSimilarityPartsF32U8> {
        let table = self.resolve_table()?;
        // SAFETY: `KernelTable` hält nur geprüfte Kernel; Kernel beschränken sich auf `min`-Länge.
        Ok(unsafe { (table.cosine_parts_u8_u8_scaled)(a, b, inv_scales, mins) })
    }

    /// Vektorisierte quadrierte euklidische Distanz `f32` vs. SQ8-dequantisierte `u8` (B-252).
    #[inline]
    pub fn euclidean_distance_sq_f32_u8(
        &self,
        a: &[f32],
        b: &[u8],
        alphas: &[f32],
        mins: &[f32],
    ) -> Result<f32> {
        let table = self.resolve_table()?;
        // SAFETY: `KernelTable` hält nur geprüfte Kernel; Kernel beschränken sich auf `min`-Länge.
        Ok(unsafe { (table.euclidean_sq_f32_u8)(a, b, alphas, mins) })
    }

    /// Computes squared Euclidean distance ($\|a - b\|_2^2$) between two `u8` byte slices.
    #[inline]
    pub fn euclidean_distance_sq_u8(&self, a: &[u8], b: &[u8]) -> Result<u32> {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: Slice lengths `a` and `b` are validated equal above, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.euclidean_sq_u8)(a, b) })
    }

    /// Computes cosine similarity component parts (dot product, norm_a_sq, norm_b_sq) for two `u8` byte slices.
    #[inline]
    pub fn cosine_similarity_parts_u8(
        &self,
        a: &[u8],
        b: &[u8],
    ) -> Result<CosineSimilarityPartsU8> {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        let table = self.resolve_table()?;
        // SAFETY: Slice lengths `a` and `b` are validated equal above, and `KernelTable` only holds CPU-verified kernels.
        Ok(unsafe { (table.cosine_parts_u8)(a, b) })
    }
}

/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × i8 -> i32` mit Laufzeit-Dispatch (B-252).
///
/// Garantiert bitgleiche `i32`-Ergebnisse über AVX-512-VNNI, AVX2, NEON und Scalar
/// ohne `i16`-Sättigung (auch für Extremwerte `255 × +127` / `255 × -128`).
#[inline]
pub fn batch_dot_u8_i8_x4(
    query_i8: &[i8],
    vecs_u8: [&[u8]; 4],
    out_i32: &mut [i32; 4],
) -> Result<()> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).batch_dot_u8_i8_x4(query_i8, vecs_u8, out_i32);
    }
    #[cfg(feature = "std")]
    {
        let qlen = query_i8.len();
        for v in vecs_u8 {
            if v.len() != qlen {
                return Err(SimdError::DimensionMismatch {
                    left: qlen,
                    right: v.len(),
                });
            }
        }
        // SAFETY: Alle fünf Slices haben gleiche Länge; `kernel_table()` prüft CPU-Features bei Init.
        unsafe { (kernel_table().batch_dot_u8_i8_x4)(query_i8, vecs_u8, out_i32) };
        Ok(())
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().batch_dot_u8_i8_x4(query_i8, vecs_u8, out_i32)
}

/// Vektorisierte quadrierte euklidische Distanz `f32` vs. SQ8-dequantisierte `u8` (B-252).
///
/// Nutzt per Laufzeit-Dispatch AVX2+FMA, NEON oder die skalare Referenz (`zip`-Semantik
/// auf der kürzesten Slice-Länge).
#[inline]
pub fn euclidean_distance_sq_f32_u8(a: &[f32], b: &[u8], alphas: &[f32], mins: &[f32]) -> f32 {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced)
            .euclidean_distance_sq_f32_u8(a, b, alphas, mins)
            .unwrap_or_else(|_| scalar::euclidean_distance_sq_f32_u8(a, b, alphas, mins));
    }
    #[cfg(feature = "std")]
    {
        // SAFETY: `kernel_table()` prüft CPU-Features bei Init; Kernel beschränken sich auf `min`-Länge.
        unsafe { (kernel_table().euclidean_sq_f32_u8)(a, b, alphas, mins) }
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto()
        .euclidean_distance_sq_f32_u8(a, b, alphas, mins)
        .unwrap_or_else(|_| scalar::euclidean_distance_sq_f32_u8(a, b, alphas, mins))
}

/// Exaktes 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` mit Laufzeit-Dispatch (V-04).
///
/// Garantiert bitgleiche `u32`-Ergebnisse über AVX2 und Scalar ohne `i16`-Sättigung.
#[inline]
pub fn batch_dot_u8_u8_x4(
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    out_u32: &mut [u32; 4],
) -> Result<()> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).batch_dot_u8_u8_x4(query_u8, vecs_u8, out_u32);
    }
    #[cfg(feature = "std")]
    {
        let qlen = query_u8.len();
        for v in vecs_u8 {
            if v.len() != qlen {
                return Err(SimdError::DimensionMismatch {
                    left: qlen,
                    right: v.len(),
                });
            }
        }
        // SAFETY: Alle fünf Slices haben gleiche Länge; `kernel_table()` prüft CPU-Features bei Init.
        unsafe { (kernel_table().batch_dot_u8_u8_x4)(query_u8, vecs_u8, out_u32) };
        Ok(())
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().batch_dot_u8_u8_x4(query_u8, vecs_u8, out_u32)
}

/// Vektorisierte Kosinus-Komponenten (`f32` vs. pro-Dimension dequantisierte `u8`, V-04).
#[inline]
pub fn cosine_parts_f32_u8_scaled(
    query: &[f32],
    code: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced)
            .cosine_parts_f32_u8_scaled(query, code, inv_scales, mins)
            .unwrap_or_else(|_| {
                scalar::cosine_parts_f32_u8_scaled_scalar(query, code, inv_scales, mins)
            });
    }
    #[cfg(feature = "std")]
    {
        // SAFETY: `kernel_table()` prüft CPU-Features bei Init; Kernel beschränken sich auf `min`-Länge.
        unsafe { (kernel_table().cosine_parts_f32_u8_scaled)(query, code, inv_scales, mins) }
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto()
        .cosine_parts_f32_u8_scaled(query, code, inv_scales, mins)
        .unwrap_or_else(|_| {
            scalar::cosine_parts_f32_u8_scaled_scalar(query, code, inv_scales, mins)
        })
}

/// Vektorisierte Kosinus-Komponenten zwischen zwei pro-Dimension dequantisierten `u8`-Codes (V-04).
#[inline]
pub fn cosine_parts_u8_u8_scaled(
    a: &[u8],
    b: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced)
            .cosine_parts_u8_u8_scaled(a, b, inv_scales, mins)
            .unwrap_or_else(|_| scalar::cosine_parts_u8_u8_scaled_scalar(a, b, inv_scales, mins));
    }
    #[cfg(feature = "std")]
    {
        // SAFETY: `kernel_table()` prüft CPU-Features bei Init; Kernel beschränken sich auf `min`-Länge.
        unsafe { (kernel_table().cosine_parts_u8_u8_scaled)(a, b, inv_scales, mins) }
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto()
        .cosine_parts_u8_u8_scaled(a, b, inv_scales, mins)
        .unwrap_or_else(|_| scalar::cosine_parts_u8_u8_scaled_scalar(a, b, inv_scales, mins))
}

// ANCHOR[contextra-simd:DISP-COSINE-F32]
/// Computes cosine distance ($1.0 - \text{cosine\_similarity}$) between two `f32` vectors.
///
/// Dynamically dispatches to AVX-512, AVX2+FMA, or NEON based on runtime CPU feature detection,
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// $d(a, b) = 1.0 - \frac{a \cdot b}{\|a\| \|b\|}$. Cosine similarity is clamped to $[-1.0, 1.0]$, yielding
/// distance in $[0.0, 2.0]$. Zero-norm vectors safely return `1.0`.
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `a.len() != b.len()`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f` or `avx2`+`fma` on `x86_64`, or `neon` on `aarch64`.
#[inline]
pub fn cosine_distance(a: &[f32], b: &[f32]) -> Result<f32> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).cosine_distance(a, b);
    }
    #[cfg(feature = "std")]
    {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        // SAFETY: Slice lengths match and `kernel_table()` verified CPU features at init.
        Ok(unsafe { (kernel_table().cosine_f32)(a, b) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().cosine_distance(a, b)
}

// ANCHOR[contextra-simd:DISP-EUCLIDEAN-F32]
/// Computes Euclidean distance ($\|a - b\|_2$) between two `f32` vectors.
///
/// Dynamically dispatches to AVX-512, AVX2+FMA, or NEON based on runtime CPU feature detection,
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// $d(a, b) = \sqrt{\sum_{i=0}^{N-1} (a_i - b_i)^2}$. Always non-negative ($\ge 0.0$).
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `a.len() != b.len()`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f` or `avx2`+`fma` on `x86_64`, or `neon` on `aarch64`.
#[inline]
pub fn euclidean_distance(a: &[f32], b: &[f32]) -> Result<f32> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).euclidean_distance(a, b);
    }
    #[cfg(feature = "std")]
    {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        // SAFETY: Slice lengths match and `kernel_table()` verified CPU features at init.
        Ok(unsafe { (kernel_table().euclidean_f32)(a, b) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().euclidean_distance(a, b)
}

// ANCHOR[contextra-simd:DISP-DOT-F32]
/// Computes dot product distance (negated dot product $-a \cdot b$) between two `f32` vectors.
///
/// Dynamically dispatches to AVX-512, AVX2+FMA, or NEON based on runtime CPU feature detection,
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// Returns $- \sum_{i=0}^{N-1} a_i b_i$ so higher dot products yield smaller distance values.
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `a.len() != b.len()`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f` or `avx2`+`fma` on `x86_64`, or `neon` on `aarch64`.
#[inline]
pub fn dot_product_distance(a: &[f32], b: &[f32]) -> Result<f32> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).dot_product_distance(a, b);
    }
    #[cfg(feature = "std")]
    {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        // SAFETY: Slice lengths match and `kernel_table()` verified CPU features at init.
        Ok(unsafe { (kernel_table().dot_f32)(a, b) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().dot_product_distance(a, b)
}

// ANCHOR[contextra-simd:DISP-COSINE-F32-BYTES]
/// Computes cosine distance between an `f32` slice and raw little-endian `f32` byte slice.
///
/// Dynamically dispatches to AVX-512 or AVX2+FMA based on runtime CPU feature detection,
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// Decodes 4-byte float chunks from `b_bytes` and computes cosine distance against `a`.
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `b_bytes.len() < a.len() * 4`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f` or `avx2`+`fma` on `x86_64`.
#[inline]
pub fn cosine_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).cosine_distance_f32_bytes(a, b_bytes);
    }
    #[cfg(feature = "std")]
    {
        let required_bytes = a.len().checked_mul(4).ok_or(SimdError::DimensionMismatch {
            left: a.len(),
            right: b_bytes.len() / 4,
        })?;
        if b_bytes.len() < required_bytes {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b_bytes.len() / 4,
            });
        }
        // SAFETY: `b_bytes` has at least `a.len() * 4` bytes and `kernel_table()` verified CPU features.
        Ok(unsafe { (kernel_table().cosine_f32_bytes)(a, b_bytes) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().cosine_distance_f32_bytes(a, b_bytes)
}

// ANCHOR[contextra-simd:DISP-EUCLIDEAN-F32-BYTES]
/// Computes Euclidean distance between an `f32` slice and raw little-endian `f32` byte slice.
///
/// Dynamically dispatches to AVX-512 or AVX2+FMA based on runtime CPU feature detection,
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// Decodes 4-byte float chunks from `b_bytes` and computes Euclidean distance against `a`.
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `b_bytes.len() < a.len() * 4`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f` or `avx2`+`fma` on `x86_64`.
#[inline]
pub fn euclidean_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).euclidean_distance_f32_bytes(a, b_bytes);
    }
    #[cfg(feature = "std")]
    {
        let required_bytes = a.len().checked_mul(4).ok_or(SimdError::DimensionMismatch {
            left: a.len(),
            right: b_bytes.len() / 4,
        })?;
        if b_bytes.len() < required_bytes {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b_bytes.len() / 4,
            });
        }
        // SAFETY: `b_bytes` has at least `a.len() * 4` bytes and `kernel_table()` verified CPU features.
        Ok(unsafe { (kernel_table().euclidean_f32_bytes)(a, b_bytes) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().euclidean_distance_f32_bytes(a, b_bytes)
}

// ANCHOR[contextra-simd:DISP-DOT-F32-BYTES]
/// Computes dot product distance between an `f32` slice and raw little-endian `f32` byte slice.
///
/// Dynamically dispatches to AVX-512 or AVX2+FMA based on runtime CPU feature detection,
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// Decodes 4-byte float chunks from `b_bytes` and computes negated dot product against `a`.
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `b_bytes.len() < a.len() * 4`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f` or `avx2`+`fma` on `x86_64`.
#[inline]
pub fn dot_product_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).dot_product_distance_f32_bytes(a, b_bytes);
    }
    #[cfg(feature = "std")]
    {
        let required_bytes = a.len().checked_mul(4).ok_or(SimdError::DimensionMismatch {
            left: a.len(),
            right: b_bytes.len() / 4,
        })?;
        if b_bytes.len() < required_bytes {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b_bytes.len() / 4,
            });
        }
        // SAFETY: `b_bytes` has at least `a.len() * 4` bytes and `kernel_table()` verified CPU features.
        Ok(unsafe { (kernel_table().dot_f32_bytes)(a, b_bytes) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().dot_product_distance_f32_bytes(a, b_bytes)
}

// ANCHOR[contextra-simd:DISP-DOT-U8]
/// Computes integer dot product between two `u8` byte slices.
///
/// Dynamically dispatches to AVX-512 VNNI (`dpbusd` with exact bias correction),
/// AVX-512BW (`vpmaddwd`), or AVX2 (`madd_epi16`),
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// Calculates $\sum_{i=0}^{N-1} a_i b_i$ using 32-bit unsigned accumulation to prevent integer overflow.
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `a.len() != b.len()`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f`+`avx512bw`+`avx512vnni` or `avx2` on `x86_64`.
#[inline]
pub fn dot_product_u8(a: &[u8], b: &[u8]) -> Result<u32> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).dot_product_u8(a, b);
    }
    #[cfg(feature = "std")]
    {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        // SAFETY: Slice lengths match and `kernel_table()` verified CPU features at init.
        Ok(unsafe { (kernel_table().dot_u8)(a, b) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().dot_product_u8(a, b)
}

// ANCHOR[contextra-simd:DISP-EUCLIDEAN-SQ-U8]
/// Computes squared Euclidean distance ($\|a - b\|_2^2$) between two `u8` byte slices.
///
/// Dynamically dispatches to AVX-512 or AVX2 SIMD implementations,
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// Calculates $\sum_{i=0}^{N-1} (a_i - b_i)^2$ using 32-bit unsigned accumulation.
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `a.len() != b.len()`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f`+`avx512bw` or `avx2` on `x86_64`.
#[inline]
pub fn euclidean_distance_sq_u8(a: &[u8], b: &[u8]) -> Result<u32> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).euclidean_distance_sq_u8(a, b);
    }
    #[cfg(feature = "std")]
    {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        // SAFETY: Slice lengths match and `kernel_table()` verified CPU features at init.
        Ok(unsafe { (kernel_table().euclidean_sq_u8)(a, b) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().euclidean_distance_sq_u8(a, b)
}

// ANCHOR[contextra-simd:DISP-COSINE-PARTS-U8]
/// Computes cosine similarity component parts (dot product, norm_a_sq, norm_b_sq) for two `u8` byte slices.
///
/// Dynamically dispatches to AVX-512 VNNI (`dpbusd` with exact bias correction),
/// AVX-512BW (`vpmaddwd`), or AVX2 SIMD implementations,
/// falling back to scalar execution if SIMD features are missing or overridden in tests.
///
/// # Semantics
///
/// Computes `CosineSimilarityPartsU8 { dot: sum(a_i * b_i), norm_a_sq: sum(a_i^2), norm_b_sq: sum(b_i^2) }`.
///
/// # Errors
///
/// Returns [`SimdError::DimensionMismatch`] if `a.len() != b.len()`.
/// Returns [`SimdError::InvalidInput`] if a test path override specifies an unsupported CPU feature.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
///
/// # Features
///
/// Requires runtime detection of `avx512f`+`avx512bw`+`avx512vnni` or `avx2` on `x86_64`.
#[inline]
pub fn cosine_similarity_parts_u8(a: &[u8], b: &[u8]) -> Result<CosineSimilarityPartsU8> {
    #[cfg(test)]
    if let Some(forced) = get_dispatch_override() {
        return Dispatcher::new(forced).cosine_similarity_parts_u8(a, b);
    }
    #[cfg(feature = "std")]
    {
        if a.len() != b.len() {
            return Err(SimdError::DimensionMismatch {
                left: a.len(),
                right: b.len(),
            });
        }
        // SAFETY: Slice lengths match and `kernel_table()` verified CPU features at init.
        Ok(unsafe { (kernel_table().cosine_parts_u8)(a, b) })
    }
    #[cfg(not(feature = "std"))]
    Dispatcher::auto().cosine_similarity_parts_u8(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metric::KernelMetric;
    use crate::test_support::report_unchecked;

    struct OverrideGuard;

    impl OverrideGuard {
        fn new() -> Self {
            Self
        }
    }

    impl Drop for OverrideGuard {
        fn drop(&mut self) {
            set_dispatch_override(None);
        }
    }

    #[test]
    fn test_dispatch_override_setter_and_getter() {
        let _guard = OverrideGuard::new();

        assert_eq!(get_dispatch_override(), None);
        set_dispatch_override(Some(SimdPathOverride::Scalar));
        assert_eq!(get_dispatch_override(), Some(SimdPathOverride::Scalar));

        set_dispatch_override(Some(SimdPathOverride::Avx2));
        assert_eq!(get_dispatch_override(), Some(SimdPathOverride::Avx2));

        set_dispatch_override(None);
        assert_eq!(get_dispatch_override(), None);
    }

    #[test]
    fn test_forced_scalar_path_cosine() -> Result<()> {
        let _guard = OverrideGuard::new();
        set_dispatch_override(Some(SimdPathOverride::Scalar));

        let a = [1.0f32, 2.0, 3.0, 4.0];
        let b = [2.0f32, 3.0, 4.0, 5.0];

        let res = cosine_distance(&a, &b)?;
        assert!((0.0..=2.0).contains(&res));
        Ok(())
    }

    #[test]
    fn test_forced_scalar_path_euclidean() -> Result<()> {
        let _guard = OverrideGuard::new();
        set_dispatch_override(Some(SimdPathOverride::Scalar));

        let a = [3.0f32, 0.0];
        let b = [0.0f32, 4.0];

        let res = euclidean_distance(&a, &b)?;
        assert_eq!(res, 5.0);
        Ok(())
    }

    #[test]
    fn test_forced_scalar_path_dot_product() -> Result<()> {
        let _guard = OverrideGuard::new();
        set_dispatch_override(Some(SimdPathOverride::Scalar));

        let a = [1.0f32, 2.0, 3.0];
        let b = [4.0f32, 5.0, 6.0];

        let res = dot_product_distance(&a, &b)?;
        assert_eq!(res, -32.0);
        Ok(())
    }

    #[test]
    fn test_forced_scalar_path_f32_bytes() -> Result<()> {
        let _guard = OverrideGuard::new();
        set_dispatch_override(Some(SimdPathOverride::Scalar));

        let a = [1.0f32, 2.0, 3.0, 4.0];
        let b = [2.0f32, 3.0, 4.0, 5.0];
        let b_bytes: Vec<u8> = b.iter().flat_map(|x| x.to_le_bytes()).collect();

        let cos = cosine_distance_f32_bytes(&a, &b_bytes)?;
        let euc = euclidean_distance_f32_bytes(&a, &b_bytes)?;
        let dot = dot_product_distance_f32_bytes(&a, &b_bytes)?;

        assert!(cos >= 0.0);
        assert!(euc >= 0.0);
        assert_eq!(dot, -40.0);
        Ok(())
    }

    #[test]
    fn test_forced_scalar_path_u8_metrics() -> Result<()> {
        let _guard = OverrideGuard::new();
        set_dispatch_override(Some(SimdPathOverride::Scalar));

        let a = [10u8, 20, 30, 40];
        let b = [5u8, 15, 25, 35];

        let dot = dot_product_u8(&a, &b)?;
        let euc_sq = euclidean_distance_sq_u8(&a, &b)?;
        let parts = cosine_similarity_parts_u8(&a, &b)?;

        assert_eq!(dot, 10 * 5 + 20 * 15 + 30 * 25 + 40 * 35);
        assert_eq!(euc_sq, 25 + 25 + 25 + 25);
        assert_eq!(parts.dot, dot);
        Ok(())
    }

    #[test]
    fn test_forced_scalar_path_high_level_facades() -> Result<()> {
        let _guard = OverrideGuard::new();
        set_dispatch_override(Some(SimdPathOverride::Scalar));

        let a = [1.0f32, 2.0, 3.0, 4.0];
        let b = [2.0f32, 3.0, 4.0, 5.0];
        let b_bytes: Vec<u8> = b.iter().flat_map(|x| x.to_le_bytes()).collect();

        let cos = crate::compute_distance_trusted(&a, &b, KernelMetric::Cosine)?;
        let euc = crate::compute_distance_trusted(&a, &b, KernelMetric::Euclidean)?;
        let dot_bytes =
            crate::compute_distance_f32_bytes_trusted(&a, &b_bytes, KernelMetric::DotProduct)?;

        assert!(cos >= 0.0);
        assert!(euc >= 0.0);
        assert_eq!(dot_bytes, -40.0);
        Ok(())
    }

    #[test]
    fn test_unsupported_forced_path_rejection() {
        let _guard = OverrideGuard::new();

        #[cfg(target_arch = "x86_64")]
        {
            // Forcing ARM NEON on x86_64 host must return an unsupported error.
            set_dispatch_override(Some(SimdPathOverride::Neon));

            let a = [1.0f32, 2.0, 3.0, 4.0];
            let b = [2.0f32, 3.0, 4.0, 5.0];

            let res = cosine_distance(&a, &b);
            assert!(matches!(res, Err(SimdError::InvalidInput(_))));

            let euc_res = euclidean_distance(&a, &b);
            assert!(matches!(euc_res, Err(SimdError::InvalidInput(_))));

            let dot_res = dot_product_distance(&a, &b);
            assert!(matches!(dot_res, Err(SimdError::InvalidInput(_))));
        }

        #[cfg(target_arch = "aarch64")]
        {
            // Forcing AVX2 or AVX512 on aarch64 host must return an unsupported error.
            set_dispatch_override(Some(SimdPathOverride::Avx2));

            let a = [1.0f32, 2.0, 3.0, 4.0];
            let b = [2.0f32, 3.0, 4.0, 5.0];

            let res = cosine_distance(&a, &b);
            assert!(matches!(res, Err(SimdError::InvalidInput(_))));
        }
    }

    #[test]
    fn test_bitwise_reproducibility_fixed_path() -> Result<()> {
        let _guard = OverrideGuard::new();
        set_dispatch_override(Some(SimdPathOverride::Scalar));

        let a: Vec<f32> = (0..256).map(|i| (i as f32) * 0.137 - 17.5).collect();
        let b: Vec<f32> = (0..256).map(|i| (i as f32) * 0.219 - 8.3).collect();

        let initial_cos = cosine_distance(&a, &b)?;
        let initial_euc = euclidean_distance(&a, &b)?;
        let initial_dot = dot_product_distance(&a, &b)?;

        for _ in 0..100 {
            let cos = cosine_distance(&a, &b)?;
            let euc = euclidean_distance(&a, &b)?;
            let dot = dot_product_distance(&a, &b)?;

            assert_eq!(initial_cos.to_bits(), cos.to_bits());
            assert_eq!(initial_euc.to_bits(), euc.to_bits());
            assert_eq!(initial_dot.to_bits(), dot.to_bits());
        }
        Ok(())
    }

    /// Ein erzwungenes Ziel rechnet auf seinem Pfad oder meldet einen Fehler, nie still auf
    /// einem anderen.
    #[test]
    fn test_forced_simd_targets_compute_or_fail() -> Result<()> {
        let _guard = OverrideGuard::new();
        let a: Vec<f32> = (0..128u8).map(|i| f32::from(i) * 0.1).collect();
        let b: Vec<f32> = (0..128u8).map(|i| f32::from(i) * 0.2 - 3.0).collect();
        let all = |a: &[f32], b: &[f32]| -> Result<[f32; 3]> {
            Ok([
                cosine_distance(a, b)?,
                euclidean_distance(a, b)?,
                dot_product_distance(a, b)?,
            ])
        };
        set_dispatch_override(Some(SimdPathOverride::Scalar));
        let expected = all(&a, &b)?;
        for target in [SimdTarget::Avx2, SimdTarget::Avx512, SimdTarget::Neon] {
            set_dispatch_override(Some(target));
            if KernelTable::for_target(target).is_err() {
                assert!(matches!(all(&a, &b), Err(SimdError::InvalidInput(_))));
                report_unchecked(
                    "test_forced_simd_targets_compute_or_fail",
                    &format!("{target:?}"),
                );
                continue;
            }
            for (got, expected) in all(&a, &b)?.into_iter().zip(expected) {
                assert!(
                    (got - expected).abs() <= 1e-4 * expected.abs().max(1.0),
                    "{target:?}: {got} statt {expected}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn test_dispatch_override_toggle_cycle() -> Result<()> {
        let _guard = OverrideGuard::new();

        let a = [1.0f32, 2.0, 3.0, 4.0];
        let b = [5.0f32, 6.0, 7.0, 8.0];

        // Default dispatch
        set_dispatch_override(None);
        let default_val = cosine_distance(&a, &b)?;

        // Forced scalar dispatch
        set_dispatch_override(Some(SimdPathOverride::Scalar));
        let scalar_val = cosine_distance(&a, &b)?;

        // Reverted to default dispatch
        set_dispatch_override(None);
        let reverted_val = cosine_distance(&a, &b)?;

        assert_eq!(default_val.to_bits(), reverted_val.to_bits());
        assert!((scalar_val - default_val).abs() < 1e-4);
        Ok(())
    }

    #[test]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn test_kernel_table_and_dispatcher_select_identical_kernels() -> Result<()> {
        let _guard = OverrideGuard::new();
        let kt = kernel_table();
        let auto_kt = KernelTable::for_target(SimdTarget::Auto)?;
        let disp_auto = Dispatcher::auto();
        let disp_kt = KernelTable::for_target(disp_auto.target())?;

        assert_eq!(kt.selection, auto_kt.selection);
        assert_eq!(kt.selection, disp_kt.selection);

        let f_a: Vec<f32> = (0..129).map(|i| (i as f32) * 0.13 - 4.0).collect();
        let f_b: Vec<f32> = (0..129).map(|i| (i as f32) * 0.07 + 1.5).collect();
        let f_b_bytes: Vec<u8> = f_b.iter().flat_map(|x| x.to_le_bytes()).collect();
        assert_eq!(
            cosine_distance(&f_a, &f_b)?.to_bits(),
            disp_auto.cosine_distance(&f_a, &f_b)?.to_bits()
        );
        assert_eq!(
            euclidean_distance(&f_a, &f_b)?.to_bits(),
            disp_auto.euclidean_distance(&f_a, &f_b)?.to_bits()
        );
        assert_eq!(
            dot_product_distance(&f_a, &f_b)?.to_bits(),
            disp_auto.dot_product_distance(&f_a, &f_b)?.to_bits()
        );
        assert_eq!(
            cosine_distance_f32_bytes(&f_a, &f_b_bytes)?.to_bits(),
            disp_auto
                .cosine_distance_f32_bytes(&f_a, &f_b_bytes)?
                .to_bits()
        );
        assert_eq!(
            euclidean_distance_f32_bytes(&f_a, &f_b_bytes)?.to_bits(),
            disp_auto
                .euclidean_distance_f32_bytes(&f_a, &f_b_bytes)?
                .to_bits()
        );
        assert_eq!(
            dot_product_distance_f32_bytes(&f_a, &f_b_bytes)?.to_bits(),
            disp_auto
                .dot_product_distance_f32_bytes(&f_a, &f_b_bytes)?
                .to_bits()
        );

        let a: Vec<u8> = (0..129).map(|i| ((i * 37 + 13) % 256) as u8).collect();
        let b: Vec<u8> = (0..129).map(|i| ((i * 53 + 129) % 256) as u8).collect();
        assert_eq!(dot_product_u8(&a, &b)?, disp_auto.dot_product_u8(&a, &b)?);
        assert_eq!(
            euclidean_distance_sq_u8(&a, &b)?,
            disp_auto.euclidean_distance_sq_u8(&a, &b)?
        );
        assert_eq!(
            cosine_similarity_parts_u8(&a, &b)?,
            disp_auto.cosine_similarity_parts_u8(&a, &b)?
        );
        Ok(())
    }

    /// Vergleicht die drei `u8`-Kernel von `table` mit Skalar; `table` muss hier ausführbar sein.
    #[allow(clippy::cast_possible_truncation, clippy::indexing_slicing)]
    fn verify_u8_kernels_matrix(target: SimdTarget, table: &KernelTable) -> Result<()> {
        let (dot_fn, euc_fn, cos_fn) = (table.dot_u8, table.euclidean_sq_u8, table.cosine_parts_u8);
        let _guard = OverrideGuard::new();
        let dispatcher = Dispatcher::new(target);
        let lengths = [
            0usize, 1, 7, 15, 16, 31, 32, 33, 63, 64, 65, 128, 257, 1536, 4097,
        ];

        for &len in &lengths {
            if cfg!(miri) && len > 257 {
                continue;
            }
            let buf_a: Vec<u8> = (0..len + 16)
                .map(|i| ((i * 19 + 128) % 256) as u8)
                .collect();
            let buf_b: Vec<u8> = (0..len + 16)
                .map(|i| ((i * 41 + 131) % 256) as u8)
                .collect();

            for offset in 0..=7 {
                let a = &buf_a[offset..offset + len];
                let b = &buf_b[offset + 1..offset + 1 + len];

                let exp_dot = scalar::dot_product_u8_scalar(a, b);
                let exp_euc = scalar::euclidean_distance_sq_u8_scalar(a, b);
                let exp_cos = scalar::cosine_similarity_parts_u8_scalar(a, b);

                let (got_dot, got_euc, got_cos) =
                    // SAFETY: Der Aufrufer übergibt nur Kernel, deren CPU-Feature er erkannt hat;
                    // `a` und `b` haben beide genau `len` Elemente.
                    unsafe { (dot_fn(a, b), euc_fn(a, b), cos_fn(a, b)) };
                assert_eq!(
                    got_dot, exp_dot,
                    "direct dot_u8 mismatch len={len} offset={offset}"
                );
                assert_eq!(
                    got_euc, exp_euc,
                    "direct euc_sq_u8 mismatch len={len} offset={offset}"
                );
                assert_eq!(
                    got_cos, exp_cos,
                    "direct cosine_u8 mismatch len={len} offset={offset}"
                );

                assert_eq!(dispatcher.dot_product_u8(a, b)?, exp_dot);
                assert_eq!(dispatcher.euclidean_distance_sq_u8(a, b)?, exp_euc);
                assert_eq!(dispatcher.cosine_similarity_parts_u8(a, b)?, exp_cos);

                set_dispatch_override(Some(target));
                assert_eq!(dot_product_u8(a, b)?, exp_dot);
                assert_eq!(euclidean_distance_sq_u8(a, b)?, exp_euc);
                assert_eq!(cosine_similarity_parts_u8(a, b)?, exp_cos);
                set_dispatch_override(None);
            }
        }

        // High-value accumulation up to 60,000 * 255^2 = 3,901,500,000 <= u32::MAX
        let max_a = vec![255u8; 60_000];
        let max_b = vec![255u8; 60_000];
        let expected_max = 255u32 * 255u32 * 60_000u32;
        // SAFETY: Caller verified CPU features and slice lengths match.
        let (got_dot, got_euc, got_cos) = unsafe {
            (
                dot_fn(&max_a, &max_b),
                euc_fn(&max_a, &max_b),
                cos_fn(&max_a, &max_b),
            )
        };
        assert_eq!(got_dot, expected_max);
        assert_eq!(got_euc, 0);
        assert_eq!(
            got_cos,
            CosineSimilarityPartsU8 {
                dot: expected_max,
                norm_a_sq: expected_max,
                norm_b_sq: expected_max,
            }
        );

        let zero_b = vec![0u8; 60_000];
        // SAFETY: Caller verified CPU features and slice lengths match.
        let (got_dot_z, got_euc_z, got_cos_z) = unsafe {
            (
                dot_fn(&max_a, &zero_b),
                euc_fn(&max_a, &zero_b),
                cos_fn(&max_a, &zero_b),
            )
        };
        assert_eq!(got_dot_z, 0);
        assert_eq!(got_euc_z, expected_max);
        assert_eq!(
            got_cos_z,
            CosineSimilarityPartsU8 {
                dot: 0,
                norm_a_sq: expected_max,
                norm_b_sq: 0,
            }
        );

        Ok(())
    }

    /// Pflichtlauf für AVX-512-Hardware. Auf anderen Rechnern zählt libtest ihn als `ignored`,
    /// nicht als bestanden; mit `--ignored` schlägt er dort fehl.
    #[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]
    #[test]
    #[ignore = "braucht AVX-512 (F, BW, VNNI); auf passender Hardware mit --ignored"]
    fn avx512_hardware_is_exercised() {
        let ran: Vec<_> = executable_tables("avx512_hardware_is_exercised")
            .into_iter()
            .map(|(name, _, _)| name)
            .filter(|name| name.starts_with("avx512"))
            .collect();
        assert_eq!(ran, ["avx512f", "avx512bw", "avx512vnni"]);
    }

    #[test]
    fn test_direct_u8_kernels_vs_scalar() -> Result<()> {
        for (_, target, table) in executable_tables("test_direct_u8_kernels_vs_scalar") {
            verify_u8_kernels_matrix(target, &table)?;
        }
        Ok(())
    }

    #[test]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    fn test_vnni_dpbusd_bias_correction_algebraic_model() {
        fn model_dpbusd_uncorrected(a: &[u8], b: &[u8]) -> u32 {
            a.iter().zip(b.iter()).fold(0i32, |acc, (&x, &y)| {
                acc.wrapping_add((x as i32) * (y as i8 as i32))
            }) as u32
        }

        fn model_dpbusd_bias_corrected_dot(a: &[u8], b: &[u8]) -> u32 {
            let mut dot_biased = 0i32;
            let mut sum_a = 0i32;
            for (&x, &y) in a.iter().zip(b.iter()) {
                let y_signed = (y ^ 0x80) as i8 as i32;
                dot_biased = dot_biased.wrapping_add((x as i32) * y_signed);
                sum_a = sum_a.wrapping_add(x as i32);
            }
            (dot_biased as u32).wrapping_add((sum_a as u32).wrapping_shl(7))
        }

        // 1. Confirm uncorrected dpbusd reproduces N-20 on Dim 64 (`4294859104 != 1042016`)
        let a64: Vec<u8> = (0..64).map(|i| ((i * 17 + 5) % 256) as u8).collect();
        let b64: Vec<u8> = (0..64).map(|i| ((i * 23 + 11) % 256) as u8).collect();
        assert_ne!(
            model_dpbusd_uncorrected(&a64, &b64),
            scalar::dot_product_u8_scalar(&a64, &b64)
        );
        assert_eq!(
            model_dpbusd_bias_corrected_dot(&a64, &b64),
            scalar::dot_product_u8_scalar(&a64, &b64)
        );

        // 2. Check (u8, u8) pairs: full 65,536 exhaustive grid natively, boundary grid under Miri
        #[cfg(not(miri))]
        {
            for x in 0u8..=255 {
                for y in 0u8..=255 {
                    let got = model_dpbusd_bias_corrected_dot(&[x], &[y]);
                    let exp = (x as u32) * (y as u32);
                    assert_eq!(got, exp, "mismatch for ({x}, {y})");
                }
            }

            // 3. Large lengths including 60,000 (255*255) and 200,000 (255*0, where 128*sum_a > u32::MAX)
            let max60k = vec![255u8; 60_000];
            assert_eq!(
                model_dpbusd_bias_corrected_dot(&max60k, &max60k),
                scalar::dot_product_u8_scalar(&max60k, &max60k)
            );
            let max200k = vec![255u8; 200_000];
            let zero200k = vec![0u8; 200_000];
            assert_eq!(model_dpbusd_bias_corrected_dot(&max200k, &zero200k), 0);
        }

        #[cfg(miri)]
        {
            let grid = [0u8, 1, 127, 128, 129, 254, 255];
            for &x in &grid {
                for &y in &grid {
                    let got = model_dpbusd_bias_corrected_dot(&[x], &[y]);
                    let exp = (x as u32) * (y as u32);
                    assert_eq!(got, exp, "mismatch for ({x}, {y})");
                }
            }
            let max512 = vec![255u8; 512];
            assert_eq!(
                model_dpbusd_bias_corrected_dot(&max512, &max512),
                scalar::dot_product_u8_scalar(&max512, &max512)
            );
        }
    }

    /// Namen und Funktionszeiger aller Slots einer Tabelle.
    fn slots(t: &KernelTable) -> [(&'static str, *const ()); 14] {
        macro_rules! s {
            ($($f:ident),+) => { [$((stringify!($f), t.$f as *const ())),+] };
        }
        s!(
            cosine_f32,
            euclidean_f32,
            dot_f32,
            cosine_f32_bytes,
            euclidean_f32_bytes,
            dot_f32_bytes,
            dot_u8,
            euclidean_sq_u8,
            cosine_parts_u8,
            batch_dot_u8_i8_x4,
            batch_dot_u8_u8_x4,
            euclidean_sq_f32_u8,
            cosine_parts_f32_u8_scaled,
            cosine_parts_u8_u8_scaled
        )
    }

    /// Kernel-Tabellen aller Merkmalsstufen, die dieser Rechner ausführen kann, auch der
    /// niedrigeren (AVX-512BW auf einer CPU mit VNNI). Die übrigen werden sichtbar gemeldet.
    fn executable_tables(test: &str) -> Vec<(&'static str, SimdTarget, KernelTable)> {
        let mut candidates: Vec<(&'static str, SimdTarget, Option<KernelTable>)> = Vec::new();
        #[cfg(target_arch = "x86_64")]
        {
            let avx2 = is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma");
            candidates.push(("avx2", SimdTarget::Avx2, avx2.then(KernelTable::avx2_table)));
            #[cfg(feature = "simd-avx512")]
            {
                let f = is_x86_feature_detected!("avx512f");
                let bw = f && is_x86_feature_detected!("avx512bw");
                let vnni = bw && is_x86_feature_detected!("avx512vnni");
                let t = SimdTarget::Avx512;
                candidates.extend([
                    (
                        "avx512f",
                        t,
                        f.then(|| KernelTable::avx512_table(avx2, false, false)),
                    ),
                    (
                        "avx512bw",
                        t,
                        bw.then(|| KernelTable::avx512_table(avx2, true, false)),
                    ),
                    (
                        "avx512vnni",
                        t,
                        vnni.then(|| KernelTable::avx512_table(avx2, true, true)),
                    ),
                ]);
            }
        }
        #[cfg(not(target_arch = "x86_64"))]
        candidates.push(("avx2", SimdTarget::Avx2, None));
        #[cfg(target_arch = "aarch64")]
        {
            let dotprod = std::arch::is_aarch64_feature_detected!("dotprod");
            candidates.extend([
                (
                    "neon",
                    SimdTarget::Neon,
                    Some(KernelTable::neon_table(false)),
                ),
                (
                    "neon-dotprod",
                    SimdTarget::Neon,
                    dotprod.then(|| KernelTable::neon_table(true)),
                ),
            ]);
        }
        #[cfg(not(target_arch = "aarch64"))]
        candidates.extend([
            ("neon", SimdTarget::Neon, None),
            ("neon-dotprod", SimdTarget::Neon, None),
        ]);
        candidates
            .into_iter()
            .filter_map(|(name, target, table)| {
                if table.is_none() {
                    report_unchecked(test, name);
                }
                Some((name, target, table?))
            })
            .collect()
    }

    /// Kein Kernel eines SIMD-Ziels darf auf Skalar stehen: jeder hat eine schnellere Fassung.
    /// `avx512f` ohne BW ist hier ausgenommen, falls AVX2 fehlt; das prüft kein realer Rechner.
    #[test]
    fn no_simd_target_falls_back_to_scalar_kernels() {
        let scalar_slots = slots(&KernelTable::scalar());
        for (name, _, table) in executable_tables("no_simd_target_falls_back_to_scalar_kernels") {
            for ((slot, got), (_, scalar)) in slots(&table).iter().zip(scalar_slots.iter()) {
                assert_ne!(got, scalar, "{name}: {slot} fällt auf Skalar zurück");
            }
        }
    }

    /// Die AVX-512-Zuordnung für jede Merkmalskombination, auch auf Hosts ohne AVX-512
    /// (nur Zeigervergleich, kein Kernel wird ausgeführt).
    ///
    /// Kein Slot steht auf Skalar. Auf AVX2 stehen nur die Ganzzahl-Kerne, und nur ohne
    /// AVX-512BW: 512-Bit-Byte- und Wortbefehle gibt es erst damit.
    #[cfg(all(target_arch = "x86_64", feature = "simd-avx512"))]
    #[test]
    fn avx512_table_never_skips_an_avx2_kernel() {
        const NEEDS_BW: [&str; 5] = [
            "dot_u8",
            "euclidean_sq_u8",
            "cosine_parts_u8",
            "batch_dot_u8_i8_x4",
            "batch_dot_u8_u8_x4",
        ];
        let scalar = slots(&KernelTable::scalar());
        let avx2 = slots(&KernelTable::avx2_table());
        let mut wrong = Vec::new();
        for bw in [false, true] {
            for vnni in [false, true] {
                let table = slots(&KernelTable::avx512_table(true, bw, vnni));
                for (((slot, got), (_, scalar)), (_, avx2)) in table.iter().zip(&scalar).zip(&avx2)
                {
                    let stays_on_avx2 = !bw && NEEDS_BW.contains(slot);
                    if got == scalar || (got == avx2) != stays_on_avx2 {
                        wrong.push(format!("bw={bw} vnni={vnni}: {slot}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "falsch zugeordnet:\n{}", wrong.join("\n"));
    }

    /// Alle ausführbaren Kernel gegen Skalar, inklusive Randlängen um die Registerbreiten.
    /// Die Ganzzahl-Kerne sind exakt, die gemischten `f32`/`u8`-Kerne liegen in der Toleranz.
    #[test]
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)]
    fn all_targets_match_scalar_on_edge_lengths() {
        let near = |x: f32, y: f32| (x - y).abs() <= 1e-4 * x.abs().max(1.0);
        let parts_near = |x: &CosineSimilarityPartsF32U8, y: &CosineSimilarityPartsF32U8| {
            near(x.dot, y.dot) && near(x.norm_a_sq, y.norm_a_sq) && near(x.norm_b_sq, y.norm_b_sq)
        };
        let reference = KernelTable::scalar();
        for (name, _, table) in executable_tables("all_targets_match_scalar_on_edge_lengths") {
            for len in (0usize..=130).chain([255, 256, 257, 1025]) {
                if cfg!(miri) && len > 66 && len != 257 {
                    continue;
                }
                let q: Vec<u8> = (0..len).map(|i| (i * 37 + 255) as u8).collect();
                let v: [Vec<u8>; 4] = std::array::from_fn(|k| {
                    (0..len).map(|i| (i * 53 + k * 91 + 7) as u8).collect()
                });
                let max = vec![255u8; len];
                let qi: Vec<i8> = q.iter().map(|&x| x as i8).collect();
                let qi_min = vec![i8::MIN; len];
                for vs in [v.each_ref().map(Vec::as_slice), [max.as_slice(); 4]] {
                    for q in [&q, &max] {
                        let (mut a, mut b) = ([0u32; 4], [u32::MAX; 4]);
                        // SAFETY: Die Tabelle ist hier ausführbar, alle Slices sind `len` lang.
                        unsafe {
                            (reference.batch_dot_u8_u8_x4)(q, vs, &mut a);
                            (table.batch_dot_u8_u8_x4)(q, vs, &mut b);
                        }
                        assert_eq!(a, b, "{name} u8x4 len={len}");
                    }
                    for qi in [&qi, &qi_min] {
                        let (mut a, mut b) = ([0i32; 4], [i32::MAX; 4]);
                        // SAFETY: Die Tabelle ist hier ausführbar, alle Slices sind `len` lang.
                        unsafe {
                            (reference.batch_dot_u8_i8_x4)(qi, vs, &mut a);
                            (table.batch_dot_u8_i8_x4)(qi, vs, &mut b);
                        }
                        assert_eq!(a, b, "{name} i8x4 len={len}");
                    }
                }

                let f: Vec<f32> = (0..len).map(|i| (i as f32 * 0.31).sin()).collect();
                let scale: Vec<f32> = (0..len).map(|i| 0.001 + (i % 7) as f32 * 0.002).collect();
                let mins: Vec<f32> = (0..len).map(|i| -0.5 + (i % 5) as f32 * 0.1).collect();
                let w = &v[0];
                // SAFETY: Die Tabelle ist hier ausführbar; die Kernel lesen höchstens die
                // kürzeste Länge ihrer Slices.
                let [x, y] = [&reference, &table].map(|t| unsafe {
                    (
                        (t.cosine_parts_f32_u8_scaled)(&f, &q, &scale, &mins),
                        (t.cosine_parts_u8_u8_scaled)(&q, w, &scale, &mins),
                        (t.euclidean_sq_f32_u8)(&f, &q, &scale, &mins),
                    )
                });
                assert!(
                    parts_near(&x.0, &y.0) && parts_near(&x.1, &y.1) && near(x.2, y.2),
                    "{name} len={len}: {x:?} {y:?}"
                );
            }
        }
    }
}
