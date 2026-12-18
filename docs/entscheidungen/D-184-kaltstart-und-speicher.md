# D-184 — Kaltstart und Speicherspitze: messen, dann Vollscan entfernen

**Status:** Angenommen, revidiert 2026-12-17 (`D-207`) und 2026-12-18 (`D-208`) · Umsetzung `B-43e`, `B-547`, `B-350`, `B-536` · **SPEC:** §5.2, §5.7, §10.2 (Gate A-5)

## Kontext
Ein Roboter muss nach Spannungsverlust schnell wieder arbeiten. Stand am HEAD (**Statisch geprüft**):
- Passt der Analyzer-Fingerabdruck, kommt der Textindex aus den Segmenten (`skip_text_rebuild` in `crates/contextra-engine/src/engine.rs`).
- Die Textanalyse läuft in Blöcken zu 2.048 Datensätzen. Damit ist ein Teil der Speicherspitze entfallen.
- `load_records` liest trotzdem weiter **alle** Datensätze, um Taint und Metadaten aufzubauen. Die Rohpaare liegen dabei vollständig im Speicher.
- Nach einem Absturz sind die Segmente nur nutzbar, wenn `artifacts_seq == applied_seq` gilt (`crates/contextra-store/src/manifest/state.rs`).

Die kursierenden Werte (11,5 s Kaltstart, 891 MiB RSS) stammen aus früheren Ständen und sind am HEAD **Ungeprüft**.

## Entscheidung
1. **Messen zuerst** mit `r1-measure`: sauberer Start, Start mit Log-Rest, RSS nach Öffnen, Ingest und 1.000 Abfragen. Wohin die Öffnungszeit geht, klärt M7 (`D-207` Abschnitt 5.2), bevor neuer Code entsteht. Baseline 17.12.2026 bei 10.000 Dokumenten: `15,0 ms` (`lsm_open_close`), `301,2 ms` Clean Open, `2.758,1 ms` Crash Open (10k WAL-Frames); der Großteil entfällt auf Laden der Text-/Vektorindizes und den Datensatz-Scan der Engine — diese Arbeit ist Format-unabhängig (Spur A).
2. **Scan ohne Sammeln & Pipelined Replay (`B-547`):** Datensätze werden gestreamt, nicht als Liste gehalten. Profilabhängiges `WAL_CHECKPOINT_MAX_FRAMES` (`Micro 1_000 / Edge 2_000 / Standard 4_000`), `INSTANT_REPLAY_FRAME_LIMIT = 2_000` (+ `DegradedSignal::IndexCatchingUp`) und parallele `rayon`-Batch-Pipeline (`REPLAY_BATCH_FRAMES = 256` über `CommitApplier::replay_batches_parallel`) bei strikt sequenzieller `CommitSeq`-Apply-Reihenfolge.
3. **Index-Dateien sind ein Cache mit eigenem Stand (`B-43e` Spur A / `B-536` Format 9):** Text, Vektor, Metadaten, Taint und Sichtbarkeit speichern je ihre `covered_seq` + `fingerprint`. Beim Öffnen wird ab diesem Stand nachgespielt. Die alte Bedingung `artifacts_seq == applied_seq` entfällt. Fehlt eine Datei, baut der Store sie aus dem Log nach.
4. **Nie ungefilterte Treffer.** Der Aufbau von Text- und Vektorindex darf im Hintergrund laufen; die Suche meldet dann `degraded_signals`. Taint, Rechte, Sichtbarkeit und Löschsperren sind dagegen vollständig, **bevor** der erste Treffer herausgeht. Solange sie fehlen, liefert die Suche nichts statt Ungeprüftes.

## Abnahme
Pflicht auf R1/R2 bei 100.000 Chunks × 384 d (`SPEC Gate A-5`, `D-208`): Clean Open **`≤ 50 ms`** (`Edge`/`Standard`, Kern `≤ 15 ms` + Index `≤ 35 ms`) bzw. **`≤ 300 ms`** (`Micro`, Kaltcache), Crash Open (10k Frames) **`≤ 500 ms`**; RSS **`≤ 220 MiB` Ziel** (**`≤ 250 MiB` Hard-Gate**, Vektor-RAM `≤ 60 MiB` — real `56,5 MiB` für 100k×384d SQ8+HNSW, innerhalb `Edge`-Pool-Grenze `450 MiB` / `max_ram_mb 512 MiB`). Jede Teilmenge der Cache-Dateien darf fehlen, ohne dass sich ein Ergebnis nach dem Aufbau unterscheidet.
