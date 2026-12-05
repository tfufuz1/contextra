# API.md — `contextra-mvcc`

> Externe Schnittstellen-Spezifikation. Ein Entwickler oder Agent muss dieses Crate nutzen können, ohne dessen Implementierung zu lesen.

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung:** Ring-0/B-Kern für Multi-Version Concurrency Control (MVCC): monotone Sequenz-Historie (`SequenceLog`), RAII-geschützte Snapshot-Pins (`SnapshotRegistry`/`SnapshotGuard`), sharded Transaktions-Staging mit Byte-Budget (`TxBuffer`) sowie deterministische Serializable-Snapshot-Isolation-Validierung (`ReadSet`, `SsiValidator`, `SequenceLogSsiValidator`).
- **Non-Goals:** Keine Disk-/WAL-Persistenz, keine Async-Runtime (`tokio`-frei), kein `unsafe`-Code (`#![forbid(unsafe_code)]`), keine Netzwerk-/IPC-Logik.

## 2. Exporte (Public Surface)

### 2.1 Feature-Flags & Re-Exports (`src/lib.rs`)
- **Features:** Keine eigenen Cargo-Features (`Cargo.toml`); optionaler `cfg(contextra_loom)`-Pfad (E-44) über `contextra-sync` für deterministische Concurrency-Modellprüfung.
- **Root-Re-Exports (`contextra_mvcc::*`):**
  - `pub use contextra_types::{error::{self, ContextraError, Result}, tombstone::{SeqBitTombstone, TombstoneSemanticsCheck}, types::{self, DocId, TenantId, TxId, TOMBSTONE_BIT}};`
  - `pub mod seq_log;`, `pub mod snapshot;`, `pub mod ssi;`, `pub mod tx_buffer;`
  - `pub use seq_log::{SeqLogChange, SeqLogEntry, SequenceLog};`
  - `pub use snapshot::{Blocker, ReapPolicy, Reaped, RegistrationId, RegistrationKind, RevokeReport, SnapshotGuard, SnapshotRegistry, SnapshotRegistryConfig};`
  - `pub use ssi::{PruningBlockerInfo, ReadSet, SequenceLogSsiValidator, SsiValidator};`
  - `pub use tx_buffer::{IndexOp, StagedKey, StagedOpSize, TxBuffer};`

### 2.2 `seq_log` — Sequenz-Log & Sichtbarkeit (`src/seq_log.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehler | Thread-Safety & Determinismus |
|---|---|---|---|
| `DEFAULT_MAX_PIN_DURATION` | `pub const DEFAULT_MAX_PIN_DURATION: Duration = Duration::from_secs(300)` | Default-TTL für manuelle Pins | `Sync` |
| `SeqLogEntry` | `pub struct SeqLogEntry { pub doc_id: DocId, pub insert_seq: u64, pub delete_seq: Option<u64> }` | `is_visible(&self, as_of: u64) -> bool`: `insert_seq <= as_of && delete_seq.map_or(true, \|d\| d > as_of)` | `Clone`, `Send + Sync` |
| `SeqLogChange` | `pub enum SeqLogChange { Insert { doc_id: DocId, seq: u64 }, Delete { doc_id: DocId, seq: u64 } }` | `seq(&self) -> u64`, `doc_id(&self) -> DocId` | `Clone`, `Send + Sync` |
| `SequenceLog` | `pub struct SequenceLog` | `new()`, `with_clock(Arc<dyn Clock>)`, `with_time_fn(F)`, `clock()`, `set_clock()`, `with_max_pin_duration()`, `set_max_pin_duration()`, `max_pin_duration()` | Nicht `Sync` (extern via `RwLock` geschützt); deterministisch über `Clock` |
| `SequenceLog` Pins | `pin_snapshot(&mut self, seq_no: u64)`, `pin_snapshot_at(&mut self, seq_no: u64, at_nanos: u64)`, `unpin_snapshot(&mut self, seq_no: u64)`, `expired_pins[_at]`, `reap_expired_pins[_at]`, `min_retention_seq[_at]` | Verfolgt aktive Snapshot-Pins inkl. Ablaufzeit über `Clock` | Deterministisch bei injizierter `Clock` |
| `SequenceLog` Mutationen/Queries | `record_insert(&mut self, doc_id: DocId, seq: u64)`, `record_delete(&mut self, doc_id: DocId, seq: u64)`, `is_visible(&self, doc_id: DocId, seq_no: u64) -> bool`, `deletion_seq(&self, doc_id: DocId) -> Option<u64>`, `compact(&mut self, min_active_seqno: u64)`, `len(&self) -> usize`, `is_empty(&self) -> bool`, `changes_since(&self, snapshot_seq: u64) -> Vec<SeqLogChange>` | `compact` entfernt nur überschriebene/gelöschte Versionen `< min_active_seqno` | `O(1)`/`O(log N)` |

