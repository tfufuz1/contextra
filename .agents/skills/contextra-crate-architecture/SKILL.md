---
name: contextra-crate-architecture
description: >-
  Use this skill when adding or removing internal crate dependencies, modifying
  capabilities.toml or Cargo.toml workspace edges, consolidating crates (e.g., F3.1, F0.2),
  or verifying Ring 0-4 architectural boundaries and cycle freedom.
---

# Contextra Crate-Architektur & Ring-Governance

Normative Quellen: `capabilities.toml` (Ring `0→4`, `klasse` `A`/`B`/`C`/`T`, `may_depend_on`) und `docs/SPEC.md` §3.1.

## 1. Drei-Dateien-Regel für neue interne Abhängigkeiten (`AGENTS.md` Regel 2)

Jede neue Kante zwischen Contextra-Crates erfordert **im selben PR** drei synchrone Änderungen:
1. `capabilities.toml` (`may_depend_on` aktualisieren; Klasse `A` soll leer bleiben).
2. `docs/SPEC.md` §3.1 (Ring- & Abhängigkeitsmatrix nachführen).
3. `docs/SPEC.md` Anhang A (belegter Erratum-Eintrag mit `Datei:Zeile`).

## 2. Ring-Invarianten

- **Ring 0** (`contextra-types`, `contextra-ports`, `contextra-sync`, `contextra-mvcc`, `contextra-sys`, `contextra-simd`, `contextra-crypto`, `contextra-vector`, `contextra-text`, `contextra-graph`, `contextra-rank`): strikt frei von `tokio` und höheren Ringen.
- **Ring 1→4:** Abhängigkeitspfeile zeigen ausschließlich streng abwärts (keine Zyklen, keine Aufwärtskanten).
- **`unsafe`-Inseln:** Nur `contextra-sys` und `contextra-simd`.

## 3. Deterministische Prüfung (Tier-3 Helper)

Vor und nach Änderungen an `Cargo.toml` oder `capabilities.toml` ausführen:

```bash
bash .agents/skills/contextra-crate-architecture/scripts/check_crate_deps.sh [crate]
```

## 4. Validierung

- Prüfe Exit-Code `0` von `check_crate_deps.sh` (kein Zyklus, Budget geprüft).
- Bei Änderungen an `contextra-types` oder `contextra-ports` abschließend `./scripts/verify.sh --workspace` ausführen.
