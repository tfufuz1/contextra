# D-226 — `Purged` ohne Bytesuche: Was das Siegel allein belegt

**Status:** Angenommen 2026-12-24 · **Ergänzt:** `D-222` Nr. 9 · **Ändert:** die Regel aus `B-747` („ohne Plattenscan nie `Purged`“) · **SPEC:** §9.2 Nr. 4, §9.2.1 `L-5`

## Befund

Der Löschbeleg ergab nur mit einer sauberen Bytesuche nach Inhaltsmarken `Purged`. Die Marken liegen ausschließlich im Speicher des löschenden Prozesses. Damit gab es in zwei Fällen nie einen Beleg:

1. **Verschlüsselter Store:** Eine Suche nach Klartext in Chiffrat sagt nichts, sie lief deshalb nicht. Jede Löschung blieb dauerhaft `Unscanned`, während der Löschbericht `Purged` meldete.
2. **Abbruch vor dem gespeicherten Befund:** `resume` schließt die Löschung ab, die Marken sind fort (`B-762`, `B-858`; `evidence/2026-12-24-loeschkanarie`: 105 von 121 Abbruchfällen).

## Verworfen

- **Marken dauerhaft speichern:** Sie wären selbst der Löschrest.
- **Hashes der Marken speichern:** Schlüssel und Salz lägen im selben Verzeichnis. Namen, kurze Metadaten und übliche Textfenster sind erratbar (vgl. `D-222`, „Verworfen“).
- **Marken beim `resume` neu sammeln:** Hilft nur, solange die Datensätze noch da sind, nie nach dem Entfernen und nie verschlüsselt.
- **Scan vor das Entfernen der Altdateien ziehen:** Neuer Ablauf im Löschkern, verschlüsselt trotzdem ohne Aussage.

## Festlegung

1. `ErasureEvidence::Purged` nennt seine Grundlage (`PurgeBasis`): `content_scan` (Siegel und saubere Stichprobe) oder `seal` (nur Siegel). CLI und MCP geben sie als `basis` aus.
2. `seal` gilt nur in zwei Fällen: Der Store ist verschlüsselt (`DiskFinding::SealOnly`), oder die Instanz, die die Löschung angenommen hat, gibt es nicht mehr, ohne dass ein Befund gespeichert wurde. Eine Wiederholung ohne Marken stuft das nicht zurück.
3. Unverändert: Ein gefundener Rest ergibt `Pending`. Konnte die Suche in einem Klartextspeicher nichts prüfen (Text zu kurz, Marke nie auffindbar, geteilter Text), bleibt es bei `Unscanned`. In der Instanz, die die Löschung angenommen hat, bleibt ein offener Befund `Unscanned`. Belege der Fassungen 1 und 2 werden nicht aufgewertet.

## Was `seal` belegt und was nicht

**Belegt:** Der Löschauftrag ist `Completed`. Vor dem Siegel hat der Löschkern MemTable, SSTables, WAL und Segmente entschlüsselt gelesen und keinen Schlüssel des Auftrags gefunden, mit Positivkontrolle; das Dateiinventar kennt keine überzählige Datei, keine Entfernung steht aus. Beim Lesen des Belegs gibt es weder Manifest noch Datensätze des Dokuments.

**Nicht belegt:** Es wurde nicht nach Inhalten gesucht. Eine Kopie des Inhalts unter einem anderen Schlüssel oder außerhalb dieser Schichten fiele nicht auf, auch keine, die ein abgebrochener Scan schon gefunden, aber nicht mehr gespeichert hatte. Es ist kein Schlüsselwiderruf (`CryptoShred` fehlt, `B-573`); alte Sicherungen bleiben mit der Passphrase lesbar. Die Grenze aus `SPEC §9.2` Nr. 7 gilt unverändert.

## Abnahme

`contextra/tests/ps_loeschen.rs` (verschlüsselt; Abbruch und Neustart), `contextra-engine` `verlorener_scan_ergibt_nach_dem_oeffnen_das_siegel_als_grundlage`, `B-1003` (`SIGKILL` über CLI und MCP, dazu verschlüsselt).
