---
description: Kleine Änderung ohne Logik (1 Datei, ca. 30 Zeilen) über Haiku-Agent impl
argument-hint: <Auftrag>
model: claude-sonnet-5-5
effort: low
---

Auftrag: $ARGUMENTS

1. Fundstelle mit `rg -n` bestimmen (ein Aufruf).
2. Kurzen Brief (Skill `brief`, ohne TEST ZUERST, falls reine Doku/Kommentar) an Agent `impl`.
3. Antwort: ein Satz, was geändert wurde, und Gate-Status aus der Rückgabe.

Berührt die Änderung Logik, Tests, `store`, `unsafe` oder Locks: `/st` empfehlen.
