---
description: Führt ein Gate aus und berichtet knapp (Haiku, ohne Änderungen)
argument-hint: [fast|lint|arch|ci]
model: claude-haiku-5-5
allowed-tools: Bash(tools/cc/gate.sh:*)
---

Modus: $ARGUMENTS (Standard, wenn leer: `fast`)

1. Genau einen Befehl ausführen: `tools/cc/gate.sh <Modus>`. Bei `ci` ohne Zusatz.
2. Nichts ändern, nichts nachlesen außer dem angegebenen Log bei `FAIL`.
3. Bericht in höchstens 10 Zeilen: Modus, jeder Schritt mit OK oder FAIL, bei FAIL die wichtigste Fehlerzeile und den Log-Pfad.
