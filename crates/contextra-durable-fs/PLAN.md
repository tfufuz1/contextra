# PLAN.md — `contextra-durable-fs` (Rückbau- & Migrationsspezifikation)

> Stand: 2026-12-01 · HEAD: 7c4f50b80 · Normative Basis: docs/SPEC.md (MSA v3.2, E-34), docs/ENTSCHEIDUNGEN.md (Rev. 6), TASKS.md · STATUS: DECOMMISSIONING / AUFLÖSUNG
> Entscheidungen `DEC-DFS-xx` → `SPEC.md` §1 · Live-Status → `STATUS.md`.

---

## §1 Verifizierte Ist-Baseline (HEAD `7c4f50b80`)

- **LOC-Inventar (gemessen via `wc -l`):**
  - `src/*.rs`: **1.910 LOC** (`lib.rs` 455, `journal.rs` 436, `scrub.rs` 318, `fault_injector.rs` 300, `vfs.rs` 141, `health.rs` 139, `error.rs` 73, `platform.rs` 48).
  - `tests/*.rs`: **1.264 LOC** über 11 Testdateien (`fault_injector_tests.rs` 310, `scrub_refusal_matrix.rs` 193, `scrub_and_remove.rs` 140, `journal_property_tests.rs` 118, `scrub_journal_tests.rs` 111, `durability_tests.rs` 92, `p03_health_state_tests.rs` 83, `inv_crash_matrix.rs` 73, `journal_crash_resume.rs` 58, `basic.rs` 50, `vfs_conformance.rs` 36).
  - **`src + tests` gesamt:** **3.174 LOC** (identisch zu `docs/SPEC.md` §3.2 Nr. 1 und `D-27`); zusätzlich `benches/fs_bench.rs` (68 LOC) und `examples/durable_ops.rs` (26 LOC) = **3.268 Rust-LOC** (insgesamt 29 Dateien / 3.587 Zeilen inkl. Doku/TOML).
- **Build- & Lint-Status:**
  - Aktuell noch in Root-`Cargo.toml` (`members` Z. 4, `default-members` Z. 26, `[workspace.dependencies]` Z. 54) und `capabilities.toml` (`[crates.contextra-durable-fs]` Z. 40–51, Ring 0 / Klasse A) gelistet.
  - `crates/contextra-durable-fs/Cargo.toml` hat **0** interne `[dependencies]` (nur `thiserror`, `serde`, `tracing`, `crc32fast`; `[dev-dependencies]` nutzt `contextra-testkit`).
  - `src/lib.rs:1` umgeht Workspace-Lints via `#![allow(clippy::disallowed_types, clippy::disallowed_methods)]`.
- **Workspace-Abhängige (verifiziert via `rg "contextra[-_]durable[-_]fs"`):**
  - **0 Produktiv- oder Test-Abhängige** in `crates/**` und `benchmarks/**` (lediglich Doku-Kommentare in `crates/contextra-sys/src/{lib.rs,durability.rs}`).
  - Externe Tooling-Referenzen in `tools/bench_verify.py` (Z. 405, 415: `fsync`-Suite / `fs_bench`) und `tools/contextra_bench_all.py` (Z. 150 `DURABILITY_CRATES`, Z. 1909/1914–1915 `dfs = "contextra-durable-fs"`).

---

## §2 Rückbau- & Migrationsmatrix

| Modul / Datei (`crates/contextra-durable-fs/`) | LOC | Schicksal | Ziel / Begründung (`D-27`, `D-34`, `R-4`) |
|---|---|---|---|
| `src/platform.rs`, `src/vfs.rs`, `src/lib.rs` (`sync_file`, `sync_dir_path`, `generate_tmp_path`, `TmpFileGuard`, `DurableHandle`) | 644 | **Konzeptionell migriert nach `contextra-sys`** | Zentrale OS-Primitiven in `crates/contextra-sys/src/durability.rs` (`DirLock` via `File::try_lock` auf `.dirlock` **ohne** Unlink-on-Drop, `write_atomic` `.{ziel}.{pid}.{counter}.tmp`, `sync_dir` mit `DirSyncUnavailable` auf Windows, `PlatformCaps`, `WP R1.1`); Test-Seam im Workspace bleibt `Vfs`/`StoreIo` (`contextra-ports`, `contextra-testkit`). |
| `src/health.rs` (`HealthState`, `AtomicHealthState`, `INV-FSYNC-1`) | 139 | **Vertrag migriert / Datei gelöscht** | `INV-FSYNC-1` (irreversibles Handle-Poisoning nach fehlgeschlagenem `fsync`/`sync_dir` nach `rename`) wird zentral über `ContextraError::Poisoned` (`R-6` in `contextra-types`) sowie `contextra-sys::DurableFile` / `contextra-store::flusher` durchgesetzt. |
| `src/scrub.rs` + `tests/{scrub_and_remove,scrub_journal_tests,scrub_refusal_matrix}.rs` | 762 | **Ersatzlos gelöscht** | Gehört zum gestrichenen Compliance-/Scrub-Apparat (`D-34` Rev. 6, `docs/SPEC.md` §1 & §3.2 Nr. 2). |
| `src/fault_injector.rs` | 300 | **Ersatzlos gelöscht** | Redundant zu `CrashVfs`/`FaultVfs` (`contextra-testkit`) und `contextra-sys` `fault-injection`. |
| `src/journal.rs`, `src/error.rs` | 509 | **Ersatzlos gelöscht** | Persistentes Journal liegt in `contextra-store` (`wal/` bzw. `erasure/journal.rs`). |
| `tests/{basic,durability_tests,fault_injector_tests,inv_crash_matrix,journal_crash_resume,journal_property_tests,p03_health_state_tests,vfs_conformance}.rs` | 820 | **Ersatzlos gelöscht** | Neue gezielte Contention-/Crash-/Poisoning-Tests für `DirLock`, `write_atomic`, `sync_dir` entstehen in `crates/contextra-sys/tests/integration_tests.rs` (`WP R1.1`). |
| `benches/fs_bench.rs`, `examples/durable_ops.rs`, `Cargo.toml`, `capabilities.fragment.toml`, Doku (`*.md`) | 94+ | **Ersatzlos gelöscht** | Entfallen mit dem Crate; `fsync`-Checks in `tools/bench_verify.py` und `tools/contextra_bench_all.py` werden bereinigt. |

