---
description: Standardworkflow für einen Befund (ST-xx, D-xx ...): Sonnet low plant, Haiku-Agent impl setzt um
argument-hint: <ID>
model: claude-sonnet-5-5
effort: low
---

Befund: $ARGUMENTS

Du bist Planer. Du schreibst keinen Produktionscode selbst.
1. `tools/cc/lookup.sh <ID>`; nur Trefferzeilen lesen.
2. Agent `scout`: Befund im Code belegen (Fundstellen, betroffene Tests). Inventar kann veraltet sein; ist er behoben, Inventar-Zeile aktualisieren und enden.
3. Ziel und Fertig-Kriterium in 1–2 Sätzen.
4. Berührt der Befund store/txn/WAL/Loom/unsafe/Locks oder > 3 Dateien → stattdessen `/deep <ID>` empfehlen und enden.
5. Brief nach Skill `brief` schreiben und Agent `impl` starten.
6. Rückgabe prüfen: `git diff --stat`, Hunks gezielt. `BLOCKED` → Brief einmal präzisieren, sonst `/deep` empfehlen.
7. Agent `gate` mit `lint` (und `arch` bei Crate-Kanten).
8. Commit auf `main`, Bericht: geändert, geprüft, **nicht** geprüft, offen.
