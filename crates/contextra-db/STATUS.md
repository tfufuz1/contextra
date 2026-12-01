# STATUS.md — `contextra-db` (Live-Board)

> Stand: 2026-12-01 · HEAD: `7c4f50b80` · Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2, `E-34`), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) (Rev. 6, `D-28`, `D-30`), [`TASKS.md`](../../TASKS.md) · **STATUS: DECOMMISSIONING / AUFLÖSUNG**

---

## 1. Gesamtstand

| Feld | Wert |
|---|---|
| Phase | **DECOMMISSIONING (`R2.4` / `D-28`)** — Crate eingefroren, Auflösung & Konsolidierung in `WP R2.4` |
| Basis-HEAD | `7c4f50b80` (MSA v3.2, `E-34`) |
| Verifizierte LOC | `2.089` `src/` (`123` Shim + `740` Tests in `lib.rs`, `1.226` tote Module) + `10.357` `tests/` (45 Dateien) + `359` `examples/` + `86` `fuzz/` = **12.891 Rust-LOC** |
| Workspace-Abhängige | `crates/contextra`, `benchmarks/contextra-bench`, Root-`benchmarks/*.rs`, `tests/arch`, `tests/unsafe_islands.rs`, `deny.toml`, `capabilities.toml` |
| Aktive Blocker | Wartet auf Abschluss von `R2.1`, `R2.2`, `R2.3a`, `R2.3b` (`TASKS.md`) sowie `contextra-checkpoint` `WP-10` (`checkpoint_lsm_restore.rs`) |

---

## 2. Work-Package-Board (1:1 synchron zu `PLAN.md`)

| WP-ID | TASKS-Ref | Titel | Status | Owner/Lock | Scope | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| **WP-DB-01** | `R2.4` | Test-Triage, Migration & `R-9`-Konsolidierung nach `crates/contextra/tests/` | `TODO` | – | `crates/contextra-db/{src/lib.rs, tests/*}`, `crates/contextra/{Cargo.toml, tests/*}` (inkl. `checkpoint_lsm_restore.rs`) | `R2.1`, `R2.2`, `R2.3a`, `R2.3b` | 40 Kern-Testdateien + 27 `lib.rs`-Tests (+ `checkpoint_lsm_restore.rs`) auf `contextra_engine` umstellen & in ≤ 4–8 Binaries (`R-9`) konsolidieren |
| **WP-DB-02** | `R2.4` | Konsumenten, Benchmarks & `QueryRewriter` direkt auf `contextra-engine` umhängen (`D-28`) | `TODO` | – | `crates/contextra/{Cargo.toml, src/*, tests/llm_query_rewriter.rs}`, `crates/contextra-ports/` (opt.), `benchmarks/contextra-bench/**`, `benchmarks/*.rs` | `WP-DB-01` | `QueryRewriter` auslagern; alle `contextra_db::`-Imports in `contextra` & `benchmarks` ersetzen |
| **WP-DB-03** | `R2.4` | `crates/contextra-db/` entfernen (`git rm -r`), `Cargo.toml`/`capabilities.toml`/`deny.toml` bereinigen (`D-28`) | `TODO` | – | `crates/contextra-db/**` (del), `Cargo.toml`, `capabilities.toml`, `deny.toml`, `Cargo.lock`, `tests/{arch,unsafe_islands}.rs`, `tools/{generate_interface_spec,contextra_bench_all}.py` | `WP-DB-01`, `WP-DB-02` | `git rm -r crates/contextra-db/`, Configs/Arch-Gates synchronisieren & `./scripts/verify.sh --workspace --nextest` |

---

## 3. Handoffs an Ziel-Crates

- **→ `crates/contextra` (`WP-02` & `WP-04` in `crates/contextra/PLAN.md`, `D-28` / `R-9`):** Übernimmt die direkte Abhängigkeit auf `contextra-engine` (`Cargo.toml`, `src/{lib,builder,agent_memory,query_rewriter}.rs`), verortet den `QueryRewriter`-Trait (in `contextra-ports` oder `src/query_rewriter.rs`) und integriert die 40 erhaltenswerten Testdateien + 27 `lib.rs`-Tests + `checkpoint_lsm_restore.rs` konsolidiert in `crates/contextra/tests/`.
- **→ `crates/contextra-engine` (`TASKS.md` `R2.4`):** Stellt den kanonischen Keyspace (`TenantId::DEFAULT = TenantId(1)`, `D-37`), `FilterIndex`, `PinGuard`, `Vector ∥ Text`, gewichtetes RRF (`1.0 / 0.65 / 0.35`), 1× Hydration und atomares `relate_*` (`§7.2`) direkt für `contextra` und `contextra-bench` bereit.
- **→ `crates/contextra-checkpoint` (`WP-10` in `crates/contextra-checkpoint/PLAN.md`):** Falls `checkpoint_lsm_restore.rs` vor `R2.4` in `crates/contextra-db/tests/` angelegt wird, erfolgt die Überführung nach `crates/contextra/tests/` zwingend in `WP-DB-01` (keine Löschung ohne Migration).
- **→ `benchmarks/contextra-bench` (`TASKS.md` `R2.4`):** Hängt `Cargo.toml`, `src/main.rs`, `src/beir_eval.rs` und `src/bin/scale_100k.rs` (sowie Root-`benchmarks/*.rs`) direkt auf `contextra-engine` bzw. `contextra` um.
- **→ `crates/contextra-db` (intern):** **Keine** neuen Features, Exports oder Workarounds mehr in diesem Crate anlegen; `homeostat`, `pid_latency_controller`, `multistep` und `volatile_vault` werden ersatzlos gelöscht.
