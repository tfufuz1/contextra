# PLAN.md — `contextra-sys` (Implementierungs- & Stabilisierungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `b792f7f32`
> **Normative Basis (`docs/SPEC.md` §2):**
> 1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 `D-27`/`D-30`, §4 `R-1`/`R-2`/`R-4`/`R-6`, §8.1, §8.3, §9 `F1.1`/`F1.3`/`F4.1`)
> 2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`..`D-37`, insbesondere `D-10`, `D-27`, `D-30`)
> 3. `capabilities.toml:196-207` (Ring 0 / Klasse A, `unsafe_island = true`, `may_depend_on = []`)
> 4. Verifizierter Codebestand in `crates/contextra-sys/` am `HEAD b792f7f32` (Basis-Analyse `7c4f50b80`)
> 5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`D-07`, `G-04`, `G-05`, `G-06`, `M-04`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`B-04`, `B-05`, `G-04`, `G-05`), `evidence/bench-20261128T032417Z-ff2c2a41c/`, `evidence/bench-20261201T030735Z-868a64362/`
> **Crate-Position:** Ring 0 / Klasse A (`#![allow(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]`, `#![warn(missing_docs)]`, 0 interne Workspace-Abhängigkeiten)

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-sys` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `M-07`, `M-04` · `SPEC` §3.2 `D-30` | `vault.rs` & `mlock.rs` (603 LOC, 6 `unsafe`, 0 Aufrufer) löschen; `RLIMIT_MEMLOCK`-Hürde aus `sys_bench` entfernen | `WP-01` | `F1.1` |
| Fehlerinventar `D-07`, `M-07` · `SPEC` §3.2 `D-27`, §4 `R-4` | Zentrales `DirLock` (`File::try_lock` auf `.dirlock`, **kein** Unlink im `Drop`), `write_atomic` (`.{ziel}.{pid}.{counter}.tmp`, `INV-FSYNC-1`), `sync_dir` (`DirSyncUnavailable` auf Windows), `PlatformCaps` & `fault-injection`-Feature | `WP-02` | `F1.3` |
| Fehlerinventar `G-04`, `G-05`, `G-06` · Audit `B-05` · `SPEC` §4 `R-2`, §8.1 | `sys_bench` `StorageFull`-Panic & `tmpfs`-Artefakt fixen; `// SAFETY:`-Audit auf 17 Blöcken; Miri-Smoke-Tests (`F4.1`) | `WP-03` | `F1.3`, `F4.1` |

---

## 1. Baseline & Evidenz (`HEAD b792f7f32`, Basis-Analyse `7c4f50b80`)

### 1.1 Verifizierter Build-, Lint- & Test-Stand
- **Formatierung (`cargo fmt -p contextra-sys -- --check`):** **0 Diff-Zeilen** (am `HEAD 7c4f50b80` verifiziert).
- **Clippy:**
  - `cargo clippy -p contextra-sys --no-deps --all-targets -- -D warnings`: **PASS** (0 Fehler/Warnungen in `contextra-sys`).
  - `cargo clippy -p contextra-sys --all-targets -- -D warnings` (ohne `--no-deps`): **FAIL** wegen 5 vorbestehender Clippy-Fehler in der `dev-dependency` `contextra-testkit` (`canary.rs:250`, `fault_vfs.rs:253`, `bench_support.rs:18,48,87`; Bereinigung erfolgt in `F1.1`).
- **Tests (`cargo test -p contextra-sys --locked` am `HEAD 7c4f50b80`):**
  - `33/33` Unit-Tests (`src/`), `8/8` Integrationstests (`tests/integration_tests.rs`), `1/1` Doc-Test (`src/acl_win32.rs:50`) = **42/42 PASS**.
  - Davon entfallen `10` Unit-Tests (`mlock::tests::*`, `vault::tests::*`) und `2` Integrationstests (`test_memory_locking_and_vault`, `test_vault_buffer_allocation_and_zeroize`) auf die in `F1.1` (`D-30`) zu löschenden Module.
- **Unsafe-Inventar in `crates/contextra-sys/src/` (am `HEAD 7c4f50b80`):**
  - Gesamt: **23 `unsafe`-Blöcke** (`acl_win32.rs`: 7, `durability.rs`: 4, `mmap.rs`: 1, `posix.rs`: 5 prod + 1 test, `mlock.rs`: 5, `vault.rs`: 1), alle mit `// SAFETY:`-Kommentar versehen.
  - Nach `F1.1` (`D-30`, Entfernung von `vault.rs` + `mlock.rs`): **17 `unsafe`-Blöcke** (16 produktiv, 1 im Test `posix.rs:208`).

