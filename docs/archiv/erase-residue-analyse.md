# WP1: Ursachenanalyse Lösch-Restspuren (`erase_residue`)

## Abweichung zum Ausgangsstand am HEAD

- `Contextra::delete_source`, `Contextra::purge` und `EraseReport` sind bereits in `crates/contextra/src/erase.rs` (Commit `cb21f8b0ed`) vorhanden.
- `contextra delete` fehlt in `crates/contextra-cli`; `McpServer::with_erase_enabled` hat keinen Aufrufer in `contextra-cli`.
- Der Store nutzt in SSTables und `CSG2`-Segmenten keine zlib/LZ4-Kompression; `CSG2`-Segmente sind unkomprimierte (optional AEAD-verschlüsselte) Blöcke.

## Messergebnis `tests/erase_residue.rs` (vor WP2-Änderungen)

Befehl:
```sh
cargo test -p contextra-engine --locked --test erase_residue -- --nocapture
```
Ablauf: Dokument A (`canary-v1-<UUID>`) einfügen → `flush()` → Update auf Version 2 (`canary-v2-<UUID>`) → `flush()` → `pin_checkpoint` / `unpin_checkpoint` → `search` → `erase(Document, Purged)` → Byte- und CSG2-Scan vor `close()` und nach `close()`.

Beobachtung: `files_scanned=19`, `bytes_scanned=191086`, `hits=0` (sowohl vor als auch nach `close()`).

## Tabelle nach Ursache gruppiert

| Ursache / Schicht | Ist-Stand am HEAD (beobachtet / geprüft) | Restspur-Risiko / Lücke | Behebung (WP) / Grenze |
| --- | --- | --- | --- |
| **WAL-Segment** (`wal/*.wal`, `wal.quarantine/`) | `erase_wal_cut` rotiert und entfernt versiegelte WAL-Segmente über `PendingDelete`. Im Normalpfad `0` Treffer. | Liegen verwaiste Segmente in `wal.quarantine/` (Standardfrist 7 Tage), meldet `erase(Purged)` still `Ok(Purging)` statt Fehler. | WP2: Wiederholungsschleife + `Degraded`/`OutcomeUnknown` bei Nichterreichen von `Purged`. |
| **Alte SST-Version** (`*.sst`, `quarantine/`) | `erase_compact_tick` schreibt betroffene SSTables ohne die gelöschten Schlüssel neu; alte Dateien über `PendingDelete` entfernt. Im Normalpfad `0` Treffer. | Bei offener `quarantine/`, `FileLease` oder `PendingDelete`-Fehler wird `Ok(Purging)` gemeldet. | WP2: Wiederholung + Fehlerklasse `OutcomeUnknown`/`Degraded`, kein stilles Erfolgsmelden. |
| **Memtable-Flush** (aktive/immut. MemTable) | `purge_memtables` verwirft passende Schlüssel aus aktiver und unveränderlichen MemTables vor dem Schnitt. `0` Treffer. | – | Bereits durch `StoreErasureKernel` abgedeckt. |
| **Vektor-Index** (`segments/*vec*.csg`, HNSW) | `erase_segment_layers` schreibt Vektor-Segmente mit Nullzeilen neu und verwirft den In-Memory-HNSW-Snapshot (`D-98`). `0` Treffer. | – | Bereits durch `StoreErasureKernel` abgedeckt. |
| **Text-Index** (`segments/*txt*.csg`) | `erase_segment_layers` entfernt Postings und Dokumentlängen aus Text-Segmenten. `0` Treffer. | – | Bereits durch `StoreErasureKernel` abgedeckt. |
| **Checkpoint** (`WalCheckpointV5` im Manifest, `contextra-checkpoint`) | `MANIFEST` enthält nur Dateinamen und `CommitSeq` (keine Dokumentinhalte). `pin_checkpoint` blockiert nur während des Pins. | Externe Hardlink-Klone (`contextra-checkpoint`) oder Dateisystem-Snapshots werden nicht durch `data_dir`-Purge bereinigt. | Dokumentierte Nicht-Ziel-Grenze (README / CLI-Hilfe). |
| **Verzeichnis-Eintrag** (`PendingDelete`, OS-Unlink/Sync) | `PendingDelete` entfernt Dateien und synchronisiert Verzeichnisse. | Auf Windows kann ein noch offener Handle `remove_file` verzögern (`PermissionDenied`), sodass `Purging` zurückbleibt. | WP2: Retry-Schleife mit Obergrenze + `Degraded`/`OutcomeUnknown`; WP5d: 3-OS-CI-Matrix. |
