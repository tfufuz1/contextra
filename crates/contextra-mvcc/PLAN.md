# PLAN.md — `contextra-mvcc`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `b792f7f32` · **Ring / Klasse / Reife:** Ring 0 / Klasse B / `stable` (`capabilities.toml`)
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §4 `R-1`/`R-3`/`R-5`/`R-6`/`R-9`, §6.3 `S-04`, §6.4 `S-05`, §7.2, §8.1, §9 `F0.5`/`F1.0`/`F3.2`/`F3.1/F3.3`/`F4.1`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6: `D-02`, `D-35`, `D-36`), `capabilities.toml`.
> **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`D-02`, `D-05`, `G-04`, `G-06`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`B-05`, `D-02`, `G-04`, `WP-2B`), `docs/implement/contextra-mvcc-implementierungsspezifikation.md` (Befunde `M-1`–`M-13`, `B-1`–`B-5`, verifiziert gegen `HEAD 7c4f50b80`).
> **Pfad-Konvention:** Pfade relativ zu `crates/contextra-mvcc/`, sofern nicht mit `crates/` beginnend. Status & Locks: [`STATUS.md`](STATUS.md).

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-mvcc` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-04` · `SPEC` §4 `R-1`/`R-9` | `autotests = false` (`Cargo.toml:8`, 2 `[[test]]`-Binaries inkl. `integration.rs` ab `faa991a9d` umgesetzt); `lib.rs:70` Doctest-`.unwrap()` auf `?` bereinigen (`0` reale Prod-Panics) | `WP-01` | `F0.5` |
| Fehlerinventar `D-02`, `G-06` · Audit `B-05`, `WP-2B` · `SPEC` §6.3 `S-04`, §8.1 | `TxBuffer<(Bytes, Bytes)>`, `SequenceLogSsiValidator::forget_range`, RAII-`Registration`, `CommittedWrites` v2 (`INV-MVCC-SSI-1`), `contextra-sync`-Migration & Loom/TSan-Deep-Checks | `WP-02`, `WP-03` | `F1.0`, `F4.1` |
| Fehlerinventar `D-05` · `SPEC` §6.4 `S-05` | `ReadSet::record_prefix` für `scan_prefix_tracked` + 100k-Oracle-Proptest + 6 stationäre Benches | `WP-04` | `F3.2` |
| `SPEC` §7.2 | `try_register*`-Audit & gekoppelter `PinGuard`-Vertrag (`pin_checkpoint(seq)`) für `contextra-engine` | `WP-05` | `F3.1/F3.3` |

---

## 1. Baseline & Evidenz (`HEAD b792f7f32`, Basis-Analyse `7c4f50b80`)

*(Fortschritt: Die Binary-Konsolidierung kam mit `faa991a9d` (`autotests = false`, `[[test]] = 2`); Doctest-`?` und Doku-Korrekturen am 2026-12-03 auf Basis `abd2b820e`. `WP-01` ist abgeschlossen, `WP-02`–`WP-05` sind offen. Die Baseline unten beschreibt den älteren Stand `7c4f50b80`.)*

Quelle: `evidence/bench-20261201T030735Z-868a64362/` (`summary.md`, `results.csv`, `logs/{002,012,037,038,045}*`) und Quelltextprüfung am `HEAD 7c4f50b80`:

- **Stresstest (`summary.md:174`, `results.csv:47`, `045_stress__mvcc.log`):** **`stress__mvcc` = `PASS`** (**129 Tests × 7 Läufe**, `0` rot, `0` flaky, `0` Hang/Timeout/Crash, Laufzeit `203,5 s`).
- **Build / Deep Checks (`summary.md`, `results.csv:14`):** `build__mvcc__mvcc_bench` = `PASS` (`56,3 s`); `bench__mvcc__mvcc_bench`, `loom__mvcc`, `san__tsan__mvcc` = `ABGEBROCHEN` (Benutzer-Strg-C / Swap-Gate `939 MiB`).
- **Zielumfang & LOC:**
  - `002_workspace_metadata.log:10`: **`20 Ziele`** (`lib` + **17** Dateien in `tests/` + `benches/mvcc_bench.rs` + `examples/mvcc_basic.rs`); `Cargo.toml` hat kein `autotests = false` (nur 7 explizite `[[test]]`-Blöcke + 10 auto-discovered).
  - `src/`: `5.325 LOC` (`lib.rs:97`, `seq_log.rs:836`, `ssi.rs:1.224`, `tx_buffer.rs:1.435`, `snapshot.rs:1.733`).
- **Unsafe & Panic-Fläche (`037_unsafe_inventar.log:11`, `038_panic_flaeche.log:65-71`):**
  - `unsafe = 0` (`#![forbid(unsafe_code)]` in `src/lib.rs:77`).
  - `panic_flaeche.log` (`G-04`) meldet `"mvcc": { "unwrap": 1, "expect": 0, "panic": 0, "unreachable": 0, "todo": 0 }`: Verifizierter einziger Treffer ist das Doctest-Beispiel `src/lib.rs:70` (`//! buffer.stage(...).unwrap();`); realer Produktionscode hat **0** Panics (`panic_surface()`-Scanner-Fix folgt in `F1.0` gemäß `docs/SPEC.md` §10.2; Doctest wird in `WP-01` ebenfalls auf `?` bereinigt).