### 1.2 Benchmark-, Host- & Miri-Evidenz
- **`evidence/bench-20261128T032417Z-ff2c2a41c/logs/038_bench__sys__sys_bench.log` (`bench__sys__sys_bench` FAIL):**
  - `durable_flush_file_no_meta`: `212.46 ns` (ungültiges `/tmp`-`tmpfs`-Artefakt auf 5-GiB-`tmpfs`).
  - `write_all_durable_4k`: Panic `StorageFull` („No space left on device“) an damals `benches/sys_bench.rs:67:18` (`G-04`).
  - Verifizierte Ursache im Code (`benches/sys_bench.rs:31,72-77,145` am `HEAD 7c4f50b80`): Obwohl inzwischen `contextra_testkit::bench_support::require_real_fsync()` (`:27-28`) ergänzt wurde, nutzen `bench_durability_primitives` (`:31`) und `bench_mmap_primitives` (`:145`) weiterhin `tempfile::tempdir()` (`/tmp` statt `BENCH_DATA_DIR`), und die Closure in `write_all_durable_4k` (`:72-77`) schreibt 4 KiB je Iteration ohne `seek(SeekFrom::Start(0))` unbegrenzt wachsend bis zum Volllauf des Dateisystems.
- **`evidence/bench-20261201T030735Z-868a64362/summary.md` & `env.txt` (`M-04`):**
  - `bench__sys__sys_bench`, `miri__sys__sb` und `miri__sys__tb` im Lauf durch Benutzerabbruch (`ABGEBROCHEN`), `RLIMIT_MEMLOCK hard=8192 KiB` Warnung wegen `bench_memory_locking_primitives` (`benches/sys_bench.rs:97-140`, entfällt mit `F1.1`/`D-30`).

### 1.3 Rückbau- & Konsolidierungsabgleich (`D-27`, `D-30`, `R-4`)
- **Toter Code `vault.rs` & `mlock.rs` (`D-30`):**
  - `src/vault.rs` (297 LOC, 1 `unsafe`) + `src/mlock.rs` (306 LOC, 5 `unsafe`) = **603 LOC** mit **0 produktiven Aufrufern** im Workspace (`rg` bestätigt).
  - `crates/contextra-db/src/volatile_vault.rs:26` nutzt bereits eine lokale `include!("vault_sys.inc")` und erwähnt `contextra_sys::LockedRegions` nur noch im Doc-Kommentar (`:16`); `contextra-db` wird zudem in `F3.1/F3.3` (`D-28`) vollständig aufgelöst.
- **Fragmentierte OS-Durability (`D-27`, `R-4`, `D-07`):**
  - `crates/contextra-durable-fs/src/lib.rs` hält noch `DirLock` (`:256-316`, löscht `.dirlock` im `Drop` bei `:313` → Open/Unlink/Recreate-Race!), `atomic_replace` (`:330-379`, Schema `.{stem}.tmp.{pid}.{count}`) und `sync_dir` (`:319-327`, Windows `Ok(())` in `platform.rs:43-47`).
  - Duplikate in Konsumenten: `crates/contextra-store/src/util.rs:81-117` (`DirLock` auf `LOCK`), `crates/contextra-store/src/io_seam.rs:42-76` (`write_atomic` mit `{file_name}.tmp.{pid}.{counter}`), `crates/contextra-vector/src/persistence/durable.rs:144-294` (`unique_tmp_path`, `AtomicFileWriter`, `sync_parent` mit Windows-`Unsupported`).
  - `contextra-sys/src/durability.rs:169-190`: `durable_flush_dir` gibt auf Windows still `Ok(())` zurück (`:176-180`), abgesichert durch `test_durable_flush_dir_nonexistent_path` (`:411-415`); `DirLock`, `write_atomic`, `sync_dir` und `PlatformCaps` fehlen noch in `contextra-sys`.
- **Fault-Injection-Gate (`§8.1`):**
  - `durability::fault_injection` (`src/durability.rs:37-56,66-69,136-139`) liegt nur hinter `#[cfg(test)]`; ein Cargo-Feature `fault-injection` fehlt in `Cargo.toml`, und `tools/check_release_without_fault_code.sh` prüft bislang nur `contextra-store`.
