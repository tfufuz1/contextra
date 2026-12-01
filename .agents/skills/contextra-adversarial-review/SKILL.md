---
name: contextra-adversarial-review
description: >-
  Use this skill before completing critical changes (Ring 0/1, WAL/LSM/MVCC,
  lock ordering, unsafe blocks, persistence formats, or public ports) to run an
  adversarial Maker-Checker review in a fresh subagent context.
---

# Contextra Adversarial Review (Maker-Checker)

Kritische Änderungen werden vor Abschluss durch einen **separaten Subagenten mit frischem Kontext** adversarial geprüft und gegengezeichnet (`VERDICT: COUNTERSIGNED` oder `VERDICT: VETO`).

## 1. Wann Pflicht vs. Optional

- **Pflicht:** Änderungen an Schreib-/Recovery-Pfaden (WAL, Flush, Manifest, Compaction), Lock-Ordnung, `unsafe`-Blöcken (`sys`/`simd`), Persistenzformaten oder öffentlichen Ports (`contextra-ports`, `contextra-types`).
- **Optional:** Reine Doku-Updates, Test-Erweiterungen ohne Produktionsänderung.

## 2. Aufruf-Protokoll (`invoke_subagent` mit `research`)

Wichtig für **Fresh Context**: Der Checker erhält **nur** den `git diff` des Pakets, die betroffenen Abschnitte aus `docs/SPEC.md` und die Prüfpunkte unten — **nicht** die Argumentation oder Chat-Historie des Makers.

### Kopierbares Checker-Briefing

```text
Rolle: Adversarialer Principal Rust Reviewer (Maker-Checker).
Prüfe ausschließlich den folgenden `git diff` gegen die genannten Vorgaben in `docs/SPEC.md` und `capabilities.toml`:

Prüfpunkte:
1. Stille Fehlerunterdrückung / Fail-Open (z. B. `let _ =`, `unwrap_or_default`, verschlucktes `fsync`/`Poisoned`).
2. Lock-Inversionen, `.await` unter Sync-Lock oder nicht-cancel-sichere Drop-Guards.
3. Snapshot-Isolation-Brüche (`u64::MAX`, ungepinnte Reads) oder fehlende Rollback-Pfade.
4. Test-Overfitting (prüft der Test nur einen Mock statt der realen Invariante?).
5. Verletzung von Ring-Grenzen (`capabilities.toml`), Zero-Panic (`R-1`) oder P28-Determinismus (`Clock`/`Rng`/`BTreeMap`).

Antworte ausschließlich mit:
- `VERDICT: COUNTERSIGNED` + Liste der geprüften Invarianten, ODER
- `VERDICT: VETO` + konkretem `Datei:Zeile`-Beleg und Reproduktionsszenario.
```

## 3. Umgang mit `VERDICT: VETO`

Bei `VETO` behebt der Maker jeden benannten Befund, führt `./scripts/verify.sh` erneut aus und startet danach einen frischen Checker-Durchlauf, bis `VERDICT: COUNTERSIGNED` vorliegt.
