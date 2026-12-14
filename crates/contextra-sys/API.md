# API.md — `contextra-sys`

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Externe Schnittstellen-Spezifikation. Ein Entwickler oder Agent muss dieses Crate nutzen können, ohne dessen Implementierung zu lesen.

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung:** Ring-0/A-Systemabstraktion und **einzige** OS-/FFI-`unsafe`-Insel neben `contextra-simd`. Kapselt `fsync`/`fdatasync`/`F_FULLFSYNC`/`FlushFileBuffers` (`DurableFile`, `durable_flush_*`), schreibgeschützte `mmap`-Abbildungen (`SealedFile`, `SealedMap`), Datei-ACLs (`acl_win32`), POSIX-`rlimit`/`dup2` sowie (ab `F1.3`, `D-27`) zentral `DirLock`, `write_atomic`, `sync_dir` und `PlatformCaps`.
- **Non-Goals:** Keine Business-/Storage-Logik, keine Async-Runtime, keine internen Workspace-Abhängigkeiten (`capabilities.toml`), kein `unsafe` in der öffentlichen API. **Deprecated (`D-30`, Entfernung in `F1.1`):** `mlock`, `vault`, `mem`-Re-Export.

## 2. Exporte (Public Surface)

### 2.1 Feature-Flags & Re-Exports (`src/lib.rs`)
- **Features:** Keine eigenen Cargo-Features (`Cargo.toml`); plattformbedingte Pfade via `cfg(unix)`, `cfg(windows)`, `cfg(target_os = "macos")`.
- **Root-Re-Exports (`contextra_sys::*`):**
  - `pub mod acl_win32;`, `pub mod durability;`, `pub mod error;`, `pub mod mmap;`, `pub mod posix;`
  - *(Deprecated, Entfernung in `F1.1` / `D-30`):* `pub mod mlock;`, `pub mod vault;`, `pub mod mem { ... }`
  - `pub mod fsmeta { pub use crate::acl_win32::{set_restrictive_file_acl, verify_file_acl_owner_only}; }`
  - `pub mod map { pub use crate::mmap::{mmap_readonly, SealedFile, SealedMap, SealedReadOnly, Unsealed}; }`
  - Top-Level-Re-Exports aller obigen Primitiven sowie `Error`, `Result`.

### 2.2 `error` — Strukturiertes OS-Fehlermodell (`src/error.rs`)
| Symbol | Signatur / Definition | Fehlersemantik | Thread-Safety |
|---|---|---|---|
| `Error` | `#[non_exhaustive] pub enum Error { MemoryLockFailed { errno: i32, reason: &'static str } /* F1.1 */, SyncFailed(i32), PermissionDenied(String), InvalidInput(String), Io(#[from] std::io::Error), Unsupported(&'static str), HandlePoisoned }` | Maschinenlesbare OS-`errno`-Codes ohne String-Parsing; `impl From<Error> for std::io::Error` | `Send + Sync` |
| `Result<T>` | `pub type Result<T> = std::result::Result<T, Error>` | – | – |

### 2.3 `durability` — Physische Synchronisation & Handle-Poisoning (`src/durability.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Durability-Garantien | Thread-Safety |
|---|---|---|---|
| `durable_flush_file` | `pub fn durable_flush_file(file: &File, metadata_changed: bool) -> IoResult<()>` | Linux: `fdatasync` / `fsync`; macOS: `fcntl(F_FULLFSYNC)`; Windows: `FlushFileBuffers`; retry nur bei `EINTR`, sonst sofort `Err` (`INV-SYS-FSYNC-1`) | `Sync` (auf `&File`) |
| `durable_flush_dir` | `pub fn durable_flush_dir(path: &Path) -> IoResult<()>` | Unix: `File::open(path)` + `fsync`; Windows: aktuell `Ok(())` (wird in `F1.3` / `T-01` auf `sync_dir` mit explizitem Tier-2-Vertrag `DirSyncUnavailable` umgestellt); sonst `Unsupported` | `Send + Sync` |
| `write_all_durable` | `pub fn write_all_durable(file: &mut File, buf: &[u8]) -> IoResult<()>` | Behandelt partielle Writes und `EINTR`; `Ok(0)` liefert `ErrorKind::WriteZero` | `&mut File` |
| `DurableFile` | `pub struct DurableFile` (`new`, `is_poisoned`, `get_ref`, `write_all`, `sync_all`, `sync_data`) | **INV-SYS-FSYNC-1:** Jeder Fehler bei `write_all`/`sync_all`/`sync_data` vergiftet das Handle permanent (`is_poisoned() == true`); Folgeaufrufe liefern `Err(Error::HandlePoisoned)` | `Send` (nicht `Sync`, `&mut self` für I/O) |
| *(Geplant `F1.3` / `D-27`)* | `DirLock`, `write_atomic`, `sync_dir`, `PlatformCaps` | Zentrale Ablösung von `contextra-durable-fs`: `DirLock` via `std::fs::File::try_lock()` auf `.dirlock` (**ohne** Unlink bei `Drop`) | `Send` |

