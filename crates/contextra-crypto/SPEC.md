# SPEC.md — `contextra-crypto` (Interne Schnittstellen- & Design-Spezifikation)

> Stand: 2026-12-01 · Basis: `docs/SPEC.md` (MSA v3.2, HEAD `7e17f1b58`) · Ring 0 / Klasse A / `beta`.
> Rangfolge bei Widerspruch: `docs/SPEC.md` → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am HEAD → diese Datei → `API.md`/`PLAN.md`.

## 1. Architektur-Entscheidungen (`DEC-xx`, final gemäß MSA v3.2)

- **DEC-01 Radikale Verschlankung auf At-Rest-Crypto (`D-29`, `E-34`, ~830 LOC):** Contextra ist kein Behörden-Compliance-System (`docs/SPEC.md` §1). Alle Löschzertifikat-, Revocation-, Audit-Chain-, Egress-, KMS-, Argon2id- und Crypto-Shredding-Module (`~4.350 LOC`) entfallen ersatzlos. Es verbleiben ausschließlich `crypto` (`KeyManager`), `wal_crypto` (`WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`), `wal_completeness` (`verify_wal_chain_completeness`), die ~30-LOC-Helfer `hkdf_expand`/`ledger_mac` (für `StoreErasureKernel`) und `error` (`CryptoError`).
- **DEC-02 Supply-Chain-Sanierung (`R-7`):** Mit dem Rückbau entfallen `ed25519-dalek` (`RUSTSEC-2026-0620`), `lru` (`RUSTSEC-2026-0253`) und `bincode` (`RUSTSEC-2025-0141`) sowie `argon2`, `blake3`, `regex`, `serde`, `serde_json`, `ahash`, `parking_lot` vollständig aus `Cargo.toml`.
- **DEC-03 Direkte `Zeroizing<[u8; 32]>`-Haltung in `KeyManager`:** Durch Wegfall von `anti_tamper::VolatileEncryptionKey` hält `KeyManager` das 32-Byte-Schlüsselmaterial direkt in `zeroize::Zeroizing<[u8; 32]>`. `emergency_wipe(&mut self)` überschreibt via `Zeroize::zeroize()` und invalidiert eine `wiped: AtomicBool`-Flag (bzw. prüft vor AEAD-Nutzung). `KeyManager::try_new_with_kdf` und `derive_deletion_proof_key` entfallen.
- **DEC-04 Nonce- & Key-Separation-Modell:** `KeyManager` nutzt ausschließlich `AES-256-GCM-SIV` (RFC 8452) mit `12-Byte`-Nonce = `4B OsRng-Präfix || 8B Big-Endian AtomicU64-Counter` (`Ordering::Relaxed` genügt für Eindeutigkeit pro `fetch_add(1)`). Dateispezifische Schlüssel werden per `HKDF-SHA256` (`derive_file_key(file_id)`) isoliert.
- **DEC-05 WAL-Integrität ausschließlich für `MFW3` (`S-04`, `D-31`):** Im Default-Modus (`DurabilityMode::Synced` ohne Passphrase) schreibt `contextra-store` das unverschlüsselte `MFW4`-Format mit CRC-32 IEEE ohne `WalHmac`. `WalHmac` und `IntegrityVerifier` werden nur noch im verschlüsselten `MFW3`-Pfad (und für `MFW2`/`MFW3`-Replay-Kompatibilität) verwendet.
- **DEC-06 Konstantzeit- & Fehlerhygiene (`INV-CRYPTO-CONSTANT-TIME-1`):** Alle MAC-/Tag-Prüfungen in `IntegrityVerifier` und `verify_wal_chain_completeness` nutzen `subtle::ConstantTimeEq`. `CryptoError` entfernt tote Varianten (`KeyDerivation`, `InvalidProofSignature`, `UnsupportedProofVersion`, `KeyRevoked`).
- **DEC-07 Test-Konsolidierung (`R-9`):** `Cargo.toml` setzt `autotests = false` und konsolidiert die verbleibenden Krypto-/WAL-Tests auf ≤ 4 Test-Binaries.

## 2. Modul- & Abhängigkeitsgraph (SOLL nach `R0.2`)

