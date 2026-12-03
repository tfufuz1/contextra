# Contextra: Beratung zu Produktumfang und Technik

Stand 2026-12-03, Branch `mvcc/wp-03b-registration`, HEAD `b739c6ab0`. Informativ, nicht normativ.

## 0. Was geprüft wurde (und was nicht)

| Aussageart | Grundlage |
| --- | --- |
| Ausgeführt | `cargo build -p contextra-mcp --bin contextra-mcp-server`; Start des Binaries mit fünf Provider-Werten |
| Gelesen | Git-Historie der Löschungen, Cargo-Manifeste, ausgewählte Quelldateien, SPEC, TASKS, KNOWLEDGE, Evidenz `bench-20261202T011303Z-b792f7f32` |
| Nicht geprüft | Keine Testsuite, kein Clippy, keine Benchmarks neu gefahren. Alt-Crates nicht gebaut, nur Dateilisten, Größen und Abhängigkeiten gesichtet. Windows und macOS nicht getestet |

Zahlen zu Clippy, Tests und Leistung stammen vom 2026-12-02 oder früher und können überholt sein.

## 1. Kurzurteil

1. **Es gibt einen sehr großen Speicherkern, aber noch kein benutzbares Produkt.** Der ausgelieferte MCP-Server startet mit keiner Konfiguration.
2. **Der Umfang sollte schmal und tief sein:** lokale Wissensschicht für Unternehmensdokumente (Einlesen, Finden mit Quellenangabe, Rechte, Löschen, Messen). Keine Agentenplattform, keine eigene Inferenz.
3. **Das größte Risiko ist nicht der Code, sondern das wiederholte Neuerfinden.** 6 323 Commits seit Mai 2026, viele Crates gebaut und wieder entfernt, in `docs/concepts/` mehrere alternative Speicherkern-Entwürfe.
4. **Das zweitgrößte Risiko sind grüne Gates, die nichts beweisen.** Die eigenen Notizen belegen das mehrfach.

## 2. Befunde, die vor allem anderen zählen

### B1: Der MCP-Server ist nicht startfähig (ausgeführt)

`create_embedding_provider` (`crates/contextra-mcp/src/config.rs`) kennt nur `mock`, und das nur unter `test`/`test-utils`. Ergebnis des Starts:

| `CONTEXTRA_EMBEDDING_PROVIDER` | Ergebnis |
| --- | --- |
| leer, `none` | Exit 1, „Kein Embedding-Provider konfiguriert … none compiled in“ |
| `ollama`, `onnx` | Exit 1, „Unbekannter Embedding-Provider“ |
| `mock` | Exit 1, „nicht einkompiliert“ |

`contextra-infer-ollama` und `contextra-infer-onnx` liegen im Verzeichnis, sind aber keine Workspace-Member. SPEC §3.1 führt sie als Member; geplant ist die Anbindung erst in `R3.1`, also fast am Ende.

**Empfehlung:** Anbindung eines echten Providers an den Anfang ziehen. Dazu ein Test, der das Release-Binary ohne Testfeatures startet und Einfügen, Suchen, Löschen über Stdio durchspielt.

### B2: Löschen gechunkter Dokumente lässt die Chunks stehen (Code gelesen, nicht ausgeführt)

- Einfügen speichert lange Texte unter `{id}:chunk:{i}` (`server_tools.rs`, ab Zeile 265).
- `handle_delete` (`tools_crud.rs`) ruft `col.delete(id)` auf; `Collection::delete_op` löscht genau diesen einen Schlüssel.
- `source_id` wird beim Einfügen geschrieben, in Engine, Fassade und DB aber nirgends ausgewertet.

Folge: `contextra_delete` meldet `deleted: true`, die Inhalte bleiben auffindbar. Aus demselben Aufbau folgt, dass ein kürzeres Update alte Chunks zurücklassen dürfte und dass ein Abbruch mitten in der Schleife ein halbes Dokument hinterlässt (jeder Chunk ist ein eigener `insert`).

Das widerspricht Produktziel P4. **Empfehlung:** Dokument als eigene Einheit in der Engine (`DocId` → Chunk-Liste), Einfügen, Ersetzen und Löschen in einer Transaktion. Zuerst den roten Test schreiben.

### B3: Prüfmittel haben mehrfach falsch „grün“ gemeldet

