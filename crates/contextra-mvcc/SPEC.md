# SPEC.md — `contextra-mvcc`

> Mikrofeingranulare interne Design-Spezifikation für präzise Änderungen bei minimalem Kontextverbrauch.

## 1. Architektur-Entscheidungen (`DEC-xx`)
- **DEC-01 (Synchron & `tokio`-frei, Ring 0/B):** `contextra-mvcc` bleibt vollständig synchron ohne Async-Runtime; alle Locks sind kurzlebig und werden niemals über `.await`-Grenzen gehalten (`capabilities.toml`, `docs/SPEC.md` §3.1).
- **DEC-02 (Fail-Closed SSI-Coarsening, `INV-MVCC-SSI-1`):** Bei Überschreiten von `DEFAULT_MAX_TRACKED_COMMIT_KEYS` (`1_000_000`) werden älteste `SeqBucket::Exact`-Einträge über sortierte LCP-Extraktion (`coarsen_keys_to_prefixes`) in `SeqBucket::Coarsened` überführt. Garantiert 0 % False Negatives (konservative False Positives zulässig).
- **DEC-03 (Lock-freies Snapshot-Minimum via `AtomicU64`):** `SnapshotRegistry::min_active_seqno` wird via `Ordering::Acquire`/`Release` gepflegt (`u64::MAX` bei 0 aktiven Snapshots). Query-Pfade dürfen niemals `u64::MAX` als Lese-Snapshot nutzen; Compaction nutzt `min_for_compaction(current_seq)` (`docs/SPEC.md` P3).
- **DEC-04 (Loom-fähige Primitives, E-44):** Alle Module nutzen `contextra_sync`; `RUSTFLAGS="--cfg contextra_loom"` schaltet auf Loom (`docs/SPEC.md` §8.1). `SnapshotRegistry` ist ein `Clone`-Handle auf `Arc<Inner>` (Looms `Arc` erlaubt keine `self: &Arc<Self>`-Receiver). Grenztypen bleiben auch unter Loom nicht instrumentiert: `StdArc` (von außen gereichte `Arc`s, `Arc<dyn Port>`) und `StdRwLock` (Metrik-Sink-Zelle aus `store`). `config` liegt in einem eigenen Blatt-Mutex, der nie unter `active` genommen wird. Std-basierte Unit-Tests sind unter Loom ausgeblendet.
- **DEC-05 (Prefix-Tracking für Range-Scans, `S-05`):** `ReadSet::record_prefix` ist der verbindliche Mechanismus gegen Phantom-Reads; `LsmStorage::scan_prefix_tracked` (`docs/SPEC.md` §6.4) muss `ReadSet::record_prefix` aufrufen.
- **DEC-06 (Determinismus über `Clock` & Sortierung):** Timeouts (`tx_timeout`), Pin-Alter (`max_pin_duration`) und Coarsening nutzen injizierbare `Arc<dyn Clock>` bzw. explizite Sortierung, niemals `std::time::Instant::now()` direkt oder nicht-deterministische Hash-Iterationen im Entscheidungs-Output.

## 2. Modul- & Abhängigkeitsgraph
```
lib.rs (Re-Exports & Crate-Doku)
 ├── seq_log.rs   (imports: contextra_ports::Clock, crate::types)
 ├── snapshot.rs  (imports: contextra_ports::Clock, contextra_sync, crate::{error, types})
 ├── ssi.rs       (imports: seq_log::SequenceLog, snapshot::SnapshotRegistry, contextra_ports::{Clock, MetricsSink}, contextra_sync, ahash)
 └── tx_buffer.rs (imports: ssi::ReadSet, contextra_ports::Clock, contextra_sync, ahash, serde)
```
- **Interne Exporte:** `snapshot::Inner::release_by_id` (`pub(crate)`) für `SnapshotGuard::drop`.
- **Verbotene Abhängigkeiten:**
  - Keine Zyklus-Abhängigkeiten zwischen `ssi.rs` und `tx_buffer.rs` (`tx_buffer` nutzt nur `ssi::ReadSet`, `ssi` kennt `tx_buffer` nicht).
  - `seq_log.rs` und `snapshot.rs` bleiben unabhängig von `tx_buffer.rs` und `ssi.rs`.
  - Kein Import von `tokio`, `contextra-store`, `contextra-engine` oder `unsafe` (`#![forbid(unsafe_code)]`).

