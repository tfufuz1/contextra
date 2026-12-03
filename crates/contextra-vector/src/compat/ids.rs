//! Verlustfreie Abbildung der Kerntypen auf die Workspace-Typen (gleiches Layout, siehe Tests).

use crate::{error::VectorError, types as local};

impl TryFrom<contextra_types::DocId> for local::DocId {
    type Error = VectorError;

    fn try_from(d: contextra_types::DocId) -> Result<Self, Self::Error> {
        #[cfg(feature = "docid-128")]
        {
            Ok(Self(d.0))
        }
        #[cfg(not(feature = "docid-128"))]
        {
            let value = u128::from(d.0);
            let value = u64::try_from(value).map_err(|_| {
                VectorError::InvalidInput(
                    "workspace DocId exceeds vector's configured width".into(),
                )
            })?;
            Ok(Self(value))
        }
    }
}

impl TryFrom<local::DocId> for contextra_types::DocId {
    type Error = VectorError;

    fn try_from(d: local::DocId) -> Result<Self, Self::Error> {
        #[cfg(feature = "docid-128")]
        {
            Ok(contextra_types::DocId::from(d.0))
        }
        #[cfg(not(feature = "docid-128"))]
        {
            contextra_types::DocId::try_from(u128::from(d.0)).map_err(|error| {
                VectorError::InvalidInput(format!(
                    "vector DocId cannot be represented by workspace types: {error}"
                ))
            })
        }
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

impl TryFrom<local::ScoredDocument> for contextra_types::ScoredDocument {
    type Error = VectorError;

    fn try_from(s: local::ScoredDocument) -> Result<Self, Self::Error> {
        Ok(contextra_types::ScoredDocument::new(
            s.doc_id.try_into()?,
            s.score,
        ))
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workspace_ids_round_trip_without_changing_the_value() {
        let workspace_id = contextra_types::DocId::from(42_u64);
        let vector_id = local::DocId::try_from(workspace_id).expect("42 fits vector DocId");
        let round_trip =
            contextra_types::DocId::try_from(vector_id).expect("42 fits workspace DocId");

        assert_eq!(round_trip, workspace_id);
    }
}
