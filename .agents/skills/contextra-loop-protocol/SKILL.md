---
name: contextra-loop-protocol
description: >-
  Use this skill when planning or executing multi-step work packages (R0-R4),
  delegating tasks to subagents with Task Packets, managing context compaction,
  or running progression testing across model generations.
---

# Contextra Loop-Protokoll & Fresh-Context-Steuerung

Die Einheit des Designs ist der **bounded Loop**, nicht der einzelne Prompt. Zustand lebt in Dateien und Git, nicht in der Chat-Historie.

## 1. Dreiphasen-Loop mit Fresh Context

1. **Research (nur lesen):** Betroffene Crates, `crates/<crate>/{AGENTS,STATUS,SPEC,API,PLAN}.md` und exakte Symbole per `rg`/`sed -n` klären.
2. **Plan (atomar):** Arbeitspaket aus `TASKS.md` wählen, Dateibesitz/Disjunktheit prüfen, Verifikations-Gate (`./scripts/verify.sh ...`) vorab festlegen.
3. **Implement (Test-first):** Bei Bugs zuerst roten Reproduktionstest schreiben, Fix umsetzen, `./scripts/verify.sh -p <crate>` bis `<promise>COMPLETE</promise>` ausführen.

## 2. Task-Packet-Template für Subagenten (`invoke_subagent`)

Jede Delegation enthält exakt diese fünf Felder:
- **Ziel & Paket-ID:** z. B. `R0.3a` / konkrete Teilaufgabe.
- **Erlaubte Dateien (Crate-Isolation):** explizite Pfadliste; fremde Crates bleiben unberührt.
- **Normative Quellen:** betroffene Abschnitte in `docs/SPEC.md` und `crates/<crate>/AGENTS.md`.
- **Verbote:** keine Spezifikations-Overrides, keine fremden Working-Tree-Dateien anfassen.
- **Abnahme:** exakter `./scripts/verify.sh`-Befehl, der `<promise>COMPLETE</promise>` liefern muss.

## 3. Action-Count Circuit Breaker & Loop-Muster

- **Zielkorridor:** 3–7 sinnvolle Aktionen pro Teilaufgabe.
- **Circuit Breaker:** Nach **> 12 Aktionen** ohne grünen Gate-Fortschritt sofort stoppen → Hypothese/Fehlerbild in `KNOWLEDGE.md` oder Blocker in `crates/<crate>/STATUS.md` sichern → mit frischem Kontext neu planen (kein Doom-Loop).

| Muster | Wann einsetzen |
|---|---|
| **Test-Driven** | Bugfixes (`S-xx`, `R-xx`, `M-xx`): roter Test → Fix → Gate grün |
| **Compiler-Driven** | Trait-/Port-Umbauten (`contextra-ports`, `contextra-types`) |
| **Explore → Narrow** | Flakes, Deadlocks, Contention-Analyse |
| **Maker-Checker** | Ring-0/1-Kernpfade, `unsafe`, Format-/Lock-Änderungen (`contextra-adversarial-review`) |

## 4. Zustandsdateien & Kompaktierung (< 60 % Kontext)

Sobald der Kontext ~60 % erreicht oder ein Paket endet:
1. `TASKS.md`: abgeschlossenes Paket entfernen (schrumpfend).
2. `PROGRESS.log`: eine verifizierte Zeile anhängen (append-only).
3. `KNOWLEDGE.md`: nur echte, bewiesene Fallen/Erkenntnisse ergänzen (wachsend, ≤ 200 Zeilen).
4. Crate-`STATUS.md`/`API.md`/`SPEC.md`: gemäß Crate-`AGENTS.md` synchronisieren.

## 5. Progression Testing (Modellwechsel-Audit)

Bei jedem Modellgenerations-Wechsel `AGENTS.md`, `CLAUDE.md` und Skills auditieren:
- Prüfen, welche Prosa-Guardrails das neue Modell nicht mehr benötigt oder bereits deterministisch durch `Cargo.toml`/`clippy.toml`/`verify.sh` erzwungen werden.
- Redundante Prosa-Verbote löschen; nur nicht-inferierbare Constraints behalten und gegen `./scripts/verify.sh --metrics` validieren.
