// FILE-CONTEXT
// ZWECK: Skalare Fallback-Implementierung der Distanzmetriken (f32, f32_bytes, u8, f32_u8).
// INVARIANTEN: Mathematisch exakt und deterministisch; Null-Division-Schutz für Cosine.

//! # Modul `kernels::scalar`
//!
//! **Ring-Zugehörigkeit:** Ring 0.
//!
//! **Zweck:**
//! Plattformunabhängige Referenzimplementierung aller Distanzmetriken in reinem, sicherem Rust.
//! Dieses Modul dient zwei Zwecken:
//! 1. **Fallback:** Ausführung auf Plattformen ohne AVX2/AVX-512/NEON-Hardware-Support oder
//!    bei Vektorlängen unterhalb der SIMD-Registerbreite.
//! 2. **Orakel für Tests:** Differential- und Quertests vergleichen die Ergebnisse der
//!    SIMD-Kernel bitgenau oder innerhalb definierter Fehlertoleranzen gegen diese Funktionen.
//!
//! **Unterstützte Metriken und Formate:**
//! - Kosinus-Distanz ($1.0 - text{Kosinus-Ähnlichkeit}$), Euklidische Distanz ($\sqrt{\sum(a_i-b_i)^2}$)
//!   und Skalarprodukt (negierter Vektor-Dot-Product) für `f32`.
//! - Zero-Copy Byte-Slices (`&[u8]`) mit Little-Endian encodierten `f32`-Werten.
//! - Ganzzahl-Vektoren (`&[u8]`) für kompakte Quantisierung (z. B. SQ8).
//! - Gemischte Präzision (`f32` und `u8`) mit Dequantisierungs-Parametern ($lpha_i$, $\min_i$).

// ANCHOR[contextra-simd:SCAL-PARTS-U8]
/// Struct holding raw integer sum components for u8 cosine similarity calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CosineSimilarityPartsU8 {
    /// Accumulated dot product $\sum a_i b_i$.
    pub dot: u32,
    /// Accumulated squared L2 norm $\sum a_i^2$.
    pub norm_a_sq: u32,
    /// Accumulated squared L2 norm $\sum b_i^2$.
    pub norm_b_sq: u32,
}

// ANCHOR[contextra-simd:SCAL-PARTS-F32-U8]
/// Struct holding raw float sum components for f32/u8 mixed cosine similarity calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CosineSimilarityPartsF32U8 {
    /// Accumulated dot product $\sum a_i (b_i \text{ as } f32)$.
    pub dot: f32,
    /// Accumulated squared L2 norm $\sum a_i^2$.
    pub norm_a_sq: f32,
    /// Accumulated squared L2 norm $\sum (b_i \text{ as } f32)^2$.
    pub norm_b_sq: f32,
}

// ANCHOR[contextra-simd:SCAL-COSINE-F32]
/// Scalar reference implementation for cosine distance on `f32` slices.
///
/// # Semantics
///
/// Calculates $1.0 - \text{cosine\_similarity}(a, b)$. Cosine similarity is clamped to $[-1.0, 1.0]$.
/// Zero-norm vectors safely return `1.0`.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len())$.
#[inline]
pub fn cosine_distance_scalar(a: &[f32], b: &[f32]) -> f32 {
    let mut dot = [0.0f32; 4];
    let mut norm_a = [0.0f32; 4];
    let mut norm_b = [0.0f32; 4];

    let a_chunks = a.chunks_exact(4);
    let b_chunks = b.chunks_exact(4);
    let a_rem = a_chunks.remainder();
    let b_rem = b_chunks.remainder();

    for (ac, bc) in a_chunks.zip(b_chunks) {
        if let (&[a0, a1, a2, a3], &[b0, b1, b2, b3]) = (ac, bc) {
            dot[0] += a0 * b0;
            dot[1] += a1 * b1;
            dot[2] += a2 * b2;
            dot[3] += a3 * b3;

            norm_a[0] += a0 * a0;
            norm_a[1] += a1 * a1;
            norm_a[2] += a2 * a2;
            norm_a[3] += a3 * a3;

            norm_b[0] += b0 * b0;
            norm_b[1] += b1 * b1;
            norm_b[2] += b2 * b2;
            norm_b[3] += b3 * b3;
        }
    }

    let mut total_dot = (dot[0] + dot[1]) + (dot[2] + dot[3]);
    let mut total_norm_a = (norm_a[0] + norm_a[1]) + (norm_a[2] + norm_a[3]);
    let mut total_norm_b = (norm_b[0] + norm_b[1]) + (norm_b[2] + norm_b[3]);

    for (&x, &y) in a_rem.iter().zip(b_rem.iter()) {
        total_dot += x * y;
        total_norm_a += x * x;
        total_norm_b += y * y;
    }

    if total_norm_a == 0.0 || total_norm_b == 0.0 {
        return 1.0;
    }

    let denom = total_norm_a.sqrt() * total_norm_b.sqrt();
    let sim = (total_dot / denom).clamp(-1.0, 1.0);
    1.0 - sim
}

