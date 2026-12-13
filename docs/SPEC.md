# Contextra – Master-Spezifikation (MSA v6.0)

*Stand 13.12.2026 · v6.0 = v5.0 + Rev. 14 (`D-153`…`D-170`): Die Produktspezifikation `docs/PRODUKTSPEZIFIKATION.md` (PS) ist Rang 1; diese SPEC führt die Architektur- und Engineering-Norm darunter · Register: `docs/ENTSCHEIDUNGEN.md` Rev. 14 · Versionshistorie: `docs/spec/01-auftrag-quellen.md`*

> **Aufgeteilt (2026-12-08).** Diese Datei ist nur der Index. Der normative Inhalt steht in den fünf Teilen unter `docs/spec/`. Verweise wie „`docs/SPEC.md` §6.9“ bleiben gültig: Die Tabelle unten nennt die Datei zum Abschnitt. Abschnitt direkt ausgeben: `tools/cc/spec.sh <Nr>`.

| Datei | Abschnitte |
| --- | --- |
| [`docs/PRODUKTSPEZIFIKATION.md`](PRODUKTSPEZIFIKATION.md) | **Rang 1:** Entscheidungen SE-01…SE-17, Befunde F-01…F-18, Text/Ingest/Löschung/Injection, CLI- und MCP-Vertrag, Gates, Phasen |
| [`docs/spec/01-auftrag-quellen.md`](spec/01-auftrag-quellen.md) | Versionshistorie, Verifikationsgrenze, §1 Produktauftrag, §2 Rangfolge |
| [`docs/spec/02-architektur-regeln.md`](spec/02-architektur-regeln.md) | §3 Crate-Karte/Ringe, §4 Regeln R-1…R-12 |
| [`docs/spec/03-dokument-store.md`](spec/03-dokument-store.md) | §5 Dokumentmodell/Löschung/Collections, §6 Store/WAL/MVCC/Ports/Checkpoint inkl. §6.9 |
| [`docs/spec/04-ingest-abruf.md`](spec/04-ingest-abruf.md) | §7 Ingest/Inferenz/Embeddings, §8 Hybrid-Suche/Vektor/Text/Graph/Packer/MCP |
| [`docs/spec/05-betrieb-ci-plan.md`](spec/05-betrieb-ci-plan.md) | §9 Ressourcen/Plattformen, §10 CI/Benchmarks/Abnahme/Messvorbehalte (§10.6), §11 Arbeitsplan, Anhang A |

## 0. Lesekarte

Ein Coding-Agent liest vor jeder Änderung **§1–§4 und §11**, den Abschnitt seines Arbeitspakets und die `PLAN.md` des betroffenen Crates (Rang 4, `D-106`).

| Thema | Abschnitt | Register |
| --- | --- | --- |
| Produkt, Zielgruppe, Nicht-Ziele | §1, PS §1–§2 | `D-153`, `D-154`, `D-61` |
| Rangfolge der Quellen | §2 | `D-106` |
| Crate-Karte, Ringe, Dispositionen, Rückbau, Archiv | §3 | `D-108`, `D-109`, `D-114`, `D-126`…`D-148` |
| Engineering-Regeln | §4 | `D-36`, `D-55`, `D-56`, `D-57` |
| Dokumentmodell, Löschung, Collections, Garantiegrenze | §5 | `D-01`, `D-06`, `D-34`, `D-49`, `D-98`, `D-99`, `D-101`, `D-102` |
| Store, WAL, MVCC, Ports, Checkpoint | §6 | `D-26`, `D-31`, `D-35`, `D-40`…`D-42`, `D-56`, `D-67`, `D-69` |
| **Commit- und Sichtbarkeitsmodell (Kern der Verschmelzung)** | **§6.9** | **`D-66`…`D-70`** |
| Ingest, Inferenz, Embedding-Ökonomie | §7 | `D-48`, `D-50`, `D-51` |
| Abruf: Hybrid-Suche, Vektor, Text, Graph, Kontext-Packer, MCP | §8 | `D-37`, `D-39`, `D-43`, `D-44`, `D-52`…`D-54`, `D-58`, `D-59`, `D-70`…`D-73`, `D-75` |
| Ressourcen, Plattformen, Betrieb | §9 | `D-55`, `D-57` |
| CI, Benchmarks, Abnahme | §10 | `D-38`, `D-45`, `D-59` |
| Messvorbehalte (Ziele mit Experiment) | §10.6 | `D-117`, `D-120`…`D-124` |
| Arbeitsplan | §11, PS §10 | `D-168` |
| Verschlüsselung at rest | §6.8 | `D-63` |
| Algorithmenkatalog (behalten, zurückholen, verwerfen) | §8.9 | `D-64` |

Generierte Berichte werden nicht eingecheckt; Werkzeuge schreiben nach `target/reports/` (`D-119`). `docs/research/` ist **informativ** (Rang 7, Index `docs/research/INDEX.md`); verbindlich ist nur, was §1–§11 oder das Register daraus übernehmen.
