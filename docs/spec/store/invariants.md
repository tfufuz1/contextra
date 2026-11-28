---
title: "Store-Invarianten"
kind: spec
status: normativ
source: MSA v2.0 §6.1; Store-Spezifikation Teil 2 §3
---

### 6.1 Invarianten (normativ)

- **INV-M1** Der durable Manifest-Zustand ist die Reduktion aller bestätigten Einträge; Rollover verliert nichts (Live-Set, Dead-Set, Rollback-Marker, WAL-HWM).
- **INV-M2** Nur `Manifest` bildet seinen Zustand (`ManifestState`); kein Aufrufer liefert Snapshots.
- **INV-M3** Ein `append_batch` ist ein Frame mit einer Prüfsumme, ganz oder gar nicht sichtbar.
- **INV-M4** Fehler nach Teilschreibung ⇒ bewiesene Rücknahme (Truncate auf `committed_len`, `sync_data`) oder Poisoning. Kein Retry nach `fsync`-Fehler.
- **INV-M5** Unbekannte `.sst` werden nie gelöscht und nie still ignoriert (Quarantäne oder Boot-Fehler).
- **INV-IO1** Jede Dateioperation im Store-Produktionscode läuft über `StoreIo`/`Vfs` (Ausnahme `io_seam.rs::RealFs`, `cfg(test)`).
- **INV-C1** Alle SSTable-Katalogänderungen (Flush-Publish, Compaction-Swap, Rollback, Erase-Purge, Rollover) laufen unter `catalog_mutex` (350). **INV-C2** `sstables.write()` nur für den RAM-Swap (< 100 µs), nie über I/O.


## Ergänzung: Commit-Pipeline und Löschnachweis

- **INV-W1 (Kein Leerlaufwarten):** Ein Commit ohne nebenläufigen Commit wartet auf **keinen** Timer.
- **INV-W2 (Sperre nicht über Durability-I/O):** `commit_mutex` wird nie über `fsync`, Timer oder Ack-Warten gehalten.
- **INV-W3 (Eine Reihenfolge):** Sequenznummer = HMAC-Kettenreihenfolge = WAL-Byte-Reihenfolge = Apply-Reihenfolge = Sichtbarkeitsreihenfolge.
- **INV-W4 (Rotationssicherheit):** Jeder bestätigte Commit ist in genau der MemTable-Generation angewandt, deren WAL-Segment ihn enthält, **bevor** diese Generation eingefroren wird.
- **INV-W5 (Abbruchsicherheit):** Nach dem Einreihen läuft ein Commit unabhängig vom Abbruch des Aufrufers zu Ende (Apply oder Skip). Kein Phantom-Commit, keine Lücke in der HMAC-Kette.
- **INV-W6 (Fail-Stop der Pipeline):** Scheitert ein Batch, scheitern alle nachfolgend eingereihten; für sie wird nie bestätigt.
- **INV-D1 (Löschnachweis):** Nach `Sealed` enthält keine Datei des Datenverzeichnisses die Canary-Bytes (SST, aktive und versiegelte WAL, Manifest, Erase-Journal, `*.tmp`, `quarantine/`, `pending-delete.list`).
- **INV-V1 (Loom gegen Produktion):** Jedes Loom-Modell importiert und treibt echte Produktionstypen; jedes hat einen Seeded-Bug-Test, der rot wird.


Hinweis: INV-M4 nennt die Prüfung der Rücknahme über `sync_data`; die Präzisierung zum ENOSPC-Pfad steht in [DEC-050](../../decisions/DEC-050.md).