| Beleg | Problem |
| --- | --- |
| Fehlerinventar `M-01` | Runner meldete für alle Crates „0 Tests, 0 rot“ |
| `M-03` | `PASS` trotz ungültiger Messung |
| `KNOWLEDGE.md` K-020 | Crash-Test war grün, ohne etwas zu schreiben |
| K-021 | Gegenproben durch geteiltes Target-Verzeichnis ungültig |
| `loom__testkit` | Modelle prüften keinen Produktionscode |
| B1 | MCP-Tests nutzen Mock-Embedder und sehen nicht, dass das Produkt nicht startet |

### B4: Weitere Lücken

- **Plattformen:** CI läuft nur auf `ubuntu-latest`. Windows und macOS sind unbelegt.
- **Rechte:** In `contextra-engine` fand die Suche nach ACL, RBAC, Principal oder Permission nichts. Für Unternehmen ist das ein Ausschlusskriterium.
- **Mehrbenutzerbetrieb:** Stdio plus exklusiver `DirLock` bedeutet praktisch ein Prozess je Datenbestand.
- **Retrieval-Qualität:** Im Bericht vom 2026-11-30 lag Hybrid-RRF bei Recall@1 unter reinem HNSW (81,2 % gegen 87,5 % bzw. 100 %). Die Stichprobe ist sehr klein (offenbar 16 Anfragen), trägt also weder in die eine noch in die andere Richtung viel.
- **Lint-Stand (2026-12-02):** 9 von 20 Crates rot unter `-D warnings`.
- **Offener Umbau:** `contextra-db` soll laut `D-28` weg, die Fassade hängt noch daran.

## 3. Positionierung

„Eingebettete Hybridsuche“ allein unterscheidet nicht: LanceDB bietet eingebettet Volltext plus Vektor mit RRF, Qdrant Edge ist als Beta unterwegs. Die Quellen dazu sind überwiegend anbieternah.

**Vorschlag:** *Die lokale, nachvollziehbare Wissensschicht für deutschsprachige und europäische Unternehmensdaten.*

Gewinnen sollte Contextra in vier Punkten, jeder mit einer Messung:

| Versprechen | Messung |
| --- | --- |
| Deutsch wird richtig gefunden (Komposita, Schreibvarianten) | MRR und Recall@5 auf deutschem Korpus mit mindestens 200 Fragen, gegen BM25-, Vektor- und LanceDB-Baseline |
| Läuft auf Bürohardware | Spitzen-RSS und p99 bei 10k, 100k, 1M Chunks auf einem 8-GB-Gerät |
| Löschen wirkt | Canary-Test: nach `erase` weder in Treffern noch in aktiven Dateien |
| Jede Antwort hat eine Quelle | Anteil Treffer mit Datei, Seite oder Abschnitt, Version (Ziel 100 %) |

„Jede Komponente besser als alle Alternativen“ ist mit diesem Aufwand nicht erreichbar. Bei KV-Speicher oder ANN-Index reicht „gut genug und korrekt“. Ebenso lässt sich keine 100-prozentige Edge-Case-Abdeckung garantieren; garantieren lassen sich benannte Invarianten mit Test, Fuzzing und Crash-Injektion.

## 4. Die entfernten Crates

Die große Entfernungswelle lag zwischen dem 16. und 27. November. Die Wiederherstellungs-Revision ist jeweils die letzte mit vollem Inhalt. „Größe“ ist Quellcode ohne `tests/` in kB.

