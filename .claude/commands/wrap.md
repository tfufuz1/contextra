---
description: Abschlussbericht in 8 Zeilen (Haiku, ohne Änderungen)
model: claude-haiku-5-5
allowed-tools: Bash(git status:*), Bash(git diff --stat:*), Bash(git log -1:*)
---

Erstelle einen Abschlussbericht in genau 8 Zeilen. Keine Änderungen an Dateien.

1. `git status --short` und `git diff --stat` ansehen.
2. Zeile 1–3: Änderungen (Dateien, ein Satz je Gruppe).
3. Zeile 4–6: Prüfstand (welche Gates liefen, mit welchem Ergebnis). Nur angeben, was in dieser Session belegt ist.
4. Zeile 7: Nicht geprüft.
5. Zeile 8: Offen.

Danach einen Satz: `/clear` ausführen, bevor die nächste Aufgabe startet.
