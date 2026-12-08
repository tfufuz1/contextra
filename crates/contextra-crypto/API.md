# API.md — `contextra-crypto` (Externe Schnittstellen-Spezifikation)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, HEAD `7e17f1b58`, `D-29`, `D-34` Rev. 6, `R-7`, `R-9`, `F1.1`) · Ring 0 / Klasse A / Reife `beta` (`capabilities.toml`).

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Schlankes At-Rest-Crypto (~830 LOC SOLL gemäß `D-29` / `E-34`): symmetrische AEAD-Verschlüsselung (`KeyManager` mit AES-256-GCM-SIV + HKDF-SHA256), WAL-Integritätsprüfung (`WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`, `verify_wal_chain_completeness`) ausschließlich für verschlüsselte `MFW3`-WAL-Dateien sowie die schlanken ~30-LOC-Helfer `hkdf_expand` und `ledger_mac` (HMAC-SHA256 für `StoreErasureKernel`).
- **Non-Goals:** Ed25519-Löschzertifikate (`DeletionProof`), Crypto-Shredding (`kv_shredding`), `RevocationLog`, `AuditChain`, `CloudEgressGuard`, `KmsProvider`/`EncryptedWal`, Argon2id-KDF, Datei-/Netzwerk-I/O, sowie jegliche rechtliche Compliance-Aussagen (`D-29`, `D-34`, `AGENTS.md` Regel 8).

## 2. Cargo-Features (`Cargo.toml`)
| Feature | IST (`Cargo.toml`) | SOLL (`D-29`, `F1.1`) |
| --- | --- | --- |
| `default` | `["legacy-erasure", "test-utils"]` | `[]` (keine Default-Legacy-Features) |
| `legacy-erasure`, `test-utils`, `cloud-egress-guard` | vorhanden | **entfallen** (`D-29`) |

## 3. Exporte (Public Surface — SOLL nach `D-29`)
Workspace-Konsumenten (verifiziert per `rg`):
- **STORE** = `crates/contextra-store/src/{wal/mod.rs, wal/encode.rs, wal/replay.rs, wal/io.rs, lsm/recovery.rs, erasure/mod.rs}` (`KeyManager`, `WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`, `verify_wal_chain_completeness`, `hkdf_expand`, `ledger_mac`). *(Nur `erasure/ledger.rs` entfällt in `F1.2`.)*
- **MCP** = `crates/contextra-mcp/src/sandbox.rs` (`CryptoKey` = Alias für `KeyManager`).

| Pfad | Signatur (SOLL) | Vor-/Nachbedingung · Fehler | Concurrency | Garantien | Konsument |
| --- | --- | --- | --- | --- | --- |
| `crypto::KeyManager` (Alias `CryptoKey`) | `try_new(passphrase: &str, salt: &[u8]) -> Result<Self>`; `try_new_random_salt(passphrase: &str) -> Result<(Self, [u8; 32])>`; `derive_file_key(&self, file_id: &[u8]) -> Result<Self>`; `integrity_key(&self) -> Result<[u8; 32]>`; `encrypt_auto_nonce(&self, data: &[u8]) -> Result<(Vec<u8>, [u8; 12])>`; `decrypt_auto_nonce(&self, ct: &[u8], nonce: &[u8; 12]) -> Result<Vec<u8>>`; `emergency_wipe(&mut self)`; `export_dek(&self) -> Zeroizing<Vec<u8>>` | `passphrase` & `salt` nicht leer (`salt.len() <= 10_000`); `file_id` nicht leer; Fehler `CryptoError::InvalidInput` / `Crypto` / `Encryption` / `Decryption` | `Send + Sync`; lock-frei (`OnceLock<Aes256GcmSiv>`, `AtomicU64` Nonce-Counter) | Zeroize-on-Drop (`Zeroizing<[u8; 32]>`); `Debug` maskiert Schlüssel (`***REDACTED***`); 4B-`OsRng`-Präfix + 8B-Monoton-Counter Nonce | **STORE**, **MCP** |
| `wal_crypto::WalHmac` | `new(integrity_key: &[u8]) -> Result<Self>`; `update(&mut self, data: &[u8])`; `finalize(self) -> [u8; 32]` | `integrity_key.len() == 32` | `Send` (`&mut self`) | HMAC-SHA256 | **STORE** (`wal/encode.rs`) |
| `wal_crypto::WalEntrySnapshot` | `struct { pub seq_no: u64, pub op_type: u8, pub tx_id: u64, pub key: Vec<u8>, pub value: Vec<u8>, pub hmac: [u8; 32] }` | – | `Send + Sync` | 4B-LE-Längenpräfixe gegen Partitionskollision | **STORE** (`wal/replay.rs`, `wal/io.rs`) |
| `wal_crypto::IntegrityVerifier` | `new(integrity_key: &[u8]) -> Self`; `set_last_hmac`, `last_hmac_snapshot`, `set_last_seq_no`, `last_seq_no_snapshot`, `verify_and_update_v3`, `verify_and_update_v2`, `verify_and_update`, `skip_hmac_verify_legacy` | Verketteter HMAC-SHA256 über `WalEntrySnapshot`; Mismatch → `WalCorruption` | `Send` (`&mut self`) | `subtle::ConstantTimeEq` (`INV-CRYPTO-CONSTANT-TIME-1`) | **STORE** (`wal/replay.rs`, `wal/io.rs`) |
| `wal_completeness::verify_wal_chain_completeness` | `fn verify_wal_chain_completeness(last_hmac: &[u8; 32], expected_hwm: &[u8; 32]) -> Result<()>` | `ConstantTimeEq`-Vergleich; Mismatch → `WalTruncationDetected` | rein | zeitkonstanter Vergleich | **STORE** (`lsm/recovery.rs:423`) |
| `error::{CryptoError, Result}` | `#[non_exhaustive] enum CryptoError { Encryption, Decryption, Aead, InvalidLength, IntegrityViolation, InvalidInput, Crypto, WalCorruption { offset, reason }, WalTruncationDetected, Storage(#[from] ContextraError) }`; `From<CryptoError> for ContextraError` | Keine Schlüssel- oder Klartextdaten in Fehlermeldungen | `Send + Sync` | – | **STORE**, **MCP** |

