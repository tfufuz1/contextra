#![forbid(unsafe_code)]
#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]

//! # Kryptographie-Kern für Contextra (Ring 0)
//!
//! Dieses Modul bildet die kryptographische Basis des gesamten Contextra-Systems.
//! Als Ring-0-Komponente (Kern) stellt es grundlegende Sicherheitsprimitive bereit,
//! ohne selbst von höheren Schichten abzuhängen.
//!
//! ## Ring-Zugehörigkeit und Einbindung
//! - **Ring:** Ring 0 (Kern / Foundation)
//! - **Abhängigkeiten (ausgehend):** `contextra-ports`, `contextra-sys`, `contextra-types`
//! - **Wird eingebunden von:** `contextra-store`, `contextra-engine`.
//!
//! ## Hauptaufgaben
//! 1. **AEAD-Blockverschlüsselung:** Authentifizierte Verschlüsselung via AES-256-GCM-SIV
//!    mit Nonce aus Instanz-Präfix und Zähler (keine Wiederverwendung).
//! 2. **Schlüsselableitung:** Argon2id für die Passphrase (`keys.hdr`, [`keys_file`]),
//!    HKDF-SHA256 für dateispezifische Teilschlüssel, HMAC-SHA256 für das Lösch-Ledger.
//! 3. **`install.key`:** [`InstallKey`] für Packer-Marker.
//! 4. **Schlüsselregistratur:** [`SubjectKeyStore`] mit `keys.hdr` v2 und `keys/subjects*.kdb`.
//! 5. **Löschnachweis:** [`DeletionProofV4`], Ed25519 über kanonisches TLV.
//!
//! ## Invarianten
//! - `#![forbid(unsafe_code)]`: Es gibt ausnahmslos keinen Unsafe-Code in dieser Crate.
//! - **Zeroize-on-Drop:** Sämtliche geheimen Schlüsselmaterialien werden bei der Freigabe
//!   deterministisch im Speicher mit Nullen überschrieben.
//! - **I/O- und Lock-Freiheit in `src/crypto`:** Reine Kryptographie-Routinen führen keine
//!   Dateisystem- oder Netzwerk-I/O durch.

pub mod aead;
pub mod crypto;
mod deletion_proof;
pub mod error;
pub mod install;
mod kdb;
pub mod keys_file;
mod keys_v2;
mod leaves;
pub mod provider;
pub mod record_crypto;
mod subject_keys;
mod zufall;

pub use aead::{Aad, Domain, MAX_SEALS_PER_KEY};
pub use contextra_sys::vault::VaultLockStatus;
pub use crypto::{hkdf_expand, ledger_mac, KdfParams, KeyManager, KeysHeader, SecretString};
pub use deletion_proof::{
    DeletionProofInput, DeletionProofV4, ProofException, DELETION_PROOF_VERSION,
    GUARANTEE_CRYPTO_ERASED, GUARANTEE_GATED, GUARANTEE_HW_ROOT_BACKED, GUARANTEE_PURGED,
    GUARANTEE_RESTRICTED_LEGAL_HOLD,
};
pub use error::{CryptoError, Result};
pub use install::InstallKey;
pub use keys_v2::RecoverySecret;
pub use provider::{
    CallbackKeyProvider, CredentialFileProvider, KeyProvider, KeyResolveContext,
    PassphraseProvider, SameDevicePolicy,
};
pub use record_crypto::{
    RecordCipher, RecordContext, RecordHeader, RECORD_HEADER_LEN, RECORD_OVERHEAD, RECORD_VERSION,
};
pub use subject_keys::{
    Anchored, KeyContext, KeyKind, NoAnchoredEpoch, Recovery, Rotation, SubjectKeyStore, KEYS_DIR,
    SUBJECTS_FILE,
};
