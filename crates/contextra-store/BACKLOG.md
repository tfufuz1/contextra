# Backlog: `contextra-store`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- <filter>`, danach `cargo clippy` nur für dieses Crate (`-p contextra-store`).
- **Änderungen wirken auf:** `engine`, Fassade, `bench`.
- **Neue Kennungen:** `B-500` bis `B-599` (bis `B-599` vergeben, dazu `B-565`, `B-566`).

**`B-770` (Differentialtest, `ENOENT`), Stand 2026-12-25, Ursache offen:** `557a91ed5` hatte versehentlich eine Probe eingecheckt (`drop(storage); // TEMP-OHNE-CLOSE`, beide `Restart`-Zweige in `tests/differential/redb_operation_sequence.rs`); `close().await` (`B-525`) steht wieder, der Test nennt jetzt vor dem Fehler die Operation (`op N: …`). Der CI-Fehler ließ sich nicht nachstellen: 21 Läufe des Tests ohne `close` mit der CI-Saat in drei Prozessen und rund 280 Zufallsrunden mit `drop` und Wiederöffnen ohne Fehler. Damit ist **nicht belegt**, dass das Wiederöffnen nach `drop` ohne `close` die Ursache war oder fehlerfrei ist. Tritt der Fehler wieder auf, zuerst die letzte `op`-Zeile im Log lesen.

## Richtung (`D-211` — `O7 Single-Truth-8R`)

Finaler 1.0-Architekturentscheid ist **`O7 — Single-Truth-8R`** ([`D-211`](../../docs/entscheidungen/D-211-single-truth-8r-architekturentscheid.md), [`docs/SPEC-IMPL-8R.md`](../../docs/SPEC-IMPL-8R.md)):
1. **Phase 0 (Messhygiene & VoI):** `B-548` (`F-03`-Fixes), `B-542` (Miri `< 180 s`), `B-528` (LazyFS/`dm-log-writes`), `EXP-1` SST-only-Probe (`B-1060`).
2. **Phase 3 (`Single-Truth-8R` Store-Reduktion & `0 tokio`, `WS-4`/`WS-5`):** `MFW5`-WAL + `SSTable V5` + atomares `MANIFEST` v3 (`BLAKE3` + `DurableFileWitness`) als alleinige Wahrheit; `CSG2`/`ACT7` und `use_mmap` im `D-194`-Dreischritt ersatzlos entfernen (`B-537`); Lethe/FADE-Tombstone-Compaction (`B-535`); `RESERVE 20/72/264 MiB` & `MAX_FILE_BYTES` (`B-534`); `IndexCache` `Kind 4` (`B-536`); synchroner `CommitActor`/`CommitTicket` (`B-541`), Compile-Time-`RankedMutex` (`B-533`) und vollständige Entfernung von `tokio`/`ahash`/`rand`/`memmap2` (Code-Budget `contextra-store/src <= 30.000 Prod-LoC`).
3. **Phase 4 (revidierte Abnahme `B-539`, `D-207 §1.5`):** Eingefrorene Abnahme auf `Single-Truth-8R` mit dreistufiger Eskalation: Freigabe `8R` → bedingtes `Blob-V6` (bei `WA ≥ 6,0×` & `AB-6` PASS) → bedingter Fallback `O2` (`Format 9S`, `B-527`, `B-529`–`B-532`, `B-543`, `B-544`; vor Eintritt einer Umkehrbedingung entsteht **kein** Format-9S-Code).

