---
title: "Master-Spezifikation (aufgelöst)"
kind: meta
status: index
---

# Master-Spezifikation — aufgelöst

Die MSA v2.0 ist aufgeteilt. Dieses Dokument bleibt nur als Wegweiser, damit bestehende Verweise aus dem Code (z. B. `docs/SPEC.md §7.7`) auflösbar bleiben. Einstieg: [README](README.md).

| Alter Abschnitt | Neuer Ort |
| --- | --- |
| §1 Systemüberblick | [spec/architecture/overview.md](spec/architecture/overview.md) |
| §2 Quellen und Rangfolge | [README](README.md) |
| §3.1–§3.2 Crate-Karte, Regeln | [spec/architecture/crates.md](spec/architecture/crates.md) |
| §3.3 Abweichung capabilities.toml | [status/findings-architecture.md](status/findings-architecture.md) |
| §4 R-1…R-4, R-6, R-7 | [spec/architecture/rules.md](spec/architecture/rules.md) |
| §4 R-5 Lock-Rangordnung | [spec/architecture/locks.md](spec/architecture/locks.md) |
| §4 R-8, R-9, §8.3 | [spec/architecture/durability.md](spec/architecture/durability.md) |
| §5.1, §5.2, §5.6, §5.7 | [spec/erasure/model.md](spec/erasure/model.md) |
| §5.2 ADR A–G | [DEC-023…DEC-029](decisions/README.md) |
| §5.3–§5.5 Umsetzungsstand, Befunde, Nachträge | [status/findings-erasure.md](status/findings-erasure.md) |
| §5.8, §8.2 Abnahme, Gates G-1…G-9 | [spec/erasure/verification.md](spec/erasure/verification.md) |
| §6.1 Invarianten | [spec/store/invariants.md](spec/store/invariants.md) |
| §6.2 Befundstatus | [status/findings-store.md](status/findings-store.md) |
| §6.3 Manifest-Format | [spec/store/format.md](spec/store/format.md) |
| §6.4 Arbeitspakete Store | [plan/wp/](plan/wp) (`WP-STO-*`) |
| §6.5, §6.6 Features, Crash-Matrix | [spec/store/features-and-io.md](spec/store/features-and-io.md) |
| §7.1 Befundstatus Vector | [status/findings-vector.md](status/findings-vector.md) |
| §7.2, §7.3 Entscheidungen, Invarianten | [spec/vector/invariants.md](spec/vector/invariants.md) |
| §7.4 Dateiformat v3 | [spec/vector/format.md](spec/vector/format.md) |
| §7.5 Arbeitspakete Vector | [plan/wp/](plan/wp) (`WP-VEC-*`) |
| §8.1 Ist gegen Soll | [status/gates.md](status/gates.md) |
| §9 Arbeitsplan | [plan/roadmap.md](plan/roadmap.md) |
| §10 Arbeitsanweisungen | [reference/agent-workflow.md](reference/agent-workflow.md) |
| Anhang A Errata | [status/korrekturen.md](status/korrekturen.md) |
| Anhang B Änderungen zu v1.1 | [CHANGELOG](CHANGELOG.md) |
| Anhang C Prüfaufträge | [reference/pruefauftraege.md](reference/pruefauftraege.md) |
