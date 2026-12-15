# Contextra-Store: Wurzelursachen und Umsetzungsplan (am Code geprüft)

Dec 15, 2026 @Freddy

## Prüfstatus

Von sieben Befunden sind P1, P3, P4, P6 und P7 jetzt am Quelltext belegt, P3 zusätzlich durch einen ausgeführten roten Test; P2 ist im Mechanismus bestätigt, aber noch nicht reproduziert, und P5 bleibt offen.

- **Code-Basis:** Klon von `tfufuz1/contextra`, `main` @ `d702f223d` (Commit vom 2026-12-15 10:45, identisch mit dem Stand der Vorfassung).
- **Gelesen:** `lsm/ops/compaction.rs`, `lsm/ops/segment_merge.rs`, `lsm/recovery.rs`, `lsm/lock_order.rs`, `erasure/pending.rs`, `erasure/purge_segments.rs`, `io_seam.rs`, `io_seam/real_fs.rs`, `manifest/state.rs`, `contextra-engine/src/{engine.rs, apply/mod.rs, apply/views.rs, apply/vis_table.rs}`, `crash_prefix_enumeration.rs`, `CLAUDE.md`, `BACKLOG.md`, Teile von `docs/SPEC.md`.
- **Ausgeführt:** ein Test (`cargo test -p contextra-engine --lib --locked freeze_delta`) mit Rust stable 1.97.0. Die gepinnte Toolchain 1.89.0 ließ sich hier nicht laden, weil `static.rust-lang.org` im Netzwerk gesperrt ist.
- **Nicht ausgeführt:** Gesamt-Workspace-Build, beide Clippy-Läufe, Fault-Injection, Loom, Benchmarks. Der Patch `contextra_compaction_fix.patch` liegt weiterhin nicht vor. Alle Messwerte (Kaltstart 11,5 s, RSS 891 MiB, 7,4×) stammen aus den Berichten und sind ungeprüft.

Markierungen: **\[Verifiziert\]** = ausgeführt, **\[Code\]** = am Quelltext belegt, **\[Hypothese\]** = plausibel, per Test zu beweisen, **\[Messung nötig\]** = ohne Messung nicht entscheidbar.

## Befundlage nach Prüfung am Code

Die Wurzelursachen aus der Vorfassung halten stand; sechs Punkte waren zu präzisieren oder zu korrigieren (Liste unter der Tabelle).

| # | Problem | Wurzelursache | Status |
| --- | --- | --- | --- |
| P1 | Merge-Ausgabe wird vom Sweep gelöscht | Dateibesitz wird per Verzeichnis-Scan bestimmt, nicht per Manifest; der Merge schreibt außerhalb des `flush_mutex` | \[Code\] bestätigt |
| P2 | Namenskollision von Merge-Segmenten nach Neustart | Zähler startet bei 0, der Name enthält nur `artifacts_seq`, `slot_lo`, `merge_no`; `write_atomic` überschreibt | \[Code\] Mechanismus bestätigt, Erreichbarkeit per Test zu beweisen |
| P3 | `freeze_delta…`-Test rot | Test stammt aus der Zeit vor `B-24`, kein MVCC-Fehler | \[Verifiziert\] rot bei `mod.rs:703`, links 1, rechts 2 |
| P4 | Kaltstart O(N) | Textsicht, Taint und Metadaten entstehen beim Öffnen aus allen Datensätzen | \[Code\] bestätigt |
| P5 | RSS etwa 7× Rohdaten | `pairs`, `live` und `analyses` liegen beim Öffnen gleichzeitig im Speicher; Anteil am Gesamtwert unbekannt | \[Messung nötig\] |
| P6 | Crash-Gate „jeder Byte-Offset“ fehlt | Der Präfix-Test schneidet an 20 Stellen | \[Code\] bestätigt |
| P7 | Spec-Hygiene | `STORE_FORMAT`, `MAX_SEARCH_K`, `erase_reserve` weichen zwischen Code und Doku ab | \[Code\] bestätigt, Details unter P7 |

**Präzisierungen gegenüber der Vorfassung**

