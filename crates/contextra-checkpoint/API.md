# API.md — `contextra-checkpoint`: externe Crate-Grenze

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 (abgeglichen mit `docs/SPEC.md` MSA v3.1, Basis `a46206512` / `a4dfa1e79`). **IST** = im Code oder per Lauf belegt. **SOLL** = Zielzustand laut `DEC-xx` (kanonisch in `SPEC.md` §1) und `docs/SPEC.md` §6.7 (`S-07`). Belege `EV-xx`: `SPEC.md` §2.
> Ersetzt die frühere generierte Signaturliste. Korrektur: die dort als öffentlich geführten `create_dir_all`, `read_dir`, `metadata`, `remove_file`, `hard_link`, `copy`, `Loom*` liegen im privaten `cfg(loom)`-Modul `fs` und sind **nicht exportiert**.

## 0. Verantwortung / Non-Goals
- Benannte Checkpoint-Metadaten (BLAKE3-Manifest) über `StorageEngine`, Sequenz-Pins, RAII-Guards, Orphan-Registry, SSTable-Datei-Klon.
- Non-Goals: kein Backup-Format (Klon ohne WAL/Manifest), keine eigene Storage-Engine, keine Verschlüsselung, keine Authentizität (Prüfsumme ohne Schlüssel), keine Erasure-Durchführung.

> **WARNUNG (IST, P0, EV-01…EV-03):** Mit `contextra_store::LsmStorage` löscht `restore_checkpoint` / `Checkpoint::restore` sichtbar alle Checkpoint-Metadaten; ein anschließendes `LsmStorage::open` scheitert mit `WalTruncationDetected`. Bis `WP-02` und `WP-05` DONE sind: keinen Restore-, Rollback- oder `recover_orphaned_checkpoints`-Pfad auf persistenten Daten aufrufen. Das schließt `open_and_recover*` ein.

## 1. Features, Konstanten, Fehlertyp
- Cargo-Features: **keine** (`Cargo.toml` hat keinen `[features]`-Abschnitt). `cfg(feature = "mvcc")` ist unerreichbar (`DEC-16`).
- Öffentliche Konstanten: keine.
- Kein eigenes Fehler-Enum (`CheckpointError` aus der README existiert nicht). Alles liefert `contextra_types::Result<T>`; Ausnahmen mit `std::io::Result`: `OrphanRegistry::register_orphan`, `OrphanState::persist_*`, `InstanceOrphanRegistry::{persist_sync, flush_orphan_registry}`.

| `ContextraError` | Quelle |
|---|---|
| `InvalidInput` | leerer/whitespace Bezeichner, > 256 `char`s, leere Manifest-Komponente |
| `Serialization` | JSON-Fehler, Prüfsummen-Mismatch |
| `CheckpointNotFound` | `restore_checkpoint` |
| `Transaction` | Serialisierungsbarriere |
| `Erased` | IST: optional bei `with_gate` (`restore_checkpoint` prüft `ReadGate`, falls gesetzt) |
| `Internal` | TxId-Überlauf/-Regression, Konstruktorfehler, konsumierter Guard, `rollback_blocking` in Tokio, Flush-Fehler |
| `Io`, `cross_device_link(..)` | Hardlink-Cloner |
| unverändert durchgereicht | Fehler der `StorageEngine` |

## 2. Re-Exports (`src/lib.rs`)
`CheckpointGuard`, `PinGuard`, `CheckpointHardlinkCloner`, `DefaultHardlinkCloner`, `HardlinkCloneResult`, `SnapshotPinner`, `CheckpointManifest`, `CheckpointMeta`, `StateCheckpoint`, `CheckpointRegistry`, `PersistentCheckpointStore`, `InstanceOrphanRegistry`, `OrphanRegistry`⚠, `OrphanState`, `PinId`, `PinnedSeqNoOrphan`, `RecoveryReport`, `monotonic_timestamp_ms`, `monotonic_timestamp_ms_with`, `global_orphan_registry`⚠, `register_pinned_seq_no_orphan`⚠, `register_orphaned_checkpoint`⚠, `get_orphaned_checkpoints`⚠, `get_orphaned_checkpoints_for_namespace`, `clear_orphaned_checkpoint`⚠, `clear_all_orphaned_checkpoints`⚠, `await_pending_rollbacks`, `pending_rollback_count`, `orphaned_checkpoint_count`. (⚠ = `#[deprecated]`.) Alle Module sind privat.