### 2.4 `mmap` — Sichere Nur-Lese-Speicherabbildung (`src/mmap.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Safety-Garantien | Thread-Safety |
|---|---|---|---|
| `mmap_readonly` | `pub fn mmap_readonly(file: &File) -> io::Result<memmap2::Mmap>` | Kapselt `unsafe { memmap2::Mmap::map(file) }`. **Annahme:** Abgebildete Datei wird während Lebensdauer der `Mmap` nicht extern trunkiert/mutiert (erzwungen via `DirLock` + immutable SSTables) | `Mmap: Send + Sync` |
| `SealedReadOnly`, `Unsealed` | Typestate-Marker-Structs (`pub struct SealedReadOnly;`, `pub struct Unsealed;`) | Compile-time-Zustandsunterscheidung für `SealedFile` | `Send + Sync` |
| `SealedFile<State = SealedReadOnly>` | `new_verified(file: File, expected_len: u64) -> io::Result<Self>`, `as_file(&self) -> &File`, `verified_len(&self) -> u64`, `map_readonly(&self) -> io::Result<SealedMap>` | Prüft reale Dateilänge gegen `expected_len` vor Mapping | `Send + Sync` |
| `SealedMap` | `map_sealed(file: &SealedFile<SealedReadOnly>) -> io::Result<Self>`, `get_subslice(&self, offset: usize, len: usize) -> Result<&[u8]>`, `as_slice(&self) -> &[u8]`, `len(&self) -> usize`, `is_empty(&self) -> bool` | Geprüfte Subslice-Bounds (`checked_add`, kein Panic bei Out-of-Bounds → `Err(Error::InvalidInput)`) | `Send + Sync` |

### 2.5 `acl_win32` & `posix` — Rechte, Limits & Deskriptoren (`src/acl_win32.rs`, `src/posix.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehler | Thread-Safety |
|---|---|---|---|
| `set_restrictive_file_acl` | `pub fn set_restrictive_file_acl(path: &Path) -> io::Result<()>` | Unix: `chmod 0600`; Windows: restriktive Owner-only-DACL | `Send + Sync` |
| `verify_file_acl_owner_only` | `pub fn verify_file_acl_owner_only(path: &Path) -> io::Result<()>` | Prüft Owner-UID & fehlende Group/Other-Bits (Unix) bzw. DACL (Windows); fail-closed auf nicht unterstützten Zielen | `Send + Sync` |
| `reopen_and_dup2` | `pub fn reopen_and_dup2(path: &Path, target_fd: i32, flags: i32) -> io::Result<()>` | Unix: öffnet `path` und dupliziert atomar auf `target_fd` (z. B. Stdio-Umleitung für `contextra-mcp`); Nicht-Unix: `Unsupported` | Prozessweiter FD-Eingriff |
| `ensure_fd_limit` / `set_fd_limit` | `pub fn ensure_fd_limit(min_fds: u64) -> bool`, `pub fn set_fd_limit(limit: u64) -> bool` | Unix: `getrlimit`/`setrlimit(RLIMIT_NOFILE)` | Prozessweit |
| `available_space` | `pub fn available_space(path: &Path) -> io::Result<u64>` | Unix: `statvfs` (`f_bavail * f_frsize`); Nicht-Unix: platformspezifisch / `Unsupported` | `Send + Sync` |

### 2.6 `mlock` & `vault` — **DEPRECATED (`D-30`, Entfernung in `F1.1`)**
- `mlock::{MemLockPolicy, apply_dont_dump, mem_lock, mem_lock_typed, mem_lock_with_policy, mem_unlock}` und `vault::{LockedRegions, VaultBuffer}` sind am HEAD noch vorhanden, besitzen **0 produktive Aufrufer** (nur `contextra-db/src/volatile_vault.rs`, ebenfalls zur Löschung markiert) und werden in `F1.1` ersatzlos entfernt (`docs/SPEC.md` §3.2, `D-30`).

### 2.7 Tatsächliche Workspace-Konsumenten
- `crates/contextra-store/src/{wal/{io.rs, replay.rs}, erasure/{journal.rs, purge_lsm.rs}}` (`durable_flush_file`, `durable_flush_dir`, `write_all_durable`, `DurableFile`)
- `crates/contextra-vector/src/persistence/mmap.rs` (`mmap_readonly`, `SealedFile`, `SealedMap`)
- `crates/contextra-db/src/volatile_vault.rs` *(deprecated `D-28`/`D-30`: `VaultBuffer`, `LockedRegions`)*

## 3. Importe (Externe Abhängigkeiten)
| Crate | Importierte Symbole | Zweck & Annahmen |
|---|---|---|
| *(Workspace)* | **Keine** (`may_depend_on = []` in `capabilities.toml`) | Strikt zyklenfreie Ring-0-Basis |
| `libc` *(Unix)* | `fsync`, `fdatasync`, `fcntl(F_FULLFSYNC)`, `geteuid`, `getrlimit`, `setrlimit`, `statvfs`, `open`, `dup2`, `mlock`, `madvise` | Direkte POSIX-Syscalls; jeder Aufruf prüft `errno` und wiederholt ausschließlich bei `EINTR` |
| `windows-sys` *(Windows)* | `FlushFileBuffers`, `Win32_Security*`, `Win32_Storage_FileSystem`, `Win32_System_Memory` | Win32-Durability- & DACL-APIs; alle Handles werden per RAII/Scope freigegeben |
| `memmap2` | `Mmap::map` | Plattformübergreifendes Read-Only-Memory-Mapping |
| `thiserror`, `tracing` | `Error`-Derive, strukturiertes Tracing | Fehlerdefinition ohne Panics; niemals sensible Daten loggen |

## 4. Stabilitäts- & Breaking-Change-Regeln
- **Breaking:** Signaturänderungen an `durability::*`, `mmap::*`, `acl_win32::*`, `posix::*` oder Entfernung/Umbenennung von `Error`-Varianten vor `F1.1`/`F1.3` (bricht `contextra-store` / `contextra-vector`). `mlock`/`vault` sind explizit zur Entfernung in `F1.1` (`D-30`) freigegeben.
- **Frei intern refaktorierbar:** Plattform-spezifische `unsafe`-Implementierungsdetails, interne `fault_injection`-Module (`#[cfg(test)]`), Fehlertext-Formatierung.
