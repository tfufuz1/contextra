# STATUS.md — `contextra-durable-fs` (Live-Board)

> Stand: 2026-12-01 · HEAD: `7c4f50b80` · Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2, `E-34`), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) (Rev. 6, `D-27`), [`TASKS.md`](../../TASKS.md) · **STATUS: DECOMMISSIONING / AUFLÖSUNG**

---

## 1. Gesamtstand

| Feld | Wert |
|---|---|
| Phase | **DECOMMISSIONING (`R0.2` / `D-27`)** — Crate eingefroren, vollständiges `git rm -r` in `WP R0.2` |
| Basis-HEAD | `7c4f50b80` (MSA v3.2, `E-34`) |
| Verifizierte LOC | `1.910` `src/` + `1.264` `tests/` = **3.174 LOC** (`3.268` inkl. Bench/Example) |
| Workspace-Abhängige | **0** in `crates/**` & `benchmarks/**` (nur Tooling-Verweise in `tools/{bench_verify,contextra_bench_all}.py`) |
| Aktive Blocker | Keine (`R0.1` vorgeschaltet laut `TASKS.md`) |

---

## 2. Work-Package-Board (1:1 synchron zu `PLAN.md`)

| WP-ID | TASKS-Ref | Titel | Status | Owner/Lock | Scope | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| **WP-DFS-01** | `R0.2` | Vollständiger Rückbau von `crates/contextra-durable-fs/` (`D-27`) | `TODO` | – | `crates/contextra-durable-fs/**` (del), `Cargo.toml`, `capabilities.toml`, `Cargo.lock`, `tools/{bench_verify,contextra_bench_all}.py`, `crates/contextra-sys/src/{lib,durability}.rs` | `R0.1` | `git rm -r crates/contextra-durable-fs/`, Configs/Tools bereinigen & `./scripts/verify.sh --workspace --deny` |

---

## 3. Handoffs an Ziel-Crates

- **→ `crates/contextra-sys` (`WP-02` / `TASKS.md` `R1.1`):** Übernimmt die produktive OS-Primitiven-Verantwortung (`DirLock` via `std::fs::File::try_lock()` auf `.dirlock` **ohne** Unlink-on-Drop, `write_atomic` mit Schema `.{zieldatei}.{pid}.{atomic_counter}.tmp`, `sync_dir` mit typisiertem `ContextraError::DirSyncUnavailable` auf Windows, `PlatformCaps`).
- **→ `crates/contextra-types` (`TASKS.md` `R1.1`):** Stellt `ContextraError::Poisoned` (`INV-FSYNC-1`) und `ContextraError::DirSyncUnavailable` (`R-4`, `R-6`) bereit.
- **→ `crates/contextra-durable-fs` (intern):** **Keine** neuen Features, Bugfixes oder Refactorings in diesem Crate durchführen; ausschließlich vollständige Entfernung in `R0.2`.
