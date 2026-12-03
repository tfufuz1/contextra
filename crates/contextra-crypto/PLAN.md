# PLAN.md — `contextra-crypto`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `b792f7f32` · **Ring / Klasse / Reife:** Ring 0 / Klasse A / `beta` (`capabilities.toml`)
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 #3, §4 `R-1`/`R-2`/`R-6`/`R-7`/`R-9`, §6.2 `S-04`, §8.1, §9 `F0.5`/`F1.1`/`F1.3`/`F1.5`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6: `D-29`, `D-31`, `D-34`), `capabilities.toml`.
> **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`D-06`, `G-02`, `G-03`, `G-04`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`G-02`, `G-03`, `G-04`, `WP-P0-2`, `WP-5`).
> **Pfad-Konvention:** Pfade relativ zu `crates/contextra-crypto/`, sofern nicht mit `crates/` beginnend. Status & Locks: [`STATUS.md`](STATUS.md).

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-crypto` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `M-07`, `G-02`, `G-03` · Audit `WP-P0-2` · `SPEC` §3.2 #3, `D-29`, `E-34` | ~4,35k LOC tote Compliance-/Proof-Module (`deletion_proof/`, `kv_shredding.rs`, `revocation_log.rs`, `audit_chain.rs`, `ed25519_proof.rs` inkl. `RUSTSEC-2026-0620`, `lru` `RUSTSEC-2026-0253`, `kdf::*`, `default = ["legacy-erasure", "test-utils"]`) löschen; `KeyManager`, `WalHmac` (`MFW3`) sowie `hkdf_expand`/`ledger_mac` (~30 LOC für `StoreErasureKernel`) behalten; 34 Clippy-Fehler beheben | `WP-01`, `WP-02` | `F1.1` |
| Fehlerinventar `G-04` · `SPEC` §4 `R-9` | `autotests = false` (`Cargo.toml:8`, `[[test]] = 1` `integration.rs` ab `faa991a9d` umgesetzt); Legacy-Tests/-Bench/-Fuzz bereinigen; `0` reale Prod-Panics | `WP-03` | `F0.5`, `F1.1` |
| Fehlerinventar `D-06`, `G-03` · `SPEC` §4 `R-6`, `R-7` | `From<CryptoError> for ContextraError` an `Box<str>` (`size_of <= 24 B`) anpassen; `bincode` restlos entfernen (`ignore = []` in `deny.toml`) | `WP-04` | `F1.3`, `F1.5` |

---

## 1. Baseline & Evidenz (`HEAD b792f7f32`, Basis-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: Commit `faa991a9d` hat `Cargo.toml:8` auf `autotests = false` gestellt und `tests/integration.rs` ergänzt; der Rückbau der Legacy-Tests und Module (`WP-01`–`WP-03`) steht noch aus.)*

Quelle: `evidence/bench-20261201T030735Z-868a64362/` (`summary.md`, `failures.md`, `logs/{002,037,038,040,042,043}*`) und statische Code-Prüfung am `HEAD 7c4f50b80`:

- **Zielumfang (`002_workspace_metadata.log:4`):** `35 Ziele` (`lib` + 31 Dateien in `tests/` + 2 Benches + 1 Example; zusätzlich 3 Fuzz-Targets in `fuzz/`).
- **LOC-Inventar `src/` (`6.510 LOC` gesamt am `HEAD`):**
  - **Zu entfernende Legacy-/Compliance-Module (`4.346 LOC`, `~4.350 LOC`):** `src/deletion_proof/` (`1.447 LOC`: `mod.rs:70`, `chain.rs:22`, `key_derivation.rs:28`, `verification.rs:177`, `verifier.rs:217`, `types.rs:373`, `creation.rs:560`), `src/kv_shredding.rs` (`613`), `src/revocation_log.rs` (`531`), `src/audit_chain.rs` (`430`), `src/kdf.rs` (`329`, darin `hkdf_expand` & `ledger_mac` `310..329` für `StoreErasureKernel` extrahieren), `src/ed25519_proof.rs` (`244`), `src/anti_tamper.rs` (`191`), `src/aead.rs` (`190`), `src/dek.rs` (`153`), `src/secret.rs` (`144`), `src/erasure_root.rs` (`74`).
  - **Zusätzlich in verbleibenden Dateien zu entfernen:** `wal_crypto.rs:31-274` (`KmsProvider`, `LocalKeyManagerKms`, `CloudEgressGuard`, `EncryptedWal`, ~244 LOC) sowie `crypto.rs:126-148, 215-224` (`KeyManager::{try_new_with_kdf, derive_deletion_proof_key}`).
  - **Zielgröße nach `F1.1` (`docs/SPEC.md` §3.1, `D-29`):** **~830 LOC** Produktionscode (`lib.rs`, `error.rs`, `crypto.rs` inkl. `hkdf_expand`/`ledger_mac`, `wal_crypto.rs` nur `WalHmac`/`WalEntrySnapshot`/`IntegrityVerifier`, `wal_completeness.rs`).
- **Unsafe & Panic-Fläche (`037_unsafe_inventar.log:5`, `038_panic_flaeche.log:23-29`):**
  - `unsafe = 0` (`#![forbid(unsafe_code)]` in `src/lib.rs:8`, `crypto.rs:43`, `wal_crypto.rs:23`, `wal_completeness.rs:13`).
  - `panic_flaeche.log` (`G-04`) meldet `"crypto": { "unwrap": 1, "expect": 0, "panic": 0, "unreachable": 0, "todo": 0 }`: Der einzige Treffer ist der Doc-Kommentar `src/deletion_proof/verifier.rs:104` (`/// ).unwrap();`) — **0** reale Panics im Produktionscode.
