//! # Modul: builder
//!
//! **Zweck:** Konfiguration und Start einer [`Contextra`]-Instanz (Composition Root, `D-141`).
//!
//! Der Builder sammelt nur, was die Fassade wirklich braucht: Datenverzeichnis,
//! optionale Passphrase, Durability-Modus und Löschkonfiguration. Alles Weitere
//! liegt in der Engine.

use std::path::PathBuf;

use contextra_engine::{DurabilityMode, Engine, EngineConfig, ErasureConfig};
use contextra_types::{ContextraError, TenantId};
use zeroize::Zeroizing;

use crate::Contextra;

/// Builder für [`Contextra`].
pub struct ContextraBuilder {
    path: PathBuf,
    passphrase: Option<Zeroizing<String>>,
    durability: Option<DurabilityMode>,
    erasure: ErasureConfig,
    tenant: TenantId,
}

impl std::fmt::Debug for ContextraBuilder {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContextraBuilder")
            .field("path", &self.path)
            .field("encrypted", &self.passphrase.is_some())
            .field("durability", &self.durability)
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
            durability: None,
            erasure: ErasureConfig::default(),
            tenant: TenantId::SYSTEM,
        }
    }

    /// Verschlüsselung im Ruhezustand mit dieser Passphrase (leer wird beim `build` abgelehnt).
    pub fn with_encryption_passphrase(mut self, passphrase: impl Into<String>) -> Self {
        self.passphrase = Some(Zeroizing::new(passphrase.into()));
        self
    }

    /// Durability-Modus des WAL; ohne Aufruf gilt der Store-Default.
    pub fn with_durability(mut self, mode: DurabilityMode) -> Self {
        self.durability = Some(mode);
        self
    }

    /// Konfiguration des Löschpfads (`erase`).
    pub fn with_erasure_config(mut self, config: ErasureConfig) -> Self {
        self.erasure = config;
        self
    }

    /// Tenant, unter dem alle Collections dieser Instanz liegen.
    pub fn with_tenant(mut self, tenant: TenantId) -> Self {
        self.tenant = tenant;
        self
    }

    /// Prüft die Konfiguration und öffnet die Engine.
    ///
    /// # Fehler
    /// - `InvalidInput` bei leerem Pfad oder leerer Passphrase.
    /// - Alle Fehler aus `Engine::open` unverändert (I/O, Sperre, Korruption).
    pub async fn build(self) -> Result<Contextra, ContextraError> {
        if self.path.as_os_str().is_empty() {
            return Err(ContextraError::InvalidInput(
                "storage path must not be empty".into(),
            ));
        }
        let mut config = EngineConfig::at_path(self.path);
        config.erasure = self.erasure;
        if let Some(mode) = self.durability {
            config = config.with_durability(mode);
        }
        if let Some(passphrase) = self.passphrase {
            if passphrase.is_empty() {
                return Err(ContextraError::InvalidInput(
                    "encryption passphrase must not be empty".into(),
                ));
            }
            config = config.with_passphrase(passphrase.to_string());
        }
        let engine = Engine::open(config).await?;
        Ok(Contextra {
            engine,
            tenant: self.tenant,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[tokio::test]
    async fn empty_path_rejected() {
        let err = ContextraBuilder::new("").build().await.err().unwrap();
        assert!(matches!(err, ContextraError::InvalidInput(_)), "{err:?}");
    }
}
