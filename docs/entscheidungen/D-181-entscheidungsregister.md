# D-181 — Entscheidungsregister als Einzeldokumente

**Status:** Angenommen, 2026-12-15 · **Ergänzt:** `D-179` · **SPEC:** §1

## Kontext
`docs/entscheidungen/` und `docs/archiv/` fehlen am HEAD `351a39e16`, SPEC und Index verwiesen weiter darauf. `tools/checks/docs_consistency.py` meldete dadurch 150 Befunde und Exit 1 (**Verifiziert**). Ein dauerhaft rotes Gate prüft nichts mehr.

## Optionen
- **A: Altregister aus der Git-Historie zurückholen.** Verworfen: Der Besitzer hat die Alt-Governance bewusst entfernt.
- **B: Alle Altkennungen aus Code und Doku entfernen.** Verworfen: mehrere Hundert Code-Kommentare ohne Nutzen geändert.
- **C: Altkennungen einfrieren, neue Entscheidungen einzeln führen.** Gewählt.

## Entscheidung
1. Je Entscheidung eine Datei `docs/entscheidungen/D-<nr>-<slug>.md` mit Kontext, Optionen, Entscheidung, Konsequenzen, Abnahme.
2. Neue Kennungen beginnen bei `D-180`. `D-01`…`D-179` stehen in [`00-historische-kennungen.md`](00-historische-kennungen.md) und werden nie neu belegt.
3. Jede Entscheidung beschreibt den geltenden Stand. Ändert sie sich, wird ihre Datei umgeschrieben, samt Grund im Kontext. Eine neue Kennung gibt es nur für ein neues Thema. Eine hinfällige Entscheidung bleibt mit Status „Aufgehoben“ und Grund stehen.
4. Wer an Contextra arbeitet, entscheidet selbst, wenn es dem Produkt hilft, auch über SPEC, Entscheidungen und `capabilities.toml`. Code, SPEC, Entscheidung und Backlog ändern sich im selben Commit.
5. Die SPEC bleibt Rang 1. Sie nennt die Regel, die Entscheidung begründet sie.
6. Das Doku-Gate prüft alle Dateien des Verzeichnisses. Als definiert gilt eine Kennung nur in einer Überschrift oder der ersten Tabellenspalte, nicht durch bloße Erwähnung.

## Abnahme
`python3 tools/checks/docs_consistency.py --self-test` und der Lauf auf dem Repository sind grün. Eine nur erwähnte Kennung schlägt als Rot-Probe an.