- **Verifizierte offene Befunde am `HEAD 7c4f50b80`:**
  - **SSI-Register & Store-Kopplung (`M-1`–`M-12`, alle am `HEAD` offen):**
    - `M-1` (Hoch): `snapshot.rs:404-417` (`min_active_seqno()` liefert `u64::MAX`), `ssi.rs:671-682` (`prune_through` weist `u64::MAX` ab), `crates/contextra-store/src/lsm/ops/compaction.rs:266-273` nutzt noch nicht `snapshot.rs:421` (`min_for_compaction`).
    - `M-2` (Hoch — Soundness `INV-MVCC-SSI-1`): `ssi.rs:358-455` (`merge_adjacent_buckets` fasst `(s1, s2)` unter Key `s2` ohne `seq_lo..=seq_hi` zusammen; `remove_from_seq(first_seq)` löscht bei `s1 < first_seq <= s2` die Konfliktinfo von `s1`).
    - `M-3` (Mittel): `ssi.rs:306-327, 442-484` (Insert in `Coarsened` schreibt nach `self.keys`; `prune_through`/`remove_from_seq` räumen `self.keys` für `Coarsened` nicht auf).
    - `M-4` (Mittel): `ssi.rs:424-439` (`remove_from_seq` scannt rückwärts `O(K × B × Bucketgröße)`).
    - `M-5` (Hoch): `ssi.rs:918-935` (`validate_point_reads` scannt alle `seq_index`-Buckets), `ssi.rs:988-1022` (`validate_range_reads` scannt alle `committed_writes.keys` und alle `seq_index`).
    - `M-6` (Mittel): `ssi.rs:292-304, 1038` (`tracked_count()` iteriert `seq_index` in `O(B)`).
    - `M-7` (Hoch): `ssi.rs:1038-1045, 1074-1090` (fail-closed `Conflict` für alle nicht-leeren `ReadSet`s bei `len() >= max_tracked_keys`; `validate_and_record` ruft `check_and_coarsen_if_needed` nicht auf).
    - `M-8` (Mittel): `ssi.rs:329-356` (`coarsen_oldest_buckets` vergröbert alle `Exact`-Buckets auf einmal mit `max_prefixes = 2`).
    - `M-9` (Mittel): `ssi.rs:1074`, `crates/contextra-store/src/lsm/ops/write.rs:781-785` (getrenntes `validate` + `record_commit_keys_with_seq` + `forget_from` statt atomarem `validate_and_register` + RAII-`Registration`).
    - `M-10` (Mittel): `ssi.rs:943-967`, `seq_log.rs:463` (`validate_sequence_log_for_key` ruft `changes_since` je Key auf; aktuell inaktiv da Store `new_with_bounds` ohne `SequenceLog` nutzt).
    - `M-11` (Mittel): `ssi.rs:1102-1111` (`derive_doc_id_for_key` nutzt `ahash::AHasher::default()`).
    - `M-12` (Niedrig): manuelle `& !TOMBSTONE_BIT`-Maskierungen an > 10 Stellen (`ssi.rs`, `seq_log.rs`, `snapshot.rs`).
  - **`TxBuffer` & `contextra-sync`:**
    - `tx_buffer.rs:131-170`: kein `StagedOpSize` für `bytes::Bytes` / `(Bytes, Bytes)` (`docs/SPEC.md` §6.3 `S-04`).
    - `tx_buffer.rs:778-805`: `stage_kv` ruft `track_key_stage` *vor* `self.stage` (Sichtbarkeitsfenster vor Budget-Rollback); `reap_orphans[_bounded][_at]` (`:667-724`) bereinigen `key_shards` nicht (`reap_orphans_kv` fehlt).
    - `tx_buffer.rs:42-45` & `ssi.rs:36-40`: nutzen `parking_lot::RwLock` und `std::sync::{Arc, atomic}` direkt statt `contextra_sync::{Arc, RwLock, atomic::*}`; `tests/loom_snapshot_registry.rs` prüft nur `register_at` + `min_active_seqno`.
  - **`SnapshotRegistry` & `PinGuard`:**
    - `snapshot.rs:376-400` (`register*`) & `:547-581` (`pin*`) sind unbegrenzt im Gegensatz zu `try_register*` (`:266-366`); `crates/contextra-checkpoint/src/hardlink_cloner.rs:51-53` ruft noch `self.register(seq_no)` auf; `PinGuard`-Vertrag (`pin_checkpoint(seq)` / `unpin_checkpoint(seq)` in `store/src/lsm/ops/maintenance.rs:20-28` ↔ `engine/src/collection/search/checkpoint.rs:22-106`) ist für `§7.2` abzusichern.
  - **Benchmarks (`benches/mvcc_bench.rs`, `B-1`–`B-5`):** `bench_ssi_commit_throughput` (`:117`) nutzt leeres `ReadSet` und wächst unbegrenzt ohne `prune_through`; `validate_disjoint` (`:81`) prüft nur 1 Bucket; Range-SSI, `forget_range`, Coarsening unter Druck und Contention fehlen.

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle (Beleg) | Maßnahme & Trade-off | Prio | Norm-Ref | WP |
|---|---|---|---|---|---|---|
| **V-01** | Test-Targets (`Cargo.toml`, `lib.rs:70`) | `20 Ziele` (17 Testdateien ohne `autotests = false`); `lib.rs:70` Doctest-`.unwrap()` erzeugt 1 Treffer in `G-04` | `autotests = false`, Konsolidierung auf ≤ 6 Test-Binaries; `lib.rs:70` auf `?` umstellen | **P1** | `R-9`, `F0.5`, `G-04` | `WP-01` |
| **V-02** | `TxBuffer` (`tx_buffer.rs:131-170, 667-822`) | Kein `StagedOpSize` für `Bytes`/`(Bytes, Bytes)`; `stage_kv` schreibt `key_shards` vor Budget-Check; `reap_orphans` lässt `key_shards` lecken | `StagedOpSize for (Bytes, Bytes)` + KV-Bytes-Pfad; `stage` vor `track_key_stage`; `reap_orphans_kv[_at]` | **P0** | §6.3 `S-04`, `F1.0` | `WP-02` |
| **V-03** | `contextra-sync` & Loom (`tx_buffer.rs:42-45`, `ssi.rs:36-40`, `tests/loom_*`) | `tx_buffer.rs` & `ssi.rs` umgehen `contextra-sync`; Loom prüft weder `TxBuffer` noch `try_register`/`revoke_covering_report`/`ssi`-Races | Migration auf `contextra_sync::{Arc, RwLock, atomic::*}`; Loom-Modelle für `TxBuffer`, `SnapshotRegistry` & `Registration`/Prune | **P1** | `D-02`, §8.1, `F1.0` | `WP-02`, `WP-03` |
| **V-04** | `CommittedWrites` Soundness (`M-1`–`M-3`, `ssi.rs:306-484, 671`) | `merge_adjacent_buckets` + `remove_from_seq` verletzt `INV-MVCC-SSI-1` (False Negative); `u64::MAX`-Sentinel verhindert Pruning; `Coarsened` leckt `keys` | Charakterisierungstests (`WP-M0`), `seq_lo..=seq_hi` + konservative Löschung, `keys`-Cleanup; Store nutzt `min_for_compaction(visible_seq)` | **P0** | `F1.0`, `INV-MVCC-SSI-1` | `WP-03` |
| **V-05** | `forget_range`, `Registration` & `CommittedWrites` v2 (`M-4`–`M-12`, `R-6`) | `O(K)`/`O(B)`-Validierung unter `commit_mutex`; Fail-Closed-Totalausfall (`M-7`); kein `forget_range`/`Registration`; `AHasher::default()`; `String` in `ContextraError` | `forget_range` + RAII-`Registration` (`validate_and_register`), indiziertes `CommittedWrites` v2 (`exact`/`by_seq`/`coarse`, O(1)-Zähler, 80 %→60 % Coarsening), `CommitSeq`, stabiler Key-Hash, `Box<str>`-Sync | **P0** | `R-3`, `R-6`, `F1.3`, `F1.0` | `WP-03` |
| **V-06** | Prefix-SSI & Benchmarks (`S-05`, `B-1`–`B-5`) | `scan_prefix_tracked` soll `ReadSet::record_prefix` aktivieren; `mvcc_bench.rs` misst leeres `ReadSet` mit unbegrenztem Wachstum | `by_seq.range(snapshot+1..)` + `coarse`-Prüfung; 100k-Oracle-Proptest (`record_read` + `record_prefix` + `forget_range`); 6 stationäre Benches | **P1** | §6.4 `S-05`, `F3.2` | `WP-04` |
| **V-07** | `SnapshotRegistry::try_register` & `PinGuard` (`snapshot.rs`, `§7.2`) | Unbegrenztes `register`/`pin` vs `try_register` (`hardlink_cloner.rs:53`, `maintenance.rs:20-28`); `PinGuard`-Vertrag für `contextra-engine` | Caller-Audit (`register` → `try_register`), gekoppelter `PinGuard`/Capacity-Vertrag (`pin_checkpoint(seq)`) für `engine` (`§7.2`) | **P1** | §7.2, `F3.1/F3.3` | `WP-05` |

