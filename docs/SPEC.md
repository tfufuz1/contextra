# Contextra – Master-Spezifikation (MSA v4.4)

*Stand 08.12.2026 · v4.4 = v4.3 + Erratum `E-57` (Rev. 12, `D-98`…`D-103`, HEAD `d73cbe0c8`) · v4.3 = v4.2 + Erratum `E-56` (Rev. 11, `D-88`…`D-97`, HEAD `d73cbe0c8`) · v4.2 = v4.1 + Erratum `E-54` (finale Architektur-, Durability- und Konsistenz-Entscheidungen, `D-79`…`D-87`, HEAD `55e121e26`) · v4.1: HEAD `ad9f3cd99` · Status: normativ, 0 offene Fachfragen · Register: `docs/ENTSCHEIDUNGEN.md` Rev. 12 (`D-01`…`D-103`)*

> **Aufgeteilt (2026-12-08).** Diese Datei ist nur noch der Index. Der normative Inhalt steht unverändert in den fünf Teilen unter `docs/spec/`. Verweise wie „`docs/SPEC.md` §6.9“ bleiben gültig: Die Tabelle unten nennt die Datei zum Abschnitt. Abschnitt direkt ausgeben: `tools/cc/spec.sh <Nr>`.

| Datei | Abschnitte |
| --- | --- |
| [`docs/spec/01-auftrag-quellen.md`](spec/01-auftrag-quellen.md) | Versionshistorie, Verifikationsgrenze, §1 Produktauftrag, §2 Rangfolge |
| [`docs/spec/02-architektur-regeln.md`](spec/02-architektur-regeln.md) | §3 Crate-Karte/Ringe, §4 Regeln R-1…R-12 |
| [`docs/spec/03-dokument-store.md`](spec/03-dokument-store.md) | §5 Dokumentmodell/Löschung/Collections, §6 Store/WAL/MVCC/Ports/Checkpoint inkl. §6.9 |
| [`docs/spec/04-ingest-abruf.md`](spec/04-ingest-abruf.md) | §7 Ingest/Inferenz/Embeddings, §8 Hybrid-Suche/Vektor/Text/Graph/Packer/MCP |
| [`docs/spec/05-betrieb-ci-plan.md`](spec/05-betrieb-ci-plan.md) | §9 Ressourcen/Plattformen, §10 CI/Benchmarks/Abnahme, §11 Arbeitsplan, Anhang A |

## 0. Lesekarte

Ein Coding-Agent liest vor jeder Änderung **§1–§4 und §11** sowie genau den Abschnitt seines Arbeitspakets.

| Thema | Abschnitt | Register |
| --- | --- | --- |
| Produkt, Zielgruppe, Nicht-Ziele | §1 | `D-46`, `D-61` |
| Rangfolge der Quellen | §2 | – |
| Crate-Karte, Ringe, Rückbau, Archiv | §3 | `D-27`…`D-33`, `D-50`, `D-58`, `D-62` |
| Engineering-Regeln | §4 | `D-36`, `D-55`, `D-56`, `D-57` |
| Dokumentmodell, Löschung, Collections, Garantiegrenze | §5 | `D-01`, `D-06`, `D-34`, `D-49`, `D-98`, `D-99`, `D-101`, `D-102` |
| Store, WAL, MVCC, Ports, Checkpoint | §6 | `D-26`, `D-31`, `D-35`, `D-40`…`D-42`, `D-56`, `D-67`, `D-69` |
| **Commit- und Sichtbarkeitsmodell (Kern der Verschmelzung)** | **§6.9** | **`D-66`…`D-70`** |
| Ingest, Inferenz, Embedding-Ökonomie | §7 | `D-48`, `D-50`, `D-51` |
| Abruf: Hybrid-Suche, Vektor, Text, Graph, Kontext-Packer, MCP | §8 | `D-37`, `D-39`, `D-43`, `D-44`, `D-52`…`D-54`, `D-58`, `D-59`, `D-70`…`D-73`, `D-75` |
| Ressourcen, Plattformen, Betrieb | §9 | `D-55`, `D-57` |
| CI, Benchmarks, Abnahme | §10 | `D-38`, `D-45`, `D-59` |
| Arbeitsplan | §11 | `D-47`, `D-76` |
| Verschlüsselung at rest | §6.8 | `D-63` |
| Algorithmenkatalog (behalten, zurückholen, verwerfen) | §8.9 | `D-64` |

Große generierte Berichte (`docs/CONTEXTRA_INTERFACE_SPECIFICATION_*.md`, `docs/crate-coupling-report.md`) nie vollständig laden. `docs/concepts/*` ist **informativ**; verbindlich ist nur, was §1–§11 oder das Register daraus übernehmen.
