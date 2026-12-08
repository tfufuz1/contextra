---
description: Standardworkflow für einen Befund (ST-xx, D-xx ...) mit Sonnet, effort low
argument-hint: <ID>
model: claude-sonnet-5-5
effort: low
allowed-tools: Read, Edit, Grep, Bash(tools/cc/lookup.sh:*), Bash(tools/cc/spec.sh:*), Bash(tools/cc/gate.sh:*), Bash(rg:*), Bash(sed:*)
---

Befund: $ARGUMENTS

Schritte, in dieser Reihenfolge:
1. `tools/cc/lookup.sh <ID>` ausführen. Nur die Trefferzeilen lesen, keine ganzen Dokumente laden.
2. Befund im Code mit `rg` nachprüfen. Das Inventar kann veraltet sein.
3. Ziel und Fertig-Kriterium in 1–2 Sätzen nennen.
4. Baseline: `tools/cc/gate.sh test <filter>` für die betroffenen Tests.
5. Test zuerst schreiben, der ohne Korrektur rot ist.
6. Minimalen Fix umsetzen.
7. `tools/cc/gate.sh fast` und `tools/cc/gate.sh lint`.
8. Bericht: geändert, geprüft, **nicht** geprüft, offen.

Nach zwei fehlgeschlagenen Versuchen anhalten und `/deep <ID>` empfehlen. Keine Subagenten.
