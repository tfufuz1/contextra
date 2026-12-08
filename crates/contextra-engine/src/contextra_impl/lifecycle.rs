//! # Modul: lifecycle.rs
//!
//! **Zweck:** Start-, Shutdown- und Wiederherstellungsroutinen der Engine.
//!
//! **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3).
//! Eingehaltene Invarianten: Fail-Closed bei Fehlern, ACID/SSI-Transaktionsgarantien.

use crate::*;
use contextra_store::LsmStorage;
use contextra_types::{Result, TxId};
use std::path::Path;
use std::sync::Arc;

impl Contextra {
    /// Opens or creates a `Contextra` instance at `path` with default configuration.
    #[tracing::instrument(level = "trace", skip(path))]
    pub async fn open(path: impl AsRef<Path>) -> Result<Self> {
        let config = ContextraConfig::default();
        Self::open_with_config(path, config).await
    }

    /// Opens or creates a `Contextra` instance at `path` with explicit `config`.
    #[tracing::instrument(level = "trace", skip(path, config))]
    pub async fn open_with_config(path: impl AsRef<Path>, config: ContextraConfig) -> Result<Self> {
        Self::open_inner(path, config, false).await
    }

    /// Öffnet ohne Embedder (`D-48`, degradierter Betrieb): Eine gespeicherte Dimension wird
    /// übernommen; fehlt sie, wird keine festgeschrieben. In diesem Modus nur
    /// `Collection::insert_pending` verwenden.
    pub async fn open_text_only(path: impl AsRef<Path>, config: ContextraConfig) -> Result<Self> {
        Self::open_inner(path, config, true).await
    }

    async fn open_inner(
        path: impl AsRef<Path>,
        mut config: ContextraConfig,
        provisional_dimension: bool,
    ) -> Result<Self> {
        if config.dimension == 0 {
            return Err(contextra_types::ContextraError::invalid_input(
                "dimension must be > 0",
            ));
        }
        if config.dimension > 65536 {
            return Err(contextra_types::ContextraError::invalid_input(
                "dimension exceeds maximum",
            ));
        }

        let lsm_config = contextra_store::LsmConfig {
            path: path.as_ref().to_path_buf(),
            encryption_passphrase: config.encryption_passphrase.clone(),
            max_ram_mb: config.max_ram_mb,
            durability_mode: config.durability_mode,
            memtable_size_limit: config.memtable_size_limit,
            ..Default::default()
        };

        let storage = Arc::new(LsmStorage::new(lsm_config).await?);
        if !storage.supports_ssi_tracking() {
            tracing::warn!(
                "Storage engine does not support SSI tracking; serializable isolation may be degraded"
            );
        }
        let last_tx = storage.last_tx_id().await?.inner();
        let next_tx = Arc::new(AtomicU64::new(last_tx + 1));

        let dim_key = b"__meta:dimension";
        // SSI: nicht tx-gebunden
        if let Some(stored_dim_bytes) = storage.get(dim_key).await? {
            if let Ok(s) = std::str::from_utf8(&stored_dim_bytes) {
                if let Ok(stored_dim) = s.parse::<usize>() {
                    if provisional_dimension {
                        config.dimension = stored_dim;
                    }
                    if stored_dim != config.dimension {
                        return Err(contextra_types::ContextraError::invalid_input(format!(
                            "Dimension mismatch: DB wurde mit dim={} erstellt, \
                             Config fordert dim={}. \
                             Passe ContextraConfig::dimension an oder nutze eine neue DB.",
                            stored_dim, config.dimension
                        )));
                    }
                }
            }
        } else if !provisional_dimension {
            let tx = TxId::new(0);
            storage
                .put(tx, dim_key, config.dimension.to_string().as_bytes())
                .await?;
            storage.commit(tx).await?;
        }

        let cancel_token = tokio_util::sync::CancellationToken::new();
        let task_tracker = tokio_util::task::TaskTracker::new();

        let orphan_path = config
            .orphan_registry_path
            .clone()
            .unwrap_or_else(|| path.as_ref().join(".orphan_registry.json"));
        let orphan_registry = Arc::new(contextra_checkpoint::InstanceOrphanRegistry::new(
            &orphan_path,
        ));

        let metrics_sink: Arc<dyn contextra_ports::MetricsSink> = config
            .metrics_sink
            .clone()
            .unwrap_or_else(|| Arc::new(contextra_ports::NoopMetricsSink));

        // Durable erasure chain: open jobs get RAM masking before any traffic (§11).
        let erasure = crate::erasure::ErasureRuntime::start(
            &storage,
            crate::erasure::LayerRegistry::default(),
            config.erasure.clone(),
            None,
            cancel_token.clone(),
            &task_tracker,
        )
        .await;

        let db = Self {
            storage,
            next_tx,
            dimension: config.dimension,
            config: config.clone(),
            expiry_reaper_interval: config.expiry_reaper_interval,
            community_detection_threshold: config.community_detection.auto_trigger_threshold,
            collections: tokio::sync::RwLock::new(ahash::AHashMap::new()),
            tenant_collections: tokio::sync::RwLock::new(ahash::AHashMap::new()),
            cancel_token: cancel_token.clone(),
            task_tracker: task_tracker.clone(),
            embedder: parking_lot::RwLock::new(None),
            orphan_registry,
            router: parking_lot::RwLock::new(None),
            calibrator: parking_lot::RwLock::new(None),
            metrics_sink: parking_lot::RwLock::new(metrics_sink),
            erasure,
        };

        db.initialize_collections().await?;


        db.init_embedding_backend(&config.embedding_backend).await?;

        if config.tenant_policy != TenantPolicy::Required {
            let default_col = db.collection("default").await?;

            if config.consolidation_enabled {
                if let Some(launcher) = config.consolidation_launcher.as_ref() {
                    let handle = launcher(
                        default_col,
                        config.consolidation_interval,
                        config.max_llm_calls_per_cycle,
                        cancel_token.clone(),
                    );
                    task_tracker.spawn(async move {
                        if let Err(e) = handle.await {
                            tracing::warn!(error = %e, "ConsolidationEngine task failed or was cancelled");
                        }
                    });
                }
            }
        }

        Ok(db)
    }

