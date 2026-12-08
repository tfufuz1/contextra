---
description: Kleine Änderung ohne Logik (1 Datei, ca. 30 Zeilen) mit Haiku
argument-hint: <Auftrag>
model: claude-haiku-5-5
allowed-tools: Read, Edit, Bash(rg:*), Bash(tools/cc/gate.sh fast)
---

Auftrag: $ARGUMENTS

Schritte, genau in dieser Reihenfolge:
1. Betroffene Stelle mit `rg -n` finden und nur diesen Zeilenbereich lesen.
2. Nur die Änderung machen, die der Auftrag verlangt. Keine Umbauten.
3. Ausführen: `tools/cc/gate.sh fast`.
4. Antwort: ein Satz, was geändert wurde, und ob `fast` OK war.

Abbrechen und stattdessen `/st <ID>` empfehlen, wenn die Änderung `store`, `unsafe`, Locks oder Tests berührt oder mehr als eine Datei betrifft. Nichts anderes tun.
