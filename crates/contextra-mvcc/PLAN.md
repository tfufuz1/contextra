# PLAN.md — `contextra-mvcc`

> Disjunkte Implementierungs- & Optimierungsspezifikation auf Basis von `docs/SPEC.md` (MSA v3.0/v3.1).

## 1. Schwachstellen- & Optimierungsmatrix

| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Priorität |
|---|---|---|---|
| `TxBuffer` (`tx_buffer.rs`) | `stage_kv` trägt Key in `key_shards` ein *bevor* `stage()` das Byte-Budget prüft; bei Fehler entsteht ein kurzes Sichtbarkeitsfenster in `staged_status()` vor Rollback. Zudem bereinigt `reap_orphans_at` nicht `key_shards` (potenzieller Key-Leak bei verwaisten KV-Tx). | Budget-Prüfung/Staging vor `track_key_stage` bzw. atomare KV-Reap-Bereinigung. Trade-off: `TxBuffer` bleibt generisch; optionales Cleanup-Hook oder separates `reap_orphans_kv`. | `P1` |
| `TxBuffer` (`tx_buffer.rs`) | `TxBuffer<(Vec<u8>, Vec<u8>)>` allokiert `Vec<u8>`-Kopien statt `bytes::Bytes` (`docs/SPEC.md` §6.3 Zero-Copy-Write-Buffer). | Ergänzung von `StagedOpSize` für `(Bytes, Bytes)` und schrittweise Umstellung der KV-Staging-Pfade in `R1.2`/`R1.3` mit `contextra-store`. | `P2` |
| `SequenceLogSsiValidator` (`ssi.rs`) | `ReadSet` und `CommittedWrites` allokieren `Vec<u8>` pro Key (`AHashMap<Vec<u8>, u64>`); im Commit-Pfad von `validate_and_record` wird pro Key geklont. | Nutzung von `Bytes` oder Arena-Interning prüfen; erst nach Benchmark-Nachweis in `mvcc_bench` umsetzen. | `P2` |
| `SnapshotRegistry` (`snapshot.rs`) | `register()` und `try_register()` existieren parallel; unbegrenztes `register()` kann theoretisch `max_active_snapshots` umgehen. | Aufrufer in `store`/`engine` auf `try_register()` auditieren; `register()` als `#[cfg(test)]` oder dokumentierten Infallible-Wrapper klar abgrenzen. | `P1` |
| Nightly Gates (`docs/SPEC.md` §8.1) | Loom-Coverage deckt bisher nur `SnapshotRegistry` (`loom_snapshot_registry.rs`), nicht `TxBuffer`-Shard-Interleavings. | Loom-Modell für `TxBuffer` (`begin` + `stage` + `reap_orphans` + `drain`) ergänzen. | `P2` |

## 2. Disjunkte Arbeitspakete (`WP-xx`)

> Jedes WP besitzt disjunkten Datei-/Modul-Scope innerhalb `crates/contextra-mvcc/`.

### WP-01 — `TxBuffer` KV-Staging-Atomizität & `Bytes`-Support
- **Ziel & `DEC`:** Schließt das Sichtbarkeitsfenster in `stage_kv`, bereinigt `key_shards` bei Orphan-Reap und ergänzt `StagedOpSize` für `bytes::Bytes` (`docs/SPEC.md` §6.3, `DEC-01`).
- **Scope:**
  - Modify: `crates/contextra-mvcc/src/tx_buffer.rs` (`StagedOpSize for (Bytes, Bytes)`, `stage_kv` Reihenfolge, `reap_orphans_kv[_at]`)
  - Modify: `crates/contextra-mvcc/tests/tx_buffer_byte_budget.rs`, `crates/contextra-mvcc/tests/campaign_cov_tx_buffer_reap.rs`
  - **Out-of-Scope:** `snapshot.rs`, `ssi.rs`, `seq_log.rs`, `contextra-store`.