```text
error (Blatt: CryptoError, Result, From<CryptoError> for ContextraError)
  ▲
  ├── crypto (KeyManager, CryptoKey-Alias)
  ├── wal_completeness (verify_wal_chain_completeness)
  └── wal_crypto (WalHmac, WalEntrySnapshot, IntegrityVerifier)
```

**Verbotene Abhängigkeiten:**
1. Jeder Import der in `D-29` entfernten Module (`deletion_proof`, `ed25519_proof`, `kv_shredding`, `revocation_log`, `audit_chain`, `aead`, `dek`, `secret`, `erasure_root`, `anti_tamper`, `kdf`).
2. `tokio` oder Dateisystem-/Netzwerk-I/O in `src/`.
3. `unsafe` (`#![forbid(unsafe_code)]`).
4. Direkte `==`-Vergleiche auf HMACs, Tags oder Schlüsselmaterial.

## 3. Daten-Ownership & Zustandsmaschinen

### 3.1 `KeyManager`-Lebenszyklus
```text
Init(try_new / try_new_random_salt / derive_file_key)
  ├─ HKDF-SHA256 Expand (b"contextra-aes-256-gcm-key" bzw. file_id)
  ├─ Aes256GcmSiv::new_from_slice(&key_raw) in OnceLock
  ├─ 4B OsRng nonce_prefix + AtomicU64(0)
  ▼
Active ──encrypt_auto_nonce / decrypt_auto_nonce / integrity_key──▶ Active
  │
  └─ emergency_wipe(&mut self) / Drop ──▶ Zeroized (key genullt, Debug: ***REDACTED***)
```

### 3.2 `IntegrityVerifier`-Zustandsmaschine (`MFW3`-Replay)
- Hält `integrity_key: Zeroizing<[u8; 32]>`, `last_hmac: [u8; 32]`, `last_seq_no: Option<u64>`.
- Jeder `verify_and_update_v3` / `verify_and_update_v2`-Schritt prüft strenge Sequenz-Monotonie, berechnet HMAC-SHA256 über `(last_hmac || seq_no || op_type || tx_id || len(key):u32le || key || len(val):u32le || val)` und vergleicht via `ConstantTimeEq`. Mismatch liefert `CryptoError::WalCorruption { offset, reason }`.

## 4. Concurrency-, Lock- & Durability-Modell
- **Lock-Freiheit:** `KeyManager` ist vollständig lock-frei (`OnceLock` + `AtomicU64`), `Send + Sync`. `WalHmac` und `IntegrityVerifier` sind `&mut self`-Zustandsmaschinen ohne interne Locks.
- **Speicherbereinigung (`INV-CRYPTO-ZEROIZE-1`):** Alle Schlüsselpuffer (`Zeroizing<[u8; 32]>`) werden beim Drop deterministisch genullt; `Debug`-Implementierungen maskieren Schlüsselmaterial.
- **Durability:** `contextra-crypto` führt kein I/O und kein `fsync` aus; es liefert reine Byte-/AEAD-/HMAC-Primitiven für `contextra-store` (`MFW3`) und `contextra-mcp` (`sandbox.rs`).

## 5. Interne Schnittstellen-Tabelle (SOLL)
| Komponente | Datei | Signatur / Funktion | Invarianten | Aufrufer |
| --- | --- | --- | --- | --- |
| Fehlerbrücke | `error.rs` | `From<CryptoError> for ContextraError` | Keine Secrets in Fehlermeldungen | `crypto`, `wal_crypto`, `wal_completeness` |
| AEAD & KDF | `crypto.rs` | `KeyManager::{try_new, derive_file_key, integrity_key, encrypt_auto_nonce, decrypt_auto_nonce}` | Nonce-Counter strikt monoton; `Zeroizing<[u8; 32]>` | `contextra-store`, `contextra-mcp` |
| WAL-HMAC | `wal_crypto.rs` | `WalHmac::{new, update, finalize}`, `IntegrityVerifier::verify_and_update*` | `ConstantTimeEq`; 4B-LE-Längenpräfixe | `contextra-store::wal` |
| Chain-Check | `wal_completeness.rs` | `verify_wal_chain_completeness(last_hmac, expected_hwm)` | `ConstantTimeEq`; `WalTruncationDetected` bei Mismatch | `contextra-store::lsm::recovery` |