// ANCHOR[contextra-simd:SCAL-EUCLIDEAN-F32]
/// Scalar reference implementation for Euclidean distance on `f32` slices.
///
/// # Semantics
///
/// Calculates $\sqrt{\sum (a_i - b_i)^2}$.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len())$.
#[inline]
pub fn euclidean_distance_scalar(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = [0.0f32; 4];
    let a_chunks = a.chunks_exact(4);
    let b_chunks = b.chunks_exact(4);
    let a_rem = a_chunks.remainder();
    let b_rem = b_chunks.remainder();

    for (ac, bc) in a_chunks.zip(b_chunks) {
        if let (&[a0, a1, a2, a3], &[b0, b1, b2, b3]) = (ac, bc) {
            let d0 = a0 - b0;
            let d1 = a1 - b1;
            let d2 = a2 - b2;
            let d3 = a3 - b3;
            acc[0] += d0 * d0;
            acc[1] += d1 * d1;
            acc[2] += d2 * d2;
            acc[3] += d3 * d3;
        }
    }

    let mut sum = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    for (&x, &y) in a_rem.iter().zip(b_rem.iter()) {
        let diff = x - y;
        sum += diff * diff;
    }
    sum.sqrt()
}

// ANCHOR[contextra-simd:SCAL-DOT-F32]
/// Scalar reference implementation for dot product distance on `f32` slices.
///
/// # Semantics
///
/// Calculates negated dot product $- \sum a_i b_i$.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len())$.
#[inline]
pub fn dot_product_scalar(a: &[f32], b: &[f32]) -> f32 {
    let mut acc = [0.0f32; 4];
    let a_chunks = a.chunks_exact(4);
    let b_chunks = b.chunks_exact(4);
    let a_rem = a_chunks.remainder();
    let b_rem = b_chunks.remainder();

    for (ac, bc) in a_chunks.zip(b_chunks) {
        if let (&[a0, a1, a2, a3], &[b0, b1, b2, b3]) = (ac, bc) {
            acc[0] += a0 * b0;
            acc[1] += a1 * b1;
            acc[2] += a2 * b2;
            acc[3] += a3 * b3;
        }
    }

    let mut dot = (acc[0] + acc[1]) + (acc[2] + acc[3]);
    for (&x, &y) in a_rem.iter().zip(b_rem.iter()) {
        dot += x * y;
    }
    -dot
}

// ANCHOR[contextra-simd:SCAL-COSINE-F32-BYTES]
/// Scalar reference implementation for cosine distance between `f32` slice and raw LE `f32` byte slice.
///
/// # Semantics
///
/// Decodes `f32` values from `b_bytes` via little-endian bytes and computes cosine distance against `a`.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
#[inline]
pub fn cosine_distance_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32 {
    let mut dot = 0.0f32;
    let mut norm_a = 0.0f32;
    let mut norm_b = 0.0f32;

    for (i, &x) in a.iter().enumerate() {
        if let Some(chunk) = b_bytes.get(i * 4..i * 4 + 4) {
            if let Ok(bytes) = chunk.try_into() {
                let b_val = f32::from_le_bytes(bytes);
                dot += x * b_val;
                norm_a += x * x;
                norm_b += b_val * b_val;
            }
        }
    }

    if norm_a == 0.0 || norm_b == 0.0 {
        return 1.0;
    }

    let denom = norm_a.sqrt() * norm_b.sqrt();
    let sim = (dot / denom).clamp(-1.0, 1.0);
    1.0 - sim
}

