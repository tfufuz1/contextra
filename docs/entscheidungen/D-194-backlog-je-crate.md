# D-194 — Backlog je Crate

**Status:** Angenommen, 2026-12-15 · **Ändert:** `D-179` (eine einzige Arbeitsliste) · **SPEC:** §1

## Kontext
Agenten werden meist in einem einzelnen Crate gestartet oder parallel in mehreren. Mit einer einzigen Liste in der Wurzel mussten alle dieselbe Datei lesen und ändern. Einträge über mehrere Crates waren nicht aufgeteilt, und die Schnittstellen dazwischen waren nicht festgelegt. Erledigte Einträge blieben stehen: Vier von neun geprüften Zeilen in P1 waren im Code ganz oder großteils umgesetzt.

## Optionen
- **A: Eine Liste, nach Crates gegliedert.** Verworfen: Schreibkonflikte bei parallelen Agenten bleiben.
- **B: Je Crate eine Liste, dazu eine vollständige Gesamtliste.** Verworfen: zwei Kopien laufen auseinander.
- **C: Je Crate eine Liste, in der Wurzel nur Übergreifendes. Den Überblick erzeugt ein Werkzeug.** Gewählt.

## Entscheidung
1. Jeder Eintrag steht genau einmal, in der `BACKLOG.md` des Crates, das geändert wird. Die Wurzel enthält Regeln, Verträge über mehrere Crates und Arbeit ohne Crate.
2. Vorhaben über mehrere Crates werden in Teilstücke mit Buchstaben zerlegt (`B-45a` …). Die Schnittstelle dazwischen steht vorab im Vertrag der Wurzel.
3. Jedes Crate hat einen eigenen Bereich für neue Kennungen. Parallele Agenten vergeben so nie dieselbe.
4. Erledigte Einträge werden entfernt. Eine Kennung, die nirgends mehr steht, ist erledigt.
5. `python3 tools/backlog.py` zeigt, was jetzt begonnen werden kann. Das Doku-Gate K10 prüft Vollständigkeit, Eindeutigkeit, Bereiche und Ringschlüsse.
6. `tools/cc/iso.sh` lässt immer nur einen Cargo-Lauf zu und begrenzt dessen Speicher. Mehrere parallele Läufe passen auf dem Entwicklungsrechner nicht in 10 GB RAM.
7. Weitere Plan-, Übergabe- oder Befunddateien bleiben unzulässig.

## Konsequenzen
- Die elf Dateien `capabilities.fragment.toml` sind entfernt: Kein Werkzeug las sie, und sie widersprachen teilweise der verbindlichen `capabilities.toml`.
- Ein neues Crate braucht im selben Commit eine `BACKLOG.md` mit eigenem Kennungsbereich.

## Abnahme
`python3 tools/checks/docs_consistency.py --self-test` zeigt für K10 drei Rot-Proben: fehlende Datei, doppelte Kennung, Ringschluss.
