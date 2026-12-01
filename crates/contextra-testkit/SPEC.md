# `contextra-testkit` — Interne Schnittstellen- & Design-Spezifikation (`SPEC.md`)

> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2, §3.1, §3.2, §4, §6.4, §9) · Stand: 2026-12-01

## 1. Architektur-Entscheidungen (`DEC-xx`)

| ID | Entscheidung | Begründung / Referenz |
| --- | --- | --- |
| **DEC-TK-01** | **Tooling-Isolation (`INV-EMBED-1`, `#![forbid(unsafe_code)]`):** `contextra-testkit` darf ausschließlich in `[dev-dependencies]` stehen und keinen `unsafe`-Code enthalten. | `docs/SPEC.md` §3.1, §4 R-2 |
| **DEC-TK-02** | **Erhalt der Löschketten-Testmodule & Entkopplung `CrashVfs` (`D-34` Rev. 6, `WP R0.3a`):** `erasure_model`, `erasure_mocks`, `canary`, `conformance::erasure_layer` und `tests/loom_erasure.rs` bleiben für den schlanken Löschkern erhalten. Entfernt/bereinigt wird nur `tests/invariant_coverage.rs` (tote Referenz `docs/erasure/13-contextra-testkit.md`). `CrashVfs` wird vom Feature `erasure-conformance` entkoppelt und dauerhaft als allgemeines POSIX-Crash-VFS bereitgestellt. | `docs/SPEC.md` §3.1, §3.2 Nr. 2 (`D-34` Rev. 6) |
| **DEC-TK-03** | **Determinismus ohne OS-Zeit/OS-Zufall (`R-3`):** Alle Test-Doubles und Suiten nutzen `BTreeMap`/`BTreeSet` (keine `HashMap`/`HashSet`), explizite Seeds (`XorShift` mit `splitmix64`-Init in `crash_vfs.rs`) und `ManualClock` statt Systemzeit. Einzige Ausnahme ist `bench_support::require_real_fsync()`, die bewusst reale Host-I/O-Latenz misst. | `docs/SPEC.md` §4 R-3, §8.3 |
| **DEC-TK-04** | **`StorageEngine` `KvPair`-Migration (`S-05`, `WP R2.1`):** `InMemoryStorageEngine` und `conformance::storage` werden synchron mit `contextra-ports` auf `KvPair = (Bytes, Bytes)` und `(Vec<KvPair>, Option<Bytes>)` umgestellt. | `docs/SPEC.md` §6.4, §9 (`R2.1`) |
| **DEC-TK-05** | **Non-Panicking Conformance-Vertrag:** Alle `conformance::run_*`-Funktionen sammeln Fehler in `ConformanceResult` statt direkt zu panicken; Panics erfolgen erst auf Ebene des Test-Callers via `assert_conformance!`. | `src/conformance/mod.rs` |

---

## 2. Modul- & Abhängigkeitsgraph

```text
lib.rs (Re-Exports: doubles, fault, model, Top-Level-Typen)
 ├── manual_clock.rs      ──► contextra_ports::Clock
 ├── fault_vfs.rs         ──► contextra_ports::{Vfs, VfsFile, VfsOpenOptions}
 ├── crash_vfs.rs         ──► contextra_ports::{Vfs, VfsFile, VfsOpenOptions}, contextra_types::Result
 ├── in_memory_store.rs   ──► contextra_ports::{StorageEngine, StorageStats}, contextra_types::{Result, TxId}
 ├── in_memory_vector.rs  ──► contextra_ports::{VectorIndex, VectorIndexStats}, contextra_types::*
 ├── in_memory_text.rs    ──► contextra_ports::{TextIndex, TextIndexStats}, contextra_types::*
 ├── in_memory_graph.rs   ──► contextra_ports::{GraphIndex, GraphIndexStats}, contextra_types::*
 ├── mocks.rs             ──► contextra_ports::{EmbeddingProvider, MetricsSink, BoxFuture}
 ├── reference_model.rs   ──► (nur std::collections::BTreeMap)
 ├── bench_support.rs     ──► (nur std::{fs, io, process::Command, time::Instant})
 └── conformance/
      ├── mod.rs          ──► failure, macros, clock, rng, vfs, storage, vector, text, graph, metrics
      └── erasure_layer   ──► [ENTFÄLLT in R0.3a]
```

- **Verbotene Abhängigkeiten:**
  - Keine Abhängigkeit auf Ring-1..4-Crates (`contextra-store`, `contextra-engine`, `contextra`, `contextra-sys`, `contextra-simd`).
  - Keine Abhängigkeit zwischen den `in_memory_*`-Modulen untereinander (jedes Double implementiert isoliert genau einen Port).
  - Kein `tokio` in `[dependencies]` (nur in `[dev-dependencies]` für eigene Tests).

---

## 3. Daten-Ownership & Zustandsmaschinen

