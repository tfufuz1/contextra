# Recherchen: Index

Informativ (Rang 7 in `CLAUDE.md`). Recherchen liefern Thesen, keine Vorgaben. Verbindlich sind [`docs/SPEC.md`](../SPEC.md) und die [Entscheidungen](../ENTSCHEIDUNGEN.md). In den Recherchen vorgeschlagene Kennungen (etwa neue D- oder B-Nummern) haben im Repository **keine** Geltung.

## Speicherkern (ausgewertet in [`D-207`](../entscheidungen/D-207-store-kern.md))

| Dokument | Inhalt | Verwendet für |
| --- | --- | --- |
| [Neuentwurf Speicherkern für Physical AI und Agenten](<../Neuentwurf Speicherkern für Physical AI und Agenten.md>) | Befunde F01–F31 und N01–N10, Entwurf mit Wert-Log und Superblock | Grundgerüst des neuen Kerns, Abschnitt 2.4 |
| [Entwurf und Spezifikation von contextra-store v2](<../Entwurf und Spezifikation von contextra-store v2.md>) | Entwurf „AEGIS-KV“ mit zustandsloser Verschlüsselung je Block und Disk-IVF | Gegenentwurf zu E2, E5 und E6 |
| [Lösungsarchitektur für die acht ungelösten Kernprobleme](<../Entscheidungsreife Lösungsarchitektur für die acht ungelösten Kernprobleme von Contextra.md>) | Härtung des heutigen Kerns, Befunde SW-xx | Rückfall F1, `DurableFileWitness` |
| [Lösungsarchitektur für Contextra](<../Entscheidungsreife Lösungsarchitektur für Contextra.md>) | Abgleich von SPEC und Code, RAM-Modelle | Korrekturen in Abschnitt 0.2 |

## Audit-Berichte Dezember 2026 (ausgewertet in [`D-210`](../entscheidungen/D-210-tiefenaudit-konsolidierung.md))

| Dokument | Inhalt | Verwendet für |
| --- | --- | --- |
| [Tiefenaudit und Revisionspaket Format 8, 9S](<Contextra-Store Tiefenaudit und Revisionspaket Format 8, Format 9S und Master-Spezifikation v10.1.md>) | `D-NEU-1..12`, elf neue Invarianten | SPEC §4–§5, `Format_9S` |
| [Audit- und Spezifikationsbericht blinde Flecken](<Audit- und Spezifikationsbericht Schließung der blinden Flecken im Contextra-Speicherkern (Format 9S & SPEC v10.1).md>) | `B-1..B-10`, `Z-1..Z-10` | Reserve, `KeyVersion`, Bloom, `Pad`, `ErasureLedger` |
| [Einheitliche Spezifikation v11.0](<Contextra — Einheitliche Spezifikation (v11.0, nicht normativ).md>) | Zusammenführungsentwurf, **nicht normativ** (Chat-Artefakte, alte Reserveformel) | nur Steinbruch |
| [Speicherkern: Tiefenanalyse und Ursachenbeweis](<Contextra Speicherkern — Tiefenanalyse, Ursachenbeweis und Implementierungsarchitektur für Physical AI.md>) | Ursachenanalyse Speicherkern | `D-207` |
| [Wurzelkorrektur von 20 Schwachstellen](<Contextra Wurzelkorrektur von 20 Schwachstellen eines Physical-AI-Speicherkerns.md>) | `P01`–`P20` | `D-208` |

## Retrieval und Gedächtnis

| Dokument | Inhalt |
| --- | --- |
| [Evidenzbericht Retrieval-Engine (arXiv)](<Evidenzbericht Retrieval-Engine (arXiv).md>) | Literatur zu Retrieval-Verfahren |
| [arXiv-Evidenz: Hybrid-Retrieval und Agentengedächtnis](<arXiv-Evidenz_ Hybrid-Retrieval und Agentengedächtnis.md>) | Literatur zu Hybridsuche und Gedächtnis |
| [Graphfreie Alternativen zu GraphRAG](<Graphfreie Alternativen zu GraphRAG.md>) | Verfahren ohne eigenen Wissensgraphen |
| [Forschungsbericht Contextra](<Forschungsbericht_Contextra.md>) | Übergreifender Forschungsbericht |

## Markt und Physical AI

| Dokument | Inhalt |
| --- | --- |
| [Markt-, Wettbewerbs-, Hardware- und Go-to-Market-Analyse](<../Markt-, Wettbewerbs-, Hardware- und Go-to-Market-Analyse für Contextra (Stand Ende 2026).md>) | Markt, Wettbewerb, Hardware |
| [`docs/physical-ai/`](../physical-ai/README.md) | Abgeschlossene Analyse- und Entwurfsvorlagen |
