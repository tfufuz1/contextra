# `contextra-testkit` — Externe Schnittstellen-Spezifikation (`API.md`)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1, §3.1–§3.2, §4, §9) · Stand: 2026-12-01

## 1. Crate-Verantwortung & Non-Goals

- **Verantwortung:** Deterministische Test-Doubles (`ManualClock`, `InMemoryStorageEngine`, `InMemoryVectorIndex`, `InMemoryTextIndex`, `InMemoryGraphIndex`, `MockEmbedder`, `TestMetricsSink`), Fehlerinjektion/Crash-Simulation (`FaultVfs`, `CrashVfs`), MVCC-Referenzorakel (`ReferenceModel`), Port-Konformitätssuiten (`conformance::*`) und Fsync-Benchmark-Validierung (`bench_support`).
- **Ring / Klasse:** Tooling / `T` (`#![forbid(unsafe_code)]`).
- **Non-Goals:** Keine produktive Persistenz, kein `tokio`-Runtime-Management, keine produktive Einbindung (`INV-EMBED-1`: ausschließlich `[dev-dependencies]`, niemals `[dependencies]`). Das veraltete `tests/invariant_coverage.rs` (tote Referenz `docs/erasure/13-contextra-testkit.md`) wird in `WP F1.2` entfernt; `erasure_model`, `erasure_mocks`, `canary`, `conformance::erasure_layer` und `loom_erasure` bleiben für die schlanke Löschkette (`D-34` Rev. 6) erhalten.

---

## 2. Exporte (Public Surface)

### 2.1 Feature-Flags (`Cargo.toml`)

| Feature | Default | Wirkung / Status |
| --- | --- | --- |
| `testkit` | Ja | Aktiviert Standard-Testkit-Funktionalität |
| `erasure-conformance` | Ja *(bleibt, `CrashVfs` entkoppelt)* | Schaltet `gates`, `erasure_mocks`, `canary`, `erasure_model`, `conformance::erasure_layer`, `mint_witness_for_tests` frei. **Hinweis (`D-34` Rev. 6):** `crash_vfs` wird in `F1.2` aus diesem Flag herausgelöst und dauerhaft verfügbar gemacht; die Löschketten-Testmodule bleiben für die Verifikation des schlanken Löschkerns erhalten. |

### 2.2 Re-Exports auf Crate-Ebene (`contextra_testkit::*`)

- **Baukasten-Gruppenmodule (`src/lib.rs`):**
  - `pub mod doubles` (`InMemoryGraphIndex`, `InMemoryStorageEngine`, `InMemoryTextIndex`, `InMemoryVectorIndex`, `ManualClock`, `mocks::*`)
  - `pub mod fault` (`FaultConfig`, `FaultVfs`)
  - `pub mod model` (`RefOp`, `ReferenceModel`)
- **Direkte Re-Exports (`src/lib.rs`):**
  `FaultConfig`, `FaultVfs`, `InMemoryGraphIndex`, `InMemoryStorageEngine`, `InMemoryTextIndex`, `InMemoryVectorIndex`, `ManualClock`, `MockEmbedder`, `TestMetricsSink`, `MetricEvent`, `RefOp`, `ReferenceModel`.

### 2.3 Öffentliche Typen, Traits, Funktionen & Fehlersemantik

#### A. Deterministische Zeit (`manual_clock.rs`)
- `pub struct ManualClock` (`#[derive(Debug)]`, `Default` startet bei `1_000_000_000` ns = 1 s nach `UNIX_EPOCH`)
  - `pub fn new(initial_nanos: u64) -> Self`
  - `pub fn advance(&self, duration: Duration)` — saturating add bis `u64::MAX` (`Ordering::SeqCst`)
  - `pub fn set_nanos(&self, nanos: u64)` — absolutes Setzen (kann Monotonie verletzen, bewusst für Tests)
  - `pub fn now_nanos(&self) -> u64`, `pub fn now_secs_f64(&self) -> f64`, `pub fn now_system_time(&self) -> SystemTime`
  - Impl `contextra_ports::Clock` (`now_unix_nanos`, `monotonic_nanos`).
  - **Concurrency:** Lock-frei über `AtomicU64` (`SeqCst`), `Send + Sync`.

#### B. Fehlerinjektion & Crash-Simulation (`fault_vfs.rs`, `crash_vfs.rs`)
- `pub struct FaultConfig` (`#[derive(Debug, Clone, Default)]`):
  - `pub fail_writes_after: Option<usize>`
  - `pub fail_syncs_after: Option<usize>`
  - `pub fail_reads_after: Option<usize>`
  - `pub fail_all: bool`