- **Clippy-Gate `G-02` (`040_clippy.log:5-408`):** **`FAIL` — 34 Compiler-/Clippy-Fehler unter `-D warnings`:**
  - **26 Fehler in zu löschenden Legacy-Modulen (`F1.1` eliminiert sie):**
    - `src/deletion_proof/creation.rs:398` (deprecated `ContextraError::GraphRepairFailed`), `:406` (`cast_sign_loss`); `creation.rs` löst zudem die einzige Deprecation-Warning im Release-Build aus (`failures.md:725-733`).
    - `src/deletion_proof/mod.rs:19` (`doc_lazy_continuation`), `chain.rs:17` (`2× indexing_slicing`), `types.rs:88` (`cast_possible_truncation`).
    - `src/kdf.rs:178` (`cast_possible_truncation`), `:198,204,212,220,224,228,233,257` (`8× indexing_slicing` in `KdfHeader::from_bytes`).
    - `src/audit_chain.rs:17` (`doc_lazy_continuation`), `:92,98,402` (`3× cast_possible_truncation`), `:267,408` (`2× indexing_slicing`).
    - `src/anti_tamper.rs:115` (`cast_possible_truncation`), `src/ed25519_proof.rs:16`, `src/kv_shredding.rs:16`, `src/revocation_log.rs:18` (`doc_lazy_continuation`).
  - **8 Fehler in verbleibenden Kernmodulen (aktiv zu fixen):**
    - `src/crypto.rs:19` (`doc_lazy_continuation`), `src/crypto.rs:183` (`file_id.len() as u32` `cast_possible_truncation`).
    - `src/error.rs:11` (`doc_lazy_continuation`).
    - `src/wal_completeness.rs:15` (`doc_lazy_continuation`).
    - `src/wal_crypto.rs:19` (`doc_lazy_continuation`), `src/wal_crypto.rs:442,444,449` (`entry.key.len() as u32` / `entry.value.len() as u32` `cast_possible_truncation`), `src/wal_crypto.rs:490` (`doc_lazy_continuation` vor `pub fn verify_and_update_v2`).
- **Supply Chain (`042_deny.log`, `043_audit.log`):**
  - `ed25519-dalek` → `curve25519-dalek` (`RUSTSEC-2026-0620`), `lru` (`RUSTSEC-2026-0253`), `bincode` (`RUSTSEC-2025-0141`).