- **Doku-Drift (`E-DOC-05`):**
  - Kopfkommentare in `src/acl_win32.rs:3,5`, `src/durability.rs:2,4`, `src/mmap.rs:2,4`, `src/posix.rs:2,4` verweisen auf das nicht mehr existierende `docs/SPEC.md §7.7`; `src/lib.rs:17-22` nennt noch `contextra-db`, `contextra-durable-fs` und `DiskANN`.

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Prio | MSA-Ref | WP |
|---|---|---|---|---|---|---|
| **SYS-01** | `src/{vault,mlock}.rs` (603 LOC), `src/lib.rs:36,39,42-47,64-66,69`, `src/error.rs:18-25,61-67`, `tests/integration_tests.rs:116-162,201-206`, `examples/sys_primitives.rs:8,20-30`, `benches/sys_bench.rs:9,22-23,97-140,178` | 603 LOC toter `unsafe`-Code (`6` Blöcke) ohne produktive Aufrufer; künstliche `RLIMIT_MEMLOCK`-Hürde in `sys_bench` | Ersatzlose Löschung von `vault.rs`, `mlock.rs`, `pub mod mem`, `Error::MemoryLockFailed` sowie der betroffenen Tests/Beispiele/Benches; Verifizierung dass `volatile_vault.rs` bereits entkoppelt ist | **P0** | §3.2 Nr. 3, `D-30`, `F1.1` | `WP-01` |
| **SYS-02** | `src/durability.rs:169-190,411-415`, `src/error.rs`, `src/lib.rs`, `Cargo.toml` | `DirLock`, `write_atomic`, `sync_dir`, `PlatformCaps` fehlen in `contextra-sys` (liegen in `durable-fs` bzw. Duplikaten); `durable_flush_dir` gibt auf Windows still `Ok(())` zurück | Zentrale Primitiven in `durability.rs` (oder Submodulen unter `durability`): `DirLock` (`File::try_lock()` auf `.dirlock`, **ohne** Unlink im `Drop`), `write_atomic` (`.{zieldatei}.{pid}.{atomic_counter}.tmp`, `INV-FSYNC-1`-Handle-Poisoning), `sync_dir` (`Error::DirSyncUnavailable { path }` auf Windows Tier 2), `PlatformCaps::probe()` | **P0** | §4 `R-4`, `D-27`, `D-07`, `F1.3` | `WP-02` |
| **SYS-03** | `Cargo.toml`, `src/durability.rs:37-56,66-69,136-139`, `tools/check_release_without_fault_code.sh` | `fault_injection` nur unter `#[cfg(test)]` verfügbar; keine Cross-Crate-Injection für `store`-Crash-Tests und kein Release-Symbol-Gate für `contextra-sys` | Optionales Feature `fault-injection = []` in `Cargo.toml`, Aktivierung über `#[cfg(any(test, feature = "fault-injection"))]`, Release-Gate in `tools/check_release_without_fault_code.sh` auf `contextra-sys` ausweiten | **P1** | §4 `R-4`, §8.1, `F1.3` | `WP-02` |
| **SYS-04** | `benches/sys_bench.rs:31,66-77,145` | `write_all_durable_4k` panickt mit `StorageFull` (fehlendes `seek(0)`); `tempfile::tempdir()` nutzt `/tmp` (`tmpfs`-212-ns-Artefakt statt `BENCH_DATA_DIR`) | Verzeichnisauflösung über `BENCH_DATA_DIR` (oder non-`tmpfs`-Pfad aus `bench_support`), `seek(SeekFrom::Start(0))` vor jedem `write_all_durable` im Bench-Loop, Ergebnis-Prüfung ohne `.expect()`-Crash bei validierten Medien | **P1** | `G-04`, `M-04`, §8.3, `F1.3` | `WP-03` |
| **SYS-05** | `src/{acl_win32,durability,mmap,posix,lib}.rs`, `§8.1` Miri | Veraltete `docs/SPEC.md §7.7`-/`contextra-db`/`durable-fs`/`DiskANN`-Kommentare (`E-DOC-05`); fehlende `cfg(miri)`-fähige reine Rust-Tests | Kommentare auf MSA v3.2 (`docs/SPEC.md §4 R-4`, `crates/contextra-sys/SPEC.md`) bereinigen; `// SAFETY:`-Audit auf 17 Blöcken; Miri-Smoke-Test auf reinen Rust-Pfaden (`error.rs`, `SealedMap::get_subslice`, Temp-Name-Generator, `DurableFile`-State-Machine) | **P2** | §4 `R-2`, §8.1, `E-DOC-05`, `F4.1` | `WP-03` |

---

## 3. Kapselung, Invarianten & Architektur-Hygiene

