# STATUS.md — `contextra-sys` (Live-Board)

> **Stand:** 2026-12-01 · **Basis-HEAD:** `7c4f50b80`
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 `D-27`/`D-30`, §4 `R-1`/`R-2`/`R-4`/`R-6`, §8.1, §8.3, §9 `R0.2`/`R1.1`/`R4.1`).
> **Pflege-Regeln:** `AGENTS.md` §3 · Implementierungsdetails: [`PLAN.md`](PLAN.md).

## 1. Gesamtstand
- **Phase:** MSA v3.2 Abgleich am `HEAD 7c4f50b80` abgeschlossen; **0/3 WPs** umgesetzt (`R0.2` / `R1.1` / `R4.1` offen).
- **Verifizierter Ist-Stand (`HEAD 7c4f50b80`):**
  - `cargo fmt -p contextra-sys -- --check`: **0 Diff-Zeilen**.
  - `cargo clippy -p contextra-sys --no-deps --all-targets -- -D warnings`: **PASS** (0 Fehler). *Hinweis:* ohne `--no-deps` scheitert Clippy aktuell an 5 vorbestehenden Fehlern in `dev-dependency` `contextra-testkit` (`canary.rs:250`, `fault_vfs.rs:253`, `bench_support.rs:18,48,87`).
  - `cargo test -p contextra-sys --locked`: **42/42 PASS** (`33/33` Unit, `8/8` Integration, `1/1` Doc-Test; inkl. der in `R0.2` zu löschenden `mlock`/`vault`-Tests).
  - `unsafe`-Fläche in `src/`: **23** Blöcke (`acl_win32.rs`: 7, `durability.rs`: 4, `mmap.rs`: 1, `posix.rs`: 5 prod + 1 test, `mlock.rs`: 5, `vault.rs`: 1) → schrumpft nach `R0.2` auf **17**.
  - `crates/contextra-db/src/volatile_vault.rs:26` nutzt bereits `include!("vault_sys.inc")` (0 produktive Aufrufer von `vault.rs`/`mlock.rs`).
- **Aktive Blocker / Offene Defekte:**
  - `D-30` (`WP-01` / `R0.2`): `src/vault.rs` (297 LOC) + `src/mlock.rs` (306 LOC) = **603 LOC** toter `unsafe`-Code sowie `pub mod mem` und `Error::MemoryLockFailed` noch vorhanden.
  - `D-27` / `R-4` (`WP-02` / `R1.1`): `DirLock` (`File::try_lock()` auf `.dirlock`, ohne Unlink-on-Drop), `write_atomic` (`.{zieldatei}.{pid}.{atomic_counter}.tmp` + `INV-FSYNC-1`), `sync_dir`, `PlatformCaps` und `fault-injection`-Feature fehlen noch; `durable_flush_dir` gibt auf Windows still `Ok(())` zurück (`src/durability.rs:176-180`).
  - `G-04` / `M-04` (`WP-03` / `R1.1`): `benches/sys_bench.rs:72-77` (vormals `:67`) schreibt `write_all_durable_4k` ohne `seek(0)` auf `tempfile::tempdir()` (`/tmp`) → `StorageFull`-Panic & `212.46 ns`-`tmpfs`-Artefakt.
  - `E-DOC-05` (`WP-03`): Veraltete `docs/SPEC.md §7.7`-Kommentare in `src/{acl_win32,durability,mmap,posix}.rs` und veraltete Crate-Verweise in `src/lib.rs:17-22`.

## 2. Work-Package-Board