- **Test-, Bench-, Fuzz-Status (`summary.md`, `results.csv`):**
  - `build__crypto__crypto_benchmarks` = `PASS` (56,6 s), `build__crypto__deletion_proof_latency_bench` = `PASS` (46,5 s); `stress__crypto`, `bench__crypto__*`, `loom__crypto`, `fuzz__crypto__*` = `ABGEBROCHEN` (Benutzer-Strg-C / Swap-Gate).

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle (Beleg am `HEAD`) | Maßnahme & Trade-off | Prio | Norm-Ref | WP |
|---|---|---|---|---|---|---|
| **C-01** | Legacy-Compliance-Apparat (`src/`) | ~4.350 LOC tote Module (`deletion_proof/`, `kv_shredding.rs`, `revocation_log.rs`, `audit_chain.rs`, `ed25519_proof.rs`, `aead.rs`, `dek.rs`, `secret.rs`, `erasure_root.rs`, `anti_tamper.rs`, `kdf.rs`) verursachen 26/34 Clippy-Fehler und Altlasten-Surface | Komplett löschen (`git rm`); `hkdf_expand`/`ledger_mac` (~30 LOC aus `kdf.rs:310-329`) für `StoreErasureKernel` erhalten (`E-34`) | **P0** | `D-29`, `E-34`, `F1.1` | `WP-01`, `WP-02` |
| **C-02** | `Cargo.toml` Deps & Features | `ed25519-dalek` (`RUSTSEC-2026-0620`), `lru` (`RUSTSEC-2026-0253`), `bincode` (`RUSTSEC-2025-0141`) sowie `argon2`, `blake3`, `regex`, `serde`, `serde_json`, `ahash`, `parking_lot`, ungenutztes `tracing`; `default = ["legacy-erasure", "test-utils"]` | Auf minimale Kern-Deps reduzieren (`aes-gcm-siv`, `hkdf`, `hmac`, `sha2`, `subtle`, `zeroize`, `rand`, `thiserror`, `contextra-types`, `contextra-ports`); `default = []`, Legacy-Features entfernen | **P0** | `R-7`, `D-29`, `F1.1` | `WP-01` |
| **C-03** | `crypto.rs` (`KeyManager`) | Hält `anti_tamper::VolatileEncryptionKey` (`crypto.rs:45,66`), bietet `try_new_with_kdf` (`:130`) & `derive_deletion_proof_key` (`:216`); Clippy-Fehler `:19` & `:183` (`as u32`) | Direkt `Zeroizing<[u8; 32]>` + `wiped: AtomicBool` halten, Legacy-KDF/Proof-Methoden entfernen, `CryptoKey`-Alias behalten (`mcp/src/sandbox.rs`), `u32::try_from(file_id.len())` fixen | **P0** | `D-29`, `F1.1`, `G-02` | `WP-02` |
| **C-04** | `wal_crypto.rs` & `wal_completeness.rs` | `KmsProvider`, `LocalKeyManagerKms`, `CloudEgressGuard`, `EncryptedWal` (`wal_crypto.rs:31-274`) tot; Clippy-Fehler `wal_crypto.rs:19,442,444,449,490` & `wal_completeness.rs:15` | KMS/`EncryptedWal`/`CloudEgressGuard` entfernen; nur `WalHmac`, `WalEntrySnapshot`, `IntegrityVerifier` (MFW3) behalten; `try_from` + Doc-Kommentare fixen | **P0** | `D-29`, `S-04`, `G-02` | `WP-02` |
| **C-05** | `error.rs` (`CryptoError` & `ContextraError`) | Tote Varianten (`KeyDerivation`, `InvalidProofSignature`, `UnsupportedProofVersion`, `KeyRevoked`, `error.rs:22-65`); `:11` Clippy-Fehler; `From<CryptoError>` nutzt `String` statt `Box<str>` (`:84-85`) | Tote Varianten in `F1.1` entfernen; in `F1.3` `From<CryptoError> for ContextraError` an `Box<str>` (`size_of <= 24 B`) anpassen | **P1** | `R-6`, `F1.1`, `F1.3` | `WP-02`, `WP-04` |
| **C-06** | Tests, Benches, Example, Fuzz (`R-9`) | 31 Testdateien (überwiegend Legacy), 2 Benches (`deletion_proof_latency_bench`), 2 tote Fuzz-Targets, `examples/crypto_standalone.rs` nutzt `argon2`/`KdfHeader` | Legacy-Tests/-Bench/-Fuzz entfernen, Example auf `KeyManager`/`WalHmac` kürzen, verbleibende Tests per `autotests = false` auf ≤ 4 Binaries konsolidieren | **P1** | `R-9`, `F0.5`, `F1.1` | `WP-03` |