1. **P1, Stufe 1:** Die Endung `.csg.inflight` wird vom Open-Sweep nicht entfernt. `recovery.rs:376` nutzt dasselbe `is_derived_file`, das nur `.csg`, `.bin`, `.vseg` und `.tseg` kennt. Empfohlen ist deshalb ein Staging-Verzeichnis mit eigener Aufräumregel beim Öffnen.
2. **P1, Stufe 2:** Die Manifest-Prüfung im `drain_pending` schützt nur Dateien, die schon referenziert sind. Eine noch laufende, unreferenzierte Merge-Ausgabe schützt sie nicht. Ihr Nutzen liegt bei wiederverwendeten Namen (P2).
3. **P2:** Die Vorfassung nannte den Inhalts-Hash im Namen als Fix. Er reicht nicht: Ein veralteter Eintrag in `pending-delete.list` löscht auch eine gleichnamige Datei mit gleichem Inhalt. Der Name muss beim Veröffentlichen unter `flush_mutex` auf Eindeutigkeit geprüft werden.
4. **P4:** `restore` ignoriert die gespeicherten Postings heute bewusst (`apply/mod.rs:448`). Die Aussage „`restore` nutzt `text_postings`“ beschreibt den Zielzustand. Außerdem greift der schnelle Pfad nur, wenn `artifacts_seq == applied_seq` ist (`manifest/state.rs:175`); nach einem Absturz mit WAL-Replay bleibt es beim Vollscan.
5. **P4:** Die Analyse läuft bereits parallel (`par_iter`, `engine.rs:387`). Mehr Threads bringen also keinen weiteren Gewinn.
6. **P7:** `STORE_FORMAT = 8` ist laut `BACKLOG.md` (`B-20`, `B-21`, Commit `46836d698`) beabsichtigt. Veraltet sind `CLAUDE.md`, `README.md` und die geschützte `docs/SPEC.md`, nicht der Code. `MAX_SEARCH_K` gibt es dreimal, nicht zweimal.

## P1: Der Sweep löscht die Merge-Ausgabe (Durability)

Ein Flush-Commit kann eine fertig geschriebene, aber noch nicht im Manifest stehende Merge-Datei löschen; danach referenziert das Manifest eine fehlende Datei. Die Ursache ist, dass es zwei Wahrheiten über Dateibesitz gibt (Manifest und Verzeichnisinhalt) und der Merge als einziger Schreiber zwischen beiden arbeitet.

**Mechanismus \[Code\]**

1. `merge_window` schreibt das neue `.csg` per `write_atomic` (`segment_merge.rs:317`) ohne `flush_mutex`.
2. Ein Flush-Commit hält `flush_mutex` bis zum Ende von `FlushCommit::run` und ruft nach dem Manifest-Commit `cleanup_obsolete_artifacts` auf (`compaction.rs:811`, Funktion ab Zeile 735).
3. Der Sweep listet das Verzeichnis und löscht jede Datei mit `is_derived_file(name) && !keep.contains(name)` über `PendingDelete`. `keep` stammt aus den Artefakten dieses einen Flushs (`derived_artifact_names`, `compaction.rs:601`), nicht aus dem aktuellen Manifest.
4. Die Merge-Datei ist abgeleitet (`.csg`) und nicht in `keep`; sie wird gelöscht.
5. `commit_window` nimmt danach `flush_mutex` (`segment_merge.rs:174`), findet das Fenster unverändert und hängt die Referenz an. Die Datei fehlt.

**Andere Schreiber:** `write_fused_artifacts` (Flush und Purge-Flush) läuft unter dem Flush-Lock. Bei `purge_segments.rs:243`, `purge_lsm.rs:460` und `cutover.rs:91` steht der Lock-Erwerb vor dem Schreiben, bei `purge_segments.rs` auch per Lesen bestätigt (Schreiben ab Zeile 267). Für `purge_lsm.rs` und `cutover.rs` ist pro Datei noch zu bestätigen, dass jeder Schreibzugriff nach dem Lock liegt. Der Merge ist heute der einzige exponierte Schreiber. Der Sweep trifft aber auch `time_index-`, `actor_state-`, `vis_table-` und `hnsw-*.bin`; jeder künftige Schreiber außerhalb des Locks erbt den Fehler.

**Lösung in drei Stufen**

