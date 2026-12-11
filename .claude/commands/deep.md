---
description: Tiefer Workflow für unbekannte Ursache, Nebenläufigkeit, WAL/MVCC, Loom oder mehr als 3 Dateien (Sonnet, effort medium)
argument-hint: <ID>
model: claude-sonnet-5-5
effort: medium
allowed-tools: Read, Edit, Grep, Bash(tools/cc/lookup.sh:*), Bash(tools/cc/spec.sh:*), Bash(tools/cc/gate.sh:*), Bash(rg:*), Bash(sed:*)
---

Befund: $ARGUMENTS

Beginne mit einem Plan von höchstens 15 Zeilen: Ursache vermutet, betroffene Dateien, Testweg, Risiken. Warte nicht auf Freigabe, wenn der Plan klar ist.

Danach wie `/st`:
1. `tools/cc/lookup.sh <ID>`, bei Architektur-Fragen gezielt `tools/cc/spec.sh <Nr> --head 60`.
2. Befund im Code prüfen, Ursache belegen.
3. Baseline mit `tools/cc/gate.sh test <filter>`.
4. Test zuerst, der rot ist.
5. Minimalen Fix umsetzen. Bei Nebenläufigkeit den Test mehrfach laufen lassen und `tools/cc/gate.sh ci loom` nennen.
6. `tools/cc/gate.sh fast`, `tools/cc/gate.sh lint`, `tools/cc/gate.sh arch`.
7. Bericht: geändert, geprüft, **nicht** geprüft, offen.

Keine Delegation an `impl` (zu riskant für diesen Pfad); `scout` und `gate` sind erlaubt. Nach zwei gescheiterten Versuchen anhalten und die Ursache in drei Zeilen melden.
