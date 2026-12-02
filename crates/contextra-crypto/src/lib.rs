// FILE-CONTEXT
// ZWECK: Contextra cryptographic kernel - Layer 1 crate for AEAD block encryption, HKDF key derivation, and WAL integrity.
// INVARIANTEN: Cryptographic primitives strictly isolated to this crate. All key operations zeroized on drop. Lock-free & I/O-free in src/.
// NICHT-OFFENSICHTLICH: KeyManager uses AES-256-GCM-SIV with OsRng 8-byte random suffix + 4-byte prefix to prevent nonce-reuse key leakage.
// HOTSPOTS: [1-25]
// STAND: TS:2026-08-31T21:13:05Z (SESSION: 8427f167)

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
//! - **Wird eingebunden von:** `contextra`, `contextra-db`, `contextra-engine`,
//!   `contextra-mcp`, `contextra-store`, `contextra-vector`.
//!
//! ## Hauptaufgaben
//! 1. **AEAD-Blockverschlüsselung:** Authentifizierte Verschlüsselung via AES-256-GCM-SIV
//!    mit deterministischer Nonce-Generierung zur Verhinderung von Nonce-Wiederverwendung.
//! 2. **Schlüsselableitung (KDF):** Schlüsselhierarchie via HKDF (HMAC-SHA256) für
//!    dateispezifische Teilschlüssel und Ledger-/WAL-MAC-Ableitung.
//! 3. **WAL-Integrität:** Kryptographische Integritätsketten mittels HMAC-SHA256 für
//!    das Write-Ahead-Log (WAL).
//!
//! ## Invarianten
//! - `#![forbid(unsafe_code)]`: Es gibt ausnahmslos keinen Unsafe-Code in dieser Crate.
//! - **Zeroize-on-Drop:** Sämtliche geheimen Schlüsselmaterialien werden bei der Freigabe
//!   deterministisch im Speicher mit Nullen überschrieben.
//! - **I/O- und Lock-Freiheit in `src/crypto`:** Reine Kryptographie-Routinen führen keine
//!   Dateisystem- oder Netzwerk-I/O durch.

pub mod crypto;
pub mod error;
pub mod wal_completeness;
pub mod wal_crypto;

pub use crypto::KeyManager as CryptoKey;
pub use crypto::{hkdf_expand, ledger_mac, KeyManager};
pub use error::{CryptoError, Result};
pub use wal_completeness::verify_wal_chain_completeness;
pub use wal_crypto::{IntegrityVerifier, WalEntrySnapshot, WalHmac};
