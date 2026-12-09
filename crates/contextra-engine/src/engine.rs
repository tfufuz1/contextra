//! # Modul: engine
//!
//! **Zweck:** `Engine::open` / `Engine::close` — Komposition von `LsmStorage`,
//! `EngineApplier`, `ErasureGate` und `CollectionHandle` (`SPEC §4`, `AP-4`).

use std::collections::BTreeMap;
use std::sync::Arc;

use contextra_crypto::InstallKey;
use contextra_ports::{CommitOutcome, CommitRequest};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{
    CatalogColId, CollectionName, ContextraError, GenerationId, Result, TenantId,
};
use parking_lot::RwLock;

use crate::apply::EngineApplier;
use crate::collection::CollectionHandle;
use crate::erasure::{ErasureConfig, ErasureGate};

/// Konfiguration der `Engine`.
#[derive(Clone)]
pub struct EngineConfig {
    pub lsm: LsmConfig,
    pub erasure: ErasureConfig,
}

impl EngineConfig {
    /// Erzeugt eine `EngineConfig` mit dem angegebenen `LsmConfig`.
    pub fn new(lsm: LsmConfig) -> Self {
        Self {
            lsm,
            erasure: ErasureConfig::default(),
        }
    }
}

#[derive(Debug, Clone)]
struct CollectionMeta {
    col: CatalogColId,
    expected_dim: u32,
}

/// Zentrale Contextra-Engine (Ring 3, Klasse C).
pub struct Engine {
    storage: Arc<LsmStorage>,
    applier: Arc<EngineApplier>,
    erasure_gate: Arc<ErasureGate>,
    install_key: Arc<InstallKey>,
    collections: RwLock<BTreeMap<(TenantId, CollectionName), CollectionMeta>>,
}

impl Engine {
    /// Öffnet die Engine mit `LsmStorage::open_with_applier` und spielt vorhandene
    /// WAL-Frames deterministisch in den `EngineApplier` ein (`AP-3`, `AP-4`).
    pub async fn open(config: EngineConfig) -> Result<Self> {
        let vfs = contextra_store::io_seam::RealFs;
        let install_key = InstallKey::load_or_create(&vfs, &config.lsm.path).map_err(|e| {
            ContextraError::Internal(format!("install key load failed: {e}").into())
        })?;
        let install_key = Arc::new(install_key);

        let applier = Arc::new(EngineApplier::new());
        let storage = LsmStorage::open_with_applier(
            config.lsm,
            Arc::clone(&applier) as Arc<dyn contextra_ports::CommitApplier>,
        )
        .await?;
        let storage = Arc::new(storage);
        let erasure_gate = Arc::new(ErasureGate::new());

        Ok(Self {
            storage,
            applier,
            erasure_gate,
            install_key,
            collections: RwLock::new(BTreeMap::new()),
        })
    }

    /// Legt eine Collection über `CommitRequest::CreateCollection` an und liefert
    /// ein `CollectionHandle`.
    pub async fn create_collection(
        &self,
        tenant: TenantId,
        name: CollectionName,
        expected_dim: u32,
    ) -> Result<CollectionHandle> {
        let outcome = self
            .storage
            .submit_commit(CommitRequest::CreateCollection {
                tenant,
                name: name.clone(),
            })
            .await;
        let _receipt = match outcome {
            CommitOutcome::Committed(r) => r,
            CommitOutcome::Rejected(e) => return Err(e),
            CommitOutcome::DurabilityOutcomeUnknown { .. } => {
                return Err(ContextraError::Internal(
                    "DurabilityOutcomeUnknown during create_collection".into(),
                ));
            }
        };

        let col = {
            let guard = self.collections.read();
            let next_id = (guard.len() as u32).saturating_add(1);
            CatalogColId(next_id)
        };

        if expected_dim > 0 {
            let bind_outcome = self
                .storage
                .submit_commit(CommitRequest::BindFingerprint {
                    tenant,
                    col,
                    dim: expected_dim,
                    fingerprint_bytes: b"default-fp".as_slice().into(),
                })
                .await;
            match bind_outcome {
                CommitOutcome::Committed(_) => {}
                CommitOutcome::Rejected(e) => return Err(e),
                CommitOutcome::DurabilityOutcomeUnknown { .. } => {
                    return Err(ContextraError::Internal(
                        "DurabilityOutcomeUnknown during bind_fingerprint".into(),
                    ));
                }
            }
        }

        {
            let mut guard = self.collections.write();
            guard.insert((tenant, name.clone()), CollectionMeta { col, expected_dim });
        }

        // Sicherstellen, dass die View im Applier existiert.
        if self.applier.view(tenant, col).is_none() {
            let _ = self
                .applier
                .get_or_create_view(tenant, col, GenerationId(0));
        }

        Ok(CollectionHandle {
            tenant,
            col,
            name,
            expected_dim,
            storage: Arc::clone(&self.storage),
            applier: Arc::clone(&self.applier),
            erasure_gate: Arc::clone(&self.erasure_gate),
            install_key: Arc::clone(&self.install_key),
        })
    }

    /// Liefert ein `CollectionHandle` für eine bereits angelegte Collection.
    pub fn collection(&self, tenant: TenantId, name: &CollectionName) -> Result<CollectionHandle> {
        let meta = {
            let guard = self.collections.read();
            guard.get(&(tenant, name.clone())).cloned()
        };
        let Some(meta) = meta else {
            return Err(ContextraError::NotFound(
                format!("collection not found: {}", name.as_str()).into(),
            ));
        };

        Ok(CollectionHandle {
            tenant,
            col: meta.col,
            name: name.clone(),
            expected_dim: meta.expected_dim,
            storage: Arc::clone(&self.storage),
            applier: Arc::clone(&self.applier),
            erasure_gate: Arc::clone(&self.erasure_gate),
            install_key: Arc::clone(&self.install_key),
        })
    }

    /// Erzeugt ein `CollectionHandle` direkt über eine bekannte `(TenantId, CatalogColId)`
    /// (z. B. nach Neustart).
    pub fn collection_by_id(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        name: CollectionName,
        expected_dim: u32,
    ) -> CollectionHandle {
        if self.applier.view(tenant, col).is_none() {
            let _ = self
                .applier
                .get_or_create_view(tenant, col, GenerationId(0));
        }
        CollectionHandle {
            tenant,
            col,
            name,
            expected_dim,
            storage: Arc::clone(&self.storage),
            applier: Arc::clone(&self.applier),
            erasure_gate: Arc::clone(&self.erasure_gate),
            install_key: Arc::clone(&self.install_key),
        }
    }

    /// Liefert den zugrundeliegenden `EngineApplier`.
    pub fn applier(&self) -> &Arc<EngineApplier> {
        &self.applier
    }

    /// Liefert den zugrundeliegenden `LsmStorage`.
    pub fn storage(&self) -> &Arc<LsmStorage> {
        &self.storage
    }

    /// Liefert das `ErasureGate`.
    pub fn erasure_gate(&self) -> &Arc<ErasureGate> {
        &self.erasure_gate
    }

    /// Schließt die Engine sauber.
    pub async fn close(self) -> Result<()> {
        self.storage.close().await
    }
}
