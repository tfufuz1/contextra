# Backlog: `contextra-store`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- <filter>`, danach `cargo clippy` nur für dieses Crate (`-p contextra-store`).
- **Änderungen wirken auf:** `engine`, Fassade, `bench`.
- **Neue Kennungen:** `B-500` bis `B-549`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-40` | P1 | Nachweis der Publikation: Soak mit 100.000 Dokumenten, öffnen, `doctor`, zehnmal ohne Befund; Loom-Modell für Merge, Flush und `pending-delete`. | — | `D-182` | Soll |
| `B-511` | P0 | Befund `storebench` 100.000: Manifest referenziert fehlendes `vis-…-s…38705-…-m0009.csg`. Nicht reproduziert: `merge_restart_tests` Variante A (Schließen direkt nach Insert, Merge läuft, 4 Zyklen + Neustart) grün über 20 Seeds (`tools/cc/iso.sh cargo test -p contextra-store --locked --lib -- --ignored merge_restart_tests`, 320 s, 1,7 GiB). Offen: Varianten B (Abbruch im Fenster) und C (CrashVfs zwischen `rename`/`append_batch`/`remove_after_commit`, im Rollover), Ereignisprotokoll im Test-VFS, `verify_manifest_files()`. Ein bestätigter Weg zu diesem Befund ist geschlossen: Der Boot-Drain lief vor `attach_manifest` und löschte referenzierte Segmente und SSTables, wenn `pending-delete.list` ihren Namen enthielt (Tests `b511_boot_drain_*`, vor dem Fix rot). Nicht belegt ist, dass der `storebench`-Befund so entstand. Ein zweiter Weg ist geschlossen: `commit_window` las `pending_names` vor dem `flush_mutex` und konnte einen währenddessen vorgemerkten Namen neu vergeben (Test `b511_commit_window_reads_pending_names_under_flush_mutex`, vor dem Fix rot). | — | `D-182` | Ungeprüft |
| `B-519` | P0 | `scan_readonly` meldet `Ok` mit 0 von 3 Frames nach Bitflip ab Byte 24 (192 Verstöße, Klartext; AEAD ebenfalls rot). `verify-erased` könnte damit ungelesene Frames als gelöscht bezeugen (Gate A-7). Rot auf `main` seit `91b573c01`: `tools/cc/iso.sh cargo test -p contextra-store --locked --lib bitflip_vor_dem_letzten_frame`. Im selben Stand: `clippy -D warnings` rot (`mfw5.rs:2265`), `cargo fmt --check` rot. | — | `D-183` | Verifiziert |
| `B-501` | P1 | Einheitlicher Lesepfad (`D-196`, Teil 1 erledigt & verifiziert: `use_mmap = false` Default, `reject_cow_fs`, `S3FifoCacheBackend` mit `DetMap`/`DetSet`): Rest ist die Anbindung von `O_DIRECT` (4-KiB-aligned) und `POSIX_FADV_DONTNEED` nach Flush/Compaction/`verify-erased` in `SstableReader`/`Csg2Reader`. | `B-201` | `D-196`, `D-201` | Verifiziert |
| `B-512` | P1 | `TxBuffer` (`src/txn/buffer.rs`) und verbliebene SSI-Reste ersatzlos entfernen (`submit_commit` + Dokument-OCC + MVCC als einziger Pfad). | — | `D-201` | Statisch geprüft |
| `B-513` | P1 | `INV-ENOSPC-1`: harte Dateigrößen-Kappe `MAX_FILE_BYTES` (`4 / 16 / 64 MiB`) je Profil beim SSTable-/CSG2-Bau, gekoppelte `erase_reserve_bytes` (`16 / 64 / 192 MiB`) validieren und CoW-FS (`btrfs`/`ZFS`/`FUSE`/`NFS`/`FAT`) in `Micro`/`Edge`/`Regulated` fail-closed ablehnen. | `B-201` | `D-192`, `D-201` | Soll |
| `B-514` | P1 | `recover_from_poison` (`fsyncgate`/`errseq_t`) auf vollständigen Cold-Reload (FDs schließen, RAM verwerfen, `POSIX_FADV_DONTNEED`, volle WAL/Manifest-Recovery) umstellen; `prepare_shutdown` stoppt Compaction/Flush zwingend vor dem finalen WAL-`fdatasync`. | — | `D-199`, `D-201` | Soll |
| `B-515` | P2 | `MFW5` WAL-Segment-Recycling (`wal_segment_epoch: u64` im Prüfsummen-Input, Barriere `create→pre-zero→fsync→sync_dir`), optionales `CRC-32C`-Header-Flag-Bit + End-Prüfsumme (> 4 KiB) sowie `prev_tag`-AEAD-Chaining in `Regulated`. | — | `D-201`, `D-203` | Soll |
| `B-516` | P2 | Profilskalierte k-way-Streaming-Compaction (`16 / 48 / 256 MiB` Peak), gestaffelte WA-Alarmgrenzen (`4 / 6 / 8`) + `max_physical_bytes_per_day` (TBW) und zentraler `MemoryGovernor` auf `BudgetLedger` (`Σ Teilbudgets ≤ 0,88 · max_ram_mb`). | — | `D-192`, `D-201` | Soll |
| `B-517` | P2 | `CSG2`-Textsegmente mit 128-Bit-`analyzer_fingerprint` (BLAKE3), mitpersistierte `MetadataIndex`/`VisTable`-Artefakte gegen $O(N)$-Kaltstart sowie `(boot_epoch, last_kernel_boot_uuid)` im Manifest. | — | `D-202` | Soll |
| `B-518` | P2 | `LockRank`-Hierarchie (`src/lsm/lock_order.rs`) auf alle Workspace-Locks (`R-5`) ausweiten und zweistufiges `verify-erased` (strukturell entschlüsselt + Rohbyte-Pass + Positiv-Kontrolle) implementieren. | `B-300` | `D-203`, `D-204` | Soll |
| `B-43d` | P2 | Segmente auch mit WAL-Rest nutzbar machen: Stand der Segmente wiederherstellen, nur den Rest nachspielen (heute nur bei `artifacts_seq == applied_seq`, `src/manifest/state.rs`). Nur, wenn `B-43a` das Ziel nach `B-43c` verfehlt. | `B-43a`, `B-43c` | `D-184` | Soll |
| `B-50c` | P2 | Test auf einem echten, kleinen, vollen Dateisystem: Lesen und Löschen gehen, danach nimmt der Store wieder Schreibvorgänge an. | — | `D-192` | Soll |
| `B-500` | P2 | Der Katalog behält den `doc_key` auch nach `Purged` (Schutz vor Wiederverwendung, `D-83`). Klären, ob er Rückschlüsse auf die Quelle erlaubt, besonders ohne Verschlüsselung. Falls ja: nur einen Hash behalten. | — | `D-101` | Ungeprüft |
| `B-503` | P2 | D-94-Scanner (`tests/arch`, Teil 2): `u64::MAX` in `src/txn/pins.rs` Zeilen 224, 418, 737, 740, 795, 855 (Produktion) und 926, 933, 1039, 1074, 1102, 1111, 1118, 1121, 1145, 1237, 1284, 1330, 1390, 1409, 1489, 1544. Die Zeilen ab 917 stehen in `mod tests` ohne `#[cfg(test)]`-Marker. Je Stelle klären: echter Sequenz-Sentinel (ersetzen) oder Zähler/Zeit (kein D-94-Bezug). | — | `D-94` | Verifiziert |
| `B-504` | P2 | D-94-Scanner: `u64::MAX` als `min_tx`-Sentinel in `src/memtable.rs` Zeilen 139, 312, 350, 368, 402. Ersatz durch einen Vertrag ohne Sentinel (etwa `Option`), dann Test grün. | — | `D-94` | Verifiziert |
| `B-505` | P2 | D-94-Scanner: `unwrap_or(u64::MAX)` und Sättigung in `src/lsm/recovery.rs` Zeilen 133, 695, 1192. Vermutlich Zähler ohne Sequenzbezug, Einordnung offen. | — | `D-94` | Verifiziert |
| `B-506` | P2 | D-94-Scanner: Byte-Zähler mit `u64::MAX` in `src/lsm/ops/compaction.rs` Zeilen 370, 520. Vermutlich kein Sequenzbezug, Einordnung offen. | — | `D-94` | Verifiziert |
| `B-507` | P2 | D-94-Scanner: Zeit-Deadline mit `u64::MAX` in `src/lsm/actor.rs` Zeile 409. Vermutlich kein Sequenzbezug, Einordnung offen. | — | `D-94` | Verifiziert |
| `B-508` | P2 | D-94-Scanner: Byte-Zähler `applied_bytes` mit `u64::MAX` in `src/wal/mfw5.rs` Zeile 451. Vermutlich kein Sequenzbezug, Einordnung offen. | — | `D-94` | Verifiziert |
| `B-510` | P2 | D-94-Scanner: Timeout-Nanos mit `unwrap_or(u64::MAX)` in `src/txn/buffer.rs` Zeile 660. Vermutlich kein Sequenzbezug, Einordnung offen. | — | `D-94` | Verifiziert |
| `B-44b` | P4 | `src/erasure/gate.rs` und `src/txn/buffer.rs` (falls noch vor `B-512` vorhanden) auf `DetMap` umstellen (`block_cache.rs` bereits umgestellt). | `B-44a` | `D-185` | Soll |
| `B-22` | P2 | Zwei Manifest-Generationen für Plattformen ohne atomares `rename`. Formatbruch, deshalb vor 1.0 entscheiden: umsetzen oder streichen. | — | `D-175` | Soll |
| `B-53h` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Spezifikationen