### Entfernte Alt-Exporte (`D-29`, `F1.1`)
`deletion_proof::*`, `ed25519_proof::*`, `kv_shredding::*`, `revocation_log::*`, `audit_chain::*`, `aead::*`, `dek::*`, `secret::*`, `erasure_root::*`, `anti_tamper::*`, `kdf::*`, `wal_crypto::{KmsProvider, LocalKeyManagerKms, EncryptedWal, CloudEgressGuard}`, `KeyManager::{try_new_with_kdf, derive_deletion_proof_key}`, `CryptoError::{KeyDerivation, InvalidProofSignature, UnsupportedProofVersion, KeyRevoked}`.

## 4. Importe (Externe Abhängigkeiten) & getroffene Annahmen
| Crate | Genutzte Symbole | Zweck | Annahmen |
| --- | --- | --- | --- |
| `contextra-types` | `ContextraError` | Fehlerbrücke `CryptoError ⇄ ContextraError` | `ContextraError` ≤ 24 B (`R-6`), `#[non_exhaustive]` |
| `contextra-ports` | *(deklariert in `capabilities.toml`, `F1.1` prüfen)* | Ring-0-Port-Kompatibilität | keine Runtime-I/O |
| `aes-gcm-siv` | `Aes256GcmSiv`, `Nonce`, `Aead`, `KeyInit` | Nonce-misuse-resistente AEAD-Verschlüsselung | RFC 8452 konform |
| `hkdf`, `sha2`, `hmac` | `Hkdf<Sha256>`, `Hmac<Sha256>` | Dateischlüssel-Ableitung & WAL-HMAC-Kette | konstante Zeit über `subtle` |
| `subtle`, `zeroize`, `rand`, `thiserror` | `ConstantTimeEq`, `Zeroize`/`Zeroizing`, `OsRng`, `Error` | Seitenkanalschutz & Speicherbereinigung | `OsRng` liefert kryptografische Entropie |

**Zu entfernende Dritt-Dependencies (`R-7`, `F1.1`):** `ed25519-dalek` (`RUSTSEC-2026-0620`), `lru` (`RUSTSEC-2026-0253`), `bincode` (`RUSTSEC-2025-0141`), `argon2`, `blake3`, `regex`, `serde`, `serde_json`, `ahash`, `parking_lot`.

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Store-/MCP-kritisch:** `KeyManager`, `CryptoKey`, `WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`, `verify_wal_chain_completeness` dürfen nur gemeinsam mit `contextra-store` / `contextra-mcp` geändert werden.
- **Format-Stabilität (`MFW3`):** Nonce-Layout (`4B OsRng prefix + 8B BE counter`), HKDF-Info-Strings (`b"contextra-aes-256-gcm-key"`, `b"contextra-wal-integrity-v1"`) und V3-HMAC-Serialisierung (4B-LE-Längenpräfixe) sind Persistenzformate (`AGENTS.md` Regel 3).
