//! Schlüssel des Stores beim Öffnen, Passphrasenwechsel und Übernahme (`D-215`, `D-229`,
//! `B-573`).
//!
//! Neue verschlüsselte Stores führen die Registratur [`SubjectKeyStore`] (`keys.hdr` v2,
//! `keys/subjects.kdb`); ihr Store-DEK verschlüsselt Dateien und WAL. Bestände mit `keys.hdr`
//! v1 öffnen unverändert und werden **nicht** automatisch übernommen: Das geschieht nur über
//! [`LsmStorage::migrate_keys_v1`].
//!
//! Die Epoche jeder Rotation steht zuerst in `keys.hdr`, dann im `MANIFEST`; erst danach werden
//! die alten Schlüsselplätze genullt. Ein Absturz dazwischen wird beim nächsten Öffnen beendet.
//! Argon2id und Schlüssel-I/O laufen auf dem Blocking-Pool.

use super::{LsmConfig, LsmStorage};
use crate::manifest::{v3, Manifest, ManifestAccess, ManifestEdit, StoreOpenKind};
use contextra_crypto::{
    inspect_keys_header, CryptoError, KdfParams, KeyContext, KeyManager, KeysHeaderKind,
    NoAnchoredEpoch, SecretString, SubjectKeyStore,
};
use contextra_types::{ContextraError, DeploymentProfile, Result};
use std::num::NonZeroU64;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;

/// Registratur eines Stores mit `keys.hdr` v2 (`D-229`).
///
/// Trennt die asynchrone Rotationssperre (`rotation_lock`, nur über `.await` für
/// `anchor_pending`, Passphrasenwechsel und Widerruf) von der kurzen synchronen Sperre
/// (`store`, niemals über `.await` gehalten), damit sowohl `spawn_blocking` als auch
/// [`super::batch_read::BatchReader::open_vectors_sync`] auf dem `ComputePool` und im
/// 1-Kern-Bypass sicher entschlüsseln können.
#[derive(Clone)]
pub(crate) struct KeyRegistry {
    rotation_lock: Arc<Mutex<()>>,
    store: Arc<parking_lot::Mutex<SubjectKeyStore>>,
}

impl KeyRegistry {
    pub(super) fn new(store: SubjectKeyStore) -> Self {
        Self {
            rotation_lock: Arc::new(Mutex::new(())),
            store: Arc::new(parking_lot::Mutex::new(store)),
        }
    }

    pub(crate) fn store(&self) -> Arc<parking_lot::Mutex<SubjectKeyStore>> {
        Arc::clone(&self.store)
    }

    pub(crate) async fn lock_rotation(&self) -> tokio::sync::OwnedMutexGuard<()> {
        Arc::clone(&self.rotation_lock).lock_owned().await
    }
}

/// Ergebnis des Öffnens eines verschlüsselten Stores.
pub(super) struct StoreKeys {
    pub(super) key_manager: Arc<KeyManager>,
    /// `None` bei einem Bestand mit `keys.hdr` v1.
    pub(super) registry: Option<KeyRegistry>,
    /// Kennung, die `keys.hdr` v2 schon trägt; ein neues `MANIFEST` muss sie übernehmen.
    pub(super) store_id: Option<[u8; 16]>,
}

pub(super) async fn blocking<T: Send + 'static>(
    f: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|e| ContextraError::Storage(format!("Schlüssel-Task: {e}").into()))?
}