- **Stufe 0, Hotfix:** Den vorhandenen Patch (Register für laufende Dateien) nach Review übernehmen, sobald er vorliegt. Er behebt das Symptom, fügt aber eine dritte Wahrheit hinzu, an die jeder Schreiber denken muss.
- **Stufe 1, strukturell, empfohlen: Zwei-Phasen-Publikation über ein Staging-Verzeichnis.**
  1. Der Merge schreibt nach `<data_dir>/staging/` (nicht rekursiv gelistet, der Sweep sieht es nie).
  2. `commit_window` prüft unter `flush_mutex` das Fenster, wählt den endgültigen Namen (siehe P2), benennt per `rename` nach `data_dir` um und führt `sync_dir` aus. Erst dann folgt der Manifest-Eintrag.
  3. Schlägt der Manifest-Eintrag fehl, wird die umbenannte Datei best effort entfernt; sonst räumt sie der nächste Sweep ab.
  4. Beim Öffnen wird `staging/` geleert, in einer eigenen Regel neben der Open-Inventur (`recovery.rs:371`), nicht über `is_derived_file`.

  Absturzfenster: vor dem Rename bleibt ein Rest in `staging/`; zwischen Rename und Manifest eine unreferenzierte `.csg`, die die Open-Inventur entfernt; nach dem Manifest veraltete Eingaben, die Inventur und nächster Sweep entfernen. Vorab prüfen, wie die Fault-Injection-VFS `rename` zwischen Verzeichnissen abbildet (`io_seam.rs:316`). Danach entfällt das Register aus Stufe 0.
- **Stufe 2, Verteidigung in der Tiefe:** `drain_pending` überspringt vor `remove_file` jeden Pfad, den ein Manifest-Snapshot noch referenziert, und loggt einen Fehler. Das fängt wiederverwendete oder veraltete Namen (P2), schützt aber keine unreferenzierte laufende Datei; dafür ist Stufe 1 nötig. `PendingDelete::state` ist ein `tokio`-Mutex außerhalb der Rangtabelle (`lock_order.rs`), und `drain_pending` hält ihn über Datei-I/O; der Snapshot wird deshalb vorher geholt. Ob `state_snapshot` den Manifest-Lock (Rang 800) nimmt, ist vor der Umsetzung zu prüfen (`R-5`).

**Tests**

- Deterministischer Interleaving-Test: Merge-Write, Flush-Commit mit Sweep, Merge-Commit. Er muss ohne Fix rot sein (`R-12`) und nach Stufe 1 grün.
- Loom-Modell mit den Akteuren Merge, Flush mit Sweep und Pending-Drain im bestehenden `loom_gate`.
- Fault-Injection: Absturz an jedem Schritt der Publikation, danach Öffnen und `doctor`; Erwartung: Manifest referenziert nur vorhandene Dateien.
- Soak: Prozess-Repro mit 100k Dokumenten, 10 von 10 Läufen grün.

## P2: Namenskollision von Merge-Segmenten nach einem Neustart

Nach einem Neustart kann ein Merge einer bereits referenzierten Eingabedatei exakt den eigenen Ausgabenamen geben, die Eingabe überschreiben und die frische Datei anschließend selbst löschen. Der Mechanismus ist im Code bestätigt; ob er in der Praxis auftritt, entscheidet ein Test.

**Mechanismus \[Code\]**

- Der Zähler startet bei jedem Öffnen bei 0 (`recovery.rs:623`).
- Der Name lautet `{tag}-t…-c…-g…-s{artifacts_seq:020}-l{slot_lo:010}-m{merge_no:04}.csg` (`segment_merge.rs:310`), mit `merge_no = n % 1_000_000` (Zeile 145). Der Zähler wird auch für SST-Namen und Purge-Kopien verbraucht.
- `replace_artifacts_entries` behält `artifacts_seq` (`manifest/state.rs:209`). Das Merge-Ergebnis erbt `slot_lo` des ersten Eingabesegments (`segment_merge.rs:308`); ein späteres Fenster kann dort wieder beginnen.
- `write_atomic` schreibt in eine Temp-Datei und benennt per `rename` über das Ziel (`real_fs.rs:96`). Es überschreibt also still.
- `commit_window` findet das Fenster über Struktur-Gleichheit der `SegmentRef` (`segment_merge.rs:179`). Die alten Referenzen im Manifest passen weiter, der Commit läuft durch, und `remove_after_commit(inputs)` löscht danach den Pfad, der jetzt die neue Datei ist. Das Manifest zeigt auf eine fehlende Datei.

