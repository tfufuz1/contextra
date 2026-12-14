//! Lokales Metrik-Enum für `contextra-simd` (B1/B3 Autarkie).

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DistanceMetric {
    Cosine,
    Euclidean,
    DotProduct,
}