1. **Unsafe-Insel-Vertrag (`INV-SYS-ISLAND-1`, `R-2`):**
   - `contextra-sys` ist neben `contextra-simd` die einzige erlaubte `unsafe`-Insel (`capabilities.toml:203`, `unsafe_island = true`).
   - `#![deny(unsafe_op_in_unsafe_fn)]` bleibt in `src/lib.rs:2` aktiv; jeder `unsafe`-Block dokumentiert unmittelbar davor seine Vorbedingungen mit `// SAFETY:`. Die öffentliche API bleibt zu 100 % sicher.
   - `may_depend_on = []` (`capabilities.toml:204`): strikt keine internen `contextra-*`-Abhängigkeiten.
2. **Durability- & Poisoning-Invarianten (`INV-FSYNC-1`, `R-4`):**
   - **Retry-Regel:** Nur `ErrorKind::Interrupted` (`EINTR`) wird in `raw_os_sync_file` und `write_all_durable` wiederholt; jeder andere OS-Fehler propagiert sofort als `Error::SyncFailed(errno)` / `Error::Io`.
   - **Handle-Poisoning (`DurableFile` & `write_atomic`):** Schlägt `sync_all`, `sync_data`, `rename` oder `sync_dir` nach `rename` fehl, ist der Vorgang/Handle irreversibel vergiftet (`Error::HandlePoisoned` / `Poisoned`); niemals ein zweites `fsync` auf demselben Handle ausführen.
   - **Atomares Ersetzen (`write_atomic`):**
     1. Temp-Datei im selben Zielverzeichnis nach Schema `.{zieldatei}.{pid}.{atomic_counter}.tmp` mit `create_new(true)` anlegen.
     2. Vollständig schreiben (`write_all_durable`).
     3. `durable_flush_file(&tmp_file, true)` (`fsync` / `F_FULLFSYNC` / `FlushFileBuffers`); schlägt ein Schritt vor `rename` fehl, räumt ein Drop-Guard die `.tmp`-Datei auf.
     4. `std::fs::rename(&tmp_path, target)`.
     5. `sync_dir(parent_dir)` — auf Unix Pflicht (`File::open(dir)` + `fsync`/`F_FULLFSYNC`); auf Windows Tier 2 zwingend `Err(Error::DirSyncUnavailable { path })` (kein stilles `Ok(())`).
3. **Verzeichnissperre (`INV-SYS-DIRLOCK-1`, `D-27`, `R-4`):**
   - `DirLock::acquire(dir: &Path)` öffnet/erstellt `<dir>/.dirlock` und erwirbt einen exklusiven OS-Advisory-Lock via `std::fs::File::try_lock()`.
   - Bei `TryLockError::WouldBlock` wird deterministisch `Err(Error::DirLocked { path })` (bzw. typisiert ohne String-Parsing) geliefert.
   - **Unlink-Verbot im `Drop`:** `DirLock::drop` schließt ausschließlich das `File`-Handle (OS gibt den Lock atomar frei) und löscht `<dir>/.dirlock` **niemals**, um Open/Unlink/Recreate-Races zwischen konkurrierenden Prozessen auszuschließen.
4. **Mmap- & Rechte-Invarianten (`INV-IO-1`):**
   - `mmap_readonly`, `SealedFile`, `SealedMap` bleiben strikt read-only; `SealedMap::get_subslice` prüft per `checked_add` ohne Panic (`Error::InvalidInput`).
   - `acl_win32` bleibt fail-closed (`0600` + UID-Prüfung auf Unix, Owner-only-DACL auf Windows, `Unsupported` auf anderen Zielen).
5. **Fault-Injection-Hygiene (`§8.1`):**
   - `fault_injection` ist ausschließlich unter `#[cfg(any(test, feature = "fault-injection"))]` kompiliert; Default-Release-Builds enthalten 0 Fault-Symbole (geprüft über `tools/check_release_without_fault_code.sh`).

---

## 4. Abhängigkeitsgraph (DAG) & Cross-Crate-Schnittstellen

```text
WP-01 (F1.1 / D-30: vault.rs & mlock.rs löschen, mem & MemoryLockFailed raus)
  │
  ├──► WP-02 (F1.3 / D-27 / R-4: DirLock, write_atomic, sync_dir, PlatformCaps,
  │           Error::DirSyncUnavailable, fault-injection-Feature + Release-Gate)
  │
  └──► WP-03 (F1.3 / F4.1: sys_bench.rs Fix [StorageFull & BENCH_DATA_DIR],
              E-DOC-05 Doku-Hygiene, // SAFETY:-Audit & Miri-Smoke-Check)
```