    async fn init_embedding_backend(&self, backend: &EmbeddingBackend) -> Result<()> {
        match backend {
            EmbeddingBackend::Onnx {
                model_name,
                cache_dir,
            } => {
                let _ = (model_name, cache_dir);
                tracing::debug!(
                    "EmbeddingBackend::Onnx requested, but ONNX inference crate has been removed from this build."
                );
            }
            EmbeddingBackend::None => {}
        }
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    async fn initialize_collections(&self) -> Result<()> {
        if self.config.tenant_policy == TenantPolicy::Required {
            return Ok(());
        }
        let col_idx_prefix = b"__col_idx:\x00";
        // SSI: nicht tx-gebunden
        let entries = self.storage.scan_prefix(col_idx_prefix).await?;
        for (k, _) in entries {
            let Some(name_bytes) = k.strip_prefix(col_idx_prefix.as_slice()) else {
                continue;
            };
            if let Ok(name) = String::from_utf8(name_bytes.to_vec()) {
                let _ = self.collection(&name).await?;
            }
        }
        Ok(())
    }

    #[tracing::instrument(level = "trace", skip(self))]
    // ANCHOR[contextra-engine:LFC-002]
    /// Signalisiert den Shutdown aller Hintergrunddienste.
    pub fn shutdown(&self) {
        self.cancel_token.cancel();
    }

    // ANCHOR[contextra-engine:LFC-003]
    /// Wartet asynchron auf den geordneten Stopp aller Worker.
    pub async fn wait_shutdown(&self) {
        // Erasure first: stop the worker, accept no new jobs; progress is durable.
        self.erasure.stop().await;
        self.shutdown();
        self.task_tracker.close();
        self.task_tracker.wait().await;
        self.collections.write().await.clear();
        self.tenant_collections.write().await.clear();
    }
}

impl Drop for Contextra {
    fn drop(&mut self) {
        self.cancel_token.cancel();
    }
}

impl Contextra {
    // ANCHOR[contextra-engine:CLO-479]
    /// Dokumentation für `close` im Rahmen der Transaktions- und Facade-Orchestrierung.
    #[tracing::instrument(level = "trace", skip(self))]
    pub async fn close(self) -> Result<()> {
        self.wait_shutdown().await;
        self.flush().await?;
        self.storage.close().await?;
        Ok(())
    }

