# STATUS.md — `contextra-crypto` (Live-Board)

> **Stand:** 2026-12-01 · **Basis-HEAD:** `7c4f50b80` · **Ring / Klasse / Reife:** Ring 0 / Klasse A / `beta`
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. `E-34`: §3.1, §3.2 #3, §4 `R-6`/`R-7`/`R-9`, §9 `R0.1`/`R0.2`/`R1.1`/`R1.3`). Details: [`PLAN.md`](PLAN.md).

## 1. Gesamtstand
- **Phase:** Planungs- & Evidenz-Sync abgeschlossen (`HEAD 7c4f50b80`); **0/4 WPs** umgesetzt.
- **Evidenz (`evidence/bench-20261201T030735Z-868a64362/`):**
  - `build__crypto__crypto_benchmarks` = `PASS` (56,6 s); `build__crypto__deletion_proof_latency_bench` = `PASS` (46,5 s).
  - `stress__crypto`, `bench__crypto__*`, `loom__crypto`, `fuzz__crypto__*` = `ABGEBROCHEN` (Benutzer-Abbruch / Swap-Gate).
  - `unsafe = 0` (`037_unsafe_inventar.log:5`, `#![forbid(unsafe_code)]`); `panic_flaeche` (`038_panic_flaeche.log:23`) meldet `unwrap = 1` (Doc-Kommentar `src/deletion_proof/verifier.rs:104`, real **0** Produktions-Panics).
  - `clippy` (`040_clippy.log:5-408`, `G-02`) = **`FAIL` (34 Fehler):** 26 Fehler in den in `R0.2` zu löschenden Legacy-Modulen (~4.346 LOC) + 8 Fehler in verbleibenden Kernmodulen (`crypto.rs:19,183`, `error.rs:11`, `wal_completeness.rs:15`, `wal_crypto.rs:19,442,444,449,490`).
  - `cargo deny` / `cargo audit` (`042_deny.log`, `043_audit.log`): `RUSTSEC-2026-0620` (`curve25519-dalek` über `ed25519-dalek`), `RUSTSEC-2026-0253` (`lru`), `RUSTSEC-2025-0141` (`bincode`).
  - `002_workspace_metadata.log:4`: `35 Ziele` (darunter 31 Test-Binaries in `tests/`).
- **Aktive Blocker:**
  - `R0.2` (`WP-01` + `WP-02`): Rückbau der ~4.350 LOC Legacy-Module (`D-29`) & Advisory-Deps (`R-7`) sowie Fix der 8 verbleibenden Clippy-Fehler (`G-02`) blockieren `clippy --workspace` und `cargo deny check`.

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Rückbau Legacy-Module (`D-29`, `R0.2`) & Advisory-Deps (`R-7`) | **TODO** | – | `Cargo.toml`, `src/lib.rs`, −11 Module (`deletion_proof/`, `kv_shredding`, `revocation_log`, `audit_chain`, `ed25519_proof`, `aead`, `dek`, `secret`, `erasure_root`, `anti_tamper`, `kdf`) | – (`R0.2` koordiniert mit `store`/`mcp`) | Tote Module & Deps (`ed25519-dalek`, `lru`, `bincode`, `argon2`, `blake3`, `regex`, `serde*`, `ahash`, `parking_lot`, `tracing`) entfernen; `default = []` |
| `WP-02` | Kernmodul-Entkopplung & Clippy-`G-02`-Sanierung (`R0.2`, `E-34`) | **TODO** | – | `src/{crypto,wal_crypto,error,wal_completeness}.rs` | `WP-01` | `Zeroizing<[u8; 32]>` in `KeyManager`, `hkdf_expand`/`ledger_mac` nach `crypto.rs`, KMS/`EncryptedWal`/`CloudEgressGuard` raus, 8 Clippy-Fehler fixen |
| `WP-03` | Test-, Bench-, Example- & Fuzz-Konsolidierung (`R0.1`, `R-9`) | **TODO** | – | `Cargo.toml` (`autotests = false`), `tests/`, `benches/`, `examples/`, `fuzz/` | `WP-02` | 22 Legacy-Tests + `deletion_proof_*` Bench/Fuzz raus; Rest auf ≤ 4 Binaries bündeln |
| `WP-04` | `R1.1` `ContextraError`-Sync & Supply-Chain-Abschluss (`R-6`, `R-7`) | **TODO** | – | `src/error.rs`, ggf. `Cargo.toml` | `WP-02`, `R1.1` (`contextra-types`), `R1.3` | `From<CryptoError> for ContextraError` auf `Box<str>` anpassen; `cargo deny check` (`ignore = []`) prüfen |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Implementer] [HEAD 7c4f50b80]:` `PLAN.md` und `STATUS.md` mit Evidenz aus `bench-20261201T030735Z-868a64362` (exakte 34 Clippy-Fehler `G-02`, 35 Ziele, `038_panic_flaeche`, `042_deny`/`043_audit`) und `docs/SPEC.md` (MSA v3.2 + `E-34`) synchronisiert.
- `[2026-12-01] [Handoff → contextra-store / contextra-mcp (`R0.2`/`R0.3a`)]:`
  - **Erhalten (`E-34`):** `hkdf_expand` & `ledger_mac` (~30 LOC) bleiben für `crates/contextra-store/src/erasure/mod.rs:398,400,1413,1574,1577`; `CryptoKey` (`KeyManager`-Alias) bleibt für `crates/contextra-mcp/src/sandbox.rs:266,279,301,309`; `WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot`, `verify_wal_chain_completeness` bleiben für `contextra-store/src/wal/*` & `lsm/recovery.rs:423`.
  - **Cleanup in `R0.2` nötig:** `crates/contextra-store/tests/core/campaign_j42_audit.rs:5` (`AuditChain`, `DeletionProofKeyPair`) und `crates/contextra-mcp/tests/campaign_j42_mcp_audit.rs:4` (`AuditChain`) importieren gelöschte Symbole; `crates/contextra-store/src/erasure/ledger.rs:348,388` fällt in `R0.3a` weg.
- `[2026-12-01] [Handoff → contextra-types (`R1.1`)]:` Nach Umstellung von `ContextraError::{InvalidInput, Crypto}` auf `Box<str>` (`size_of <= 24 B`) folgt `WP-04` (`src/error.rs:80-88,115,122`).
- `[2026-12-01] [Handoff → Repo-Hygiene]:` `crates/contextra-crypto/AGENTS.md` (außerhalb dieses Edit-Scopes) verweist in Zeile 4 noch auf eine ältere SPEC-Revision (bei nächster Berührung auf MSA v3.2 aktualisieren).