- **Cross-Crate-Schnittstellen:**
  - **`contextra-durable-fs` (`F1.1` / `D-27`):** Wird im Workspace-Schritt `F1.1` vollständig per `git rm -r crates/contextra-durable-fs/` gelöscht; benötigte OS-Primitiven werden in `WP-02` (`F1.3`) zentral hier konsolidiert (`scrub.rs` entfällt gemäß `D-34`).
  - **`contextra-db/src/volatile_vault.rs` (`F1.1` / `F3.1/F3.3` / `D-30`):** Am `HEAD 7c4f50b80` bereits über `include!("vault_sys.inc")` entkoppelt (`:26`); `WP-01` bricht `contextra-db` nicht, und `contextra-db` entfällt in `F3.1/F3.3` (`D-28`) komplett.
  - **`contextra-types` (`F1.3` / `R-6`):** Definiert `ContextraError::{Poisoned, DurabilityOutcomeUnknown, DirSyncUnavailable}`; `contextra-sys` liefert in `WP-02` die korrespondierenden Ring-0-Fehlertypen (`Error::DirSyncUnavailable`, `Error::HandlePoisoned`, `Error::DirLocked`, `Error::SyncFailed`) ohne Abhängigkeit auf `contextra-types`.
  - **`contextra-store` (`F1.3` / `F1.4` / `WP-L1`, `WP-G1`, `WP-W1`):**
    - Bezieht `DirLock` (ersetzt `store/src/util.rs:81-117` `LOCK`), `write_atomic` (ersetzt `store/src/io_seam.rs:42-76`), `sync_dir` und `PlatformCaps` zentral aus `contextra-sys`.
    - Nutzt weiterhin `durable_flush_file`, `write_all_durable`, `DurableFile`, `mmap_readonly`, `set_restrictive_file_acl`, `verify_file_acl_owner_only`, `available_space`, `set_fd_limit`, `reopen_and_dup2`.
  - **`contextra-vector` (`F1.3` / `F3.4`):**
    - Nutzt `mmap_readonly` (`persistence/mmap.rs:24`) und kann `persistence/durable.rs` (`write_atomic` / `sync_dir` mit Windows-`DirSyncUnavailable`) auf die zentrale Primitive in `contextra-sys` abstützen.

---

## 5. Detail-Arbeitspakete (`WP-01` … `WP-03`)

### `WP-01` — Entfernung `vault.rs` & `mlock.rs` (`F1.1` / `D-30`)
- **Workspace-WP:** `F1.1` · **Abhängigkeiten:** `–` (Entkopplung von `volatile_vault.rs` am `HEAD 7c4f50b80` bereits gegeben) · **Unblocks:** `WP-02`, `WP-03`, `D-30`-Abschluss
- **Datei-Scope:**
  - Delete: `crates/contextra-sys/src/vault.rs` (297 LOC), `crates/contextra-sys/src/mlock.rs` (306 LOC)
  - Modify:
    - `crates/contextra-sys/src/lib.rs`: Zeilen `:28,31,36,39` (`mlock`/`vault`-Module und Doku), `:41-47` (`pub mod mem`), `:64-66,69` (Top-Level-Re-Exports) entfernen.
    - `crates/contextra-sys/src/error.rs`: `Error::MemoryLockFailed` (`:18-25`) und den zugehörigen `From<Error> for std::io::Error`-Arm (`:61-67`) entfernen.
    - `crates/contextra-sys/tests/integration_tests.rs`: Imports (`:15-19`), `test_memory_locking_and_vault` (`:116-152`), `test_vault_buffer_allocation_and_zeroize` (`:155-162`) und `MemoryLockFailed`-Prüfung (`:201-206`) entfernen.
    - `crates/contextra-sys/examples/sys_primitives.rs`: `LockedRegions`/`MemLockPolicy`-Import (`:8`) und Schritt 2 (`:20-30`) entfernen.
    - `crates/contextra-sys/benches/sys_bench.rs`: `mem_lock`/`mem_unlock`/`LockedRegions`/`MemLockPolicy`/`VaultBuffer`-Imports (`:22-23`), `bench_memory_locking_primitives` (`:97-140`) und Registrierung in `criterion_group!` (`:178`) entfernen.