## 3. `PersistentCheckpointStore<S: StorageEngine>` (`src/store.rs`)
`Send + Sync`. Schreiboperationen laufen über `tokio::sync::Mutex write_lock`, nicht reentrant. **Genau eine Instanz je `(storage, namespace)`**; IST auch zwischen Namespaces desselben `storage` nicht kollisionsfrei (`DEC-03`).

### 3.1 Konstruktion
| Signatur | Vertrag IST | SOLL |
|---|---|---|
| `pub async fn open(storage: Arc<S>, namespace: impl Into<String>) -> Result<Self>` | Registry-Datei `{namespace}_orphaned_checkpoints.json` **relativ zum CWD**; Namespace unvalidiert; Err bei persistiertem HWM < gescannter Maximal-TxId | deprecated (`DEC-10`); Validierung (`DEC-04`) |
| `pub async fn open_with_orphan_registry(storage: Arc<S>, namespace: impl Into<String>, orphan_registry: Arc<InstanceOrphanRegistry>) -> Result<Self>` | Übernimmt die Clock der Registry; Index leer; **pinnt vorhandene Checkpoints nicht neu** | Re-Pin (`DEC-07`), Validierung |
| `pub async fn open_and_recover(storage: Arc<S>, namespace: impl Into<String>) -> Result<(Self, RecoveryReport)>` | `open` + Pin- + Checkpoint-Recovery | `DEC-07`, `DEC-11` |
| `pub async fn open_and_recover_with_orphan_registry(storage, namespace, orphan_registry) -> Result<(Self, RecoveryReport)>` | wie oben | wie oben |
| `pub fn new(storage, namespace) -> Result<Self>` / `pub fn new_with_orphan_registry(storage, namespace, orphan_registry) -> Result<Self>` | blockiert; Multi-Thread-RT: `block_in_place`; Current-Thread-RT: eigener OS-Thread + `join` | `new` deprecated |
| `pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self` | Registry-Clock nur geändert, wenn deren `Arc` exklusiv ist, sonst stille Divergenz | dokumentiert, P2 |
| `pub fn with_gate(mut self, gate: Arc<dyn ReadGate>) -> Self` | IST: wirkt nur auf `restore_checkpoint` | SOLL: optional oder entfällt in `checkpoint` (`D-34` Rev. 6, `DEC-12`) |
| `pub fn with_metrics_sink(mut self, Arc<dyn MetricsSink>) -> Self`, `pub fn set_metrics_sink(&mut self, Arc<dyn MetricsSink>)` | Histogramm `checkpoint_duration_seconds{status=commit\|rollback}` | unverändert |

SOLL neu (`DEC-03`, `WP-06`): `pub struct CheckpointTxAllocator` und `pub async fn open_with_allocator(storage, namespace, orphan_registry, allocator: Arc<CheckpointTxAllocator>) -> Result<Self>`.