/// Öffnet die Schlüssel des Stores oder legt sie in einem frischen Verzeichnis an.
///
/// Nur unter der Verzeichnissperre und nach der Vorprüfung aufrufen. Verschlüsselter Store ohne
/// `keys.hdr` ⇒ `UnsupportedStoreVersion` (`D-92`), ohne Schreibzugriff.
///
/// # Errors
/// `InvalidInput` bei falscher Passphrase; `Crypto` bei fremden, beschädigten oder
/// zurückgespielten Schlüsseldateien.
pub(super) async fn open_or_create(
    config: &LsmConfig,
    passphrase: Arc<SecretString>,
    open_kind: StoreOpenKind,
) -> Result<StoreKeys> {
    let store_io = config.env.io.clone();
    let dir = config.path.clone();
    let profile = config.profile;
    let pristine = super::recovery::directory_is_pristine(&store_io, &dir).await?;
    let mut new_id = [0u8; 16];
    config.env.entropy.fill_key_bytes(&mut new_id)?;
    let boot_epoch = config.env.clock.now_unix_nanos();

    let keys = blocking(move || {
        let vfs = Arc::clone(store_io.vfs());
        let identity = v3::peek_key_identity(vfs.as_ref(), &dir)?;
        let anchored = identity.map_or(0, |i| i.epoch_kek_id);
        let context = |store_id| KeyContext {
            store_id,
            boot_epoch,
            profile: profile.unwrap_or(DeploymentProfile::Standard),
        };
        match inspect_keys_header(vfs.as_ref(), &dir)? {
            Some(KeysHeaderKind::V1) => {
                // Eine zurückgespielte v1-Datei darf die Registratur nicht umgehen.
                if anchored != 0 {
                    return Err(CryptoError::IntegrityViolation.into());
                }
                let km = KeyManager::unlock(vfs.as_ref(), &dir, &passphrase)?;
                Ok(StoreKeys {
                    key_manager: Arc::new(km),
                    registry: None,
                    store_id: None,
                })
            }
            Some(KeysHeaderKind::V2 { store_id, .. }) => {
                // Das `MANIFEST` führt; ohne eines (Absturz beim Anlegen) die Kopfdatei.
                let id = identity.map_or(store_id, |i| i.store_id);
                let registry =
                    SubjectKeyStore::open(vfs, &dir, context(id), &passphrase, anchored)?;
                with_registry(registry, id)
            }
            None => {
                let unanchored = NoAnchoredEpoch::from_manifest(anchored);
                if open_kind != StoreOpenKind::Fresh || !pristine {
                    return Err(ContextraError::UnsupportedStoreVersion {
                        found: "verschlüsselter Store ohne keys.hdr".into(),
                    });
                }
                let params = profile.map_or(KdfParams::DEFAULT, KdfParams::for_profile);
                let registry = SubjectKeyStore::create(
                    vfs,
                    &dir,
                    context(new_id),
                    &passphrase,
                    &params,
                    unanchored,
                )?;
                with_registry(registry, new_id)
            }
        }
    })
    .await?;
    // Die Einträge müssen dauerhaft sein, bevor etwas verschlüsselt geschrieben wird.
    config.env.io.sync_dir(&config.path).await?;
    Ok(keys)
}

fn with_registry(registry: SubjectKeyStore, store_id: [u8; 16]) -> Result<StoreKeys> {
    let key_manager = Arc::new(registry.store_key_manager()?);
    Ok(StoreKeys {
        key_manager,
        registry: Some(KeyRegistry::new(registry)),
        store_id: Some(store_id),
    })
}

/// Beendet eine offene Rotation: Epoche dauerhaft ins `MANIFEST`, erst dann die alten
/// Schlüsselplätze nullen. Ohne offene Rotation geschieht nichts.
///
/// # Errors
/// Fehler des `MANIFEST` oder der Schlüsseldateien; die Rotation bleibt dann für das nächste
/// Öffnen stehen.
pub(super) async fn anchor_pending(registry: &KeyRegistry, manifest: &Manifest) -> Result<()> {
    let _rotation = registry.lock_rotation().await;
    anchor_pending_locked(&registry.store(), manifest).await
}

async fn anchor_pending_locked(
    store: &Arc<parking_lot::Mutex<SubjectKeyStore>>,
    manifest: &Manifest,
) -> Result<()> {
    let epoch = {
        let mut guard = store.lock();
        guard.pending_rotation().map(|r| r.epoch_kek_id())
    };
    let Some(epoch) = epoch else {
        return Ok(());
    };
    let epoch = NonZeroU64::new(epoch)
        .ok_or_else(|| ContextraError::Internal("Schlüssel-Epoche 0".into()))?;
    manifest
        .publish(ManifestEdit::default().epoch_kek_id(epoch))
        .await?;
    let store = Arc::clone(store);
    blocking(move || {
        let mut guard = store.lock();
        if let Some(rotation) = guard.pending_rotation() {
            // Das `MANIFEST` mit dieser Epoche ist oben dauerhaft geworden.
            rotation
                .manifest_written(|_| Ok::<(), CryptoError>(()))?
                .overwrite_previous()?;
        }
        Ok(())
    })
    .await
}