---

## 3. Kapselung & Invarianten

1. **Verbindliche Invarianten:**
   - **`#![forbid(unsafe_code)]` & `tokio`-Freiheit (`R-2`, §3.1):** Ring 0/B synchron, kein `unsafe`, kein Async-I/O.
   - **`INV-LOCK-ORDER-1` (`src/lib.rs:33-50`, `SPEC.md` §4):**
     1. Externe Dokument-/Intent-Locks (`contextra-store`)
     2. `TxBuffer::shards[0..N-1]` — maximal **ein** Shard-Lock gleichzeitig; Multi-Shard-Durchläufe strikt `0..N-1`
     3. `TxBuffer::key_shards[0..N-1]` — strikt getrennt von `shards` (niemals `shards` und `key_shards` geschachtelt halten!)
     4. `SnapshotRegistry::active` (`contextra_sync::Mutex`) — kein Callback nach außen
     5. `SequenceLogSsiValidator::committed_writes` (`contextra_sync::RwLock`) → optional `sequence_log` / `snapshot_registry` (nie umgekehrt).
   - **`INV-MVCC-SSI-1` (Soundness & Begrenztheit, `INV-M1`..`INV-M7`):**
     - **0 % False Negatives** unabhängig von Coarsening, Merge, Prune und `forget_range`.
     - **Kapazitätsbegrenzung:** `tracked_count() <= max_tracked_keys` via inkrementeller Zähler (`exact_count + coarse_count`) und Coarsening (80 % → 60 %, älteste Seqs zuerst, `CoarsenPolicy`), ohne alle Transaktionen bei Erreichen von `max_tracked_keys` abzulehnen.
     - **Prune-Sicherheit:** `pruned_through` steigt nie über `min(tx_buffer.min_read_snapshot(), snapshot_registry.min_for_compaction(visible_seq))`; Snapshots `< pruned_through` scheitern fail-closed.
   - **Determinismus (`R-3`):** Zeit nur über `Clock`, deterministische Sortierung, kein `ahash::AHasher::default()` im Entscheidungs-/DocId-Pfad (`derive_doc_id_for_key`).
