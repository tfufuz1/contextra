# Contextra – Implementierungsspezifikation: Plattform-Kompatibilität (Linux · macOS · Windows)

| Merkmal | Wert |
| --- | --- |
| Stand (HEAD) | `7e8e40b` (2026-12-01) |
| Geltungsbereich | `contextra-sys` (Hauptgegenstand), `contextra-durable-fs`, `contextra-store`, `contextra-vector`, `contextra-checkpoint`, `contextra-db`, `contextra-mcp`, CI, UI-Anbindung |
| Methodik | Statische Analyse des Klons (Lesen + `grep`). **Nichts wurde kompiliert oder ausgeführt**: In der Analyseumgebung fehlt `cargo`. Alle Befunde sind Code-Lesebefunde; WP-P0 verifiziert sie per Build auf den Zielplattformen. |
| Normbezug | `AGENTS.md` (Regeln 1–10), `docs/SPEC.md` §2/§7/§8, `ENTSCHEIDUNGEN.md` D-10, D-12, D-23, `capabilities.toml` |
| Evidenzklassen | **E1** dokumentierte API-Semantik · **E2** Kill-Test (`SIGKILL`/`TerminateProcess`) · **E3** Power-Fail-Harness. Garantien werden nur bis zur nachgewiesenen Klasse behauptet. |

---

## 1. Ziel, Nicht-Ziele, Leitprinzipien

**Ziel.** Contextra ist auf Linux, macOS und Windows funktional gleichwertig: gleiche Persistenzformate, gleiche Invarianten (I-1…I-12, INV-FSYNC-1), gleiche öffentlichen Schnittstellen. Plattformunterschiede sind in **einem** Crate gekapselt (`contextra-sys`) und tauchen darüber nur als typisierte Capabilities auf.

**Nicht-Ziele.** Netzwerk-/Cloud-Dateisysteme, 32-Bit-Targets, Windows < 10, Verhaltensänderung des Linux-Pfads (Linux bleibt bit-identisch, abgesichert durch Regressionstests).

**Prinzipien.**

1. **Eine Implementierung pro OS-Primitive.** Heute existieren vier Sync-Implementierungen (F-02). Ziel: eine, in `sys`.
2. **Kein stiller No-op bei Durability.** Entweder `Ok` mit belegter Garantie oder typisierter Fehler (INV-SYS-DIRSYNC-1).
3. **Capability statt `cfg` in oberen Ringen.** Ringe ≥ 1 enthalten kein `cfg(windows|unix|target_os)` für Durability, Locking, Rechte, Speicher. Ein Gate erzwingt das (G-P2).
4. **Fail-closed bleibt.** Was eine Plattform nicht belegbar garantiert, wird vom Profil entschieden (*Standard* läuft mit Abschlag, *Regulated* verweigert), nicht von der Primitive verschluckt.
5. **Unsafe bleibt in `sys`/`simd`** mit `// SAFETY:` (AGENTS Regel 5). Wo `std` ≥ 1.89 eine sichere API bietet (`File::try_lock`), wird sie bevorzugt.
6. **Keine neuen externen Crates in `sys`.** `libc` und `windows-sys` genügen; nur Feature-Flags wachsen.

---

## 2. Befunde (IST, repo-verifiziert)

Schwere: **K** kritisch (Datenverlust/Sicherheit) · **H** hoch (Funktionsausfall) · **M** mittel · **N** niedrig.