/// Widerruft `targets` in einer Epochen-Rotation, verankert die neue Epoche im `MANIFEST`
/// und überschreibt die vorherigen Schlüsselplätze (`B-573`, `L-7`).
///
/// Beendet zuerst jede offene Rotation eines vorherigen Absturzes. War die Rotation für
/// `targets` bereits über `base_epoch` hinaus abgeschlossen, wird die aktuelle Epoche
/// idempotent ohne zweite Rotation geliefert.
pub(crate) async fn revoke_targets(
    registry: &KeyRegistry,
    manifest: &Manifest,
    base_epoch: u64,
    targets: &[(contextra_crypto::KeyKind, [u8; 16])],
) -> Result<u64> {
    let _rotation = registry.lock_rotation().await;
    let store = registry.store();
    anchor_pending_locked(&store, manifest).await?;

    let current_epoch = manifest.state().epoch_kek_id();
    let store_for_revoke = Arc::clone(&store);
    let targets_owned = targets.to_vec();
    let (new_epoch, needs_anchor) = blocking(move || {
        let mut guard = store_for_revoke.lock();
        if current_epoch > base_epoch
            && !guard.contains_any(&targets_owned)
            && guard.pending_rotation().is_none()
        {
            return Ok((current_epoch, false));
        }
        let rot = guard.revoke_many(&targets_owned)?;
        let epoch = rot.epoch_kek_id();
        Ok((epoch, true))
    })
    .await?;

    if needs_anchor {
        anchor_pending_locked(&store, manifest).await?;
    }
    Ok(new_epoch)
}

/// Legt einen `KeyKind::Hold`-DEK für `hold_id_hash` in `keys/subjects.kdb` an (oder liefert
/// idempotent den bestehenden) und gibt seine `KeyId` als `u64` zurück (`AP4`, `D-222` Nr. 12).
pub(super) async fn ensure_hold_key(
    registry: &KeyRegistry,
    manifest: &Manifest,
    hold_id_hash: [u8; 16],
) -> Result<u64> {
    let _rotation = registry.lock_rotation().await;
    let store = registry.store();
    anchor_pending_locked(&store, manifest).await?;

    let store_for_ensure = Arc::clone(&store);
    blocking(move || {
        let mut guard = store_for_ensure.lock();
        if guard.pending_rotation().is_some() {
            return Err(ContextraError::Overloaded { retry_after_ms: 50 });
        }
        guard.ensure_keys(contextra_crypto::KeyKind::Hold, &[hold_id_hash])?;
        let dek_id = guard
            .find(contextra_crypto::KeyKind::Hold, &hold_id_hash)
            .ok_or_else(|| {
                ContextraError::Internal("Hold-DEK nach ensure_keys nicht auffindbar".into())
            })?;
        Ok(u64::from(dek_id.get()))
    })
    .await
}

/// Widerruft den `KeyKind::Hold`-DEK für `hold_id_hash`, sofern noch vorhanden, verankert die
/// neue Epoche im `MANIFEST` und nullt den alten Schlüsselplatz (`AP4`).
pub(super) async fn revoke_hold_key_if_present(
    registry: &KeyRegistry,
    manifest: &Manifest,
    hold_id_hash: [u8; 16],
) -> Result<()> {
    let _rotation = registry.lock_rotation().await;
    let store = registry.store();
    anchor_pending_locked(&store, manifest).await?;

    let store_for_revoke = Arc::clone(&store);
    let needs_anchor = blocking(move || {
        let mut guard = store_for_revoke.lock();
        if guard.pending_rotation().is_some() {
            return Err(ContextraError::Overloaded { retry_after_ms: 50 });
        }
        match guard.revoke_many_if_present(contextra_crypto::KeyKind::Hold, &[hold_id_hash])? {
            Some(_pending) => Ok(true),
            None => Ok(false),
        }
    })
    .await?;

    if needs_anchor {
        anchor_pending_locked(&store, manifest).await?;
    }
    Ok(())
}

