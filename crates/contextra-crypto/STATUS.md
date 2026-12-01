# STATUS.md — `contextra-crypto` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, HEAD `4769da7a0`).
> Pflege-Regeln → `AGENTS.md` §2. Erledigte Details werden zu einer Zeile verdichtet.

## 1. Gesamtstand
- **Phase:** MSA v3.1 Abgleich abgeschlossen; **0/4 WPs** umgesetzt.
- **Letzter verifizierter Build-/Test-Stand:** Statischer Audit dokumentiert (`docs/SPEC.md` §3.2.3, §4 R-7, §9 `R0.2`); `ed25519-dalek`, `lru`, `bincode` und ~4.350 LOC Legacy-Module liegen noch am `HEAD`.
- **Aktive Blocker:**
  - `R0.2` / `WP-01`: Rückbau von ~4.350 LOC Legacy-Modulen (`D-29`) inkl. `ed25519-dalek`/`lru`/`bincode` (`R-7`) blockiert `cargo deny check` (`advisories.ignore = []`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Rückbau Legacy-Module (`D-29`, `R0.2`) & Advisory-Deps (`R-7`) | **TODO** | – | `Cargo.toml`, `lib.rs`, −12 Module (`deletion_proof/`, `kv_shredding`, `revocation_log`, `audit_chain`, `ed25519_proof`, `aead`, `dek`, `secret`, `erasure_root`, `anti_tamper`, `kdf`) | – | Tote Module & Deps entfernen |
| `WP-02` | `KeyManager` Entkopplung, `CryptoError`-Bereinigung & `wal_crypto`-Slimming | **TODO** | – | `crypto.rs`, `wal_crypto.rs`, `error.rs`, `wal_completeness.rs` | `WP-01` | `Zeroizing<[u8; 32]>` direkt in `KeyManager`, `KmsProvider`/`EncryptedWal`/`CloudEgressGuard` raus |
| `WP-03` | Test-Konsolidierung (`R-9`) & RFC-Vektor-/Property-Abdeckung | **TODO** | – | `Cargo.toml` (`autotests = false`), `tests/`, `benches/` | `WP-02` | Legacy-Tests raus, auf ≤ 4 Test-Binaries bündeln |
| `WP-04` | Lint-Sweep (`[]` → `.get()`), `deny.toml`-Check & Doku-Sync | **TODO** | – | `src/*.rs`, `*.md` | `WP-03` | `cargo deny check` + `clippy` + Doku-Sync |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.1]`: Dokumentationssuite (`API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`, `AGENTS.md`) gemäß `docs/SPEC.md` (MSA v3.1, `D-29`, `R-7`, `R0.2`) neu erstellt.
- `[2026-12-01] [principal-eng] [WP-01 → contextra-store / contextra-mcp]`: `WP-01` muss koordiniert mit `R0.2`/`R0.3` laufen, da `store/src/erasure/` und `store/tests/core/campaign_j42_audit.rs` sowie `mcp/tests/campaign_j42_mcp_audit.rs` noch Alt-Symbole (`AuditChain`, `DeletionProofKeyPair`, `ledger_mac`, `hkdf_expand`) importieren; `mcp/src/sandbox.rs` nutzt weiterhin `CryptoKey::try_new`.
