---
name: befund-bearbeiten
description: Verwenden, wenn ein Befund aus docs/fehlerinventar.md (A-xx, AU-xx, BX-xx, KA-xx …) behoben oder neu eingetragen wird.
---

# Befund bearbeiten

1. Zeile gezielt laden: ``rg -n '^\| `<ID>`' docs/fehlerinventar.md``
2. Am HEAD verifizieren; Zeilennummern per `rg` neu bestimmen.
3. Verweise `D-xx` in `docs/ENTSCHEIDUNGEN.md` nachlesen. Fehlt eine Entscheidung und ändert die Lösung Verhalten oder Format, vorher nachfragen.
4. Roten Test schreiben, beheben, grün zeigen.
5. Status in der Befundzeile mit Commit aktualisieren. Neue Befunde ans Inventar anhängen.
6. Priorität bei freier Wahl: P0 vor P1, Datenverlust und Löschgarantie zuerst.
