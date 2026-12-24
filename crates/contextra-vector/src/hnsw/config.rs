use crate::error::Result;
use crate::error::VectorError;
use crate::types::DistanceMetric;

use super::types::HNSW_REBUILD_DELETION_RATIO;

#[derive(Debug, Clone)]
pub struct HnswConfig {
    /// Vector dimensionality.
    pub dimension: usize,
    /// Maximum number of elements.
    pub max_elements: usize,
    /// Number of connections per element (M parameter).
    pub m: usize,
    /// Dynamic candidate list size during graph construction (`ef_construction`).
    pub ef_construction: usize,
    /// Dynamic candidate list size during search.
    pub ef_search: usize,
    /// Distance metric.
    pub distance_metric: DistanceMetric,
    /// Rebuild threshold.
    pub rebuild_threshold: f64,
}

impl Default for HnswConfig {
    fn default() -> Self {
        Self {
            dimension: 1536,
            max_elements: 1_000_000,
            m: 16,
            ef_construction: 200,
            ef_search: 64,
            distance_metric: DistanceMetric::Cosine,
            rebuild_threshold: 1.0 - HNSW_REBUILD_DELETION_RATIO,
        }
    }
}

/// Validates that a vector is non-empty and contains no NaN or Infinite values.
pub(super) fn validate_vector(vec: &[f32]) -> Result<()> {
    crate::distance::validate_index_vector(vec)
}

/// Largest supported `m`: layer 0 holds `2 * m` neighbors and its length is stored as `u8`.
const MAX_M: usize = (u8::MAX / 2) as usize;

impl HnswConfig {
    /// Validates that the configuration parameters are within acceptable bounds.
    pub(crate) fn validate(&self) -> Result<()> {
        if self.dimension == 0 {
            return Err(VectorError::InvalidInput(
                "dimension must be greater than 0".into(),
            ));
        }
        if self.m == 0 {
            return Err(VectorError::InvalidInput("m must be greater than 0".into()));
        }
        if self.m > MAX_M {
            return Err(VectorError::InvalidInput(format!(
                "m ({}) must be <= {MAX_M}: layer 0 neighbor counts (2 * m) are stored as u8",
                self.m
            )));
        }
        if self.ef_search == 0 {
            return Err(VectorError::InvalidInput(
                "ef_search must be greater than 0".into(),
            ));
        }
        if self.ef_construction < self.m {
            return Err(VectorError::InvalidInput(format!(
                "ef_construction ({}) must be >= m ({})",
                self.ef_construction, self.m
            )));
        }
        if !(0.0..=1.0).contains(&self.rebuild_threshold) {
            return Err(VectorError::InvalidInput(format!(
                "rebuild_threshold ({}) must be between 0.0 and 1.0",
                self.rebuild_threshold
            )));
        }
        Ok(())
    }
}

/// Builder for HnswConfig with resource limit enforcements to prevent OOM.
#[cfg(test)]
#[derive(Debug, Clone)]
pub struct HnswConfigBuilder {
    config: HnswConfig,
}

#[cfg(test)]
impl HnswConfigBuilder {
    /// Creates a new builder with the chosen dimensionality.
    pub(crate) fn new(dimension: usize) -> Self {
        Self {
            config: HnswConfig {
                dimension,
                ..Default::default()
            },
        }
    }

    /// Set max elements with a hardcap limit to avoid OOM.
    pub(crate) fn max_elements(mut self, max: usize) -> Self {
        self.config.max_elements = max.min(50_000_000);
        self
    }

    /// Set the number of connections per element (M).
    pub(crate) fn m(mut self, m: usize) -> Self {
        self.config.m = m.clamp(4, MAX_M);
        self
    }

    /// Set dynamic candidate list size for construction.
    pub(crate) fn ef_construction(mut self, ef: usize) -> Self {
        self.config.ef_construction = ef.min(4000);
        self
    }

    /// Set dynamic candidate list size for search.
    pub(crate) fn ef_search(mut self, ef: usize) -> Self {
        self.config.ef_search = ef.min(4000);
        self
    }

    /// Use a specific distance metric.
    pub(crate) fn distance_metric(mut self, metric: DistanceMetric) -> Self {
        self.config.distance_metric = metric;
        self
    }

    /// Build the configuration after validating bounds.
    pub(crate) fn build(self) -> Result<HnswConfig> {
        self.config.validate()?;
        Ok(self.config)
    }
}
