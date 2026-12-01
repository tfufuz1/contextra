# `contextra-durable-fs` — Externe Schnittstellen-Spezifikation (`API.md`)

> **STATUS: ABGEKÜNDIGT / ZUR ENTFERNUNG VORGEMERKT (`D-27`, `WP R0.2`)**
> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1, §3.2 Nr. 1, §4 R-4, §9 `R0.2`, Anhang A `D-27`) · Stand: 2026-12-01

## 1. Crate-Verantwortung & Non-Goals

- **Verantwortung (IST am `HEAD`):** Autarke Ring-0-Abstraktion für crash-sichere Dateisystemoperationen (`RealFs`, `StdVfs`, `Vfs`), synchrones `fsync`-Poisoning (`DurableHandle`, `AtomicHealthState`, `INV-FSYNC-1`), atomare Dateieretzung (`INV-VFS-ATOMIC-1`), Append-only-Journal (`AppendOnlyJournal`, `PendingDeleteJournal`) und File-Scrubbing (`scrub`).
- **Ring / Klasse:** Ring 0 / Klasse `A` (`#![forbid(unsafe_code)]`).
- **SOLL-Status (`D-27`):** **0 Workspace-Abhängige.** Das Crate wird in `WP R0.2` per `git rm -r crates/contextra-durable-fs/` vollständig entfernt. Die benötigten OS-Primitiven (`DirLock` via `File::try_lock`, `write_atomic`, `sync_dir`, `PlatformCaps`, `INV-FSYNC-1`) liegen zentral in `contextra-sys` (`R-4`).
- **Non-Goals:** Keine neuen Konsumenten anbinden; `scrub` entfällt ersatzlos (`D-34`).

---

## 2. Exporte (Public Surface am `HEAD`)

### 2.1 Feature-Flags (`Cargo.toml`)

| Feature | Default | Wirkung |
| --- | --- | --- |
| `std` | Ja | Standardbibliothek |
| `crc` | Ja | Aktiviert `crc32fast` für Journal-Prüfsummen |
| `serde` | Nein | `Serialize`/`Deserialize` |
| `tracing` | Nein | Diagnose-Tracing |
| `inspect` | Nein | Inspektions-Hilfsfunktionen |

### 2.2 Öffentliche Typen & Funktionen (`src/lib.rs`)
- **Fehler (`error.rs`):** `#[non_exhaustive] pub enum DurableFsError` (`Io`, `NotFound`, `PoisonedHandle`, `InvalidArgument`, `Corruption`, `ScrubRefused`, `UnsupportedFilesystem`), Alias `pub type Error = DurableFsError`, `pub type Result<T>`. Impl `From<DurableFsError> for std::io::Error`.
- **Health (`health.rs`):** `HealthState` (`Healthy = 0`, `Degraded = 1`, `ReadOnly = 2`, `Poisoned = 3`), `HealthEvent` (`FsyncFailure`, `Enospc`, `ReadChecksumWarning`, `Recovered`), `AtomicHealthState` (lock-freier `AtomicU8`-CAS-Loop mit `AcqRel`/`Acquire`).
- **Handle & Top-Level-Ops (`lib.rs`):**
  - `PoisonedHandle`, `DurableHandle<F: FaultInjector = NoFault>` (`new`, `new_with_injector`) — vergiftet Handle dauerhaft bei `fsync`-Fehler (`INV-FSYNC-1`).
  - `FsClass` (`LocalSupported`, `Network`, `Fuse`, `CloudSync`, `Unknown`), `fs_class(path: &Path) -> Result<FsClass>`.
  - `flush_file(file: &File, kind: FlushKind) -> Result<()>`, `flush_dir(dir: &Path) -> Result<()>`, `rename_durable(from: &Path, to: &Path) -> Result<()>`.
- **VFS (`vfs.rs`):** `Vfs`, `RealFs`, `StdVfs` (`Send + Sync`, synchrone I/O).
- **Journale (`journal.rs`):** `AppendOnlyJournal`, `PendingDeleteJournal`, `JournalSyncPolicy`, `RecordRecoveryPolicy`.
- **Fault Injection (`fault_injector.rs`):** `FaultInjector`, `NoFault`.
- **Plattform (`platform.rs`):** `FlushKind`.
- **Scrubbing (`scrub.rs`, abgekündigt per `D-34`):** `scrub_file_with_rate_limit`, `scrub_if_safe`, `scrub_if_safe_with_injector`, `ScrubOutcome`, `ScrubPolicy`, `ScrubReceipt`, `ScrubRefusal`.

### 2.3 Concurrency- & Durability-Vertrag
- Alle Typen nutzen synchrone I/O ohne `tokio`; `AtomicHealthState` ist `Send + Sync` und lock-frei.
- `INV-FSYNC-1`: Nach jedem fehlgeschlagenen Flush ist der Handle/Zustand irreversibel `Poisoned`.
- `INV-VFS-ATOMIC-1`: Temp-Datei im selben Verzeichnis → `sync_file` → `rename` → `sync_dir`.

### 2.4 Workspace-Konsumenten
- **Keine (`0` Konsumenten)** im Produktions- oder Testcode des Workspaces (`docs/SPEC.md` §3.2 Nr. 1).

---

## 3. Importe (Externe Abhängigkeiten)

| Abhängigkeit | Genutzte Symbole | Zweck | Getroffene Annahmen |
| --- | --- | --- | --- |
| `thiserror` | `#[derive(Error)]` | `DurableFsError` | – |
| `crc32fast` *(opt., `crc`)* | CRC-32 IEEE | Journal-Integrität | – |
| `serde` *(opt.)*, `tracing` *(opt.)* | Traits / Makros | Optionale Serialisierung / Logging | – |
| *(Dev)* `contextra-testkit`, `tempfile`, `proptest`, `criterion` | Test-Doubles / Benchmarks | Lokale Tests & `fs_bench` | – |

---

## 4. Stabilitäts- & Breaking-Change-Regeln

- **Freeze & Decommissioning (`D-27`):** Keine neuen Features oder API-Erweiterungen zulässig. Einzige geplante Änderung ist die vollständige Entfernung des Crates in `WP R0.2` (`git rm -r crates/contextra-durable-fs/`).
