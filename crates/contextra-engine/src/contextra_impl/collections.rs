//! # Modul: collections.rs
//!
//! **Zweck:** Lifecycle-Verwaltung von Collections (Erstellen, Öffnen, Schließen, Löschen).
//!
//! **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3).
//! Eingehaltene Invarianten: Fail-Closed bei Fehlern, ACID/SSI-Transaktionsgarantien.

use crate::*;
use contextra_store::LsmStorage;
use contextra_types::{Result, TxId};
use contextra_vector::HnswConfig;
use std::sync::atomic::Ordering;
use std::sync::Arc;

impl Contextra {
    fn has_open_collection_or_tenant_erasure(&self, tenant: TenantId, name: &str) -> bool {
        use contextra_ports::erasure::DocScope;
        use contextra_types::ErasureState;
        self.erasure
            .inner()
            .kernel
            .open_jobs()
            .into_iter()
            .any(|job| {
                !matches!(job.state, ErasureState::Completed)
                    && job.scope.docs.iter().any(|scope| match scope {
                        DocScope::Tenant { tenant: t } => *t == tenant,
                        DocScope::Collection {
                            tenant: t,
                            collection,
                        } => *t == tenant && collection == name,
                        DocScope::Set { .. } => false,
                    })
            })
    }

    fn register_collection_erasure_layers<S: contextra_ports::StorageEngine + 'static>(
        &self,
        tenant: TenantId,
        name: &str,
        tenanted: bool,
        col: &Collection<S, HnswIndex>,
    ) {
        use crate::erasure::{EngineTextTxSource, LayerOrder, LayerRegistry};
        let (vec_index, text_index, graph_index) = col.erasure_parts();
        let tx_source = Arc::new(EngineTextTxSource::new(
            Arc::clone(&self.storage),
            Arc::clone(&self.next_tx),
            tenant,
            name,
            tenanted,
        ));
        let text_layer: Arc<dyn contextra_ports::ErasureLayer> =
            Arc::new(contextra_text::TextErasure::new(
                Arc::new(text_index),
                tx_source,
                contextra_text::TextErasureConfig::default(),
                self.erasure.inner().kernel.gate(),
            ));
        let graph_layer: Arc<dyn contextra_ports::ErasureLayer> =
            Arc::new(contextra_graph::GraphErasure::new(graph_index));
        let vec_layer: Arc<dyn contextra_ports::ErasureLayer> =
            Arc::new(contextra_vector::HnswErasure::new(vec_index));

        let key = LayerRegistry::collection_key(tenant, name);
        let mut reg = self.erasure.inner().registry.write();
        reg.register(LayerOrder::Text, key.clone(), text_layer);
        reg.register(LayerOrder::Graph, key.clone(), graph_layer);
        reg.register(LayerOrder::Vector, key, vec_layer);
    }
    // ANCHOR[contextra-engine:COL-001]
    /// Liefert oder initialisiert eine Collection für einen Mandanten.
    pub async fn collection_for_tenant(
        &self,
        name: &str,
        tenant_id: TenantId,
    ) -> Result<Arc<Collection<contextra_store::tenant_codec::TenantScopedStorage<Arc<LsmStorage>>>>>
    {
        self.collection_with_language_and_tenant(name, Language::English, tenant_id)
            .await
    }

    // ANCHOR[contextra-engine:COL-002]
    /// Öffnet oder erstellt eine Collection mit Sprachkonfiguration für einen Mandanten.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn collection_with_language_and_tenant(
        &self,
        name: &str,
        language: Language,
        tenant_id: TenantId,
    ) -> Result<Arc<Collection<contextra_store::tenant_codec::TenantScopedStorage<Arc<LsmStorage>>>>>
    {
        if name.len() > 64 {
            return Err(contextra_types::ContextraError::invalid_input(
                "Collection name too long (max 64)",
            ));
        }
        if !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(contextra_types::ContextraError::invalid_input(
                "Invalid characters in collection name",
            ));
        }

        if self.has_open_collection_or_tenant_erasure(tenant_id, name) {
            return Err(contextra_types::ContextraError::Erased);
        }

        let cache_key = (tenant_id, name.to_string());

        let read_guard = self.tenant_collections.read().await;
        if let Some(col) = read_guard.get(&cache_key) {
            return Ok(Arc::clone(col));
        }
        drop(read_guard);

        let tenant_storage = Arc::new(contextra_store::tenant_codec::TenantScopedStorage::new(
            self.storage.clone(),
            tenant_id,
        ));

        let hnsw_config = HnswConfig {
            dimension: self.dimension,
            ..Default::default()
        };
        let index = Arc::new(HnswIndex::try_new(hnsw_config)?);

        let mut graph =
            contextra_graph::CsrGraph::load_from_storage(tenant_storage.as_ref()).await?;
        graph.set_storage(tenant_storage.clone());
        let graph_index = Arc::new(graph);

        let mut col = Collection::new(
            name.to_string(),
            tenant_storage.clone(),
            index,
            graph_index,
            Arc::clone(&self.next_tx),
            self.dimension,
            language,
        );
        col.set_community_detection_trigger_threshold(self.community_detection_threshold);
        col.set_metrics_sink(self.metrics_sink.read().clone());

        if let Some(emb) = self.embedder.read().as_ref() {
            col = col.with_embedder(Arc::clone(emb));
        }

        if name != "default" {
            let col_idx_key = [b"__col_idx:\x00", name.as_bytes()].concat();
            let tx = self.allocate_tx()?;
            tenant_storage.put(tx, &col_idx_key, b"{}").await?;
            tenant_storage.commit(tx).await?;
        }

        col.load_index().await?;
        col.load_text_stats().await?;
        col.migrate_doc_keys_v1().await?;
        col.backfill_superseded_index().await?;

        let col_arc = Arc::new(col);

        let mut write_guard = self.tenant_collections.write().await;
        if let Some(existing) = write_guard.get(&cache_key) {
            return Ok(Arc::clone(existing));
        }
        self.register_collection_erasure_layers(tenant_id, name, true, &col_arc);
        write_guard.insert(cache_key, Arc::clone(&col_arc));

        let worker_handle = background_workers::start_expiry_cleanup_worker(
            Arc::clone(&col_arc),
            self.expiry_reaper_interval,
            self.cancel_token.clone(),
        );
        self.task_tracker.spawn(async move {
            if let Err(e) = worker_handle.await {
                tracing::warn!(error = %e, "Expiry cleanup worker task failed or was cancelled");
            }
        });

        Ok(col_arc)
    }

    /// Retrieves or creates an un-tenanted [`Collection`] handle (Admin / Single-Tenant path).
    ///
    /// # Errors
    ///
    /// Returns [`ContextraError::InvalidInput`] if [`TenantPolicy::Required`] is configured.
    pub async fn collection(&self, name: &str) -> Result<Arc<Collection<LsmStorage>>> {
        self.collection_with_language(name, Language::English).await
    }

    /// Retrieves or creates an un-tenanted [`Collection`] handle with specified language (Admin / Single-Tenant path).
    ///
    /// # Errors
    ///
    /// Returns [`ContextraError::InvalidInput`] if [`TenantPolicy::Required`] is configured.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn collection_with_language(
        &self,
        name: &str,
        language: Language,
    ) -> Result<Arc<Collection<LsmStorage>>> {
        if self.config.tenant_policy == TenantPolicy::Required {
            return Err(contextra_types::ContextraError::invalid_input(
                "Non-tenant collection access is forbidden when TenantPolicy::Required is active. Use collection_for_tenant instead.",
            ));
        }

        if name.len() > 64 {
            return Err(contextra_types::ContextraError::invalid_input(
                "Collection name too long (max 64)",
            ));
        }
        if !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            return Err(contextra_types::ContextraError::invalid_input(
                "Invalid characters in collection name",
            ));
        }

        if self.has_open_collection_or_tenant_erasure(TenantId::SYSTEM, name) {
            return Err(contextra_types::ContextraError::Erased);
        }

        let read_guard = self.collections.read().await;
        if let Some(col) = read_guard.get(name) {
            return Ok(Arc::clone(col));
        }
        drop(read_guard);

        let mut write_guard = self.collections.write().await;
        if let Some(col) = write_guard.get(name) {
            return Ok(Arc::clone(col));
        }

        let hnsw_config = HnswConfig {
            dimension: self.dimension,
            ..Default::default()
        };
        let index = Arc::new(HnswIndex::try_new(hnsw_config)?);

        let mut graph = contextra_graph::CsrGraph::load_from_storage(self.storage.as_ref()).await?;
        graph.set_storage(self.storage.clone());
        let graph_index = Arc::new(graph);

        let mut col = Collection::new(
            name.to_string(),
            Arc::clone(&self.storage),
            index,
            graph_index,
            Arc::clone(&self.next_tx),
            self.dimension,
            language,
        );
        col.set_community_detection_trigger_threshold(self.community_detection_threshold);
        col.set_metrics_sink(self.metrics_sink.read().clone());

        if let Some(emb) = self.embedder.read().as_ref() {
            col = col.with_embedder(Arc::clone(emb));
        }

        if name != "default" {
            let col_idx_key = [b"__col_idx:\x00", name.as_bytes()].concat();
            let tx = self.allocate_tx()?;
            self.storage.put(tx, &col_idx_key, b"{}").await?;
            self.storage.commit(tx).await?;
        }

        col.load_index().await?;
        col.load_text_stats().await?;
        col.migrate_doc_keys_v1().await?;
        col.backfill_superseded_index().await?;

        let col_arc = Arc::new(col);
        self.register_collection_erasure_layers(TenantId::SYSTEM, name, false, &col_arc);
        write_guard.insert(name.to_string(), Arc::clone(&col_arc));

        let worker_handle = background_workers::start_expiry_cleanup_worker(
            Arc::clone(&col_arc),
            self.expiry_reaper_interval,
            self.cancel_token.clone(),
        );
        self.task_tracker.spawn(async move {
            if let Err(e) = worker_handle.await {
                tracing::warn!(error = %e, "Expiry cleanup worker task failed or was cancelled");
            }
        });

        Ok(col_arc)
    }

    // ANCHOR[contextra-engine:ALL-228]
    /// Dokumentation für `allocate_tx` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub fn allocate_tx(&self) -> Result<TxId> {
        let id = self.next_tx.fetch_add(1, Ordering::SeqCst);
        if id > TxId::MAX_COLLECTION_SEQUENCE {
            return Err(contextra_types::ContextraError::Transaction(
                "TxId counter exhausted: MAX_COLLECTION_SEQUENCE range exceeded. Collection must be recreated.".into(),
            ));
        }
        Ok(TxId::new(id))
    }

    // ANCHOR[contextra-engine:LIS-239]
    /// Dokumentation für `list_collections` im Rahmen der Transaktions- und Facade-Orchestrierung.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn list_collections(&self) -> Result<Vec<String>> {
        let col_idx_prefix = b"__col_idx:\x00";
        let entries = self.storage.scan_prefix(col_idx_prefix).await?;

        let mut names = std::collections::BTreeSet::new();
        names.insert("default".to_string());

        for (k, _) in entries {
            let Some(name_bytes) = k.strip_prefix(col_idx_prefix.as_slice()) else {
                continue;
            };
            if let Ok(name) = String::from_utf8(name_bytes.to_vec()) {
                names.insert(name);
            }
        }

        let guard = self.collections.read().await;
        for name in guard.keys() {
            names.insert(name.clone());
        }

        let mut sorted_names: Vec<String> = names.into_iter().collect();
        sorted_names.sort();
        Ok(sorted_names)
    }

    // ANCHOR[contextra-engine:LIS-264]
    /// Dokumentation für `list_collections_for_tenant` im Rahmen der Transaktions- und Facade-Orchestrierung.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn list_collections_for_tenant(&self, tenant_id: TenantId) -> Result<Vec<String>> {
        let tenant_storage = contextra_store::tenant_codec::TenantScopedStorage::new(
            self.storage.clone(),
            tenant_id,
        );
        let col_idx_prefix = b"__col_idx:\x00";
        let entries = tenant_storage.scan_prefix(col_idx_prefix).await?;

        let mut names = std::collections::BTreeSet::new();
        names.insert("default".to_string());

        for (k, _) in entries {
            let Some(name_bytes) = k.strip_prefix(col_idx_prefix.as_slice()) else {
                continue;
            };
            if let Ok(name) = String::from_utf8(name_bytes.to_vec()) {
                names.insert(name);
            }
        }

        let mut sorted_names: Vec<String> = names.into_iter().collect();
        sorted_names.sort();
        Ok(sorted_names)
    }

    // ANCHOR[contextra-engine:DRO-288]
    /// Dokumentation für `drop_collection` im Rahmen der Transaktions- und Facade-Orchestrierung.
    /// Führt die rein mechanische Löschung einer Collection und ihrer Daten durch.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn drop_collection(&self, name: &str, tenant_id: TenantId) -> Result<()> {
        self.drop_collection_with_erasure(name, tenant_id)
            .await
            .map(|_| ())
    }

    /// Drops a collection through the durable erasure pipeline and returns its G1 handle.
    pub async fn drop_collection_with_erasure(
        &self,
        name: &str,
        tenant_id: TenantId,
    ) -> Result<crate::erasure::EraseHandle> {
        use crate::erasure::{EraseOptions, LayerRegistry};
        use contextra_types::{AwaitLevel, EraseTarget, ErasureReason};

        if self.has_open_collection_or_tenant_erasure(tenant_id, name) {
            return Err(contextra_types::ContextraError::Erased);
        }

        let cache_key = (tenant_id, name.to_string());

        // 1. Collection laden (nur zur Validierung; `default` wird abgewiesen).
        let col = {
            let guard = self.tenant_collections.read().await;
            guard.get(&cache_key).cloned()
        };
        let _col = match col {
            Some(c) => c,
            None => self.collection_for_tenant(name, tenant_id).await?,
        };
        // Durable Löschkette: G1 synchron, G3 im Hintergrund (K-44: HNSW, Graph,
        //    Checkpoints und `__col_idx` werden von der Kette bereinigt).
        let handle = self
            .erase(
                EraseTarget::Collection {
                    tenant: tenant_id,
                    collection: name.to_string(),
                },
                EraseOptions {
                    reason: ErasureReason::OperatorAction,
                    await_level: AwaitLevel::Gated,
                    policy: None,
                },
            )
            .await?;

        // 3. Erst nach `Gated` aus den Caches nehmen, damit kein Schreibzugriff durchkommt.
        self.tenant_collections.write().await.remove(&cache_key);

        // 4. Layer-Registrierung erst nach `Completed` entfernen (G3 braucht die Layer noch).
        let rt = std::sync::Arc::clone(self.erasure.inner());
        let reg_key = LayerRegistry::collection_key(tenant_id, name);
        let id = handle.id;
        self.task_tracker.spawn(async move {
            if rt.wait_completed(id).await.is_ok() {
                rt.registry.write().remove_collection(&reg_key);
            }
        });

        Ok(handle)
    }
}
