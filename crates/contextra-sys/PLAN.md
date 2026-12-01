# PLAN.md — `contextra-sys`

> Disjunkte Implementierungs- & Optimierungsspezifikation auf Basis von `docs/SPEC.md` (MSA v3.0/v3.1).

## 1. Schwachstellen- & Optimierungsmatrix

| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Priorität |
|---|---|---|---|
| `vault.rs`, `mlock.rs` | 603 LOC toter `unsafe`-Code ohne produktive Aufrufer (`D-30`, `docs/SPEC.md` §3.2). | In `R0.2` ersatzlos löschen inkl. `pub mod mem` und `Error::MemoryLockFailed`. | `P0` |
| `durability.rs` | `durable_flush_dir` gibt auf Windows still `Ok(())` zurück statt ehrlichem Tier-2-Fehler/Contract; `DirLock`, `write_atomic`, `sync_dir`, `PlatformCaps` fehlen noch (liegen in `contextra-durable-fs`, `D-27`). | Zentrale Implementierung von `DirLock` (`File::try_lock`, ohne Unlink-on-Drop), `write_atomic`, `sync_dir` (`DirSyncUnavailable` auf Windows Tier 2) und `PlatformCaps` in `R1.1`. | `P0` |
| `durability.rs` (`fault_injection`) | `fault_injection` ist derzeit an `#[cfg(test)]` gekoppelt; für Cross-Crate-Crash-Tests (`contextra-store`) fehlt ein sauberer `--features fault-injection`-Gate, der im Release-Build geblockt ist (`tools/check_release_without_fault_code.sh`). | Feature `fault-injection` in `Cargo.toml` definieren und Release-Check verifizieren. | `P1` |
| Doku-Kommentare (`E-DOC-05`) | Kopfkommentare in `vault.rs`, `posix.rs`, `mmap.rs`, `mlock.rs`, `durability.rs` referenzieren das nicht existierende `docs/SPEC.md §7.7`. | Verweise auf `docs/SPEC.md §6` / `crates/contextra-sys/SPEC.md` korrigieren. | `P2` |

## 2. Disjunkte Arbeitspakete (`WP-xx`)

### WP-01 — Entfernung `vault.rs` & `mlock.rs` (`R0.2` / `D-30`)
- **Ziel & `DEC`:** Reduziert die `unsafe`-Fläche durch ersatzlose Löschung von `vault.rs` und `mlock.rs` (`DEC-05`, `D-30`).
- **Scope:**
  - Delete: `crates/contextra-sys/src/vault.rs`, `crates/contextra-sys/src/mlock.rs`
  - Modify: `crates/contextra-sys/src/lib.rs` (`pub mod mem`, Re-Exports entfernen), `crates/contextra-sys/src/error.rs` (`Error::MemoryLockFailed` entfernen)
  - Modify: `crates/contextra-sys/tests/integration_tests.rs`, `crates/contextra-sys/benches/sys_bench.rs` (falls `VaultBuffer`/`mlock` referenziert)
  - **Out-of-Scope:** `durability.rs`, `mmap.rs`, `acl_win32.rs`, `posix.rs`.
- **Abhängigkeiten:** Depends on: `contextra-db/src/volatile_vault.rs` Entkopplung (`R0.2`) | Unblocks: `R1.1` saubere Unsafe-Insel.
- **Implementierungsschritte:**
  1. `mlock.rs` und `vault.rs` löschen; Modul- und Re-Export-Einträge in `lib.rs` entfernen.
  2. `Error::MemoryLockFailed` aus `error.rs` entfernen (inkl. `From<Error> for io::Error`-Arm).
  3. Tests/Benches bereinigen und `cargo test -p contextra-sys --locked` prüfen.
- **Verifikations-Gate:** `./scripts/verify.sh -p contextra-sys` + `cargo clippy -p contextra-sys --all-targets -- -D warnings`.

### WP-02 — Zentrales `DirLock`, `write_atomic`, `sync_dir` & `PlatformCaps` (`R1.1` / `D-27` / `T-01`)
- **Ziel & `DEC`:** Konsolidiert alle OS-Durability-Primitiven aus `contextra-durable-fs` zentral in `contextra-sys` (`DEC-04`, `docs/SPEC.md` §3.2 `R-4`, `TASKS.md` `T-01`).
- **Scope:**
  - Modify: `crates/contextra-sys/src/durability.rs`, `crates/contextra-sys/src/error.rs` (`DirSyncUnavailable`), `crates/contextra-sys/src/lib.rs` (Re-Exports), `crates/contextra-sys/Cargo.toml` (optional `fault-injection`-Feature)
  - Create/Modify: `crates/contextra-sys/tests/integration_tests.rs` (Crash-/Lock-Contention-Tests für `DirLock`, `write_atomic`, `sync_dir`)
  - **Out-of-Scope:** `mmap.rs`, `acl_win32.rs`, `posix.rs`.
- **Abhängigkeiten:** Depends on: `WP-01` (empfohlen, um Konflikte in `lib.rs`/`error.rs` zu vermeiden) | Unblocks: Löschung von `crates/contextra-durable-fs/` (`R0.2`/`R1.1`), `contextra-ports` & `contextra-store` (`R1.2`/`R1.3`).
- **Implementierungsschritte:**
  1. `DirLock::acquire(dir: &Path) -> Result<DirLock>` mit `File::try_lock()` auf `.dirlock` implementieren (**ohne** `remove_file` im `Drop`).
  2. `write_atomic(path: &Path, data: &[u8]) -> Result<()>` (Temp-Datei + `write_all_durable` + `durable_flush_file` + `rename` + `sync_dir`) implementieren.
  3. `sync_dir(path: &Path) -> Result<()>` und `PlatformCaps::detect()` einführen; auf Windows Tier 2 `Error::DirSyncUnavailable` (oder `Unsupported`) sauber typisieren.
  4. Tests für exklusiven `DirLock` über zwei Handles, `write_atomic`-Idempotenz und `DurableFile`-Poisoning ergänzen.
- **Verifikations-Gate:** `./scripts/verify.sh -p contextra-sys -p contextra-ports` + `tools/check_release_without_fault_code.sh`.

### WP-03 — Doku-Bereinigung `E-DOC-05` & Miri-Smoke-Check
- **Ziel & `DEC`:** Behebt veraltete `§7.7`-Verweise (`E-DOC-05`) in den verbliebenen Modulen und verifiziert `mmap`/`posix` unter Miri (`docs/SPEC.md` §8.1).
- **Scope:**
  - Modify: `crates/contextra-sys/src/{posix.rs, mmap.rs, acl_win32.rs}` (nur Kopfkommentare / `// SAFETY:`-Audit)
  - **Out-of-Scope:** `durability.rs`, `error.rs`, `lib.rs`.
- **Abhängigkeiten:** Depends on: `–` | Unblocks: Nightly Miri Gate (§8.1).
- **Implementierungsschritte:**
  1. Veraltete `docs/SPEC.md §7.7`-Referenzen in `posix.rs` und `mmap.rs` auf `crates/contextra-sys/SPEC.md` umstellen.
  2. Alle `// SAFETY:`-Kommentare in `posix.rs`, `mmap.rs`, `acl_win32.rs` gegen `INV-LOCK-ORDER` / FFI-Vorbedingungen prüfen.
- **Verifikations-Gate:** `cargo clippy -p contextra-sys --all-targets -- -D warnings` und (falls Nightly+Miri verfügbar) Miri-Check auf reinen Rust-Pfaden.
