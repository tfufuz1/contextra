---
title: "Contextra – Dokumentation"
kind: meta
status: normativ
---

# Contextra – Dokumentation

Dieses Verzeichnis enthält die Spezifikation, die Entscheidungen, den Umsetzungsstand und den Arbeitsplan. Die Dokumente sind so getrennt, dass sich Norm und Status nicht vermischen und jede Aussage an genau einer Stelle steht.

## Autoritätsreihenfolge

Bei Widerspruch gilt die niedrigere Nummer. Der Widerspruch wird im selben Schritt in der höheren Quelle behoben. Die Regel ist in [DEC-042](decisions/DEC-042.md) festgelegt und wird durch `tools/spec_lint.py` geprüft.

| Rang | Quelle | Rolle |
| --- | --- | --- |
| 1 | [decisions/](decisions/README.md) (Status `accepted`) | Entscheidungen mit Datum |
| 2 | [spec/](spec/architecture/overview.md) | Norm: Architektur, Store, Löschkette, Vector |
| 3 | `capabilities.toml` | Ring, Klasse und Abhängigkeitsobergrenze je Crate |
| 4 | Code am Stand der Spec-Basis samt grünen Tests | Ist-Zustand |
| 5 | `design/` | Konzeptentwürfe (im Repo derzeit nicht vorhanden) |
| 6 | [plan/](plan/roadmap.md) und [status/](status/gates.md) | Arbeitsplan und Umsetzungsstand |
| 7 | [analysis/](analysis/benchmark-evidence-2026-11-28.md) und [reference/](reference/agent-workflow.md) | Analysen, Prüfaufträge, Arbeitsanweisungen |

Die Spec-Basis ist Commit `d9ebd1192`. Der Umsetzungsstand trägt je Arbeitspaket das Feld `verified_at` mit dem Commit, an dem er zuletzt geprüft wurde.

## Struktur

```
docs/
├── README.md                   dieses Dokument
├── [CONVENTIONS.md](CONVENTIONS.md)              ID-Familien und Schreibregeln
├── [MIGRATION.md](MIGRATION.md)                alte → neue Kennungen
├── [CHANGELOG.md](CHANGELOG.md)                Änderungen an der Dokumentation
├── SPEC.md                     Wegweiser der aufgelösten MSA v2.0
├── decisions/                  DEC-NNN, eine Datei je Entscheidung
├── spec/                       Norm (ohne Status)
│   ├── architecture/           Überblick, Crates, Regeln, Locks, Durability
│   ├── store/                  Invarianten, Manifest-Format, Features, Crash-Matrix
│   ├── erasure/                Löschkette: Modell, Abnahme, Gates
│   └── vector/                 Invarianten, Dateiformat
├── status/                     Befunde und Umsetzungsstand, nie Norm
├── plan/                       Arbeitsplan, Arbeitspakete, Risiken, Verifikationsplan
│   └── wp/                     WP-ARC-*, WP-ERA-*, WP-STO-*, WP-VEC-*
├── reference/                  Arbeitsanweisungen, Prüfaufträge
└── analysis/                   Analysen (unverändert übernommen)
```

## Lesekarte

| Aufgabe | Lesen |
| --- | --- |
| Einstieg in ein Thema | diese Seite, dann der Abschnitt unten |
| Crate-Grenzen prüfen | [spec/architecture/crates.md](spec/architecture/crates.md) |
| Code-Regeln (Lints, Unsafe, Zeit, I/O, Fehler, Logging) | [spec/architecture/rules.md](spec/architecture/rules.md) |
| Lock-Reihenfolge | [spec/architecture/locks.md](spec/architecture/locks.md) |
| Schreibprotokoll, Temp-Dateien, Prüfsummen | [spec/architecture/durability.md](spec/architecture/durability.md) |
| Store-Invarianten | [spec/store/invariants.md](spec/store/invariants.md) |
| Manifest-Format | [spec/store/format.md](spec/store/format.md) |
| Löschkette (Modell, Treiber, Datenort) | [spec/erasure/model.md](spec/erasure/model.md) |
| Abnahme und Gates der Löschkette | [spec/erasure/verification.md](spec/erasure/verification.md) |
| Vector-Invarianten und Dateiformat | [spec/vector/invariants.md](spec/vector/invariants.md), [spec/vector/format.md](spec/vector/format.md) |
| Was ist im Code umgesetzt? | [status/](status/findings-store.md) (je Bereich) |
| Was ist als Nächstes zu tun? | [plan/roadmap.md](plan/roadmap.md) |
| Ein einzelnes Arbeitspaket | [plan/wp/](plan/wp) |
| Warum ist etwas so entschieden? | [decisions/](decisions/README.md) |
| Eine alte Kennung (`D-07`, `E-36`, `PA-12`) | [MIGRATION.md](MIGRATION.md) |
| Ein Prüfauftrag | [reference/pruefauftraege.md](reference/pruefauftraege.md) |

**Nie vollständig laden:** [analysis/crate-coupling-report.md](analysis/crate-coupling-report.md) (generiert, rund 190 KB). Zugriff nur gezielt per `rg` oder `sed -n`.

## Schreibregeln

- Normtexte enthalten keinen Status: keine Symbole für erfüllt oder offen, keine Commit-Hashes, keine Zeilennummern. Statusangaben gehören in `status/` oder in das Front-Matter-Feld `status` eines Arbeitspakets.
- Eine Invariante ist genau einmal definiert. Verweise darauf nutzen nur die ID.
- Entscheidungen werden nicht gelöscht. Eine überholte Entscheidung erhält `status: superseded` und `superseded_by`.
- Links sind relativ zur Datei. Die Kontrolle erfolgt über `tools/spec_lint.py`, das bei jeder Änderung unter `docs/` läuft ([DEC-041](decisions/DEC-041.md)).