- **Abhängigkeiten:** Depends on: `–` | Unblocks: `R1.3` (`contextra-store` Zero-Copy-Write-Buffer).
- **Implementierungsschritte:**
  1. `impl StagedOpSize for bytes::Bytes` und `impl StagedOpSize for (bytes::Bytes, bytes::Bytes)` ergänzen.
  2. In `stage_kv`: Zuerst `self.stage(tx, op)` ausführen; Key-Referenz (`Arc`/Clone vermeiden oder vorab extrahieren) erst *nach* erfolgreichem `stage` in `key_shards` eintragen.
  3. `reap_orphans_kv_at` / `reap_orphans_kv` ergänzen, das vor dem Verwerfen abgelaufener Ops `untrack_key_ops_kv` aufruft.
  4. Unit-/Regressionstests für Budget-Fehler ohne `staged_status`-Leak und Orphan-Cleanup auf `key_shards`.
- **Verifikations-Gate:** `./scripts/verify.sh -p contextra-mvcc` (inkl. `tx_buffer_byte_budget`, `campaign_cov_tx_buffer_reap`, `clippy`).

### WP-02 — `SnapshotRegistry` Capacity-Audit & Loom-Erweiterung
- **Ziel & `DEC`:** Absicherung gegen unbegrenzte Snapshot-Registrierung (`DEC-03`, `DEC-04`) und Erweiterung der Loom-Verifikation (`docs/SPEC.md` §8.1).
- **Scope:**
  - Modify: `crates/contextra-mvcc/src/snapshot.rs` (Doc-Klarstellung / Deprecation-Hinweis auf unbegrenztem `register` zugunsten `try_register` falls nötig, ohne Upstream zu brechen)
  - Modify: `crates/contextra-mvcc/tests/loom_snapshot_registry.rs` (zusätzlicher Test für `try_register` + `revoke_covering_report` + concurrent `min_active_seqno`)
  - **Out-of-Scope:** `tx_buffer.rs`, `ssi.rs`, `seq_log.rs`.
- **Abhängigkeiten:** Depends on: `–` | Unblocks: Nightly Loom Gate (§8.1).
- **Implementierungsschritte:**
  1. Alle Workspace-Aufrufer von `SnapshotRegistry::register` prüfen (ob `try_register` besser passt — als Handoff an `store`/`engine` dokumentieren).
  2. In `loom_snapshot_registry.rs` Modell für gleichzeitiges `try_register` + `revoke_covering_report` + `Drop` hinzufügen.
- **Verifikations-Gate:** `cargo test -p contextra-mvcc --locked` und `RUSTFLAGS="--cfg loom" cargo test -p contextra-mvcc --test loom_snapshot_registry --locked`.

### WP-03 — SSI `ReadSet::record_prefix` Integration & Determinismus-Benchmark
- **Ziel & `DEC`:** Sicherstellen, dass `ReadSet::record_prefix` für `scan_prefix_tracked` (`docs/SPEC.md` §6.4 `S-05`, `DEC-05`) optimiert und per Benchmark abgesichert ist.
- **Scope:**
  - Modify: `crates/contextra-mvcc/src/ssi.rs` (nur falls Profiling Hotspots in `validate_locked` / Prefix-Scan zeigt)
  - Modify: `crates/contextra-mvcc/benches/mvcc_bench.rs` (Benchmark für `ReadSet::record_prefix` + `validate_and_record` unter Coarsening)
  - Modify: `crates/contextra-mvcc/tests/ssi_determinism_proptest.rs` (Property-Test für kombinierte `record_read` + `record_prefix` + Coarsening)
  - **Out-of-Scope:** `tx_buffer.rs`, `snapshot.rs`, `contextra-store`.
- **Abhängigkeiten:** Depends on: `–` | Unblocks: `R1.3` (`LsmStorage::scan_prefix_tracked`).
- **Implementierungsschritte:**
  1. Property-Test in `ssi_determinism_proptest.rs` um gemischte Punkt-/Präfix-Reads über Coarsening-Grenze erweitern.
  2. Benchmark-Gruppe für `validate_and_record` mit aktiven Präfix-Reads in `mvcc_bench.rs` ergänzen.
- **Verifikations-Gate:** `cargo test -p contextra-mvcc --locked` und `cargo bench -p contextra-mvcc --no-run`.