1. **Transaktionales Staging (`InMemoryStorageEngine`, `InMemoryVectorIndex`, `InMemoryTextIndex`, `InMemoryGraphIndex`):**
   - Zustand: `(data, staged[TxId], last_tx)`.
   - `put`/`insert`/`delete` schreiben ausschließlich in `staged[tx_id]` (unsichtbar für Lesezugriffe).
   - `commit(tx_id)` entnimmt `staged.remove(&tx_id)` und überführt die Operationen atomar in `data` (bei `InMemoryStorageEngine` mit `seq.fetch_add(1, Ordering::SeqCst) + 1`).
   - `rollback(tx_id)` verwirft `staged.remove(&tx_id)` spurlos.
2. **`FaultVfs` Crash-Zustandsmaschine:**
   - Normalbetrieb → `trigger_crash()` setzt `crashed = true` → jede I/O-Operation liefert `ErrorKind::BrokenPipe` → `reset_counters()` setzt `crashed = false` und Zähler auf `0`, **ohne** `files` zu löschen (simuliert Neustart mit erhaltenem Disk-Inhalt).
3. **`CrashVfs` Dual-State (Flüchtig vs. Durabel):**
   - Trennt ungesyncte Datei-/Verzeichnisänderungen vom durablen Snapshot.
   - Nach Auslösen eines Crashpunkts (gezählt über `OpKind`) liefert **jede** Operation (inkl. Reads) `ErrorKind::Interrupted` (Testcode darf `Interrupted` nicht endlos retrien).
   - `reboot()` verwirft den flüchtigen Zustand und stellt exakt den durablen Snapshot wieder her.
4. **`ReferenceModel`:**
   - `pending_writes: Vec<RefOp>` → `commit()` inkrementiert `current_seq` nur bei nicht-leerem Puffer und hängt `(commit_seq, Some(val) | None)` an `history[key]`.
   - `get_at(key, seq)` sucht rückwärts die jüngste Version mit `version_seq <= seq`.

---

## 4. Concurrency-, Lock- & Durability-Modell

- **Lock-Hierarchie:**
  - Alle In-Memory-Doubles nutzen flache, disjunkte `parking_lot::RwLock`-Instanzen (`data`, `staged`, `last_tx`). Wo mehrere Locks für `commit()` benötigt werden, wird `staged` zuerst entnommen oder strikt in fester Reihenfolge `staged` → `data` → `last_tx` gesperrt.
  - **Keine Sync-Locks über `.await`:** Alle `BoxFuture`-Methoden schließen ihre synchronen `parking_lot`-Zugriffe ab, bevor das Future zurückgegeben oder gepollt wird.
- **Atomics:**
  - `ManualClock::nanos`, `InMemoryStorageEngine::seq`, `FaultVfs::{read_count, write_count, sync_count, crashed}` nutzen `Ordering::SeqCst` für strikte deterministische Sichtbarkeit über Threads hinweg.
- **Sonderfall `TestMetricsSink`:** Nutzt `std::sync::Mutex` (mit `unwrap_or_else(|e| e.into_inner())` gegen Poisoning); Vereinheitlichung auf `parking_lot::Mutex` ist optional in `PLAN.md`.

---

## 5. Interne Schnittstellen-Tabelle

| Komponente | Datei | Signatur / Typ | Invarianten | Aufrufer im Crate |
| --- | --- | --- | --- | --- |
| `XorShift` | `src/crash_vfs.rs` | `pub(crate) struct XorShift(u64)` (`new`, `next_u64`, `below`) | Deterministisch via `splitmix64`; Zustand ≥ 1 | `crash_vfs` |
| `StagedOp` | `src/in_memory_store.rs` | `enum StagedOp { Put(Vec<u8>), Delete }` | Nur innerhalb `TxId`-Staging | `InMemoryStorageEngine` |
| `StagedVectorOp` | `src/in_memory_vector.rs` | `enum StagedVectorOp { Insert(Vec<f32>), Delete }` | Länge == `self.dim`, alle Werte endlich | `InMemoryVectorIndex` |
| `StagedTextOp` | `src/in_memory_text.rs` | `enum StagedTextOp { Insert(String), Delete }` | `normalize_term` deterministisch | `InMemoryTextIndex` |
| `StagedGraphOp` | `src/in_memory_graph.rs` | `enum StagedGraphOp { AddEntity, AddEdge, RemoveEdge }` | Keine selbständigen Zyklen-Limits | `InMemoryGraphIndex` |
| `check_write_fault` / `check_read_fault` | `src/fault_vfs.rs` | `fn check_*_fault(&self) -> io::Result<()>` | Zählt erst nach `crashed` & `fail_all` | `FaultVfs` |
| `measure_fsync` | `src/bench_support.rs` | `fn measure_fsync(path: &Path) -> io::Result<f64>` | 200 × 4 KiB-Writes, räumt Probe-Datei auf | `require_real_fsync` |