2. **Modulstruktur (`src/`):**
   ```text
   src/
   ├── lib.rs       (Re-Exports, #![forbid(unsafe_code)], Lock-Ordnung)
   ├── seq_log.rs   (SequenceLog, SeqLogEntry, SeqLogChange, Commit-Seq-Index für changes_since)
   ├── snapshot.rs  (SnapshotRegistry, SnapshotGuard, try_register*, min_for_compaction, pin/unpin, reap/revoke)
   ├── ssi.rs       (ReadSet, SsiValidator, SequenceLogSsiValidator, Registration, CommitSeq, CommittedWrites v2)
   └── tx_buffer.rs (TxBuffer<T>, IndexOp<T>, StagedOpSize inkl. Bytes/(Bytes,Bytes), atomic stage_kv, reap_orphans_kv)
   ```

---

## 4. Abhängigkeitsgraph (DAG) & Cross-Crate-Schnittstellen

### 4.1 Interner WP-DAG
```text
WP-01 (F0.5: autotests = false ≤ 6 Binaries, Doctest-Fix)
  │
  ├──► WP-02 (F1.0: TxBuffer Bytes/(Bytes,Bytes), stage_kv-Atomizität, reap_orphans_kv, contextra-sync + Loom)
  │      │
  │      ├──► WP-03 (F1.0/F1.3: SSI Soundness M-1..M-3 → forget_range/Registration → CommittedWrites v2 + ContextraError-Sync)
  │      │      │
  │      │      └──► WP-04 (F3.2: ReadSet::record_prefix S-05 + 100k-Oracle-Proptest + 6 stationäre Benches)
  │      │
  │      └──► WP-05 (F3.1/F3.3: SnapshotRegistry::try_register Audit + PinGuard-Vertrag für engine §7.2)
  │
  └──► (F4.1: Validierte Deep-Checks: loom__mvcc, san__tsan__mvcc, mvcc_bench bei Swap = 0)
```
*Disjunkte Datei-Ownership:* `tx_buffer.rs` gehört `WP-02`; `ssi.rs` + `seq_log.rs` gehören `WP-03` (danach `WP-04` für `record_prefix`-Feinschliff & Benches); `snapshot.rs` gehört `WP-05` (Loom-Test-Erweiterung koordiniert zwischen `WP-02` und `WP-05`).

### 4.2 Cross-Crate-Schnittstellen (`HEAD 7c4f50b80` verifiziert)
| Partner-Crate | Datei:Zeile | Schnittstelle / Vertrag | WP / Master-Phase |
|---|---|---|---|
| `contextra-types` | `src/error.rs:133,188,239,302` | `ContextraError::{Conflict, InvalidInput, MemoryLimitExceeded, LimitExceeded}` (`Box<str>`/`Box<Detail>` ≤ 24 B) | `WP-03` (`F1.3`-Sync) |
| `contextra-sync` | `src/lib.rs:16-82` | `Arc`, `Mutex`, `RwLock`, `atomic::*` (`parking_lot` / `cfg(loom)`) | `WP-02`, `WP-03` (`F1.0`) |
| `contextra-store` | `src/lsm/ops/compaction.rs:266-273` | `prune_bound` mit `min_for_compaction(visible_seq)` statt `u64::MAX` (`M-1`) | `WP-03` (`F1.0`) |
| `contextra-store` | `src/lsm/ops/write.rs:35,112,142,783` | `TxBuffer<(Bytes, Bytes)>` (`stage_kv`, `reap_orphans_kv`), `validate_and_register` + RAII-`Registration` statt `forget_from` (`M-9`) | `WP-02`, `WP-03` (`F1.0`) |
| `contextra-store` | `src/lsm/ops/read.rs` / `scan.rs` | `scan_prefix_tracked` ruft `ReadSet::record_prefix` (`S-05`) | `WP-04` (`F3.2`) |
| `contextra-store` | `src/lsm/ops/maintenance.rs:20-28` | `pin_checkpoint` / `unpin_checkpoint` → `SnapshotRegistry::{pin, unpin}` (Capacity-/Orphan-Vertrag für `PinGuard`) | `WP-05` (`F3.1/F3.3`) |
| `contextra-engine` | `src/collection/search/checkpoint.rs:22-106`, `src/background_workers/orphan_workers.rs:24-63` | `CheckpointPinGuard` (`§7.2`), `reap_orphans_bounded` | `WP-02`, `WP-05` (`F3.1/F3.3`) |
| `contextra-checkpoint` | `src/hardlink_cloner.rs:51-53` | `SnapshotPinner::pin_snapshot` nutzt aktuell `self.register(seq_no)` → auf `try_register` prüfen | `WP-05` (`F3.1/F3.3`) |
| `contextra-vector` | `src/hnsw/staging.rs` | `TxBuffer<IndexOp<...>>` | stabil |