### `B-512`: Streichung von `TxBuffer` und SSI-Resten (`D-201`)

- **Zieldateien:** `src/txn/buffer.rs` (entfernen), `src/txn/mod.rs`, `src/lsm/ops/write.rs`, `src/lsm/recovery.rs`, `src/lsm/config.rs` (`tx_timeout` prüfen/entfernen).
- **Umsetzung:** Einziger Schreibpfad ist `LsmStorage::submit_commit` (atomarer `MFW5`-Einzel-Frame + Dokument-OCC `ExpectedVersion` + MVCC `SnapshotGuard`). `B-510` fällt mit `buffer.rs` weg.
- **Tests:** Alle Store-Commit- und Fault-Tests grün ohne `TxBuffer`.

### `B-513`: `INV-ENOSPC-1` Dateigrößen-Kappe & Reserve-Kopplung (`D-201`)

- **Zieldateien:** `src/compaction/engine.rs`, `src/sstable/builder.rs`, `src/csg2.rs`, `src/lsm/recovery.rs`.
- **Umsetzung:**
  1. SSTable V5 und `CSG2` beim Schreiben per Range-Partitioning hart bei `MAX_FILE_BYTES` (`4 / 16 / 64 MiB` je Profil) splitten.
  2. Beim Öffnen prüfen: `erase_reserve_bytes >= ceil(1.33 * ceil(1.15 * (MAX_FILE_BYTES + WAL_SEGMENT_BYTES + 4 MiB)))` (`16 / 64 / 192 MiB`), `RESERVE` physisch über `fallocate(0)` (Fallback Zero-Fill + `fsync`) allokieren.
  3. Record-Größe gegen `MAX_RECORD_BYTES` (`256 KiB / 1 MiB / 4 MiB`) prüfen.