---

## 3. Kapselung & Invarianten

1. **Sicherheits- & Krypto-Invarianten:**
   - **`#![forbid(unsafe_code)]` (`R-2`):** Kein `unsafe` im gesamten Crate.
   - **`INV-CRYPTO-ZEROIZE-1`:** `KeyManager` speichert Schlüsselmaterial in `zeroize::Zeroizing<[u8; 32]>` (`wiped: AtomicBool` bei `emergency_wipe(&mut self)` mit `Zeroize::zeroize()`); `IntegrityVerifier` nutzt `Zeroizing<Vec<u8>>` + `#[derive(Zeroize)] #[zeroize(drop)]`; `Debug` gibt stets `"***REDACTED***"` aus.
   - **`INV-CRYPTO-CONSTANT-TIME-1`:** Sämtliche HMAC-/Tag-Prüfungen in `IntegrityVerifier::verify_and_update_v3`/`_v2` (`wal_crypto.rs:464-465,545-546`) und `verify_wal_chain_completeness` (`wal_completeness.rs:49`) nutzen `subtle::ConstantTimeEq`.
   - **Nonce- & Domain-Separation:** `AES-256-GCM-SIV` (RFC 8452) mit `12 B`-Nonce (`4 B OsRng`-Präfix || `8 B BE AtomicU64`-Counter ab `1`); Key-Isolation via `HKDF-SHA256` (`b"contextra-aes-256-gcm-key"`, `b"contextra-file-key-v1:"`, `b"contextra-hmac-sha256-key"`).
   - **`MFW3` vs. `MFW4` (`docs/SPEC.md` §6.3 `S-04`, `D-31`):** `WalHmac` / `IntegrityVerifier` werden ausschließlich im verschlüsselten `MFW3`-Pfad (und für `MFW2`/`MFW3`-Replay) genutzt; der Standard-WAL (`MFW4`) arbeitet mit CRC-32 IEEE ohne `WalHmac`.
   - **Keine Secrets in Fehlern (`error.rs`):** `CryptoError` enthält ausschließlich Offsets, Längen oder statische Ursachenbeschreibungen.
   - **Zero-Panic & Kein I/O (`R-1`):** Keine `unwrap`/`expect`/`panic!`/Slice-Indexierung `[]` im Produktionscode; kein Dateisystem-, Netzwerk- oder `tokio`-Code in `src/`.
2. **Ziel-Modulstruktur (~830 LOC gesamt nach `F1.1`):**
   ```text
   src/
   ├── lib.rs               (Re-Exports: KeyManager, CryptoKey, WalHmac, WalEntrySnapshot,
   │                         IntegrityVerifier, verify_wal_chain_completeness, hkdf_expand,
   │                         ledger_mac, CryptoError, Result)
   ├── error.rs             (CryptoError ohne Legacy-Varianten, From<CryptoError> for ContextraError)
   ├── crypto.rs            (KeyManager auf Zeroizing<[u8; 32]>, hkdf_expand, ledger_mac)
   ├── wal_crypto.rs        (WalHmac, WalEntrySnapshot, IntegrityVerifier — MFW3/V2-Replay)
   └── wal_completeness.rs  (verify_wal_chain_completeness)
   ```

---

## 4. Abhängigkeitsgraph (DAG) & Cross-Crate-Schnittstellen

