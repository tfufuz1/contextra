//! # Modul: builder
//!
//! **Zweck:** Konfiguration und Start einer [`Contextra`]-Instanz (Composition Root, `D-141`).
//!
//! Der Builder sammelt nur, was die Fassade wirklich braucht: Datenverzeichnis,
//! optionale Passphrase, Durability-Modus, Löschkonfiguration und (Feature
//! `http-embeddings`) die Provider-Konfiguration. Alles Weitere liegt in der Engine
//! bzw. in der Provider-Fabrik von `contextra-infer-http`.

use std::path::PathBuf;
use std::sync::Arc;

use contextra_engine::{
    DurabilityMode, Engine, EngineConfig, ErasureConfig, KeyProvider, SameDevicePolicy,
};
pub use contextra_types::DeploymentProfile;
use contextra_types::{ContextraError, TenantId};
use zeroize::Zeroizing;

#[cfg(feature = "http-embeddings")]
use crate::provider::ProviderConfig;
use crate::Contextra;
use contextra_ports::clock::Clock;

/// Größe der Memtable der Fassade; ein lokaler Bestand braucht keinen größeren Schreibpuffer.
const MEMTABLE_BYTES: usize = 8 * 1024 * 1024;

/// Builder für [`Contextra`].
pub struct ContextraBuilder {
    path: PathBuf,
    passphrase: Option<Zeroizing<String>>,
    key_provider: Option<Arc<dyn KeyProvider>>,
    same_device: SameDevicePolicy,
    durability: Option<DurabilityMode>,
    profile: Option<DeploymentProfile>,
    erasure: ErasureConfig,
    erase_reserve: bool,
    tenant: TenantId,
    clock: Option<Arc<dyn Clock>>,
    #[cfg(feature = "http-embeddings")]
    provider: Option<ProviderConfig>,
}

impl std::fmt::Debug for ContextraBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContextraBuilder")
            .field("path", &self.path)
            .field(
                "encrypted",
                &(self.passphrase.is_some() || self.key_provider.is_some()),
            )
            .field("durability", &self.durability)
            .field("profile", &self.profile)
            .field("tenant", &self.tenant)
            .finish_non_exhaustive()
    }
}

