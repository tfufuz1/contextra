# PLAN.md — `contextra-crypto` (Disjunkte Arbeitspakete)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.2.3 `D-29`, §4 `R-7`/`R-9`, §9 `R0.2`).
> Strikte Regel: Parallele `WP`s berühren disjunkte Dateimengen.

## 1. Schwachstellen- & Optimierungsmatrix
| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Prio | WP |
| --- | --- | --- | --- | --- |
| Legacy-Compliance-Apparat | ~4.350 LOC tote Module (`deletion_proof`, `kv_shredding`, `revocation_log`, `audit_chain`, `ed25519_proof`, `aead`, `dek`, `secret`, `erasure_root`, `anti_tamper`, `kdf`) | Komplett löschen (`git rm`, `D-29`) | **P0** | `WP-01` |
| Supply Chain (`R-7`) | `ed25519-dalek` (`RUSTSEC-2026-0620`), `lru` (`RUSTSEC-2026-0253`), `bincode` (`RUSTSEC-2025-0141`) | Aus `Cargo.toml` entfernen (`ignore = []` in `deny.toml`) | **P0** | `WP-01` |
| `KeyManager` Kopplung | `crypto.rs` nutzt `anti_tamper::VolatileEncryptionKey` & `kdf::KdfHeader` | Direkt `Zeroizing<[u8; 32]>` halten, `try_new_with_kdf`/`derive_deletion_proof_key` entfernen | **P1** | `WP-02` |
| `wal_crypto` Bloat | `KmsProvider`, `LocalKeyManagerKms`, `EncryptedWal`, `CloudEgressGuard` ungenutzt | Aus `wal_crypto.rs` entfernen; nur `WalHmac`, `IntegrityVerifier`, `WalEntrySnapshot` behalten | **P1** | `WP-02` |
| Test- & Bench-Suite | 31 Testdateien (überwiegend für gelöschte Module) + `deletion_proof_latency_bench` | Legacy-Tests/Bench entfernen, verbleibende Tests per `autotests = false` auf ≤ 4 Binaries konsolidieren (`R-9`) | **P2** | `WP-03` |
| Lint- & Doku-Hygiene | Potenzielle Slice-Indexierung `[]`, veraltete `lib.rs`-Doku | `.get(..)`-Sweep, `clippy`, `cargo deny check`, Doku-Sync | **P2** | `WP-04` |

## 2. Disjunkte Arbeitspakete (DAG)

### `WP-01` — Rückbau Legacy-Module (`D-29`, `R0.2`) & Advisory-Deps (`R-7`)
1. **Ziel & DEC:** `docs/SPEC.md` §3.2.3, §4 R-7, §9 `R0.2`, `DEC-01`, `DEC-02`.
2. **Scope:** Delete `src/deletion_proof/`, `src/{kv_shredding.rs, revocation_log.rs, audit_chain.rs, ed25519_proof.rs, aead.rs, dek.rs, secret.rs, erasure_root.rs, anti_tamper.rs, kdf.rs}`; Modify `Cargo.toml` (`default = []`, Features entfernen, `ed25519-dalek`/`lru`/`bincode`/`argon2`/`blake3`/`regex`/`serde`/`serde_json`/`ahash`/`parking_lot` entfernen), `src/lib.rs` (Re-Exports & Header aktualisieren).
3. **Abhängigkeiten:** Depends on: `–` (koordiniert mit `store`/`mcp` `R0.2`/`R0.3` für Alt-Test-Bereinigung) | Unblocks: `WP-02`.
4. **Schritte:** Tote Module löschen; `Cargo.toml` und `lib.rs` auf `crypto`, `error`, `wal_crypto`, `wal_completeness` reduzieren.
5. **Gate:** `cargo check -p contextra-crypto --locked` (nach `WP-02`), `cargo deny check`.

### `WP-02` — `KeyManager`-Entkopplung, `CryptoError` & `wal_crypto`-Slimming
1. **Ziel & DEC:** `DEC-03`, `DEC-04`, `DEC-05`, `DEC-06`.
2. **Scope:** Modify `src/crypto.rs`, `src/wal_crypto.rs`, `src/error.rs`, `src/wal_completeness.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01` | Unblocks: `WP-03`.
4. **Schritte:**
   - In `crypto.rs`: `VolatileEncryptionKey` durch `Zeroizing<[u8; 32]>` ersetzen; `try_new_with_kdf` und `derive_deletion_proof_key` entfernen; `CryptoKey`-Alias beibehalten (`contextra-mcp/src/sandbox.rs`).
   - In `wal_crypto.rs`: `KmsProvider`, `LocalKeyManagerKms`, `EncryptedWal`, `CloudEgressGuard` entfernen; `WalHmac`, `WalEntrySnapshot`, `IntegrityVerifier` behalten.
   - In `error.rs`: `KeyDerivation`, `InvalidProofSignature`, `UnsupportedProofVersion`, `KeyRevoked` entfernen.
5. **Gate:** `cargo test -p contextra-crypto --lib --locked`, `cargo test -p contextra-store --locked` (WAL-Tests), `cargo check -p contextra-mcp --locked`.

### `WP-03` — Test-Konsolidierung (`R-9`) & RFC-Vektor-/Property-Abdeckung
1. **Ziel & DEC:** `docs/SPEC.md` §4 R-9, `DEC-07`.
2. **Scope:** Delete tote Legacy-Tests (`tests/{deletion_proof_*, ed25519_proof_*, revocation_log_*, audit_chain_*, guarantee_*, kv_crypto_shred_*, campaign_*, anti_tamper_matrix.rs}`) und `benches/deletion_proof_latency_bench.rs`; Modify `Cargo.toml` (`autotests = false`), verbleibende `tests/` (`rfc_vectors`, `nonce_reuse`, `nonce_stress`, `wal_completeness_tests`, `wal_integrity_audit`, `proptests`, `namespace_isolation`, `key_separation_and_edge_cases`) auf ≤ 4 Test-Binaries konsolidieren.
3. **Abhängigkeiten:** Depends on: `WP-02` | Unblocks: `WP-04`.
4. **Schritte:** Legacy-Dateien löschen, verbleibende Tests in `tests/crypto_suite.rs` / `tests/wal_suite.rs` bündeln.
5. **Gate:** `cargo test -p contextra-crypto --locked`, `cargo bench -p contextra-crypto --no-run`.

### `WP-04` — Lint-Sweep, `cargo deny check` & Doku-Sync
1. **Ziel & DEC:** `docs/SPEC.md` §4 R-1, R-7, §10 DoD.
2. **Scope:** Modify `src/*.rs` (nur falls Slicing/Clippy-Befunde), `crates/contextra-crypto/*.md`.
3. **Abhängigkeiten:** Depends on: `WP-03` | Unblocks: `–`.
4. **Schritte:** `cargo fmt --all --check`, `cargo clippy -p contextra-crypto --all-targets -- -D warnings`, `cargo deny check`, `wc -l crates/contextra-crypto/src/*.rs` (Ziel ~800 LOC prüfen) und Markdown-Suite aktualisieren.
5. **Gate:** Alle DoD-Checks in `AGENTS.md` §4 grün.