### 2.3 `snapshot` — Snapshot-Registry & RAII-Pins (`src/snapshot.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehler | Thread-Safety & Determinismus |
|---|---|---|---|
| `SnapshotRegistryConfig` | `pub struct SnapshotRegistryConfig { pub max_active_snapshots: usize, pub max_snapshot_age: Duration }` | Defaults: `100_000` Snapshots, `300 s` | `Copy`, `Send + Sync` |
| `RegistrationId` | `pub struct RegistrationId(u64)` | Eindeutige interne Pin-/Guard-ID | `Copy`, `Eq`, `Ord`, `Hash` |
| `RegistrationKind` | `pub enum RegistrationKind { Guard, ManualPin }` | Unterscheidet RAII-Guard vs. manuelles `pin`/`unpin` | `Copy`, `Eq` |
| `RevokeReport`, `Blocker`, `ReapPolicy`, `Reaped` | Diagnose- & Zwangs-Reap-Typen (`RevokeReport`, `Blocker`, `ReapPolicy`, `Reaped`) | Strukturierte Rückgaben für `revoke_covering_report`, `blockers_up_to`, `reap_expired` | `Send + Sync` |
| `SnapshotRegistry` | `pub struct SnapshotRegistry` (`Clone`-Handle, Klone teilen den Zustand) | `new()`, `with_clock(Arc<dyn Clock>)`, `with_clock_and_config(...)`, `with_time_fn(...)`, `clock()`, `config()`, `set_config(...)` | `Send + Sync` (intern `Mutex<BTreeMap<...>>` + `AtomicU64` Acquire/Release) |
| `SnapshotRegistry` Register | `try_register(&self, seq_no: u64) -> Result<SnapshotGuard>`, `try_register_at(...)`, `try_register_for_tenant(&self, tenant: TenantId, seq_no: u64) -> Result<SnapshotGuard>`, `try_register_for_tenant_at(...)`, `register(...)`, `register_for_tenant(...)`, `register_for_tenant_at(...)`, `register_at(...)` | `try_register*` liefert `Err(ContextraError::...)` bei Erreichen von `max_active_snapshots`. `register*` kappt still oder erzwingt Registrierung (für Test/Legacy) | Kurzer kritischer Abschnitt unter `active`-Mutex; `min_active_seqno` lock-frei via `AtomicU64` |
| `SnapshotRegistry` Abfragen/GC | `min_active_seqno(&self) -> u64` (`u64::MAX` wenn leer), `min_read_snapshot(&self) -> Option<u64>`, `oldest_active_snapshot(&self) -> Option<u64>`, `min_for_compaction(&self, current_seq: u64) -> u64`, `blockers_up_to(&self, up_to: u64, limit: usize) -> Vec<Blocker>` | **Regel (`docs/SPEC.md` P3):** `min_active_seqno()` liefert `u64::MAX` bei 0 Lesern — im Query-Pfad niemals als Snapshot-Seq verwenden; Compaction nutzt `min_for_compaction(current_seq)` | Lock-frei für `min_active_seqno()` (`Ordering::Acquire`) |
| `SnapshotRegistry` Pins & Reap | `pin(&self, seq_no: u64)`, `pin_for_tenant(...)`, `pin_for_tenant_at(...)`, `pin_at(...)`, `unpin(&self, seq_no: u64)`, `longest_active_pin[_at](...)`, `reap_expired(policy, now_nanos)`, `reap_expired_pins[_at](...)`, `revoke_covering(...)`, `revoke_covering_report(...)` | `revoke_covering*` markiert Guards atomar als widerrufen (`AtomicBool`), entfernt aktive Pins | `Send + Sync`, Loom-geprüft (`--cfg contextra_loom`) (`tests/loom_snapshot_registry.rs`) |
| `SnapshotGuard` | `pub struct SnapshotGuard` | `seq_no(&self) -> u64`, `tenant(&self) -> Option<TenantId>`, `is_revoked(&self) -> bool` | `Drop` deregistriert automatisch via `release_by_id`; `Send + Sync` |

