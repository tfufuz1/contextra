# D-227 — Die Löschfrist zählt ab dem Retire-Commit, abgelesen aus Katalog und Zeitindex

**Status:** Angenommen 2026-12-24 · **SPEC:** §9.2.1 `L-4`, `INV-DELETE-5`, `INV-CLOCK-1` · **Kennungen:** `B-761`, `B-592`, `B-856`

## Befund

`PurgeSchedule` kannte das Alter zurückgezogener Daten nicht: Es lief beim ersten Aufruf jedes Prozesses und dann im Abstand der halben Frist, und kurzlebige CLI-Aufrufe hielten gar keine Frist. Die Zeit war aber schon dauerhaft gespeichert: Die Katalogzeile eines zurückgezogenen Slots (`Retired`) trägt die Sequenz ihres Retire-Commits, und der Zeitindex hält je Sequenz die Wanduhrzeit aus der Uhr des Stores.

## Verworfen

- **Neues Feld `retired_at_unix_ms` im Retire-Commit:** Es wiederholte den vorhandenen Zeitindex und änderte das Plattenformat.
- **Zeitstempel je Slot über eine Verdichtung retten:** Verlangt ein neues Feld in der Collection-Zeile. Die abgelösten Fassungen sofort zu entfernen ist immer fristgerecht.

## Festlegung

1. `LsmStorage::retired_at_unix_ms` liefert je Slot die Zeit des Retire-Commits. Es entsteht kein neuer Eintrag auf der Platte; Zeitindex und `Retired`-Zeile enthalten nur Zahlen (Zeit, Sequenz, Collection, Slot), keine Inhalte und keine Dokumentschlüssel.
2. `PurgeSchedule::run_if_due` liest den Rückstand aus dem Store und läuft, wenn die älteste vorhandene Fassung die halbe Frist erreicht hat. Fällig sind außerdem: Datensätze unbekannten Alters (abgelöste Generationen nach einer Verdichtung), eine Wanduhr vor dem Retire, eine halbe Frist monotoner Zeit seit der Taktgeber den Rückstand erstmals sah, und ein vorheriger Lauf ohne `Purged`.
3. `ingest`, `search`, `delete` und `erase` der CLI holen eine überschrittene Frist nach (Profil `Base`, `B-812`). `doctor` nennt Zahl und ältesten Beginn und ändert nichts.
4. `ContextraBuilder::with_clock` setzt die Uhr des Stores; der Taktgeber braucht dieselbe.

## Grenzen

- Ohne laufenden Prozess gibt es keine Zusage. Die Bibliothek startet keinen eigenen Takt; der Aufrufer ruft `run_if_due` mindestens im Abstand der halben Frist auf.
- `INV-CLOCK-1` ist nur teilweise erfüllt: Akkumulierte Boot-Zeit wird nicht gespeichert. Eine zurückgestellte Uhr, die noch hinter dem Retire-Zeitpunkt liegt, verzögert die Frist über Neustarts.
- Ein Lauf bereinigt alles Zurückgezogene, nicht nur das Fällige.

## Abnahme

`contextra/tests/ps_loeschen.rs` (`frist_zaehlt_ab_dem_zurueckziehen_auch_nach_neustart`, `frist_nach_verdichtung_ist_sofort_faellig`, `fristlauf_entfernt_weich_geloeschtes_bis_zur_frist`), `contextra-cli/tests/ops_commands.rs` (`kurzlebiger_aufruf_holt_die_ueberschrittene_frist_nach`).
