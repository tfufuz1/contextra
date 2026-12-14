# Research-Index (Rang 7, informativ)

*Stand 08.12.2026 · Register Rev. 13 · Die Berichte selbst bleiben unverändert. Verbindlich ist nur, was SPEC oder Register übernehmen (`D-106`). Kürzel `R1`…`R6` wie in `docs/entscheidungen/06-rev13-entscheidungen.md`.*

**Evidenzgrade (eigene Bewertung, nicht die der Berichte):** `A` belegt und repliziert · `B` plausibel, peer-reviewed oder mehrfach gestützt · `C` einzelne Quelle, meist Preprint 2026 · `D` Herstellerangabe. Viele Berichte vergeben sich selbst Grad `A` für Einzel-Preprints; das wird hier nicht übernommen.

**Gemeinsame Grenzen aller Berichte.** Keiner misst auf dem Referenzgerät R1 (4 Kerne, 8 GB RAM). Viele arXiv-IDs stammen aus 2026 und sind einzeln, nicht repliziert. Nur `R4` beschreibt eine ID-Prüfung gegen die arXiv-API. Kein Bericht hat Zugriff auf das eigene Goldset von Contextra.

| Kürzel | Datei | Zweck | Evidenzbasis | Qualität | Stützt | Widerlegt / relativiert |
| --- | --- | --- | --- | --- | --- | --- |
| `R1` | `Forschungsbericht_Contextra.md` | 63 Forschungsfragen zum HEAD `5bd83fabd`; 19 beantwortet, 44 offen; Experimentplan A2…K5 | arXiv-Stichproben, ehrliche Kennzeichnung offener Fragen | gut (B) | `D-120` (CC-Kandidat), `D-122` (Reparatur nach DiskANN-Art, Schwelle 10–20 %), `D-125` (Embeddings invertierbar), `D-121` (Teststärke) | `D-53` (20 000 ungemessen), SIEVE-Begründung, +0,02-Gate ohne Power |
| `R2` | `Contextra_ Rückholung verworfener Algorithmen.md` | Abgleich Spezifikation v15 gegen MSA v4.4; Rückholvorschläge Z1–Z11 | stützt sich auf die generierte Schnittstellenbeschreibung (`docs/research/archive/`) und viele 2026-Preprints | mittel (B/C) | `D-123` (präfixstabiler Packer, Marker-Fix), `D-121` (Power-Audit N ≈ 640–800), `D-124` (Z8 Rerank optional, Z10 `heading_path`) | `D-120` (Router Z2 verworfen), Z11 verworfen; Lizenzhinweis `jina` (CC-BY-NC) übernommen |
| `R3` | `arXiv-Evidenz_ Hybrid-Retrieval und Agentengedächtnis.md` | Entscheidungsmatrix, Streich- und Pflichtliste, Widerspruchsregister, Experimente E1–E10 | überwiegend Einzel-Preprints 2026, Selbstgrad `A` | mittel (C) | `D-121` (N = 450, t-Test + BH-FDR), `D-122` (Partial-Rebuild-Widerruf), `D-142` (wenige sichtbare Tools), `D-134` (Graph zurückstellen), `D-138` (kein Rewriter), `D-109` (kein Hardlink-Klon) | `D-124` (SPLADE verworfen in `R4`-Variante) |
| `R4` | `Evidenzbericht Retrieval-Engine (arXiv).md` | Antworten Q1–Q3, Top-10, Vertiefung A–K | IDs per arXiv-API aufgelöst, Zahlen nur aus Abstracts | gut (B/C) | `D-120`, `D-123` (Token-Faktor 3,0, Marker = Datamarking), `D-125` (physisches Überschreiben, Pre-Filter-Statistik), `D-133` (Überschriftenpfad) | `D-124`: RaBitQ-Rückholung zurückgestellt, Krypto-Shredding weiter verworfen, Wilcoxon-Empfehlung nicht übernommen (`D-121`) |
| `R5` | `Technische Literaturanalyse und Architekturempfehlungen für Contextra.md` | Antworten, Top-10, Experimente A4, D2, E5, E6, E8, K2 | viele konkrete Zahlen ohne Methodikabschnitt | mittel (C) | `D-120` (CC α ≈ 0,7 als Startpunkt), `D-121` (UND-Regel verwirft echte Gewinne), `D-124` (Kennungs-Tokenizer, BM25-Raster) | Embedder-Wechsel nur als Eval-Vergleich (`D-124`); Chunkgröße 120–200 Wörter nicht übernommen |
| `R6` | `literature_review_contextra.md` | erschöpfende Literaturrecherche A1–K5 | Mischung peer-reviewed (B) und Preprints (C) | mittel (B/C) | `D-120`, `D-124` (Kennungen, Abstention als Experiment), `D-125` (SSD/FTL-Grenze) | Rebuild-Schwelle 30–50 % (`D-122` wählt 20 %); Provence/ONNX nicht übernommen (`E-52`) |

**Archiv (`docs/research/archive/`, nur gezielt per `rg`):** `CONTEXTRA_SPEZIFIKATION_v15.md` (Vorgängerspezifikation, Quelle der Rückholvorschläge), `CONTEXTRA_INTERFACE_SPECIFICATION_20261208.md` (generierte Schnittstellenbeschreibung; Eingang von `R2`; nicht aktuell halten, `D-119`).

**Widersprüche zwischen den Berichten** und ihre Auflösung: Register Teil 7 §3 (`W-54`).

Außerhalb der Recherchereihe: `spec-haertung-optimierung.md` ist die Vorlage der „SPEC-HO“-Schritte in den `PLAN.md` (14.12.2026, informativ).