### 2.4 `tx_buffer` — Transaktions-Staging (`src/tx_buffer.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehler | Thread-Safety & Determinismus |
|---|---|---|---|
| Konstanten | `STAGING_ENTRY_OVERHEAD_BYTES = 32`, `DEFAULT_SHARD_COUNT = 64`, `DEFAULT_MAX_OPS_PER_TX = 10_000`, `DEFAULT_MAX_READ_SET_KEYS = 100_000`, `DEFAULT_MAX_TX_STAGED_BYTES = 16 MiB`, `DEFAULT_MAX_TOTAL_STAGED_BYTES = 256 MiB` | Sicherheitsgrenzen gegen OOM | `Sync` |
| `TxBufferConfig` | `pub struct TxBufferConfig { tx_timeout, max_active_tx, max_ops_per_tx, max_tx_staged_bytes, max_total_staged_bytes }` | `Default` nutzt obige Konstanten (`tx_timeout = 30s`, `max_active_tx = 64`) | `Clone`, `Serialize`, `Deserialize` |
| `IndexOp<T: Clone>` | `#[non_exhaustive] pub enum IndexOp<T: Clone> { Insert { doc_id: DocId, data: T }, Delete { doc_id: DocId, data: Option<T> } }` | `doc_id(&self) -> DocId`, `estimated_bytes(&self) -> usize` (für `T: StagedOpSize`) | `Send + Sync` wenn `T: Send + Sync` |
| `StagedOpSize` | `pub trait StagedOpSize { fn staged_bytes(&self) -> usize; }` | Impl. für `Vec<T>`, `Bytes`, `(Bytes, Bytes)`, `(Vec<u8>, Vec<u8>)`, `String`, `usize`, `u64`, `u8` | – |
| `TxBuffer<T: Clone>` | `new()`, `new_with_config(...)`, `new_with_config_ext(...)`, `new_with_clock_and_config(...)`, `new_with_time_fn_and_config(...)`, `with_clock(...)`, `with_time_fn(...)`, `clock()`, `staged_bytes()`, `has_tx(tx)`, `begin[_at](tx, ...)`, `register_read(...)`, `try_register_read(...) -> Result<()>`, `record_read(...)`, `min_read_snapshot()`, `get_read_set(tx)`, `read_set(tx)`, `stage(tx, op) -> Result<()>`, `stage_bounded(tx, op) -> Result<()>`, `stage_many(tx, ops) -> Result<()>`, `validate_pending_ops(tx) -> Result<()>`, `drain(tx) -> Vec<IndexOp<T>>`, `discard(tx)`, `len()`, `is_empty()`, `reap_orphans[_at]`, `reap_orphans_bounded[_at]`, `get_ops(tx)`, `tx_timeout()` | `stage*` / `try_register_read` lehnen Budget-/Limit-Überschreitungen typisiert ab (`ContextraError`); `drain`/`discard` geben `global_staged_bytes` frei | Sharded `contextra_sync::RwLock`; niemals > 1 Shard-Lock gleichzeitig; Multi-Shard-Iteration strikt `0..N-1` |
| `TxBuffer<T: StagedOpSize + StagedKey>` (`StagedKey`: `(Vec<u8>, Vec<u8>)`, `(Bytes, Bytes)`) | `stage_kv`, `drain_kv`, `discard_kv`, `reap_orphans_kv()`, `reap_orphans_kv_at(now)`, `reap_orphans_kv_bounded_at(max, now)`, `is_key_staged_for_tx`, `staged_status` | Read-your-own-writes über `key_shards`; KV-Puffer müssen mit den `*_kv`-Reapern geräumt werden, sonst bleibt Key-Tracking stehen | `stage_kv` trägt erst nach erfolgreichem `stage` ein; abgelehnte Operationen sind nie sichtbar |