---

## 5. Detail-Arbeitspakete (`WP-xx`)

### `WP-01` — Test-Binary-Konsolidierung (`F0.5`, `R-9`, `G-04`) — **ERLEDIGT 2026-12-03** (2 statt ≤ 6 Binaries; Dateiliste unten ist historisch)
- **Ziel:** Reduktion der Integrations-Test-Binaries von 17 auf **≤ 6** Binaries (`002_workspace_metadata.log`: `20` → `≤ 9` Ziele) und Beseitigung des Doctest-`.unwrap()` (`src/lib.rs:70`).
- **Datei-Scope:**
  - **Modify:** `Cargo.toml` (`autotests = false`, `[[test]]`-Deklarationen), `src/lib.rs:70` (`buffer.stage(...)?.` in `no_run`-/`Result`-Doctest), `tests/` (Konsolidierung in `tests/ssi_suite.rs`, `tests/tx_buffer_suite.rs`, `tests/snapshot_suite.rs`, `tests/isolation_and_anomaly_suite.rs`, `tests/proptests_suite.rs`, `tests/loom_suite.rs` — Beibehaltung von `history_anomaly_checker`, `ssi_write_skew`, `isolation_tests`, `loom_snapshot_registry` als Module/Entrypoints).
- **Tests & Gates:** `./scripts/verify.sh -p contextra-mvcc --nextest`, `cargo test --doc -p contextra-mvcc --locked`.

### `WP-02` — `TxBuffer` `Bytes`/`(Bytes, Bytes)`, atomares `stage_kv`, `reap_orphans_kv` & `contextra-sync` + Loom (`F1.0`, `§6.3`, `§8.1`)
- **Ziel:** Zero-Copy-`Bytes`-Staging für `contextra-store` (`§6.3`), Schließen des Sichtbarkeitsfensters in `stage_kv`, Bereinigung von `key_shards` beim Orphan-Reap, und einheitliche Sync-Fassade (`contextra-sync`).
- **Datei-Scope:**
  - **Modify:** `src/tx_buffer.rs` (`:42-45, 131-170, 201-212, 666-865`), `src/ssi.rs` (`:36-40`), Tests in `tx_buffer_suite` / `loom_suite`.
- **Konkrete Schritte:**
  1. **`StagedOpSize` (`tx_buffer.rs:131-170`):** `impl StagedOpSize for bytes::Bytes` und `impl StagedOpSize for (bytes::Bytes, bytes::Bytes)` (`self.0.len() + self.1.len()`).
  2. **KV-Staging-Pfade (`tx_buffer.rs:201-212, 740-865`):** `KeyShard` auf `Bytes` (oder generischen KV-Helper über `(Bytes, Bytes)` + `(Vec<u8>, Vec<u8>)` während Übergang zu `contextra-store`); `stage_kv` führt **zuerst** `self.stage(tx, op)?` (Budget-/Op-Limit-Prüfung) aus und ruft erst bei `Ok(())` `track_key_stage` auf (eliminiert transientes Sichtbarkeitsfenster und Rollback-Pfad in `:787-804`).
  3. **`reap_orphans_kv` / `reap_orphans_kv_at` / `reap_orphans_kv_bounded_at`:** Vor dem Entfernen abgelaufener Ops `untrack_key_ops_kv` auf `key_shards` ausführen, ohne `shards`-Lock und `key_shards`-Lock gleichzeitig zu halten (strikt zweiphasig gemäß `INV-LOCK-ORDER-1`).
  4. **`contextra-sync`-Ausrichtung (`tx_buffer.rs:42-45`, `ssi.rs:36-40`):** Direkte `parking_lot::RwLock` und `std::sync::{Arc, atomic::*}` durch `contextra_sync::{Arc, RwLock, atomic::*}` ersetzen (`D-02`).
  5. **Loom-Erweiterung (`tests/loom_snapshot_registry.rs` / `loom_suite`):** Nebenläufige Modelle für `TxBuffer` (`begin` + `stage` + `reap_orphans` + `drain`) und `SnapshotRegistry` (`try_register` + `revoke_covering_report` + `min_active_seqno`).