- **Verifikations-Gate:**
  - `rg -n "LockedRegions|VaultBuffer|MemLockPolicy|MemoryLockFailed|mlock|pub mod mem" crates/contextra-sys/` liefert **0 Treffer**.
  - `cargo test -p contextra-sys --locked` und `cargo clippy -p contextra-sys --no-deps --all-targets -- -D warnings` grün (nach `F1.1`-Fix in `contextra-testkit` auch ohne `--no-deps`).
  - `./scripts/verify.sh -p contextra-sys` grün (`<promise>COMPLETE</promise>`).

### `WP-02` — Zentrale Durability-Primitiven & `fault-injection`-Gate (`F1.3` / `D-27` / `R-4`)
- **Workspace-WP:** `F1.3` · **Abhängigkeiten:** `WP-01` (und Workspace-`F1.1` wegen Löschung von `contextra-durable-fs`) · **Unblocks:** `contextra-store` (`F1.4` / `WP-L1`, `WP-G1`, `WP-W1`), `F1.5`
- **Datei-Scope:**
  - Modify: `crates/contextra-sys/Cargo.toml`, `crates/contextra-sys/src/error.rs`, `crates/contextra-sys/src/durability.rs` (oder Aufteilung in `src/durability/{mod,lock,atomic,caps}.rs` mit Re-Export über `durability` + `lib.rs`), `crates/contextra-sys/src/lib.rs`, `crates/contextra-sys/tests/integration_tests.rs`.
  - Workspace-Gate (im selben `F1.3`-PR): `tools/check_release_without_fault_code.sh` um `contextra-sys` erweitern.
- **Exakte Ziel-Signaturen & Semantik:**
  1. **`Error`-Erweiterung (`src/error.rs`):**
     - `Error::DirSyncUnavailable { path: Box<str> }` (`io::ErrorKind::Unsupported`, Mapping in `store`/`ports` auf `ContextraError::DirSyncUnavailable { path }`).
     - `Error::DirLocked { path: Box<str> }` (`io::ErrorKind::ResourceBusy` / `Other`, für `TryLockError::WouldBlock`).
     - `Error::HandlePoisoned` bleibt für `INV-FSYNC-1` (inkl. post-`rename` `sync_dir`/`sync_all`-Fehler → `ContextraError::Poisoned`).
  2. **`DirLock` (`src/durability.rs`):**
     - `pub struct DirLock { file: File, path: PathBuf }`
     - `pub fn acquire(dir: &Path) -> Result<Self>` (bzw. `try_acquire`): öffnet/erstellt `dir.join(".dirlock")` (auf Windows inkl. `share_access(7)` bzw. kompatiblem Open-Mode) und ruft `std::fs::File::try_lock()` auf. `WouldBlock` → `Err(Error::DirLocked { path })`; sonstige Lock-Fehler → `Err(Error::Io(e))`.
     - `pub fn path(&self) -> &Path`
     - `impl Drop for DirLock`: schließt **nur** das Handle; **kein** `std::fs::remove_file(&self.path)`.
  3. **`sync_dir` & `durable_flush_dir` (`src/durability.rs`):**
     - `pub fn sync_dir(path: &Path) -> Result<()>`: Unix `File::open(path)` + `raw_os_sync_file(&dir, true)`; Windows (Tier 2): **immer** `Err(Error::DirSyncUnavailable { path: path.display().to_string().into_boxed_str() })` (niemals stilles `Ok(())`); andere Targets: `Err(Error::Unsupported(...))`.
     - `durable_flush_dir(path: &Path) -> IoResult<()>` delegiert an `sync_dir(path).map_err(Into::into)` (behebt stilles `Ok(())` auf Windows in `durability.rs:176-180` und passt Test `:411-415` an).
  4. **`write_atomic` (`src/durability.rs`):**
     - `pub fn write_atomic(path: &Path, data: &[u8]) -> Result<()>` (plus interner/testbarer Ablauf mit `AtomicU64`-Zähler):
       - Temp-Pfad im Elternverzeichnis strikt nach Schema `.{zieldatei}.{pid}.{atomic_counter}.tmp`.
       - `OpenOptions::new().write(true).create_new(true).open(&tmp_path)` + Drop-Guard zum Cleanup bei Abbruch **vor** `rename`.
       - `write_all_durable` → `durable_flush_file(&tmp, true)` → `drop(tmp)` → `std::fs::rename(&tmp_path, path)` (bei `rename`-Fehler Cleanup der `.tmp`-Datei).
       - Nach erfolgreichem `rename`: Guard entschärfen (`forget`), anschließend `sync_dir(parent)`. Schlägt `sync_dir` nach `rename` fehl, propagiert der Fehler als `INV-FSYNC-1`-Poison-Auslöser (`Error::HandlePoisoned` oder `Error::SyncFailed`/`DirSyncUnavailable` mit explizitem Hinweis, niemals stiller Retry auf demselben Handle).
  5. **`PlatformCaps` (`src/durability.rs`):**
     - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] #[non_exhaustive] pub enum DirSyncSupport { Native, Unavailable }`
     - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] #[non_exhaustive] pub enum FsKind { LocalSupported, Network, Fuse, CloudSync, Unknown }`
     - `#[derive(Debug, Clone, Copy, PartialEq, Eq)] #[non_exhaustive] pub struct PlatformCaps { pub dir_sync: DirSyncSupport, pub full_fsync: bool, pub os_lock: bool, pub hard_links: bool, pub fs_kind: FsKind }`
     - `pub fn detect(dir: &Path) -> Result<PlatformCaps>` (bzw. `PlatformCaps::detect(dir)` — prüft ohne persistente Rest-Artefakte im Zielverzeichnis).
  6. **Feature `fault-injection` (`Cargo.toml` + `src/durability.rs`):**
     - `[features] default = []`, `fault-injection = []`.
     - `fault_injection` unter `#[cfg(any(test, feature = "fault-injection"))] pub mod fault_injection` (mit `set_fail_fsync`, `set_fail_dir_sync`, `reset`).