**Erreichbarkeit \[Code-Schluss, nicht ausgeführt\].** Alle drei Bedingungen müssen zusammentreffen:

1. Ein Neustart liegt zwischen zwei Merge-Fenstern derselben Kette, ohne dass ein nicht-leerer Flush `artifacts_seq` verändert hat. Das ist möglich, weil die Schleife `cancel` und `paused` nur zwischen Fenstern prüft und bei aktivem Löschauftrag abbricht (`segment_merge.rs:120-126`), und weil `flush` den Merge auch nach dem Früh-Return eines leeren Flushs anstößt (`compaction.rs:56-61`, `78-80`).
2. Das zweite Fenster beginnt beim selben `slot_lo`.
3. Der Zähler steht wieder auf dem Wert des früheren Merges. Der Test setzt ihn dafür direkt; `lsm/tests/flush_tests.rs:228` greift bereits auf `segment_counter` zu.

Die Klasse ist dem Projekt bekannt: `next_rewritten_name` (`purge_segments.rs:117`) wurde für dasselbe Neustart-Problem der Purge-Kopien geschrieben, prüft aber nur gegen die eigene Eingabe.

**Beweis zuerst.** Test mit Kette über `MAX_SEGMENT_CHAIN` (8) hinaus, einem Fenster, Schließen, Öffnen, Zähler auf den früheren Stand, zweitem Fenster. Prüfungen: alle Namen im Manifest eindeutig, alle referenzierten Dateien vorhanden, `doctor` grün. Ohne Fix muss er rot sein.

**Fix ohne Formatänderung.** Der endgültige Name wird erst beim Veröffentlichen gewählt, unter `flush_mutex` (der Rename-Punkt aus P1, Stufe 1): Kandidat erhöhen, bis er weder im Manifest steht, noch im Verzeichnis existiert, noch in `pending-delete.list` vorkommt. Das deckt Neustart, die Rückkehr des Zählers nach `% 1_000_000` und Purge-Kopien mit ab. Ergänzend wird derselbe Wähler für Flush-Segmente und Purge-Kopien verwendet, damit es genau eine Stelle für Namen gibt.

**Alternative mit Formatänderung:** ein persistierter, monotoner `next_segment_id` im Manifest. Das berührt `STORE_FORMAT` und braucht Freigabe; es ist nur nötig, wenn Namen über die gesamte Lebensdauer des Stores eindeutig sein sollen.

## P3: Test `freeze_delta_contains_only_changes_since` ist veraltet

Der Test ist rot, weil er eine Erwartung aus der Zeit vor `B-24` enthält; die Snapshot-Konsistenz ist nicht betroffen.

**\[Verifiziert\]** `cargo +stable test -p contextra-engine --lib --locked freeze_delta` (Rust 1.97.0 statt der gepinnten 1.89.0) liefert 1 bestanden, 1 fehlgeschlagen. `apply::freeze_delta_tests::freeze_delta_contains_only_changes_since` bricht bei `crates/contextra-engine/src/apply/mod.rs:703` ab: links 1, rechts 2. Die vorherigen Zusicherungen des Tests (Delta `(2,3]` ohne Vektor, `vis_entries` mit dem retirten Slot 0) laufen durch.

**Ursache \[Code\].** `freeze` nimmt Slots, die zum Stand `seq` bereits retired sind, nicht in den Segmentinhalt auf (`views.rs:466-472`, `B-24`). Sichtbarkeit ist `ins <= s < ret` (`vis_table.rs:108`). Slot 0 wird bei Seq 3 retired, ist bei `freeze_at(3)` also unsichtbar; richtig ist ein Vektor. `BACKLOG.md` führt `B-24` als erledigt in `a5bc658a0`.

**Fix**

1. Erwartung bei `mod.rs:703` auf 1 ändern und `freeze_at(2)` mit 2 Vektoren ergänzen. Das schwächt den Test nicht ab, weil die Erwartung auf einer bewussten Entscheidung (`B-24`) beruht.
2. Property-Test: Für jede Seq in `1..=n` entspricht die Menge der Vektor-Slots in `freeze_at(seq)` genau der Menge der Slots mit `visible(slot, seq)`, und `freeze_delta(a, b)` ist bei Einfügungen konsistent mit `freeze_at(b)` minus `freeze_at(a)`.
3. Nach der Änderung einmal mit der gepinnten Toolchain 1.89.0 laufen lassen (CI); der Befund ist nicht toolchainabhängig, aber der Nachweis soll auf der Projekt-Toolchain stehen.