- **Tests & Gates:**
  - Regressionstests: Budget-Überschreitung in `stage_kv` hinterlässt `staged_status(key) == None`; `reap_orphans_kv` entfernt `key_shards`-Einträge vollständig.
  - `./scripts/verify.sh -p contextra-mvcc --nextest` und `RUSTFLAGS="--cfg loom" cargo test -p contextra-mvcc --test loom_snapshot_registry --locked`.

### `WP-03` — SSI Soundness, `forget_range`/`Registration`, `CommittedWrites` v2 & `SequenceLog`-Determinismus (`F1.0`, `F1.3`, `M-1`–`M-12`)
- **Ziel:** Behebung aller verifizierten SSI-Defekte `M-1`–`M-12` bei voller Abwärtskompatibilität (`forget_from` bleibt für Recovery, `validate_and_record` `#[deprecated]` auf `validate_and_register`) und `F1.3`-`ContextraError`-Sync.
- **Datei-Scope:**
  - **Modify:** `src/ssi.rs` (`:285-505, 671-1111`), `src/seq_log.rs` (`:463`), `src/snapshot.rs` (`try_register` + `min_active_seqno` Loom-Abdeckung), `tests/` (Charakterisierungstests `WP-M0`, Oracle-Proptest, Loom).
  - **Koordiniert mit `contextra-store` (`F1.0`):** `crates/contextra-store/src/lsm/ops/compaction.rs:266-273` (`min_for_compaction`), `crates/contextra-store/src/lsm/ops/write.rs:783` (`Registration` statt `forget_from`).
- **Konkrete Schritte (in 3 geordneten Teilphasen):**
  1. **Phase A — Charakterisierungstests & Sofort-Soundness (`M-1`, `M-2`, `M-3`):**
     - Deterministische Operationszähler-Tests (`WP-M0`) für `M-1`, `M-2`, `M-4`, `M-5`, `M-7` (zunächst rot).
     - `SeqBucket::Coarsened` erhält `seq_lo: u64, seq_hi: u64`; `merge_adjacent_buckets` setzt `seq_lo = min`, `seq_hi = max`; `remove_from_seq(first_seq)` entfernt `Coarsened` nur bei `seq_lo >= first_seq` (bei `seq_lo < first_seq <= seq_hi` konservativ behalten) und bereinigt `self.keys` auch für `Coarsened`.
  2. **Phase B — `forget_range`, `Registration` & `validate_and_register` (`M-4`, `M-9`):**
     - `pub fn forget_range(&self, first: u64, last: u64) -> usize` (entfernt nur `[first, last]`, `INV-M5`).
     - RAII-Guard `pub struct Registration` (`confirm(self)` deaktiviert Rollback; `Drop` ruft `forget_range(first, last)` auf) + `pub fn validate_and_register(...) -> Result<Registration>` unter einem Write-Lock.
  3. **Phase C — `CommittedWrites` v2, Auto-Prune, Determinismus & `F1.3`-Error-Sync (`M-5`–`M-8`, `M-10`–`M-12`, `R-6`):**
     - `CommittedWrites` v2 mit `exact: BTreeMap<Box<[u8]>, KeyHistory>`, `by_seq: BTreeMap<CommitSeq, Vec<Box<[u8]>>>`, `coarse: BTreeMap<Box<[u8]>, CoarseEntry>`, inkrementellen Zählern `exact_count`/`coarse_count` (`O(1)` `tracked_count()`, löst `M-6`), ohne Totalabbruch bei `max_tracked_keys` (`M-7`).
     - Coarsening-Wasserstände **80 % → 60 %**, älteste Seqs zuerst, Hot-Fenster (5 %), pluggable `CoarsenPolicy` + globales Fallback-Limit (`4_096`, `M-8`).
     - Auto-Prune über `SnapshotRegistry::min_for_compaction` bei > 50 % Auslastung (`M-1`); Loom-Tests für (a) Prune vs. `try_register`, (b) `Registration::drop` vs. `validate`, (c) `validate_and_register` vs. `prune_through`.
     - `CommitSeq(u64)`-Newtype statt verstreuter `& !TOMBSTONE_BIT` (`M-12`); `derive_doc_id_for_key` mit deterministischem festem Hasher statt `AHasher::default()` (`M-11`); `SequenceLog::changes_since`-Index (`BTreeMap`/sortiertes `partition_point`, `O(log N + Treffer)`, `M-10`).
     - `F1.3` (`R-6`): `ContextraError::Conflict`/`InvalidInput`/`MemoryLimitExceeded`/`limit_exceeded` mit `Box<str>`-Änderung in `contextra-types` synchronisieren.
- **Tests & Gates:**
  - `WP-M0` Charakterisierungstests alle grün; Operationszähler belegen `O(Reads × (log K + len))` statt `O(K)`/`O(B)` (`INV-M7`).
  - `catch_unwind`-Paniktest auf `Registration` ohne `confirm()`; Subprozess-Determinismustest mit Nicht-UTF-8-Keys (`M-11`).
  - `./scripts/verify.sh -p contextra-mvcc -p contextra-store --nextest`.

