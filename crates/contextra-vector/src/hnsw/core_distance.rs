use std::borrow::Cow;

use crate::error::Result;
use crate::error::VectorError;
#[cfg(any(test, feature = "adaptive-ef"))]
use crate::types::ChunkSlot;

use super::batch::{PreparedInsert, SearchContext};
use super::types::{Candidate, HnswIndexCore, VectorData};

impl HnswIndexCore {
    /// Assigns a random layer for node insertion using geometric distribution.
    ///
    /// Governance Rule P28 Compliance:
    /// Uhrzeit und Zufall im Produktionscode muessen ausschliesslich über injizierte
    /// Ports (`Rng` aus `contextra-ports`) bezogen werden. Diese Methode bezieht den
    /// Pseudozufallswert direkt ueber `self.cold.rng.read()`.
    pub(super) fn random_layer(&self) -> usize {
        let r = self.cold.rng.next_unit_f64();
        let r_clamped = r.max(f64::from(f32::EPSILON));
        let layer_f64 = (-r_clamped.ln() * self.hot.ml).max(0.0);
        let layer = crate::casting::f64_to_usize(layer_f64).unwrap_or(32);
        layer.min(32)
    }

    fn source(&self) -> Result<&crate::flat::FlatIndex> {
        self.cold
            .source
            .as_ref()
            .ok_or_else(|| VectorError::Index("HNSW vector source missing".into()))
    }

    fn compute_distance_with_data(&self, query: &[f32], data: &VectorData) -> Result<f32> {
        match data {
            VectorData::Shared(slot) => self.source()?.query_distance(query, *slot),
            VectorData::F32(v) => crate::distance::compute_distance_trusted(
                query,
                v,
                self.cold.config.distance_metric,
            ),
        }
    }

    fn compute_symmetric_distance(&self, data_a: &VectorData, data_b: &VectorData) -> Result<f32> {
        match (data_a, data_b) {
            (VectorData::Shared(a), VectorData::Shared(b)) => self.source()?.slot_distance(*a, *b),
            (VectorData::F32(a), VectorData::F32(b)) => {
                crate::distance::compute_distance_trusted(a, b, self.cold.config.distance_metric)
            }
            _ => Err(VectorError::Index(
                "Mixed vector representations are not supported".into(),
            )),
        }
    }

    pub(super) fn resolve_dist(
        &self,
        idx: usize,
        query: &[f32],
        ctx: &SearchContext,
    ) -> Result<f32> {
        let base_batch_idx = ctx.nodes.len();
        if idx >= base_batch_idx {
            let prepared_offset = idx - base_batch_idx;
            if let Some(prepared) = ctx.prior_prepared.get(prepared_offset) {
                return self.compute_distance_with_data(query, &prepared.vector_data);
            }
        }
        if let Some(node) = ctx.nodes.get(idx) {
            return self.compute_distance_with_data(query, &node.vector);
        }
        Ok(f32::MAX)
    }

    #[cfg(any(test, feature = "adaptive-ef"))]
    pub(super) fn resolve_doc_id(&self, idx: usize, ctx: &SearchContext) -> Result<ChunkSlot> {
        let base_batch_idx = ctx.nodes.len();
        if idx >= base_batch_idx {
            let prepared_offset = idx - base_batch_idx;
            if let Some(prepared) = ctx.prior_prepared.get(prepared_offset) {
                return Ok(prepared.doc_id);
            }
        }
        if let Some(node) = ctx.nodes.get(idx) {
            return Ok(node.doc_id);
        }
        Err(VectorError::Index(format!(
            "Node doc_id not found for index {idx}"
        )))
    }

    /// Vektor des Knotens `idx`, geliehen: Die Nachbarauswahl ruft das je Paar auf, eine
    /// Kopie (samt `Zeroize` beim Verwerfen) kostete den größten Teil der Aufbauzeit.
    fn resolve_vector_data_with_batch<'a>(
        &self,
        idx: usize,
        ctx: &SearchContext<'a>,
        pending_idx: usize,
        pending_vector: &'a VectorData,
        prior_prepared: &'a [PreparedInsert],
    ) -> Result<Cow<'a, VectorData>> {
        if idx == pending_idx {
            return Ok(Cow::Borrowed(pending_vector));
        }

        let base_batch_idx = ctx.nodes.len();

        if idx >= base_batch_idx {
            let prepared_offset = idx - base_batch_idx;
            if let Some(prepared) = prior_prepared.get(prepared_offset) {
                return Ok(Cow::Borrowed(&prepared.vector_data));
            }
        }

        ctx.nodes
            .get(idx)
            .map(|n| Cow::Borrowed(&n.vector))
            .ok_or_else(|| {
                VectorError::Index(format!(
                    "Invalid node index {idx} in resolve_vector_data_with_batch"
                ))
            })
    }

    pub(super) fn compute_symmetric_distance_hybrid_with_batch(
        &self,
        idx_a: usize,
        idx_b: usize,
        ctx: &SearchContext,
        pending_idx: usize,
        pending_vector: &VectorData,
        prior_prepared: &[PreparedInsert],
    ) -> Result<f32> {
        let data_a = self.resolve_vector_data_with_batch(
            idx_a,
            ctx,
            pending_idx,
            pending_vector,
            prior_prepared,
        )?;
        let data_b = self.resolve_vector_data_with_batch(
            idx_b,
            ctx,
            pending_idx,
            pending_vector,
            prior_prepared,
        )?;
        self.compute_symmetric_distance(&data_a, &data_b)
    }

    pub(super) fn select_neighbors_heuristic_with_batch(
        &self,
        ctx: &SearchContext,
        candidates: &[Candidate],
        m: usize,
        pending_idx: usize,
        pending_vector: &VectorData,
        prior_prepared: &[PreparedInsert],
    ) -> Result<Vec<u32>> {
        if candidates.is_empty() {
            return Ok(Vec::new());
        }
        if candidates.len() <= m {
            return candidates
                .iter()
                .map(|c| crate::casting::to_u32(c.index))
                .collect();
        }

        let mut result: Vec<Candidate> = Vec::with_capacity(m);
        let mut sorted_cands = candidates.to_vec();
        sorted_cands.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)
                .then_with(|| a.index.cmp(&b.index))
        });

        for closest in sorted_cands {
            if result.len() >= m {
                break;
            }
            let mut keep = true;
            for selected in &result {
                let dist_between = self.compute_symmetric_distance_hybrid_with_batch(
                    closest.index,
                    selected.index,
                    ctx,
                    pending_idx,
                    pending_vector,
                    prior_prepared,
                )?;

                if closest.distance > dist_between {
                    keep = false;
                    break;
                }
            }
            if keep {
                result.push(closest);
            }
        }

        let min_neighbors = m / 2;
        if result.len() < min_neighbors && candidates.len() >= min_neighbors {
            let mut fallback = result;
            let mut sorted_fallback = candidates.to_vec();
            sorted_fallback.sort_by(|a, b| {
                a.distance
                    .total_cmp(&b.distance)
                    .then_with(|| a.index.cmp(&b.index))
            });

            for cand in sorted_fallback {
                if (fallback.len() >= m
                    || (fallback.len() >= min_neighbors && !fallback.is_empty()))
                    && fallback.len() >= min_neighbors
                {
                    break;
                }
                if !fallback.iter().any(|c| c.index == cand.index) {
                    fallback.push(cand);
                }
            }
            return fallback
                .iter()
                .map(|c| crate::casting::to_u32(c.index))
                .collect();
        }

        result
            .iter()
            .map(|c| crate::casting::to_u32(c.index))
            .collect()
    }
}
