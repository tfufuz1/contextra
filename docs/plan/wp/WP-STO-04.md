---
title: "WP-STO-04 Katalog-Serialisierung und kurze Reader-Sperre (FND-STO-02, FND-STO-09, INV-C1/C2)"
kind: wp
status: offen
id: WP-STO-04
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez.
---

# WP-STO-04 — Katalog-Serialisierung und kurze Reader-Sperre (FND-STO-02, FND-STO-09, INV-C1/C2)

- Neuer Mutex `catalog_mutex` (`tokio::sync::Mutex<()>`, **Rang 350**) in `lock_order.rs` (zwischen `flush_mutex` 300 und `state` 400). Er wird gehalten von: Flush-Publish (Manifest-`Add` + RAM-Swap), Compaction-Publish, Rollback, Erase-Purge-Publish. Nicht gehalten während des Aufbaus der Output-SSTable (lange I/O).
- **Compaction-Publish neu:** unter `catalog_mutex` (a) Kontiguität prüfen (jetzt race-frei, weil alle Katalogänderer serialisiert sind; der „abort and retry“-Pfad wird zum `debug_assert`), (b) `manifest.append(Replace)` **ohne** `sstables`-Sperre, (c) `sstables.write()` nur für `retain`/`insert`/`sort` (RAM), (d) Sperre loslassen, (e) Dateien über `pending_delete` entsorgen.
- **Output-Aufräumen:** `OutputGuard` (Drop entfernt die Datei per synchronem `vfs.remove_file`, `commit()` entschärft ihn). Bei Fehler vor Manifest-`Replace` ist die Output-Datei nie ein Leck.
- Rollover wird intern vom Manifest ausgelöst (WP-STO-02.4); die Compaction kennt kein Rollover mehr.

**Akzeptanz:** Loom-Modell `loom_catalog_publish` (Flush ∥ Compaction ∥ Rollover, Invariante: Manifest-Live-Set == RAM-Katalog nach jedem Interleaving). Messung: Haltedauer `sstables.write()` im Compaction-Test < 100 µs (Histogramm-Gate, Muster `blocking_util_pool_measurement`).