### `WP-04` — `ReadSet::record_prefix` (`S-05`), Oracle-Proptest & Bench-Suite (`F3.2`, `B-1`–`B-5`)
- **Ziel:** Härtung der Prefix-SSI-Validierung für `LsmStorage::scan_prefix_tracked` (`docs/SPEC.md` §6.5 `S-05`), 100.000-Fälle-Oracle-Property-Test und Ablösung der fehlerhaften Benchmarks `B-1`–`B-5`.
- **Datei-Scope:**
  - **Modify:** `src/ssi.rs` (`validate_range_reads` über `by_seq.range(snapshot+1..)` + `coarse`-Prüfung), `tests/` (`ssi_determinism_proptest` / `ssi_suite`), `benches/mvcc_bench.rs`.
- **Konkrete Schritte:**
  1. `validate_range_reads` nutzt `by_seq.range(snapshot + 1..)` + `coarse` (`O(neuere Commits + C)` unabhängig von `K`, `M-5`).
  2. Property-Test (Oracle `Vec<(key, seq, forgotten)>`, 100.000 Läufe unter kleiner Kapazität `8..64`) für gemischte `record_read` + `record_prefix` + `forget_range` + `prune_through` + Coarsening (`0` False Negatives).
  3. `benches/mvcc_bench.rs`: Alte `bench_ssi_commit_throughput` & `validate_disjoint` ersetzen durch die 6 stationären Benches aus `docs/implement/contextra-mvcc-implementierungsspezifikation.md` §5 (`ssi_validate_point`, `ssi_validate_range`, `ssi_commit_cycle` mit `tracked_count`-Assert, `ssi_record_under_pressure` p99/max, `ssi_forget_range`, `ssi_contention` 1/4/16 Threads).
- **Tests & Gates:**
  - `./scripts/verify.sh -p contextra-mvcc -p contextra-store -p contextra-ports`
  - `cargo bench -p contextra-mvcc --bench mvcc_bench --locked --no-run` (und Lauf in `F4.1` auf `Swap = 0`).

### `WP-05` — `SnapshotRegistry::try_register`-Audit & `PinGuard`-Vertrag (`F3.1/F3.3`, `§7.2`)
- **Ziel:** Schutz vor unbegrenzter Snapshot-Registrierung (`max_active_snapshots`) und Absicherung des `PinGuard`-Vertrags (`pin_checkpoint(seq)`) für die parallele Hybrid-Search-Pipeline in `contextra-engine` (`docs/SPEC.md` §8.2).
- **Datei-Scope:**
  - **Modify:** `src/snapshot.rs` (`register*` klar als Test-/Infallible-Pfad abgrenzen bzw. `try_pin`/`pin` Kapazitätsvertrag dokumentieren/absichern), `tests/snapshot_suite.rs`, `tests/loom_snapshot_registry.rs`.
  - **Koordinierte Aufrufer-Prüfung (Cross-Crate in `F3.1/F3.3`):** `crates/contextra-checkpoint/src/hardlink_cloner.rs:51-53` (`register` → `try_register`), `crates/contextra-store/src/lsm/ops/maintenance.rs:20-28` (`pin_checkpoint`/`unpin_checkpoint`), `crates/contextra-engine/src/collection/search/checkpoint.rs:22-106` (`CheckpointPinGuard`).
- **Konkrete Schritte:**
  1. Audit aller Workspace-Aufrufer von `SnapshotRegistry::{register*, try_register*, pin*, unpin}`: Produktivpfade (`hardlink_cloner.rs`, `engine`-Query-Pin) dürfen `max_active_snapshots` nicht unkontrolliert umgehen; `register*` mit klarem Vertrag/Deprecation-Hinweis auf `try_register*` abgrenzen, ohne `#[cfg(test)]`-Aufrufer zu brechen.
  2. `PinGuard`-Vertrag (`pin_checkpoint(seq)` / `unpin_checkpoint(seq)`) prüfen: `pin_for_tenant` / `pin` + `unpin` refcounted FIFO, `reap_expired_pins` unter `max_snapshot_age` / `max_pin_duration`, deterministische `Clock`-Alterung und fehlertoleranter Leak-Schutz bei frühem Future-Drop in `CheckpointPinGuard`.
  3. Loom-Test in `tests/loom_snapshot_registry.rs`: gleichzeitiges `try_register` + `pin`/`unpin` + `revoke_covering_report` + `SnapshotGuard::drop`.
- **Tests & Gates:**
  - `./scripts/verify.sh -p contextra-mvcc --nextest`
  - `RUSTFLAGS="--cfg loom" cargo test -p contextra-mvcc --test loom_snapshot_registry --locked`
  - `cargo test -p contextra-engine -p contextra-store -p contextra-checkpoint --locked`.

---