| Crate | Größe | Rev. | Urteil | Begründung |
| --- | ---: | --- | --- | --- |
| `ingest` (PDF, DOCX, PPTX, XLSX, CSV, EML, MBOX, MSG, ODF, JSON, alte OLE-Formate) | 679 | `2b307b552~1` | **Zurückholen, schlank** | Größter Nutzwert. Ohne Einlesen kein Unternehmensprodukt. Laut SPEC §3.2 kompilierte es nicht |
| `privacy` (Erkennung, Egress-Schutz, Verarbeitungsregister) | 209 | `2b307b552~1` | **Teilweise** | PII-Erkennung beim Einlesen und Markierung als Metadatum. Register und Gateway erst bei Bedarf |
| `cognition` (Konsolidierung, Verdichtung, Decay) | 316 | `2b307b552~1` | **Nur eine Idee neu bauen** | Kontext-Packer: Treffer deduplizieren, Nachbarchunks mergen, auf Token-Budget kürzen. Spart direkt Modellzeit auf schwacher Hardware |
| `py` | 137 | `2b307b552~1` | **Später, neu und dünn** | Wichtig für Verbreitung; alt an `wire`/FlatBuffers gebunden, ohne eigene Tests |
| `adapters` (LangChain, LlamaIndex) | 12 | `5f50de608~1` | Später | Als reines Python über den Bindings |
| `prompt-guard` | 49 | `2b307b552~1` | Nicht nötig | Ein Guard liegt in `contextra-mcp`. Phrasenlisten sind kein Sicherheitsversprechen |
| `kvcache` | 274 | `2b307b552~1` | **Nein** | Lohnt nur mit eigener Inferenz. Stattdessen stabile Reihenfolge im Prompt, damit der Prefix-Cache des Modellservers greift |
| `infer-candle` | 272 (Byte aller `.rs`) | `acb65a7e7` | Nein | Ollama bzw. OpenAI-kompatibel plus optional ONNX genügt |
| `router`, `adapt` (Bandits, PID) | 288 / 196 | `2b307b552~1`, `2e1655d28~1` | Nein | Nutzen ohne echte Lastdaten nicht belegbar, schwer verifizierbar |
| `agent`, `sandbox` (Wasmtime) | 210 / 81 | `2b307b552~1`, `5156c80b7~1` | Nein | Eigenes Produktfeld; Agenten sind über MCP die Kunden von Contextra |
| `license`, `audit-export`, `avv-generator` | je unter 50 | `dd895a253~1` | Nein | Gehört nicht in den Kern. Ein Abfrage-Auditlog neu und klein bauen |
| `erasure` (großer Löschmantel) | ca. 780 | `40206e053~1` | Nein | Der schlanke Kern im Store reicht (`D-34`) |
| `wire`, `storage`, `store-redb`, `vault`, `ids`, `env`, `version`, `durable-fs`, `core`, `memfuse-*` | – | – | Nein | Vorläufer, Umbenennungen oder Doppelungen |

**Bedingungen für `ingest`:**
- Neu als `contextra-ingest` mit einem Feature je Format; Reihenfolge PDF (Textebene), DOCX, EML/MSG, XLSX/CSV, PPTX, HTML. Alte Binärformate (DOC, PPT) zuletzt oder nie.
- Code aus der Historie übernehmen, aber Format für Format mit echten Beispieldateien, Fuzz-Target und Größenlimits.
- Parser verarbeiten fremde Eingaben: möglichst in einem Unterprozess mit Zeit- und Speichergrenze.
- Prüfen, ob vorhandene Parser-Bibliotheken eigenen Code ersetzen.
- OCR nicht im ersten Schritt.
- Der Chunker liegt heute in `contextra-engine`; ihn behalten, nicht doppeln.

Das weicht von `D-32` ab und braucht ein Erratum.

## 5. Empfohlener Umfang

**Behalten (Kern):** `types`, `ports`, `sys`, `simd`, `sync`, `mvcc`, `crypto`, `store`, `vector`, `text`, `rank`, `engine`, `checkpoint`, `contextra`, `mcp`, `testkit`.

**Anschließen:** `infer-ollama` zuerst (um einen OpenAI-kompatiblen Endpunkt erweitern, deckt viele lokale Server ab), danach `infer-onnx` für den Betrieb ohne Zusatzdienst. Das ONNX-Manifest nutzt noch `download-binaries`; SPEC verlangt `load-dynamic`.

**Neu bauen:** `contextra-ingest`, ein CLI (`init`, `ingest <Ordner>`, `search`, `delete`, `backup`, `restore`, `doctor`), eine Eval-Suite als Produktfunktion, Rechtefilter.

**Auflösen:** `contextra-db`.

**Einfrieren:** `graph`. 17k Zeilen, im Retrieval-Bericht ist der Nutzen nicht belegt. Hinter ein Feature legen; bleibt nur, wenn die Eval-Suite einen Gewinn gegenüber Vektor plus BM25 zeigt.

### Entscheidungen, die du treffen musst

| Frage | Empfehlung |
| --- | --- |
| Arbeitsplatz oder Server? | Zuerst Arbeitsplatz bzw. Einzelanwendung. Später separates `contextra-server` mit Authentifizierung; `contextra-mcp` bleibt Stdio (ADR-010) |
| Rechtemodell | Früh festlegen, auch wenn erst der Server es erzwingt: ACL-Labels je Dokument, Filter vor dem Ranking (vorhandene Bitmap-Filter nutzen). Nachrüsten ändert das Schlüsselformat |
| Eigener LSM-Store oder `redb`? | Eigenen behalten (Verschlüsselung und Löschkern hängen daran), aber **Feature-Stopp**. Er ist mit ca. 39k Zeilen der größte Block und lag bei einzelnen Messungen noch bei etwa 1,5× `redb`. Abbruchkriterium definieren: bleiben Crash-Tests nach R1 instabil, hinter `StorageEngine` austauschen |
| Neue Speicherkern-Konzepte | `docs/concepts/` archivieren. Keine Neuentwicklung vor Version 1.0 |
| Lizenz und Geschäftsmodell | Heute MIT/Apache-2.0. Denkbar: Kern offen, Server, Konnektoren und Support kommerziell. Vor dem ersten Kunden klären |

