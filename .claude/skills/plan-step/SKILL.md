---
name: plan-step
description: Nächsten offenen Schritt aus §10 der PLAN.md eines Crates holen und in 1–3 Briefs für impl zerlegen.
argument-hint: <crate, z. B. contextra-ports>
model: claude-sonnet-5-5
effort: low
---

Crate: $ARGUMENTS

1. `rg -n '^## ' crates/$ARGUMENTS/PLAN.md` (bzw. `tests/*/PLAN.md`, `benchmarks/*/PLAN.md`), dann nur §10 per `sed -n` lesen; ersten offenen Schritt wählen.
2. SPEC/Register nur gezielt: `tools/cc/spec.sh <Nr> --head 60`, `tools/cc/lookup.sh <ID>`. Bei Widerspruch gilt der höhere Rang; Plan im selben Commit korrigieren.
3. Fundstellen über Agent `scout` holen, nicht selbst breit lesen.
4. In Briefs (Skill `brief`) zerlegen. Nacheinander an `impl` geben, nie parallel auf dieselben Dateien.
5. Nach jedem `DONE`: Diff prüfen, bei Bedarf Agent `gate` (`arch`, `lint`).
6. Selbst nachtragen: PLAN.md §3 (E/C/T/M), §15 Änderungsprotokoll, ggf. §14-Partner.
7. Commit auf `main` (deutsche Nachricht), dann `/wrap`.
