# D-224 — Löschkette hat oberste Priorität, Physical AI ist zurückgestellt

**Status:** Angenommen 2026-12-24 (Weisung des Besitzers) · **Ergänzt:** `D-193`, `D-197`, `D-203`, `D-222` · **SPEC:** §2, §9.2.1, §10

## Kontext
Die Dokumentation führte zwei gleichrangige Einsatzwelten: lokales DSGVO-RAG und Physical AI. Das Audit am Stand `a183a5d01` zeigt, dass die Löschkette, das Kernversprechen des Produkts, noch Lücken hat (Befunde F1 bis F7 in der Wurzel-`BACKLOG.md`). Weisung des Besitzers: Der Fokus auf Physical AI entfällt; eine sichere, stabile, saubere Löschung ohne Reste hat oberste Priorität.

## Festlegung
1. Produktkern ist eingebettetes DSGVO-RAG mit sicherer, stabiler und vollständiger Löschung. Physical AI ist keine Ausrichtung mehr.
2. Release 1.1 (Physical-AI-Profil, C-ABI, Weltmodell und Kognition) samt Gate B ist zurückgestellt, ohne Zusage und ohne Termin. Einträge mit Priorität P3 sind keine Freigabebedingung. Was davon dem RAG-Kern dient, braucht eine eigene Entscheidung, um zurückzukehren.
3. Arbeit an der Löschkette geht jeder anderen P0- und P1-Arbeit vor.
4. „Keine Reste“ ist durch die Kriterien `L-1` bis `L-9` in `SPEC §9.2.1` festgelegt. Sie sind Release-Gate für 1.0 (Gate A, A-9). Sie beschreiben das Soll; der Ist-Stand steht in Backlog und SPEC.
5. Vorhandener Code bleibt unverändert, auch die für Physical AI vorbereiteten Typen, Ports und Profile. Diese Entscheidung entfernt nichts.
6. Die Garantiegrenze aus `SPEC §9.2` Nr. 7 bleibt unverändert.
7. Freigaben von Sicherungen bleiben an die Löschliste gebunden (`E-9`, `D-193`), unabhängig vom Release.

## Überholt
Die folgenden Entscheidungen bleiben als Text unverändert. Überholt ist:

- `D-180`: die Ausrichtung als Dual-Purpose-Produkt. Ein Kern, die vier Erweiterungsnähte und `INV-ROB-1` gelten weiter.
- `D-195`: die Zusage von Release 1.1 und seines Gates. Die Stufung von 1.0 gilt weiter.
- `D-200`: die Dual-Purpose-Begründung. Die Nähte und das EPAG-Verfahren gelten weiter.
- `D-186` bis `D-190`, `D-204`, soweit sie 1.1-Termine setzen: Die Verträge bleiben als Entwurf erhalten.

## Abnahme
`SPEC §10` Gate A einschließlich A-9; `tools/checks/docs_consistency.py` grün.
