# Backlog: `contextra-store`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-store --locked --test core -- <filter>`, danach `cargo clippy` nur für dieses Crate (`-p contextra-store`).
- **Änderungen wirken auf:** `engine`, Fassade, `bench`.
- **Neue Kennungen:** `B-500` bis `B-549`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-40` | P1 | Nachweis der Publikation: Soak mit 100.000 Dokumenten, öffnen, `doctor`, zehnmal ohne Befund; Loom-Modell für Merge, Flush und `pending-delete`. | — | `D-182` | Soll |
| `B-511` | P0 | Befund `storebench` 100.000: Manifest referenziert fehlendes `vis-…-s…38705-…-m0009.csg`. Nicht reproduziert: `merge_restart_tests` Variante A (Schließen direkt nach Insert, Merge läuft, 4 Zyklen + Neustart) grün über 20 Seeds (`tools/cc/iso.sh cargo test -p contextra-store --locked --lib -- --ignored merge_restart_tests`, 320 s, 1,7 GiB). Offen: Varianten B (Abbruch im Fenster) und C (CrashVfs zwischen `rename`/`append_batch`/`remove_after_commit`, im Rollover), Ereignisprotokoll im Test-VFS, `verify_manifest_files()`. Kandidat (statisch, ohne roten Test): Der Boot-Drain in `StoreErasureKernel::open_early` (`src/erasure/mod.rs` ≈494) läuft vor `attach_manifest` (`src/lsm/recovery.rs` ≈354), also ohne `referenced`-Schutz; gefährlich nur, wenn `pending-delete.list` einen referenzierten Namen enthält (möglich über `had_error`-Rückhalt in `drain_pending` plus Namensneuvergabe mit veraltetem `pending_names`-Snapshot in `commit_window`). Erst roter Test, dann Fix. | — | `D-182` | Ungeprüft |
| `B-501` | P1 | SSTables werden auf dem echten Dateisystem immer per `mmap` gelesen (`BlockSource::open`, `src/sstable/reader.rs`), die Fehlertests laufen über `read_at`. Schalter in `LsmConfig`, Vorgabe aus. Vorher und nachher messen. Test: mit Vorgabe ist keine SSTable abgebildet. | `B-43a` | `D-196` | Statisch geprüft |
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
| `B-44b` | P4 | `src/erasure/gate.rs`, `src/txn/buffer.rs`, `src/sstable/block_cache.rs` auf `DetMap` umstellen. Schlüssel aus Nutzereingaben im Transaktionspuffer vorher gegen `BTreeMap` messen. | `B-44a` | `D-185` | Soll |
| `B-22` | P2 | Zwei Manifest-Generationen für Plattformen ohne atomares `rename`. Formatbruch, deshalb vor 1.0 entscheiden: umsetzen oder streichen. | — | `D-175` | Soll |
| `B-53h` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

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
