# STATUS.md — `contextra-types`

> **Stand:** 2026-12-01 · **HEAD:** `7c4f50b80` · Live-Board, 1:1 synchron zu `PLAN.md` und `TASKS.md`.

## Gesamtstand
- **Phase:** Spezifikation auf `docs/SPEC.md` (MSA v3.2, `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6) und `HEAD 7c4f50b80` aktualisiert; Umsetzung über `R0.1`, `R0.3a`, `R1.1`, `R1.2`, `R2.4`.
- **Verifiziert am HEAD `7c4f50b80`:** `cargo fmt -p contextra-types -- --check` rot (`G-01`); `bincode` (`RUSTSEC-2025-0141`) in `Cargo.toml:24` aktiv; `ContextraError` ≥ 72 B (ohne `size_of <= 24`-Assert); `DurabilityMode` noch nicht in `types`; `TenantId::DEFAULT == Self(0)` (`SYSTEM`); alle 68 in `G-04` gemeldeten `.unwrap()`/`.expect()` liegen in `#[cfg(test)]`.
- **Aktive Blocker / Warnungen:** `ContextraError` > 24 B (`R-6`), `bincode` (`R-7`), `TenantId::DEFAULT == SYSTEM` (`D-37`), 12 Test-Binaries ohne `autotests = false` (`R-9`).

## Work-Package-Board
| WP-ID | `TASKS`-Ref | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| `WP-01` | `R0.1` | `fmt` & Test-Binary-Konsolidierung (`≤ 6`) | TODO | – | `Cargo.toml`, `src/erasure.rs`, `tests/*.rs` | – | Mit `R0.1` starten |
| `WP-02` | `R0.3a` | Erasure-Typen entschlacken (`D-34` Rev. 6) | TODO | – | `src/{erasure,ids,refs,witness,lib}.rs`, `tests/erasure_types.rs` | `WP-01` | Altlasten raus; Kern (`ErasureId`, `Erased`, `ScanMethod`, `RequestContext`) behalten |
| `WP-03` | `R1.1` | `ContextraError` ≤ 24 B & `bincode` raus | TODO | – | `Cargo.toml`, `src/{error,error_dto,schema,erasure,lib}.rs`, `tests/*.rs` | `WP-02` | `Box<str>` + `Box<...Detail>` + Assert + 3 neue Varianten |
| `WP-04` | `R1.1`/`R1.2` | `DurabilityMode::{Synced,Buffered,MemoryOnly}` | TODO | – | `src/types/domain/{document,mod}.rs`, `src/lib.rs`, `tests/*.rs` | `WP-03` | Vorlauf für `contextra-store` `R1.2` (`S-04`) |
| `WP-05` | `R2.4` | `TenantId::DEFAULT = TenantId(1)` (`D-37`) | TODO | – | `src/types/domain/ids.rs`, `tests/*.rs` | `WP-04` | Mit `R2.4` (`engine` `t:1:`-Migration) ausrollen |

## Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Spec/HEAD 7c4f50b80] [WP-02..WP-05]`: Jede Änderung an `ContextraError`, `erasure`, `DurabilityMode` oder `TenantId::DEFAULT` erfordert `./scripts/verify.sh --workspace` (`AGENTS.md` §5) und `cargo test -p contextra-types --features docid-128 --locked`.
- `[2026-12-01] [Spec/HEAD 7c4f50b80] [WP-04]`: `DurabilityMode` liegt am HEAD noch in `contextra-store/src/lsm/config.rs:12` (`Full`/`WalNoHmac`/`MemoryOnly`) und `contextra/src/performance_profile.rs`; `WP-04` zieht die kanonische Definition nach `contextra-types` (`docs/SPEC.md` §6.2).
- `[2026-12-01] [Spec/HEAD 7c4f50b80] [WP-05]`: Umstellung `TenantId::DEFAULT = TenantId(1)` muss im selben Schritt mit `contextra-engine` (`R2.4` Legacy-Migration ungescopeter Keys nach `t:1:`) erfolgen.
