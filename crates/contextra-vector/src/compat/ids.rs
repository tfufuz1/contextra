//! Verlustfreie Abbildung der Kerntypen auf die Workspace-Typen (gleiches Layout, siehe Tests).

use crate::types as local;

impl From<contextra_types::DocId> for local::DocId {
    fn from(d: contextra_types::DocId) -> Self {
        Self(d.0)
    }
}

impl From<local::DocId> for contextra_types::DocId {
    fn from(d: local::DocId) -> Self {
        Self(d.0)
    }
}

impl From<contextra_types::TxId> for local::TxId {
    fn from(t: contextra_types::TxId) -> Self {
        Self(t.0)
    }
}

impl From<local::TxId> for contextra_types::TxId {
    fn from(t: local::TxId) -> Self {
        Self(t.0)
    }
}

impl From<local::ScoredDocument> for contextra_types::ScoredDocument {
    fn from(s: local::ScoredDocument) -> Self {
        contextra_types::ScoredDocument::new(s.doc_id.into(), s.score)
    }
}

impl TryFrom<contextra_types::DistanceMetric> for local::DistanceMetric {
    type Error = crate::error::VectorError;

    fn try_from(m: contextra_types::DistanceMetric) -> Result<Self, Self::Error> {
        match m {
            contextra_types::DistanceMetric::Cosine => Ok(Self::Cosine),
            contextra_types::DistanceMetric::Euclidean => Ok(Self::Euclidean),
            contextra_types::DistanceMetric::DotProduct => Ok(Self::DotProduct),
            other => Err(crate::error::VectorError::Unsupported(format!(
                "distance metric {other:?} is not supported by contextra-vector"
            ))),
        }
    }
}

impl From<local::VectorIndexStats> for contextra_ports::VectorIndexStats {
    fn from(s: local::VectorIndexStats) -> Self {
        Self {
            num_vectors: s.num_vectors,
            memory_usage_bytes: s.memory_usage_bytes,
            num_layers: s.num_layers,
            deleted_ratio: s.deleted_ratio,
            rebuild_count: s.rebuild_count,
        }
    }
}