## 3. Daten-Ownership & Zustandsmaschinen
- **`SequenceLog` (`seq_log.rs`):**
  - Hält `entries: BTreeMap<DocId, Vec<SeqLogEntry>>` (monoton nach `insert_seq`) und `pins: BTreeMap<u64, (usize, u64)>` (`seq_no -> (refcount, created_at_nanos)`).
  - **Zustand eines Dokuments:** `insert_seq <= as_of` und (`delete_seq.is_none()` oder `delete_seq > as_of`) ⇒ sichtbar.
  - **Compaction:** `compact(min_active_seqno)` entfernt Einträge mit `delete_seq <= min_active_seqno` sowie überschriebene Vorversionen unterhalb `min_active_seqno`.
- **`SnapshotRegistry` & `SnapshotGuard` (`snapshot.rs`):**
  - `active: Mutex<BTreeMap<u64, Vec<SnapshotMeta>>>` ordnet jeder `seq_no` aktive `SnapshotMeta`-Einträge (`id: RegistrationId`, `kind: RegistrationKind`, `tenant: Option<TenantId>`, `registered_at_nanos: u64`, `revoked: Arc<AtomicBool>`) zu.
  - **Lebenszyklus `SnapshotGuard`:** `register*`/`try_register*` → Eintrag in `active` + Update `min_active_seqno` (`Release`) → `Drop` ruft `release_by_id(seq_no, id)` auf → entfernt Eintrag, aktualisiert `min_active_seqno` auf ersten Schlüssel in `active` oder `u64::MAX`.
  - **Revocation/Reap:** `revoke_covering_report` / `reap_expired` setzt `revoked.store(true, Ordering::Release)` und entfernt den Eintrag aus `active`; späteres `SnapshotGuard::drop` bleibt idempotent.
- **`TxBuffer<T>` (`tx_buffer.rs`):**
  - `shards: Vec<RwLock<TxShard<T>>>` (`tx_id -> (Vec<IndexOp<T>>, start_nanos)`, `read_sets`, `staged_bytes`), indiziert via `ahash` über `TxId`.
  - `key_shards: Vec<RwLock<KeyShard>>` (`Bytes` -> `AHashMap<TxId, bool>`) für `T: StagedKey`. `stage_kv`: erst `stage` (Budget), dann Eintrag, danach Nachprüfung `has_tx`. `reap_orphans_kv*` ist zweiphasig: Shard-Locks freigeben, dann `key_shards`. Der `ahash`-Shard-Index ist rein prozessintern. Rest-Risiko: wird dieselbe `TxId` nach einem Reap sofort neu bestückt, während der Reaper noch aufräumt, kann deren Key-Eintrag mit entfernt werden.
  - `global_staged_bytes: AtomicUsize` hält die globale Byte-Summe; Fehler bei `stage*` oder `discard`/`drain` dekrementieren exakt um den zuvor addierten Betrag (kein Drift).
- **`SequenceLogSsiValidator` (`ssi.rs`):**
  - `CommittedWrites { keys: AHashMap<Vec<u8>, u64>, seq_index: BTreeMap<u64, SeqBucket> }` + `pruned_through: AtomicU64`.
  - **Zustandsübergang bei `validate_and_record`:** Unter **einem** Write-Lock auf `committed_writes`: (1) Prüfe `read_set.min_snapshot_seq() >= pruned_through`, (2) Prüfe exakte Keys & `SeqBucket::Exact`/`Coarsened` ab `snapshot_seq + 1`, (3) Registriere `write_keys` bei `commit_seq`, (4) Falls `tracked_count() > max_tracked_keys`, vergröbere älteste `Exact`-Buckets (`coarsen_keys_to_prefixes`).