---

## §3 Vorbedingungen & Cross-Crate-Abhängigkeiten

1. **Sofortige Löschbarkeit in `R0.2` (`0` Abhängige):** Da kein Crate im Workspace von `contextra-durable-fs` abhängt, kann `git rm -r crates/contextra-durable-fs/` in `WP R0.2` (nach `R0.1`) direkt ohne vorherige API-Migration ausgeführt werden.
2. **Tooling-Synchronisation (`R0.2`):** Vor oder im selben Commit wie `git rm -r` müssen `tools/bench_verify.py` (Z. 405, 415) und `tools/contextra_bench_all.py` (Z. 150, 1909–1915) von `"contextra-durable-fs"` / `"durable-fs"` entkoppelt werden, damit Benchmark-/Fsync-Läufe kein entferntes Package anfordern.
3. **Nachgelagerter Ausbau in `contextra-sys` (`WP R1.1` / `contextra-sys` `WP-02`):** `DirLock` (`std::fs::File::try_lock()` auf `.dirlock` ohne Unlink-on-Drop), `write_atomic`, `sync_dir` (`ContextraError::DirSyncUnavailable` auf Windows) und `PlatformCaps` werden in `R1.1` zentral in `contextra-sys` verankert (`docs/SPEC.md` §4 `R-4`, `D-27`).
4. **Doku-Hygiene in `contextra-sys`:** Kopfkommentare in `crates/contextra-sys/src/{lib.rs,durability.rs}` (Referenzen auf `contextra-durable-fs`) werden mit bereinigt.

---

## §4 Chirurgische Arbeitspakete (`WP-xx`)

### `WP-DFS-01` — Vollständiger Rückbau von `crates/contextra-durable-fs/` (`TASKS.md`: `R0.2` / `D-27`)
- **Depends on:** `R0.1` · **Unblocks:** `R1.1` (saubere Single-Source-Primitiven in `contextra-sys`)
- **Scope:**
  - **Delete:** `crates/contextra-durable-fs/` (komplettes Verzeichnis)
  - **Modify:** `Cargo.toml` (Root), `capabilities.toml`, `Cargo.lock`, `tools/bench_verify.py`, `tools/contextra_bench_all.py`, `crates/contextra-sys/src/{lib.rs,durability.rs}` (Kommentare)
- **Exakte Ausführungsschritte:**
  1. Verbleibende Referenzen prüfen:
     ```bash
     rg -n "contextra[-_]durable[-_]fs" Cargo.toml capabilities.toml crates/ benchmarks/ tests/ tools/ .github/
     ```
  2. Crate entfernen:
     ```bash
     git rm -r crates/contextra-durable-fs/
     ```
  3. Root-`Cargo.toml` bereinigen: `"crates/contextra-durable-fs"` aus `members` (Z. 4) und `default-members` (Z. 26) sowie `contextra-durable-fs = { path = "crates/contextra-durable-fs" }` aus `[workspace.dependencies]` (Z. 54) entfernen.
  4. `capabilities.toml` bereinigen: gesamten Abschnitt `[crates.contextra-durable-fs]` (Z. 40–51) entfernen.
  5. `tools/bench_verify.py` (Z. 405, 415) und `tools/contextra_bench_all.py` (Z. 150, 1909–1915) auf `contextra-sys` bzw. ohne `contextra-durable-fs` umstellen; Kommentare in `crates/contextra-sys/src/{lib.rs,durability.rs}` aktualisieren; `Cargo.lock` aktualisieren (`cargo check --workspace`).
- **Post-Removal-Gate (`R0.2`):**
  ```bash
  rg -n "contextra[-_]durable[-_]fs" Cargo.toml capabilities.toml crates/ benchmarks/ tests/ tools/ .github/   # erwartet: 0 Treffer
  ./scripts/verify.sh --workspace --deny
  # (entspricht: cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace --locked && cargo deny check)
  ```

---

## §5 Abnahmekriterien (DoD nach Entfernung)

1. `crates/contextra-durable-fs/` existiert im Repository nicht mehr; `rg "contextra[-_]durable[-_]fs"` über Code, Configs, Workflows und Tools liefert **0 Treffer**.
2. Root-`Cargo.toml`, `capabilities.toml` und `Cargo.lock` sind konsistent; `tests/arch` (Layering-Gate gegen `capabilities.toml`) ist grün.
3. `./scripts/verify.sh --workspace --deny` läuft mit Exit-Code `0` durch.
4. Übergabe an `R1.1` (`contextra-sys` `WP-02`): `DirLock`, `write_atomic`, `sync_dir` und `PlatformCaps` stehen als Nachfolgepaket in `crates/contextra-sys/STATUS.md` bereit.