### `WP-06` — Historie-unabhängige SSI-Validierung: verbindliche Performance-Abnahme (`F3.2`, `D-40`, Erratum `E-43`)
- **Rolle:** Präzisiert und **schließt** `WP-03` Phase C und `WP-04` performanceseitig ab; kein paralleler Umbau, sondern verbindliche Datenstrukturen + Gates.
- **Ursachen (verifiziert, `HEAD ffd75a6b0`):**
  1. `validate_point_reads` iteriert je gelesenem Key über **alle** `seq_index`-Buckets (`src/ssi.rs:912`) — `O(R · S)`.
  2. Je Key `SequenceLog::changes_since` (`src/ssi.rs:947` → `src/seq_log.rs:463-483`): linearer Vollscan des Logs + `Vec`-Allokation — `O(R · N)`. Die Kopplung `with_sequence_log` (`ssi.rs:613`) hat **0 Produktionsaufrufer** (nur `tests/isolation_tests.rs:638`).
  3. `validate_range_reads` scannt je Präfix alle `committed_writes.keys` einer `AHashMap` (`ssi.rs:982`) — `O(P · K)`.
  4. Je Validierung `Vec`-Allokation + Sortierung der Read-Einträge (`ssi.rs:1044`), `SeqCst`-Load (`ssi.rs:1041`), `record_commit_keys_with_seq` kopiert jeden Key (`key.to_vec()`).
  - Messung (R1): `validate_disjoint` 10/100/1000 = 0,45 / 6,6 / **97 µs** (superlinear); in Produktion wächst die Commit-Latenz zusätzlich mit der Historie.
- **Verbindliche Datenstrukturen:** `CommittedWrites.exact: BTreeMap<Bytes, u64>` (Keys als `Bytes` aus dem Store-Write-Pfad, refcount statt Kopie), `coarse_by_seq: BTreeMap<u64, Vec<Bytes>>` (nur Coarsened-Buckets), Zähler `exact_count`/`coarse_count` (`O(1)` `tracked_count`); `ReadSet.keys`/`prefixes: BTreeMap<Bytes, u64>` (bereits geordnet ⇒ keine Per-Validierung-Sortierung).
- **Verbindliche Algorithmen:** Punkt-Read: `exact.get(key)` + `coarse_by_seq.range(snapshot+1..)` (nur Präfix-Treffer prüfen); Präfix-Read: `exact.range(prefix..).take_while(starts_with)` + `coarse_by_seq.range(snapshot+1..)`; `pruned_through` mit `Acquire`/`Release`; `with_sequence_log` + `sequence_log`-Feld entfernen (Test auf `record_commit_keys_with_seq` umstellen); `SequenceLog::changes_since` unabhängig davon per `partition_point` (`O(log N + Treffer)`, `M-10`).
- **Benches (ersetzen `B-1`–`B-5` gemäß `WP-04`):** zusätzlich `ssi_validation_by_history_len/{1k,100k,1m}` (16 Punkt-Reads + 2 Präfixe gegen wachsende Historie disjunkter Keys).
- **Gate (R1, CV < 15 %):** `validate_disjoint/1000` ≤ **30 µs**; `ssi_validation_by_history_len` 1M/1k ≤ **2,0×** und absolut ≤ **4 µs**; `ssi_commit_throughput` ≤ **250 ns** (keine Regression ggü. 239 ns); Operationszähler-Test (`INV-M7`) belegt `O(R · log K + Treffer)`; Oracle-Proptest 0 False Negatives; `./scripts/verify.sh -p contextra-mvcc -p contextra-store --nextest`.

## 6. Definition of Done (DoD)

1. **`./scripts/verify.sh -p contextra-mvcc --nextest`** grün; `autotests = false` mit ≤ 6 Integrations-Test-Binaries (`R-9`), **0** `unsafe` (`#![forbid(unsafe_code)]`), **0** Produktions-Panics (`G-04`).
2. **SSI-Soundness & Skalierung (`M-1`–`M-12`):** `WP-M0`-Tests, `forget_range`/`Registration`, `CommittedWrites` v2 (`tracked_count()` `O(1)`, kein `O(K)`/`O(B)` im Hot-Path), 100.000-Fälle-Oracle-Proptest ohne False Negative, kein `forget_from` mehr im Commit-Pfad von `contextra-store`, `min_for_compaction` aktiv in `compaction.rs`.
3. **`TxBuffer` & `contextra-sync`:** `StagedOpSize` für `Bytes`/`(Bytes, Bytes)`, atomares `stage_kv`, `reap_orphans_kv`, vollständige Nutzung von `contextra-sync` in `tx_buffer.rs` und `ssi.rs`.
4. **Benchmarks & Deep-Checks (`§8.1`, `F4.1`):** Alle 6 stationären Benches in `mvcc_bench.rs` mit beschränktem `tracked_count`; Loom (`SnapshotRegistry`, `TxBuffer`, `Registration`/Prune) und TSAN (`san__tsan__mvcc`) grün auf sauberem Host (`Swap = 0`).
5. **Dokumenten-Sync:** `API.md`, `SPEC.md`, `AGENTS.md`, `PLAN.md` und `STATUS.md` konsistent ohne veraltete Verweise.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- SSI-Validierung 10/100/1000 Reads: 0,445/6,6/97 µs (Gate 1000 ≤ 30 µs). `ssi_commit_throughput` nur wegen eines Ausreißerlaufs nicht belastbar.
- `loom__mvcc` damals E0432; laut `PROGRESS.log` mit `WP-02a/b` behoben.
- Umfang: ≈2 637 Zeilen; 3 Dateien > 600.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Messwerkzeuge

- Bench nach Historienlänge (1k/1M) ergänzen (`ssi_validation_by_history_len`).

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 90,2 %.