- **Tests:**
  - `DirLock`: exklusiver Lock über zwei Handles im selben Prozess und per Subprozess-Test; nach `Drop` bleibt `.dirlock` bestehen und erneutes `DirLock::acquire` gelingt race-frei.
  - `write_atomic`: Temp-Namensschema `.{zieldatei}.{pid}.{counter}.tmp`, Idempotenz, Fehler vor `rename` (Cleanup `.tmp`, Zieldatei unverändert) und Fehler nach `rename` unter `--features fault-injection` (`INV-FSYNC-1`).
  - `sync_dir` / `durable_flush_dir`: Unix-Erfolg + `NotFound`; Windows (`#[cfg(windows)]`) liefert `Error::DirSyncUnavailable`.
  - `PlatformCaps::detect`: verifiziert Ergebnisse auf lokalem FS ohne zurückbleibende Temp-Dateien.
- **Verifikations-Gate:**
  - `./scripts/verify.sh -p contextra-sys --fault`
  - `tools/check_release_without_fault_code.sh` (positiv mit `--features fault-injection`, negativ ohne Feature auf Release-`rlib`).

### `WP-03` — `sys_bench.rs`-Härtung, `E-DOC-05` & Miri-Smoke-Check (`F1.3` / `F4.1`)
- **Workspace-WP:** `F1.3` (Bench- & Doku-Fix) / `F4.1` (Miri-Abnahme) · **Abhängigkeiten:** `WP-01` (für Entfernung von `bench_memory_locking_primitives`), `WP-02` (für Benches/Tests neuer Primitiven optional) · **Unblocks:** `F4.1` Validierter Gesamtnachweis
- **Datei-Scope:**
  - Modify:
    - `crates/contextra-sys/benches/sys_bench.rs`
    - `crates/contextra-sys/src/{acl_win32.rs, durability.rs, mmap.rs, posix.rs, lib.rs}` (Kommentare & `// SAFETY:`-Audit)
- **Konkrete Maßnahmen:**
  1. **`sys_bench.rs`-Fix (`G-04`, `M-04`):**
     - Verzeichnis für `bench_durability_primitives` (`:31`) und `bench_mmap_primitives` (`:145`) über `BENCH_DATA_DIR` (bzw. Hilfsfunktion aus `contextra_testkit::bench_support` auf dem validierten Block-Dateisystem statt hartem `tempfile::tempdir()` in `/tmp`).
     - In `write_all_durable_4k` (`:72-77`): vor jedem `write_all_durable(&mut write_file, &chunk)` zwingend `write_file.seek(SeekFrom::Start(0))` ausführen (konstante 4-KiB-/64-KiB-Datei statt unbegrenztem Append bis `StorageFull`).
  2. **Doku-Bereinigung `E-DOC-05`:**
     - Alle `docs/SPEC.md §7.7`- und `§10.1`-Verweise in `acl_win32.rs:3,5`, `durability.rs:2,4`, `mmap.rs:2,4`, `posix.rs:2,4` sowie tote Crate-Referenzen (`contextra-db`, `contextra-durable-fs`, `DiskANN`) in `lib.rs:17-22` und `mmap.rs:13` auf `docs/SPEC.md §4 R-4` und `crates/contextra-sys/SPEC.md` umstellen.
  3. **`// SAFETY:`-Audit & Miri-Check (`§8.1`, `R-2`):**
     - Alle verbleibenden 17 `unsafe`-Blöcke (`acl_win32.rs`, `durability.rs`, `mmap.rs`, `posix.rs`) auf korrekte `// SAFETY:`-Invariante prüfen.
     - Reine Rust-Pfade (`error.rs`, `SealedMap::get_subslice`-Bounds, Temp-Namensschema, `DurableFile`-Poison-State-Machine mit `fault_injection` unter `#[cfg(miri)]`/Miri-Filter) mit Miri prüfen (`./scripts/verify.sh -p contextra-sys --miri` bzw. gezielter Miri-Filter für non-FFI-Tests).