### 2.5 `ssi` — Serializable Snapshot Isolation (`src/ssi.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehler | Thread-Safety & Determinismus |
|---|---|---|---|
| `DEFAULT_MAX_TRACKED_COMMIT_KEYS` | `pub const DEFAULT_MAX_TRACKED_COMMIT_KEYS: usize = 1_000_000` | Obergrenze bevor Coarsening (`INV-MVCC-SSI-1`) greift | `Sync` |
| `ReadSet` | `new()`, `record_read(key, snapshot_seq)`, `record_prefix(prefix, snapshot_seq)`, `register_read(...)`, `get(key)`, `is_empty()`, `len()`, `clear()`, `min_snapshot_seq()`, `iter()`, `prefixes_iter()`, `keys_map()`, `prefixes_map()` | Maskiert `TOMBSTONE_BIT` aus `snapshot_seq`; behält bei Mehrfachlesung das früheste `snapshot_seq` bei | Deterministische Konfliktprüfung unabhängig von Hash-Order |
| `SsiValidator` | `pub trait SsiValidator { fn validate(&self, tx_id: TxId, read_set: &ReadSet) -> Result<()>; }` | `Err(ContextraError::Conflict(...))` bei Write-Skew, Phantom-Read oder Snapshot `< pruned_through` | Aufrufer koordiniert Commit-Gate |
| `PruningBlockerInfo` | `pub struct PruningBlockerInfo { min_unpruned_seq, pruned_through_seq, tracked_commit_keys, total_seq_buckets, coarsened_seq_buckets, max_tracked_keys, longest_active_snapshot_seq, longest_pin_duration, is_pin_expired }` | Diagnose bei > 80 % Auslastung des Commit-Registers | `Clone`, `Send + Sync` |
| `SequenceLogSsiValidator` | Konstruktoren (`new`, `new_with_bounds`, `new_with_clock_and_bounds`, `new_with_time_fn_and_bounds`, `with_sequence_log`), Builder (`with_clock`, `with_time_fn`, `set_clock`, `clock`, `with_snapshot_registry`, `set_snapshot_registry`, `with_metrics_sink`, `set_metrics_sink`, `with_max_pin_duration`), Ops (`validate`, `validate_and_record`, `record_commit_key`, `record_commit_keys`, `record_commit_keys_with_seq`, `prune_through`, `prune_through_checked`, `forget_from`, `pruned_through`, `tracked_commit_keys`, `max_tracked_keys`, `diagnose_pruning_blocker[_at]`) | Fail-closed (`INV-MVCC-SSI-1`): Coarsening erzeugt LCP-Präfixe mit 0 % False Negatives; die Kapazität weist nie ab, sondern vergröbert (`M-7`), nur Leser mit Snapshot unterhalb der Vergröberungsgrenze erhalten zusätzliche Konflikte; `validate_and_record` führt Validierung + Write-Registrierung atomar unter einem Write-Lock aus | `Send + Sync` (`Arc<RwLock<CommittedWrites>>` + `AtomicU64`) |

### 2.6 Tatsächliche Workspace-Konsumenten
- `crates/contextra-store/src/{memtable.rs, compaction/{engine.rs, tests.rs}, erasure/purge_lsm.rs, lsm/{engine.rs, commit.rs, group_commit.rs, recovery.rs, ops/write.rs}}` (`SnapshotRegistry`, `SnapshotGuard`, `TxBuffer`, `ReadSet`, `SequenceLogSsiValidator`, `SsiValidator`, `IndexOp`)
- `crates/contextra-engine/src/background_workers/{orphan_workers.rs, tests.rs}` (`SnapshotRegistry`, `TxBuffer`, `reap_expired`, `reap_orphans_bounded`)
- `crates/contextra-vector/src/hnsw/staging.rs` (`TxBuffer`, `IndexOp`)
- `crates/contextra-checkpoint/src/hardlink_cloner.rs` (`SnapshotRegistry` / `SnapshotGuard`)

## 3. Importe (Externe Abhängigkeiten)
| Crate | Importierte Symbole | Zweck & Annahmen |
|---|---|---|
| `contextra-types` | `ContextraError`, `Result`, `DocId`, `TenantId`, `TxId`, `TOMBSTONE_BIT`, `SeqBitTombstone`, `TombstoneSemanticsCheck` | Domänentypen & Fehler (`size_of::<ContextraError>() <= 24`, keine Panics) |
| `contextra-ports` | `Clock`, `SystemClock`, `MetricsSink` | Deterministische Zeitquelle für Timeouts/Pin-Alter sowie optionale Metrik-Emission |
| `contextra-sync` | `Arc`, `Mutex`, `RwLock`, `StdArc`, `StdRwLock`, `atomic`, `thread` | Loom-kompatible Fassade; Grenztypen `StdArc`/`StdRwLock` bleiben uninstrumentiert |
| `ahash` | `AHashMap` | Schnelle Hashmaps; **Annahme:** SSI-Validierung und Prefix-Coarsening bleiben deterministisch (Sortierung vor LCP-Extraktion) |
| `bytes`, `serde`, `thiserror`, `tracing` | `Serialize`/`Deserialize`, Tracing-Makros | Serialisierung von `TxBufferConfig`/`IndexOp`, strukturiertes Logging |

## 4. Stabilitäts- & Breaking-Change-Regeln
- **Breaking (erfordert Koordination mit `store`, `engine`, `vector`, `checkpoint` + Update `API.md`):** Änderungen an `pub`-Signaturen von `SnapshotRegistry`, `SnapshotGuard`, `TxBuffer`, `IndexOp` (Varianten/Felder), `ReadSet`, `SsiValidator`, `SequenceLogSsiValidator` oder an den Default-Safety-Budgets (`TxBufferConfig`, `DEFAULT_MAX_TRACKED_COMMIT_KEYS`).
- **Frei intern refaktorierbar:** Interne Shard-Struktur (`TxShard`, `KeyShard`), `SeqBucket`-Coarsening-Heuristik (solange `INV-MVCC-SSI-1` mit 0 % False Negatives gilt), interne `BTreeMap`-Repräsentation in `SnapshotRegistry` und `SequenceLog`.