- `pub struct FaultVfs` (`#[derive(Debug, Clone, Default)]`):
  - `pub fn new() -> Self`
  - `pub fn set_config(&self, config: FaultConfig)`
  - `pub fn trigger_crash(&self)` — setzt Crash-Flag; folgende Read/Write/Sync-Ops liefern `io::ErrorKind::BrokenPipe`.
  - `pub fn reset_counters(&self)` — setzt Zähler (`read_count`, `write_count`, `sync_count`) und Crash-Flag zurück; Dateiinhalte bleiben erhalten.
  - `pub fn write_file(&self, path: &Path, data: &[u8]) -> io::Result<()>` (bei Injektion: `ErrorKind::WriteZero` / `BrokenPipe` / `Other`; schreibt bei Fehler nichts in den Speicher)
  - `pub fn read_file(&self, path: &Path) -> io::Result<Vec<u8>>` (bei Injektion: `UnexpectedEof` / `BrokenPipe` / `Other`; fehlende Datei: `NotFound`)
  - `pub fn sync(&self) -> io::Result<()>`
  - Impl `contextra_ports::Vfs` / `VfsFile` (in-memory, `RwLock<BTreeMap<PathBuf, Vec<u8>>>` + `AtomicUsize`/`AtomicBool` `SeqCst`).
  - **Concurrency:** `Send + Sync`, interne `Arc<RwLock<...>>` (nie über `.await` gehalten).
- `pub mod crash_vfs` *(aktuell `#[cfg(feature = "erasure-conformance")]`, ab `F1.2` dauerhaft aktiv)*:
  - `pub struct CrashSeed(pub u64)`
  - `pub enum OpKind { Create, Write, SetLen, Rename, Remove, ... }`
  - `pub struct CrashVfs` (trennt flüchtigen und durablen POSIX-Zustand; nach Crashpunkt liefert jede Operation `io::ErrorKind::Interrupted`; `write_atomic` ist eine atomare Operation alt/neu).
  - **Durability-Modell:** `write_at`/`set_len` nur flüchtig; `sync_data`/`sync_all` macht Inhalt durabel (nicht Namen); `sync_dir(p)` macht Namensänderungen unterhalb `p` durabel.

#### C. In-Memory Port-Referenzen (`in_memory_*.rs`)
Alle 4 Typen sind `#[derive(Debug, Clone)]`, `Send + Sync`, ohne Disk-I/O, mit transaktionalem `TxId`-Staging (`parking_lot::RwLock` + `BTreeMap`):
- `pub struct InMemoryStorageEngine` — impl `contextra_ports::StorageEngine` (MVCC via `(Vec<u8>, u64)`-History, `AtomicU64` `SeqCst` für `seq`).
- `pub struct InMemoryVectorIndex` (`pub fn new(dim: usize) -> Self`) — impl `contextra_ports::VectorIndex` (euklidischer Score `1.0 / (1.0 + dist)`, validiert Dimension und Endlichkeit `NaN`/`Inf` → `ContextraError::invalid_input`, deterministisches Tie-Breaking über `DocId`).
- `pub struct InMemoryTextIndex` (`pub fn new() -> Self`) — impl `contextra_ports::TextIndex` (Lowercase + Umlaut-Normalisierung `ä→ae`, `ö→oe`, `ü→ue`, `ß→ss`; Token-Overlap-Score).
- `pub struct InMemoryGraphIndex` (`pub fn new() -> Self`) — impl `contextra_ports::GraphIndex` (gerichteter Graph `BTreeMap<(EntityId, EntityId), Edge>`, BFS-Dämpfung `0.8 * edge.weight`).

#### D. Mocks (`mocks.rs`)
- `pub struct MockEmbedder { pub dim: usize, pub fixed_output: Option<Vec<f32>> }`:
  - `pub fn new(dim: usize) -> Self`, `pub fn with_fixed_output(fixed_output: Vec<f32>) -> Self`
  - Impl `contextra_ports::EmbeddingProvider` (`provider_name() == "mock"`, liefert `fixed_output` oder `vec![0.1f32; self.dim]`).
- `pub enum MetricEvent { Counter { name, value, labels }, Gauge { name, value, labels }, Histogram { name, value, labels } }`
- `pub struct TestMetricsSink` (`#[derive(Debug, Default, Clone)]`):
  - `pub fn new() -> Self`, `pub fn events(&self) -> Vec<MetricEvent>`, `pub fn clear(&self)`
  - Impl `contextra_ports::MetricsSink` (nutzt `std::sync::Mutex`, `PoisonError` defensiv über `into_inner()` behandelt).

#### E. MVCC-Referenzmodell (`reference_model.rs`)
- `pub enum RefOp { Put { key: Vec<u8>, value: Vec<u8> }, Delete { key: Vec<u8> } }`
- `pub struct ReferenceModel` (`#[derive(Debug, Clone, Default)]`, reines `std::collections::BTreeMap`, `Send + Sync`, keine Locks):
  - `new()`, `put(&mut self, key: &[u8], value: &[u8])`, `delete(&mut self, key: &[u8])`, `rollback(&mut self)`
  - `commit(&mut self) -> u64`, `commit_batch(&mut self, ops: Vec<RefOp>) -> u64` (leerer Puffer lässt `current_seq` unverändert)
  - `snapshot_seq(&self) -> u64`, `get_at(&self, key: &[u8], seq: u64) -> Option<Vec<u8>>`, `scan_prefix_at`, `scan_range_at`, `get_latest`, `scan_prefix_latest`, `snapshot_map_at`
  - `erase_key(&mut self, key: &[u8])` *(Prüfung in `F1.2`: ob für physische Compaction-Tests behalten oder entfernt)*.