## 6. Fahrplan (Reihenfolge nach Nutzwert)

Jede Phase endet an einem Test, nicht an einem Datum.

| Phase | Inhalt | Fertig, wenn |
| --- | --- | --- |
| **0: Es läuft** | Provider anschließen (B1), Dokumentmodell mit atomarem Chunking (B2), Release-Binary-E2E, Fuzz-Manifeste und Runner reparieren (`R0.1`) | Frischer Rechner: Binary starten, Datei einfügen, finden, löschen, nicht mehr finden |
| **1: Es stimmt** | Clippy null, Löschkern (`R0.3a`), Crash-Tests Store, CI auf Linux, Windows, macOS | Drei Plattformen grün, Crash-Matrix stabil |
| **2: Es ist nützlich** | Ingest für PDF, DOCX, E-Mail; CLI; Quellenangaben; Eval-Suite auf deutschem Korpus; Kontext-Packer | Pilotnutzer indexiert den eigenen Ordner ohne Hilfe |
| **3: Es ist schnell** | `D-39` bis `D-45`, jeweils nur mit vorher und nachher gemessenem Wert | Budgets aus SPEC §8.3 auf Referenzhardware |
| **4: Es ist verkaufbar** | Rechte, Auditlog, Backup und Restore geprüft, Installer, SBOM, Meldeprozess, Python-Bindings | Pilotbetrieb im Unternehmen |

Gegenüber dem heutigen Plan wandert `R3.1` (Inferenz und MCP) an den Anfang. Mikro-Optimierung rückt hinter den Nutzwert.

**Ingest-Leistung:** Der Engpass wird voraussichtlich das Embedding sein, nicht der Speicher (Bericht vom 2026-11-30: 7 bis 21 Dokumente pro Sekunde auf Vega 8). Die Hebel sind Batching, Hash-basiertes Überspringen unveränderter Chunks, Wiederaufnahme nach Abbruch und ein Fortschritt, den man sieht. Das vor WAL-Feintuning umsetzen und messen.

## 7. Arbeitsweise bei KI-Entwicklung

1. **Abnahmetests je Produktversprechen,** gegen das echte Binary, ohne Testfeatures. Von dir gelesen und freigegeben; Agenten dürfen sie nicht nebenbei ändern.
2. **Jedes Gate braucht eine Rot-Probe:** absichtlich Fehler einbauen und sehen, dass es anschlägt. `mutants-guarantees.toml` dafür tatsächlich in CI nutzen.
3. **Aussagekräftige Commits.** „Shell-Commit“ macht Ursachensuche und Wiederherstellung unnötig schwer.
4. **Doku verkleinern.** Allein unter `crates/` liegen rund 9 000 Zeilen Markdown. Je Crate genügen Vertrag, offene Aufgaben und Invarianten mit Testnamen. SPEC und Code widersprechen sich sonst weiter (siehe B1).
5. **Vertikale Schnitte neben Crate-Isolation.** Isoliertes Arbeiten pro Crate erklärt, warum B1 und B2 an den Nahtstellen liegen. Ein Anteil jeder Iteration gehört dem Gesamtpfad.
6. **Code reduzieren mit Regel:** Alles ohne Aufrufer aus Binary oder öffentlicher API fliegt raus. Rund 166k Zeilen unter `src/` (inklusive Inline-Tests und der zwei nicht angeschlossenen Crates) sind für den Zielumfang viel.
7. **Aufräumen:** `target/` belegt 112 GB.

## 8. Europäischer Rahmen (keine Rechtsberatung)

