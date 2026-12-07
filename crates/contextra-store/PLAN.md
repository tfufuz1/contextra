# PLAN — `contextra-store`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 1/B
> Norm: `docs/SPEC.md` §6 (§6.9 Commit- und Sichtbarkeitsmodell), `D-66`, `D-67`, `D-69`, `D-76`, `D-77`.
> Alte Fassung mit Befund-Details (`S-12`…`S-24`) und Messhistorie: `git show ad9f3cd99:crates/contextra-store/PLAN.md`.

## Auftrag

Der Store ist der einzige Eigentümer der Zeit und der Dauerhaftigkeit. Er vergibt `CommitSeq` je Commit-Batch, schreibt den Batch mit einem `fsync` und publiziert `visible_seq`. Beim Flush schreibt er SST und Index-Segmente unter **einem** Manifest-Eintrag. Indizes kennen keine eigene Persistenz-Transaktion.

## Soll-Struktur

| Modul | Verantwortung | Paket |
| --- | --- | --- |
| `wal/` | Batch-Frame `MFW4`: Ops `PutRecord`, `PutVector`, `Retire`, `PutManifest`, `KvPut`, `KvDelete`; ein Frame = eine `CommitSeq` = ein `fsync`; Group-Commit bleibt | `V3` |
| `lsm/ops/write.rs` | `prepare → append → apply → publish`; `assign_commit_sequences` je Batch statt je Op (`write.rs:597-598`) | `V1`/`V3` |
| `txn/` (aus `mvcc`) | `TxBuffer` (`Bytes`), Pin-Register und Watermark für Compaction-GC, Konfliktprüfung (First-Committer-Wins; SSI nur nach `PA-24`) | `V3` |
| `sync.rs` (aus `sync`) | `parking_lot` / `cfg(contextra_loom)`-Fassade, Lock-Ränge `100…960` | `V3` |
| `time_index` | Zeit→`CommitSeq`-Index für `as_of` und TTL (`D-66`) | `V1` |
| `manifest/` | Eintrag = {SSTs, Vektor-, Text-Segmente, Sichtbarkeitstabelle, optional HNSW-Snapshot, `applied_seq`} | `V4` |
| `checkpoint/` (aus `checkpoint`) | Hardlink-Klon der Dateien eines Manifest-Eintrags, Metadaten, Orphan-Register, Guards; unterliegt `erase`, `LegalHold` blockiert | `V4` |
| `erasure/` | Löschkern, `StoreGate`, Journal | bestehend |
| `sstable/`, `memtable.rs` | Lesepfad, Bloom XXH3-128 (V5), SIEVE-Block-Cache | eingefroren bis Pilot |

## Invarianten

- **ST-1** Eine Zeitbasis: Jede Sichtbarkeit nimmt `CommitSeq`; `TxId` ist nur Puffer-Identität und wird nie zu `CommitSeq`.
- **ST-2** Ein Commit = ein Frame = höchstens ein `fsync` (B-1, `strace -c`). Validierung vor dem Append; nach dem Append gibt es keinen Rückweg.
- **ST-3** `visible_seq` steigt erst, wenn der Batch auf MemTable **und** alle RAM-Sichten angewandt ist.
- **ST-4** Recovery = Replay ab dem kleinsten `applied_seq` aller Manifest-Teile; eine defekte Sicht wird neu aufgebaut, nie kompensiert.
- **ST-5** Manifest zeigt nach jedem Absturzpunkt alt oder neu, nie gemischt.
- **ST-6** Schreibpfad: Temp → `write_all` → `sync_all` → `rename` → `sync_dir`, jede Änderung mit Crash-Test (`CrashVfs`/`FaultVfs`).
- **ST-7** Kein verworfenes `Result` ohne Begründung (`let_underscore_must_use = deny`); kein Spawn außer über `StoreSpawner`.
- **ST-8** Keine `spawn_blocking` im Lesepfad versiegelter Dateien; kein `ahash` in persistierten Bits.

## Arbeit

