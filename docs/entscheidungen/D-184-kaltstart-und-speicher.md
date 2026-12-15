# D-184 — Kaltstart und Speicherspitze: messen, dann Rebuild entfernen

**Status:** Angenommen, Umsetzung `B-43` · **SPEC:** §5.1, §7

## Kontext
Ein Roboter muss nach Spannungsverlust schnell wieder arbeiten. Stand am HEAD (**Statisch geprüft**):
- Passt der Analyzer-Fingerabdruck, kommt der Textindex aus den Segmenten (`skip_text_rebuild` in `crates/contextra-engine/src/engine.rs`).
- Die Textanalyse läuft in Blöcken zu 2.048 Datensätzen. Damit ist ein Teil der Speicherspitze entfallen.
- `load_records` liest trotzdem weiter **alle** Datensätze, um Taint und Metadaten aufzubauen. Die Rohpaare liegen dabei vollständig im Speicher.
- Nach einem Absturz sind die Segmente nur nutzbar, wenn `artifacts_seq == applied_seq` gilt (`crates/contextra-store/src/manifest/state.rs`).

Die kursierenden Werte (11,5 s Kaltstart, 891 MiB RSS) stammen aus früheren Ständen und sind am HEAD **Ungeprüft**.

## Entscheidung
Feste Reihenfolge, jede Stufe nur bei verfehltem Ziel:
1. **Messen** mit `r1-measure`: sauberer Start, Start mit WAL-Rest, RSS nach Öffnen, Ingest und 1.000 Abfragen.
2. **Scan in Blöcken:** Rohpaare streamen statt sammeln. Formatneutral.
3. **Segmente auch mit WAL-Rest nutzen:** Segmentstand wiederherstellen, nur den Rest nachspielen.
4. **Taint und Metadaten als abgeleitetes Segment.** Das ändert das Plattenformat und darf nur zusammen mit `B-22` vor 1.0 kommen.

Ein Rebuild im Hintergrund mit vorläufigen Suchergebnissen ist **abgelehnt**, solange Taint noch fehlt: Ungeprüfte Treffer würden den Filter umgehen.

## Abnahme
Pflicht auf R1 bei 100.000 Chunks × 384 d: Kaltstart ≤ 5 s, auch mit WAL-Rest; RSS ≤ 1 GiB. Stufe 4 weist zusätzlich die Schreibverstärkung nach.