impl ContextraBuilder {
    /// Builder für das Datenverzeichnis `path`, unverschlüsselt, Tenant [`TenantId::SYSTEM`].
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            passphrase: None,
            key_provider: None,
            same_device: SameDevicePolicy::Allow,
            durability: None,
            profile: None,
            erasure: ErasureConfig::default(),
            erase_reserve: false,
            tenant: TenantId::SYSTEM,
            clock: None,
            #[cfg(feature = "http-embeddings")]
            provider: None,
        }
    }

    /// Verschlüsselung im Ruhezustand mit dieser Passphrase (leer wird beim `build` abgelehnt).
    pub fn with_encryption_passphrase(mut self, passphrase: impl Into<String>) -> Self {
        self.passphrase = Some(Zeroizing::new(passphrase.into()));
        self
    }

    /// Verschlüsselung im Ruhezustand über einen austauschbaren [`KeyProvider`] (`B-49c`, `D-191`).
    pub fn with_key_provider(
        mut self,
        provider: Arc<dyn KeyProvider>,
        same_device: SameDevicePolicy,
    ) -> Self {
        self.key_provider = Some(provider);
        self.same_device = same_device;
        self
    }

    /// Durability-Modus des WAL; ohne Aufruf gilt der Store-Default.
    pub fn with_durability(mut self, mode: DurabilityMode) -> Self {
        self.durability = Some(mode);
        self
    }

    /// Betriebsprofil der Instanz (`B-598`, `B-812`, `SPEC §9.2`).
    ///
    /// In [`DeploymentProfile::Regulated`] erzwingt [`Self::build`] fail-closed
    /// `reject_cow_fs = true`, `DurabilityMode::Synced` sowie (bei aktivierter
    /// Platz-Reserve) mindestens `ERASE_RESERVE_MIN_BASE`.
    pub fn with_profile(mut self, profile: DeploymentProfile) -> Self {
        self.profile = Some(profile);
        self
    }

    /// Legt im Datenverzeichnis die Platz-Reserve `RESERVE` an (`D-98`, `D-176`).
    ///
    /// Sie belegt `DEFAULT_ERASE_RESERVE_BYTES` (264 MiB, `D-192`). Läuft die Platte beim
    /// Schreiben voll, wechselt der Store damit auf „nur lesen und löschen“, statt sich zu
    /// vergiften. Ohne Aufruf ist sie abgeschaltet.
    pub fn with_erase_reserve(mut self, enabled: bool) -> Self {
        self.erase_reserve = enabled;
        self
    }

    /// Konfiguration des Löschpfads (`erase`).
    pub fn with_erasure_config(mut self, config: ErasureConfig) -> Self {
        self.erasure = config;
        self
    }

    /// Uhr des Stores, sonst die Systemuhr. Aus ihr stammen die Zeitstempel der Commits und
    /// damit der Beginn der Löschfrist (`INV-DELETE-5`); [`PurgeSchedule`](crate::PurgeSchedule)
    /// braucht dieselbe Uhr.
    pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self {
        self.clock = Some(clock);
        self
    }

    /// Tenant, unter dem alle Collections dieser Instanz liegen.
    pub fn with_tenant(mut self, tenant: TenantId) -> Self {
        self.tenant = tenant;
        self
    }

    /// Embedding-Provider über die Fabrik (`D-138`); ohne Aufruf nur Volltextsuche.
    #[cfg(feature = "http-embeddings")]
    pub fn with_provider(mut self, config: ProviderConfig) -> Self {
        self.provider = Some(config);
        self
    }

    /// Prüft die Konfiguration, baut den Provider und öffnet die Engine.
    ///
    /// Der Provider wird vor der Engine gebaut: Ein Konfigurationsfehler bricht ab,
    /// bevor die Verzeichnissperre genommen ist. Ein vorübergehend nicht erreichbarer
    /// Provider öffnet degradiert ([`ProviderStatus::Unreachable`](crate::ProviderStatus::Unreachable)).
    ///
    /// # Fehler
    /// - `InvalidInput` bei leerem Pfad, leerer Passphrase oder ungültiger
    ///   Provider-Konfiguration (unbekannt, Egress verboten, unbrauchbare Probe).
    /// - Alle Fehler aus `Engine::open` unverändert (I/O, Sperre, Korruption).
    pub async fn build(self) -> Result<Contextra, ContextraError> {
        if self.path.as_os_str().is_empty() {
            return Err(ContextraError::InvalidInput(
                "storage path must not be empty".into(),
            ));
        }
        if self.passphrase.is_some() && self.key_provider.is_some() {
            return Err(ContextraError::InvalidInput(
                "choose either encryption passphrase or key_provider".into(),
            ));
        }
        let encrypted = self.passphrase.is_some() || self.key_provider.is_some();
        if self.passphrase.as_deref().is_some_and(String::is_empty) {
            return Err(ContextraError::InvalidInput(
                "encryption passphrase must not be empty".into(),
            ));
        }
        #[cfg(feature = "http-embeddings")]
        let provider = crate::provider::connect(self.provider.as_ref()).await?;
        #[cfg(not(feature = "http-embeddings"))]
        let provider = crate::provider::ProviderStatus::Disabled;
        let data_dir = self.path.clone();
        let mut config = EngineConfig::at_path(self.path);
        // Kleiner Schreibpuffer: Ersetzte Versionen liegen höchstens so lange im RAM (`PS-F01`).
        config.lsm.memtable_size_limit = MEMTABLE_BYTES;
        config.erasure = self.erasure;
        if let Some(clock) = self.clock {
            config.lsm.env.clock = clock;
        }
        if self.erase_reserve {
            config.lsm.erase_reserve_bytes = contextra_engine::DEFAULT_ERASE_RESERVE_BYTES;
        }
        if let Some(mode) = self.durability {
            config = config.with_durability(mode);
        }
        apply_profile_config(&mut config, self.profile, self.erase_reserve);
        if let Some(passphrase) = self.passphrase {
            config = config.with_passphrase(passphrase.to_string());
        }
        if let Some(kp) = self.key_provider {
            config = config.with_key_provider(kp.as_ref(), self.same_device)?;
        }
        let engine = Engine::open(config).await?;
        Ok(Contextra {
            engine,
            tenant: self.tenant,
            provider,
            data_dir,
            encrypted,
            same_device: self.same_device,
        })
    }
}