## P4 und P5: Kaltstart und Speicher

Die Rebuild-Strategie beim Öffnen ist die Wurzel des Kaltstarts, kein Tuning-Problem; für den Speicher ist die Ursache offen, der Code nennt aber einen konkreten Kandidaten.

**P4 Befund \[Code\]**

- `reload_manifests` (`engine.rs:325`) scannt je Collection alle Dokument-Manifeste und ruft dann `load_records` (`engine.rs:351`).
- `load_records` liest per Präfix-Scan alle Datensätze (`scan_prefix_tracked`, Zeile 367), dekodiert sie, sammelt `tainted` und `MetadataIndex` und analysiert jeden sichtbaren Text neu (`par_iter`, Zeile 387).
- `restore` ignoriert die gespeicherten Postings bewusst, damit die Textsicht dem aktuellen Analyzer folgt (`apply/mod.rs:448`).
- Der Restore-Pfad greift nur bei `artifacts_seq == applied_seq` (`manifest/state.rs:175`). Nach einem Absturz mit WAL-Replay wird weiter vollständig aufgebaut.

**Lösung in Schritten**

1. **Analyzer-Fingerabdruck:** Konstante aus Version und Konfigurations-Hash in `contextra-text`, persistiert beim Textsegment. Jede Persistenz ist eine Formatänderung (CSG2-Header oder Flush-Artefakte) und braucht Freigabe.
2. **Öffnen mit passendem Fingerabdruck:** Postings und Dokumentlängen aus den Textsegmenten laden, kein Re-Analyze. Die Bausteine existieren: `decode_csg2_text` und `SegmentPostings::from_decoded`; der Test in `views.rs` (um Zeile 640-702) weist bereits bitgleiche BM25-Scores für „Segment plus Delta“ gegenüber dem Vollindex nach.
3. **Taint und Metadaten:** `load_records` liefert beides aus den Datensätzen. Ohne Persistenz bleibt der Vollscan bestehen. Erst klären, was `MetadataIndex` enthält; entweder als weiteres abgeleitetes Artefakt speichern oder aus dem Vis-/Gate-Zustand ableiten. Das ist der unsicherste Teil.
4. **Abweichender Fingerabdruck:** Rebuild wie heute, nur dann. Ein Hintergrund-Rebuild mit Status „Text-Index wird neu aufgebaut“ ist eine Verhaltensänderung und braucht eine Entscheidung.
5. **WAL-Lücke:** Segmentstand und `applied_seq` können auseinanderliegen; der Test muss genau diesen Fall abdecken (sauberes Schließen und Absturz getrennt messen).

**Abnahme:** 100k Chunks, Kaltstart bis zur ersten Suche: Pflicht höchstens 5 s, Ziel höchstens 2 s (`SPEC.md:147`), 1 s als Stretch. Die berichteten 11,5 s liegen über der Pflichtgrenze. Realistisch ist der Gewinn begrenzt, solange Taint und Metadaten per Scan kommen: Laut Callgrind-Bericht sind etwa 92 % der Zeit der Rebuild, die Ladezeit der Segmente ist ungemessen **\[Messung nötig\]**.

**Tests:** Äquivalenz „geladen gegen neu gebaut“ (identische Treffer und BM25-Scores auf einem Korpus), Analyzer-Wechsel erzwingt Rebuild, Absturz während des Rebuilds, korrupter Textsegment-Header fällt kontrolliert auf Rebuild zurück.

**P5 Befund \[Code\]:** In `load_records` liegen `pairs` (alle Schlüssel-Wert-Paare als Rohbytes), `live` (alle dekodierten Texte) und `analyses` (alle Analyseergebnisse) gleichzeitig im Speicher, bevor sie in die Textsicht wandern (`engine.rs:367-395`). Das erklärt einen Öffnungs-Spitzenwert, nicht den Wert im eingeschwungenen Betrieb; ob und wie viel davon die gemessenen 891 MiB ausmacht, ist offen.