impl LsmStorage {
    /// Öffentlicher Ed25519-Prüfschlüssel dieses Stores für [`contextra_crypto::DeletionProofV4`].
    ///
    /// # Errors
    /// `CapabilityUnsupported` ohne Schlüsselregistratur (`keys.hdr` v2); `Storage`/`Crypto` bei
    /// geschlossenem Store oder beschädigtem Schlüsselbestand.
    pub async fn proof_verifying_key(&self) -> Result<[u8; 32]> {
        self.ensure_open()?;
        let registry = self.key_registry.as_ref().ok_or_else(|| {
            ContextraError::capability_unsupported(
                "deletion_proof_v4",
                "Store ohne Schlüsselregistratur (unverschlüsselt oder keys.hdr v1)",
            )
        })?;
        let store = registry.store();
        blocking(move || {
            let guard = store.lock();
            Ok(guard.proof_verifying_key()?)
        })
        .await
    }

    /// Unterschreibt einen Löschnachweis [`contextra_crypto::DeletionProofV4`] mit dem
    /// Store-Nachweisschlüssel auf dem Blocking-Pool (`B-573`, `L-7`).
    ///
    /// # Errors
    /// `CapabilityUnsupported` ohne Schlüsselregistratur (`keys.hdr` v2); `InvalidInput` bei
    /// fremder `store_id` oder unzulässigen Flags; `Storage`/`Crypto` bei Schlüssel- oder
    /// Zustandsfehlern.
    pub async fn sign_deletion_proof(
        &self,
        input: contextra_crypto::DeletionProofInput,
    ) -> Result<contextra_crypto::DeletionProofV4> {
        self.ensure_open()?;
        let registry = self.key_registry.as_ref().ok_or_else(|| {
            ContextraError::capability_unsupported(
                "deletion_proof_v4",
                "Store ohne Schlüsselregistratur (unverschlüsselt oder keys.hdr v1)",
            )
        })?;
        let store = registry.store();
        blocking(move || {
            let guard = store.lock();
            Ok(guard.sign_deletion_proof(input)?)
        })
        .await
    }
    /// Wechselt die Passphrase eines verschlüsselten Stores. Nutzdaten bleiben unberührt.
    ///
    /// Mit Registratur wechseln Salt und Epoch-KEK; die Epoche steht danach im `MANIFEST` und
    /// der alte Schlüsselplatz ist genullt. Ein Bestand mit `keys.hdr` v1 verpackt nur seinen
    /// DEK neu.
    ///
    /// # Errors
    /// `InvalidInput` bei falscher alter oder leerer neuer Passphrase (dann ist nichts
    /// geändert); `DurabilityOutcomeUnknown`, wenn `keys.hdr` schon geschrieben sein kann, der
    /// Wechsel aber nicht abgeschlossen ist. Dann gilt beim nächsten Öffnen genau eine der
    /// beiden Passphrasen.
    pub async fn change_passphrase(&self, old: SecretString, new: SecretString) -> Result<()> {
        self.ensure_open()?;
        let Some(registry) = &self.key_registry else {
            let vfs = Arc::clone(self.vfs());
            let dir = self.config.path.clone();
            return blocking(move || {
                Ok(KeyManager::change_passphrase(
                    vfs.as_ref(),
                    &dir,
                    &old,
                    new,
                )?)
            })
            .await;
        };
        // Rest eines früheren Wechsels zuerst, sonst nimmt die Registratur nichts an.
        let _rotation = registry.lock_rotation().await;
        let store = registry.store();
        anchor_pending_locked(&store, &self.manifest).await?;
        let store_for_change = Arc::clone(&store);
        blocking(move || {
            let mut guard = store_for_change.lock();
            guard.verify_passphrase(&old)?;
            match guard.change_passphrase(&new) {
                Ok(_pending) => Ok(()),
                Err(e @ CryptoError::InvalidInput(_)) => Err(e.into()),
                Err(e) => Err(outcome_unknown(&e)),
            }
        })
        .await?;
        anchor_pending_locked(&store, &self.manifest)
            .await
            .map_err(|e| outcome_unknown(&e))
    }