| ID | Fundstelle | Befund | OS | Sev |
| --- | --- | --- | --- | --- |
| F-01 | `store/src/io_seam.rs` (`sync_parent_dir`, `sync_file`); `vector/src/persistence/durable.rs` (`sync_parent`); `durable-fs/src/platform.rs` (`sync_dir_path`); `sys/src/durability.rs` (`durable_flush_dir`) | **Vier Semantiken für denselben Vorgang „Dir-Sync unter Windows“**: Store `Err(Unsupported)` (E20), Vector `Err(DirSyncUnavailable)`, durable-fs `Ok(())` (No-op), sys `Ok(())` (No-op). `atomic_replace`/`rename_durable` melden unter Windows Erfolg ohne Beleg; der Store ist unter Windows nicht lauffähig. | Win | K/H |
| F-02 | `sys/src/durability.rs`, `durable-fs/src/{platform,lib}.rs`, `store/src/io_seam.rs`, `vector/src/persistence/durable.rs` | `sys::{DurableFile, durable_flush_*}` hat **keinen Konsumenten außerhalb `sys`** (grep). `durable-fs` hat trotz `may_depend_on ∋ contextra-sys` keine Cargo-Abhängigkeit auf `sys`. Poisoning (INV-FSYNC-1) existiert dreifach (`sys::DurableFile`, `durable-fs::DurableHandle`, Vector-Writer). | alle | M |
| F-03 | `store/src/io_seam.rs` `StoreIo::sync_file` | Öffnet **read-only** und ruft `sync_all`. Unter Windows verlangt `FlushFileBuffers` Schreibzugriff auf das Handle ⇒ `ERROR_ACCESS_DENIED`. | Win | H |
| F-04 | `durable-fs/src/lib.rs` `DirLock::acquire` | `.dirlock` wird nur geöffnet (`create(true)`), **kein** `flock`/`fcntl`/`LockFileEx`; Windows setzt `share_access(7)` (alles erlaubt); `Drop` löscht die Datei. Keine Prozessausschließung auf irgendeinem OS. grep nach `flock\|LockFileEx\|fcntl` ergibt außerhalb `sys` keine Treffer; `fs2` steht in `Cargo.lock` (Herkunft ungeprüft). | alle | K |
| F-05 | `durable-fs/src/scrub.rs` | `nlink() > 1`-Verweigerung nur `cfg(unix)`. Unter Windows wird eine hardlink-geteilte Datei (Checkpoint-Cloner, `checkpoint/src/hardlink_cloner.rs`) **überschrieben**, was den Checkpoint korrumpiert. | Win | K |
| F-06 | `durable-fs/src/lib.rs` `fs_class`; `scrub.rs` `check_cow_filesystem` | `fs_class` liefert nie `Network`/`Fuse`/`Unknown`; Cloud-Erkennung per Teilstring über den **gesamten Pfad** (`"onedrive"`, `"box sync"` …, False Positives). COW-Erkennung nur Linux via `/proc/self/mountinfo`; sonst `Unsupported` ⇒ Scrub dort **immer** verweigert. | mac/Win | H |
| F-07 | `sys/src/posix.rs` `available_space` | Windows liefert `u64::MAX`. Die Platzwächter in `store/src/erasure/journal.rs:1498` und `purge_lsm.rs:160` sind dort wirkungslos. | Win | M |
| F-08 | `sys/src/mlock.rs` `apply_dont_dump` | macOS nutzt `MADV_ZERO_WIRED_PAGES` (nullt beim Unwire; **kein** Core-Dump-Ausschluss), Windows No-op. Kopfkommentare/INV-SYS-MEMLOCK-1 behaupten Dump-Ausschluss. | mac/Win | M |
| F-09 | `sys/src/vault.rs` `VaultBuffer`, `LockedRegions` | Backing ist `Vec<u8>` (nicht seitenaligniert). `mlock`/`VirtualLock` arbeiten seitenweise und **verschachteln nicht**; `munlock`/`VirtualUnlock` im `Drop` entsperrt Seiten, die fremde Daten oder einen anderen `VaultBuffer` tragen. Windows zusätzlich: `VirtualLock` ist durch den Mindest-Working-Set begrenzt (Standard klein, Größenordnung 50 Seiten) ⇒ Fail-closed-`allocate()` scheitert bei wenigen Vaults. | alle (Win verschärft) | H |
| F-10 | `store/src/wal/hmac.rs` (Schlüsselerzeugung); `sys/src/acl_win32.rs` | Windows: Schlüsselbytes werden mit **geerbter** DACL geschrieben und gesynct, die geschützte DACL erst danach gesetzt ⇒ Erzeugungsfenster. Unix erzeugt korrekt mit `mode(0o600)`. `acl_buf` ist `Vec<u8>`, `ACL` verlangt DWORD-Alignment (nicht garantiert). `verify_file_acl_owner_only` prüft unter Unix nur Mode/UID (macOS-ACLs/xattrs ungeprüft). | Win (mac teils) | H |
| F-11 | `store/src/wal/replay.rs`, `vector/src/persistence/mmap.rs`, `store/src/erasure/pending.rs:216` | Windows: Datei mit offener Mapping-View ist weder löschbar noch trunkierbar. Unix: `unlink` gelingt, Bytes leben bis `munmap` weiter. Die Semantik von G3/`purged` (D-23) ist daher OS-abhängig und nicht spezifiziert. | alle | H |
| F-12 | `sys/src/{durability,mlock}.rs` (`cfg(test)`-Module `fault_injection`), `vault.rs` Tests | Nutzen `libc::EIO`/`libc::ENOMEM` ohne `cfg(unix)`; `libc` ist nur `cfg(unix)`-Abhängigkeit ⇒ `cargo test -p contextra-sys` kompiliert unter Windows nicht (aus Quelltext geschlossen). Zusätzlich Kandidaten ohne Gate (Heuristik): `store/tests/{recovery_fd_exhaustion_regression,append_failure_no_deadlock,wal_poison_causes}.rs`, `store/tests/support/mod.rs`, `sys/tests/integration_tests.rs`, `db/tests/cross_domain_chaos_matrix_test.rs`, `contextra/src/builder.rs` (`/tmp`). | Win/mac | M |
| F-13 | `sys/src/posix.rs` | `reopen_and_dup2` nur Linux; Tests nutzen Literal `2 \| 1024` (Linux-`O_*`-Werte). `ensure_fd_limit`: `setrlimit` über `kern.maxfilesperproc`/`OPEN_MAX` kann auf macOS `EINVAL` liefern, Ergebnis wird mit `let _` verworfen. `set_fd_limit` setzt Hard=Soft (irreversibel). `ensure_fd_limit` hat in Produktion keinen Aufrufer. | mac | N |
| F-14 | Repo-Wurzel | Kein `.gitattributes`. Unter Windows mit `core.autocrlf=true` verändern CRLF-Konvertierungen Fixtures/Goldens (AGENTS Regel 3 verlangt Fixtures). | Win | M |
| F-15 | `.github/workflows/` | Einziger Workflow `erasure-gates.yml`, ausschließlich `ubuntu-latest`. Keine Regressionssicherheit für mac/Win. | – | H |
| F-16 | `benchmarks/**`, `tools/local-llm/**` | `/proc/self/status`, `/proc/cpuinfo`, `/sys/class/…` (Fehler werden mit `.ok()` verschluckt ⇒ Metriken fehlen still). | mac/Win | N |
| F-17 | `contextra-mcp` Binary | Kein `ctrl_c`/`signal::`-Handler (grep). Shutdown nur über stdin-EOF/Idle-Timeout. Hauptthread-Stack unter Windows 1 MiB (Linux/macOS 8 MiB); Link-Argument nicht gefunden (**Prüfauftrag**). | Win | N |
| F-18 | `durable-fs` (`share_access(7)`) | Gewolltes Windows-Verhalten (POSIX-ähnliches Löschen/Umbenennen offener Dateien). Muss als Vertrag dokumentiert und gegen F-11 abgegrenzt werden (Sealed-Dateien = `FILE_SHARE_READ`). | Win | – |

**Bereits tragfähig:** macOS `F_FULLFSYNC` in `sys::durability`; `windows-sys`-Bindings und DACL-Aufbau; `memmap2`-basierte read-only Maps; SIMD-Dispatch (`is_x86_feature_detected!`/NEON hinter `OnceLock`, plattformneutral); `StoreIo` mit `read_at`/`write_at` für Unix **und** Windows (`seek_read`/`seek_write`).

---

## 3. Normative Entscheidungen (Erratum-Entwürfe für SPEC Anhang A / ENTSCHEIDUNGEN)

| ID | Entscheidung | Ersetzt/ändert |
| --- | --- | --- |
| **PLAT-1** | Tier-1-Plattformen: Linux (x86_64, aarch64), macOS (aarch64, x86_64), Windows 10 22H2/11 (x86_64 MSVC; aarch64 MSVC als Tier-1-Kandidat). Windows ist nicht mehr „Tier 2“, aber Windows-*Regulated* bleibt gesperrt, bis E3-Evidenz für Dir-Sync vorliegt (PLAT-3). | D-10 (E-16) |
| **PLAT-2** | `DirSyncUnavailable` wird als Fehlervariante in `sys::Error` eingeführt (existiert laut D-10 noch nicht) und ist die **einzige** zulässige Reaktion, wenn Dir-Sync nicht belegbar ist. Kein `Ok(())`-No-op. | D-10, F-01 |
| **PLAT-3** | Windows-Dir-Sync folgt Strategie S-W (§6.3) mit Hypothese H-W1. Freigabe für *Regulated* erst bei E3. Bis dahin: *Standard* mit Health-Vermerk `DirSyncUnproven`. | D-10 |
| **PLAT-4** | `contextra-sys` besitzt die **OS-Schicht** (Sync, Rename, Lock, Rechte, Platz, FS-Klassifikation, Speicher). `durable-fs` und `vector` behalten ihre **Kompositionslogik** (Atomic-Replace, Poisoning, Health), rufen aber ausschließlich `sys`-Primitiven. D-12 (bewusste Duplizierung) bleibt für die Kompositionslogik bestehen und wird für die OS-Schicht aufgehoben. | D-12 |
| **PLAT-5** | `purged` erfordert auf **jedem** OS: keine lebende Map auf die Datei (Reader-Epoche, §7.4). Unix-`unlink` unter lebender Map zählt als `Pending`, nicht `purged`. | D-23, F-11 |
| **PLAT-6** | Medien-Garantie je OS (§8.3): macOS-APFS und Windows-ReFS sind COW ⇒ `Overwritten` wird nicht versucht; `CryptoErased` ist dort der einzige belastbare Löschnachweis. | D-23 |
| **PLAT-7** | Die Bibliothek errät keine Pfade. Standardverzeichnisse löst nur die App-/CLI-Schicht auf (§8.5). | – |

---

## 4. Plattform- und Dateisystemmatrix

### 4.1 Targets

