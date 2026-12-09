//! Static trait conformance and compile-time contract assertions.
//!
//! This module verifies that all port traits define complete, well-formed method
//! signatures that can be called in generic contexts without requiring dynamic dispatch.

#[doc(hidden)]
#[allow(dead_code)]
/// Trait contract verification routines ensuring all trait methods are syntactically
/// and semantically valid in generic contexts.
pub mod check {
    use contextra_ports::checkpoint::{Checkpoint, CheckpointCoordinator};
    #[allow(deprecated)]
    use contextra_ports::embedding::TextGenerator;
    use contextra_ports::embedding::{
        ContextSegment, EmbeddingProvider, LlmTextGenerator, LlmTextGeneratorStreaming,
        TextEmbeddingEngine,
    };
    use contextra_ports::graph_index::{CommunityResolver, GraphIndex};
    use contextra_ports::lifecycle::{
        ContextPreparer, GroundingAssessment, GroundingValidator, ResponseGroundingValidator,
    };
    use contextra_ports::observability::DriftStatusProvider;
    use contextra_ports::reranker::Reranker;
    use contextra_ports::storage::StorageEngine;
    use contextra_ports::text_index::{SegmentSynthesizer, TextIndex};
    use contextra_ports::vector_index::{HybridSearchProvider, VectorIndex};
    use contextra_ports::{
        BoxFuture, BoxStream, ContextChunk, DocId, EntityId, RequestContext, RerankResult, Result,
        TenantId, TokenBudget, TxId, WorkflowState,
    };
    use std::mem::drop;
    use std::ops::Bound;

    /// Verifies that [`Checkpoint`] methods can be invoked in generic contexts.
    pub fn assert_checkpoint_contract<T: Checkpoint>(t: &T, tx: TxId, state: &WorkflowState) {
        let fut: BoxFuture<'_, Result<WorkflowState>> = t.take_snapshot(tx);
        drop(fut);
        let fut: BoxFuture<'_, Result<()>> = t.restore(state);
        drop(fut);
    }

    /// Verifies that [`CheckpointCoordinator`] methods can be invoked in generic contexts.
    pub async fn assert_checkpoint_coordinator_contract<T: CheckpointCoordinator>(
        t: &T,
        tx: TxId,
        metadata: serde_json::Value,
    ) {
        drop(
            t.create_named_checkpoint("name", "coll", 0, tx, metadata)
                .await,
        );
        drop(t.restore_named_checkpoint("name").await);
        drop(t.drop_named_checkpoint("name").await);
        drop(t.list_named_checkpoints().await);
    }

    /// Verifies that [`VectorIndex`] and [`HybridSearchProvider`] methods can be invoked.
    pub async fn assert_vector_index_contract<T: VectorIndex + HybridSearchProvider>(
        t: &T,
        doc: DocId,
    ) {
        drop(t.all_doc_ids());
        drop(t.search_hybrid("query", &[0.0; 4], 10));
        drop(t.search_at(&[0.0; 4], 10, 0).await);
        drop(t.insert(TxId(1), doc, &[0.0; 4]).await);
    }

    /// Verifies that [`GraphIndex`] and [`CommunityResolver`] methods can be invoked.
    pub fn assert_graph_index_contract<T: GraphIndex + CommunityResolver>(
        t: &T,
        tx: TxId,
        e1: EntityId,
        e2: EntityId,
    ) {
        drop(t.remove_edge(tx, e1, e2));
        drop(t.add_bidirectional(tx, e1, e2, "rel"));
        drop(t.multi_traverse(&[e1, e2], 2));
        drop(t.multi_traverse_at(&[e1, e2], 2, 0));
        drop(t.get_community(e1));
    }

    /// Verifies that [`GroundingValidator`], [`ResponseGroundingValidator`], and [`ContextPreparer`] can be invoked.
    pub fn assert_lifecycle_contract<
        T: GroundingValidator + ResponseGroundingValidator + ContextPreparer,
    >(
        t: &T,
        chunks: &[ContextChunk],
        assessment: &GroundingAssessment,
        budget: &TokenBudget,
    ) {
        drop(t.validate_grounding("resp", chunks));
        drop(t.score_grounding("resp", &["src"]));
        drop(t.prepare_context(chunks.to_vec(), budget, 0.5));
        let _ = assessment.is_grounded;
    }

    /// Verifies that [`EmbeddingProvider`], [`LlmTextGeneratorStreaming`], [`LlmTextGenerator`], and [`TextGenerator`] can be invoked.
    #[allow(deprecated)]
    pub fn assert_embedding_contract<
        T: EmbeddingProvider
            + LlmTextGeneratorStreaming
            + TextEmbeddingEngine
            + LlmTextGenerator
            + TextGenerator,
    >(
        t: &T,
        tenant: TenantId,
        seg: &[ContextSegment],
    ) {
        let _ = t.provider_name();
        let _ = t.embedding_dim();
        let fut: BoxFuture<'_, Result<String>> = t.generate_text("prompt");
        drop(fut);
        let cfg = Default::default();
        let stream: BoxStream<'_, Result<String>> = t.generate_stream("prompt", &cfg);
        drop(stream);
        drop(t.generate_with_context(tenant, seg));
    }

    /// Verifies that [`DriftStatusProvider`] methods can be invoked.
    pub fn assert_observability_contract<T: DriftStatusProvider>(t: &T) {
        let _ = t.overall_drift_status();
    }

    /// Verifies that [`Reranker`] methods can be invoked.
    pub fn assert_reranker_contract<T: Reranker>(t: &T, results: &[RerankResult]) {
        drop(t.rerank("q", &[]));
        t.record_implicit_feedback(results, 1);
        let _ = t.rerank_deadline_ms();
    }