### 3.2 Operationen
| Signatur (`pub`) | Vor-/Nachbedingung, Fehler, Durability |
|---|---|
| `async fn create_checkpoint(&self, name: &str, collection_id: &str, seq_no: u64, tx_id: TxId, metadata: Value) -> Result<CheckpointMeta>` | IST: validiert; pin → `put` + `commit` des Manifests unter `{ns}:checkpoint:{name}`; Fehler → unpin. `seq_no`/`tx_id` werden nicht gegen den Store geprüft. Durability = die von `StorageEngine::commit`. Überschreiben mit gleicher `seq_no` leckt einen Pin; zwei Namen mit gleicher `seq_no` verfälschen den Cache (EV-04). SOLL: `DEC-04`, `DEC-05` |
| `async fn drop_checkpoint(&self, name: &str) -> Result<()>` | Fehlender Name → `Ok(())` (EV-09; verbindlich, `DEC-15`). delete → commit → unpin → Cache. IST: Unpin-Fehler hinterlässt veralteten Cache |
| `async fn get_checkpoint(&self, name: &str) -> Result<Option<CheckpointMeta>>` | Cache zuerst (ohne erneute Prüfsumme). IST bei `seq_no`-Kollision falscher Datensatz (EV-04) |
| `async fn list_checkpoints(&self) -> Result<Vec<CheckpointMeta>>` | Prefix-Scan, verifiziert Manifeste (Legacy-`CheckpointMeta` ohne Prüfsumme akzeptiert), sortiert nach `seq_no`; ein defekter Eintrag → Err für alle. Ohne `write_lock`, ersetzt den Cache (Race, `DEC-06`) |
| `async fn restore_checkpoint(&self, name: &str) -> Result<CheckpointMeta>` | IST: Gate-Prüfung → Barriere `last_tx_id() > meta.tx_id` ⇒ `Transaction` → `rollback_to_tx`. **Destruktiv, siehe Warnung.** SOLL (`DEC-01`, `S-07`): `last == meta.tx_id` ⇒ `Ok(meta)` ohne Mutation; sonst `Err(Transaction)`. (`Contextra::restore_checkpoint` setzt `LsmStorage` auf `meta.tx_id` und baut HNSW-/Text-/Graph-Indizes deterministisch neu auf.) |
| `fn create_guard(&self, tx_id: TxId) -> Result<CheckpointGuard<S>>` | teilt Registry, Skip-Zähler, Metrik-Senke; die Store-Clock wird **nicht** weitergegeben (Guard nutzt die Registry-Clock) |
| `async fn allocate_tx(&self) -> Result<TxId>` | `INTERNAL_BASE + raw`, `raw < 1_000_000`, danach dauerhaft `Internal`. IST: nicht eindeutig (`DEC-03`) |
| `async fn recover_orphaned_pins(&self) -> Result<Vec<PinId>>` | unpinnt alle Registry-Pins; Einzelfehler geloggt, Eintrag bleibt |
| `async fn recover_orphaned_checkpoints(&self) -> Result<Vec<TxId>>` | IST: alle Namespaces der Registry; Barriere-Verstoß **löscht** den Eintrag (EV-08); sonst `rollback_to_tx`. SOLL: `DEC-01`, `DEC-11` |
| `async fn create_hardlink_clone(&self, seq_no, source_dir: &Path, target_dir: &Path, snapshot_pinner: &(dyn SnapshotPinner + '_)) -> Result<HardlinkCloneResult>` | delegiert an §5 |
| `fn orphan_registry(&self) -> &Arc<InstanceOrphanRegistry>`; `async fn flush_orphan_registry/shutdown/close(&self) -> Result<()>` | Flush; ohne Aufruf gehen nur im RAM vorgemerkte Orphans verloren |
| `fn register_pinned_seq_no_orphan(&self, PinnedSeqNoOrphan)`, `fn register_orphaned_checkpoint(&self, StateCheckpoint)`, `fn get_orphaned_checkpoints(&self) -> Vec<StateCheckpoint>`, `fn clear_orphaned_checkpoint(&self, TxId)` | Delegation an die Registry |
| `fn clear_all_orphaned_checkpoints(&self)` | löscht **auch alle Pin-Orphans** (`clear_all`) |
| `fn skipped_rollback_count`, `fn checkpoint_guard_skipped_rollback_count`, `fn checkpoint_counter` (`&self -> u64`) | Zähler |
| `fn monotonic_timestamp_ms(&self) -> u64` | nicht fallend, nicht streng steigend |
| `fn clock(&self) -> &Arc<dyn Clock>` | – |

