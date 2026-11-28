---
title: "Durability und Konformanz (RULE-08, RULE-09)"
kind: spec
status: normativ
source: MSA v2.0 §4, §8.3
---

**RULE-08 Durable-Write-Protokoll (alle Primitiven).** (1) Temp-Datei im Zielverzeichnis mit `create_new`. (2) `write_all`, `sync_all`; jeder Fehler ⇒ Temp löschen, `Err`, Handle vergiftet. (3) `rename`, dann `sync_dir` des Elternverzeichnisses; Fehler beim Öffnen/Synchronisieren des Verzeichnisses werden nie verschluckt; einzige Ausnahme ist `DirSyncUnavailable` nach (5); schlägt `sync_dir` nach erfolgreichem `rename` fehl ⇒ `Poisoned`, Aufrufer öffnet neu und validiert. (4) Beim Start räumt jeder Besitzer verwaiste Temp-Dateien seines Verzeichnisses (über `Clock`/`Vfs`). (5) Windows ist Tier 2. Die Primitive `sync_dir` liefert dort den typisierten Fehler `DirSyncUnavailable`. Das Profil Standard fängt genau diesen Fehler an der Aufrufgrenze ab und trägt den Abschlag in die Garantie ein; jeder andere Fehler bleibt fatal. Das Profil Regulated prüft die Fähigkeit beim Start und verweigert ihn. Präzisiert durch [DEC-047](../../decisions/DEC-047.md). **Temp-Name (DEC-034, Soll):** `.{ziel}.{pid}.{zähler}.tmp`, Zähler = prozessweiter `AtomicU64`, kein Thread, kein Zufall. Umstellung in WP-ARC-05.


**RULE-09 Prüfsummen.** Alle Prüfsummen in Store, WAL, Manifest, Ledger, Vektorformat: CRC-32 IEEE über `crc32fast`. Vollintegrität großer Dateien: `blake3`. Die falsche Angabe „CRC32C“ steht am HEAD nur noch in `crates/contextra-store/README.md`.

---


### 8.3 Konformanzsuite Durable-Semantik (DEC-012)

Im `testkit`: eine Suite prüft `StoreIo`/`AppendFile`, `vector::persistence::durable` und `contextra-durable-fs` gegen dieselbe RULE-08-Semantik; läuft in CI für alle drei.

---
