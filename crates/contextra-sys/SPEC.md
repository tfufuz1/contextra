# SPEC.md — `contextra-sys`

> Mikrofeingranulare interne Design-Spezifikation für präzise Änderungen bei minimalem Kontextverbrauch.

## 1. Architektur-Entscheidungen (`DEC-xx`)
- **DEC-01 (Unsafe-Insel-Vertrag, `docs/SPEC.md` R-2):** `contextra-sys` ist neben `contextra-simd` die einzige erlaubte `unsafe`-Insel (`unsafe_island = true` in `capabilities.toml`). `#![deny(unsafe_op_in_unsafe_fn)]` ist aktiv; jeder `unsafe`-Block trägt einen `// SAFETY:`-Kommentar, die öffentliche API ist 100 % sicher.
- **DEC-02 (Zero-Internal-Dependencies):** `contextra-sys` importiert **keine** anderen Workspace-Crates (`may_depend_on = []`), um Ring-0-Zyklen auszuschließen.
- **DEC-03 (Fail-Closed Handle-Poisoning, `INV-SYS-FSYNC-1`):** `DurableFile` setzt `poisoned = true`, sobald `raw_os_sync_file` mit einem anderen Fehler als `EINTR` fehlschlägt. Ein vergiftetes Handle darf niemals wiederbenutzt werden (`Error::HandlePoisoned`).
- **DEC-04 (Zentrale Durability-Konsolidierung, `D-27` / `R1.1`):** `crates/contextra-durable-fs/` wird aufgelöst. `DirLock` (via `std::fs::File::try_lock()` auf `.dirlock`, **kein** `remove_file` im `Drop`), `write_atomic`, `sync_dir` (mit `DirSyncUnavailable` auf Windows Tier 2) und `PlatformCaps` werden zentral in `contextra-sys::durability` angesiedelt.
- **DEC-05 (Ersatzlose Entfernung `vault.rs` & `mlock.rs`, `D-30` / `R0.2`):** `src/vault.rs`, `src/mlock.rs` und der Re-Export-Block `pub mod mem` entfallen in `R0.2` ersatzlos inklusive `Error::MemoryLockFailed`.
- **DEC-06 (macOS `F_FULLFSYNC` & Linux `fdatasync`):** Auf macOS erzwingt `raw_os_sync_file` zwingend `fcntl(fd, F_FULLFSYNC, 0)`; auf Linux `fdatasync` (bei `metadata_changed == false`) bzw. `fsync`.

## 2. Modul- & Abhängigkeitsgraph
```
lib.rs (Re-Exports: fsmeta, map, [mem deprecated])
 ├── error.rs      (keine internen Imports; nutzt thiserror)
 ├── durability.rs (imports: crate::error::{Error, Result}, libc / windows-sys)
 ├── mmap.rs       (imports: crate::error::{Error, Result}, memmap2)
 ├── acl_win32.rs  (imports: libc / windows-sys)
 ├── posix.rs      (imports: libc)
 ├── mlock.rs      (DEPRECATED D-30 — imports: crate::error::{Error, Result}, libc / windows-sys)
 └── vault.rs      (DEPRECATED D-30 — imports: crate::{error::Result, mlock::*})
```
- **Interne Exporte:** `durability::fault_injection` (`#[cfg(test)] pub(crate) mod`), `mlock::fault_injection` (`#[cfg(test)] pub(crate) mod`).
- **Verbotene Abhängigkeiten:** Keine Imports aus anderen `contextra-*`-Crates; keine Zyklen zwischen `durability`, `mmap`, `acl_win32`, `posix`.

## 3. Daten-Ownership & Zustandsmaschinen
- **`DurableFile` (`src/durability.rs`):**
  - Zustände: `Healthy (poisoned = false)` → bei `sync_all`/`sync_data`-Fehler → `Poisoned (poisoned = true)`. Terminalzustand; kein Rückübergang möglich.
- **`SealedFile<State>` & `SealedMap` (`src/mmap.rs`):**
  - `SealedFile<SealedReadOnly>` besitzt `file: File` und `verified_len: u64` (bei Konstruktion via `file.metadata()?.len() == expected_len` geprüft).
  - `SealedMap` besitzt `mmap: memmap2::Mmap` und `verified_len: usize`. `get_subslice(offset, len)` prüft `offset.checked_add(len) <= self.len()` und liefert `Error::InvalidInput` statt Panic.
- **`DirLock` (`R1.1` Zielzustand gemäß `D-27`):**
  - Besitzt `file: File` auf `<dir>/.dirlock` mit exklusivem OS-Advisory-Lock (`File::try_lock()`).
  - `Drop` gibt nur das `File`-Handle frei (OS löst Lock atomar); die `.dirlock`-Datei wird **niemals** gelöscht, um Open/Unlink/Recreate-Races zwischen parallelen Prozessen auszuschließen.

## 4. Concurrency-, Lock- & Durability-Modell
- **Keine internen Mutexe im Produktionspfad:** `DurableFile`, `SealedFile`, `SealedMap` sind lock-frei (`&mut self` für I/O, `&self` für Read-Only-Mmap).
- **Test-Fault-Injection:** `durability::fault_injection` nutzt `AtomicBool`/`AtomicI32` (`Ordering::SeqCst`) ausschließlich unter `#[cfg(test)]` (bzw. `--features fault-injection` nach `R1.1`, geprüft durch `tools/check_release_without_fault_code.sh`).
- **Durability-Barriere-Reihenfolge (`write_atomic` Ziel `R1.1`):**
  1. Temp-Datei im Zielverzeichnis anlegen & schreiben (`write_all_durable`)
  2. `durable_flush_file(tmp, true)`
  3. `std::fs::rename(tmp, target)`
  4. `sync_dir(parent_dir)` (`durable_flush_dir`) — auf Unix Pflicht, auf Windows Tier 2 explizit dokumentierter/typisierter Pfad (`DurabilityError::DirSyncUnavailable` bzw. `Error::Unsupported`).

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Interne Funktion / Typ | Invariante | Aufrufer im Crate |
|---|---|---|---|---|
| `durability` | `src/durability.rs` | `fn raw_os_sync_file(file: &File, metadata_changed: bool) -> Result<()>` | Retry nur bei `EINTR`; jeder andere Fehler → `Error::SyncFailed(errno)` | `durable_flush_file`, `DurableFile::{sync_all, sync_data}` |
| `durability` | `src/durability.rs` | `#[cfg(test)] pub(crate) mod fault_injection` | Nur in Test-/Fault-Injection-Builds aktiv | `durability::tests` |
| `acl_win32` | `src/acl_win32.rs` | `#[cfg(unix)]` / `#[cfg(windows)]` Plattform-Implementierungen | Fail-closed auf unbekannten Targets (`ErrorKind::Unsupported`) | `set_restrictive_file_acl`, `verify_file_acl_owner_only` |
| `mmap` | `src/mmap.rs` | `mmap_readonly(file: &File) -> io::Result<memmap2::Mmap>` | Einziger `unsafe`-Block in `mmap.rs` (`Mmap::map`) | `SealedFile::map_readonly`, `SealedMap::map_sealed` |