### 4.1 Interner WP-DAG
```text
WP-01 (F1.1: Tote Module & Advisory-Deps löschen, Cargo.toml/lib.rs reduzieren)
  │
  ▼
WP-02 (F1.1: KeyManager/wal_crypto/error Entkopplung + hkdf_expand/ledger_mac + 8 Clippy-Fixes)
  │
  ├──► WP-03 (F0.5/F1.1: Test-/Bench-/Example-/Fuzz-Konsolidierung, autotests = false ≤ 4 Binaries)
  │
  └──► WP-04 (F1.3/F1.5: ContextraError Box<str>-Sync + Workspace cargo deny check ignore = [])
```
*Hinweis:* `WP-01` + `WP-02` müssen im selben `F1.1`-PR gemeinsam mit den Cross-Crate-Test-Cleanups in `contextra-store` und `contextra-mcp` atomar landen, damit der Workspace zu jedem Zeitpunkt kompiliert (`docs/SPEC.md` §11 `F1.1`). `WP-03` darf unmittelbar nach `WP-02` (oder gebündelt in `F0.5`/`F1.1`) erfolgen; `WP-04` hängt an `F1.3` (`contextra-types`) bzw. `F1.5` (`deny.toml`).

### 4.2 Cross-Crate-Schnittstellen & Konsumenten (`HEAD 7c4f50b80` verifiziert)
| Konsument / Partner | Datei:Zeile | Genutzte Symbole / Vertrag | Aktion / Koordination |
|---|---|---|---|
| `contextra-store` (WAL) | `src/wal/{mod.rs:335, encode.rs:5, replay.rs:5, io.rs:5, tests.rs:7, tests/hmac_tests.rs:9}` | `KeyManager`, `WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot` | **Stabil erhalten** (`MFW3`-Pfad) |
| `contextra-store` (Recovery) | `src/lsm/recovery.rs:423` | `verify_wal_chain_completeness` | **Stabil erhalten** |
| `contextra-store` (Erasure) | `src/erasure/mod.rs:398,400,1413,1574,1577` | `hkdf_expand`, `ledger_mac` (~30 LOC) | **Stabil erhalten** (`E-34`); `src/erasure/ledger.rs:348,388` fällt in `F1.2` weg |
| `contextra-store` (Alt-Test) | `tests/core/campaign_j42_audit.rs:5` | `AuditChain`, `DataClass`, `DeletionProofKeyPair` | **Cleanup in `F1.1`:** Test entfernen/anpassen |
| `contextra-mcp` (Sandbox) | `src/sandbox.rs:266,279,301,309,580,591` | `CryptoKey` (= `KeyManager` Alias), `try_new`, `encrypt_auto_nonce`, `decrypt_auto_nonce` | **Stabil erhalten** (`lib.rs:71`) |
| `contextra-mcp` (Alt-Test) | `tests/campaign_j42_mcp_audit.rs:4` | `AuditChain` | **Cleanup in `F1.1`:** Test entfernen |
| `contextra-types` (`F1.3`) | `src/error.rs:133,265,436,441` | `ContextraError::{InvalidInput, Crypto, wal_corruption}` | **Sync in `WP-04` (`F1.3`):** `Box<str>` (`size_of <= 24 B`) |
| `capabilities.toml` | `:53-64` | `may_depend_on = ['contextra-ports', 'contextra-types']`; `capabilities` | Beschreibung/Capabilities nach `F1.1` synchron halten (kein AEAD-Vault/Egress mehr; prüfen ob `contextra-ports` in `Cargo.toml` nötig bleibt — Regel 2 beachten!) |

---

## 5. Detail-Arbeitspakete (`WP-xx`)

