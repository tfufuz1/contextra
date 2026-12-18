# D-180 — Dual-Purpose-Architektur: DSGVO-RAG und Physical AI auf einem Kern

**Status:** Angenommen, revidiert 2026-12-16, 2026-12-17 (`D-207`) und 2026-12-18 (`D-208`) · **Löst ab:** — · **Ergänzt:** `D-171`, `D-200` · **SPEC:** §2, §5, §8

## Kontext
Contextra entstand ursprünglich als Robotik-Gedächtnissystem, wurde zwischenzeitlich stark auf lokales DSGVO-RAG gehärtet und dabei funktional reduziert. Ein separater Robotik-Fork oder ein pauschales Zurückholen historischer Crates (`archiv/v0`) würde die erreichten Härtungen (Single-WAL `MFW5`, `STORE_FORMAT = 8`, Zero-Panic-Gate, Lock-Rangordnung, Ring-Modell, `ErasureKernel`) beschädigen. Gleichzeitig sind zentrale Robotik-Algorithmen bereits im `HEAD` vorhanden (`ACORN`, `SQ8`, `Block-Max-WAND`, `search_stoppable`, `BootClock`, `DeadlineTimer`, `DecayFunction`, `contextra-graph`, `contextra-checkpoint` sowie der laufende `_ctx.relations`-Pfad in `contextra-engine`) oder gezielt aus verifizierten Git-Ankern per EPAG (`D-200`) portierbar.

## Optionen
- **A: Historische Robotik-Crates pauschal zurückholen.** Verworfen: bricht Single-WAL-Atomarität, Zero-Panic-Gate, Lock-Ordnung und Löschgarantien.
- **B: Getrennte Codebasen für DSGVO-RAG und Robotik.** Verworfen: doppelte Pflege des Speicherkerns und divergierende Sicherheitsgarantien.
- **C: Vertikale Verschmelzung auf einem gehärteten Kern mit vier kanonischen Nähten, Profilmatrix und Freigabestufen G0–G5.** Gewählt.

## Entscheidung
1. **Ein gemeinsamer Kern:** Lokales B2B-DSGVO-RAG und autarkes Physical-AI-Langzeitgedächtnis teilen sich genau ein transaktionales Fundament (**Ist:** `STORE_FORMAT = 8`, `MFW5`-WAL, `CSG2`-Segmente, `LsmStorage::submit_commit`, `CommitApplier`, `StoreErasureKernel`; **Soll bei Neubau nach Abnahme `D-207 §1.5`:** Format 9 Wert-Log, `Store::commit`, `IndexCache`).
2. **Vier kanonische Erweiterungsnähte (`D-200`):** Persistenz (`CommitApplier` + `_ctx.`), Lesen & Frist (`QueryScope` + `SearchBudget` + `SearchLimiter`), Löschen & Nachweis (`ErasureLayer` + `LayerScanner` + Provenienz-Kaskade) sowie Fassade & Profil (`I-FAS-2`-Sub-Handles + `DeploymentProfile`).
3. **Drei aufeinander aufbauende Releases (`D-195`):**
   - **Release 1.0:** Verified Core, Edge-Ready Storage & Compliance-Fundament.
   - **Release 1.1:** Physical-AI-Profil, gehärtete C-ABI (`contextra-ffi`), Relationen/Wissensgraph, Kalibrierung/Abstention und deterministische Kognition.
   - **Release 1.2:** Schatten-Adaptivität (`contextra-adapt`, korrigiert nach `D-204`) und Großskalierungs-Erweiterungen (`DiskANN`, `RaBitQ`, Stufe-2-Konsolidierung).
4. **Harte Echtzeit- und Sicherheitsgrenze (`INV-ROB-1`):** Contextra liegt **nie** im Regelkreis oder in einer Sicherheitsfunktion und erzeugt niemals Steuerbefehle.
5. **Externe ROS-2-Brücke:** Entsteht in einem eigenen Repository auf Basis der gehärteten C-ABI (`D-190`, `D-204`), mit ROS-2-Actions für langlaufende Vorgänge (`erase_subject`, `export`).
6. **Evidenzpflicht (G0–G5):** Keine adaptive oder kognitive Funktion wird Standard (`G5`), bevor sie gegen die einfachere Baseline auf realen Daten/Replays gemessen gewonnen hat (`G3`) und ≥ 14 Tage im Schattenbetrieb ohne Regression lief (`G4`, `INV-ROB-8`).

## Konsequenzen
- `docs/SPEC.md` ersetzt die rein DSGVO-fokussierte v7.3 sowie den unkorrigierten Entwurf in `docs/physical-ai/CONTEXTRA_SOLL_SPEZIFIKATION_v9.md` als alleinige normative Master-Spezifikation.
- Historische Algorithmen werden ausschließlich nach dem EPAG-Verfahren (`D-200`) wiederhergestellt.

## Abnahme
SPEC §10 (Gates A, B, C) und alle zugehörigen Architektur- und Konsistenz-Gates (`tests/arch`, `tools/checks/docs_consistency.py`) sind grün.