| Target | Rolle | Anmerkung |
| --- | --- | --- |
| `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu` | Tier 1 | Referenz; Verhalten unverändert |
| `aarch64-apple-darwin` | Tier 1 | Apple Silicon; NEON-Kernel |
| `x86_64-apple-darwin` | Tier 1 (auslaufend) | Rust-Toolchain-Tier vor Freigabe prüfen |
| `x86_64-pc-windows-msvc` | Tier 1 | Offizielles Windows-Target |
| `aarch64-pc-windows-msvc` | Tier-1-Kandidat | NEON-Kernel, ARM64-CI-Runner nötig |
| `x86_64-pc-windows-gnu` | nur `cargo check` | Schneller Cross-Check von Linux aus (existiert in `sys/AGENTS.md`) |

### 4.2 Dateisysteme

| FS | Linux | macOS | Windows | Verhalten |
| --- | --- | --- | --- | --- |
| ext4, xfs | T1 | – | – | unverändert |
| btrfs, zfs, bcachefs | erlaubt | – | – | Scrub verweigert (COW) |
| APFS | – | T1 | – | COW ⇒ kein Overwrite-Scrub |
| HFS+ | – | T2 | – | wie APFS, aber Overwrite plausibel |
| NTFS | – | – | T1 | Hardlinks, ACLs, Journal |
| ReFS / Dev Drive | – | – | T2 (ungetestet) | COW ⇒ kein Overwrite-Scrub |
| exFAT, FAT32 | ablehnen | ablehnen | ablehnen | keine Hardlinks/ACLs/Journal |
| SMB/NFS/FUSE/Cloud-Sync | ablehnen | ablehnen | ablehnen | `FsClass::{Network,Fuse,CloudSync}` ⇒ `UnsupportedFilesystem` |

---

## 5. Architektur und Abhängigkeiten

```
Ring 4  contextra-mcp (bin)         contextra (Fassade)       [App: Tauri | egui]
Ring 3  contextra-db   contextra-engine
Ring 1  contextra-store  contextra-checkpoint
Ring 0  contextra-durable-fs   contextra-vector   contextra-crypto   …
          \                       |                    /
           ────────────►  contextra-sys  ◄─────────────      (Blatt, may_depend_on = [])
                         (libc | windows-sys | memmap2)
```

**Änderungen an `capabilities.toml` (AGENTS Regel 2: gleicher PR wie SPEC §3.1 + Anhang A):**

- `contextra-sys`: `may_depend_on = []` bleibt; `capabilities += ['fs-sync','fs-lock','fs-private','fs-class','mem-vault','map-sealed']`.
- `contextra-durable-fs`: Cargo-Abhängigkeit auf `contextra-sys` **herstellen** (laut Manifest bereits erlaubt).
- `contextra-vector`: `contextra-sys` von `optional` (Feature `mmap`) auf **nicht optional** (bereits in `may_depend_on`).
- `contextra-store`: `sys` bereits erlaubt und Abhängigkeit vorhanden; `StoreIo`/`RealFs` rufen künftig `sys::fs`.
- Kein neuer interner Kantenwunsch ⇒ keine Zyklenprüfung über das Bestehende hinaus nötig (trotzdem `cargo tree` im PR).

**Externe Abhängigkeiten:** keine neuen Crates. `windows-sys`-Features additiv: `Win32_Storage_FileSystem` (vorhanden), `Win32_System_Memory` (vorhanden), `Win32_System_Threading` (vorhanden), `Win32_Security(_Authorization)` (vorhanden), **neu** `Win32_System_ProcessStatus` (RSS), `Win32_System_ErrorReporting` (WER-Ausschluss), `Win32_System_IO`. Budget-Gate `tools/abhaengigkeits_budget.py` prüfen.

---

## 6. `contextra-sys` – Zielspezifikation

### 6.1 Modulstruktur

```
contextra-sys/src/
  lib.rs            Re-Exports (Pfade der heutigen API bleiben; Aliase deprecated)
  error.rs          + DirSyncUnavailable, Locked{path}, UnsupportedFs{op}, InUse{path}, Os{op,code}
  caps.rs           PlatformCaps, probe()
  fs/
    mod.rs          sichere Fassade, cfg-Auswahl von `imp`
    sync.rs         SyncLevel, sync_file, sync_dir, rename_durable
    lock.rs         DirLock
    private.rs      create_private_file, verify_private        (ersetzt acl_win32.rs)
    class.rs        FsClass, FsInfo, classify()
    meta.rs         link_count, FileId, available_space
    imp/{linux,macos,unix_common,windows}.rs   (identische Signaturen, Compile-Zeit-Dispatch)
  map.rs            SealedFile (open_sealed), SealedMap (+advise)
  mem/{page.rs, lock.rs, vault.rs, dump.rs}
  proc.rs           fd-Limits, rss_bytes, harden_process (opt-in)
```

Dispatch per `cfg`-gewählten `imp`-Modulen mit identischen Signaturen (kein `dyn`, null Laufzeitkosten). Fehlerinjektion **nicht** über globale Statics (Gate `check_no_global_faults.py`): Die rohe Primitive bleibt injektionsfrei, Injektion liegt in `durable-fs::FaultInjector` und im Vector-`FsOps`. Die heutigen `static FAIL_FSYNC`/`FAIL_MLOCK` in `sys` werden auf `cfg(all(test, unix))` begrenzt (F-12) und mittelfristig durch parametrisierte Test-Backends ersetzt.

### 6.2 Öffentliche API (Skizze, Lints: kein `unwrap`/`expect`/`panic`/Indexing)

```rust
// caps.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)] #[non_exhaustive]
pub enum DirSync { Native, ViaFileFlush, Unavailable }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] #[non_exhaustive]
pub enum DumpExclusion { PerRegion, ProcessWide, None }
#[derive(Debug, Clone, Copy)] #[non_exhaustive]
pub struct PlatformCaps {
    pub full_fsync: bool,            // macOS: F_FULLFSYNC verfügbar auf diesem FS
    pub dir_sync: DirSync,           // pro Volume, durch probe() ermittelt
    pub hard_links: bool,
    pub os_lock: bool,               // File::try_lock funktioniert auf diesem FS
    pub dump_exclusion: DumpExclusion,
    pub mem_lock_budget: Option<usize>, // Windows: Working-Set-Quota; Unix: RLIMIT_MEMLOCK
}
pub fn probe(dir: &Path) -> Result<(FsInfo, PlatformCaps)>;   // legt keine Dauerartefakte an

// fs/class.rs
pub enum FsClass { LocalSupported, Network, Fuse, CloudSync, Unknown }   // von durable-fs hierher verschoben, dort re-exportiert
pub enum Cow { No, Yes, Unknown }
pub struct FsInfo { pub class: FsClass, pub fs_name: String, pub cow: Cow,
                    pub case_sensitive: bool, pub hard_links: bool, pub acls: bool }
pub fn classify(path: &Path) -> Result<FsInfo>;

// fs/sync.rs
pub enum SyncLevel { Data, DataAndMetadata }
pub fn sync_file(file: &File, level: SyncLevel) -> Result<()>;       // EINTR-Retry; sonst Fehler sofort
pub fn sync_dir(dir: &Path) -> Result<()>;                            // Err(DirSyncUnavailable) statt No-op
pub fn rename_durable(from: &Path, to: &Path) -> Result<()>;          // Ersetzen erlaubt; inkl. Plattformfolge + Retry (6.4)

// fs/lock.rs
pub struct DirLock { /* File + Pfad */ }
impl DirLock { pub fn try_acquire(dir: &Path) -> Result<Self>; }       // Err(Error::Locked{..}); Auto-Release bei Prozessende

// fs/private.rs
pub fn create_private_file(path: &Path) -> Result<File>;               // create_new, privat ab Geburt
pub fn verify_private(path: &Path) -> Result<()>;                      // ersetzt verify_file_acl_owner_only (Alias bleibt)

// fs/meta.rs
pub fn link_count(file: &File) -> Result<u64>;
pub struct FileId { /* (dev, ino) | (volume_serial, file_index) */ }
pub fn file_id(file: &File) -> Result<FileId>;
pub fn available_space(path: &Path) -> Result<u64>;                    // Win: GetDiskFreeSpaceExW (Quota-bewusst)

// map.rs
pub fn open_sealed(path: &Path, expected_len: u64) -> Result<SealedFile>;  // Win: FILE_SHARE_READ
impl SealedMap { pub fn advise(&self, a: Advice) -> Result<()>; }          // Unix: madvise; Win: PrefetchVirtualMemory/No-op

// mem/vault.rs
pub struct VaultBuffer { /* PageRegion (seitenalign., anonym), len, locked */ }   // API unverändert
```