### 3.3 Traits
| Trait | Inhalt |
|---|---|
| `pub trait CheckpointRegistry: contextra_ports::Checkpoint + Send + Sync` | `save_checkpoint(meta)`, `load_checkpoint(seq_no) -> Option<CheckpointMeta>`, `list_checkpoints()`; Defaults: `orphan_registry() -> None`, `recover_orphaned_pins`, `recover_orphaned_checkpoints`, `flush_orphan_registry` (alle `BoxFuture`, No-op). IST: `save_checkpoint` schreibt **ohne Pin und ohne `validate_identifier` vor dem Lock** (Validierung erst in `CheckpointManifest::new`) |
| `impl contextra_ports::CheckpointCoordinator` (`Meta = CheckpointMeta`) | Delegation an §3.2. `drop_named_checkpoint` weicht von der Port-Doku ab (kein `NotFound`) → `EXT-04` |
| `impl contextra_ports::Checkpoint` | `take_snapshot(tx)`: `graph_hash = blake3("seq-{last_seq_no}")` (kein Graph-Inhalt). `restore(state)`: **ohne Barriere, Gate, `write_lock`** (EV-02); `graph_hash` ignoriert. SOLL `DEC-02` |

## 4. Guards (`src/guard.rs`)
`Send` bei `S: StorageEngine`. `Drop`: kein Disk-I/O, nur `parking_lot`-Mutex der Registry; ruft eine ggf. injizierte `MetricsSink` auf.

| Signatur (`pub`) | Vertrag |
|---|---|
| `PinGuard::pin(storage: Arc<S>, seq_no: u64, orphan_registry: Arc<InstanceOrphanRegistry>) -> Result<Self>` (async); `pin_with_clock(.., clock)` | pinnt; `#[must_use]` |
| `PinGuard::defuse(self)` | Pin bleibt bestehen |
| `PinGuard::unpin(self) -> Result<()>` (async) | IST: Fehler/Cancel ⇒ Pin weder gelöst noch als Orphan erfasst. SOLL `DEC-09` |
| `PinGuard::clock(&self)` | – |
| `CheckpointGuard::new(cp, storage, namespace)`, `with_clock(.., clock)` | **IST Datenverlust:** private Registry, die mit dem Guard stirbt (EV-07). SOLL deprecated (`DEC-10`) |
| `CheckpointGuard::for_agent_step(storage, tx)`, `for_agent_step_with_clock(storage, tx, clock)` (async) | wie oben; lädt synchron eine CWD-Datei; SOLL deprecated |
| `for_agent_step_with_registry(storage, tx, registry)` (async), `with_registry(cp, storage, ns, registry)`, `with_registry_and_counter(.., skipped)`, `with_registry_counter_and_clock(.., skipped, clock)` | empfohlene Konstruktoren |
| `with_metrics_sink(self, sink)`, `with_metrics_sink_opt(self, Option<sink>)`, `clock(&self)`, `checkpoint(&self) -> Result<&StateCheckpoint>` | – |
| `commit(self) -> Result<StateCheckpoint>` | **committet nichts im Storage**, entschärft nur; Registry-Flush fire-and-forget, außerhalb Tokio keiner |
| `rollback(self) -> Result<()>` (async) | Barriere → `rollback_to_tx`. IST: bei Err/Cancel kein Orphan (EV-08). SOLL `DEC-01`: `last < tx` ⇒ `storage.rollback(tx)`; `last == tx` ⇒ `Ok`; `last > tx` ⇒ `Err`; bei Err/Cancel Orphan (`DEC-09`) |
| `rollback_blocking(self) -> Result<()>` | in Tokio-Kontext `Err(Internal)`; IST verbraucht auch dann den Guard, `Drop` registriert den Orphan |