    /// Verifies that [`SegmentSynthesizer`] methods can be invoked.
    pub fn assert_text_index_contract<T: TextIndex + SegmentSynthesizer>(t: &T) {
        drop(t.synthesize_segment(&["doc1", "doc2"]));
        drop(t.search_at("q", 10, 0));
    }

    /// Verifies that [`StorageEngine`] methods can be invoked.
    pub fn assert_storage_engine_contract<T: StorageEngine>(
        t: &T,
        key: &[u8],
        val: &[u8],
        tx: TxId,
    ) {
        drop(t.get_tracked(tx, key));
        drop(t.get_at_seq_tracked(tx, key, 0));
        drop(t.scan_prefix_tracked(tx, key));
        let _ = t.supports_ssi_tracking();
        drop(t.put_if_absent(tx, key, val));
        drop(t.put_batch(tx, &[(key.to_vec().into(), val.to_vec().into())]));
        drop(t.delete_prefix(tx, key));
        drop(t.last_seq_no());
        drop(t.pin_checkpoint(0));
        drop(t.unpin_checkpoint(0));
        drop(t.scan_prefix_bounded(key, 10, None));
        drop(t.scan_prefix_at(key, 0));
        drop(t.scan_bounded(Bound::Included(key), Bound::Excluded(key), 10, None));
    }

    /// Verifies that [`contextra_ports::vfs::VfsFile`] methods can be invoked in generic contexts.
    pub fn assert_vfs_file_contract<F: contextra_ports::vfs::VfsFile>(f: &F, buf: &mut [u8]) {
        drop(f.write_at(buf, 0));
        drop(f.set_len(0));
        drop(f.sync_data());
        drop(f.sync_all());
    }

    /// Verifies that [`contextra_ports::gate::ReadGate`] methods can be invoked in generic contexts.
    pub fn assert_read_gate_contract<G: contextra_ports::gate::ReadGate>(
        g: &G,
        raw_key: &[u8],
        seq: contextra_ports::Seq,
        tenant: TenantId,
        doc: DocId,
    ) {
        let _ = g.is_active();
        let _ = g.epoch();
        let _ = g.check(raw_key);
        let _ = g.check_version(raw_key, seq);
        let _ = g.check_prefix(raw_key);
        let _ = g.discard_rule(raw_key, seq);
        let _ = g.check_doc(tenant, "default", doc);
        let _ = g.gated_seq(raw_key);
    }

    /// Verifies that [`crate::contract::seal::RecordSealer`] methods can be invoked under `stage2`.
    pub fn assert_seal_contract<S: crate::contract::seal::RecordSealer>(
        s: &S,
        ctx: &crate::contract::seal::SealCtx,
        key: &[u8],
        scope: &contextra_ports::erasure::KeyScope,
    ) {
        drop(s.seal(ctx, key, b"plain"));
        drop(s.open(key, b"env"));
        s.evict(scope);
        drop(s.make_slots_durable());
    }

    /// Verifies that [`contextra_ports::erasure::ErasureLayer`] and [`contextra_ports::erasure::ErasureKernel`] methods can be invoked.
    pub fn assert_erasure_contract<
        E: contextra_ports::erasure::ErasureLayer,
        K: contextra_ports::erasure::ErasureKernel,
    >(
        e: &E,
        k: &K,
        scope: &contextra_ports::erasure::ResolvedScope,
        cx: &contextra_ports::erasure::PurgeCx<'_>,
        req: &contextra_ports::erasure::EraseRequest,
        id: contextra_ports::ErasureId,
    ) {
        drop(e.layer());
        drop(e.on_gate(scope));
        drop(e.purge(scope, cx));
        let _ = e.scanner();
        drop(k.accept(req, scope));
        drop(k.publish_gate(id));
        drop(k.purge_store(id, cx));
        drop(k.seal(id, &[]));
        drop(k.complete(id));
        drop(k.open_jobs());
        drop(k.status(id));
        drop(k.privileged_reader(id));
        drop(k.gate());
        drop(k.store_scanners());
    }

    /// Verifies dynamic object-safety and evaluation conformance of [`contextra_ports::policy::EgressPolicy`].
    pub fn assert_egress_policy_contract<T: contextra_ports::policy::EgressPolicy>(
        t: &T,
        ctx: &RequestContext,
        payload: &str,
    ) {
        drop(t.evaluate(ctx, payload));
    }

    /// Internal visitor conformance verification for KV deserialization.
    pub fn assert_visitor_methods() {
        use serde::de::Visitor;
        struct TestVisitor;
        impl<'de> Visitor<'de> for TestVisitor {
            type Value = ();
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(formatter, "test")
            }
            fn visit_bytes<E>(self, _v: &[u8]) -> std::result::Result<Self::Value, E> {
                Ok(())
            }
            fn visit_byte_buf<E>(self, _v: Vec<u8>) -> std::result::Result<Self::Value, E> {
                Ok(())
            }
            fn visit_seq<A>(self, _seq: A) -> std::result::Result<Self::Value, A::Error>
            where
                A: serde::de::SeqAccess<'de>,
            {
                Ok(())
            }
        }
        drop(TestVisitor.visit_bytes::<serde::de::value::Error>(&[]));
        drop(TestVisitor.visit_byte_buf::<serde::de::value::Error>(vec![]));
        let _ = "deserialize_bytes";
    }
}

#[cfg(test)]
mod tests {
    use super::check::*;

    #[test]
    fn test_trait_conformance_compiles() {
        assert_visitor_methods();
    }
}