// ANCHOR[contextra-simd:SCAL-EUCLIDEAN-F32-BYTES]
/// Scalar reference implementation for Euclidean distance between `f32` slice and raw LE `f32` byte slice.
///
/// # Semantics
///
/// Decodes `f32` values from `b_bytes` via little-endian bytes and computes Euclidean distance against `a`.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
#[inline]
pub fn euclidean_distance_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32 {
    let mut sum = 0.0f32;
    for (i, &x) in a.iter().enumerate() {
        if let Some(chunk) = b_bytes.get(i * 4..i * 4 + 4) {
            if let Ok(bytes) = chunk.try_into() {
                let b_val = f32::from_le_bytes(bytes);
                let diff = x - b_val;
                sum += diff * diff;
            }
        }
    }
    sum.sqrt()
}

// ANCHOR[contextra-simd:SCAL-DOT-F32-BYTES]
/// Scalar reference implementation for dot product distance between `f32` slice and raw LE `f32` byte slice.
///
/// # Semantics
///
/// Decodes `f32` values from `b_bytes` via little-endian bytes and computes negated dot product against `a`.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = a.len()$.
#[inline]
pub fn dot_product_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32 {
    let mut dot = 0.0f32;
    for (i, &x) in a.iter().enumerate() {
        if let Some(chunk) = b_bytes.get(i * 4..i * 4 + 4) {
            if let Ok(bytes) = chunk.try_into() {
                let b_val = f32::from_le_bytes(bytes);
                dot += x * b_val;
            }
        }
    }
    -dot
}

// ANCHOR[contextra-simd:SCAL-DOT-U8]
/// Scalar reference implementation for unsigned integer dot product between two `u8` byte slices.
///
/// # Semantics
///
/// Calculates $\sum a_i b_i$ with 32-bit unsigned accumulation.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len())$.
#[inline]
pub fn dot_product_u8_scalar(a: &[u8], b: &[u8]) -> u32 {
    let mut dot = 0u32;
    for (&x, &y) in a.iter().zip(b.iter()) {
        dot += (x as u32) * (y as u32);
    }
    dot
}

// ANCHOR[contextra-simd:SCAL-EUCLIDEAN-SQ-U8]
/// Scalar reference implementation for squared Euclidean distance between two `u8` byte slices.
///
/// # Semantics
///
/// Calculates $\sum (a_i - b_i)^2$ with 32-bit unsigned accumulation.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len())$.
#[inline]
pub fn euclidean_distance_sq_u8_scalar(a: &[u8], b: &[u8]) -> u32 {
    let mut sum = 0u32;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let diff = (x as i32) - (y as i32);
        let abs_diff = diff.unsigned_abs();
        sum += abs_diff * abs_diff;
    }
    sum
}

