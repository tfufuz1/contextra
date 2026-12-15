//! Interner Kernel-Selektor von `contextra-simd` (`D-178`).
//!
//! Wählt nur den Rechenkern aus. Die öffentliche Rolle `DistanceMetric` liegt in
//! `contextra-types`; dieses Crate bleibt ohne Workspace-Abhängigkeit.

/// Selektor für den Distanzkernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KernelMetric {
    /// Cosinus-Distanz.
    Cosine,
    /// Euklidische Distanz.
    Euclidean,
    /// Distanz auf Basis des Skalarprodukts.
    DotProduct,
}