Alte Pfade (`acl_win32::*`, `durability::*`, `posix::*`) bleiben als `#[deprecated]`-Re-Exports für eine Minor-Version (Maturity `stable`).

### 6.3 Plattform-Backends je Primitive

| Primitive | Linux | macOS | Windows |
| --- | --- | --- | --- |
| `sync_file(Data)` | `fdatasync` | `fcntl(F_FULLFSYNC)` | `FlushFileBuffers` (konservative Obermenge; kein dokumentiertes Data-only-API) |
| `sync_file(DataAndMetadata)` | `fsync` | `F_FULLFSYNC` | `FlushFileBuffers` |
| Fehler | nur `EINTR` wird wiederholt; alles andere ⇒ `SyncFailed(errno)` (INV-FSYNC-1) | zusätzlich `ENOTSUP`/`ENOTTY` ⇒ `UnsupportedFs{op:"F_FULLFSYNC"}`; **kein** stiller Fallback auf `fsync` | `GetLastError` ⇒ `SyncFailed(code)`; Handle muss Schreibzugriff haben (F-03) |
| `sync_dir` | `open(O_RDONLY\|O_DIRECTORY\|O_CLOEXEC)` + `fsync` | `open` + `F_FULLFSYNC` | **S-W** (unten) |
| `rename_durable` | `rename` + `sync_dir(parent)` | `rename` + `sync_dir(parent)` | `MoveFileExW(REPLACE_EXISTING\|WRITE_THROUGH)` + S-W + Retry |
| `DirLock` | `File::try_lock` (`flock`) | `File::try_lock` (`flock`) | `File::try_lock` (`LockFileEx`, EXCLUSIVE\|FAIL_IMMEDIATELY) |
| `create_private_file` | `open(O_CREAT\|O_EXCL\|O_CLOEXEC, 0600)` | wie Linux | `CreateFileW(CREATE_NEW)` mit `SECURITY_ATTRIBUTES` (SDDL `D:P(A;;FA;;;<SID>)`, `\\?\`-Pfad) |
| `verify_private` | Mode `& 0o077 == 0`, UID, **kein Symlink** (`O_NOFOLLOW`/`lstat`) | wie Linux + ACL-Prüfung (`acl_get_file`) | geschützte DACL, genau 1 ACE, SID = Prozess-SID, Owner geprüft |
| `link_count` | `fstat.st_nlink` | `fstat.st_nlink` | `GetFileInformationByHandle.nNumberOfLinks` |
| `file_id` | `(st_dev, st_ino)` | `(st_dev, st_ino)` | `GetFileInformationByHandleEx(FileIdInfo)` (128-Bit-ID) |
| `available_space` | `statvfs` (`f_bavail*f_frsize`) | `statvfs` | `GetDiskFreeSpaceExW` (`lpFreeBytesAvailableToCaller`, quotabewusst) |
| `classify` | `statfs.f_type` + `/proc/self/mountinfo` | `statfs.f_fstypename`, `MNT_LOCAL`; Cloud: `~/Library/Mobile Documents`, `~/Library/CloudStorage` (Komponentenvergleich) | `GetVolumeInformationByHandleW` (Name, Flags), `GetDriveTypeW`/`\\?\UNC`; Cloud-Reparse-Tags (`FILE_ATTRIBUTE_RECALL_ON_*`) |
| `SealedFile` | read-only | read-only | `share_mode(FILE_SHARE_READ)`: keine Schreiber/Löscher (INV-IO-1 per OS erzwungen) |
| Seitenlock | `mlock` | `mlock` (+ `MADV_ZERO_WIRED_PAGES` als Zusatz) | `VirtualLock` nach `SetProcessWorkingSetSizeEx` |
| Dump-Ausschluss | `madvise(MADV_DONTDUMP)`, `MADV_WIPEONFORK`/`MADV_DONTFORK` | prozessweit `setrlimit(RLIMIT_CORE,0)`; `minherit(VM_INHERIT_NONE)` | `WerRegisterExcludedMemoryBlock` (Windows 10+) |
| fd-Limit | `setrlimit(NOFILE)` | auf `kern.maxfilesperproc` klemmen | n/a (`Ok(true)`) |

**Strategie S-W (Windows-Dir-Sync) und Hypothese H-W1.** Microsoft dokumentiert keine Semantik für „Verzeichnis flushen“. Deshalb zwei Stufen, per `probe()` pro Volume gewählt und nie stillschweigend:

1. `ViaFileFlush` (Default): Nach `rename`/`create` wird die **Zieldatei** mit `GENERIC_WRITE`, Share 7 geöffnet und `FlushFileBuffers` ausgeführt. *H-W1:* NTFS schreibt das Metadaten-Journal sequenziell; ein Flush bis zur LSN der Zieldatei persistiert die früher protokollierte Rename-Operation mit. Das ist eine **Hypothese**, kein dokumentierter Vertrag (Postgres verlässt sich auf dasselbe Muster, ist aber kein Beleg für Contextra).
2. `Native`: Verzeichnis-Handle (`FILE_FLAG_BACKUP_SEMANTICS`, Schreibzugriff) + `FlushFileBuffers`. Nur aktiv, wenn `probe()` auf diesem Volume Erfolg meldet **und** E3 vorliegt.
3. `Unavailable` ⇒ `Err(DirSyncUnavailable)`.

Für reine Löschungen (`durable_remove`) existiert keine Zieldatei; dort greift nur Stufe 2 bzw. 3. Das Profil entscheidet über Konsequenzen.

### 6.4 Windows-Antivirus-/Indexer-Interferenz

Defender/Indexer halten frisch erzeugte Dateien kurzzeitig offen. `rename_durable` und `remove_file` wiederholen **ausschließlich** bei `ERROR_SHARING_VIOLATION` (32), `ERROR_LOCK_VIOLATION` (33) und `ERROR_ACCESS_DENIED` mit anschließend delete-pending-Zustand: höchstens 6 Versuche, exponentiell 1…100 ms, danach `Error::InUse{path}`. **Niemals** Retry bei Flush-Fehlern (INV-FSYNC-1).

### 6.5 Neue/geschärfte Invarianten

| ID | Inhalt |
| --- | --- |
| INV-SYS-PLAT-1 | Jede öffentliche `sys`-Funktion kompiliert und besteht die Konformanzsuite auf allen Tier-1-Targets. `Unsupported` nur für ausdrücklich optionale Capabilities (über `PlatformCaps` abfragbar). |
| INV-SYS-FSYNC-2 | Genau eine Sync-Implementierung je OS. Dauerhaftigkeitsstufe ist explizit (`SyncLevel`); macOS ist immer „full“. |
| INV-SYS-DIRSYNC-1 | `sync_dir` liefert `Ok` nur mit belegter Garantie, sonst `DirSyncUnavailable`. |
| INV-SYS-LOCK-1 | Einzel-Schreiber-Ausschluss wird vom OS erzwungen und bei Prozessende automatisch freigegeben. Die Lock-Datei wird **nie gelöscht** (Unlink-Race: zweiter Prozess sperrt neuen Inode). |
| INV-SYS-MAP-1 | Gemappte Dateien sind „sealed“ (Windows: `FILE_SHARE_READ`). Vor `unlink`/`truncate`/Scrub ist die Reader-Epoche abgelaufen. |
| INV-SYS-SECRET-1 | Geheimnisdateien sind ab Erzeugung privat. Kein Zeitfenster mit weiterer DACL/Mode. |
| INV-SYS-MEMLOCK-2 | `VaultBuffer` besitzt seitenalignierte, exklusive Seiten. Entsperren berührt nie fremden Speicher. Dump-Ausschluss wird als `DumpExclusion` **gemeldet**, nicht behauptet. |

### 6.6 `DirLock`-Detail (ersetzt `durable-fs::DirLock`)

- `std::fs::File::try_lock` (stabil seit Rust 1.89, Pin in `rust-toolchain.toml`) kapselt `flock`/`LockFileEx` ohne neues `unsafe`.
- Windows sperrt die **gesamte** Datei zwingend; ein anderer Prozess kann daher keine Diagnosedaten aus `.dirlock` lesen. Diagnose (PID, Startzeit) liegt in `.dirlock.owner`, best effort, **nie** Grundlage einer Lebendigkeitsentscheidung.
- `flock` sperrt je *Open-File-Description*: Ein zweiter `try_acquire` im selben Prozess scheitert ebenfalls (gewünscht; Test).
- `FsClass != LocalSupported` ⇒ Ablehnung wie heute; `LockMode::MemoryOnly` bleibt.

---

## 7. Konsumenten-Migration

### 7.1 `contextra-durable-fs`

- `platform.rs::{sync_file, sync_dir_path}` ⇒ delegieren an `sys::fs::{sync_file, sync_dir}`; der Windows-No-op entfällt (F-01).
- `rename_durable`, `atomic_replace_with_injector`, `durable_remove*` ⇒ `sys::fs::rename_durable` bzw. `sys::fs::sync_dir`; `FaultInjector`-Hooks bleiben unverändert davor/dahinter.
- `DirLock` ⇒ dünner Wrapper über `sys::fs::DirLock`; Typ/Pfad bleibt (API-stabil).
- `fs_class`/`FsClass` ⇒ Re-Export aus `sys`; Teilstring-Heuristik entfällt (F-06).
- `scrub`: `nlink`-Prüfung über `sys::fs::link_count` (alle OS, F-05); `check_cow_filesystem` ⇒ `FsInfo.cow`; Refusal-Matrix §8.3.
- `DurableHandle` (Poisoning, Health, Injektor) bleibt hier; ruft `sys::fs::sync_file`.

### 7.2 `contextra-store`

- `io_seam.rs`: `RealFs::sync_dir` ⇒ `sys::fs::sync_dir`. `StoreIo::sync_file(path)`: Datei mit **Schreibzugriff** öffnen (F-03) oder – bevorzugt – über das vom Writer gehaltene Handle synchronisieren. Die `cfg(windows)`-Zweige mit `Unsupported` entfallen; ebenso der Windows-Test in `fsync.rs`.
- `wal/hmac.rs`: Schlüssel-/UUID-Dateien über `sys::fs::create_private_file` (privat ab Geburt) statt „schreiben, dann ACL“. Danach `hard_link` auf `key_path`; auf Dateisystemen ohne Hardlinks (`FsInfo.hard_links == false`) wird ohnehin abgelehnt (§4.2).
- `wal/io.rs::set_restrictive_file_acl` (nur `cfg(windows)`) entfällt.
- `wal/replay.rs`, SSTable-Leser: `sys::map::open_sealed` + `SealedMap`; Registrierung in der Reader-Epoche (§7.4).
- `erasure/{journal,purge_lsm}.rs`: `available_space` jetzt auch unter Windows wirksam (F-07); Schwellwerttests je OS.

### 7.3 `contextra-vector`

- `persistence/durable.rs::sync_parent` ⇒ `sys::fs::sync_dir`; Windows-Sonderfall und der Test `windows_dir_sync_returns_dir_sync_unavailable` werden durch Capability-Tests ersetzt (Fehler nur bei `DirSync::Unavailable`).
- `persistence/atomic.rs:40` (`let _ = dir.sync_all();`, D-12-Befund) ⇒ Fehler propagieren.
- `persistence/mmap.rs` ⇒ `sys::map::open_sealed`. `contextra-sys` nicht mehr optional (§5).

### 7.4 Reader-Epoche und Löschung (F-11, PLAT-5)

1. `store` führt eine `MapRegistry` (`FileId → Weak<SealedMap>`). `SealedMap` hält die Mapping-View; die Registry ist die einzige Quelle für „Reader lebt“.
2. G3 (`erasure/pending.rs`) fragt `MapRegistry::live(file_id)`; lebt eine Map, bleibt der Eintrag `Pending` und speist den bestehenden Pfad `ScrubRefusal::ReaderAlive`. Das gilt **einheitlich** für Linux, macOS und Windows.
3. Unter Windows wird zusätzlich `Error::InUse` aus `remove_file` (6.4) als `Pending` behandelt, nie als `purged`.
4. Sealed-Dateien sind nie Rename-Ziel; ersetzt werden nur Pointer-Dateien (`MANIFEST`/`CURRENT`), die mit Share 7 geöffnet sind. Test `rename_over_open_target` je OS.
5. Rest-Risiko `SIGBUS`/`STATUS_IN_PAGE_ERROR` bei externer Trunkierung oder Medienfehler: nur lokale `LocalSupported`-FS werden gemappt; Prüfsummen werden beim Laden, nicht je Zugriff verifiziert. Dokumentiert, nicht wegdefiniert.

### 7.5 `contextra-checkpoint`

Hardlink-Cloner: Capability `hard_links` aus `FsInfo`; Fallback-Kopie bleibt. APFS-Clone (`clonefile`) und ReFS-Block-Cloning sind **optionale** spätere Optimierungen, kein Teil dieses Plans.

### 7.6 `contextra-db`, `contextra-crypto`

`volatile_vault` nutzt `VaultBuffer`/`LockedRegions` (bleibt API-kompatibel). `LockedRegions` (Slices fremder Allokation) wird als `#[deprecated]` markiert, weil es F-09 nicht lösen kann; neue Aufrufer nutzen `VaultBuffer`. Beim Start einmal `mem::ensure_lock_budget(total_vault_bytes)` (Windows: Working-Set; Unix: `RLIMIT_MEMLOCK` prüfen).

### 7.7 `contextra-simd`

Keine OS-Änderung. Gate: Kernel-Parität (Skalar vs. AVX2/AVX-512/NEON) in einer Toleranz-Suite je Target; Index-Determinismus nur **pro Kernel** zusichern (FMA/Kontraktion verändern Distanzen bitweise). Persistenzformat bleibt plattformunabhängig (little-endian auf allen Tier-1-Targets).

---

## 8. Querschnittsthemen

### 8.1 Dateinamen und Pfade

- Von Contextra erzeugte Dateinamen: ausschließlich `[a-z0-9._-]`, klein geschrieben, ≤ 64 Zeichen, keine Windows-reservierten Namen (`CON`, `NUL`, `AUX`, `COM1…`), kein führender/abschließender Punkt oder Leerraum. Gilt wegen Case-Insensitivität (Windows, macOS-Standard) für **alle** OS. Test: zwei Namen, die sich nur durch Groß-/Kleinschreibung unterscheiden, dürfen nie entstehen.
- Benutzerdefinierte Collection-Namen dürfen nie direkt Dateinamen sein. **Nicht verifiziert**, wie `db`/`engine` Collection-Verzeichnisse benennen (grep ohne Treffer) ⇒ Audit in WP-P8.
- FFI-Aufrufe unter Windows verwenden `\\?\`-Verbatim-Pfade (`sys::path::to_wide_verbatim`); `std::fs` normalisiert selbst, die eigenen `windows-sys`-Aufrufe (ACL, Flush, Move) nicht.
- `list_dir` verwirft heute Nicht-UTF-8-Namen still (`to_str()`); für Fremddateien akzeptabel, aber mit `tracing::warn!` zu melden.

### 8.2 Zeilenenden und Fixtures

`.gitattributes`: `* text=auto eol=lf`, `*.bin *.wal *.sst *.hnsw *.manifest binary`, Fixtures unter `**/fixtures/** -text`. CI-Schritt „Working-Tree sauber nach Checkout“ unter Windows.

### 8.3 Löschgarantie je OS (`media`, D-23)

| OS/FS | `Overwritten` | `CryptoErased` | Zusätzlicher Rest (`MediaResidue`) |
| --- | --- | --- | --- |
| Linux ext4/xfs | Best Effort | ja (bei Encryption-at-Rest) | SSD-Wear-Leveling, Journal |
| Linux btrfs/zfs | verweigert | ja | Snapshots |
| macOS APFS | **verweigert** (COW) | ja | lokale Time-Machine-Snapshots |
| macOS HFS+ | Best Effort | ja | SSD |
| Windows NTFS | Best Effort (Nullen per `WriteFile`; **nicht** `FSCTL_SET_ZERO_DATA`, das dealloziert) | ja | VSS-Schattenkopien, MFT-residente Kleinstdateien |
| Windows ReFS | **verweigert** (COW) | ja | Block-Cloning, Snapshots |

Konsequenz: Auf macOS/Windows ist Löschnachweis = Schlüsselvernichtung. Die Profil-Regel lautet: *Regulated* auf mac/Win setzt aktives Encryption-at-Rest voraus, sonst Startverweigerung. `T-DEL-1` (Canary) läuft je OS in Klartext- **und** verschlüsseltem Modus; auf APFS/ReFS erwartet der Test `Unlinked`/`CryptoErased`, nicht `Overwritten`.

### 8.4 Prozess und Lebenszyklus

- **Stack (Windows):** `contextra-mcp` und App-Binary mit `/STACK:8388608` (`build.rs`: `cargo:rustc-link-arg-bins`, nur `msvc`) oder rechenintensive Arbeit auf `thread::Builder::stack_size`. Testläufer nutzen 2-MiB-Threads auf allen OS.
- **Signale:** Gemeinsame `ShutdownSignal`-Abstraktion im Binary (nicht in `sys`): Unix `SIGINT/SIGTERM/SIGHUP` über `tokio::signal::unix`, Windows `ctrl_c/ctrl_break/ctrl_close/ctrl_shutdown` über `tokio::signal::windows`. Ablauf: Annahme stoppen ⇒ Group-Commit leeren ⇒ WAL-Sync ⇒ Lock freigeben. `SIGPIPE` ist in Rust-Binaries ignoriert; `BrokenPipe` (Unix `EPIPE`, Windows `ERROR_BROKEN_PIPE`) beendet den Server sauber.
- **stdio (MCP):** CRLF-tolerant lesen (Test mit `\r\n`), stdout ausschließlich Protokoll (Test existiert: `test_stdout_not_polluted_by_logs`).
- **FD-Limit:** `ensure_fd_limit` beim Start der Fassade aufrufen (heute ohne Aufrufer); macOS-Klemmung (F-13).
- **Indexer/Backup:** Datenverzeichnis markieren: Windows `FILE_ATTRIBUTE_NOT_CONTENT_INDEXED`; macOS Datei `.metadata_never_index` und Time-Machine-Ausschluss-xattr. Defender-Ausnahmen werden **nicht** automatisch gesetzt, nur dokumentiert. Live-Backups der WAL/LSM-Dateien sind inkonsistent; Sicherungen laufen über Checkpoints.
- **Metriken:** `sys::proc::rss_bytes()` (Linux `/proc/self/statm`, macOS `task_info(MACH_TASK_BASIC_INFO)`, Windows `GetProcessMemoryInfo`) ersetzt die `/proc/self/status`-Zugriffe in Benches (F-16).

### 8.5 Verzeichnisse und Schlüsselablage (PLAT-7)

- Standardpfade **nur** in App/CLI: Linux `$XDG_DATA_HOME/contextra` (Fallback `~/.local/share`), macOS `~/Library/Application Support/Contextra`, Windows `%LOCALAPPDATA%\Contextra` (nicht Roaming, nicht Known-Folder-umgeleitete Ordner wie *Dokumente*). `contextra::builder` verlangt weiterhin `with_storage_path`.
- `OsKeyMaterialSource` ist nur CSPRNG (`OsRng`). Die **Aufbewahrung** des Master-/Wrap-Keys ist offen. Optionaler Port `SecretStore` (WP-P11): macOS Keychain, Windows DPAPI/Credential Manager, Linux Secret Service/Keyutils; Default bleibt die private Schlüsseldatei (INV-SYS-SECRET-1). Externe Crate-Wahl (`keyring` o. Ä.) vor Aufnahme gegen `deny.toml` und Dependency-Budget prüfen.
- Restrisiko, das dokumentiert und nicht weggeredet wird: `VirtualLock`/`mlock` schützen nicht vor Hibernation (`hiberfil.sys`) bzw. Suspend-Images; auf macOS mildert FileVault das.

---

## 9. Teststrategie und Evidenz

### 9.1 Konformanzsuite (`contextra-testkit`)

Eine plattformneutrale Suite `sys_conformance` prüft jede Primitive gegen ihren Vertrag und läuft auf allen CI-Targets:

- `sync_file`: Daten sichtbar nach Reopen; Handle ohne Schreibrecht liefert Fehler (Windows) bzw. Erfolg (Unix) **dokumentiert**.
- `sync_dir`/`rename_durable`: Ergebnis entspricht `PlatformCaps.dir_sync`; nie `Ok` bei `Unavailable`.
- `DirLock`: zweiter Erwerb im selben und in einem **Kindprozess** scheitert; nach `SIGKILL`/`TerminateProcess` des Halters gelingt der Erwerb.
- `create_private_file`/`verify_private`: privat ab Geburt (Windows: DACL **vor** erstem Schreibzugriff prüfbar), Symlink-Ablehnung.
- `link_count`, `file_id`, `available_space` (Quota-Fall auf Windows manuell), `classify` (tmpfs/APFS/NTFS/ReFS/exFAT-Image).
- `VaultBuffer`: zwei Buffer, Drop des einen entsperrt den anderen **nicht** (Seiten exklusiv); Windows: Quota-Erweiterung greift; Zeroize beobachtbar.
- Map-Lebenszyklus: Windows `remove_file` auf gemappter Datei ⇒ `InUse`; Unix ⇒ `Pending` durch Registry.
- Rename über offenes Ziel; Retry-Logik mit injiziertem `ERROR_SHARING_VIOLATION` (Test-Backend, kein globales Static).

### 9.2 Crash- und Power-Fail-Evidenz

| Klasse | Linux | macOS | Windows |
| --- | --- | --- | --- |
| E1 | Doku | Doku (`F_FULLFSYNC`) | Doku (`FlushFileBuffers`) |
| E2 | `SIGKILL`-Matrix über bestehende CP-1…CP-30 mit Prozess-Kill (`CrashVfs` bleibt für Logik) | dito | `TerminateProcess`-Matrix |
| E3 | `dm-log-writes`/`dm-flakey` | nur begrenzt: VM-Hard-Reset; **Kein** Anspruch ohne Messung | Hyper-V `Stop-VM -TurnOff` + Write-Cache-Deaktivierung; Voraussetzung für H-W1 und *Regulated* |

`CrashVfs` testet Anwendungslogik, **nicht** OS-Semantik; E2/E3 laufen deshalb mit echten Dateisystemen.

### 9.3 CI-Matrix (neu, `.github/workflows/platform.yml`)

`ubuntu-latest`, `ubuntu-24.04-arm`, `macos-14` (arm64), `macos-13` (x86_64, auslaufend), `windows-latest`. Schritte je Job: `cargo check --workspace --locked`; `cargo clippy -p <crate> --all-targets -- -D warnings`; `cargo test --locked` für `sys`, `durable-fs`, `store`, `vector`, `checkpoint`, `testkit`; `cargo deny check` (`targets = []` deckt alle Targets ab). Linux-Schnellcheck: `cargo check -p contextra-sys --target x86_64-pc-windows-gnu`. Toolchain: `rust-toolchain.toml` (1.89.0) gilt in CI; der Agentenumgebungs-Workaround (`RUSTUP_TOOLCHAIN=stable`, CLAUDE.md §3/§4) bleibt lokal.

Benchmark-Baselines werden je OS geführt (`tools/baseline/<os>/…`); Vergleiche über OS-Grenzen sind verboten (F_FULLFSYNC-Latenz auf macOS liegt strukturell über Linux-`fdatasync`; Group-Commit-Parameter dort getrennt messen).

### 9.4 Neue Gates (Repo-Stil, `tools/platform_gates.py`)

| Gate | Prüfung | Rot, wenn |
| --- | --- | --- |
| G-P1 | Kein `cfg(windows)`/`cfg(not(unix))`-Block in Durability-Pfaden, der `Ok(())` ohne Systemaufruf zurückgibt | No-op-Durability (F-01) |
| G-P2 | `std::os::{unix,windows}`, `libc::`, `windows_sys` und `cfg(unix\|windows\|target_os)` nur in `sys`, `simd`, Tests mit Gate, Bench mit Gate | OS-Code in Ringen ≥ 1 |
| G-P3 | Jede Datei in `tests/`/`benches/` mit Unix-only-API trägt `#![cfg(unix)]` oder Windows-Pendant | ungegatete Tests (F-12) |
| G-P4 | `.gitattributes` vorhanden, Fixtures `-text` | F-14 |
| G-P5 | `API.md` von `sys` synchron zur öffentlichen API (Generator existiert: `generate_interface_spec.py`) | Drift |

---

## 10. Arbeitspakete

Ein Arbeitspaket pro PR (AGENTS Regel 10); Agenten arbeiten disjunkt je Crate/Modul. **WP-P1 legt `lib.rs` und `error.rs` zuerst fest**, damit P2–P7 in disjunkten Dateien parallel laufen.

| WP | Inhalt | Crate(s) | Abhängig von | Abnahme |
| --- | --- | --- | --- | --- |
| **P0** | Baseline: `.gitattributes`; `cargo check --workspace` auf Win/mac; Compile-Fehler beheben; F-12-Gating; `platform.yml`; G-P3/G-P4 | alle | – | `cargo test -p contextra-sys --locked` grün auf 3 OS; F-01…F-18 mit Build bestätigt oder korrigiert |
| **P1** | Fundament: `error.rs` (+`DirSyncUnavailable`, `Locked`, `UnsupportedFs`, `InUse`, `Os`), `caps.rs`, `fs::sync::sync_file`, `fs::meta` (`link_count`, `file_id`, `available_space` Windows), `proc::fd_limit` macOS-Klemmung | `sys` | P0 | Konformanz `sync_file`/`meta`; Linux-Verhalten unverändert (Regressionstest) |
| **P2** | `sync_dir`, `rename_durable`, S-W, Retry 6.4, `probe()`; Erratum PLAT-2/3 | `sys` | P1 | Capability-Tests; Windows-E2; `DirSyncUnavailable` end-to-end |
| **P3** | `fs::lock::DirLock`; Migration `durable-fs::DirLock` | `sys`, `durable-fs` | P1 | Mehrprozess-Test (Kind, `SIGKILL`/`TerminateProcess`) |
| **P4** | `fs::private` (privat ab Geburt, SDDL, Alignment-Fix, `O_NOFOLLOW`, macOS-ACL); Migration `wal/hmac.rs` | `sys`, `store` | P1 | Test „DACL vor erstem Byte“; Alias `acl_win32` deprecated |
| **P5** | `fs::class` (statfs/GetVolumeInformation/Cloud per Komponente), `Cow`; Migration `fs_class`/`check_cow_filesystem` | `sys`, `durable-fs` | P1 | Klassifikationstests mit FS-Images; F-06 geschlossen |
| **P6** | `mem` Neuaufbau: `PageRegion`, `VaultBuffer`, Working-Set-Quota, `DumpExclusion`, `WIPEONFORK`; `LockedRegions` deprecated | `sys`, `db` | P1 | INV-SYS-MEMLOCK-2-Tests; F-08/F-09 geschlossen |
| **P7** | `map`: `open_sealed` (Win `FILE_SHARE_READ`), `advise`; `MapRegistry`; Reader-Epoche in G3; Erratum PLAT-5 | `sys`, `store`, `vector` | P1 | `remove_file`-Matrix je OS; `T-DEL-1` mit lebender Map |
| **P8** | Konsolidierung: `durable-fs`, `store/io_seam`, `vector/durable` rufen `sys::fs`; Duplikate entfernen; Audit Collection-Namen (8.1); Erratum PLAT-4; G-P1/G-P2 scharf | `durable-fs`, `store`, `vector` | P2–P7 | Store-Vollsuite grün auf Windows/macOS (Profil *Standard*); F-01…F-05 geschlossen |
| **P9** | Löschmatrix 8.3 (`media`), `CryptoErased`-Pfad, Profilregel *Regulated*; `T-DEL-1` je OS | `engine`, `store`, `db` | P8 | Canary je OS grün; keine Löschaussage über Matrix hinaus (AGENTS Regel 8) |
| **P10** | Prozess/Lifecycle: Stack-Link-Arg, `ShutdownSignal`, `rss_bytes`, Indexer-/Backup-Markierung, Aufruf `ensure_fd_limit` | `mcp`, `sys`, Bench | P1 | Signal-Tests je OS; Benches laufen ohne `/proc` |
| **P11** | *Optional:* `SecretStore`-Port + OS-Implementierungen | `ports`, neues Adapter-Crate | P4 | Round-Trip je OS; Fallback = private Datei |
| **P12** | App-/Packaging-Anbindung (Abschnitt 11) | App-Crate | P8 | Single-Instance über `DirLock`, Signing-Pipeline |
| **P13** | Power-Fail-Harness (E3) | testkit/Infra | P2 | Belegbericht je OS; Freigabe-/Sperrentscheidung *Regulated* |

**Kritischer Pfad:** P0 → P1 → P2 → P8. Meilensteine:

- **M1** (nach P0): Build und `sys`-Tests grün auf allen Targets.
- **M2** (nach P8): Store lauffähig auf Windows/macOS, E2-belegt, Profil *Standard*, Windows mit Vermerk `DirSyncUnproven`.
- **M3** (nach P9 + P13): *Regulated* auf macOS/Windows nur bei E3-Beleg und aktivem Encryption-at-Rest.

---

## 11. UI/GUI: Tauri vs. egui – Konsequenzen für die OS-Schicht

Die Entscheidung berührt `sys` **nicht**. Sie beeinflusst nur P12:

| Kriterium | Tauri | egui/eframe |
| --- | --- | --- |
| Prozessmodell | Rust-Core + WebView-Prozess, IPC über Commands | in-process, ein Binary |
| Laufzeitabhängigkeit | WebView2 (Windows), WKWebView (macOS), **WebKitGTK (Linux, Distributionsrisiko)** | keine (wgpu/glow) |
| Toolchain/Supply-Chain | zusätzlich Node/npm-Frontend; größerer Abhängigkeitsbaum (relevant für `deny.toml`/Budget-Gate) | rein Rust, kleineres Budget |
| UX-Fähigkeiten | Installer (MSI/NSIS/dmg), Updater, Tray, reiches Web-Ökosystem (Graph-Visualisierung) | Entwickler-/Inspector-UI sehr gut; Installer/Updater manuell |
| Barrierefreiheit | Web-Standard | AccessKit (vorhanden, begrenzter als Web) |
| Signing | Windows Authenticode, macOS Developer-ID + Notarization (beide Pfade nötig) | identisch |

**Gemeinsam, unabhängig von der Wahl:**

1. Der Core hängt hinter einer UI-freien API (`contextra-app-api`: Trait/Befehlssatz). Tauri-Commands und egui-Aufrufe sind dünne Adapter ⇒ Entscheidung bleibt umkehrbar.
2. **Ein Schreiber pro Datenverzeichnis:** Single-Instance wird durch `sys::DirLock` erzwungen, nicht durch Framework-Plugins (die sind höchstens Komfort).
3. Embedded-Modus (UI besitzt die DB) *oder* Sidecar (`contextra-mcp` als Kindprozess, UI als Client). Beide nutzen dieselbe Sperre; im Sidecar-Fall übernimmt der Sidecar den Lock.
4. Datenverzeichnis kommt aus §8.5, nicht aus dem Framework-Pfadauflöser, solange beide konsistent sind.

**Vorläufige Empfehlung:** egui, falls das UI ein Admin-/Inspector-Werkzeug bleibt und kein Installer/Auto-Update/Rich-Graph als Produktanforderung vorliegt (minimale Kopplung, passt zur Dependency-Disziplin des Repos). Tauri, sobald ein endnutzerfähiges Produkt mit Installer, Updater und umfangreicher Visualisierung verlangt wird. Die Entscheidung kann bis P12 fallen; kein Arbeitspaket davor hängt daran.

---

## 12. Risiken und offene Punkte

| ID | Risiko / Offenes | Gegenmaßnahme |
| --- | --- | --- |
| R-1 | H-W1 (Dir-Sync via Datei-Flush) ist unbelegt | E3-Harness (P13); bis dahin `DirSyncUnproven`, *Regulated* gesperrt |
| R-2 | macOS-Power-Fail nicht automatisiert prüfbar | Anspruch auf E1+E2 begrenzen; F_FULLFSYNC-Latenz messen, Group-Commit tunen |
| R-3 | Windows-AV/Indexer erzeugen Flakiness | Retry 6.4, Defender-Ausnahme für CI-Runner, Fehlerzähler in Health |
| R-4 | Alle F-Befunde stammen aus statischem Lesen | P0 verifiziert; Abweichungen werden als Befund-Korrektur im PR vermerkt (Regel 9) |
| R-5 | `File::try_lock` auf exotischen FS (z. B. ältere NFS) | `FsClass` lehnt diese ab; `PlatformCaps.os_lock` prüft per Probe |
| R-6 | Collection-Namen → Dateinamen ungeklärt (8.1) | Audit in P8 vor Windows-Freigabe |
| R-7 | Stack-Größe Windows (F-17) | Prüfauftrag P10: Link-Argument vorhanden? Test mit tiefer Rekursion |
| R-8 | `sys`-API ist `stable`; Umbenennungen brechen Konsumenten | Deprecated-Aliase für eine Minor-Version, `API.md`-Gate (G-P5) |
| R-9 | Rust-Tier-Status von `x86_64-apple-darwin`/`aarch64-pc-windows-msvc` ändert sich | Vor Freigabe gegen Release-Notes der gepinnten Toolchain prüfen |

---

## Anhang A – Erratum-Entwürfe (Einträge für SPEC Anhang A)

- **E-PLAT-1** (D-10 ersetzt): „Windows ist Tier 1 für Profil *Standard*. Dir-Sync folgt S-W; *Regulated* verweigert, bis E3-Evidenz vorliegt.“ Beleg: F-01, §6.3.
- **E-PLAT-2**: „`DirSyncUnavailable` ∈ `sys::Error`; No-op-Durability verboten (G-P1).“ Beleg: F-01.
- **E-PLAT-3** (D-12 teilweise): „OS-Schicht in `sys`; Kompositionslogik bleibt in `durable-fs`/`vector`.“ Beleg: F-02.
- **E-PLAT-4**: „`purged` erfordert keine lebende Map (alle OS).“ Beleg: F-11.
- **E-PLAT-5**: „Overwrite-Scrub nur auf Nicht-COW-FS; APFS/ReFS ⇒ `CryptoErased`.“ Beleg: F-06, §8.3.

## Anhang B – Prüfbefehle je Arbeitspaket (Minimum)

```
cargo test  -p contextra-sys -p contextra-durable-fs --locked
cargo clippy -p contextra-sys --all-targets -- -D warnings
cargo check --workspace --locked
cargo check -p contextra-sys --target x86_64-pc-windows-gnu      # nur Linux-Schnellcheck
python3 tools/platform_gates.py --self-test && python3 tools/platform_gates.py
```