// ANCHOR[contextra-simd:SCAL-COSINE-PARTS-U8]
/// Scalar reference implementation for `u8` cosine similarity component parts.
///
/// # Semantics
///
/// Returns [`CosineSimilarityPartsU8`] containing dot product and squared norms.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len())$.
#[inline]
pub fn cosine_similarity_parts_u8_scalar(a: &[u8], b: &[u8]) -> CosineSimilarityPartsU8 {
    let mut dot = 0u32;
    let mut norm_a_sq = 0u32;
    let mut norm_b_sq = 0u32;

    for (&x_u8, &y_u8) in a.iter().zip(b.iter()) {
        let x = x_u8 as u32;
        let y = y_u8 as u32;
        dot += x * y;
        norm_a_sq += x * x;
        norm_b_sq += y * y;
    }

    CosineSimilarityPartsU8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

// ANCHOR[contextra-simd:SCAL-DOT-F32-U8]
/// Scalar reference implementation for mixed `f32`/`u8` dot product.
///
/// # Semantics
///
/// Calculates $\sum a_i (b_i \text{ as } f32)$.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len())$.
#[inline]
pub fn dot_product_f32_u8(a: &[f32], b: &[u8]) -> f32 {
    let mut dot = 0.0f32;
    for (&x, &y) in a.iter().zip(b.iter()) {
        dot += x * (y as f32);
    }
    dot
}

// ANCHOR[contextra-simd:SCAL-EUCLIDEAN-SQ-F32-U8]
/// Scalar reference implementation for mixed `f32`/`u8` scalar dequantized squared Euclidean distance.
///
/// # Semantics
///
/// Calculates $\sum (a_i - (b_i \cdot \alpha_i + \min_i))^2$.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len(), \alpha.len(), \min.len())$.
#[inline]
pub fn euclidean_distance_sq_f32_u8(a: &[f32], b: &[u8], alphas: &[f32], mins: &[f32]) -> f32 {
    let mut sum = 0.0f32;
    for (((&x, &y_u8), &alpha), &min_val) in
        a.iter().zip(b.iter()).zip(alphas.iter()).zip(mins.iter())
    {
        let y_f32 = (y_u8 as f32) * alpha + min_val;
        let diff = x - y_f32;
        sum += diff * diff;
    }
    sum
}

// ANCHOR[contextra-simd:SCAL-COSINE-PARTS-F32-U8]
/// Scalar reference implementation for mixed `f32`/`u8` cosine similarity component parts.
///
/// # Semantics
///
/// Returns [`CosineSimilarityPartsF32U8`] containing dot product and squared norms.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = \min(a.len(), b.len())$.
#[inline]
pub fn cosine_similarity_parts_f32_u8(a: &[f32], b: &[u8]) -> CosineSimilarityPartsF32U8 {
    let mut dot = 0.0f32;
    let mut norm_a_sq = 0.0f32;
    let mut norm_b_sq = 0.0f32;

    for (&x, &y_u8) in a.iter().zip(b.iter()) {
        let y = y_u8 as f32;
        dot += x * y;
        norm_a_sq += x * x;
        norm_b_sq += y * y;
    }

    CosineSimilarityPartsF32U8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

// ANCHOR[contextra-simd:SCAL-BATCH-DOT-U8-I8-X4]
/// Skalare Referenz für das exakte 4-Vektor-Batch-Skalarprodukt `u8 × i8 -> i32`.
///
/// Berechnet für `j ∈ 0..4`: `out[j] = Σ (vecs_u8[j][i] as i32) * (query_i8[i] as i32)`
/// ohne Sättigung oder Rundung.
#[inline]
pub fn batch_dot_u8_i8_x4_scalar(query_i8: &[i8], vecs_u8: [&[u8]; 4], out_i32: &mut [i32; 4]) {
    let mut acc0 = 0i32;
    let mut acc1 = 0i32;
    let mut acc2 = 0i32;
    let mut acc3 = 0i32;
    let len = query_i8
        .len()
        .min(vecs_u8[0].len())
        .min(vecs_u8[1].len())
        .min(vecs_u8[2].len())
        .min(vecs_u8[3].len());
    for i in 0..len {
        let Some(&q) = query_i8.get(i) else {
            break;
        };
        let q32 = i32::from(q);
        if let Some(&v0) = vecs_u8[0].get(i) {
            acc0 = acc0.wrapping_add(i32::from(v0) * q32);
        }
        if let Some(&v1) = vecs_u8[1].get(i) {
            acc1 = acc1.wrapping_add(i32::from(v1) * q32);
        }
        if let Some(&v2) = vecs_u8[2].get(i) {
            acc2 = acc2.wrapping_add(i32::from(v2) * q32);
        }
        if let Some(&v3) = vecs_u8[3].get(i) {
            acc3 = acc3.wrapping_add(i32::from(v3) * q32);
        }
    }
    *out_i32 = [acc0, acc1, acc2, acc3];
}

// ANCHOR[contextra-simd:SCAL-BATCH-DOT-U8-U8-X4]
/// Skalare Referenz für das exakte 4-Vektor-Batch-Skalarprodukt `u8 × u8 -> u32` (V-04).
///
/// Berechnet für `j ∈ 0..4`: `out[j] = Σ (vecs_u8[j][i] as u32) * (query_u8[i] as u32)`
/// ohne Sättigung oder Rundung; bitgleich über alle ISAs.
#[inline]
pub fn batch_dot_u8_u8_x4_scalar(query_u8: &[u8], vecs_u8: [&[u8]; 4], out_u32: &mut [u32; 4]) {
    let mut acc0 = 0u32;
    let mut acc1 = 0u32;
    let mut acc2 = 0u32;
    let mut acc3 = 0u32;
    let len = query_u8
        .len()
        .min(vecs_u8[0].len())
        .min(vecs_u8[1].len())
        .min(vecs_u8[2].len())
        .min(vecs_u8[3].len());
    for i in 0..len {
        let Some(&q) = query_u8.get(i) else {
            break;
        };
        let q32 = u32::from(q);
        if let Some(&v0) = vecs_u8[0].get(i) {
            acc0 = acc0.wrapping_add(u32::from(v0) * q32);
        }
        if let Some(&v1) = vecs_u8[1].get(i) {
            acc1 = acc1.wrapping_add(u32::from(v1) * q32);
        }
        if let Some(&v2) = vecs_u8[2].get(i) {
            acc2 = acc2.wrapping_add(u32::from(v2) * q32);
        }
        if let Some(&v3) = vecs_u8[3].get(i) {
            acc3 = acc3.wrapping_add(u32::from(v3) * q32);
        }
    }
    *out_u32 = [acc0, acc1, acc2, acc3];
}

/// Reste ab `from` für die `u8 × u8`-Batch-Kerne: `head` plus Skalarreferenz über den Rest
/// (exakte Ganzzahlen modulo 2³², daher unabhängig von der Aufteilung).
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "x86_64", feature = "simd-avx512")
))]
#[inline]
pub(crate) fn add_tail_u8_u8_x4(
    head: [u32; 4],
    query_u8: &[u8],
    vecs_u8: [&[u8]; 4],
    from: usize,
    out_u32: &mut [u32; 4],
) {
    let query = query_u8.get(from..).unwrap_or_default();
    let vecs = vecs_u8.map(|v| v.get(from..).unwrap_or_default());
    batch_dot_u8_u8_x4_scalar(query, vecs, out_u32);
    for (out, head) in out_u32.iter_mut().zip(head) {
        *out = out.wrapping_add(head);
    }
}