    // ANCHOR[contextra-engine:WIT-487]
    /// Dokumentation für `with_embedder` im Rahmen der Transaktions- und Facade-Orchestrierung.
    #[tracing::instrument(level = "trace", skip(self, embedder))]
    pub async fn with_embedder(self, embedder: Arc<dyn TextEmbeddingEngine>) -> Self {
        {
            let mut guard = self.embedder.write();
            *guard = Some(Arc::clone(&embedder));
        }
        let cols = self.collections.read().await;
        if let Some(col) = cols.get("default") {
            *col.embedder.write() = Some(embedder);
        }
        drop(cols);

        self
    }

    // ANCHOR[contextra-engine:SET-502]
    /// Dokumentation für `set_embedder` im Rahmen der Transaktions- und Facade-Orchestrierung.
    #[tracing::instrument(level = "trace", skip(self, embedder))]
    pub async fn set_embedder(&self, embedder: Arc<dyn TextEmbeddingEngine>) -> Result<()> {
        {
            let mut guard = self.embedder.write();
            *guard = Some(Arc::clone(&embedder));
        }
        let collections_read = self.collections.read().await;
        if let Some(col) = collections_read.get("default") {
            let mut guard = col.embedder.write();
            *guard = Some(embedder);
        }
        Ok(())
    }
}

#[cfg(test)]
mod consolidation_launcher_tests {
    use crate::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_instance_bound_consolidation_launchers_isolation() -> contextra_types::Result<()>
    {
        let dir1 = tempdir().unwrap();
        let dir2 = tempdir().unwrap();

        let counter1 = Arc::new(AtomicU32::new(0));
        let counter2 = Arc::new(AtomicU32::new(0));

        let c1 = Arc::clone(&counter1);
        let launcher1: ConsolidationLauncher =
            Arc::new(move |_col, _interval, _max_llm, _cancel| {
                c1.fetch_add(1, Ordering::SeqCst);
                tokio::spawn(async {})
            });

        let c2 = Arc::clone(&counter2);
        let launcher2: ConsolidationLauncher =
            Arc::new(move |_col, _interval, _max_llm, _cancel| {
                c2.fetch_add(10, Ordering::SeqCst);
                tokio::spawn(async {})
            });

        let config1 = ContextraConfig::default().with_consolidation_launcher(launcher1);
        let config2 = ContextraConfig::default().with_consolidation_launcher(launcher2);

        let db1 = Contextra::open_with_config(dir1.path(), config1).await?;
        let db2 = Contextra::open_with_config(dir2.path(), config2).await?;

        assert_eq!(counter1.load(Ordering::SeqCst), 1);
        assert_eq!(counter2.load(Ordering::SeqCst), 10);

        db1.close().await?;
        db2.close().await?;

        Ok(())
    }

    #[tokio::test]
    async fn test_without_consolidation_launcher_initializes_cleanly() -> contextra_types::Result<()>
    {
        let dir = tempdir().unwrap();
        let config = ContextraConfig::default(); // no launcher set

        let db = Contextra::open_with_config(dir.path(), config).await?;
        db.close().await?;

        Ok(())
    }

    #[tokio::test]
    async fn test_custom_lsm_configuration_passthrough() -> contextra_types::Result<()> {
        let dir = tempdir().unwrap();
        let config = ContextraConfig {
            max_ram_mb: 512,
            durability_mode: DurabilityMode::MemoryOnly,
            memtable_size_limit: 32 * 1024 * 1024,
            ..Default::default()
        };

        let db = Contextra::open_with_config(dir.path(), config).await?;
        db.close().await?;

        Ok(())
    }
}
