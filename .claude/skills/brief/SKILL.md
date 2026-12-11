---
name: brief
description: Vorlage für die Übergabe Planer → Agent impl. Nutzen, bevor impl gestartet wird.
user-invocable: false
---

# Brief an `impl`

`impl` sieht weder Gespräch noch CLAUDE.md noch Doku. Alles Nötige muss im Brief stehen, nichts Überflüssiges.

```
AUFTRAG: <1 Satz>
FERTIG WENN: <prüfbares Kriterium>
DATEIEN (nur diese): <pfad:zeile-zeile — Rolle> (1–3 Einträge)
KONTEXT: <relevante Signaturen/Typen, max. 15 Zeilen Code>
TEST ZUERST: <Testname, Datei, erwartete Assertion, warum heute rot>
FILTER: tools/cc/gate.sh test <filter>
REGELN: <betroffene IDs als Zitat, z. B. D-118 „keine neuen Aufrufer begin_transaction“>
VERBOTEN: <z. B. öffentliche API ändern, weitere Dateien>
```

Nicht an `impl` geben (stattdessen `/deep` im Planer): `crates/contextra-store/**` (WAL, txn, LSM, Aktor), Loom, `unsafe`, Locks/Nebenläufigkeit, Formatänderungen auf Platte, mehr als 3 Dateien.

Nach Rückgabe prüft der Planer: `git diff --stat`, gezielt die Hunks, bei Zweifel Agent `gate` mit `lint` oder `arch`. `BLOCKED` → Brief präzisieren (einmal) oder selbst/`/deep`.