#### F. Port-Konformitätssuiten (`conformance::*`)
- `conformance::failure::{ConformanceFailure, ConformanceResult}` (panicken selbst nicht; Auswertung über `assert_conformance!` in `conformance::macros`).
- Suites: `run_clock_suite`, `run_rng_suite`, `run_vfs_suite`, `run_storage_engine_suite`, `run_vector_index_suite`, `run_text_index_suite`, `run_graph_index_suite`, `run_metrics_sink_suite`.

#### G. Benchmark-Validierung (`bench_support.rs`)
- `pub fn require_real_fsync() -> io::Result<()>`
  - **Vorbedingung:** Prüft `BENCH_DATA_DIR` (oder `target/bench-fsync-probe`) via `findmnt -n -o FSTYPE -T` auf Block-Dateisystem (lehnt `tmpfs`/`ramfs` ab) und misst Median-`sync_all()`-Latenz über 200 × 4 KiB-Writes (Minimum `20.0 µs`). Override nur explizit über `CONTEXTRA_BENCH_ALLOW_FAST_FS=1`.

#### H. Löschketten-Testexporte (`#[cfg(feature = "erasure-conformance")]`)
- `gates`, `erasure_mocks`, `canary`, `erasure_model`, `conformance::erasure_layer`, `mint_witness_for_tests(...)` — bleiben für die Verifikation von `StoreErasureKernel` und den realen Layern (`TextErasure`, `HnswErasure`, `GraphErasure`) erhalten (`D-34` Rev. 6).

### 2.4 Workspace-Konsumenten (`[dev-dependencies]`)
Gemäß `docs/SPEC.md` §3.1 und `src/lib.rs` genutzt in `[dev-dependencies]` von: `contextra`, `contextra-checkpoint`, `contextra-crypto`, `contextra-engine`, `contextra-graph`, `contextra-store` (sowie `contextra-bench` / `contextra-durable-fs` bis zu deren Entfernung/Bereinigung).

---

## 3. Importe (Externe Abhängigkeiten)

| Abhängigkeit | Genutzte Symbole | Zweck | Getroffene Annahmen |
| --- | --- | --- | --- |
| `contextra-ports` (mit `feature = ["testkit"]`) | `Clock`, `Rng`, `Vfs`, `VfsFile`, `VfsOpenOptions`, `StorageEngine`, `StorageStats`, `VectorIndex`, `VectorIndexStats`, `TextIndex`, `TextIndexStats`, `GraphIndex`, `GraphIndexStats`, `EmbeddingProvider`, `EmbeddingError`, `MetricsSink`, `BoxFuture` | Vertragsdefinitionen für Doubles & Konformitätssuiten | `BoxFuture<'a, T>` ist `Send`; Port-Signaturen (z. B. `KvPair = (Bytes, Bytes)` ab `F3.2`) bleiben synchron |
| `contextra-types` | `ContextraError`, `Result`, `DocId`, `TxId`, `Entity`, `EntityId`, `Edge`, `ScoredDocument` | Gemeinsame Domain- & Fehlertypen | `ContextraError::invalid_input(...)` existiert; `DocId`/`TxId`/`EntityId` sind `Ord + Clone` |
| `bytes` | `Bytes` | `StorageEngine`-Adapter-Typen | Zero-Copy-Refcount |
| `parking_lot` | `RwLock`, `Mutex` | Synchronisation der In-Memory-Doubles & `CrashVfs` | Keine Guards über `.await` |
| `tracing` | Makros/Events | Diagnoseausgaben | Optional im Testbetrieb |

---

## 4. Stabilitäts- & Breaking-Change-Regeln

- **Frei intern refaktorierbar:** Interne Maps (`StoreDataMap`, `StagedTxMap`), interne PRNG-Implementierung (`XorShift` in `crash_vfs.rs`), interne Zählerstruktur von `FaultVfs`, private Helper in `bench_support.rs`.
- **Breaking Changes (erfordern Abstimmung mit allen Workspace-Testsuiten):**
  1. Änderungen an den Top-Level-Re-Exports (`doubles`, `fault`, `model`, `ManualClock`, `FaultVfs`, `CrashVfs`, `ReferenceModel`, `InMemory*`).
  2. Änderungen an Signaturen der `conformance::run_*_suite`-Funktionen oder `ConformanceResult`.
  3. Änderung von `StorageEngine`-Signaturen (z. B. `KvPair = (Bytes, Bytes)` in `WP F3.2`) erfordert im selben PR die Anpassung von `InMemoryStorageEngine` und `conformance::storage`.
  4. `WP F1.2`: `tests/invariant_coverage.rs` (tote Referenz `docs/erasure/13-contextra-testkit.md`) bereinigen/entfernen und `CrashVfs` unabhängig von `erasure-conformance` exportieren.
