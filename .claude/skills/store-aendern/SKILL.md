---
name: store-aendern
description: Verwenden bei Änderungen an crates/contextra-store (LSM, WAL, Manifest, Flush, Compaction, MVCC, Hintergrund-Tasks).
---

# Store ändern

1. Normtext lesen: `docs/SPEC.md` §4 (Regeln), §6 und besonders §6.9 (Commit und Sichtbarkeit).
2. Einstieg per `rg` wählen:
   - Schreiben/Commit: `src/lsm/ops/write.rs`, `src/lsm/actor.rs`
   - Lesen: `src/lsm/ops/read.rs`
   - Flush: `src/lsm/ops/compaction.rs`; Compaction: `src/compaction/`
   - Recovery und Öffnen: `src/lsm/recovery.rs`, WAL: `src/wal/`
   - MVCC und Snapshots: `src/txn/`
3. Invarianten einhalten:
   - Lock-Rangordnung aus `src/lsm/lock_order.rs`.
   - Hintergrund-Tasks über `StoreSpawner` (`src/lsm/lifetime.rs`); auf das Abbruch-Token zwischen zwei Arbeitsschritten reagieren.
   - Abschnitte, die Platte und Speicher gemeinsam ändern, über `run_to_completion` ausführen.
   - Datei-I/O über `StoreIo`/`Vfs`.
4. Für jede Änderung an Schreib- oder Flush-Pfaden testen: Wiederöffnen liefert alle quittierten Daten.
5. Abschluss mit dem Skill `pruefen`.
