---
name: plan-step
description: Nächsten offenen Eintrag aus dem Backlog eines Crates holen und in 1–3 Briefs für impl zerlegen.
argument-hint: <B-xx oder Crate, z. B. contextra-ports>
model: claude-sonnet-5-5
effort: low
---

Auswahl: $ARGUMENTS

1. `python3 tools/backlog.py <crate>`; ersten freien Eintrag wählen, dann dessen Zeile und „Wissen für Änderungen“ in der `BACKLOG.md` des Crates lesen. Bei Kennungen mit Buchstaben auch den Vertrag in der Wurzel-`BACKLOG.md`.
2. SPEC und Entscheidungen nur gezielt: `tools/cc/spec.sh <Nr> --head 60`, `tools/cc/lookup.sh <ID>`. Bei Widerspruch gilt die Rangfolge aus `CLAUDE.md`.
3. Befund am Code prüfen (Agent `scout`). Ist er schon behoben, Zeile entfernen und enden.
4. In Briefs (Skill `brief`) zerlegen. Nacheinander an `impl` geben, nie parallel auf dieselben Dateien.
5. Nach jedem `DONE`: Diff prüfen, bei Bedarf Agent `gate` (`arch`, `lint`).
6. `BACKLOG.md` des Crates im selben Commit nachführen.
7. Commit auf `main` (deutsche Nachricht), dann `/wrap`.
