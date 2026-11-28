---
title: "Status: Gates und CI"
kind: status
status: informativ
---

### 8.1 Ist gegen Soll

| Gate | Prüft | Ist am HEAD |
| --- | --- | --- |
| P Panic | `tools/zero_panic_analyzer.py` gegen `tools/baseline` | manuell, nicht in CI |
| B Budget | `tools/abhaengigkeits_budget.py` | manuell, nicht in CI |

**Ursache L1/U (DEC-037).** Das Root-`Cargo.toml` ist ein *virtuelles* Workspace (kein `[package]`, kein `[[test]]`); `tests/*.rs` im Root werden von Cargo nie kompiliert. `tests/arch` ist ein eigenes Package (`contextra-arch-tests`), steht aber nicht in `members`. Konsequenz: Das in den Erasure-Dokumenten als Pflicht genannte „`tests/layering.rs` grün“ ist heute nicht erfüllbar im Sinne einer Prüfung.
