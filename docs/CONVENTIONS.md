---
title: "Konventionen: IDs und Schreibregeln"
kind: meta
status: normativ
---

# Konventionen

Jede ID-Familie hat ein eigenes Präfix. Eine ID wird nie zweimal vergeben, auch nicht über Dateigrenzen hinweg. Die alten Kurzformen sind eingefroren und stehen nur in [MIGRATION](MIGRATION.md) und im Feld `aliases` der Entscheidungen.

| Präfix | Bedeutung | Ort der Definition |
| --- | --- | --- |
| `DEC-NNN` | Entscheidung (dreistellig, fortlaufend) | `decisions/DEC-NNN.md` |
| `RULE-NN` | Globale Code-Regel | `spec/architecture/rules.md`, `locks.md`, `durability.md` |
| `INV-<BEREICH>-…` | Invariante, z. B. `INV-M4`, `INV-IO1`, `INV-W3`, `INV-VEC-FSYNC-1` | genau eine Stelle im Bereichsdokument unter `spec/` |
| `FND-<BEREICH>-NN` | Befund oder Finding mit Schweregrad P0–P3 | `status/findings-<bereich>.md` und `status/risk-register.md` |
| `WP-<BEREICH>-NN` | Arbeitspaket | `plan/wp/WP-<BEREICH>-NN.md` |
| `CHK-NN` | Prüfauftrag | `reference/pruefauftraege.md` |
| `NCH-NN` | Nachtrag zur Löschkette (früher `A-1…A-8`) | `status/findings-erasure.md` |

## Bereiche

Die Bereichskürzel sind festgelegt: `ARC` Architektur, `ERA` Löschkette, `STO` Store, `VEC` Vector, `ENG` Engine, `BEN` Benchmarks, `GRA` Graph, `VER` Verifikation, `TXT` Text, `QUA` Qualität.

## Schweregrade

| Stufe | Bedeutung |
| --- | --- |
| P0 | Datenverlust, falsche Löschzusage oder Auslieferungsstopp |
| P1 | Korrektheit, Latenz, fehlender Nachweis, Härtung mit Korrektheitsfolge |
| P2 | Wartbarkeit, Messgüte, Hygiene |
| P3 | Beobachtung |

## Front Matter

Jede Datei unter `docs/` beginnt mit einem Front-Matter-Block. Pflichtfelder: `title`, `kind`, `status`. Arbeitspakete (`kind: wp`) tragen zusätzlich `id`, `verified_at` und `spec_basis`. `verified_at` ist `null`, solange ein Paket nicht gegen den Code geprüft wurde.

## Links

Links sind relativ zur Datei geschrieben. Verweise auf Dateien im Repo, die nicht existieren, werden nicht als Link gesetzt, sondern im Text als Code markiert.