- **Verifikations-Gate:**
  - `cargo bench -p contextra-sys --bench sys_bench --no-run --locked` sowie Lauf mit `BENCH_DATA_DIR=<ext4/xfs-pfad>` ohne `StorageFull`-Panic und ohne `tmpfs`-Artefakt.
  - `./scripts/verify.sh -p contextra-sys` + Miri-Check auf reinen Rust-Pfaden grün.

---

### `WP-04` — `SealedMap` als Zero-Copy-Lesebasis für versiegelte SSTables (`D-42`, Erratum `E-43`)
- **Zweck:** Liefert die sichere Fassade, mit der `contextra-store` `WP-P2` versiegelte SSTables ohne `spawn_blocking` liest; `unsafe` bleibt in dieser Insel (`R-2`).
- **Scope:** `src/mmap.rs` (`SealedFile`/`SealedMap`, `:48-100`), `src/posix.rs`, `tests/`, `benches/sys_bench.rs`.
- **API (additiv):**
  ```rust
  pub enum Advice { Normal, Random, Sequential, WillNeed }
  impl SealedMap {
      pub fn advise(&self, advice: Advice) -> io::Result<()>; // posix_madvise; Windows: dokumentierter No-op-Hinweis
      pub fn len(&self) -> usize;
  }
  impl AsRef<[u8]> for SealedMap {}   // ermöglicht Bytes::from_owner(Arc<SealedMap>) + slice()
  ```
- **Invarianten:** `INV-SEAL-1` (gemappte Datei wird nie in-place verändert oder gekürzt — nur `unlink`; dokumentiert mit `// SAFETY:` am Mapping); `SealedFile::new_verified` prüft die erwartete Länge vor dem Mapping; unter `cfg(miri)` liest `SealedMap` die Datei in einen `Vec<u8>` (Miri unterstützt kein `mmap`).
- **Gate:** Miri `sb`+`tb` für den `cfg(miri)`-Pfad grün; ASan-Lauf über Map/Advise/Drop; Test: Datei nach `unlink` bleibt über bestehendes Mapping lesbar, neues Öffnen scheitert; `./scripts/verify.sh -p contextra-sys`.

## 6. Definition of Done (DoD)

Kein Arbeitspaket von `contextra-sys` gilt als abgeschlossen ohne:
1. `./scripts/verify.sh -p contextra-sys` (Exit-Code `0`, Ausgabe `<promise>COMPLETE</promise>`, inkl. `fmt`, `clippy --all-targets -- -D warnings`, `test --locked`).
2. Für `WP-02`+: `./scripts/verify.sh -p contextra-sys --fault` sowie `tools/check_release_without_fault_code.sh` grün (0 Fault-Symbole im Default-Release-Build).
3. Für `WP-03` / `F4.1`: `sys_bench` auf validiertem Block-FS (`ext4`/`xfs`, `BENCH_DATA_DIR`) ohne `StorageFull`/`tmpfs`-Artefakt und Miri-Check auf reinen Rust-Pfaden grün.
4. `capabilities.toml:196-207` unverändert mit `may_depend_on = []`, `unsafe_island = true`; **0** neue `unsafe`-Blöcke ohne `// SAFETY:`.
5. Synchron aktualisierte `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` im Crate (sowie Vermerk in `TASKS.md`/`PROGRESS.log` bei Abschluss von `F1.1` / `F1.3` / `F4.1`).

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `miri__sys__{sb,tb}` rot.
- `durable_flush_file_with_meta` 5,7 ms (CV 13,5 %); `RLIMIT_MEMLOCK` 8 MiB macht `mlock(FailClosed)` nicht messbar.
- Umfang: ≈867 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testabdeckung

- Miri-Isolation für `fsync` (`WP-02`) als Voraussetzung für das Gate.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 89,4 %.
