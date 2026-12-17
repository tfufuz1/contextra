# D-184 — Kaltstart und Speicherspitze: messen, dann Vollscan entfernen

**Status:** Angenommen, revidiert 2026-12-17: Stufen 3 und 4 ersetzt durch den Index-Cache aus `D-207` · Umsetzung `B-43`, `B-536` · **SPEC:** §5.2, §10

## Kontext
Ein Roboter muss nach Spannungsverlust schnell wieder arbeiten. Stand am HEAD (**Statisch geprüft**):
- Passt der Analyzer-Fingerabdruck, kommt der Textindex aus den Segmenten (`skip_text_rebuild` in `crates/contextra-engine/src/engine.rs`).
- Die Textanalyse läuft in Blöcken zu 2.048 Datensätzen. Damit ist ein Teil der Speicherspitze entfallen.
- `load_records` liest trotzdem weiter **alle** Datensätze, um Taint und Metadaten aufzubauen. Die Rohpaare liegen dabei vollständig im Speicher.
- Nach einem Absturz sind die Segmente nur nutzbar, wenn `artifacts_seq == applied_seq` gilt (`crates/contextra-store/src/manifest/state.rs`).

Die kursierenden Werte (11,5 s Kaltstart, 891 MiB RSS) stammen aus früheren Ständen und sind am HEAD **Ungeprüft**.

## Entscheidung
1. **Messen zuerst** mit `r1-measure`: sauberer Start, Start mit Log-Rest, RSS nach Öffnen, Ingest und 1.000 Abfragen. Wohin die Öffnungszeit geht, klärt M7 (`D-207` Abschnitt 5.2), bevor neuer Code entsteht. Erster Befund bei 10.000 Dokumenten: 325 ms, davon im Speicherkern nur rund 27 ms; der Rest ist Laden der Text- und Vektorindizes und der Datensatz-Scan der Engine. Diese Arbeit hängt nicht vom Kern ab.
2. **Scan ohne Sammeln:** Datensätze werden gestreamt, nicht als Liste gehalten.
3. **Index-Dateien sind ein Cache mit eigenem Stand.** Text, Vektor, Metadaten, Taint und Sichtbarkeit speichern je ihre `covered_seq`. Beim Öffnen wird ab diesem Stand nachgespielt. Die alte Bedingung `artifacts_seq == applied_seq` entfällt. Fehlt eine Datei, baut der Store sie aus dem Log nach.
4. **Nie ungefilterte Treffer.** Der Aufbau von Text- und Vektorindex darf im Hintergrund laufen; die Suche meldet dann `degraded_signals`. Taint, Rechte, Sichtbarkeit und Löschsperren sind dagegen vollständig, **bevor** der erste Treffer herausgeht. Solange sie fehlen, liefert die Suche nichts statt Ungeprüftes.

## Abnahme
Pflicht auf R1 bei 100.000 Chunks × 384 d: Kaltstart bis zur ersten Suche ≤ 5 s (Ziel ≤ 1,5 s), auch mit Log-Rest; RSS ≤ 1 GiB (Ziel `Edge` ≤ 400 MiB). Jede Teilmenge der Cache-Dateien darf fehlen, ohne dass sich ein Ergebnis nach dem Aufbau unterscheidet.
