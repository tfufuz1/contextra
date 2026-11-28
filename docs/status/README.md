---
title: "Status des Umsetzungsstands"
kind: meta
status: informativ
---

# Status

Dieses Verzeichnis enthält, was im Code umgesetzt ist, was offen ist und welche Befunde gelten. Es enthält keine Norm. Die Norm steht unter [spec/](../spec/architecture/overview.md).

## Symbole

Symbole stehen nur hier und in Arbeitspaketen, nicht in Normtexten. Sie beschreiben den Zustand an einem Commit.

| Zeichen | Bedeutung |
| --- | --- |
| ✔ | am Code belegt (Datei oder Symbol) |
| ◐ | teilweise umgesetzt |
| ✖ | offen |
| [?] | statisch nicht entscheidbar; Prüfauftrag in [reference/pruefauftraege.md](../reference/pruefauftraege.md) |

## Dateien

| Datei | Inhalt |
| --- | --- |
| [findings-architecture.md](findings-architecture.md) | Abweichungen der Architektur (Crate-Grenzen, capabilities.toml) |
| [findings-erasure.md](findings-erasure.md) | Löschkette: Umsetzungsstand je Crate, offene Befunde, Nachträge |
| [findings-store.md](findings-store.md) | Store: Befunde `FND-STO-01` bis `FND-STO-21` |
| [findings-vector.md](findings-vector.md) | Vector: Befunde `FND-VEC-*` |
| [gates.md](gates.md) | CI-Gates: Ist gegen Soll |
| [risk-register.md](risk-register.md) | Risiken aus der Benchmark-Analyse |
| [korrekturen.md](korrekturen.md) | Errata und Korrekturen an den Eingangsdokumenten |
| [auszuege-aus-normtexten.md](auszuege-aus-normtexten.md) | Statusangaben, die beim Trennen aus Normtexten entfernt wurden |

## Pflege

Eine Statusangabe wird in dem Dokument geändert, das sie enthält. Der Stand wird im Arbeitspaket über `verified_at` mit dem Commit vermerkt, an dem er geprüft wurde. Befunde, die behoben sind, bleiben stehen und erhalten den Status ✔ mit dem Commit der Behebung.