- **Cyber Resilience Act:** Wird Contextra im Rahmen einer Geschäftstätigkeit bereitgestellt, kann Herstellerstatus gelten. Meldepflichten für Hersteller gelten seit dem 11.09.2026, die volle Anwendung ab dem 11.12.2027. Praktisch: Schwachstellen-Meldeweg, SBOM, Update-Konzept, Supportzeitraum. Für Open-Source-Stewards weichen die Regeln ab; die Quellen sind hier nicht einheitlich. [CMS](https://cms.law/en/mne/legal-updates/ready-respond-report-the-cyber-resilience-act-s-reporting-regime-is-here), [ENISA-FAQ](https://www.enisa.europa.eu/topics/product-security/single-reporting-platform-srp/frequently-asked-questions)
- **AI Act:** Transparenzpflichten (etwa Hinweis bei Chatbots) gelten seit dem 02.08.2026. Hochrisiko-Pflichten nach Anhang III sollten per Digital Omnibus auf den 02.12.2027 verschoben werden; meine Quellen beschreiben die vorläufige Einigung, die endgültige Annahme habe ich nicht geprüft. Eine Retrieval-Schicht ist nicht automatisch hochriskant, der Einsatzzweck entscheidet. [Gibson Dunn](https://www.gibsondunn.com/eu-ai-act-omnibus-agreement-postponed-high-risk-deadlines-and-other-key-changes/), [Orrick](https://www.orrick.com/de-DE/Insights/2026/05/EUs-Digital-Omnibus-on-AI-7-Key-Changes-You-Need-to-Know)
- **DSGVO:** Löschbarkeit und lokale Verarbeitung sind Verkaufsargumente, aber nur mit der ehrlichen Grenze aus `AGENTS.md` Regel 8.
- **Marktvergleich:** [LanceDB gegen Qdrant](https://www.lancedb.com/lp/vs-qdrant) (Anbieterquelle), [Actian-Vergleich](https://www.actian.com/blog/developer/comparing-embedded-vector-databases/)

## 9. Finale Entscheidung (03.12.2026, nach Abgleich mit dem zweiten Scope-Bericht)

**Modell B: Kern plus optionaler Ring, aber zuerst ein durchgehend nutzbarer Pfad.**

| Bereich | Entscheidung |
| --- | --- |
| Kern | Die heutigen Crates; `contextra-db` wird aufgelöst, `graph` hinter ein Feature gelegt, bis die Eval-Suite einen Gewinn zeigt |
| Sofort anbinden | `infer-ollama` (plus OpenAI-kompatibler Endpunkt), danach `infer-onnx` |
| Optionaler Ring | `ingest` (neu, je Format ein Feature), `py` (nach API-Freeze), `privacy-lite` (nur bei belegtem Cloud-Bedarf) |
| Kein eigenes Crate | `prompt-guard`: der Guard liegt bereits in `contextra-mcp/src/prompt_injection/` (1 347 Zeilen, weitgehend identisch). Nur wenn `ingest` ihn braucht, in ein gemeinsames Modul verschieben |
| Neu und klein bauen | Admission-Control (Last- und RAM-Grenze), Kontext-Packer mit stabilem Prompt-Präfix, CLI, Eval-Suite, Rechtefilter |
| Nicht zurück | `agent`, `cognition`, `router`, `adapt`, `kvcache`, `infer-candle` (frühestens nach 1.0), `wire`, `sandbox`, `erasure`-Mantel, `license`, `avv-generator`, `audit-export` |

**Reihenfolge:** Phase 0 aus §6 (MCP startet, atomares Dokumentmodell, Release-E2E) kommt vor dem vollständigen R-Plan. Der Kern muss nicht erst `R4.1` bestehen, bevor `ingest` beginnt; `ingest` braucht aber vor der Aufnahme grüne Fuzz-Targets, einen Benchmark und CI auf drei Plattformen.

**Korrekturen am zweiten Bericht (geprüft):**
- `6c791ba51` ist nicht der Stand mit allen Crates: dort fehlen u. a. `prompt-guard` und `erasure`. `prompt-guard`, `ingest`, `privacy`, `py` und `cognition` liegen vollständig bei `2b307b552~1`.
- Der PID-/Homeostat-Teil von `adapt` ist rund 35 kB, nicht 500 Zeilen. Neu bauen ist billiger als zurückholen.
- Der zweite Bericht übersieht, dass der MCP-Server heute nicht startet und dass Löschen gechunkter Dokumente die Chunks stehen lässt.

## 10. Die nächsten fünf Arbeitspakete

1. Roter E2E-Test: Release-Binary startet mit `ollama`.
2. `infer-ollama` in Workspace und `capabilities.toml`, in MCP verdrahten (drei synchrone Änderungen nach `AGENTS.md` Regel 2).
3. Roter Test: gechunktes Dokument einfügen, löschen, Suche muss leer sein.
4. Atomares Dokumentmodell in der Engine.
5. SPEC-Erratum: Reihenfolge `R3.1`, Rückkehr von `ingest`, Nicht-Ziele (kein Agent, kein KV-Cache, keine Inferenz).