Reihenfolge nach `D-76`: bis zum Pilot nur `V1`/`V3`-Anteile und Korrektheit; Leistungspakete danach.

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V1-ST` | `CommitSeq` je Batch ausgeben; `snapshot_seq()`; Zeit→Seq-Index | T-1, T-15 |
| `V3-ST` | `MFW4` als Batch-Frame (ersetzt `WP-W1`-Rest: `WalOp` mit `Bytes` `S-19`, Observer-Klon nur bei `has_observers()` `S-13`, `secure_fs` über `StoreIo` `S-18`); `mvcc` → `txn/`, `sync` → `sync.rs`; Migration löscht Intent-Keys | B-1, T-6, Golden `MFW4`, Kompatibilität `MFW2`/`MFW3` lesen |
| `WP-T2` | Cancel-Safety-Rest; `forget_range` statt `forget_from` (`S-12`, Härtung); **erledigt `WP-2` (`BX-03`):** `truncate_epoch` weist veraltete `PreparedBatch` nach `truncate()` ab, `offset > previous_size` abgewiesen, `proof_concurrent_flush_and_truncate_no_panic` mit fsync-Probe-Timeout und Recovery-Präfix-Prüfung | `stress__store` 3× grün |
| `WP-N9` | ≈ 80 × `let _ =` klassifizieren (`S-16`) | Lint `deny`, 0 unbegründet |
| `WP-L1r` | Spawn-Ausnahmen 2 → 0 (`S-14`) | `no_untracked_spawn` ohne `ALLOWED` |
| `WP-X1r` | Loom-Modelle für Commit-Publikation und Pins (jetzt in-crate) | `loom__store` grün |
| `V4-ST` | Verschmolzener Flush, Manifest-Eintrag mit Segmenten, `checkpoint/` einziehen | B-7, T-13, Crash je Flush-Schritt, Golden je Format |
| `WP-D1` | ENOSPC → `ReadOnlyDegraded` (`reserve.rs`) | ENOSPC-Test |
| `WP-R2` | `KvPair = (Bytes, Bytes)`, lazy k-Way-Merge (`S-21`) | `range_scan` ≤ 1,2× `redb` |
| `WP-P1r` | Bloom-Treffer ≤ 15 ns (Ist 81 ns) | `bloom_probe` |
| `WP-P2` | `SealedMap`-Lesepfad, `multi_get_at` k=10 ≤ 6 µs (`S-23`) | Punktzugriff ungecacht ≤ 2 µs |
| `WP-P3` | Open-/Build-Latenz | `lsm_open_close` ≤ 5 ms |
| `WP-S2` | Dateien > 800 Produktionszeilen teilen, byte-gleich (`S-15`) | Golden-Tests unverändert |
| `WP-H1` | Hash-Map-Determinismus (`S-17`) | Nachweis je Stelle |
| `WP-A1` | `limits.rs`, `health.rs`, Schichtungs-Wächter | `tests/arch` |
| `WP-Q1` | Messung je Paket: Dateisystem, HEAD, MAD/Median; Rest `WP-B1`: 3 Läufe `wal_bench`/`lsm_concurrency_bench` auf ruhiger Maschine | Evidenzordner |

## Aufgenommen (`D-77`)

- **Aus `contextra-mvcc` — Umzug erledigt (`E-54`, 2026-12-07):** `src/txn/{buffer,pins,ssi,seq_log,committed}.rs`, Tests `tests/txn/` (Ziele `txn`, `loom_txn`), Bench `benches/txn_bench.rs`, Beispiel `examples/txn_basic.rs`. SSI liegt unverändert hier, bis `PA-24` entschieden ist. Offen: `WP-04`/`WP-06` (nur bei SSI), `WP-05` (`try_register`-Audit, `PinGuard`).
- **Aus `contextra-mvcc`:** `WP-04` (`ReadSet::record_prefix`) und `WP-06` (SSI `O(R·log K)`) gelten nur, wenn SSI nach `PA-24` bleibt. `WP-05` (`try_register`-Audit, `PinGuard`) gilt immer und wird Teil von `txn/pins.rs`. Erratum `E-45` (Per-Key-Historie) bleibt die Norm für SSI.
- **Aus `contextra-sync`:** `try_read`/`try_write`-Parität; Nightly-Loom-Gate mit `RUSTFLAGS=--cfg contextra_loom` (`E-44`).
- **Aus `contextra-checkpoint`:** `WP-04` Hardlink-Cloner und Restore-Vertrag, `WP-P0` Panic-Fläche 79 → 0, `WP-11` Bench-Validität, Orphan-Pfad in Tests aus `TempDir`. Entfällt: `WP-06` `CheckpointTxAllocator`, `WP-05` Index-Rebuild.

## Rückbau

`forget_from`, Intent-Keys und ihre Recovery-Pfade, `CheckpointTxAllocator`, Sequenz je Op, `secure_fs`-Re-Export von `tokio::fs`.

## Nicht-Ziele

- Kein LSM-Umbau vor dem Pilot außer Batch-Frame und `CommitSeq` (`D-76`).
- Kein `redb`-Adapter (`D-60` ersetzt).
- Keine Aussage zu SSD-Wear-Leveling, Swap oder externen Kopien (Regel 8).
