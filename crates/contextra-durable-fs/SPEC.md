# `contextra-durable-fs` — Interne Schnittstellen- & Design-Spezifikation (`SPEC.md`)

> **STATUS: ABGEKÜNDIGT / ZUR ENTFERNUNG VORGEMERKT (`D-27`, `WP R0.2`)**
> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1, §3.2 Nr. 1, §4 R-4, §9 `R0.2`) · Stand: 2026-12-01

## 1. Architektur-Entscheidungen (`DEC-xx`)

| ID | Entscheidung | Begründung / Referenz |
| --- | --- | --- |
| **DEC-DFS-01** | **Vollständiger Rückbau des Crates (`D-27`, `WP R0.2`):** `crates/contextra-durable-fs/` (3.174 LOC inkl. Tests, 0 Abhängige) wird per `git rm -r` entfernt. | `docs/SPEC.md` §3.2 Nr. 1, Anhang A `D-27` |
| **DEC-DFS-02** | **Konsolidierung der OS-Primitiven in `contextra-sys` (`R-4`):** `DirLock` (`File::try_lock`, ohne Unlink-on-Drop), `write_atomic` (Schema `.{zieldatei}.{pid}.{atomic_counter}.tmp`), `sync_dir` (mit `ContextraError::DirSyncUnavailable` auf Windows), `PlatformCaps` und `INV-FSYNC-1` (`ContextraError::Poisoned`) werden ausschließlich in `contextra-sys` gepflegt. | `docs/SPEC.md` §4 R-4, §9 `R1.1` |
| **DEC-DFS-03** | **Entfall von `scrub` (`D-34`):** Sicheres Überschreiben (`scrub.rs`) gehört zum gestrichenen Behörden-Erasure-Apparat und wird nicht nach `contextra-sys` portiert. | `docs/SPEC.md` §1, §3.2 Nr. 2 (`D-34`) |

---

## 2. Modul- & Abhängigkeitsgraph (IST am `HEAD` vor Entfernung)

```text
lib.rs (DurableHandle, FsClass, flush_file, flush_dir, rename_durable)
 ├── error.rs          ──► thiserror, std::io
 ├── fault_injector.rs ──► (Trait FaultInjector, NoFault)
 ├── health.rs         ──► std::sync::atomic::AtomicU8
 ├── platform.rs       ──► std::fs::File, std::path::Path
 ├── vfs.rs            ──► platform, error, fault_injector
 ├── journal.rs        ──► vfs, error, crc32fast (opt.)
 └── scrub.rs          ──► fault_injector, error (entfällt ersatzlos per D-34)
```

- **Verbotene Abhängigkeiten:** Keine Abhängigkeit auf höhere Ringe; keine neuen Verweise aus anderen Workspace-Crates auf `contextra-durable-fs`.

---

## 3. Daten-Ownership & Zustandsmaschinen

1. **`HealthState` (`health.rs`):**
   - Zustände: `Healthy (0) → Degraded (1) | ReadOnly (2) | Poisoned (3)`.
   - `Poisoned` ist ein absorbierender Endzustand (`if self == Self::Poisoned { return Self::Poisoned; }`), unabhängig von nachfolgenden `HealthEvent::Recovered`.
2. **`DurableHandle<F>` (`lib.rs`):**
   - Kapselt `Option<File>`, `is_poisoned: bool`, `injector: F`.
   - Bei fehlgeschlagenem Sync wird `is_poisoned = true` gesetzt; weitere Writes/Flushes liefern `DurableFsError::PoisonedHandle`.

---

## 4. Concurrency-, Lock- & Durability-Modell

- **Lock-Freiheit:** `AtomicHealthState` nutzt lock-freie `compare_exchange_weak`-Loops (`AcqRel` / `Acquire`).
- **Durability-Barrieren:** `flush_file` → `sync_file`, `flush_dir` → `sync_dir_path`, `rename_durable` → `std::fs::rename` gefolgt von `flush_dir(parent)`.
- **Altlast-Hinweis:** `lib.rs:1` trägt `#![allow(clippy::disallowed_types, clippy::disallowed_methods)]` — entfällt mit der Löschung des Crates.

---

## 5. Interne Schnittstellen-Tabelle (IST am `HEAD`)

| Komponente | Datei | Signatur / Typ | Invarianten | Aufrufer im Crate |
| --- | --- | --- | --- | --- |
| `sync_file` / `sync_dir_path` | `src/platform.rs` | `pub(crate) fn sync_file / sync_dir_path` | OS-spezifischer Flush | `lib.rs`, `vfs.rs` |
| `generate_tmp_path` / `TmpFileGuard` | `src/vfs.rs` | `pub(crate)` Temp-Pfad + Drop-Cleanup | Temp-Datei im Zielverzeichnis | `lib.rs` |
| `is_cloud_sync_path` | `src/lib.rs` | `fn is_cloud_sync_path(path: &Path) -> bool` | Heuristik für Cloud-Sync-Ordner | `fs_class` |