- **Vergröberte Buckets (`WP-03` A):** `Coarsened` führt `seq_lo..=seq_hi`. `forget_from(first)` entfernt ihn nur bei `seq_lo >= first`, sonst bleibt er konservativ. Ein Insert in einen vergröberten Bucket geht vollständig in dessen Präfixe ein. `keys` hält je Schlüssel die größte registrierte Sequenz.
- **Prune-Grenze (M-1):** Aufrufer übergeben `min(tx_buffer.min_read_snapshot(), snapshot_registry.min_for_compaction(visible_seq))`, nie `min_active_seqno()` (Sentinel `u64::MAX` wird abgewiesen).

## 4. Concurrency-, Lock- & Durability-Modell
- **Totale Lock-Hierarchie (`INV-LOCK-ORDER-1`, `src/lib.rs`):**
  1. Externe Dokument-/Key-Locks (außerhalb `contextra-mvcc`)
  2. `TxBuffer::shards[0..N-1]` — **maximal ein** `TxShard`-Lock gleichzeitig; Multi-Shard-Scans (`reap_orphans*`, `min_read_snapshot`, `len`) iterieren strikt aufsteigend `0..N-1` und geben jeden Guard vor dem nächsten frei.
  3. `TxBuffer::key_shards[0..N-1]` — unabhängig von `shards` (niemals `shards` und `key_shards` gleichzeitig halten!).
  4. `SnapshotRegistry::active` (`Mutex`) — O(1)/O(log K) kritischer Abschnitt, kein Callback nach außen.
  5. `SequenceLogSsiValidator::committed_writes` (`RwLock`) → optional `sequence_log` (`RwLock`) / `snapshot_registry` (nur in `diagnose_pruning_blocker*`, dort `committed_writes.read()` zuerst, danach `snapshot_registry`).
- **Memory Ordering:** `SnapshotRegistry::min_active_seqno` nutzt `Release` nach jeder Mutation unter `active`-Mutex und `Acquire` für lock-freie Lesezugriffe. `SnapshotGuard::revoked` nutzt `Release`/`Acquire`.
- **Durability-Bezug:** Keine eigene Persistenz; `SnapshotRegistry` garantiert der WAL-/Compaction-Schicht (`contextra-store`), dass Tombstones/SSTables `>= min_active_seqno()` nicht physisch entfernt werden.

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Interne Signatur / Struktur | Invariante | Aufrufer im Crate |
|---|---|---|---|---|
| `Inner` | `src/snapshot.rs` | `pub(crate) fn release_by_id(&self, seq_no: u64, id: RegistrationId)` | Idempotent bei bereits reaped/revoked Guard; aktualisiert `min_active_seqno` unter `active`-Mutex | `SnapshotGuard::drop` |
| `Inner` | `src/snapshot.rs` | `fn update_min(&self, active: &BTreeMap<u64, Vec<SnapshotMeta>>)` | `min_active_seqno == erster Schlüssel oder u64::MAX` | alle Mutationen der Registry |
| `TxBuffer` | `src/tx_buffer.rs` | `fn shard_idx(&self, tx: TxId) -> usize`, `fn key_shard_idx(&self, key: &[u8]) -> usize` | Deterministischer Index `< shards.len()` | Alle `TxBuffer`-Methoden |
| `TxBuffer` | `src/tx_buffer.rs` | `fn track_key_stage`, `fn untrack_key_ops_kv` | Bereinigt leere Key-Einträge aus `KeyShard::staged` | `stage_kv`, `drain_kv`, `discard_kv` |
| `CommittedWrites` | `src/ssi.rs` | `fn coarsen_keys_to_prefixes(keys: &[Vec<u8>], max_prefixes: usize) -> Vec<Vec<u8>>` | `INV-MVCC-SSI-1`: Jeder Original-Key startet mit mindestens einem Ergebnis-Präfix | `CommittedWrites::maybe_coarsen` |
| `SequenceLogSsiValidator` | `src/ssi.rs` | `fn validate_locked(&self, writes: &CommittedWrites, tx_id: TxId, read_set: &ReadSet) -> Result<()>` | Gemeinsame Prüf-Logik für `validate` (Read-Lock) und `validate_and_record` (Write-Lock) | `SsiValidator::validate`, `validate_and_record` |