- **Tests:** Compaction erzeugt bei 30 MiB Daten im `Edge`-Profil mehrere SSTables ≤ 16 MiB; `open()` lehnt zu kleine Reserve in `Edge`/`Regulated` fail-closed ab (`INV-CFG-1`).

### `B-514`: Cold-Reload bei `Poisoned` & `prepare_shutdown`-Reihenfolge (`D-201`)

- **Zieldateien:** `src/lsm/engine.rs`, `src/lsm/actor.rs`, `src/lsm/lifetime.rs`.
- **Umsetzung:**
  1. `recover_from_poison` schließt alle offenen File-Handles, verwirft den gesamten RAM-Zustand (MemTables, BlockCache, Indizes), ruft best-effort `POSIX_FADV_DONTNEED` auf und durchläuft eine vollständige Cold-Start-Recovery aus WAL und Manifest.
  2. `prepare_shutdown` bricht zuerst Compaction/Flush/Hintergrundtasks per `CancellationToken` ab, schließt danach die Annahme, schreibt die aktive WAL-Gruppe und sichert per `fdatasync`.
- **Tests:** `fsync`-`EIO`-Injektion → `Poisoned` → Cold-Reload erhält alle vor dem Fehler bestätigten Commits ohne `Schrödinger's Data`; Shutdown-Test unter aktiver Compaction.