## 5. Hardlink-Cloner (`src/hardlink_cloner.rs`)
| Symbol | Vertrag |
|---|---|
| `pub trait SnapshotPinner: Send + Sync { fn pin_seq_no(&self, seq_no: u64) -> Box<dyn Any + Send + Sync>; }` | Drop des Rückgabewerts gibt frei. Impls: passende Closures, `()` (**kein Schutz**) |
| `pub trait CheckpointHardlinkCloner: Send + Sync { fn clone_sstable_hardlinks<'a>(&'a self, seq_no, source_dir: &'a Path, target_dir: &'a Path, snapshot_pinner) -> BoxFuture<'a, Result<HardlinkCloneResult>>; }` | siehe unten |
| `pub struct DefaultHardlinkCloner`, `new()`, `Default`, `Copy` | Klont nur fertige `*.sst`; `seq_no` pinnt, **filtert nicht** (Verzeichnis-Scan, Manifest erst ab `V4`). Ziel fehlt oder ist leer; Quell-/Zielüberlappung ⇒ `Err`. Staging, `fsync` je Datei, `sync_dir`, `rename`, `sync_dir` Elternverzeichnis; nach `Err` kein Teilstand. `MANIFEST` wird nicht geklont (`docs/SPEC.md` §6.7 offen) |
| `pub struct HardlinkCloneResult { pub source_seq_no: u64, pub linked_files: Vec<PathBuf> }` | `linked_files` sortiert (auch Kopien); `wal_tail_offset` entfernt (`D-08`) |

## 6. Datentypen (`src/meta.rs`, `src/manifest.rs`)
| Symbol | Vertrag |
|---|---|
| `pub struct CheckpointMeta { name, collection_id: String, seq_no: u64, tx_id: TxId, metadata: serde_json::Value, created_at: u64 }` | **Persistenzformat** (JSON); alle Felder `pub` |
| `CheckpointMeta::{to_workflow_state, into_workflow_state}(&self) -> WorkflowState` | `graph_hash = blake3("seq-{seq_no}")`, deterministisch |
| `pub struct StateCheckpoint { tx_id: TxId, timestamp_ms: u64, namespace: Option<String> /* serde default */ }` | **Persistenzformat** (Orphan-Datei) |
| `pub struct CheckpointManifest { meta, components: Vec<String>, checksum: String }`; `new(meta, components) -> Result<Self>`; `verify(&self) -> Result<()>` | `checksum` = BLAKE3-Hex über `serde_json::to_vec(&(&meta,&components))`. Integrität, keine Authentizität. **Persistenzformat** |

## 7. Orphan-API (`src/orphan.rs`)
`InstanceOrphanRegistry: Send + Sync`; zwei `parking_lot::Mutex`, ein `AtomicBool`.

