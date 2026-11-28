---
title: "Manifest-Format v2"
kind: spec
status: normativ
source: MSA v2.0 §6.3
---

### 6.3 Manifest-Format v2

```text
Header := Magic "CMAN" | Version 2
frame  := len:u32le | crc:u32le | tag:u8 | body      (crc = CRC-32 IEEE über tag||body)
tag 1  Batch    { n:u32, entries:[Entry] }           (ein Frame = atomarer Batch)
tag 2  Snapshot { live:[(SstName,max_tx)], dead:[SstName], rollbacks:[u64], wal_hwm:Option<[u8;32]> }  (erster Frame nach dem Header)
Entry  := Add{name,max_tx} | Replace{removed,added,added_max_tx} | Remove{name} | RollbackComplete{target_tx} | WalCheckpoint{hmac}
SstName:= u16 len | utf8 (nur Dateiname, kein Verzeichnis)
```

Längen über `u32::try_from`; `Replace.rank` entfällt. Abweichungen des Codes davon sind Defekte oder Errata (Abgleich: `rg "tag" crates/contextra-store/src/manifest/entry.rs`).

**Protokolle.** *Append:* gegen Kopie des Zustands validieren → Frame kodieren → `append_durable` → erst danach Zustand übernehmen. *Rollover:* Temp nach RULE-08 mit Header+Snapshot, `sync_all`; Fehler bis hier: Temp löschen, Handle gültig; ab `rename` jeder Fehler ⇒ `poisoned`. Auslöser ist `maybe_rollover` im Manifest selbst. *Laden:* `io.exists(path)?` (Fehler propagieren); Torn Creation (`len < 5`, Präfix passt) ⇒ atomar neu initialisieren; Torn Tail ⇒ vor dem ersten Append auf `last_valid_offset` kürzen; CRC-Fehler vor dem letzten Frame ⇒ `ManifestCorrupt{offset}`. *Migration v1→v2:* Reduktion in `ManifestState`, Snapshot über Rollover, `MANIFEST.v1.bak` bis zum nächsten erfolgreichen Flush, kein Downgrade. Alte Generationen werden sonst nicht aufbewahrt (DEC-011).

**Orphans.** `Quarantine`: nach `<data>/quarantine/<name>.<ts>` verschieben (`rename`, `sync_dir`, Zeit über `Clock`), `store_orphan_sst_total`, `BootReport.orphans`. `Fail` (Regulated): `UnmanifestedSstable{names}`. `Adopt`: nur explizit. Dead-Set-Dateien dürfen automatisch gelöscht werden.

**Katalog-Publish (WP-STO-04).** Unter `catalog_mutex`: (a) Kontiguität prüfen, (b) `manifest.append(Replace)` ohne `sstables`-Sperre, (c) `sstables.write()` nur für `retain`/`insert`/`sort`, (d) loslassen, (e) Dateien über `pending_delete` entsorgen. `OutputGuard` entfernt Ausgabe im `Drop`.
