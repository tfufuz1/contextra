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
//! - **Abhängigkeiten (ausgehend):** `contextra-ports`, `contextra-types`
//! - **Wird eingebunden von:** `contextra-store`, `contextra-engine`.
//!
//! ## Hauptaufgaben
//! 1. **AEAD-Blockverschlüsselung:** Authentifizierte Verschlüsselung via AES-256-GCM-SIV
//!    mit Nonce aus Instanz-Präfix und Zähler (keine Wiederverwendung).
//! 2. **Schlüsselableitung:** Argon2id für die Passphrase (`keys.hdr`, [`keys_file`]),
//!    HKDF-SHA256 für dateispezifische Teilschlüssel, HMAC-SHA256 für das Lösch-Ledger.
//! 3. **`install.key`:** [`InstallKey`] für Packer-Marker.
//!
//! ## Invarianten
//! - `#![forbid(unsafe_code)]`: Es gibt ausnahmslos keinen Unsafe-Code in dieser Crate.
//! - **Zeroize-on-Drop:** Sämtliche geheimen Schlüsselmaterialien werden bei der Freigabe
//!   deterministisch im Speicher mit Nullen überschrieben.
//! - **I/O- und Lock-Freiheit in `src/crypto`:** Reine Kryptographie-Routinen führen keine
//!   Dateisystem- oder Netzwerk-I/O durch.

pub mod aead;
pub mod crypto;
pub mod error;
pub mod install;
pub mod keys_file;
pub mod provider;
pub mod record_crypto;
mod zufall;

pub use aead::{Aad, Domain, MAX_SEALS_PER_KEY};
pub use crypto::{hkdf_expand, ledger_mac, KdfParams, KeyManager, KeysHeader, SecretString};
pub use error::{CryptoError, Result};
pub use install::InstallKey;
pub use provider::{
    CallbackKeyProvider, CredentialFileProvider, KeyProvider, KeyResolveContext,
    PassphraseProvider, SameDevicePolicy,
};
pub use record_crypto::{
    RecordCipher, RecordContext, RecordHeader, RECORD_HEADER_LEN, RECORD_OVERHEAD, RECORD_VERSION,
};