| Signatur (`pub`) | Vertrag |
|---|---|
| `new(path)`, `load_sync(&Path)`, `Default` | synchrones Lesen; `""` = nur RAM; `Default` = `temp_dir()/contextra_orphaned_checkpoints.json`. IST: defekte/unlesbare Datei ⇒ leer (EV-07b). SOLL `DEC-08` |
| `new_with_vfs(path, Arc<dyn Vfs>)`, `with_vfs(self, vfs)` (lädt nicht neu), `with_clock`, `set_clock`, `clock()`, `vfs()` | – |
| `register_orphan_sync`, `register_checkpoint_sync` | RAM, dedupliziert (Pins nach `seq_no`, Checkpoints nach `tx_id`), setzt dirty |
| `flush_orphan_registry(&self) -> io::Result<()>` (async) | IST: **ignoriert das injizierte Vfs** (EV-07a); ohne Vfs nicht atomar, kein fsync |
| `persist_sync(&self)` | nutzt Vfs, falls gesetzt |
| `get_orphan_pins`, `get_orphaned_checkpoints`, `drain_orphan_pins`, `drain_orphaned_checkpoints`, `clear_orphan_pin(u64)`, `clear_orphaned_checkpoint(TxId)`, `clear_all` | `drain_*`/`clear_*` persistieren synchron und blockierend; Fehler nur geloggt |
| `OrphanState { checkpoints, pinned_seq_nos, persist_path }`; `persist_sync`, `persist_vfs(&dyn Vfs)`, `load_sync(&Path)`, `load_vfs(&dyn Vfs, &Path)` | **Dateiformat** (JSON pretty) |
| `PinId = u64`; `PinnedSeqNoOrphan { seq_no: u64, timestamp_ms: u64 }` | – |
| `RecoveryReport { recovered_pins: Vec<PinId>, recovered_checkpoints: Vec<TxId> }`; `is_empty()`, `total_recovered()` | SOLL zusätzlich `retained_checkpoints: Vec<TxId>` (`DEC-11`, bricht Struct-Literale) |
| `monotonic_timestamp_ms_with(&dyn Clock) -> u64`, `monotonic_timestamp_ms() -> u64` | Wanduhr in ms; trotz Name **nicht** monoton |
| `OrphanRegistry`⚠: `new`, `Default`, `register_orphan(PinId) -> io::Result<()>`, `get_orphans`, `clear_all`, `recover_and_clean<S>(&S) -> Result<Vec<PinId>>` | Wrapper um Instanz-Registry |
| `global_orphan_registry()`⚠, `register_pinned_seq_no_orphan`⚠, `register_orphaned_checkpoint`⚠, `get_orphaned_checkpoints`⚠, `get_orphaned_checkpoints_for_namespace(&str)`, `clear_orphaned_checkpoint(TxId)`⚠, `clear_all_orphaned_checkpoints()`⚠, `await_pending_rollbacks()` (async), `pending_rollback_count()`, `orphaned_checkpoint_count()` | No-op / leer / 0; **verwirft Eingaben**. Entfernung: `DEC-16` |

## 8. Workspace-Konsumenten (IST, per `grep` über `crates/`, `benchmarks/`)
| Aufrufer | Nutzung |
|---|---|
| `crates/contextra-engine/src/contextra_impl/lifecycle.rs` | `InstanceOrphanRegistry::new(config.orphan_registry_path \| <db>/.orphan_registry.json)` |
| `crates/contextra-engine/src/contextra_impl/diagnostics.rs`, `src/lib.rs` (Feld) | `Arc<InstanceOrphanRegistry>` als Accessor `orphan_registry()` |
| `crates/contextra-engine/src/lib.rs` | `pub use contextra_checkpoint;` ⇒ gesamte Oberfläche ist transitiv öffentlich (kein Pfad-Nutzer im Workspace gefunden) |
| `crates/contextra-db/tests/instance_orphan_registry_test.rs` | Registry, `StateCheckpoint`, `PinnedSeqNoOrphan`, **deprecated Globals** |
| `crates/contextra-db/tests/{checkpoint_layer_bounds,checkpoint_stress}.rs` | `PersistentCheckpointStore::new` (wandern nach `crates/contextra/tests/` gemäß `D-28` in `F0.2/F0.4`) |
| `benchmarks/migration_benchmarks.rs` | `PersistentCheckpointStore::new` |
| `crates/contextra-db/Cargo.toml` | Dependency; keine Nutzung in `contextra-db/src` (entfällt mit `D-28`) |

Kein Produktionscode im Workspace instanziiert `PersistentCheckpointStore`, `CheckpointGuard`, `PinGuard` oder den Cloner. Das Gate-Wiring (`with_gate`) hat dort keinen Aufrufer.
`crates/contextra-engine/src/collection/search/checkpoint.rs::CheckpointPinGuard` ist ein eigener Typ ohne Bezug zu diesem Crate.