**Vorgehen \[Messung nötig\]:** Zählender Allocator oder `dhat` mit Phasenmarken (nach Öffnen, nach Ingest, nach 1000 Abfragen) bei 40k und 100k Dokumenten, zuerst vor jeder Maßnahme. Danach wählen: Verarbeitung in Blöcken statt alles auf einmal (senkt den Spitzenwert, solange der Scan nötig ist) oder Wegfall des Scans durch P4. Abnahme laut `SPEC.md:146` bei 100.000 Chunks × 384 d: Pflicht höchstens 1 GiB, Ziel höchstens 512 MiB; der Zwischenwert für diese Arbeit wird nach dem Profil festgelegt. Die berichteten 891 MiB liegen unter der Pflichtgrenze, aber über dem Ziel.

## P6 und P7: Crash-Gate und Spec-Hygiene

Das WAL-Gate prüft heute nur 20 Schnittstellen; bei der Hygiene weichen drei Konstanten und die Format-Doku vom Code ab, und für zwei davon braucht es eine Entscheidung, bevor jemand etwas ändert.

**P6 Befund \[Code\].** `crash_prefix_enumeration.rs` schneidet eine WAL-Datei nach 5 Batches an `total_wal_bytes / 20` Stellen ab (`step = (total / 20).max(1)`). Es gibt keine Bitkipper und keine Varianten für AEAD, Segmentwechsel oder Gruppen-Commit. Der Test schreibt über den KV-Pfad `put`/`commit`, nicht über `submit_commit`, den laut `CLAUDE.md` der Engine-Schreibpfad nutzt.

**P6 Gate**

1. Frame-Varianten über `submit_commit`: ein Op, Batch, mit AEAD, mit Segmentwechsel, Gruppen-Commit mit mehreren Frames.
2. Je Variante das WAL bei **jedem** Offset `0..=len` abschneiden und zusätzlich an jedem Byte ein Bit kippen. Der Helfer `truncate_wal_file` in `tests/support` ist wiederverwendbar.
3. Orakel: Nach dem Öffnen ist jeder Commit vollständig sichtbar oder gar nicht; `CommitSeq` ist lückenlos; ein Torn Tail wird nach `WalTailPolicy` behandelt; ein CRC-Fehler mitten im Log schneidet nicht still ab.
4. In der schnellen CI eine Stichprobe, in der Release-Pipeline die volle Matrix. Das Gate wird einmal absichtlich rot gefahren (`R-12`). Die Laufzeit ist unkritisch (hunderte Öffnungen).

**P7 Befunde \[Code\]**

| Thema | Stand im Code | Stand in der Doku | Maßnahme |
| --- | --- | --- | --- |
| `STORE_FORMAT` | 8 (`manifest/core.rs:28`) | `CLAUDE.md:66` und `README.md:19` nennen 7; `SPEC.md:96-104` (geschützt) führt 7 als „Ist“ und 8 als Ziel; `BACKLOG.md:114` verbucht den Schnitt auf 8 als erledigt (`46836d698`) | `CLAUDE.md` und `README.md` angleichen; `SPEC.md` nach Freigabe; `docs_consistency.py` vergleicht künftig gegen die Konstante |
| `MAX_SEARCH_K` | dreimal: `contextra-types` 1.000 (`misc.rs:89`, genutzt von MCP, `search.rs:147`, `wand.rs`), `contextra-text` 10.000 (`types.rs:37`, als `LOCAL_MAX_SEARCH_K` exportiert), `contextra-vector` 10.000 (`types.rs:50`, geprüft in `index.rs:393` und `hnsw/core_search.rs`) | Der Name steht in `SPEC.md` nicht; der Wert 1.000 stützt sich auf `mcp_test.rs:792` und den Messbericht | Vertragswert festlegen; lokale Obergrenzen nur behalten, wenn sie bewusst größer als die API-Grenze sind, und dann umbenennen und dokumentieren |
| `erase_reserve` | `LsmConfig`-Default 0 (`config.rs:109`), Builder-Default `false` (`builder.rs:54`); nur CLI (`commands.rs:24`) und MCP (`mcp.rs:30`) rufen `with_erase_reserve(true)` | `SPEC.md` R-10: ohne Reserve bleibt es bei `Poisoned` | `SPEC.md` kennt keine Laufzeit-Profile, nur Cargo-Build-Profile (R-9); der Mechanismus für „Robotik/Edge erzwingt Reserve“ ist zu entscheiden |
| Flat-Schwelle | 30.720.000 Byte Budget geteilt durch 384 × 4 Byte = 20.000 Vektoren (`vector/index.rs:26-29`) | Wert stammt aus einer Messung bei 20k auf einer 2-vCPU-VM | Nicht ändern, bevor bei 5k, 10k, 20k, 50k, 100k mit voller Samplezahl auf einem Referenzgerät gemessen wurde |