### `WP-01` — Rückbau Legacy-Module & Advisory-Dependencies (`F1.1`, `D-29`, `R-7`)
- **Ziel:** Entfernung aller ~4.350 LOC Compliance-/Proof-Module sowie aller `RUSTSEC`-behafteten und ungenutzten Abhängigkeiten.
- **Datei-Scope:**
  - **Delete:** `src/deletion_proof/` (7 Dateien, 1.447 LOC), `src/kv_shredding.rs`, `src/revocation_log.rs`, `src/audit_chain.rs`, `src/ed25519_proof.rs`, `src/aead.rs`, `src/dek.rs`, `src/secret.rs`, `src/erasure_root.rs`, `src/anti_tamper.rs`, `src/kdf.rs` (nach Umzug von `hkdf_expand` & `ledger_mac` in `WP-02`).
  - **Modify:** `Cargo.toml`, `src/lib.rs`.
  - **Cross-Crate-Cleanup (im selben `F1.1`-PR):** `crates/contextra-store/tests/core/campaign_j42_audit.rs`, `crates/contextra-mcp/tests/campaign_j42_mcp_audit.rs`.
- **Konkrete Schritte:**
  1. `Cargo.toml`: Entferne `ed25519-dalek` (`RUSTSEC-2026-0620`), `lru` (`RUSTSEC-2026-0253`), `bincode` (`RUSTSEC-2025-0141`), `argon2`, `blake3`, `regex`, `serde`, `serde_json`, `ahash`, `parking_lot` und ungenutztes `tracing` (0 Treffer in `src/`). Setze `[features] default = []` und entferne `legacy-erasure`, `test-utils`, `cloud-egress-guard`.
  2. `src/lib.rs`: Entferne alle Legacy-`pub mod` und `pub use` (`:42-96` bereinigen); behalte ausschließlich `crypto`, `error`, `wal_completeness`, `wal_crypto`, den Alias `pub use crypto::KeyManager as CryptoKey;`, `pub use crypto::{hkdf_expand, ledger_mac};` sowie die `wal_*`-Exporte (`WalHmac`, `WalEntrySnapshot`, `IntegrityVerifier`, `verify_wal_chain_completeness`). Moduldoku (`:11-40`) auf aktuellen Soll-Umfang aktualisieren.
  3. Cross-Crate-Alt-Tests (`store/tests/core/campaign_j42_audit.rs`, `mcp/tests/campaign_j42_mcp_audit.rs`) im selben `F1.1`-Commit bereinigen.
- **Tests & Gates:**
  - `cargo check -p contextra-crypto --locked` (nach `WP-02`), `cargo tree -p contextra-crypto` (keine `curve25519-dalek`, `lru`, `bincode`, `argon2`, `blake3`), `cargo audit` / `cargo deny check` (keine Advisories aus `contextra-crypto`).

### `WP-02` — Kernmodul-Entkopplung & Clippy-`G-02`-Sanierung (`F1.1`, `D-29`, `E-34`, `S-04`)
- **Ziel:** Saubere Entkopplung von `KeyManager`, Verschlankung von `wal_crypto.rs` und `error.rs`, Erhalt von `hkdf_expand`/`ledger_mac` (~30 LOC) und Behebung aller 8 verbleibenden Clippy-Fehler (`G-02`).
- **Datei-Scope:**
  - **Modify:** `src/crypto.rs`, `src/wal_crypto.rs`, `src/error.rs`, `src/wal_completeness.rs`.
