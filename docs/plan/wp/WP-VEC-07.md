---
title: "WP-VEC-07 Erasure und Persistenz (FND-VEC-08)"
kind: wp
status: offen
id: WP-VEC-07
verified_at: null
spec_basis: d9ebd1192
source: Vector-Spez.
---

# WP-VEC-07 — Erasure und Persistenz (FND-VEC-08)

1. `erase(doc)` markiert den Eintrag, nullt RAM-Daten (besteht) und setzt `dirty_since_save`.
2. `save()` schreibt **ohne** erased Einträge (Kompaktierung beim Schreiben). Nach erfolgreichem Commit wird die Vorgängergeneration entlinkt. Optional `secure_wipe_old_generation` (Überschreiben mit Nullen vor `unlink`), dokumentiert als Best Effort (SSD, COW-FS, Journal).
3. `erase_and_persist(doc)` kombiniert beides für Aufrufer, die ein hartes „nicht mehr auf Platte“-Versprechen brauchen, und liefert `ErasureReceipt { generation, ram_zeroized, on_disk_rewritten }`.
4. Der gemappte Altzustand wird erst nach Drop aller Reader freigegeben. Dokumentiere die Zeitspanne und biete `wait_readers_drained(timeout)` an.
5. Optional: keyed MAC (blake3 keyed) statt reinem Hash auch für HNSW, Schlüssel wie in `diskann/integrity.rs`.

**Akzeptanz:** Test sucht im Dateibytestrom nach dem Vektorbyte-Muster eines erased Dokuments (nach `erase_and_persist`): Muster nicht mehr vorhanden.