Zu `erase_reserve`: Die Reserve ist `2 × DEFAULT_MAX_REWRITE_FILE_BYTES` (`segments.rs:13`). Ein Wechsel des Library-Defaults ändert den Platzbedarf auf jedem Gerät und ist daher eine Produktentscheidung, kein Hygienefix.

## Phasenplan, Freigaben und Risiken

Die Reihenfolge lautet: erst die Defekte als rote Tests beweisen, dann die Durability-Fixes, dann das Crash-Gate, dann Leistung, zuletzt Hygiene. Jede Phase endet mit der vollen CI-Liste aus `CLAUDE.md` (`fmt`, `clippy -D warnings`, Zero-Panic-Lauf, Tests, Fault-Injection, Arch, Loom). Offene Arbeit steht in `BACKLOG.md`; es entstehen keine neuen Plan-Dateien im Repo.

| Phase | Inhalt | Abnahme |
| --- | --- | --- |
| A | P3-Testfix; P2-Beweistest; P1-Interleaving-Test | Beide Durability-Tests sind ohne Fix rot, der P3-Test nach dem Fix grün |
| B | P1 Stufe 1 (Staging, Rename unter `flush_mutex`) mit eindeutiger Namenswahl für P2; Stufe 0 nur, wenn der Hotfix vorher live muss | Interleaving- und Namenstest grün, Fault-Injection an jedem Publikationsschritt grün, Loom grün, Soak 10 von 10 |
| C | P6 Byte-Offset-Gate; P1 Stufe 2 | Gate einmal absichtlich rot und danach grün |
| D | P5 Profil, dann P4 Umsetzung | Kaltstart gegen `SPEC.md:147`, RSS gegen `SPEC.md:146`, Äquivalenztests, Clean-Close und Absturz getrennt gemessen |
| E | P7 Hygiene; Messungen auf dem Referenzgerät | Gates grün, Doku konsistent |

**Freigabe vor Beginn nötig**

- Änderungen an `docs/SPEC.md` (`STORE_FORMAT`-Stand), `docs/ENTSCHEIDUNGEN.md`, `capabilities.toml` und Benchmark-Baselines (laut `CLAUDE.md` geschützt).
- Jede Formatänderung: persistierter Analyzer-Fingerabdruck, Artefakt für Metadaten und Taint, optional `next_segment_id`.
- Verhalten bei Analyzer-Wechsel: blockierender oder Hintergrund-Rebuild.
- Vertragswert für `MAX_SEARCH_K` und die Art, wie `erase_reserve` für Edge-Geräte erzwungen wird.
- Commits und Push: laut Projektregel direkt auf `main`; das geschieht nicht ohne deine Anweisung.

**Risiken**

- Der Patch aus dem Fix-Bericht liegt nicht vor; Stufe 1 muss gegen seinen Stand abgestimmt werden.
- Die Gates aus `CLAUDE.md` (Clippy mit `-D warnings`, Zero-Panic, Fault-Injection, Loom) sind hier nicht gelaufen, weil die Toolchain 1.89.0 nicht ladbar war. Der einzige Testlauf lief auf Rust 1.97.0.
- Die Rename-Strategie hängt davon ab, wie die Fault-Injection-VFS `rename` zwischen Verzeichnissen abbildet; das wird in Phase B als Erstes geprüft.
- P4, Schritt 3 (Taint und Metadaten ohne Scan) kann größer ausfallen als erwartet. Dann ist „Text aus Segmenten, Rest weiter per Scan“ ein ehrlicher Zwischenschritt mit gemessenem Gewinn.
- Alle Leistungszahlen stammen von einer VM; Aussagen zu Robotik-Hardware (eMMC, Stromausfall) sind ohne Messung auf Zielgeräten nicht belegt.

**Quelle:** `tfufuz1/contextra`, `main` @ `d702f223d`, gelesen am 2026-12-15.