- **Konkrete Schritte:**
  1. **`src/crypto.rs`:**
     - `VolatileEncryptionKey` (`:45,66`) durch `Zeroizing<[u8; 32]>` + `wiped: AtomicBool` ersetzen; bei `emergency_wipe(&mut self)` (`:281-285`) Schlüssel via `Zeroize::zeroize()` nullen, `wiped.store(true, Ordering::Release)` setzen; `cipher()`/`:227` bzw. `encrypt_auto_nonce`/`decrypt_auto_nonce`/`derive_file_key`/`integrity_key` weisen gewipten `KeyManager` fail-closed mit `CryptoError::Crypto` ab; `#[cfg(test)] inspect_key_bytes_for_test` ohne `test-utils`-Feature (`:293`) weiterführen.
     - `try_new_with_kdf` (`:130-148`) und `derive_deletion_proof_key` (`:216-224`) sowie Test `test_derive_deletion_proof_key` (`:391-398`) entfernen; `#[cfg(feature = "test-utils")]`-Restbezüge entfernen.
     - `hkdf_expand(prk: &[u8], info: &[u8], out: &mut [u8]) -> Result<()>` und `ledger_mac(key: &[u8], bytes: &[u8]) -> Result<[u8; 32]>` (aus `kdf.rs:310-329`, ~20–30 LOC) mit eigenem Unit-Test übernehmen.
     - Clippy-Fixes: `:19` (`//!` Leerzeile vor zweitem Doc-Block), `:183` (`u32::try_from(file_id.len()).map_err(...)` statt `as u32`, Längenprüfung `<= 10_000` existiert bereits in `:166`).
  2. **`src/wal_crypto.rs`:**
     - `KmsProvider` (`:32-50`), `LocalKeyManagerKms` (`:55-141`), `CloudEgressGuard` (`:143-187`), `EncryptedWal` (`:203-274`) und zugehörige `EncryptedWal`-Tests (`:773-885`) sowie Modul-Header-Referenz auf KMS (`:10,14,19-21`) entfernen.
     - Clippy-Fixes: `:19` (`doc_lazy_continuation`), `:442, 444, 449` (`u32::try_from(entry.key.len())` / `u32::try_from(entry.value.len())` mit `CryptoError::InvalidLength` bei Overflow > `u32::MAX`), `:490` (`doc_lazy_continuation` vor `pub fn verify_and_update_v2`, Attribut `#[deprecated]` über alle `///`-Zeilen oder Leerzeile sauber strukturieren).
  3. **`src/error.rs` & `src/wal_completeness.rs`:**
     - In `error.rs`: `KeyDerivation` (`:22-23`), `InvalidProofSignature` (`:54-55`), `UnsupportedProofVersion` (`:57-58`), `KeyRevoked` (`:63-64`) entfernen; Clippy-Fix `:11` (`doc_lazy_continuation`).
     - In `wal_completeness.rs`: Clippy-Fix `:15` (`doc_lazy_continuation`) + Kommentar `:33` ohne Audit-Chain-Verweis aktualisieren.
- **Tests & Gates:**
  - `cargo clippy -p contextra-crypto --lib --all-targets -- -D warnings` (0 Fehler, 0 Warnungen).
  - `cargo test -p contextra-crypto --lib --locked`.
  - `cargo test -p contextra-store --locked` (WAL- & Erasure-Tests) und `cargo check -p contextra-mcp --locked`.

### `WP-03` — Test-, Bench-, Example- & Fuzz-Konsolidierung (`F0.5`, `R-9`)
- **Ziel:** Abbau der Alt-Tests und Konsolidierung von 31 Testdateien auf **≤ 4 Test-Binaries** (`autotests = false`), Bereinigung von Benches/Examples/Fuzz.
- **Datei-Scope:**
  - **Delete:** `benches/deletion_proof_latency_bench.rs`, `fuzz/fuzz_targets/deletion_proof_tamper.rs`, `fuzz/fuzz_targets/deletion_proof_verify_external_fuzz.rs`, sowie die 22 Legacy-Testdateien (`audit_chain_tests.rs`, `campaign_cov_deletion_proof.rs`, `campaign_cov_revocation_log.rs`, `campaign_j26_hypotheses.rs`, `campaign_mut_j17.rs`, `crypto_crossimpl_python.rs`, `crypto_property_and_invariants.rs`, `crypto_vectors_extended.rs`, `deletion_proof_external_verify_rejects_tamper.rs`, `deletion_proof_hash_collision.rs`, `deletion_proof_negative_and_golden.rs`, `deletion_proof_prefix_collision_proptest.rs`, `deletion_proof_signature_version_serde.rs`, `deletion_proof_v3_validation.rs`, `ed25519_proof_external_verify.rs`, `guarantee_audit_chain_tamper.rs`, `guarantee_deletion_irrecoverable.rs`, `kdf_argon2id.rs`, `kv_crypto_shred_instant_unrecoverable.rs`, `legacy_hmac_collision_property.rs`, `revocation_log_vfs.rs`).
  - **Modify:** `Cargo.toml` (`autotests = false`, `[[bench]]` ohne `deletion_proof_latency_bench`, `[[test]]` für ≤ 4 Binaries), `examples/crypto_standalone.rs` (auf `KeyManager::try_new` + `WalHmac` umstellen), `fuzz/Cargo.toml` (nur `wal_hmac_chain_verify_fuzz`), verbleibende Tests konsolidieren in:
    1. `tests/crypto_suite.rs` (aus `rfc_vectors.rs`, `nonce_reuse.rs`, `nonce_stress.rs`, `namespace_isolation.rs`, `key_separation_and_edge_cases.rs` — ohne `EncryptedWal`)
    2. `tests/wal_suite.rs` (aus `wal_completeness_tests.rs`, `wal_integrity_audit.rs`, `anti_tamper_matrix.rs`)
    3. `tests/proptests_suite.rs` (aus `proptests.rs` ohne `EncryptedWal` + `proptest_wal_hmac_v2_collision.rs`).