### `B-515`–`B-518`: Format-8-Downgrade-Schutz, WAL-Recycling, Streaming-Compaction & `MemoryGovernor`

- **Downgrade-Schutz (`D-201`):** `Manifest`, `MFW5` und `CSG2` führen `compat_flags: u32` und `incompat_flags: u32`; unbekannte `incompat_flags` liefern `UnsupportedStoreVersion`.
- **`MFW5`:** Pool recycelter WAL-Segmente mit `wal_segment_epoch: u64` im Prüfsummen-Input, optionales `CRC-32C`-Flag + End-Prüfsumme (`> 4 KiB`), `prev_tag`-AEAD-Chaining in `Regulated`.
- **`MemoryGovernor`:** Überwacht `BudgetLedger` (`Σ Teilbudgets <= 0,88 * max_ram_mb`), drosselt ab > 80 % Auslastung Cache & Reflexion.

## Wissen für Änderungen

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

- **Format 7 → 8:** Katalog-Snapshot `ACT6` → `ACT7` (je Quelle Zustand `Active | Retired | Purged`, Generation, Slots); SST-Index und Bloom bei aktiver Verschlüsselung in `CSB1`-Hülle (`BlobClass::SstIndex`/`SstBloom`, Trailer bleibt V5); Text-Codec `format8` (`B-03`). Format-7-Bestände werden mit `UnsupportedStoreVersion` abgelehnt. Jede weitere Formatänderung wäre ein zweiter Bruch (Migrationspflicht).
- **API:** `LsmStorage::source_record` und `mark_source_purged` (`crates/contextra-store/src/lsm/engine.rs`). Der Zustand wird beim WAL-Replay aus `PutManifest`/`KvDelete` neu aufgebaut; `Retired` behält die Slots. Offen ist `B-24`: `erase` in `contextra-engine` muss `source_record` zur Slot-Suche nutzen und danach `mark_source_purged` aufrufen (noch nicht angebunden).
- **Grenze:** `source_record` kennt nur die Slots einer Generation. Nach `compact_collection` fehlen die der alten, deren Datensätze aber auf der Platte bleiben (`D-197`).
- **Fail-safe-Grenze:** `Purged` wird erst mit dem nächsten Snapshot dauerhaft; nach einem Absturz davor erscheint die Quelle wieder als `Retired` (erneutes `erase` ist idempotent). Eine WAL-feste Markierung bräuchte ein neues `WalOp` in `contextra-ports` (Haltepunkt).
- **Fixtures:** Die SST-Dateischlüssel werden aus dem **Dateinamen** abgeleitet. `sst_mfsx_v5_sealed.sst` muss beim Lesen unter genau diesem Namen liegen. Neue Golden-Fixtures brauchen eine Zeile in `tests/fixtures/golden/CHECKSUMS.blake3` (sortiert nach Name).
- **Ungeprüft:** Messung der Auswirkung auf Bereichs-Pruning/Bloom-Pfad (Index und Bloom werden einmal beim `open` entschlüsselt); Nebenläufigkeitstests 20× wiederholt; Windows.