    /// Übernimmt einen Bestand mit `keys.hdr` v1 in die Registratur (`D-215`): Der alte DEK wird
    /// Store-DEK. **Wird von keinem Produktweg aufgerufen**, weil der Sicherungsweg noch nicht
    /// entschieden ist (`D-229`). Vorher das Datenverzeichnis sichern; danach lehnen ältere
    /// Programmstände den Store ab. Das nächste Öffnen verankert die Epoche.
    ///
    /// # Errors
    /// `InvalidInput` ohne Passphrase oder bei falscher; `AlreadyLocked`, solange der Store offen
    /// ist; `UnsupportedStoreVersion` ohne Bestand mit v1; `Crypto` bei verändertem `MANIFEST`.
    pub async fn migrate_keys_v1(config: LsmConfig) -> Result<()> {
        let Some(passphrase) = config.encryption_passphrase.clone() else {
            return Err(ContextraError::invalid_input(
                "Übernahme braucht die Passphrase",
            ));
        };
        let no_v1 = || ContextraError::UnsupportedStoreVersion {
            found: "kein Bestand mit keys.hdr v1".into(),
        };
        let store_io = config.env.io.clone();
        if super::recovery::preflight(&config, &store_io).await? != StoreOpenKind::Existing {
            return Err(no_v1());
        }
        let _lock = super::lifetime::acquire_dir_lock(
            &config.path,
            config.durability_mode,
            config.dir_lock_wait,
            config.env.clock.as_ref(),
        )
        .await?;
        let boot_epoch = config.env.clock.now_unix_nanos();
        let profile = config.profile.unwrap_or(DeploymentProfile::Standard);
        let clock = Arc::clone(&config.env.clock);
        let dir = config.path.clone();
        let store_io_for_manifest = store_io.clone();
        let access = blocking(move || {
            let vfs = Arc::clone(store_io.vfs());
            if inspect_keys_header(vfs.as_ref(), &dir)? != Some(KeysHeaderKind::V1) {
                return Err(no_v1());
            }
            // Kennung und Epoche erst glauben, wenn der MAC mit dem alten DEK stimmt.
            let km = KeyManager::unlock(vfs.as_ref(), &dir, &passphrase)?;
            let access = ManifestAccess::new(store_io.clone(), &dir, clock, Some(&km))?;
            v3::load(vfs.as_ref(), &dir, access.mac_key.as_ref())?.ok_or_else(no_v1)?;
            let identity = v3::peek_key_identity(vfs.as_ref(), &dir)?.ok_or_else(no_v1)?;
            let context = KeyContext {
                store_id: identity.store_id,
                boot_epoch,
                profile,
            };
            SubjectKeyStore::migrate_v1(vfs, &dir, context, &passphrase, identity.epoch_kek_id)?;
            store_io.vfs().sync_dir(Path::new(&dir))?;
            Ok(access)
        })
        .await?;
        // Im `MANIFEST` nur `INCOMPAT_DOC_DEK` setzen — niemals `INCOMPAT_SEALED_SINCE_GENESIS`,
        // damit bestehende Klartext-Records des v1-Bestands weiterhin lesbar bleiben (`AP3-8`).
        let manifest = access.open().await?;
        manifest
            .publish(ManifestEdit::default().enable_doc_dek())
            .await?;
        store_io_for_manifest.sync_dir(&config.path).await?;
        Ok(())
    }
}

fn outcome_unknown(error: &dyn std::fmt::Display) -> ContextraError {
    ContextraError::DurabilityOutcomeUnknown {
        reason: format!("Passphrasenwechsel nicht abgeschlossen: {error}").into(),
    }
}