// ANCHOR[contextra-simd:SCAL-COSINE-PARTS-F32-U8-SCALED]
/// Skalare Referenz für Kosinus-Komponenten (`dot`, `norm_a_sq`, `norm_b_sq`) zwischen `f32`
/// und pro-Dimension affin dequantisierten `u8`-Codes (`c_i * inv_scale_i + min_i`, V-04).
#[inline]
pub fn cosine_parts_f32_u8_scaled_scalar(
    query: &[f32],
    code: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    let mut dot = 0.0f32;
    let mut norm_a_sq = 0.0f32;
    let mut norm_b_sq = 0.0f32;
    for (((&q, &c), &inv_s), &min_v) in query
        .iter()
        .zip(code.iter())
        .zip(inv_scales.iter())
        .zip(mins.iter())
    {
        let d = (c as f32) * inv_s + min_v;
        dot += q * d;
        norm_a_sq += q * q;
        norm_b_sq += d * d;
    }
    CosineSimilarityPartsF32U8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

// ANCHOR[contextra-simd:SCAL-COSINE-PARTS-U8-U8-SCALED]
/// Skalare Referenz für Kosinus-Komponenten zwischen zwei pro-Dimension affin dequantisierten
/// `u8`-Codes (`c_i * inv_scale_i + min_i`, V-04).
#[inline]
pub fn cosine_parts_u8_u8_scaled_scalar(
    a: &[u8],
    b: &[u8],
    inv_scales: &[f32],
    mins: &[f32],
) -> CosineSimilarityPartsF32U8 {
    let mut dot = 0.0f32;
    let mut norm_a_sq = 0.0f32;
    let mut norm_b_sq = 0.0f32;
    for (((&x, &y), &inv_s), &min_v) in a
        .iter()
        .zip(b.iter())
        .zip(inv_scales.iter())
        .zip(mins.iter())
    {
        let v1 = (x as f32) * inv_s + min_v;
        let v2 = (y as f32) * inv_s + min_v;
        dot += v1 * v2;
        norm_a_sq += v1 * v1;
        norm_b_sq += v2 * v2;
    }
    CosineSimilarityPartsF32U8 {
        dot,
        norm_a_sq,
        norm_b_sq,
    }
}

// ANCHOR[contextra-simd:SCAL-NORMALIZE-INPLACE]
/// Normalizes a vector in-place to unit L2 length.
///
/// # Semantics
///
/// Divides each element by $\sqrt{\sum v_i^2}$. Zero-norm vectors remain unmodified.
///
/// # Complexity
///
/// $O(N)$ time, $O(1)$ space where $N = v.len()$.
pub fn normalize_inplace(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 0.0 {
        let inv_norm = 1.0 / norm;
        for x in v.iter_mut() {
            *x *= inv_norm;
        }
    }
}