- **Tests & Gates:**
  - `./scripts/verify.sh -p contextra-crypto --nextest` (≤ 4 Integrations-Test-Binaries).
  - `cargo check -p contextra-crypto --examples --benches --locked`.
  - `wc -l crates/contextra-crypto/src/*.rs` (Produktions-LOC im Zielkorridor ~830 LOC).

### `WP-04` — `F1.3` `ContextraError`-Sync & Supply-Chain-Abschluss (`F1.3`, `F1.5`, `R-6`, `R-7`)
- **Ziel:** Nachziehen der `Box<str>`-Umstellung von `ContextraError` (`F1.3`) und finales Verifizieren der Advisory-Freiheit nach workspace-weitem `bincode`-Abbau (`F1.5`).
- **Datei-Scope:**
  - **Modify:** `src/error.rs` (`:80-88` `From<CryptoError> for ContextraError`, `:95-124` Unit-Tests), ggf. `Cargo.toml` (`contextra-ports`-Kante gemäß `capabilities.toml` synchron prüfen).
- **Konkrete Schritte:**
  1. In `src/error.rs:84-85`: `ContextraError::InvalidInput(msg.into_boxed_str())` bzw. `ContextraError::invalid_input(...)` und `ContextraError::Crypto(other.to_string().into_boxed_str())` (exakt passend zur `F1.3`-API in `crates/contextra-types/src/error.rs`).
  2. Test assertions `:115,122` entsprechend anpassen (`msg.as_ref() == "bad key"` etc.).
  3. Prüfen, ob `contextra-ports` in `Cargo.toml` noch benötigt wird oder per Erratum/Regel 2 aus `capabilities.toml` + `docs/SPEC.md` §3.1 entfällt.
- **Tests & Gates:**
  - `./scripts/verify.sh -p contextra-crypto`
  - `cargo deny check` (ab `F1.5` mit `advisories.ignore = []`).

---

## 6. Definition of Done (DoD)

1. Alle Legacy-Compliance-Module (`~4.350 LOC`) und `EncryptedWal`/`KmsProvider`/`CloudEgressGuard` sind entfernt; Produktionscode in `src/` liegt im Zielkorridor **~830 LOC** (`D-29`, `E-34`).
2. `Cargo.toml` enthält `default = []`, 0 `RUSTSEC`-Advisories (`ed25519-dalek`/`curve25519-dalek`, `lru`, `bincode` entfernt), `autotests = false` mit ≤ 4 Test-Binaries (`R-9`).
3. Alle 34 Clippy-Fehler (`G-02`) sind beseitigt; `cargo clippy -p contextra-crypto --all-targets -- -D warnings` und `cargo fmt --all --check` sind grün.
4. `KeyManager` nutzt direkt `Zeroizing<[u8; 32]>` (`INV-CRYPTO-ZEROIZE-1`), `ConstantTimeEq` (`INV-CRYPTO-CONSTANT-TIME-1`), `#![forbid(unsafe_code)]`, 0 Panics im Produktionspfad (`R-1`, `R-2`).
5. `./scripts/verify.sh -p contextra-crypto` sowie betroffene Konsumenten (`cargo test -p contextra-store --locked`, `cargo check -p contextra-mcp --locked`) und `cargo deny check` sind grün.