/// Wendet profilabhängige Fail-Closed-Vorgaben auf die Engine-Konfiguration an (`B-598`, `SPEC §9.2`).
fn apply_profile_config(
    config: &mut EngineConfig,
    profile: Option<DeploymentProfile>,
    erase_reserve: bool,
) {
    let Some(profile) = profile else {
        return;
    };
    config.lsm.profile = Some(profile);
    if profile == DeploymentProfile::Regulated {
        config.lsm.reject_cow_fs = true;
        config.lsm.durability_mode = DurabilityMode::Synced;
        if erase_reserve {
            config.lsm.erase_reserve_bytes = config
                .lsm
                .erase_reserve_bytes
                .max(contextra_types::ERASE_RESERVE_MIN_BASE);
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::ProviderStatus;

    #[test]
    fn debug_redacts_passphrase() {
        let b = ContextraBuilder::new("/tmp/x").with_encryption_passphrase("geheim");
        let s = format!("{b:?}");
        assert!(!s.contains("geheim"), "{s}");
        assert!(s.contains("encrypted: true"), "{s}");
    }

    #[tokio::test]
    async fn empty_passphrase_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let err = ContextraBuilder::new(dir.path())
            .with_encryption_passphrase("")
            .build()
            .await
            .err()
            .unwrap();
        assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
    }

    /// CL-2: Ein entfernter Endpunkt ohne Freigabe ist ein Startfehler, kein stiller
    /// degradierter Start (`D-125`).
    #[cfg(feature = "http-embeddings")]
    #[tokio::test]
    async fn remote_url_is_startup_error() {
        use crate::provider::{ProviderConfig, ProviderKind};
        let dir = tempfile::tempdir().unwrap();
        let mut config = ProviderConfig::new(ProviderKind::Ollama);
        config.base_url = Some("http://example.com:11434".into());
        let err = ContextraBuilder::new(dir.path())
            .with_provider(config)
            .build()
            .await
            .err()
            .unwrap();
        assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
        assert_eq!(err.class(), contextra_types::ErrorClass::Input);
    }

    /// Ein nicht erreichbarer Loopback-Provider öffnet degradiert und meldet den Grund.
    #[cfg(feature = "http-embeddings")]
    #[tokio::test]
    async fn unreachable_provider_opens_degraded() {
        use crate::provider::{ProviderConfig, ProviderKind};
        let dir = tempfile::tempdir().unwrap();
        // Freien Port belegen und wieder freigeben: Verbindungen werden abgewiesen.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let mut config = ProviderConfig::new(ProviderKind::Ollama);
        config.base_url = Some(format!("http://127.0.0.1:{port}"));
        config.max_retries = 0;
        let db = ContextraBuilder::new(dir.path())
            .with_provider(config)
            .build()
            .await
            .unwrap();
        assert!(
            matches!(db.provider(), ProviderStatus::Unreachable(_)),
            "{:?}",
            db.provider()
        );
        assert!(db.provider().ready().is_none());
        db.close().await.unwrap();
    }

    #[tokio::test]
    async fn without_provider_is_disabled() {
        let dir = tempfile::tempdir().unwrap();
        let db = ContextraBuilder::new(dir.path()).build().await.unwrap();
        assert!(matches!(db.provider(), ProviderStatus::Disabled));
        db.close().await.unwrap();
    }

    #[tokio::test]
    async fn empty_path_rejected() {
        let err = ContextraBuilder::new("").build().await.err().unwrap();
        assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
    }

    #[test]
    fn regulated_profile_enforces_fail_closed_lsm_settings() {
        let mut cfg = EngineConfig::at_path("/tmp/reg-test");
        cfg.lsm.durability_mode = DurabilityMode::Buffered;
        cfg.lsm.reject_cow_fs = false;
        cfg.lsm.erase_reserve_bytes = 1024;
        apply_profile_config(&mut cfg, Some(DeploymentProfile::Regulated), true);
        assert_eq!(cfg.lsm.profile, Some(DeploymentProfile::Regulated));
        assert!(cfg.lsm.reject_cow_fs);
        assert_eq!(cfg.lsm.durability_mode, DurabilityMode::Synced);
        assert!(cfg.lsm.erase_reserve_bytes >= contextra_types::ERASE_RESERVE_MIN_BASE);

        // Ohne `erase_reserve` wird keine Reserve aufgezwungen.
        let mut cfg_no_res = EngineConfig::at_path("/tmp/reg-no-res");
        apply_profile_config(&mut cfg_no_res, Some(DeploymentProfile::Regulated), false);
        assert_eq!(cfg_no_res.lsm.erase_reserve_bytes, 0);
        assert!(cfg_no_res.lsm.reject_cow_fs);
        assert_eq!(cfg_no_res.lsm.durability_mode, DurabilityMode::Synced);

        // Ohne `with_profile` bleibt alles beim Default.
        let mut cfg_none = EngineConfig::at_path("/tmp/none-test");
        apply_profile_config(&mut cfg_none, None, false);
        assert_eq!(cfg_none.lsm.profile, None);
        assert!(!cfg_none.lsm.reject_cow_fs);
    }

    #[cfg(feature = "http-embeddings")]
    #[tokio::test]
    async fn empty_passphrase_checked_before_provider_probe() {
        use crate::provider::{ProviderConfig, ProviderKind};
        let dir = tempfile::tempdir().unwrap();
        let mut config = ProviderConfig::new(ProviderKind::Ollama);
        config.base_url = Some("http://example.com:11434".into());
        let err = ContextraBuilder::new(dir.path())
            .with_encryption_passphrase("")
            .with_provider(config)
            .build()
            .await
            .err()
            .unwrap();
        assert!(
            matches!(&err, ContextraError::InvalidInput(msg) if msg.contains("passphrase")),
            "{err:?}"
        );
    }
}
