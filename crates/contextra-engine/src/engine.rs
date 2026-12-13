//! # Modul: engine
//!
//! **Zweck:** `Engine::open` / `Engine::close` — Komposition von `LsmStorage`,
//! `EngineApplier`, `ErasureGate` und `CollectionHandle` (`SPEC §4`, `AP-4`).

use std::collections::BTreeMap;
use std::sync::Arc;

use bytes::Bytes;

use contextra_crypto::InstallKey;
use contextra_ports::CommitRequest;
use contextra_store::record::{
    catalog_key, decode_catalog_key, decode_manifest_key, decode_record_key, manifest_prefix,
    record_prefix, ChunkRecord, DocumentManifest,
};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{
    CatalogColId, CollectionName, ContextraError, GenerationId, Result, TenantId, TxId,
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

    /// Standardkonfiguration für das Datenverzeichnis `path`.
    ///
    /// Einstieg für die Fassade (`D-141`), die `contextra-store` nicht direkt kennt.
    pub fn at_path(path: impl Into<std::path::PathBuf>) -> Self {
        Self::new(LsmConfig {
            path: path.into(),
            ..LsmConfig::default()
        })
    }

    /// Aktiviert die Verschlüsselung im Ruhezustand mit der Passphrase.
    pub fn with_passphrase(mut self, passphrase: String) -> Self {
        self.lsm.encryption_passphrase =
            Some(Arc::new(contextra_crypto::SecretString::new(passphrase)));
        self
    }

    /// Setzt den Durability-Modus des WAL.
    pub fn with_durability(mut self, mode: contextra_store::lsm::DurabilityMode) -> Self {
        self.lsm.durability_mode = mode;
        self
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
    ///
    /// `install.key` wird erst nach `LsmStorage::open_with_applier` geladen: dann existiert das
    /// Verzeichnis, und der Store hat bereits seine Prüfungen (Format, `keys.hdr`) bestanden.
    /// Ein abgelehntes Öffnen legt so keine Datei an (CG-08, D-92).
    pub async fn open(config: EngineConfig) -> Result<Self> {
        let dir = config.lsm.path.clone();
        let applier = Arc::new(EngineApplier::new());
        let storage = LsmStorage::open_with_applier(
            config.lsm,
            Arc::clone(&applier) as Arc<dyn contextra_ports::CommitApplier>,
        )
        .await?;
        let vfs = contextra_store::io_seam::RealFs;
        let install_key = InstallKey::load_or_create(&vfs, &dir).map_err(|e| {
            ContextraError::Internal(format!("install key load failed: {e}").into())
        })?;
        let install_key = Arc::new(install_key);

        let storage = Arc::new(storage);
        reload_manifests(&storage, &applier).await?;
        let erasure_gate = Arc::new(ErasureGate::new());

        Ok(Self {
            storage,
            applier,
            erasure_gate,
            install_key,
            collections: RwLock::new(BTreeMap::new()),
        })
    }

    /// Legt eine Collection an oder öffnet sie, falls sie schon existiert, und bindet
    /// den Embedding-Fingerprint (`D-48`, `D-97` Nr. 1).
    ///
    /// Die `CatalogColId` vergibt der Store-Aktor; die Engine liest sie nach dem Commit
    /// aus dem Katalog, statt sie selbst zu zählen. Mit `expected_dim == 0` entsteht eine
    /// Collection ohne Vektorsicht (reiner Volltext).
    ///
    /// # Errors
    ///
    /// - [`ContextraError::ModelMismatch`], wenn ein anderer Fingerprint oder eine andere
    ///   Dimension gebunden ist.
    /// - [`ContextraError::DurabilityOutcomeUnknown`], wenn der Store den Ausgang eines
    ///   Commits nicht kennt.
    /// - Store-Fehler beim Commit oder beim Lesen des Katalogs.
    pub async fn create_collection(
        &self,
        tenant: TenantId,
        name: CollectionName,
        expected_dim: u32,
        fingerprint: &[u8],
    ) -> Result<CollectionHandle> {
        self.storage
            .submit_commit(CommitRequest::CreateCollection {
                tenant,
                name: name.clone(),
            })
            .await
            .into_result()?;
        let col = self.read_col_id(tenant, &name).await?.ok_or_else(|| {
            ContextraError::Internal("catalog entry missing after CreateCollection".into())
        })?;

        if expected_dim > 0 {
            self.storage
                .submit_commit(CommitRequest::BindFingerprint {
                    tenant,
                    col,
                    dim: expected_dim,
                    fingerprint_bytes: Bytes::copy_from_slice(fingerprint),
                })
                .await
                .into_result()?;
        }
        self.collections
            .write()
            .insert((tenant, name.clone()), CollectionMeta { col, expected_dim });
        Ok(self.handle(tenant, col, name, expected_dim))
    }

    /// Liefert ein `CollectionHandle` für eine bereits angelegte Collection.
    ///
    /// Ohne Eintrag im Zwischenspeicher (z. B. nach Neustart) liest die Engine Id und
    /// gebundene Dimension aus dem Store-Katalog.
    ///
    /// # Errors
    ///
    /// - [`ContextraError::NotFound`], wenn die Collection nicht existiert.
    /// - [`ContextraError::Serialization`], wenn der Fingerprint-Eintrag nicht lesbar ist.
    /// - Store-Fehler beim Lesen.
    pub async fn collection(
        &self,
        tenant: TenantId,
        name: &CollectionName,
    ) -> Result<CollectionHandle> {
        let cached = self
            .collections
            .read()
            .get(&(tenant, name.clone()))
            .cloned();
        let meta = match cached {
            Some(meta) => meta,
            None => {
                let col = self.read_col_id(tenant, name).await?.ok_or_else(|| {
                    ContextraError::NotFound(
                        format!("collection not found: {}", name.as_str()).into(),
                    )
                })?;
                let expected_dim = self.read_bound_dim(tenant, col).await?;
                let meta = CollectionMeta { col, expected_dim };
                self.collections
                    .write()
                    .insert((tenant, name.clone()), meta.clone());
                meta
            }
        };
        Ok(self.handle(tenant, meta.col, name.clone(), meta.expected_dim))
    }

    /// Listet die Collections eines Mandanten in Namensordnung aus dem Store-Katalog.
    ///
    /// # Errors
    ///
    /// Store-Fehler beim Lesen des Katalogs.
    pub async fn collections(&self, tenant: TenantId) -> Result<Vec<CollectionName>> {
        let prefix = format!("t:{}:cat:", tenant.as_u64());
        let pairs = self
            .storage
            .scan_prefix_tracked(TxId::new(0), prefix.as_bytes())
            .await?;
        Ok(pairs
            .iter()
            .filter_map(|(key, _)| decode_catalog_key(key))
            .filter(|(t, _)| *t == tenant)
            .map(|(_, name)| name)
            .collect())
    }

    /// Erzeugt ein `CollectionHandle` direkt über eine bekannte `(TenantId, CatalogColId)`.
    pub fn collection_by_id(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        name: CollectionName,
        expected_dim: u32,
    ) -> CollectionHandle {
        self.handle(tenant, col, name, expected_dim)
    }

    fn handle(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        name: CollectionName,
        expected_dim: u32,
    ) -> CollectionHandle {
        if self.applier.view(tenant, col).is_none() {
            // Legt nur die leere Sicht an; der Rückgabewert (die Sicht selbst) wird hier nicht gebraucht.
            self.applier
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

    async fn read_col_id(
        &self,
        tenant: TenantId,
        name: &CollectionName,
    ) -> Result<Option<CatalogColId>> {
        let Some(value) = self
            .storage
            .get_tracked(TxId::new(0), &catalog_key(tenant, name.as_str()))
            .await?
        else {
            return Ok(None);
        };
        let raw = <[u8; 4]>::try_from(value.as_ref()).map_err(|_| {
            ContextraError::Serialization("catalog entry is not a 4-byte collection id".into())
        })?;
        Ok(Some(CatalogColId(u32::from_le_bytes(raw))))
    }

    /// Gebundene Dimension aus `t:{tenant}:c:{col}:fp` (Wert: `dim` u32 LE, dann Fingerprint).
    /// Fehlt der Eintrag, hat die Collection keine Vektorsicht (`0`).
    async fn read_bound_dim(&self, tenant: TenantId, col: CatalogColId) -> Result<u32> {
        // Schlüsselformat gespiegelt aus `contextra_store::lsm::catalog_state::fingerprint_key`
        // (dort `pub(crate)`); Anfrage auf Veröffentlichung in `docs/fehlerinventar.md`.
        let key = format!("t:{}:c:{}:fp", tenant.as_u64(), col.as_u32());
        let Some(value) = self
            .storage
            .get_tracked(TxId::new(0), key.as_bytes())
            .await?
        else {
            return Ok(0);
        };
        let raw = match value.get(..4).map(<[u8; 4]>::try_from) {
            Some(Ok(raw)) => raw,
            _ => {
                return Err(ContextraError::Serialization(
                    "fingerprint entry too short".into(),
                ))
            }
        };
        Ok(u32::from_le_bytes(raw))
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

/// Füllt Manifeste und ACL-Bitmaps aller Sichten aus dem KV-Bestand (Gegenstück zu
/// `EngineApplier::restore`, das sie aus Segmenten nicht herstellt).
///
/// Ohne diesen Schritt wäre nach einem sauberen `close` jedes Dokument unsichtbar,
/// weil der Store dann ohne WAL-Replay bis zum Segmentstand öffnet.
async fn reload_manifests(storage: &LsmStorage, applier: &EngineApplier) -> Result<()> {
    for (tenant, col) in applier.view_ids() {
        let pairs = storage
            .scan_prefix_tracked(TxId::new(0), &manifest_prefix(tenant, col))
            .await?;
        let mut manifests = Vec::with_capacity(pairs.len());
        for (key, value) in &pairs {
            let Some((_, _, doc_key)) = decode_manifest_key(key) else {
                return Err(ContextraError::Serialization(
                    "unreadable document manifest key".into(),
                ));
            };
            manifests.push((doc_key, DocumentManifest::decode(value)?));
        }
        let tainted = load_tainted(storage, applier, tenant, col).await?;
        applier.reload_manifests(tenant, col, manifests, tainted);
    }
    Ok(())
}

/// Liest die Taint-Markierung aller Datensätze der aktuellen Generation (EN-3).
///
/// `restore` stellt `tainted` aus Segmenten nicht her. Ohne diesen Schritt griffe der
/// Taint-Filter nach einem Neustart erst in der Hydration, also nach Top-k (`I-ENG-4`).
/// Ein Präfix-Scan je Collection; Kosten O(Datensätze) einmal beim Öffnen.
async fn load_tainted(
    storage: &LsmStorage,
    applier: &EngineApplier,
    tenant: TenantId,
    col: CatalogColId,
) -> Result<roaring::RoaringBitmap> {
    let mut tainted = roaring::RoaringBitmap::new();
    let Some(view) = applier.view(tenant, col) else {
        return Ok(tainted);
    };
    let pairs = storage
        .scan_prefix_tracked(TxId::new(0), &record_prefix(tenant, col, view.gen))
        .await?;
    for (key, value) in &pairs {
        let Some((_, _, _, slot)) = decode_record_key(key) else {
            return Err(ContextraError::Serialization(
                "unreadable chunk record key".into(),
            ));
        };
        if ChunkRecord::decode(value)?.flags.tainted {
            tainted.insert(slot.as_u32());
        }
    }
    Ok(tainted)
}