| WP-ID | Workspace-Ref | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| `WP-01` | `R0.2` | Entfernung `vault.rs` & `mlock.rs` (`D-30`) | **TODO** | – | −`src/vault.rs`, −`src/mlock.rs`, `src/{lib,error}.rs`, `tests/integration_tests.rs`, `examples/sys_primitives.rs`, `benches/sys_bench.rs` | – | `vault.rs`/`mlock.rs`, `pub mod mem` und `Error::MemoryLockFailed` löschen |
| `WP-02` | `R1.1` | `DirLock`, `write_atomic`, `sync_dir` (`DirSyncUnavailable`), `PlatformCaps` & `fault-injection` (`D-27`, `R-4`) | **TODO** | – | `Cargo.toml`, `src/{durability,error,lib}.rs`, `tests/integration_tests.rs`, `tools/check_release_without_fault_code.sh` | `WP-01` (+ Workspace `R0.2`) | `DirLock` (ohne Unlink), `write_atomic`, `sync_dir`, `PlatformCaps`, Feature-Gate umsetzen |
| `WP-03` | `R1.1` / `R4.1` | `sys_bench.rs`-Fix (`StorageFull`/`BENCH_DATA_DIR`), `E-DOC-05`, `// SAFETY:`-Audit & Miri-Smoke | **TODO** | – | `benches/sys_bench.rs`, `src/{acl_win32,durability,mmap,posix,lib}.rs` | `WP-01` | `seek(0)` + `BENCH_DATA_DIR` in `sys_bench.rs`, `§7.7`-Kommentare bereinigen, Miri-Check |

## 3. Verifizierte Evidenz- & Benchmark-Marker
- `cargo test -p contextra-sys --locked` (`HEAD 7c4f50b80`): `33` Unit + `8` Integration + `1` Doc-Test = **42/42 PASS**; `cargo fmt --check`: **0 Diffs**; `cargo clippy --no-deps --all-targets -- -D warnings`: **PASS**.
- `evidence/bench-20261128T032417Z-ff2c2a41c/logs/038_bench__sys__sys_bench.log`: **FAIL** (`durable_flush_file_no_meta` `212.46 ns` auf 5-GiB-`tmpfs`; `write_all_durable_4k` Panic `StorageFull` an damals `:67:18`).
- `evidence/bench-20261201T030735Z-868a64362/summary.md`: `bench__sys__sys_bench`, `miri__sys__sb`, `miri__sys__tb` **ABGEBROCHEN** (Strg-C); `RLIMIT_MEMLOCK hard=8192 KiB`-Warnung entfällt nach `WP-01` (`D-30`).

## 4. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [sys-plan-sync] [HEAD 7c4f50b80]`: `PLAN.md` und `STATUS.md` auf `docs/SPEC.md` (MSA v3.2, `D-27`, `D-30`, `R-4`, `R0.2`/`R1.1`/`R4.1`) sowie verifizierte Test-/Bench-Evidenz aktualisiert.
- `[2026-12-01] [sys → contextra-store]` (`WP-02` / `R1.1` → `R1.2`): `WP-02` liefert zentral `DirLock` (`File::try_lock` auf `.dirlock`, ohne Unlink-on-Drop), `write_atomic` (`.{zieldatei}.{pid}.{atomic_counter}.tmp`), `sync_dir` (`DirSyncUnavailable` auf Windows), `PlatformCaps` und `--features fault-injection` zur Ablösung von `store/src/util.rs::DirLock` (`WP-L1`) und `store/src/io_seam.rs::write_atomic` (`WP-G1`).
- `[2026-12-01] [sys → contextra-durable-fs]` (`R0.2` / `D-27`): `crates/contextra-durable-fs/` wird in `R0.2` per `git rm -r` entfernt; `scrub.rs` wird gemäß `D-34` Rev. 6 nicht übernommen.
- **Hinweis für Folgelauf:** `crates/contextra-sys/{API.md,SPEC.md,README.md}` enthalten noch Verweise auf `mlock`/`vault`/`contextra-durable-fs`/`DiskANN` bzw. frühere Spezifikationsstände und sind bei Umsetzung von `WP-01`/`WP-02` synchron auf MSA v3.2 zu aktualisieren (aktuell außerhalb dieses Datei-Scopes).