## 9. Importe
| Quelle | Symbole → Zweck | Annahme dieses Crates | Gilt für `LsmStorage`? |
|---|---|---|---|
| `contextra_ports::StorageEngine` | `get, put, delete, commit, rollback, flush, scan_prefix` → Metadaten | `commit` ist durabel; `scan_prefix` liefert nur committete Werte | Durability: nicht in diesem Audit geprüft. IST scannt `scan_prefix` bei `u64::MAX` |
| dito | `last_tx_id` → Barriere | höchste sichtbare Nutzer-TxId | Ja: TxIds `>= INTERNAL_BASE` zählen nicht |
| dito | `rollback(tx)` | verwirft nur den ungeflushten Puffer von `tx` | Ja (`lsm/ops/maintenance.rs`) |
| dito | `rollback_to_tx(tx)` | Zustand = Stand nach `tx`, crash-sicher, Systemschlüssel bleiben | **Nein** (EV-01, EV-03) → `EXT-01` |
| dito | `pin_checkpoint, unpin_checkpoint` | refcountet, bis Unpin wirksam | refcountet, **flüchtig**; entfernbar durch `reap_expired` (`EXT-03`) |
| `contextra_ports::{Checkpoint, CheckpointCoordinator, BoxFuture}` | implementierte Ports | – | – |
| `contextra_ports::{Clock, SystemClock}` | Zeitstempel, Dauer | `monotonic_nanos` nicht fallend | – |
| `contextra_ports::Vfs` | `read`, `write_atomic` → Orphan-Datei | `write_atomic` ist atomar und durabel | Vertrag des Ports, je Impl zu prüfen |
| `contextra_ports::ReadGate` | IST: `is_active, epoch, check_version(..).is_blocked()` (optional in `checkpoint`; `ReadGate` bleibt für `StoreErasureKernel` erhalten) | Epoche streng monoton | – |
| `contextra_ports::MetricsSink` | `record_histogram` | nicht blockierend, panikfrei (Aufruf in `Drop`) | – |
| `contextra_types::{ContextraError, Result, TxId, Seq, WorkflowState}` | Fehler, IDs | `[TxId::INTERNAL_BASE, u64::MAX]` = Systembereich, `INTERNAL_BASE = u64::MAX - 1_000_000` | Der Bereich ist nicht exklusiv für dieses Crate zugesichert |
| `tokio` | `fs`, `sync::Mutex`, `spawn_blocking`, Runtime | Transition E29 in `deny.toml` bis 2027-04-30 | – |
| `blake3`, `serde`, `serde_json`, `parking_lot`, `tracing`, `bytes` (nur Tests/Mocks im Crate genutzt; in `src` Prod-Code nicht importiert) | Hash, Format, Locks, Logs | `serde_json`-Map-Reihenfolge stabil (`preserve_order` nirgends aktiviert gefunden) | – |

Erlaubte interne Kanten (`capabilities.toml`): `contextra-ports`, `contextra-types`. Dev-only: `contextra-testkit`.

## 10. Stabilität
| Frei änderbar | Breaking (Aufrufer anpassen) | Migrationsfall (Fixture + Kompatibilitätstest) |
|---|---|---|
| private Module, `CheckpointIndex`, interne Funktionen, Logtexte, Lock-Interna bei gleichem Vertrag | jede Signatur/Entfernung aus §2–§7; neues `pub`-Feld in `RecoveryReport`; neue Pflichtmethode in `CheckpointRegistry`; geänderte `Ok`/`Err`-Semantik | Schlüssel `{ns}:checkpoint:{name}` und `{ns}:checkpoint:__sys_tx_counter__`; JSON von `CheckpointManifest`, `CheckpointMeta`, `TxCounterMeta`, `OrphanState`; Checksum-Eingabe; Metrikname |

Bewusste SOLL-Verhaltensänderungen: `DEC-01`, `DEC-02`, `DEC-04`, `DEC-08`, `DEC-11`, `DEC-13`, `DEC-14`. Jede wird beim Merge hier von SOLL nach IST überführt.
