# STATUS.md — `contextra-sync` (Live-Board)

> **Stand:** 2026-12-01 · **Basis-HEAD:** `7c4f50b80`
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 Nr. 4, §4 `R-2`/`R-3`/`R-5`, §8.1, §9 `R1.2`/`R4.1`).
> **Pflege-Regeln:** `AGENTS.md` §2 · Implementierungsdetails: [`PLAN.md`](PLAN.md).

## 1. Gesamtstand
- **Phase:** MSA v3.2 Abgleich am `HEAD 7c4f50b80` abgeschlossen; **0/2 WPs** umgesetzt (`R1.2` / `R4.1` offen).
- **Verifizierter Ist-Stand (`HEAD 7c4f50b80`):**
  - `cargo fmt -p contextra-sync -- --check`: **0 Diff-Zeilen**.
  - `cargo clippy -p contextra-sync --all-targets -- -D warnings`: **PASS** (0 Fehler/Warnungen).
  - `cargo test -p contextra-sync --locked`: **3/3 PASS** (`tests/facade.rs`; `0` Unit-, `0` Doc-Tests).
  - `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom cargo test -p contextra-sync --locked`: **1/1 PASS** (`tests/loom_facade.rs`).
  - `#![forbid(unsafe_code)]` aktiv (`src/lib.rs:12`); `may_depend_on = []` (`capabilities.toml:191`).
- **Aktive Blocker / Offene Lücken:**
  - `SY-01` (`WP-01` / `R1.2`): `RwLock::try_read` / `RwLock::try_write` fehlen unter `cfg(loom)` (`src/lib.rs:58-73`), blockieren u. a. die Umstellung von `contextra-mvcc/src/tx_buffer.rs:693` von direktem `parking_lot` auf `contextra-sync`.
  - `SY-02` (`WP-01` / `R1.2`): `contextra-store` nutzt noch `crates/contextra-store/src/sync.rs` (38 LOC) statt `contextra-sync` in `crates/contextra-store/Cargo.toml` (`docs/SPEC.md` §3.1, §3.2 Nr. 4).
  - `SY-03` (`WP-02` / `R1.2`/`R4.1`): Loom-Testlauf (`RUSTFLAGS="--cfg loom" cargo test -p contextra-sync --locked`) ist noch nicht in `.github/workflows/ci.yml` verdrahtet (`§8.1`).

## 2. Work-Package-Board

| WP-ID | Workspace-Ref | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| `WP-01` | `R1.2` | `RwLock::try_{read,write}`-Parität & Ablösung `store/src/sync.rs` (`D-02`, `R-5`) | **TODO** | – | `src/lib.rs`, `tests/{facade,loom_facade}.rs` *(+ Cross-Crate `R1.2`: −`store/src/sync.rs`, `store/{Cargo.toml,src/*}`, `mvcc/src/{tx_buffer,ssi}.rs`)* | – | `try_read`/`try_write` unter `cfg(loom)` + Tests ergänzen; `store`/`mvcc` im `R1.2`-PR umstellen |
| `WP-02` | `R1.2` / `R4.1` | Loom-Gate in CI (`§8.1`) & Gesamtnachweis (`R4.1`) | **TODO** | – | `.github/workflows/ci.yml`, `tests/loom_facade.rs` | `WP-01` | Loom-Testlauf in CI-Matrix aufnehmen und in `R4.1` als `PASS` belegen |

## 3. Verifizierte Evidenz- & Benchmark-Marker
- `cargo test -p contextra-sync --locked` (`HEAD 7c4f50b80`): **3/3 PASS** (`tests/facade.rs`).
- `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom cargo test -p contextra-sync --locked` (`HEAD 7c4f50b80`): **1/1 PASS** (`tests/loom_facade.rs`).
- `cargo clippy -p contextra-sync --all-targets -- -D warnings` & `cargo fmt -p contextra-sync -- --check` (`HEAD 7c4f50b80`): **PASS**.
- `evidence/bench-20261201T030735Z-868a64362/summary.md:99,337`: `loom__sync` war im abgebrochenen Gesamtlauf `ABGEBROCHEN` (Strg-C) — erneuter Gesamtnachweis erfolgt in `R4.1` (`WP-02`).

## 4. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [sync-plan-sync] [HEAD 7c4f50b80]`: `PLAN.md` und `STATUS.md` vollständig auf `docs/SPEC.md` (MSA v3.2, §3.1, §3.2 Nr. 4, §8.1, `R1.2`/`R4.1`) und verifizierte Test-/Loom-Evidenz am `HEAD 7c4f50b80` umgestellt.
- `[2026-12-01] [sync → contextra-store]` (`WP-01` / `R1.2`): Nach Ergänzung von `RwLock::{try_read, try_write}` ist `contextra-sync` funktional vollständig für `store` (`erasure/gate.rs`, `memtable.rs`, `lsm/*`, `wal/*`, `LeaderCancelGuard::drop`) und `mvcc` (`tx_buffer.rs`, `ssi.rs`); `store/src/sync.rs` (38 LOC) entfällt im `R1.2`-PR. `Condvar` (0 Aufrufer) und `const`-Atomics (z. B. `util.rs:124` `TEMP_FILE_COUNTER`) bleiben bewusst außerhalb der Loom-Fassade.
- **Hinweis für Folgelauf:** `crates/contextra-sync/{AGENTS.md,API.md,SPEC.md}` verweisen im Kopf noch auf frühere MSA-Stände und sind bei Umsetzung von `WP-01` synchron auf MSA v3.2 + `try_read`/`try_write` zu ziehen (aktuell außerhalb dieses Datei-Scopes).