Zu den startbaren Einträgen (`B-542`, `B-546` bis `B-549`, `B-528`) steht die ausführbare Spezifikation unter [Implementierungsspezifikation je Aufgabe](#implementierungsspezifikation-je-aufgabe) sowie in [`docs/SPEC-IMPL-8R.md`](../../docs/SPEC-IMPL-8R.md).

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-542` | P0 | **Umgesetzt (Messung offen):** ca. 107 `TempDir`/FS-Tests mit `#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]` markiert (Reinlogik bleibt aktiv, `MIRI_MAX_SKIPS` unberührt). `proptest`-Blöcke (`erasure/gate`, `record`, `txn/buffer`, `txn/pins`) unter Miri mit 8 Fällen und `failure_persistence: None` (`Off` ruft weiter `getcwd`). Golden-Fixture `lsm/pins.rs` per `include_bytes!`. Verkürzt unter `cfg!(miri)`: `memtable` (Writer/Scanner, ohne Überlappung wegen `parking_lot` + strict-provenance) und `sstable/tests` (Binärsuche). `engine/memory_only.rs::test_in_memory_store_zero_disk_io` ebenfalls für Miri markiert (`#[cfg_attr(miri, ignore = "requires OS tempdir/read_dir")]`). Zudem `Micro => 1_000` in `wal_checkpoint_max_frames` ergänzt (E0004 am HEAD). Vorlauf SB: Lauf ohne Fehler bis `sstable::tests` (~1000 s vor den Kürzungen). Offen: Nachtmessung SB und TB `--lib` < 180 s, 0 Fehler, ≥ 50 aktive Tests, `bench_verify --suite miri`. | — | `D-208` | Statisch geprüft |
| `B-504` | P2 | Vollprüfung ruhender Daten (Scrub) fehlt: explizit aufrufbar, liest alle SST-Blöcke, CSG2-Segmente und Manifest-Verweise gedrosselt; meldet und isoliert, heilt nicht. | — | Sichtung 2026-12-22: kein Scrub im Store | Statisch geprüft |
| `B-546` | P1 | **Umgesetzt (Hardware-Messung offen):** `SstableReader` (`src/sstable/reader.rs`) nutzt `BlockSource::Direct` (`O_DIRECT`, 4-KiB-aligned, lautloser Fallback auf `File` bei `tmpfs`/`Unsupported`, `fadvise_dontneed` + Schließen des gepufferten FDs vor `O_DIRECT`), `SstableBuilder` nutzt `write_at_dontcache` (`RWF_DONTCACHE` mit Fallback) + `advise_dontneed` nach `sync_all`, und `get_blocks_sync`/`get_blocks_sync_with_qd` bietet QD1–QD4-Prefetch. Tests `sealed_read_path::*`, `sstable::reader::b546_tests::b546_direct_read_handles_eintr_and_partial_aligned_reads` (`EINTR`-/Kurzread-Schleife via `pread_aligned_exact`) und `no_direct_fs_in_production` grün. Offen: Hardware-Entscheidung `EXP-3`/`M5` (Kalt-p99 auf NVMe & eMMC). | — | `D-196`, `D-208` | Verifiziert |
| `B-549` | P1 | **Umgesetzt (Benchmark/Engine offen):** `pub struct BorrowingScan` (`src/lsm/scan.rs`, `src/lib.rs`) mit `open_range_cursor`/`open_prefix_cursor`, `advance`, `advance_stoppable` (`SCAN_STOP_CHECK_STRIDE = 64`), `seek` und Live-Gate (`INV-DELETE-2`). `scan_alloc`: warmer 10k-Scan = **0 Heap-Allokationen** (`assert_eq!(warm_allocs, 0)`), Differenztest `borrowing_scan_differenztest_gegen_scan_range` (1.500 deterministische Ops inkl. `seek` & Abbruch) grün. Offen: Aufrufer-Umstellung (`KvCursor`-Port), `redb`-Benchmark-Vergleich (`≤ 80 µs`, swap-frei). | — | `D-208`, `D-209` | Verifiziert |
| `B-547` | P1 | **Store-Anteil umgesetzt (Engine-Anteil `B-716` offen):** `LsmConfig::wal_checkpoint_max_frames` + `FlushTrigger::max_wal_frames` (`frames_since_flush` im Applier-Task, Reset bei `FlushBarrier`), `Mfw5SegmentReader::next_batch_chunk(REPLAY_BATCH_FRAMES, ...)` und `CommitApplier::apply_batches_replay` (Default-Impl sequenziell) im Replay-Pfad verdrahtet. Tests `crash_recovery::{batched_replay_liefert_identische_sequenz_und_werte, wal_checkpoint_max_frames_loest_hintergrund_flush_aus, crash_open_10k_frames_unter_500ms}` grün (Debug; Release-500-ms-Messung mit `B-716` offen). | — | `D-184`, `D-208` | Verifiziert |
| `B-539` | P1 | **Revidierte Abnahme auf `Single-Truth-8R` (`D-207 §1.5`, `D-211`, Phase 4 `WS-6`):** AB-1 bis AB-6 auf dem eingefrorenen `Single-Truth-8R`-Prüfling mit Release-Binary und echtem `fsync` (sequenzielles `AB-2` mit cgroup `MemoryMax=6G` über alle 13 Store-Targets, `AB-3` LazyFS `≥ 300` Zyklen + `dm-log-writes` + `dm-flakey`, `AB-4` 10×100k Soak, `AB-5` Block-WA `< 6,0×`, `AB-6` 100 Erases @30k `≤ 5 s`). Ergebnis bestimmt Freigabe `8R`, `Blob-V6` oder Fallback `O2` (`Format 9S`). | `B-528`, `B-1060`, `B-542`, `B-537` | `D-183`, `D-207`, `D-208`, `D-211` | Ungeprüft |
| `B-527` | P1 | **Bedingter Fallback `O2` (Welle 0, nur bei Eskalation aus `B-539`):** Codecs ohne I/O für Format-9S-Superblock, Segmentkopf, Frame, Record, Schlüssellauf und Checkpoint; Golden-Dateien; je Format ein Fuzzer. | `B-539` (Neubau `O2`) | `D-207`, `D-211` | Soll |
| `B-528` | P1 | **Phase 0 / Phase 4 (`WS-0`/`WS-6`):** Absturz-Testrahmen: `CrashVfs`-Sektor-Umordnung (`fault_fs::b528_300_zyklen_sektor_umordnung_und_positivkontrolle`, 300 Zyklen / 3.600 Quittungen + Positivkontrolle) sowie fail-closed-Läufer `tools/checks/lazyfs_runner.py` (Selbsttest + `tmpfs`-Ablehnung grün) und `tools/checks/dm_log_writes_check.sh` (`--check fua`) angelegt. Zyklen gegen das ganze `LsmStorage` (`tests/fault/b528_absturzzyklen.rs`: 600 Zyklen, Absturz an jeder mutierenden Operation eines Skripts, auch im Wiederanlauf, nur öffentliche Schnittstellen; Positivkontrolle ohne `fdatasync` fällt auf; länger mit `CONTEXTRA_CRASH_CYCLES`) grün ohne Befund (`e6231f467`, `fault` 75/75). **Offen/Ungeprüft:** echter LazyFS- (`≥ 300` Zyklen), `dm-log-writes`- (`--check fua`) und `dm-flakey`-(`fsyncgate`) Lauf. | — | `D-183`, `D-207`, `D-211` | Ungeprüft |
| `B-529` | P1 | **Bedingter Fallback `O2` (Welle 1):** Format-9S-Log-Segmente (`CFR9`), Commit-Thread, Schreibspuren P0–P3, Dokument-OCC, `WriterIdempotencyTable`. | `B-527`, `B-528`, `B-539` (Neubau `O2`) | `D-187`, `D-207`, `D-211` | Soll |
| `B-530` | P1 | **Bedingter Fallback `O2` (Welle 1):** Strukturteilende `PointerTable` (`PT_FANOUT = 32`, `48 B`), `KeyRunShard`s, leihender Cursor, `log_scan` (`INV-VIEW-2`). | `B-529` | `D-207`, `D-209`, `D-211` | Soll |
| `B-531` | P1 | **Bedingter Fallback `O2` (Welle 1):** Format-9S-`StoreView`, Snapshots mit Ablaufzeit, Lesepfad mit `O_DIRECT` über S3-FIFO, Live-`ReadGate` (`INV-DELETE-2`). | `B-530` | `D-196`, `D-207`, `D-209`, `D-211` | Soll |
| `B-532` | P1 | **Bedingter Fallback `O2` (Welle 1):** Format-9S-Checkpoint und Superblock `store.sb`, `DurableFileWitness`, Öffnen, kaltes Neuladen nach Sync-Fehlern, Herunterfahren. | `B-530` | `D-183`, `D-199`, `D-207`, `D-211` | Soll |
| `B-534` | P2 | **Phase 3 (`Single-Truth-8R`, `WS-4` `C4.1`/`C4.5`):** Atomares `MANIFEST` v3 (`BLAKE3`-Digests + `DurableFileWitness`), PII-freies SST-KV-Katalogschema (`0x01`–`0x06`, `B-500`), `MAX_FILE_BYTES` (`4/16/64 MiB`), `ERASE_RESERVE_MIN` (`20/72/264 MiB`), CoW-FS-/Overlay-/Tmpfs-/`ext4 data=journal`-Ablehnung, `BudgetLedger` mit Reservierungstyp, `KernelCapabilities`-Runtime-Probes (`5.15`/`6.8`+). | `B-100`, `B-204` | `D-192`, `D-201`, `D-207`, `D-211` | Soll |
| `B-535` | P2 | **Phase 3 (`Single-Truth-8R`, `WS-4` `C4.1`/`C4.4`):** Lethe/FADE-Tombstone-Compaction auf `SSTable V5` (`FADE1`-Trailer + 10-Bit-Blocked-`subject_bloom`, geometrische Level-TTL, 20-%-Dichtetrigger), gekoppelt mit `keys/subjects.kdb` (`B-300`), `CMT-4` (`B-303`), `IndexCache`-Abwurf, `FileLease` + `unlink + sync_dir`, zweistufiges `verify-erased`, alle 5 `B-55c`-Fixes (100 Erases @30k `≤ 5 s`). | `B-300`, `B-303`, `B-534` | `D-193`, `D-197`, `D-203`, `D-207`, `D-211` | Soll |
| `B-541` | P1 | **Phase 3 (`Single-Truth-8R`, `WS-5` `C5.1`/`C5.2`):** Synchroner `std::thread`-`CommitActor` (`ctx-commit`, Lanes `P0`–`P3`), `MaintActor` (`ctx-maint`), `0-unsafe`-`CommitTicket` (`wait` + `Future`), `CommitSink::submit_opaque` nicht-blockierend (`tests/arch`-Gate verbietet `commit_opaque_blocking` aus Ring 3). | `B-152`, `B-534` | `D-207`, `D-209`, `D-211` | Soll |
| `B-543` | P1 | **Bedingter Fallback `O2` (Welle 0, `D-209`):** Format-9S-Prüfsummen-Entlastung im Codec (`X`-Seed ohne Offset, `K` über `frame[0..64] ‖ X_i`), Golden- & Negativ-Fixtures. | `B-527`, `B-539` (Neubau `O2`) | `D-207`, `D-209`, `D-211` | Soll |
| `B-544` | P1 | **Bedingter Fallback `O2` (Welle 0, `D-209`):** Format-9S-`ProfileId`-Roundtrip in `store.sb` Offset 12 (`sb_profile_id_roundtrip`). | `B-527`, `B-539` (Neubau `O2`) | `D-209`, `D-211` | Soll |
| `B-50c` | P2 | Test auf einem echten, kleinen, vollen Loopback-`ext4` (`64 MiB` Micro, `256 MiB` Edge): `ENOSPC` → `ReadOnlyDegraded` → `erase(..., Purged)` über `RESERVE` (`20/72 MiB`) → `Refill` → `Healthy` (RT-03, Phase 4 `WS-6`). | `B-535` | `D-192`, `D-207`, `D-211` | Soll |
| `B-536` | P2 | **Phase 1/3 (`Single-Truth-8R`, `WS-1`/`WS-4`):** Ersetzbarer `IndexCache` (`idx-{id:016x}.cseg`, `Kind 4`, `Z-9`-Flags `MANDATORY_SYNC`/`RANKING_ASYNC`, `covered_seq` + `fingerprint`), Port `IndexCache`, fail-soft Öffnen bei fehlender/defekter Datei. | `B-152`, `B-534` | `D-184`, `D-207`, `D-211` | Soll |
| `B-537` | P2 | **Phase 3 (`Single-Truth-8R`, `WS-4` `C4.3` & `WS-5` `C5.4`):** `CSG2`/`ACT7` (`csg2.rs`, `segment_merge.rs`, `purge_segments.rs`, `catalog_state.rs`, `segments.rs`), `use_mmap`/`memmap2`, Legacy-`StorageEngine`-Impl, `txn/buffer.rs` sowie alle `tokio`/`tokio-util`/`ahash`/`rand`-Abhängigkeiten aus `contextra-store` entfernen (`<= 30.000 Prod-LoC`; Ist-Messung 2026-12-22: ~48.726 prod-LoC). Im selben Commit `capabilities.toml`, `deny.toml` (`TRANSITION E29` schließen vor `2027-04-30`), `docs_consistency`, `erasure_gates` und Workspace-Karte nachziehen. | `B-533`, `B-535`, `B-536`, `B-541`, `B-713` | `D-194`, `D-207`, `D-211` | Soll |
| `B-40` | P2 | Dauerlauf auf `Single-Truth-8R` (Phase 4 `WS-6`): 10 × 100.000 Dokumente (`384d`), öffnen, `doctor` ohne Befund; `dm-log-writes`; 1.000 physische Stromtrennungen auf `R0`/`R2` vor Feldfreigabe (`EXP-H1`). | `B-539` | `D-195`, `D-207`, `D-211` | Soll |
| `B-538` | P3 | Latest-Value-Register (1.1): letzter Wert je Register ohne Verlauf, über `MANIFEST` v3 Extension-TLV `0x0003` (`D-211`), Lesen ohne Plattenzugriff. | `B-534` | `D-207`, `D-211` | Soll |
| `B-53h` | P4 | `API.md` ist veraltet: entfernen und auf Rustdoc verweisen, sobald der neue Kern aktiv ist. | `B-537` | `D-119` | Statisch geprüft |
| `B-585` | P1 | **`MANIFEST` v3 und Katalog als KV-Zeilen (`DR1-12`, `DR1-14`)**: Schritte 1 bis 7 sind erledigt (`11e42c202` und Folgecommit). Offen ist Schritt 8 (Schlüssel `0x04`/`0x05`, gemeinsam mit der Engine), Entwurf und Bedarf unten unter `B-585`. | Engine | `D-211`, `D-223`, `D-225`, `docs/SPEC-IMPL-DR1.md` §1.3 | Verifiziert |
| `B-589` | P3 | **Restgrenze am WAL-Ende (`D-183`).** Schaden an der letzten bestätigten Gruppe **nach** dem letzten Flush ist ohne Folgeframe nicht von einem abgerissenen Schreibvorgang zu unterscheiden. Er wird gemeldet (`wal_tail_loss`, `wal_torn_tail_total`), eine ganz genullte Gruppe nicht. Bis zum letzten Flush schützt die Grenze im `MANIFEST` v3 (`tests/fault/wal_boundary.rs`). | — | `D-183` | Statisch geprüft |
| `B-553` | P2 | `DR1-11`-Rest: Backend `contextra_shuttle` in `src/sync.rs` (heute `compile_error!`, weil `shuttle` weder im Registry-Cache noch im Lock liegt; MSRV `1.89.0` vorher prüfen) und die Kernmodule über die Fassade führen (`TODO(DR1-18)` in `src/lib.rs`). `Condvar`, `try_write` und der Schutz gegen Doppelaktivierung stehen. | — | `docs/SPEC-IMPL-DR1.md` §1.3 | Statisch geprüft |
| `B-556` | P3 | `DR1-10`-Rest: nach einem Abbau mit Restbestand `EraseOutcome::PendingUnlink` liefern, sobald der Port (`DR1-04`) angeschlossen ist. Der Arbeiter läuft seit dem 2026-12-23 auf `PendingSignal` (`RankedMutex` + `Condvar`) in einem eigenen Thread; die Liste selbst ist ohne `tokio::sync`, die async Hüllen um `spawn_blocking` entfallen mit `B-541`. | `B-541` | `B-55c`, F-04 | Verifiziert |
| `B-557` | P2 | `DR1-18`: `src/erasure/purge_segments.rs` schreibt beim Löschen ganze `CSG2`-Segmente neu (`O(N)`). Durch Lethe/FADE-Verdichtung (`compaction/fade.rs`, `subject_bloom`, `sstable/fade_footer.rs`) ersetzen und das Modul löschen. Roter Test: Löschen eines Dokuments schreibt nur Dateien neu, die es enthalten. | `B-535`, `B-537` | F-04 | Statisch geprüft |
| `B-560` | P3 | `src/io_seam/real_fs.rs:RealFs` überschreibt `Vfs::open_direct` und `Vfs::advise_random` nicht (aus `contextra-ports` `B-150`): über den Port meldet `open_direct` immer `Unsupported`, der Direktlesepfad läuft an `Vfs` vorbei. Sobald der Lesepfad den Port nutzt, in `RealFs` über `contextra_sys` umsetzen und in den Test-Umhüllungen (`HookVfs`, `EnospcOnSstVfs`, `HoldingFs`) weiterleiten. Roter Test: `RealFs.open_direct` auf einer versiegelten Datei liefert ein lesbares Handle (auf `tmpfs` typisiert `Unsupported`). | — | `D-196`, `D-217` | Statisch geprüft |
| `B-570` | P2 | Modellwechsel einer Collection (`B-26` in `contextra-engine`): `src/lsm/actor.rs:bind_fingerprint` weist jede abweichende Bindung ab, `validate_vector` lässt nur die gebundene Dimension zu, und `PutChunk` schreibt immer in die aktuelle Generation. Die Engine kann Vektoren eines neuen Modells deshalb nirgends dauerhaft ablegen, bevor sie umschaltet. Gebraucht werden drei Dinge (Vertrag in `contextra-ports`, `CommitRequest`): (1) `BeginReembed { tenant, col, dim, fingerprint }` legt neben der aktiven eine Zielgeneration `g + 1` mit eigener Bindung an, dauerhaft und nach einem Neustart lesbar; (2) `PutVector` für vorhandene Datensätze der Zielgeneration, geprüft gegen deren Dimension; (3) `CompactCutover` übernimmt Bindung, Manifeste und Generation in einem Frame, `AbortReembed` verwirft die Zielgeneration samt Bytes. Schreibt jemand während des Wechsels, muss das Dokument in beiden Generationen landen oder der Cutover `Conflict` melden. Löschaufträge müssen die Zielgeneration einschließen. Roter Test: Bindung `fp-a`/dim 2, Wechsel auf `fp-b`/dim 3, Absturz vor und nach dem Cutover ergibt genau den alten oder den neuen Stand, `Purged` während des Wechsels lässt keine Bytes in der Zielgeneration. | — | `SPEC §6.2`, `D-179` | Statisch geprüft |
| `B-581` | P2 | `B-533`-Rest: die vorhandenen Sperren (Inventar mit beobachteten Schachtelungen in `src/lsm/ranked_mutex.rs`) auf `RankedMutex`/`RankedRwLock` umstellen und `lock_order.rs` entfernen. `MemTable::merge_range` hält alle Shards mit gleichem Rang: `RankedRwLock` braucht dafür ein Sammel-Lesen über ein Array in Indexreihenfolge. `StoreErasureKernel::state` und die Kataloge sind `tokio`-Sperren über `.await` und folgen erst mit `B-541`. Die Rangnummern weichen von `SPEC §4 R-5` (Soll-Liste) ab; beim Umstellen angleichen. Die Schachtelungen widersprechen der heutigen Rangordnung nirgends. | `B-541` | `SPEC §4 R-5` | Statisch geprüft |
| `B-582` | P3 | `src/lsm/actor.rs:run_applier_task` (`ApplierMsg::FlushBarrier`): der Lese-Guard von `time_index` lebt als Temporärwert bis zum Ende der `let res`-Anweisung und wird damit über `applier.freeze_at`/`freeze_delta` (fremder Code mit eigenen Sperren) gehalten. Heute ohne Verklemmung, weil nur dieselbe Task schreibt. Kodierten Index vorher in eine eigene Variable legen. | — | `SPEC §4 R-5` | Statisch geprüft |
| `B-584` | P1 | **Schreibverstärkung bei Einzel-Commits unter `AB-5` (`< 6,0×`) bringen:** nach Verdichtung, WAL-Ausrichtung und Checkpoint nach Bytes am Gerät 6,03 im Median (vorher 8,3), gezählt 4,91; Läufe wegen Swap ungültig (`D-223` Nachtrag). Offen: (1) Differenz Gerät minus Zählung (rund 1,0) klären, `fdatasync` selbst ist als Ursache ausgeschlossen; (2) entschieden: `Standard` bleibt bei 32 MiB (64 MiB: Wiederanlauf rund 2,5 s, `A-5` schon verfehlt); `tests/proc_resource_leaks.rs` braucht `wal_checkpoint_max_bytes: 0` (`t_replay_rss_1` sonst rot); (3) auf Gerät ohne Swap-Aktivität wiederholen. | — | `D-207` §1.5, `D-223` | Verifiziert |
| `B-583` | P3 | `src/erasure/inventory.rs:verify`: `segment-loss/` lässt nur noch leere Vermerke (auch als Temp-Datei) zu (`D-222` Nr. 3). **Erledigt (`65995cb71`):** Store-Test `tests/core/b583_segment_loss.rs`, angepasste Rest-Tests in `contextra/tests/ps_loeschen.rs` (`rest_in_segment_loss_wird_nie_als_purged_gemeldet` neu) und `contextra-cli/tests/erase_batch.rs` (`rest_meldet_nie_purged_und_bericht_ohne_quelle` grün). Offen: `contextra-mcp` nutzt `time_index.bin` (fällt womöglich mit `B-585` Schritt 7). | — | `D-222` | Verifiziert |
| `B-590` | P1 | **`AB-6` ist verfehlt (gerechnet, nicht gemessen): 100 Einzellöschungen schreiben rund 36× des Bestands, erlaubt sind 3×.** Rechnung: 30.000 Dokumente × 2,8 KB ≈ 84 MB in etwa 3 Tabellen. `src/erasure/purge_lsm.rs::erase_compact_tick` schreibt je Auftrag jede getroffene Tabelle ganz neu, heute meist alle drei (rund 100×), mit Patch `fade-2b` nur die getroffene zu rund 30 MB: 100 × 30 MB = 3 GB. Erlaubt sind 252 MB, das reicht für 3 Durchläufe über den Bestand. Weg: wartende Aufträge bündeln, sodass ein Umschreiben alle bedient (höchstens 3 je 100). Dafür müssen Aufträge gemeinsam in die Phase `Erased` wechseln, denn ein Auftrag in `Restricted` hält seine Schlüssel fest (`EraseFilter::decide`). Zweiter Posten ist die Zeit: `KernelStoreScanner` liest je Auftrag alle überlappenden Tabellen ganz, in 4-KiB-Schritten ohne Vorauslesen. Test: 100 Löschungen, gezählte Bytes ≤ 3×, danach Messung mit Zeitschranke 5 s. | — | `AB-6` | Statisch geprüft |
| `B-591` | P3 | `src/compaction/config.rs`: `level_size_multiplier` liest niemand, `l0_compaction_trigger` ändert keine Entscheidung (`select_window` verlangt ohnehin `min_sstables_per_tier` Tabellen). Beide Felder samt der Zuweisungen in Tests entfernen. | — | `D-119` | Statisch geprüft |
| `B-594` | P2 | **F1 (verschlüsselte Text-Segmente) ist behoben** (`src/csg2.rs::read_block` nahm als AAD den neu kodierten Kopf ohne Analyzer-Fingerabdruck, jedes verschlüsselte Text-Segment war unlesbar: `Purged` scheiterte, beim Öffnen galten sie als beschädigt). Offen: derselbe Ablauf als Test über die Fassade (`with_encryption_passphrase`, 2 Dokumente, mit und ohne Vektoren); Store-Beleg `wps_erase_segments::erase_purges_encrypted_text_segments_with_analyzer_fingerprint`. | — | `INV-DELETE-5` | Verifiziert |
| `B-593` | P1 | **Löschfrist im Store (`DR1-13`): erledigt 2026-12-24.** Grabsteine und abgelöste Fassungen verschwinden zur Frist, auch bei ruhendem Store und über Neustarts; `Regulated` 24 h, sonst 7 Tage. Beschreibung und Reste unten unter „`B-593` — Löschfrist im Store“. Offen: `B-598`, `B-599`. | — | `INV-DELETE-5`, `INV-CLOCK-1` | Verifiziert |
| `B-599` | P2 | **Alte Generation nach `CompactCutover`: verdrahtet 2026-12-25 (`B-772`).** Die volle Verdichtung verwirft `g < active_gen`, sobald kein Snapshot unter der `cutover_seq` liegt. Den Stand erhält die Compaction beim Öffnen (`recovery.rs`, vor dem Start der Verdichtung) und je Flush-Barriere vom Applier (`actor.rs`): erst dort ist ein Cutover in jedem Dauerhaftigkeitsmodus gesichert und sichtbar. Belege (`tests/core/loeschfrist.rs`): `b599_frist_entfernt_alte_generation_nach_compact_cutover` (vor der Verdrahtung rot) und `…_auch_nach_neustart` (ohne den Stand beim Öffnen rot). Der Test `b599_alt_sstable_ohne_clock_hwm_…` ist entfallen: `clock_hwm_unix_ms = 0` hat keine Version je geschrieben (Feld und Stempel kamen mit geändertem `MANIFEST`-Layout), `v3` weist den Wert zu Recht ab; eine Pre-`B-593`-Stempelung braucht es nicht. Offen: kein Test für `Buffered` und für den Absturz zwischen Cutover und Flush. | — | `L-3`, `L-4` | Verifiziert |
| `B-573` | P2 | Schlüsselregister (`D-222` Nr. 11). **Store/Engine/Fassade/CLI (`AP5`) umgesetzt:** `KeysDestroying` ruft `revoke_many` → `MANIFEST`-Epoche → `overwrite_previous` → `KeysDestroyed`, deterministischer `DeletionProofV4` im selben Commit wie `Receipt`, `verify-proof` CLI mit `EXIT_PROOF_INVALID = 8`. **Store-Anteil `AP4` (Legal Hold & Hold-DEK) im Arbeitsbaum umgesetzt (noch nicht übersetzt/getestet):** persistentes, verschlüsseltes `erasure/holds.bin` (`holds.rs`, `inventory.rs`), `hold_coord.rs`, Gate-/Kernel-Durchsetzung (`gate.rs`, `erasure/mod.rs`), `LsmStorage`-Hold-API (`engine.rs`), Hold-DEK-Kopplung (`keys.rs`, `doc_keys.rs`, `recovery.rs`). Rest: Engine-/Fassade-/CLI-/MCP-Durchreichung und Kompilier-/Testlauf. | — | `D-215`, `D-216`, `D-221`, `D-222`, `D-229` | Statisch geprüft |
| `B-575` | P2 | **Erledigt (gegenstandslos), 2026-12-24.** `ACT7` ist im Code entfernt (kein Treffer für `ACT7` in `contextra-store/src`; die Quellen stehen als KV-Zeilen in den SSTables). Ein Store aus der `ACT7`-Zeit hat kein `MANIFEST` v3 und wird beim Öffnen mit `UnsupportedStoreVersion` abgelehnt, ohne ihn zu verändern (`manifest/mod.rs::inspect_store_format`, `v3::check_format`; Test `tests/fault/v3_actor_faults.rs`). Es gibt keine Übernahme, also keinen Altbestand, den der Store lesen oder bereinigen könnte. Alte Verzeichnisse löscht der Betreiber. | — | `D-222` Nr. 2 | Statisch geprüft |
| `B-579` | P3 | **`ExternalHardlink`, Grenzen aus `B-571`:** (2) `PendingDelete` (`erasure/pending.rs`) persistiert `hardlinked` jetzt durabel im `CTXPDL02`-Header von `pending-delete.list` (überlebt Absturz zwischen `unlink` und `seal`); (3) `erasure/quarantine.rs:dispose_for_purge` und `lsm/recovery.rs` (`staging/`, Temp-Dateien, unmanifestierte SSTs, `orphan_stages`, `orphan/`) zählen externe Hardlinks vor `remove_file` via `record_external_hardlink` (im Arbeitsbaum, noch nicht übersetzt/getestet). **Offen:** (1) atomares Ersetzen unter demselben Namen (`write_atomic`) liest die Namenszahl des ersetzten Inhalts noch nicht vorher; rote Tests je Fall und Verifikation. | — | `D-222` Nr. 6 | Statisch geprüft |
| `B-565` | P0 | **Store öffnet nach `DropCollection` nicht mehr (`AP6`, `491f51434`) — Fix übernommen (Testlauf offen).** `src/lsm/actor.rs:apply_op_to_memtable` legte einen Grabstein auf die Katalogzeile `0x02`; der Zwischen-Flush des WAL-Replays (`src/lsm/recovery.rs`) schrieb ihn in eine SSTable, ohne den Checkpoint vorzurücken, sodass das nächste Öffnen die Frames auf eine fehlende Collection anwandte (`WalApplyFailed`). Fix (`DropCollection` als No-op in `apply_op_to_memtable`, `0x02`-Grabstein nur über `take_changed_rows()` an der Flush-Barriere) und Fault-Tests `tests/fault/drop_collection_replay.rs` (Replay-Wiederholbarkeit und Persistenz nach `close`) aus `wt/prod-store` übernommen; noch nicht übersetzt/getestet. | — | `L-2` | Statisch geprüft |
| `B-566` | P3 | Nach Purge und Neustart ist die höchste `CatalogColId` eines Mandanten wieder frei (`src/lsm/catalog_state.rs:insert_row` leitet sie nur aus vorhandenen Zeilen ab). Alte Handles überleben keinen Neustart; Belege und Protokolle, die `t:{t}:c:{c}` nennen, sind danach mehrdeutig. Dauerhaft wäre eine Hochwassermarke (Formatschritt). | — | `AP6` | Statisch geprüft |

## Abhängig vom Ergebnis der Abnahme

Diese Kennungen sind nicht erledigt. Bei Neubau löst sie der neue Kern. Bei Härten werden sie wieder als Aufgaben des heutigen Kerns aufgenommen; `B-511` wird schon in der Abnahme bearbeitet.

- **B-511** (Manifest nennt eine fehlende Datei, 100.000 Dokumente) → `B-532`, Nachweis `B-40`. **Drei weitere strukturelle Wege im Format-8-Kern geschlossen** (zusätzlich zu den zwei früheren: `b511_boot_drain_*`, `b511_commit_window_reads_pending_names_under_flush_mutex`): (1) `segment_merge::commit_window` erhält das umbenannte `CSG2`-Segment bei Manifest-Poison (`b511_commit_window_preserves_segment_on_manifest_poison`), (2) `FlushCommit::run` bildet `keep_artifacts` erst nach dem Commit aus dem durablen Manifest (kein Vormerken übernommener Live-Artefakte bei leerem `FusedFlushArtifacts`), (3) SSTable-Namensgeneratoren (`flush_inner`, `CompactionEngine::generate_sst_path_excluding`, `erase_compact_tick`, `erase_wal_cut_inner`, `stage_collection`) überspringen `pending-delete.list`-Einträge (`b511_sstable_name_generator_skips_pending_delete_entries`). Dauerlauf 100.000 Dokumente (`B-40`/`B-539`) weiter offen.
- **B-501** (`O_DIRECT`-Rest) → `B-531`. **B-513**, **B-516** (Dateigrenze, Reserve, Budget, Schreibverstärkung) → `B-534`. **B-514** (Poison, Herunterfahren) → `B-532`; Format-8-Befunde behoben: `AppendFile::truncate_durable` prüft/setzt `poisoned` (fsyncgate), `ErrorKind::WriteZero` vergiftet sofort, `Manifest::append_batch` vergiftet bei allen Nicht-`NoSpace`-`IoFault`-Fehlern, `LsmStorage::{health,ensure_open,close_once}` prüfen `manifest.is_poisoned()` (Tests `b514_*` grün).
- **B-517**, **B-43d** (Fingerabdruck, Segmente mit Log-Rest) → `B-536`. **B-518** → `B-533` (Lock-Ränge) und `B-535` (`verify-erased`). **B-500** (Klartext-`doc_key` im Katalog) → `B-535`.
- **B-512**, **B-503** bis **B-508**, **B-510**, **B-44b** (`TxBuffer`, `u64::MAX`-Stellen, `DetMap`) → entfallen mit dem alten Kern in `B-537`. Der neue Kern führt keine davon ein; `B-951` prüft das.
- **B-515** (WAL-Recycling, CRC-32C, `prev_tag`) und **B-22** (zwei Manifest-Generationen) sind gestrichen: Kette und Superblock ersetzen sie.

### Übergabe `ErasePending` / `PendingUnlink` (`B-535`, Stand 2026-12-21)

- **Umgesetzt & verifiziert:**
  - Neue Variante `ErasureError::PendingUnlink { outstanding_files: usize }` in `contextra-types/src/erasure.rs` (`LayerErrorKind::Retryable`, Projektion auf `ContextraError::Conflict` statt `Storage("erasure io error ...")`).
  - `PendingDelete::count_outstanding(&self, paths)` in `src/erasure/pending.rs`.
  - `src/erasure/purge_segments.rs`: echter Fehler aus `pending.remove_after_commit(&obsolete).await?` wird direkt weitergereicht (kein `.map_err(|_| IoStage { stage: Unlink, os_errno: None })` mehr); ausstehende/geleaste Dateien liefern `PendingUnlink { outstanding_files }`.
  - Tests grün: `contextra-types` `tst_types_09_erasure_error_kind_exhaustive` (1/1) und `contextra-store` `wps_erase_segments` (11/11 in 2,13 s auf ext4 `TMPDIR=target/tmp`, inkl. `seg_lease_blocks_unlink_until_released`).
- **Final entschieden (`D-211`, `SPEC-IMPL-8R §1.3 & §6.4`):**
  - `purge_segments.rs` entfällt in Phase 3 (`C4.3`) zusammen mit `CSG2` ersatzlos; ersetzt durch Lethe/FADE-SST-Compaction (`B-535`).
  - Bei ausstehenden Dateien liefert `erase` typisiert `EraseOutcome::PendingUnlink { outstanding_files }` (`EraseStage::ErasePending`) **ohne** Ausstellung von `DeletionProofV4`; `MaintActor` und `open()` setzen idempotent fort.
  - `B-712`: RSS-Spitze und Latenz von `erase` bei 100.000 Dokumenten messen (`scale-100k`).
- **F-04 (2026-12-22):** `purge_segments.rs` arbeitet Segment für Segment (ein Segment im Speicher), schließt Unbetroffene über den Slot-Bereich des `SegmentRef` ohne Lesen aus und prüft den Platz je Datei; `scope_contains` (`erasure/gate.rs`) macht Sammelaufträge linear. Offen: `KeyScope::MAX_RULES = 4096` (`contextra-ports`) begrenzt einen Sammelauftrag (Engine muss teilen); `docs/SPEC.md` §9.2 um die Entsorgung durch `Purged` ergänzen.

## Spezifikationen

Reihenfolge, Umfang, Gates und Abbruchregeln je Welle: `D-207` Abschnitt 6.1. Rote Tests zuerst. Regeln für alle Einträge:

1. **Kein Formatfeld nur im Code.** Layouts stehen in `D-207` Abschnitt 3.6. Wer abweicht, ändert zuerst die Entscheidung.
2. **Jede RT-Zeile** aus `D-207` Abschnitt 4.1 wird ein Test mit dem Präfix `rt01_` bis `rt12_`.
3. **Differenztests:** gleiche Operationen gegen alten Kern und `redb`, 10^6 je Lauf, fester Seed.
4. **Nicht tun:** ein zweites Log für Metadaten, `rename` zur Veröffentlichung, Wiederverwendung von Segmenten, ein Bloom-Filter ohne Befund aus M3, `async` im Store, Klartext-`doc_key` außerhalb des Records.

## Implementierungsspezifikation je Aufgabe

Je Eintrag: Befund am Code (Datei:Zeile, Stand `f1627896c`), Ziel, Umsetzungsschritte, roter Test zuerst, Abnahme, Fallstricke. Die Tabelle oben bleibt die Übersicht; hier steht, was zu tun ist. Zeilenangaben sind Stand des genannten Commits — verbindlich ist das Symbol (`D-209` Abschnitt 7).

### `B-573` — Registratur im Store (`D-229` Teilschritt 2, 2026-12-24)

- `src/lsm/keys.rs`: Ein neuer verschlüsselter Store legt `keys.hdr` v2 und `keys/subjects.kdb` an (KDF nach Profil), sein Store-DEK ersetzt den v1-DEK. `LsmStorage::change_passphrase` prüft die alte Passphrase, rotiert Salt und Epoch-KEK, schreibt `epoch_kek_id` ins `MANIFEST` und nullt erst dann den alten Platz; die Engine ruft nur noch diese Methode.
- **Bestände mit `keys.hdr` v1 bleiben v1.** `LsmStorage::migrate_keys_v1` ist die einzige Anbindung von `migrate_v1`; kein Produktweg ruft sie auf (Sicherungsweg offen, `D-229`). v1 neben einem `MANIFEST` mit Epoche wird abgelehnt.
- Kennung und Epoche liest das Öffnen ohne MAC (`manifest/v3.rs::peek_key_identity`), weil der MAC-Schlüssel erst aus dem Store-DEK folgt. `SubjectKeyStore::open` kann deshalb Schlüsseldateien neu schreiben, bevor der MAC geprüft ist.
- Fallstrick: Wer eine Rotation nicht im `MANIFEST` verankert, bevor er `manifest_written` meldet, merkt es erst nach der zweiten: `keys.hdr` eilt dann um zwei voraus und der Store öffnet nicht mehr.
- Belege: `tests/core/schluesselregister.rs` (Altleser fail-closed, v1 unverändert, Wechsel, Übernahme, Bytesuche), `tests/fault/schluessel_absturz.rs` (Absturz beim Anlegen, Wechsel und bei der Übernahme, drei Politiken; `DropUnsynced` trifft die ersten 60 Operationen einzeln, danach jede zehnte). Neue Dateiarten stehen schon auf der Positivliste (`erasure/inventory.rs`).
- Ungemessen: Öffnungszeit mit Registratur. Jede Registratur belegt zwei Seiten im Speichertresor (Obergrenze 512 KiB je Prozess, also höchstens rund 60 offene verschlüsselte Stores).
- Offen: Recovery-Slot (`enable_recovery`) hat keine Schnittstelle; Sicherungs- und Wiederherstellweg fehlt (`D-229` „Offen für den Besitzer“ Nr. 3).

### `B-573` — Codecs und Fassade für Dokument-DEKs (`D-229` Teilschritt 3, 2026-12-24)

- `src/record.rs`: `0x81` (Record, Vektor), `0x82` (`SealedDocumentManifest`). `src/lsm/doc_keys.rs`: `ensure_document_keys` (DEK dauerhaft vor dem Chiffrat) und `with_document_crypto`. **Kein Produktweg ruft sie auf**, keine `MANIFEST`-Flags.
- Ohne Registratur `CapabilityUnsupported`; während einer unverankerten Rotation `Overloaded`; ohne DEK versiegelt nichts (`Conflict`).
- `close()` wartet auf laufende Schlüssel-I/O der Registratur, bevor die Verzeichnissperre fällt.
- Teilschritt 4: `DocumentCrypto` öffnet je Record einzeln (Sammelöffnen je Blatt fehlt, `L-9`). Ein Aufruf hält die Registratur für die Dauer des Abschlusses, also in Stapeln arbeiten.
- Belege: `tests/core/record_versiegelt.rs`, `lsm::doc_keys::tests`. Rot-Probe: ohne Kennungsvergleich scheitern beide Ablehnungstests.

### `B-585` — Umschaltplan auf `Single-Truth-8R` (`DR1-14`)

**Bestandsdaten werden abgelehnt, nicht übernommen.** Ab Schritt 6 meldet das Öffnen eines Stores mit `CMAN` v2 `UnsupportedStoreVersion`, bevor es etwas ändert. Eine Übernahme müsste Vektoren aus `CSG2` holen (ältere stehen nirgends sonst, `B-545`), Schlüssel neu bilden und wäre nur einmal nötig; jeder Fehler darin verlöre Daten still. Freigegeben ist nichts, neu einlesen genügt. Umgekehrt lehnt ein alter Leser v3 ab.

Jeder Schritt ist ein Commit mit grüner Store-Suite. „Wahrheit“ ist, woraus das Öffnen den Stand bildet.

| Schritt | Inhalt | Wahrheit | Absturz und Bestand |
| --- | --- | --- | --- |
| 1 (erledigt, B-206/B-207) | `use_mmap` im Store entfernen | `CMAN` v2, SSTables, `ACT8`, `CSG2`, WAL | unverändert |
| 2 (erledigt) | `SstableBuilder` schreibt über `DurableFileWriter`; `finish_durable` liefert den Beleg mit Digest | wie 1 | unverändert, Reihenfolge der `fsync` bleibt |
| 3 (erledigt) | Katalogzeilen zusätzlich schreiben: Beim Einfrieren gehen geänderte Collections, Quellen, Slots und neue Zeitindex-Einträge mit `cut_seq` in den Flush, nicht ins WAL. Rohe Schlüssel `0x01` bis `0x06` abweisen. | wie 1 | Zeilen und `ACT8` wechseln im selben `MANIFEST`-Satz; ältere Bestände haben Lücken, niemand liest die Zeilen |
| 4 (erledigt) | Katalog aus Zeilen bauen und in jedem Testlauf nach dem Öffnen mit `ACT8` und dem Zeitindex vergleichen | wie 1 | Abweichung ist ein Testfehler; das Produkt liest weiter `ACT8` |
| 5 (erledigt) | WAL-Frame trägt die vor seinem Schreibvorgang bestätigte Grenze (`B-551`), `MFW5` Version 2 | wie 1 | WAL der Version 1 wird abgelehnt |
| 6 | `ManifestStore` ersetzt `Manifest`; Dateinamen `sst-{id:016x}.sst`; Katalog kommt aus den Zeilen; `CSG2` und HNSW stehen als `EXT_DERIVED_FILES` | `MANIFEST` v3, SSTables, WAL | alte oder neue Generation, nie eine Mischung; Bestand mit v2 abgelehnt |
| 7 | `ACT8`, `time_index-*`, `vis_table-*` und `CMAN` v1/v2 samt Code entfernen; `CSG2`-Schreiber erst, wenn die Engine den `IndexCache` hat (`B-536`) | wie 6 | unverändert |
| 8 | Datensatz-, Vektor- und Manifestschlüssel auf `0x04`/`0x05`, gemeinsam mit der Engine | wie 6 | Bestand aus 6 und 7 abgelehnt: neues Bit in `incompat_flags` |

**Stand**

- Schritt 1: war schon erledigt (`B-206`, `B-207`). `v3.rs`, `catalog_kv.rs`, ihre `tests.rs` und die beiden `mod`-Zeilen kamen mit dem Sammelcommit `66f135b04` („Shell-Commit“) ins Repository, nicht mit einem eigenen.
- Schritt 2 (`store (B-585): SSTables entstehen über DurableFileWriter`): Der Digest entsteht beim Schreiben, die Datei wird nicht noch einmal gelesen. Beleg `built_sst_matches_its_witness_or_leaves_nothing`. Verifiziert am 2026-12-23: Store-Suite, `fault` 72/72, beide Clippy-Läufe, `contextra-arch-tests`.
- Schritte 3 und 4 (`store (B-585): Katalogzeilen gehen mit jedem Flush in die SSTable`), ein gemeinsamer Commit: Ohne den Vergleich aus Schritt 4 prüfte nichts, ob Schritt 3 vollständig schreibt.
  - Schlüssel in `src/catalog_key.rs` (ohne Speicherpfad, damit das Loom-Modell des Gates übersetzt), Werte und Lader in `src/lsm/catalog_kv.rs`. Reservierte Schlüssel weist der Aktor ab; Scans überspringen sie (`src/lsm/merge.rs::next_version`).
  - Der Vergleich mit `ACT8` und dem Zeitindex läuft in jedem Testlauf beim Öffnen (`src/lsm/recovery.rs`) und fällt mit Schritt 7 weg.
  - Die Bereinigung wählt SSTables genau aus (`src/erasure/gate.rs::scope_touches_sstable`): Katalogzeilen liegen in fast jeder Datei am Anfang, der bloße Schlüsselbereich träfe sonst alle. `SstableReader::first_data_key` und `holds_prefix` liefern die Grundlage.
  - Belege: `katalogzeilen_ueberstehen_einen_gescheiterten_flush` (voller Datenträger an jeder Schreibstelle des Flushs), `src/lsm/catalog_kv/tests.rs`. Verifiziert am 2026-12-23: `--lib` 388, `--test core` 421, `--test fault` 75, `loom_gate` 3, beide Clippy-Läufe. `contextra-arch-tests` rot nur an `crates/contextra-ports/src/index_cache_format.rs` (`d94`, fremd, uncommittet).

- Prüfzahlen zu Schritt 3 und 4 gelten für `f121a47bb`; `5565156bf` schließt die Prozesstests unter Loom aus (`cargo check` mit `--cfg contextra_loom` grün).
- Schritte 5 bis 7 stehen auf `main` (`11e42c202`, „Shell-Commit“, und der Folgecommit `store (B-585): …`). Gelaufen und dabei geändert: Die I-12-Prüfung „WAL endet vor `retired_hwm_seq`“ war unter v3 unerreichbar (`applied_seq()` ist dieser Wert) und ist samt Test entfernt; gekürzte WAL meldet die bestätigte Grenze (`tests/fault/wal_boundary.rs`). Das Öffnen ohne Passphrase und ohne `keys.hdr` erkennt Verschlüsselung auch am `MANIFEST`-Kopf.
- **Entwurfsentscheidungen zur bezeugten WAL-Grenze.** `ConfirmedWal` (Segment und Offset in einem `AtomicU64`) steigt nur nach geglücktem `do_sync`; jede Veröffentlichung des `MANIFEST` nimmt den Stand mit. Ein gescheiterter `fsync` vergiftet vorher, `Buffered` meldet nichts, ein noch leeres neues Segment zählt mit Offset 0. Beim Öffnen gilt: Verlust vor der Grenze ist `WalCorruption`, auch ein fehlendes Segment; alles dahinter ist gewöhnlicher Absturzrest nach `WalTailPolicy`.
- **Noch da von `CSG2`:** Segmentschreiber und `src/erasure/purge_segments.rs`. Sie fallen erst, wenn die Engine den `IndexCache` nutzt (`B-536`, `B-537`, `B-557`).
- **Fehlerinjektion auf `MANIFEST`:** Ein Plan auf die Datei trifft auch ihre Temp-Datei, und `fail_write` zählt deren Anlegen mit. Mit `after = 0` scheitert nur das Anlegen, ohne Vergiftung; `after = 1` trifft den Inhalt.
- `step8-entwurf.patch` liegt nur lokal unter `target/agenten/` (Store- und Ports-Teil, **nie übersetzt**, Tests nicht angepasst; `cargo clean` löscht ihn).
- **Schritt 8, Entwurf und Bedarf an Engine-Dateien.** `0x04 | Mandant | Collection | Hash` für Manifeste, `0x05 | Mandant | Collection | Generation | Art | Slot` für Datensätze (1) und Vektoren (2). Die Art steht abweichend von `docs/SPEC-IMPL-DR1.md` §2.2 vor dem Slot, damit der Wiederaufbau die Vektoren nicht mitliest (`B-739`). Der Dokumentschlüssel steht nur noch im `DocumentManifest` (Version 2). Löschen eines Manifests wird `WalOp::DeleteManifest` (Tag `0x07`, neue Variante in `contextra-ports`), weil sich aus dem Hash kein Dokument ablesen lässt. Zu ändern in `crates/contextra-engine/src/`: `engine.rs`, `apply/mod.rs`, `apply/views.rs`, `collection/{mod,purge,resume,relations}.rs`, `search/{hydrate,rescore}.rs`, `erasure/kernel.rs`, dazu deren Tests.

**Wer Dateien schreibt, die noch kein `MANIFEST` nennt, hält `rewrite_gate` lesend** (Rang unter `flush_mutex`, `B-595`), sofern er nicht `flush_mutex` hält: Verdichtung bis zum Entfernen ihrer Eingaben, Segment-Merge ab `staging/`, Erase-Umschreiben je Tabelle. `seal` hält sie schreibend vom Abbau der Pending-Liste bis zur Inventur. Beleg `erasure_crash_phases::seal_waits_for_a_running_compaction` (Verdichtung); Merge und Erase-Umschreiben sind nur statisch geprüft. Abgelehnte Dateien bleiben ein Fehler, das Siegel prüft unverändert.

**Nachweis-Harness der Löschkette (`AP1-store`, `SPEC §9.2.1` `L-1` bis `L-3`).** `tests/fault/loeschkette_reste.rs` füllt SSTable, Vektor- und Textsegmente, WAL, MemTable, Index-Snapshot, `quarantine/`, `wal.quarantine/` und `orphan/` mit Kanarien (Term, Dokumentschlüssel, URI, Inhalts-Hash, Vektor) samt Positivkontrolle und löscht Klartext und verschlüsselt: im selben Prozess, nach Neustart, mit Abbruch nach jeder mutierenden Operation (`DropUnsynced`, `PartialNamespace`, `KeepAll`) und mit zweitem Abbruch während des Öffnens (CI: jede 11. bzw. 31. erste Stelle; alle Stellen im Klartext am 2026-12-24 einmal grün). Verschlüsselt zählen die fünf Strukturscanner und die Metadatenabfragen. `SIGKILL` bleibt E2E. Laufzeit im Debug-Build rund 15 Minuten, fast ganz die vier Absturzläufe.

Rot-Proben (2026-12-24, Defekt eingebaut, rot gesehen, zurückgenommen):

| Kriterium | Defekt | rot |
| --- | --- | --- |
| `L-1` | `quarantine.rs`: verschlüsselt gilt jede beiseitegelegte Datei als sauber | nur die verschlüsselten Läufe |
| `L-2` | `erasure/mod.rs:accept` schreibt den Auftrag nicht ins Journal | nur der Absturzlauf, selber Prozess bleibt grün |
| `L-3` | `quarantine.rs`: nicht prüfbare Datei bleibt liegen | Klartext und verschlüsselt, selber Prozess |
| `L-3` | `inventory.rs`: Siegel trotz unbekannter Datei | `unknown_files_keep_the_order_open`, Temp-Test |

Grün blieben (der Store fängt sie auf einem zweiten Weg auf, kein eigener Nachweis): nicht geschriebene Pending-Liste (das Öffnen räumt Unreferenziertes), fehlendes `sync_dir` in `drain_locked` (spätere `sync_dir` desselben Verzeichnisses), nicht verworfener Index-Snapshot (der Flush der Bereinigung ersetzt ihn).

Abgleich der Kriterien (`AP0`, Store und Crypto). Verifiziert = in diesem Stand gelaufen, Fehlt = kein Test in diesen Crates:

| `L` | Beleg | Stand |
| --- | --- | --- |
| `L-1` | `loeschkette_reste` (alle Läufe doppelt), `wps_erase_segments::erase_purges_encrypted_text_segments_with_analyzer_fingerprint` | Verifiziert |
| `L-2` | `loeschkette_reste::{erase_*, encrypted_erase_*, crash_at_every_step_*, second_crash_*}`, `erasure_crash_phases`, `wps_erase_segments::seg_crash_*`, `source_record` (Snapshot-Absturz) | Verifiziert ohne `SIGKILL` (E2E) |
| `L-3` | `loeschkette_reste`, `erasure_canary_matrix`, `wps_erase_segments`, `data_dir_inventory`, `b583_segment_loss` | Verifiziert; `IndexCache` gibt es noch nicht (`B-536`), `MANIFEST`/Katalog nur über die Bytesuche über alle Dateien |
| `L-4` | nur Quarantäne-Alter (`erasure/mod.rs:quarantine_restart_tests`); `retired_at_unix_ms` ohne Store-Test, Frist in `contextra/tests/ps_loeschen.rs` | Fehlt (`AP2`) |
| `L-5` | `data_dir_inventory::fremde_datei_verhindert_nur_das_siegel`, `seg_rewrite_enospc_is_pending_never_sealed`, `loeschkette_reste::unknown_files_keep_the_order_open` | Verifiziert für das Siegel; `basis` erst Engine und Fassade |
| `L-6` | `LsmConfig::encryption_passphrase`, `LsmStorage::change_passphrase` (`tests/core/schluesselregister.rs`) | Teilweise; Rest `AP7` |
| `L-7` | `contextra-crypto`: `tests/subject_keys.rs` (Widerruf, Absturz je Schritt), `subject_keys_leaves.rs`, `deletion_proof.rs` | Statisch für Crypto; Store hat Codecs und Fassade für Dokument-DEKs (`tests/core/record_versiegelt.rs`), noch ohne Schreiber und Leser (`B-573`) |
| `L-8` | `subject_keys.rs:widerruf_entfernt_nur_das_subjekt_und_hold_bleibt_lesbar`; Store-`AP4` (`holds.rs`, `hold_coord.rs`, `gate.rs`, `erasure/mod.rs`, `lsm/engine.rs`) im Arbeitsbaum umgesetzt, Kompilier-/Testlauf ausstehend | Statisch geprüft (`AP4` Store umgesetzt; Engine/Tests offen) |
| `L-9` | keiner | Fehlt (`AP8`) |

- **`B-596`** (P2, `L-3`): **Erledigt (`AP3-6`).** `lsm/ops/compaction.rs` versiegelt `hnsw-*.bin` unter Store-DEK (`CTXHNSW1`); `loeschkette_reste::encrypted_index_snapshot_is_not_stored_in_plaintext` reaktiviert und grün.
- **`B-597`** (`D-222` Nr. 3, behoben in `AP1`): Temp-Reste in `erasure/` und `keys/` überlebten `Purged`, weil das Öffnen nur die Wurzel räumte und die Positivliste sie zulässt. Test `crash_leftover_temps_in_every_directory_are_removed`. Rest (P3): Im laufenden Prozess lässt das Siegel Temp-Namen der Positivliste weiter zu, weil ein gleichzeitiger Schreiber sie gerade anlegen kann; ein Rest entsteht dort nur, wenn nach gescheiterter Ersetzung auch das Entfernen scheitert.

**Fallstricke**

- Vor `PurgeStart` muss alles bis zum Gate in den SSTables stehen (`begin_purge_inner` schneidet das WAL, `erase_wal_cut` ohne Bereich). Sonst entfernt oder verwirft die Bereinigung Katalogzeilen, deren Ausblenden nur im WAL steht: Der Replay trifft auf eine unbekannte Quelle (`manifest delete of absent document`), und mit den Zeilen als Wahrheit (Schritt 6) öffnete der Store nicht mehr. Beleg `source_record::absturz_nach_begin_purge_mit_ausblenden_nur_im_wal`.
- Geänderte Zeilen gelten erst nach geglückter Veröffentlichung als geschrieben. Scheitert ein Flush, muss der nächste sie noch einmal mitnehmen, sonst fehlen sie nach dem WAL-Schnitt.
- Ein Flush ohne MemTable schreibt heute nur `ACT8`. Mit geänderten Zeilen (etwa `version_floor` nach einer Löschung) braucht er eine SSTable.
- Die Quellenzeile enthält den Dokumentschlüssel. Ihr Schlüssel gehört in jeden Löschauftrag, und die Bereinigung entfernt auch ihren Grabstein; ohne Ruheschutz ist der Hash durch Raten umkehrbar.
- Vor `ManifestStore::resume` keine Datei entfernen: Nach gescheitertem `sync_dir` ist die gelesene Fassung vielleicht nicht dauerhaft.
- Im Schreibpfad nie bei `Interrupted` wiederholen: Das `CrashVfs` meldet nach dem Absturz genau das, die Schleife endet nicht.
- Ein Fehler mit `poison` vergiftet den ganzen Store, nicht nur den `ManifestStore`. Fehlender Platz tut das nicht; der verbrauchte Beleg heißt aber, dass der Flush seine SSTable neu schreibt.
- Der SSTable-Footer trägt ab Version 7 einen Prüfwert, mit Schlüssel einen MAC (`src/sstable/builder.rs::trailer_tag`). Damit ist der Rest aus `B-574` erledigt, ohne dass das Öffnen den Digest aus dem `MANIFEST` v3 prüfen muss. Tabellen bis Version 6 bleiben lesbar.

**`B-551`: Was das `MANIFEST` löst und was nicht.** Es trägt die beim Veröffentlichen mit `fsync` bestätigte WAL-Grenze (`confirms_frame_at`). Ein Schaden davor ist sicher Schaden, ein dort endendes WAL sicher gekürzt. Commits danach kennt es nicht. Deshalb Schritt 5: Liegt der defekte Frame vor der Grenze eines späteren Frames, ist es Schaden an bestätigten Daten. Sonst gehört er zur selben Gruppe. Die kann bestätigt gewesen sein, also `WalTailPolicy` anwenden (Quarantäne mit Bericht), nie still kürzen.

**Abweichungen von `docs/SPEC-IMPL-DR1.md` §2.2 und §2.3**

- Kopf 128 B und 48 B je SSTable (Kennung, Länge, Digest). Schlüsselpräfixe fehlen, weil sie Nutzerschlüssel im Klartext ins `MANIFEST` brächten. Stufe, Sequenzen und Grabstein-Statistik hat heute kein Leser; `DR1-13` ergänzt, was es braucht. `visible_seq` ist gleich der Sequenz des Schnitts, `erased_through_seq` und `boot_epoch` nutzt niemand.
- `ENOSPC` bleibt `Io` statt `ReadOnlyDegraded`: Daran erkennen die Aufrufer, dass sie die Platzreserve freigeben müssen.
- Temp-Name `.MANIFEST.{pid}.{n}.tmp` über den vorhandenen Helfer. Ein fester Name je Generation blockierte nach einem liegengebliebenen Rest jede weitere Veröffentlichung.
- Digest und Beleg entstehen im Schreiber, statt dass der Aufrufer einen Digest übergibt.
- Ein `MANIFEST` ohne Verschlüsselungsbit ist ein Fehler, wenn ein Schlüssel vorliegt. Sonst schaltete das Löschen des Bits den MAC ab.
- Der Collection-Name braucht keine eigene Hash-Zeile: Das Öffnen liest ohnehin alle Collections.

### `B-593` — Löschfrist im Store (`DR1-13`)

- **Stempel:** `MANIFEST` v3 führt je SSTable `oldest_tombstone_unix_ms` (kein Formatschritt). Gestempelt wird, was Älteres verdeckt: Grabstein, mehrere Fassungen oder ein Schlüssel, den eine ältere Tabelle laut Bloom-Filter enthalten kann. Der Stempel ist das Alter der ältesten MemTable (`compaction/deadline.rs`).
- **Ablauf:** Takt `lsm/flush.rs::run_deadline_loop` (Abstand `compaction.check_interval`) flusht eine MemTable nach der halben Frist, auch ohne Schreibvorgang; die Verdichtung fasst ab der ältesten bis zur jüngsten gestempelten Tabelle zusammen (`compaction/selection.rs::select_expired`). Überfälliges aus der Zeit vor dem Start verdichtet `run_loop` sofort.
- **Uhr:** `DeadlineClock` läuft nie zurück; der höchste Stand steht in `clock_hwm_unix_ms`, beim Öffnen und alle 1/24 der Frist neu. Grenzen: ohne laufenden Prozess keine Zusage, ausgeschaltete Zeit zählt ohne RTC nicht (`INV-CLOCK-1` nur teilweise), ein Absturz verliert höchstens 1/24 der Frist.
- **Aufschub:** Ein Lese-Snapshot unter der Ablösung schiebt die Verdichtung auf. Der Fristlauf meldet dann `Conflict`. Beide Fassungen nach einem `MergeOperator`-Fehler hält nur die erste Verdichtung (siehe unten, „Kein Erfolg mit Rest“).
- **Schnittstellen (additiv):** `CompactionConfig::tombstone_deadline` (Vorgabe 168 h), `LsmStorage::run_deadline_maintenance`.
- **Kosten:** Reine Neuzugänge bleiben ungestempelt. Mit Ablösungen höchstens einmal je Frist der ganze Bestand. Nicht gemessen (`AB-5`).
- **Patches `fade-1`** sind eingearbeitet. `fade-2b` (`Purged` schreibt nur betroffene Tabellen um) bleibt offen, gehört zu `B-535`/`AB-5`.
- **Kurzlebige Prozesse:** `close` verdichtet Überfälliges, bevor es die Hintergrundarbeit abbricht; das kann das Schließen um eine Verdichtung verlängern.
- **Belege:** `tests/core/loeschfrist.rs` (6), `compaction/tests/tombstone_deadline.rs`, `tests/fault/loeschkette_reste.rs::frist_entfernt_geloeschte_manifeste_ohne_erase`.

### `B-542` — Miri-Markierung für fremde Testmodule (P0-Rest)

**Befund.** Eigene Module (`sstable`, `compaction`, `memtable`, `io_seam`) sind markiert, die drei `miri_`-Tests laufen grün. `--lib` hängt weiter an Tests mit `TempDir`/`LsmStorage` unter `src/lsm/**`, `wal`, `manifest`, `txn`, `erasure`, die echtes `fsync` brauchen.

**Ziel.** `cargo +nightly miri test -p contextra-store --lib` terminiert unter 3 Minuten je Backend (Stacked und Tree Borrows); die Dauer ist gemessen und im Backlog notiert.

**Umsetzung.**
1. Betroffene Tests mit `#[cfg_attr(miri, ignore = "requires OS fsync")]` versehen — Wortlaut wie im Bestand (`io_seam/real_fs.rs:326`, `compaction/tests/basic.rs:25`; die dort zitierte Altkennung ist im Register nicht mehr definiert und wird nicht fortgeschrieben) — ausschließlich dort, wo ein echtes Dateisystem gebraucht wird. Kriterium: Der Test konstruiert `TempDir` oder `LsmStorage`.
2. Tests, die nur Reinlogik prüfen, **nicht** markieren; sie sind der eigentliche Nutzen von Miri.
3. Dauer beider Backends messen (`MIRIFLAGS="-Zmiri-tree-borrows"` bzw. ohne) und das Ergebnis in `B-542` eintragen; bei > 3 min die teuersten Tests einzeln ausweisen statt pauschal zu ignorieren.

**Abnahme.** Beide Backends terminieren < 3 min; die Zahl der markierten Tests und die gemessene Dauer stehen im Backlog. Kein `#[ignore]` ohne Begründungstext.

**Fallstricke.** `#[ignore]` ohne `cfg_attr(miri, ...)` schaltet den Test auch im Normallauf ab — das wäre ein Testverlust, kein Miri-Fix.

### `B-546` — `SstableReader` an echtes `O_DIRECT` (beendet Double Buffering)

**Befund.** `BlockSource` (`sstable/reader.rs:239`) kennt genau zwei Varianten: `Mapped { bytes, map }` (echtes FS, ganze Datei gemappt) und `File(Arc<dyn VfsFile>)` (gepuffertes `read_at`). `BlockSource::open` (Z. 247–264) wählt zwischen beiden; `open_direct_readonly` (`contextra-sys/src/direct_io.rs:160`) hat workspace-weit **0** Prod-Aufrufer. Jeder Blocklesevorgang läuft damit entweder über `mmap` (gegen `D-196`) oder doppelt gepuffert (Page-Cache **und** `BlockCache`). `-sys` stellt bereits alles Nötige bereit: `AlignedBuffer` (Z. 20), `pread_aligned` (Z. 188), `round_up_align` (Z. 146), `fadvise_dontneed` (Z. 216), `fadvise_random` (Z. 242), `pwritev2_dontcache` (Z. 365).

**Ziel.** Versiegelte SSTables lesen 4-KiB-aligned über `O_DIRECT`; der `BlockCache` ist der einzige Puffer. Streaming/Compaction nutzt `RWF_DONTCACHE`. Der Top-`3·k`-Rerank holt seine Blöcke als QD4-Stapel.

**Umsetzung.**
1. **Dritte Variante** `BlockSource::Direct { file: Arc<File>, len: u64 }` einführen und in `BlockSource::open` **vor** dem `mmap`-Zweig versuchen; `use_mmap` bleibt nur als expliziter Notschalter (`D-196`, `B-501`). Rückfall auf `File(..)`, wenn `open_direct_readonly` `EINVAL` liefert (Dateisystem ohne `O_DIRECT`, etwa `tmpfs` — in Tests der Normalfall).
2. **Ausrichtung** in `read_block_from` (Z. 812): Blockgrenzen sind **nicht** 4-KiB-aligned. Für `Direct` auf `floor(offset / 4096) * 4096` lesen, `round_up_align(len + offset % 4096)` Bytes holen und den Ausschnitt zurückgeben. Der zusätzliche Rand ist der Preis für `O_DIRECT`; er landet im `BlockCache`, nicht doppelt im Page-Cache.
3. **QD4-Prefetch:** `SstableReader::get_blocks_sync(&self, ranges: &[(u64, u64)], out: &mut [Option<Bytes>])` ergänzen, das Cache-Treffer sofort füllt und höchstens 4 offene `pread_aligned`-Anforderungen hält. Aufrufer ist der Rerank-Pfad; `out` kommt vom Aufrufer (0 Allocs).
4. **`fadvise`:** Nach dem Versiegeln einer Datei `fadvise_dontneed` über den geschriebenen Bereich; beim Öffnen einer `Direct`-Quelle `fadvise_random` entfällt (ohne Page-Cache wirkungslos).
5. **Profilkopplung:** Auf `Micro`/`Edge` bleibt der QD4-Stapel abschaltbar (eMMC ist halbduplex, `EXP-3`/`M5`).

**Roter Test zuerst.** `sstable_direct_io_hat_keinen_page_cache_zuwachs`: Datei schreiben, versiegeln, `fadvise_dontneed`, 200 Punktlesevorgänge, danach `cgroup v2 memory.stat file` prüfen (Schranke `2 · LOG_SEGMENT_BYTES + 16 MiB`, `rt08`). Vor der Änderung rot, da der Page-Cache mitwächst.

**Abnahme.** `M5`/`EXP-3` entscheidet die Beibehaltung: Liegt `O_DIRECT` im Kalt-p99 über `1,3×` von `pread + RWF_DONTCACHE` auf NVMe **und** eMMC, schaltet der Lesepfad formatneutral auf `BufferedNoCache` (`D-209`, §6.8 des Entwurfs). Warm-Punktlesen `≤ 0,8 µs` (`Standard`). Kein `mmap` im Standardpfad.

**Fallstricke.** Gepuffertes und direktes I/O nie gleichzeitig auf derselben Datei (`open(2)`): Erst nach `fsync` + `fadvise(DONTNEED)` + Schließen des Writer-FDs auf `Direct` wechseln. `tmpfs` kann kein `O_DIRECT` — der Rückfall muss lautlos funktionieren, sonst fallen alle Tests mit `TempDir` aus. Die bestehenden Messzahlen (`o_direct_point_read_4k` 103 µs vs. `buffered_fadvise_point_read_4k` 1,03 µs) sind **warm** erhoben und belegen nichts für diese Entscheidung.

### `B-549` — Leihender Scan ohne `Vec<KvPair>`

**Befund (präzisiert).** Der `SstableCursor` ist bereits weitgehend zero-copy: `next_with` (`sstable/cursor.rs:114`) reicht `&Bytes` + `EntryRef { key: Range, value: Range }` an den Aufrufer, `next_raw` (Z. 100) erzeugt nur `Bytes::slice` (zwei atomare Operationen, kein Memcpy). Auch der k-Wege-Merge ist schon synchron und leihfähig: `MergeScan::new` (`lsm/merge.rs:164`) und `next_version` (Z. 197) sind beide **nicht** `async`, und `Source::Sst` besitzt seinen `SstableCursor<Arc<SstableReader>>` (Z. 76). Die Allokation entsteht erst in der Hülle: `merge_visible` (`lsm/scan.rs:115`) sammelt in `ScanPage::entries: Vec<(Bytes, Bytes)>` (Z. 54) und `scan_prefix_blocks` (`lsm/ops/read.rs:266`) paginiert in `SCAN_BLOCK_SIZE = 2_048`-Blöcken (`read.rs:264`) über einen `Option<Bytes>`-Fortsetzungsschlüssel. Die Aufgabe ist daher **kein Neubau eines Cursors**, sondern das Durchreichen des vorhandenen Merge-Iterators.

**Ziel.** Range-Scan `≤ 80 µs` bei 0 Heap-Allocs im Heißpfad (`redb` zero-copy liegt bei 80 µs, Contextra heute bei 119 µs, `P15`), ohne 100k-Sammelgrenze.

**Umsetzung.**
1. **Besitzende Bereichsgrenzen:** `MergeScan<'a>` trägt `range: KeyRange<'a>` (`merge.rs:156`). Für eine herausreichbare API die Grenzen als `Bytes` besitzen (`OwnedKeyRange { start: Bound<Bytes>, end: Bound<Bytes> }`), sonst entsteht ein Selbstbezug zwischen Cursor und Bereich. Das ist die einzige strukturelle Änderung an `MergeScan`.
2. **Hülle** `pub(crate) struct BorrowingScan` in `lsm/scan.rs`, die die vorab gezogenen `Arc`-Handles (Memtables, SSTables — `merge_visible` zieht sie bereits unter kurzen Leseschlössern, Z. 158–176) **besitzt** und `advance(&mut self) -> Result<Option<(&[u8], &[u8])>>` sowie `seek(&mut self, target: &[u8]) -> Result<()>` anbietet. Die Signatur ist identisch zum Zielport `KvCursor` (`D-207` §3.2), damit Format 9 sie unverändert übernimmt.
3. **Async-Grenze:** `merge_visible` bleibt für bestehende Aufrufer erhalten; neu ist ein synchroner Einstieg, der die Handles zieht (einziger `.await`) und danach rein synchron iteriert. Der kooperative Abbruch über `tokio::task::consume_budget().await` alle `KEYS_PER_BUDGET = 128` Schritte (`scan.rs:18`) entfällt im synchronen Pfad und wird durch das `stop`-Prädikat ersetzt (Prüfung alle 64 Schritte, wie der Zielport es vorsieht).
4. **Gate-Prüfung** bleibt je Zugriff live über `erasure.gate_ref()` (`scan.rs:124`) — nicht in den Cursor einfrieren (`INV-DELETE-2`, `D-209`).
5. Prefix-Kompression mit `restart_interval = 16` nur, falls `M3` sie fordert; das Blockformat ist Format 8 und wird **nicht** geändert (`B-537` löst es ab).

**Roter Test zuerst.** `scan_10k_ohne_allokation`: 10.000 Schlüssel scannen und über `contextra_sys::CountingAlloc` (`AllocSnapshot { live, peak, allocs }`) 0 Allokationen nach dem Aufbau des Cursors nachweisen. Vor der Änderung rot (`Vec` + `Bytes::slice` je Eintrag).

**Abnahme.** `redb_comparative_bench` `range_scan` `≤ 1,0× redb` (`≤ 80 µs`) unter Swap-freien Bedingungen (`B-1071`: `MemorySwapMax=0`, `n ≥ 10`); `CountingAlloc` 0 Allocs; Ergebnisgleichheit gegen `merge_visible` über `10⁶` Operationen mit festem Seed (Differenztest).

**Fallstricke.** Die alte Messung `competitive_kv` ist `INVALID` (8.589 Swap-Seiten) und darf nicht als Vergleich dienen. Den `ScanPage`-Pfad nicht entfernen, solange Aufrufer ihn nutzen (`D-194`: ergänzen → umstellen → entfernen). Kein `async` im neuen Cursor.

### `B-547` — Kaltstart Crash-Open `≤ 500 ms` bei 10k Frames

**Befund.** `replay_segment_streaming` (`wal/mfw5.rs:1199`) ist bereits streamend und synchron: Es nimmt ein `on_batch: FnMut(DurableBatch) -> Result<()>`. Die Kosten liegen nicht im Dekodieren, sondern im Callback: `Engine::open` reicht den vollen `EngineApplier` durch (Tokenisierung, Index-Insert je Frame) → gemessen 2.758 ms für 10.002 Frames ≈ 245 µs/Frame (`P04`). Zusätzlich begrenzt nichts die WAL-Länge; das vorgenullte 22-MiB-Segment bleibt bis `close` bestehen.

**Ziel.** Crash-Open `≤ 500 ms` (`Standard`) bei 10k Frames, Clean-Open `≤ 50 ms`, bei strikt sequenzieller `CommitSeq`-Apply-Reihenfolge.

**Umsetzung (zwei Crates, `D-194`-Vertrag — Store-Anteil hier, Engine-Anteil in `contextra-engine`).**
1. **Store:** profilabhängiges `WAL_CHECKPOINT_MAX_FRAMES` (`Micro 1_000`, `Edge 2_000`, `Standard 4_000`) begrenzt den Replay-Tail; der Checkpoint-Takt läuft auf dem Wartungspfad, nicht im Commit.
2. **Store:** `INSTANT_REPLAY_FRAME_LIMIT = 2_000` — bis dahin sofort im Öffnungsthread, darüber Batch-Pipeline.
3. **Store:** Batch-Schnittstelle `REPLAY_BATCH_FRAMES = 256`: `replay_segment_streaming` liefert Batches statt Einzelframes an den Aufrufer; Dekodierung und Prüfsummen laufen parallel, **Apply bleibt sequenziell** nach `CommitSeq`.
4. **Engine:** Analyse/Quantisierung (Tokenisierung, SQ8) je Batch über `rayon` vorberechnen, danach sequenziell einspielen. Die Parallelität liegt in der Vorbereitung, nie in der Reihenfolge.
5. `open_report.frames_replayed` (`lsm/recovery.rs:882`) um `batches_replayed` und die reine Dekodierzeit erweitern, damit die Messung Dekodieren von Anwenden trennt.

**Roter Test zuerst.** `crash_open_10k_frames_unter_500ms`: 10.002 Frames erzeugen, hart abbrechen, öffnen, Dauer messen. Vor der Änderung rot (2.758 ms).

**Abnahme.** `r1_measure` Crash-Open `≤ 500 ms` bei 10k Frames und Kaltcache; Clean-Open Kern `≤ 15 ms` / Produkt `≤ 50 ms`; keine Umordnung (Differenztest gegen sequenziellen Replay, fester Seed).

**Fallstricke.** `rayon` innerhalb einer Tokio-Aufgabe ist der bekannte Interferenzfall (`P14`, `B-50b`): Die Vorbereitung gehört auf den `ComputePool`, nicht auf den Executor (`D-198`). Apply niemals parallelisieren — die `CommitSeq`-Ordnung ist die Korrektheitsgrundlage.

### `B-528` — Absturz-Testrahmen (Stufe S0, für beide Wege)

**Befund.** `contextra-testkit` bringt bereits `CrashVfs` (flüchtig/durabel, `sync_dir`, `write_atomic`), `CrashPolicy::{DropUnsynced, TornTail, PartialNamespace, KeepAll, BitFlip, ReorderSectors}`, `AckLog`, `SimClock` und `tests/fault_fs.rs` mit (`B-901`, Commit `7a1203b58`). Es fehlt der Läufer, der daraus ein Gate macht.

**Ziel.** Ein LazyFS-Läufer mit Bestätigungsprotokoll (`M2`) und ein `FaultFs`-Sektor-/Reihenfolgemodell, zuerst gegen den **heutigen** Kern. Byte-Enumeration über den Superblock nur bei Neubau.

**Umsetzung.**
1. LazyFS-Läufer: ≥ 300 Zyklen, ≥ 3.500 quittierte Writes; jede Quittung aus dem `AckLog` muss nach dem Neustart wiederauffindbar sein, sonst Testabbruch mit der verlorenen `CommitSeq`.
2. `dm-log-writes` mit `--check fua` ergänzen (prüft, dass Barrieren wirklich beim Gerät ankommen).
3. Sektor-/Reihenfolgemodell: 512-B-Shorn-Writes und Multi-Sektor-Umordnung über die vorhandene `CrashPolicy::ReorderSectors` fahren.
4. **Positivkontrolle:** Das Gate einmal absichtlich rot zeigen (`R-12`) — eine künstlich verschluckte Quittung muss es finden.

**Abnahme.** `M2`: 0 verlorene und 0 halbe Commits, 0 geöffnete Inkonsistenzen; Positivkontrolle dokumentiert.

**Fallstricke.** Kein Parallel-Framework neben `CrashVfs`/`AckLog`/`SimClock` aufbauen — darauf aufsetzen. Läufe auf `tmpfs` sind wertlos (`require_real_fsync_in`, `B-1071`).

### `B-55c` — Löschpfad und I/O-Fehler härten (Befund-Korrekturen der Abnahme)

**Befund (am Code belegt, Deep-Research-Audit, Stand `b8a03fcca`).**
1. `erasure/mod.rs:297` `quarantine_first_seen` liegt nur im RAM und nutzt `clock.now_unix_nanos()` (Z. 1922, 1942); die Frist startet nach Neustart neu.
2. `erasure/mod.rs:1877–1912` `discard_quarantine` loggt einen `sync_dir`-Fehler nur (`tracing::warn!`) und meldet `Ok`; `scan_and_prune_quarantine` (Z. 1915–1957) ruft nach `remove_file` kein `sync_dir` auf.
3. `io_seam/real_fs.rs:96–104` `write_atomic_with` und `io_seam.rs:85–93` `copy_durable_blocking` geben nach erfolgreichem `rename` einen `sync_dir`-Fehler undifferenziert zurück (Aufrufer kann „Datei ersetzt, Namensdauer unbekannt“ nicht erkennen).
4. `erasure/pending.rs:308–337`: Nach `retry_limit` wird nur geloggt, `notify_one()` feuert unbegrenzt ohne Backoff weiter.
5. `lsm/recovery.rs:117–119` `remove_stale_wal_segments`: `sync_dir`-Fehler nur `warn!`, kein Zähler im `OpenReport`.
6. `io_seam/append_file.rs:120–126` `rollback_error` und `:110–118` `truncate_durable` vergiften den Dateideskriptor nur bei Fehlschlag von `set_len`/`sync_data`; nach einem `EIO` kann ein später erfolgreiches `sync_data` Schreibfehler verdecken (fsyncgate).
7. `lsm/recovery.rs:306–309`: Eltern-`sync_dir` existiert, aber nicht für von `create_dir_all` neu angelegte Zwischenverzeichnisse; bei relativen Pfaden ist `parent()` `Some("")` statt `"."`.

**Ziel.** Kein Erfolg vor Dauerhaftigkeit: Fehler beim Namenssync sind sichtbar (Zähler, Fehlerklasse), Fristen überleben den Neustart, Retries haben Backoff und Obergrenze.

**Umsetzung.** (1) Quarantäne-Erstzeitpunkt dauerhaft ablegen (BootClock-fähig) oder konservativ beim Start neu setzen und dokumentieren. (2) `sync_dir` nach `remove_file` und Fehler fail-closed (`Quarantäne bleibt`, Zähler). (3) Eigene Ergebnisklasse „ersetzt, Sync offen“. (4) Exponentielles Backoff, Obergrenze. (5) Zähler im `OpenReport` (nur Ende anhängen). (6) Deskriptor nach `EIO` sofort vergiften. (7) Zwischenverzeichnisse bis zur Wurzel syncen, `parent_dir` normalisieren.

**Stand 2026-12-20 (nach `ead344c7c`).** Erledigt: alle 7 Punkte (`quarantine_first_seen` konservativ beim Start neu gesetzt + dokumentiert/getestet, `discard_quarantine` & `scan_and_prune_quarantine` `sync_dir` fail-closed, `ReplacedSyncOpen` in `real_fs`, `io_seam`, `SstableBuilder::finish` & `Manifest::rollover`, `PendingDelete` exponentielles Backoff + Lost-Wakeup behoben, `OpenReport::sync_dir_failed_total` inkl. Startup-Cleanup & `orphan_stages`, `io_seam::parent_dir`/Zwischenverzeichnisse, fsyncgate in `append_file.rs`, `sync_dir` im Compaction-Fallback, `wal_anchor`-Update im leeren `flush_inner`-Zweig, `tmpfs`/`overlayfs`/`virtiofs`-Klassen). **Offen für den nächsten Implementierer:**
**Stand 2026-12-22 (F-04, Strang Löschen):** Worker-Start (`B-55d`) und `is_replaced_sync_open` (Aufrufer in `lsm/ops/{compaction,cutover}.rs`) waren schon erledigt. `seal()`/`quarantine_has_blockers` halten die Uhr-Sperre nicht mehr über I/O, das Quarantänealter liegt dauerhaft in `quarantine.seen` (monotone Laufzeit oder Wanduhr-Differenz, überlebt Neustarts), `retry_until_drained` meldet `Notify` vor der Arbeit an. **Offen:**
1. Erledigt mit `B-556`: Das Stoppsignal des Aufräum-Arbeiters ist ein Pegel (`erasure/pending_signal.rs`).
2. Ein Wanduhrsprung nach vorn lässt die Frist früher ablaufen (bewusst, nur per Log gemeldet; kein Zähler im `OpenReport`).

**Roter Test zuerst.** Je Punkt ein `CrashVfs`-Test mit injiziertem `sync_dir`-Fehler (`--features fault-injection`).

**Abnahme.** `cargo test -p contextra-store --features fault-injection --test fault --locked` grün, Zero-Panic-Clippy grün. Nur Format 8, kein Vorgriff auf Format 9; Grundlage der Format-9S-Gegenstücke ist `D-209`.

**Fallstricke.** Punkt 6 prüfen, ob ein Poisonen zusätzliche Fehlerpfade im `CommitHandle` erzeugt. Zahlen des Audits (`N-01`: 77.596 / 311.068 / 1.244.956 Schlüssel je KeyRun, 64 B je Eintrag) gelten für 9S und sind in `B-543` zu übernehmen, nicht hier.

## Windows (`B-771`, Stand 2026-12-25)

- Ursachen im CI-Log: `CrashVfs` ohne Windows-Wurzeln (`contextra-testkit`), Test-Scans über die gesperrten `.dirlock`/`LOCK`, `\` in `tests/fault/loeschkette_reste.rs`, `/proc` in `tests/proc_resource_leaks.rs` (Replay-RSS jetzt nur Linux). Im Store-Code selbst wurde kein Windows-Fehler gefunden.
- Die unter Linux roten Tests (`b599_*`, `p6_ci_aead`, `erase_purges_encrypted_text_segments_…`, `t_enc_1_*`, Engine `matrix_verschluesselt_…`, 9 Fälle in `tests/fault/loeschkette_reste.rs`) sind mit `B-772` behoben und lokal grün. Ursachen: unverdrahteter Generationsstand (`B-599`) und Tests, die auf einem neuen verschlüsselten Store Klartext schrieben (`SEALED_SINCE_GENESIS`, `D-229`).
- **Testbestände (`B-772`):** Wer auf Store-Ebene Klartext in einen verschlüsselten Store schreibt, legt ihn vorher mit `tests/support/bestand.rs::uebernommen` an, und zwar einmal je neuem Verzeichnis, nicht vor jedem `open` (der Helfer zählt sonst als I/O-Operation in Absturzläufen).
- **Gemeinsames `target/`:** Nach Läufen aus anderen Worktrees lieferte Cargo veraltete Artefakte und damit falsche rote Tests; vor einem Gate `git ls-files '*.rs' | xargs touch`.
- Ungeprüft auf Windows: nur `cargo check --target x86_64-pc-windows-gnu`. Erst der nächste CI-Lauf zeigt, ob Absturztests hinter dem `CrashVfs`-Fehler weitere Befunde verdeckt hatten.

## Wissen für Änderungen

**Sperren und Aufräum-Arbeiter (`B-533`, `B-556`).** Neue Sperren sind `RankedMutex`/`RankedRwLock` (`src/lsm/ranked_mutex.rs`) und stehen mit Schachtelung im `LOCK_INVENTORY`; das gemeinsame `Drop` in `Held` nie entfernen, sonst lässt sich die Rangprüfung umgehen. Die Prüfung feuert erst bei der Codeerzeugung (Doctests `--doc`, nicht `check`). `PendingDelete` nimmt erst die Kandidaten, dann den Manifest-Stand, und hält `state` nie über I/O. Ein `PendingSignal::stop` ist endgültig.

**Lesetests an Blockgrenzen.** Der Index nennt je Block den **letzten** Schlüssel; für genau diesen liest `get_at_sync` im Folgeblock weiter (Versionen über Blockgrenzen). Manipulationstests wählen einen Schlüssel im Blockinneren.

**Journal der Löschaufträge (`B-564`, 2026-12-25).** Nur `forget_completed` verwirft beendete Pläne; `complete` verdichtet nicht mehr. Offene und unbestätigte Pläne zählen gemeinsam gegen `max_open_jobs` (64), darüber liefert `accept` `Busy`; die Engine holt dann die Folgeschritte nach. Grenze: 64 Pläne zu je höchstens 1 MiB Schlüsselmustern. Wer den Kern direkt treibt, muss `forget_completed_erasures` aufrufen. Tests `core::erasure_kernel_e2e::{journalverdichtung_behaelt_unbestaetigte_plaene, unbestaetigte_plaene_sind_begrenzt}` (vor dem Fix rot).

**Flackernder Löschtest: behoben 2026-12-25 (`B-593`, `L-4`), Ursache war ein echter Löschrest.** Die Verdichtung beim Öffnen (`run_loop`) und `run_deadline_maintenance` wählten gleichzeitig dieselben Tabellen (instrumentiert gemessen). Verlor die Wartung beim Katalogtausch, meldete sie `Ok`, während die Gewinnerin die alte Datei noch nicht entfernt hatte. Zusätzlich brach `close` eine laufende Fristverdichtung ab; ein kurzlebiger Prozess entfernte den Rest dann bei keinem Aufruf (kein Produktaufrufer von `run_deadline_maintenance`). Behebung: höchstens eine Verdichtung je Engine (`CompactionEngine::single_flight`, Rang 40, gehalten bis die Eingaben entfernt oder vorgemerkt sind), der Fristlauf prüft die Überfälligkeit unter dieser Sperre, `close` holt Überfälliges nach und meldet dessen Fehler. Belege: `tests/fault/loeschkette_reste.rs::{frist_meldet_erfolg_erst_nach_dem_entfernen,frist_ueberlebt_kurzlebigen_prozess}`, beide vor der Behebung rot.
**Kein Erfolg mit Rest: behoben 2026-12-25 (`B-593`, `L-4`/`L-5`).** `run_deadline_maintenance` und `close` melden `Ok` nur, wenn nach einem Abbau keine vorgemerkte Datei stehen bleibt und keine Tabelle eine überfällige Löschung trägt; sonst `ContextraError::Conflict` (gescheitertes `unlink`/`sync_dir`, Sicherungs-Lease, Snapshot unter dem Grabstein). `close` prüft nach dem Ende der Hintergrundaufgaben und gibt die Sperre auch bei `Err` frei. Ein Snapshot, der die Löschung schon sieht, stört nicht. Vorgemerkte Dateien entfernt das nächste Öffnen (`boot_cleanup`); scheitert es, bleiben sie am Platz, denn die Waisen-Inventur verschob sie vorher nach `orphan/`, und der nächste Abbau hielt sie für entfernt. Tests: `tests/fault/loeschkette_reste.rs`, acht neue, davon sechs vor der Behebung rot (Kontrollfälle: Snapshot nach dem Löschen, `MergeOperator`).
Offen: (1) `close` zählt jede vorgemerkte Datei, auch ohne Löschung darin; welche gelöschte Daten hält, ist nicht bekannt. (2) `Drop` ohne `close` holt nichts nach; `contextra mcp` endet bei EOF ohne `close` (nur am Code gelesen). (3) Ein gescheiterter `MergeOperator` behält beide Fassungen nur eine Runde: Die nächste Verdichtung einer einzelnen Tabelle verwirft die ältere (gemessen; kein Löschrest, aber Widerspruch zum Vertrag in `merge_operator.rs`). (4) Ein Segment-Merge parallel zu `run_deadline_maintenance` kann zwischen `MANIFEST` und Vormerken liegen (nur gelesen; `close` wartet ihn ab).

**Katalog-Version (`ACT8`).** `PutManifest` zählt `max(Katalog oder version_floor + 1, Version im Manifest)`: Nach Absturz zwischen WAL-Schnitt und `MANIFEST`-Satz kennt der Replay die Quelle noch, die Zulassung hatte sie schon vergessen.

**Siegel und Datenverzeichnis (`B-571`).** `src/erasure/inventory.rs` hält die Positivliste; eine neue Dateiart muss dort stehen, sonst verweigert jeder Löschlauf das Siegel (`ErasureError::Io` mit Dateinamen). Auch Reste in `staging/` verweigern es, ein laufender Merge macht den Versuch also wiederholbar. Einen eigenen Katalog-Zeugen gibt es nicht: Der WAL-Schnitt vergisst die Quellen und entfernt alte Stände.

**Vektorschlüssel (`B-545`).** `t:{t}:c:{c}:g:{g}:v:{slot_be32}`, immer mit dem Datensatz gelöscht. Vektoren, die vor diesem Schnitt schon aus dem WAL verdichtet waren, stehen nur in `CSG2`; der Leser liefert `None`, die Engine braucht den Rückfall (`B-717`). Bis `B-537` liegen neue Vektoren doppelt auf der Platte.

**Block-Cache (`D-196` Nr. 1).** Verschlüsselte Blöcke liegen als Chiffrat im Cache, jeder Treffer entschlüsselt neu. Die Kosten je Treffer sind noch nicht gemessen.

Alles Folgende beschreibt den **alten Kern** (Format 8) und entfällt mit `B-537`.

**Stromausfall-Gate (`D-183`)**

- Jede Änderung an WAL oder Recovery: `p6_ci_*`, vor einer Freigabe zusätzlich `p6_full_*`, je Variante einzeln (`-- --ignored p6_full_single_op`). Laufzeit 1 bis 3 Minuten, `aead` rund 10 Minuten wegen der Schlüsselableitung je Öffnen.

**Platzreserve (`D-98`, `D-176`)**

- `LsmConfig::erase_reserve_bytes` ist Default `0` (aus). Nur `ContextraBuilder::with_erase_reserve(true)` schaltet 128 MiB ein; die CLI (`commands.rs`, `mcp.rs`) tut das. Neue Einstiegspunkte des Produkt-Binarys müssen es ebenfalls aufrufen. Tests setzen kleine Werte (`wal_reserve.rs`: 4 KiB).
- Der Writer-Aktor sichert den Platz **vor** `admit_request` (`ensure_wal_space`): So gibt es bei ENOSPC nichts zurückzurollen und die Absage `Rejected(ReadOnlyDegraded)` ist wahr. Nicht hinter die Zulassung verschieben.
- `prepare_segment_rotation` behält ein vorgefülltes Segment ohne Header bei. Sonst bliebe ein unbeschriebenes, nicht letztes Segment zurück, das die Recovery als Korruption wertet.
- `RESERVE` wird über `AppendFile` geschrieben (`D-109`: kein `sync_all` außerhalb `contextra-sys`). Flush-/Compaction-ENOSPC und WAL-ENOSPC geben sie frei; `run_space_recovery` legt sie vor dem Aufheben von `ReadOnlyDegraded` neu an.
- Bekannte Grenze: ENOSPC beim Überschreiben bereits belegter Blöcke (Copy-on-Write-Dateisysteme) vergiftet weiter (`Poisoned`, ehrlich dokumentiert).
- **Ungeprüft:** echte volle Platte (Tests simulieren über `CrashVfs` und einen Wrapper), Windows/macOS, `E2E-0`…`E2E-3` mit eingeschalteter Reserve (gehört zu `B-33`).

**Quellendatensatz und versiegelte SST-Metadaten (`D-158`, `D-175`)**

- **Format 7 → 8:** Katalog-Snapshot `ACT6` → `ACT7` (je Quelle Zustand `Active | Retired | Purged`, Generation, Slots); SST-Index und Bloom bei aktiver Verschlüsselung in `CSB1`-Hülle (`BlobClass::SstIndex`/`SstBloom`, Trailer bleibt V5); Text-Codec `format8` (`B-03`). Format-7-Bestände werden mit `UnsupportedStoreVersion` abgelehnt. Format 8 wird nicht mehr geändert; es folgt Format 9.
- **API:** `LsmStorage::source_record` und `mark_source_purged` (`crates/contextra-store/src/lsm/engine.rs`). Der Zustand wird beim WAL-Replay aus `PutManifest`/`KvDelete` neu aufgebaut; `Retired` behält die Slots. `erase` in `contextra-engine` nutzt beides (`6d0283b73`).
- **Grenze:** `source_record` kennt nur die Slots einer Generation. Nach `compact_collection` fehlen die der alten, deren Datensätze aber auf der Platte bleiben (`D-197`).
- **Fail-safe-Grenze:** `Purged` wird erst mit dem nächsten Snapshot dauerhaft; nach einem Absturz davor erscheint die Quelle wieder als `Retired` (erneutes `erase` ist idempotent). Eine WAL-feste Markierung bräuchte ein neues `WalOp` in `contextra-ports` (Haltepunkt).
- **Fixtures:** Die SST-Dateischlüssel werden aus dem **Dateinamen** abgeleitet. `sst_mfsx_v5_sealed.sst` muss beim Lesen unter genau diesem Namen liegen. Neue Golden-Fixtures brauchen eine Zeile in `tests/fixtures/golden/CHECKSUMS.blake3` (sortiert nach Name).
- **Ungeprüft:** Messung der Auswirkung auf Bereichs-Pruning/Bloom-Pfad (Index und Bloom werden einmal beim `open` entschlüsselt); Nebenläufigkeitstests 20× wiederholt; Windows.

- 2026-12-18 `scale-100k` Erase: Ersatz-SSTable-Name wuchs je Purge um `.erase.NNNNNN.sst` bis `ENAMETOOLONG` (Fehlertext war durch `From<ErasureError>` verloren und trägt jetzt die Ursache). `erase_replacement_name` hält den Namen beschränkt, Kollision per `io.exists`. Verifiziert: scale-100k 2000 Docs inkl. Erase/Reopen; 10000/30000 ungemessen.

### Übergabe aus `contextra-types` (`c49b6d543`, Zuständigkeit ST-A/`B-547`)

- **Verifiziert (2026-12-20):** `segments::reserve_tests` (2/2 grün) und `tests/core/tmpfs_klasse.rs` (2/2 grün). Offen: profilabhängige Auswahl im Builder (`contextra`, kein Profilfeld) und in `lsm/recovery.rs` (`reserve.bytes() == 0`-Fallback nutzt weiter den Standardwert); Abweichungen der Konstanten an ST-A melden.

### Löschkern: Ergebnisse aus den Befunden L-01 bis L-14 (Stand 2026-12-22)

- **L-01, L-02:** `seal` schreibt `Sealed` nur noch mit erreichtem `purged`, sonst bleibt der Auftrag in `Verifying` und wiederholbar; alte Journale mit `Sealed` ohne `purged` werden ebenso gelesen. `Requested` ohne `Planned` belegt nach dem Öffnen keinen Platz mehr. `run_pending_delete_worker` verliert kein Stoppsignal, eine Lease wird mit Backoff abgewartet. Tests: `src/erasure/mod.rs::unfinished_tests`, `pending.rs::lease_wird_abgewartet_statt_selbst_geweckt`.
- **L-05:** `src/lsm/ops/cutover.rs` meldet bei offenem Löschauftrag `Overloaded { retry_after_ms: 250 }`.
- **L-08:** `forget_completed` entfernt den Plan aus dem Journal (seit `B-558` ohne `Summary`-Satz). Neu auf `LsmStorage`: `completed_erasures`, `forget_completed_erasures`, `erasure_outstanding_files`. Rest: `B-554`.
- **`DR1-10`, `B-55c`:** `sync_dir`-Fehler in `scan_and_prune_quarantine` und `discard_quarantine` sind `ErasureError::IoStage { stage: QuarantineSyncDir, os_errno }` ohne Pfad. Die Frist bleibt beim dauerhaften Alter; eine rein monotone Frist streicht `docs/SPEC-IMPL-DR1.md` §1.3.
- Zwei Tests waren selbst falsch: `scope_contains_entspricht_key_scope_contains` erzeugte Regeln, die `KeyScope::new` als `ScopeAmbiguous` ablehnt; `absturz_beim_schreiben_der_zeitdatei` nutzte nach dem dauerhaften `fail_sync` dasselbe Dateisystem weiter.
- Übrige L-Punkte: `contextra-engine`.

## Dauerhaftigkeit im WAL-Pfad (`DR1-02`, 2026-12-22)

- **Öffnen härtet das letzte beschriebene WAL-Segment**, bevor Replay oder Writer darauf aufbauen (`lsm/recovery.rs::harden_last_segment`). Nach gescheitertem `fsync` meldet Linux die Seiten als sauber; ein erneutes `fsync` genügt nicht. Geschrieben werden die geprüften Bytes in eine Temp-Datei, dann `fsync`, `rename`, `sync_dir`. Bei `ENOSPC` an Ort und Stelle mit `fsync` nach Header und jedem Frame (langsam, aber absturzsicher; ein einziges `fsync` am Ende war im Sektor-Modell rot). Folge: Ein scheiternder `sync_dir` bricht das Öffnen ab.
- **Nach Poison folgt kein `fsync`** (Segmentwechsel wartet Vornullung und Pre-Warming ab). Beide halten die Verzeichnissperre (`StoreSpawner::spawn_blocking`).
- **Nur `io_seam/env.rs` erzeugt Systemuhr und Entropie** (ST-15 verschärft). `Mfw5SegmentReader::open` und `replay_segment_streaming` nehmen `&StoreEnv`.
- **`B-550` erledigt (`551a70a93`):** `MANIFEST` und Löschjournal werden beim Öffnen wie das WAL neu geschrieben (`io_seam.rs::DurableRewrite`, `harden_frames`). Ein neues angehängtes Format braucht denselben Schritt. Testfolge: Die ersten Syncs unter dem Datenverzeichnis gehören beim Öffnen jetzt zum `MANIFEST`.
- **`B-551` und `B-587` erledigt (`MFW5` Version 2, `D-183` Nr. 8 bis 10):** Der Frame-Kopf nennt `durable_to`, gebunden an Segment und Offset (`src/wal/mfw5.rs`, Moduldoku). Was außerhalb eines Segments feststeht, übergibt der Aufrufer als `SegmentFacts`. Der Aktor rückt `durable_to` nur nach geglücktem `fsync` vor. Wer den Frame-Aufbau ändert, passt `frame_ends` in `crash_prefix_enumeration.rs` und die Golden-Fixtures an. Belege: `src/wal/mfw5/damage_tests.rs`, `tests/fault/wal_groups.rs`.

## Übergabe Format-8-Fehlerbehebung (2026-12-20, lokal auf `main`, nicht gepusht)

**Erledigte Commits (jeweils mit rotem Test vor dem Fix, nur `crates/contextra-store/`):**
- `a0cc800cf` (`B-514`): fsyncgate (`AppendFile::truncate_durable` prüft/setzt `poisoned`, `ErrorKind::WriteZero` → `IoFault::WriteZero` mit sofortigem Poison), `Manifest::append_batch` vergiftet bei allen Nicht-`NoSpace`-`IoFault`-Fehlern, `LsmStorage::{health,ensure_open,close_once}` prüfen `manifest.is_poisoned()`. (Clippy-Nachzug `9b8e56027`.)
- `ead344c7c` (`B-55c`): Lost-Wakeup in `PendingDelete`, `sync_dir` nach Startup-Cleanup / `orphan_stages` / Compaction-Fallback, `ReplacedSyncOpen` + `parent_dir` in `SstableBuilder::finish` & `Manifest::rollover`, `wal_anchor`-Update im leeren `flush_inner`-Zweig.
- `9b94d7ec8` (`B-511`): `segment_merge::commit_window` erhält `CSG2`-Segment bei Manifest-Poison (`was_poisoned`-Guard), `FlushCommit::run` bildet `keep_artifacts` erst nach dem Commit aus dem durablen Manifest, alle SSTable-Namensgeneratoren (`flush_inner`, `CompactionEngine::generate_sst_path_excluding`, `erase_compact_tick`, `erase_wal_cut_inner`, `stage_collection`) überspringen `pending-delete.list`. (Test-Nachzug `c6e9fadde`: `test_flush_phase3_failure_retains_immutable_memtable_and_data` blockiert `sst-*.sst.tmp.{pid}` statt Zielpfad.)
- `9a5bb4323` (`B-546`, `B-542`): `EINTR`- und Kurzread-Schleife (`pread_aligned_exact`) im `O_DIRECT`-Lesepfad; `#[cfg_attr(miri, ignore = "requires OS tempdir/read_dir")]` auf `engine/memory_only.rs::test_in_memory_store_zero_disk_io`.
- `d3123e201`: `cargo fmt -p contextra-store`.

**Grüne Gates (sequenziell mit `TMPDIR="$PWD/target/tmp" CARGO_BUILD_JOBS=2 RUST_TEST_THREADS=1`, da `tools/cc/iso.sh` in der Sandbox mangels `systemd-run --user` blockiert war):**
- `cargo fmt --all -- --check`: exit 0
- `docs_consistency.py` (0 Befunde), `check_no_global_faults.py` (0 Verstöße), `erasure_gates.py` (405 Dateien, 0 Verstöße)
- `cargo clippy -p contextra-store --all-targets --locked -- -D warnings`: exit 0
- Zero-Panic `clippy --lib --bins --locked -- -F ...`: exit 0
- `cargo test -p contextra-store --locked --lib`: 310/311 grün, 1 fehlgeschlagen (`test_flush_phase3_failure_retains_immutable_memtable_and_data`, danach in `c6e9fadde` 1/1 grün), 1 ignored
- `cargo test -p contextra-store --locked --features fault-injection --test fault`: 29/29 grün
- `cargo test -p contextra-store --locked --test core`: 408/408 grün (7 ignored)
- `RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --locked --release --test loom_gate`: 3/3 grün *(2 vorbestehende `unused_imports`-Warnings in `src/io_seam.rs:12-13` unter `contextra_loom`)*
- `cargo test -p contextra-arch-tests --locked`: 57/57 grün (1 ignored: `v0_red_d94_kein_u64_max_in_seq_pfad`)

**Offen für die nächsten Implementierer:**
- **Format-8-Grenze (`B-500`):** `CatalogState::encode` schreibt `Purged`-`DocKey` im `ACT7`-Snapshot; `erasure/journal.rs` speichert `KeyPattern::Exact` unverschlüsselt → erst mit Formatbruch (`B-535`).
- **Werkzeuge fehlen (`B-528`):** `lazyfs` und `replay-log` auf diesem Host nicht installiert; echte LazyFS-/`dm-log-writes`-Läufe ungeprüft.
- **Messungen offen:** `B-542` Miri SB/TB `< 180 s` (`bench_verify --suite miri`), `B-546` Hardware-Entscheidung `EXP-3`/`M5`, `B-539` / `B-40` (AB-1…AB-6, `p6_full_*`, 20×-Wiederholung, 1-h-Fuzzer, ASan/TSan über alle 13 Store-Targets, `10 × 100.000` Dokumente, Hardware-WA `EXP-1`/`EXP-2`).
- **Kleine Aufräumreste:** 2 `unused_imports`-Warnings in `src/io_seam.rs:12-13` unter `cfg(contextra_loom)`; `B-55c`-Reste oben.
- **Fremd-Crates:** `KvCursor`-Umstellung (`B-549`); profilabhängiger Builder (`erase_reserve_bytes`) in `contextra`. (`B-55d` Worker-Start in `30d1110f2`/`d814be080` und `B-716` Batch-Replay in `ef5dba60b`/`d814be080` sind in `contextra-engine` umgesetzt.)
- **Hinweis `D-207` §1.5:** Zusätzlich zu den 2 früher geschlossenen `B-511`-Wegen wurden 3 weitere strukturelle Defektmechanismen im Zusammenspiel Manifest/SSTable/`CSG2`/`pending-delete.list` bestätigt und behoben (`9b94d7ec8`). Die Entscheidung Härten vs. Neubau trifft allein `B-539`.

## Übergabe WP-04 (Nachtmessung)

- **WP-04a erledigt:** `e2e_3_kill_during_bulk_ingest` killt erst nach physisch geschriebenem `MFW5_FRAME_SYNC` (Offset 24 einer `wal_*`-Datei). Offen: 5/5-Wiederholung unter Last, nur 1/1 gemessen.
- **WP-04b offen, nachts messen:** `python3 tools/bench/bench_verify.py --only store --suites asan,tsan` (alle 13 Store-Targets). Beim 9-Minuten-Limit ohne Ergebnis abgebrochen. Ein echter Befund wird P0 mit rotem Reproduzierer.
- **Grün gemessen (historischer Stand vor Archivierung `archive/graph-adapt-checkpoint-20261221`):** `registration_gate` (pub_fns 114 von 115), `kernel_ulp_randlaengen`, `r1_measure_smoke`, `ps_speicher_alloc`, `cargo fuzz list`.
- **Lint-Befund behoben:** `tests/core/tmpfs_klasse.rs` ohne `.ok()` (Fehler beim Anlegen des Tempdirs werden gemeldet). Kompilierprobe stand aus: Fremdänderung in `src/lsm/engine.rs:241` (E0107) brach den Build; danach `gate lint` und `cargo test -p contextra-store --test core tmpfs` wiederholen.
- **Übergabe B-R2-2 (Strang B → Strang A):** Für den Engine-Test von `B-55d` fehlt ein Testzugang auf `LsmStorage`, um eine `pending-delete`-Löschung mit injiziertem `sync_dir`-Fehler zu erzeugen und den Fehler wieder aufzuheben (`erasure` ist `pub(super)`, `open_with_applier` verdrahtet `RealFs` fest). Bitte unter `#[cfg(feature = "fault-injection")]` oder per `CrashVfs`-Einstieg bereitstellen.

## Protokoll Principal-Review S-01 / S-05 / S-07 (2026-12-21, lokal im Arbeitsbaum, nicht committet)

**Umgesetzt in `crates/contextra-store/` (strikt disjunkt zu `erasure/pending.rs`, `erasure/purge_segments.rs`, `contextra-engine`, `contextra-vector`, `contextra-types`):**
- **S-01 (`B-511`, Fail-soft, `orphan/`-Inventur):**
  - `FileLedger` (`src/file_ledger.rs`, nur `cfg(any(test, feature = "test-hooks"))`) prüft `INV-MANIFEST-FILES`: nach jedem `Manifest::append_batch` (SSTables vorhanden, `CSG2` gegen `csg2::check_segment_ref`) und vor jedem `StoreIo::remove_file`.
  - Fail-soft für abgeleitete `CSG2`-Segmente in `src/lsm/recovery.rs`: fehlende/defekte Segmente lassen `open()` nicht mehr scheitern, Kette wird bereinigt, `OpenReport::derived_segments_degraded_total` gezählt und `LsmStorage::derived_rebuild_needed()` gesetzt. SSTable/WAL/Manifest bleiben fail-closed.
  - Konservative `orphan/`-Inventur: unbekannte abgeleitete Dateien werden nach `orphan/g{gen:020}-{name}` verschoben (`orphan_derived_quarantined`), in `quarantine_has_blockers()`/`discard_quarantine()` (`src/erasure/mod.rs`) mitgezählt und erst nach zwei weiteren sauberen Öffnungen entfernt (`orphan_derived_deleted`).
  - Portables `sync_dir(staging)` nach Rename in `src/lsm/ops/segment_merge.rs`.
- **S-05 (WAL-Schreibpfad):**
  - Prozessinterne WA-Zähler `IoWriteStats` in `src/io_seam.rs` (`LsmStorage::io_write_stats()`), Kategorien: `wal`, `sst_flush`, `csg2_flush`, `csg2_merge`, `manifest`, `erase`, `journal`, `staging`, `commit_payload_bytes`, `sync_data_total`, `sync_all_total`, `sync_dir_total`, `wal_inline_prezero_total`.
  - Hintergrund-Vornullung ab 50 % Füllung (`maybe_spawn_bg_prezero`, `poll_bg_prezero`) in `src/lsm/actor.rs`.
  - `AdaptiveBatchPolicy` (`D-208 §4.5`) in `src/lsm/actor.rs`: EWMA der Sync-Zeit, `max_delay_us = 300` (Edge/Standard) / `1_500` (Micro), `min_siblings = 2`, `0 µs` für P0 und Einzelschreiber.
- **S-07 (Nebenläufigkeit & Lock-Inventar):**
  - `LOCK_INVENTORY` in `src/lsm/lock_order.rs` (prüft alle 10 Ränge und verbietet `.await`/Datei-I/O unter synchronen Locks).
  - Deterministische Crash-/Reopen-Simulation in `src/lsm/tests/sim_tests.rs` (`current_thread`, `start_paused = true`, `CrashVfs`, `SimClock`, `FileLedger`, Positivkontrolle `R-12`, 10k-Seed-Nachtlauf als `#[ignore]`).

**Verifiziert (grün):**
- `cargo clippy -p contextra-store --lib --locked -- -D warnings` (13,83 s)
- Zero-Panic `clippy --lib --locked -- -F ...` (20,82 s) sowie `--features test-hooks` (13,69 s)
- `cargo test -p contextra-store --locked --lib segment_merge`: **12/12**
- `cargo test -p contextra-store --locked --lib s05_`: **2/2**
- `cargo test -p contextra-store --locked --lib s07_`: **3/3** (1 ignored: 10k-Nachtlauf)

**Offen / Ungeprüft:**
- **Übergabe `contextra-engine` (Annahme `[A]` aus S-01):** `load_records` liest `visible` aus `view.vis` (aus `restore()`); bei `open_report.derived_segments_degraded_total > 0` und bereits gekürzter WAL braucht die Engine einen Nachzug-Pfad aus dem KV-Bestand.
- **S-04:** wird vom parallelen Agenten in `erasure/pending.rs` und `erasure/purge_segments.rs` umgesetzt.
- **Gates/Messungen:** `AB-4` (10 × 100k im Release-Binary), `EXP-1` Blockgeräte-WA (NVMe SMART / eMMC `EXT_CSD`), `AB-2` (ASan/TSan über alle 13 Store-Targets), `s07_deterministic_sim_10k_seeds_nightly`.
- **Git:** Commit steht noch aus (`.git/index.lock` in der Sandbox read-only).

## Übernahme Prüfwelle 2026-12-26 (`wt/prod-store`)

Die Änderungen aus `wt/prod-store` (`a2bdbc532`) wurden in den Hauptarbeitsbaum übernommen (`src/lsm/actor.rs` für `B-565`, `tests/fault/drop_collection_replay.rs` + `tests/fault/main.rs` erweitert um `close`+Reopen-Persistenzprüfung, `tests/core/wal_systematic_crash.rs` auf echtes `CrashVfs` für `B-914`). Die Befunde `B-565` (P0) und `B-566` (P3) stehen oben in der Haupttabelle. Kompilierung, Tests, Clippy und Rot-Proben laufen zentral über den Orchestrator; die Textsegmentkette nach Analyzer-Wechsel bleibt offen.
