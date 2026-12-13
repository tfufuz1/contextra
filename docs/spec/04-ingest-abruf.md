<!-- Teil von docs/SPEC.md (MSA v6.0). Index: docs/SPEC.md. Nur diesen Teil lesen. -->
# SPEC Teil 4: Ingest und Abruf

## 7. Ingest, Inferenz und Embedding-Ökonomie

### 7.1 Inferenz-Anbindung (`D-48`)

- **Provider-Fabrik** in `contextra-cli`: `--embedder {ollama | openai | none}` (Env `CONTEXTRA_EMBEDDER`), dazu `--embed-url`, `--embed-model`. `openai` deckt OpenAI-kompatible Server ab (llama.cpp, vLLM, LM Studio, LocalAI). Feature `http` (Default an im Binary); `contextra-infer-onnx` ist endgültig entfernt (`E-52`, `D-85`).
- **Embedding-Fingerprint je Collection:** `{provider, model, dim, normalize, model_digest?}` wird bei der ersten Einfügung festgeschrieben. Abweichung beim Öffnen oder Einfügen ⇒ `ModelMismatch`; Wechsel nur über `contextra reembed` (baut den Vektorindex neu, Text bleibt).
- **Degradierter Betrieb (`D-48`, `D-86`):** Ohne Embedder oder bei Ausfall startet der Server trotzdem. Suche läuft BM25-only und meldet `degraded: ["vector"]`. Einfügungen schreiben `PutRecord` + `PutManifest` **ohne** `PutVector` (`has_vector[slot] = false`); der Vektorpfad schneidet `allowed & has_vector`, sodass `pending`-Slots weder im Flat-Scan noch im HNSW stören. `contextra reembed --pending`, der nächste Start mit Provider oder die Rückkehr des Providers während der Sitzung holt offene Chunks append-only über einen normalen Update-Batch (neuer Slot mit `PutVector` + `Retire` des alten `pending`-Slots, begrenzte Warteschlange `D-55`) nach.
- Zeitlimits: Embedding 10 s je Batch, Rerank 10 s; höchstens 1 Wiederholung; Circuit-Breaker aus `infer-ollama` bleibt.

### 7.2 Ingest-Pipeline (`D-50`)

```
Datei ─► Erkennung ─► Extraktion (Worker-Prozess) ─► Normalisierung ─► Chunking ─► Hash-Abgleich ─► Batch-Embedding ─► 1 Tx je Dokument
```

- **Formate**, je ein Feature in `contextra-ingest`, für 1.0 (`D-139`): `text` (TXT, Markdown, Quellcode, CSV, JSON) → `pdf` (nur Textebene, kein OCR) → `docx` → `email` (EML, MBOX). Nach 1.0: HTML, MSG, `xlsx`, `pptx`, `odf`, OLE-Formate; ihr Code wird bis dahin aus dem Crate entfernt.
- **Isolation:** Extraktion fremder Binärformate läuft im Unterprozess `contextra ingest-worker` (gleiches Binary; stdin/stdout, längenpräfixierte Rahmen u32 LE, ≤ 64 MiB; ein Dokument je Aufruf). Ein Absturz oder Zeitlimit betrifft nur dieses Dokument. Text-Formate dürfen im Prozess laufen. Der Worker erhält die Dateibytes über stdin, nie einen Pfad des Datenverzeichnisses; Grenzen: Zeit 60 s je Datei, Speicher 512 MiB (**Ziel**) über `setrlimit` auf Unix, auf Windows nur Zeitlimit. **Grenze (`D-139`, `W-124`):** Die Isolation fängt Abstürze und Speicherexplosionen, nicht die Ausnutzung eines Parserfehlers; eine Sandbox (Landlock, seccomp) folgt nach 1.0.
- **Grenzen** (`IngestLimits` aus dem Archiv, Startwerte): Eingabe 256 MiB, dekomprimiert 1 GiB, Kompressionsverhältnis 100:1, Archiv-Einträge 10 000, Verschachtelung 8, XML-Tiefe 256, Zeit 60 s, Chunks 50 000 je Dokument. Verletzung ⇒ `LimitExceeded`, nichts wird geschrieben.
- **Normalisierung:** Unicode NFC, Steuerzeichen entfernt, Spracherkennung `de | en | und`.
- **PII-Markierung (Feature `pii`, Default an im Binary):** deterministische Erkennung mit Prüfziffern (IBAN ISO 7064 Mod 97-10, Luhn, deutsche Steuer-ID, E-Mail, Telefon) setzt `pii: [typ]` als Chunk-Metadatum. Nutzen: Filter, gezieltes `erase`, Warnhinweis im Packer. Keine Pseudonymisierung in 1.0.
- **Fehlerliste statt Abbruch:** Dokumente, die an Grenzen, Parser oder Embedding scheitern, landen mit Ursache und Zähler in `t:{tenant}:ingest_failed:` und werden bei `contextra ingest --retry-failed` erneut versucht. Ein Fehler stoppt nie den ganzen Lauf.
- **Prompt-Injection-Markierung:** Der Guard aus `contextra-mcp/src/prompt_injection/` läuft beim Ingest und setzt `taint: suspicious` als Chunk-Metadatum. Der Kontext-Packer kennzeichnet solche Blöcke (§8.6). Das ist eine Markierung, kein Schutzversprechen.

### 7.3 Chunker (`D-159`, PS §6.3)

Besitzer ist allein `contextra-ingest` (`D-139`). Reine, deterministische Funktion mit Golden-Tests. Regeln in dieser Reihenfolge: (1) Überschriften der Ebenen 1–3 sind harte Grenzen. (2) Absätze bis etwa 1.000 Zeichen zusammenfassen, Überlänge an Satzgrenzen teilen, harte Obergrenze 2.000 Zeichen. (3) Abschnitte unter etwa 200 Zeichen mit dem Nachbarn im selben Überschriftenpfad zusammenlegen. (4) Jeder Chunk trägt Dokumentschlüssel, Abschnittspfad, Chunk-Index, Seite (PDF), Quelle und Inhalts-Hash.

### 7.4 Embedding-Ökonomie (`D-51`)

- **Batching:** Embedding über `embed_batch` mit `embed_batch_size` (Default 32); eine Embedding-Anfrage gleichzeitig je Provider (Default), konfigurierbar.
- **Ableitungs-Cache:** Schlüssel `blake3(normalisierter Chunk-Text ‖ heading_path) ‖ fingerprint_id`. Bei `upsert` und Re-Ingest werden unveränderte Chunks **nicht** neu eingebettet; der Vektor wird aus dem bestehenden Slot übernommen.
- **Exakte Dubletten:** Chunks mit identischem Inhalts-Hash innerhalb einer Collection teilen einen Vektor; die zweite Fundstelle wird als Alias gespeichert (Treffer nennt alle Quellen).
- **Query-Embedding-Cache:** SIEVE, 256 Einträge, Schlüssel normalisierte Anfrage + Fingerprint.
- **Bulk-Ingest:** `contextra ingest <ordner>` bündelt Dokumente in Commits bis 64 Dokumente oder 4 MiB (je Dokument atomar, Commit bündelt mehrere). Begründung: Ein `fsync` kostet auf R1 ~5,8 ms (`journal_append/append_always_sync`, `target/criterion`), ein Commit je Chunk begrenzt den Durchsatz auf ~170 Chunks/s.
- **Wiederaufnahme:** Ingest-Fortschritt je Datei (`path`, `mtime`, `size`, `content_hash`) liegt im Store; ein abgebrochener Lauf setzt fort, unveränderte Dateien werden übersprungen. Sichtbarer Fortschritt auf stderr bzw. als MCP-Progress.

---

## 8. Abruf

> **Rev. 14 (`D-156`, `D-157`, `D-161`, `D-162`).** Für das MVP gilt PS §6.2, §6.5, §6.6 und §7: BM25 ist Standard; Vektoren nur mit konfiguriertem Endpunkt und gemessenem Gewinn; der Graph-Anteil entfällt; ACL-Filter (§8.5), Reranker und `supersedes`/Stichtagsabfragen (§8.7) sind nicht Teil des MVP.

### 8.1 Mandanten-Keyspace (`D-37`)

`TenantId::DEFAULT = TenantId(1)`, `TenantId(0)` = `SYSTEM`; alle Schlüssel unter `t:{tenant}:...`; eine Collection-Registry; einmalige Migration ungescopeter Altbestände.

### 8.2 Hybrid-Pipeline (`D-44`, `D-39`, `D-54`)

1. **Snapshot-Pin** (`PinGuard`) auf eine publizierte `CommitSeq` vor jedem Signal (§6.9).
2. **`QueryScope` (`D-71`):** `QueryScope { seq, tenant, allowed, exclude_tainted }` mit `allowed = FilterIndex(Metadaten) ∩ AccessFilter(Principal) ∖ OffeneLöschjobs(G1) ∖ Taint` als `RoaringBitmap` über `ChunkSlot`; `exclude_tainted` je Anfrage (MCP-Modus `privileged`). Jedes Signal und die Hydration nehmen ausschließlich `&QueryScope`; Sichtbarkeit prüft jedes Signal in `O(1)` gegen die Sichtbarkeitstabelle. Varianten ohne Scope existieren nicht.
3. **Parallele Signale:** `rayon::join(vector(&scope), text(&scope))` auf dem Rechen-Pool (synchrone Index-Traits, `D-72`); Graph nur mit Feature `graph` und gesetzten Ankern. Kandidatenpool je Signal `max(4·k, 50)`.
4. **Fusion** über `fuse_weighted` (`ChunkSlot`, sort-merge, Top-k per `select_nth_unstable`). Defaults `k_rrf = 60`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35`, **kalibrierbar je Collection** über `contextra eval --calibrate` (`D-59`). Einziger Kandidat für einen anderen Default ist die konvexe Kombination `α·minmax(vec) + (1−α)·minmax(text)` nach Experiment `E-F1` (`D-120`); mRRF, Resonanz-Bonus und query-adaptive Router entfallen. Teilausfälle folgen `BestEffortDegrade` (Default, mit `degraded`-Feld); `FailFast` und `RequirePrimarySignal` sind je Query wählbar.
5. **Optionales Reranking** (Cross-Encoder über `contextra-infer-http`, Feature `rerank`, Default aus, `D-124`) über `max(rerank_k, 4·k)` Kandidaten.
6. **Genau 1× Hydration** der Top-k-Slots via `multi_get_at` über `r:{slot}` unter `seq` (binär, ohne JSON); `supersedes` unter demselben `seq`. Unsichtbare Kandidaten erreichen die Hydration nie.

**Status (`D-107`):** E ✔ · C ✗ · T ✗ · M ✗. Am `HEAD ec076072c` gibt es den Typ `QueryScope` nicht; `FilterIndex` und `fuse_weighted` fehlen (`P-17`); die Signale laufen sequenziell. Umsetzung: `crates/contextra-engine/PLAN.md` (WP `V1`, `F2.4`).

### 8.3 Vektorindex: adaptiv flach oder HNSW (`D-53`, `D-43`)

- **Flat als Grundpfad (`D-70`):** Der Flat-Scan durchsucht immer den Tail `[covered, next_slot)`, den der HNSW noch nicht abdeckt; Suche = `HNSW([0, covered)) ∪ Flat(tail)`. Ein Commit wartet nie auf den HNSW-Einbau; Tail-Grenze Default 8 192 Slots. SQ8 ist Default. Daten liegen in Vektorsegmenten (§6.9), gelesen per `mmap`.
- **Flat-Modus:** Bis `flat_threshold` Vektoren je Collection (Default 20 000, **Ziel**, Messung `E-V1`, `D-122`) gibt es keinen HNSW-Graphen. Suche = exakter SIMD-Scan über SQ8-Codes mit f32-Rescoring der Top `max(2·k, 64)`. Recall@k = 1,0 (bis auf SQ8-Rescoring-Grenze), keine Graph-Bauzeit beim Ingest, kein Graph-RAM.
- **Übergang:** Überschreitet die Collection den Schwellwert, baut ein Hintergrundjob den HNSW-Graphen; bis zur Veröffentlichung bleibt Flat aktiv. Unterhalb von `0,5 · flat_threshold` (nach Löschungen) wird der Graph bei `compact()` verworfen.
- **HNSW-Suchpfad (`D-43`):** strikt lesend, Telemetrie gesampelt per `try_write`, thread-lokaler `SearchScratch` mit Epoch-`VisitedSet`, SQ8-Rescoring, `ef_search ≥ 2·k`.
- **Löschen ohne Neuaufbau:** Gelöschte Knoten werden per Delete-and-Backfill repariert (Eingangsnachbarn erhalten Kandidaten aus der 2-Hop-Umgebung, Auswahl über die Diversitäts-Heuristik; Entry-Point-Nachfolge deterministisch). Erreicht der Anteil gelöschter Knoten 20 % (**Ziel**, Messung `E-V2`), baut ein Hintergrundjob den Graphen neu; bis zur Veröffentlichung bleibt der alte Graph mit Reparaturen aktiv. `partial_rebuild` und Feature `partial-index-rebuild` entfallen (`D-122`; `P-02`: Recall 0,436 nach 50 % Löschung).
- **Gefilterte Ausführung (`D-122`):** (A) `|allowed| ≤ flat_threshold` ⇒ exakter Flat-Scan über `allowed`; (B) sonst ACORN-Traversierung mit Nachfüllen bis k; liefert (B) nach `ef` Pops weniger als k Treffer, fällt die Query auf (A) zurück. Die Umschaltgrenze misst `E-V3` (Selektivität 0,1 %, 1 %, 5 %, 20 %).

### 8.4 Volltext (`R-02`)

**Segmentmodell (`D-69`):** Postings über `ChunkSlot` in unveränderlichen Segmenten (Lexikon, delta-kodierte Slots, TF, Längen) plus ein RAM-Tail-Segment, das mit dem Flush (§6.9) zum Segment wird; Hintergrund-Merge. Löschung ausschließlich über die Sichtbarkeitstabelle; die Keys `pl:`/`plb:`/`dl:`/`fw:`/`tbs:` entfallen und damit `O(df)`-Rewrite, Cross-Tx-Leak und Lost Update (`crates/contextra-text/PLAN.md` N-02/N-03/N-07). 0 LSM-Zugriffe je Query (Fix `'0'`-Präfix `K-003` entfällt mit den Keys), SIEVE-Cache für Segmentblöcke mit Byte-Budget (`D-55`), `compound_splitter` je Teilkomponente mit ≥ 500 Komposita-Golden-Test. **BM25-Statistik (`D-100`)** wird je Anfrage über `QueryScope.allowed` gebildet: `N = |allowed|`, `df(t) = |postings(t) ∩ allowed|` (Roaring-Schnittmengen-Kardinalität), `avgdl = Σ len / N` über `allowed`. Ohne wirksame Einschränkung nutzt die Anfrage die vom Applier inkrementell geführten Zähler je Generation, sonst einen SIEVE-Cache je `(Label-Hash, exclude_tainted, GenerationId, visible_seq)` mit Byte-Budget (`D-55`). Rangwerte hängen damit nicht von gesperrten, gelöschten, ersetzten oder retirten Chunks ab.

**Rev. 14 (`D-156`, `D-157`).** Ein Textpfad: `contextra-text`. Je Slot nur Postings (`term → (slot, tf)`, numerische Term-IDs) und Länge; `Retire` blendet aus, Compaction oder `purge` entfernt; BM25-Statistik nur über sichtbare Slots; `k1` = 1,2, `b` = 0,75. Der Analyzer-Fingerabdruck wird je Collection gespeichert; bei Abweichung Neuaufbau aus dem Rohtext. Analyzer mit Faltung, Zerlegung (Mindestlänge 5 außer Fachvokabular), leichtem deutschem Stemmer und zusätzlicher Originalform.

### 8.5 Zugriffsfilter (`D-54`)

- Jedes Dokument trägt `acl_labels: Vec<Box<str>>` (≤ 32). Eine Anfrage trägt einen `Principal { labels }`; erlaubt ist ein Dokument, wenn es kein Label hat **oder** mindestens ein Label mit dem Principal teilt. Je Label hält die Collection eine `RoaringBitmap`.
- Der Filter wirkt **vor** dem Ranking (§8.2 Schritt 2); Hydration prüft das Label zusätzlich (Defense in Depth).
- **Statistik:** Die BM25-Statistik wird über die erlaubte Menge gebildet (§8.4, `D-100`); nicht zugängliche Dokumente beeinflussen keine Rangwerte. Bleibende Grenze: Die Antwortzeit hängt von der Größe der zugänglichen Menge ab. Wer auch Mengen- und Zeitverhalten trennen muss, nutzt getrennte Collections oder Tenants.
- Der Stdio-MCP-Server setzt den Principal aus seiner Startkonfiguration (`--principal-labels`); er authentifiziert keine Nutzer.

### 8.6 Kontext-Packer `recall` (`D-52`)

`recall(query, RecallOptions { budget_tokens, tokenizer, max_chunks_per_doc = 3, neighbor_expand = 1, mmr_lambda = 0.7, order = StableFirst, render = Compact })`:

1. Kandidaten: Hybrid-Suche mit `k = 50`.
2. Diversität: höchstens `max_chunks_per_doc` je Dokument; byte-gleiche Chunks werden zusammengefasst. MMR (λ = 0,7) ist Default aus, bis `E-P2` einen Gewinn ≥ +0,02 zeigt (`D-123`).
3. Nachbarn: `neighbor_expand` ist Default 0 bis `E-P2`; eingeschaltet werden benachbarte Chunks derselben `section_id` zusammengeführt und überlappende Spannen vereinigt.
4. Auswahl: gierig nach `score / token_cost` bis `budget_tokens` (Sicherheitsmarge 3 %). Passt ein Block nicht mehr ganz, wird er auf das Satzfenster mit der höchsten Dichte an Anfrage-Termen gekürzt (Satzgrenzen, nie mitten im Satz), statt ihn zu verwerfen; ein einzelner Block über Budget wird nur so aufgenommen (Fortschrittsgarantie).
5. Ordnung: `StableFirst` sortiert ausgewählte Blöcke nach `(doc_key, chunk_index)` — gleiche Treffer ergeben byte-gleiche Präfixe und nutzen den Prefix-Cache des Inferenz-Servers; alternativ `EdgesFirst` (Rang 1, n, 2, n−1 … gegen „Lost in the Middle“).
6. Rendering: `[1] Titel › Abschnitt (Seite) …Text…`; jeder Belegblock ist durch die Marke `hex16(BLAKE3-keyed(install_key, Blocktext))` begrenzt; kommt sie im Belegtext vor, wird mit Zähler neu gehasht (`D-123`; gleiche Anfrage ⇒ byte-gleicher Kontext); Steuerzeichen werden aus Belegen entfernt (`E-57`); Antwort enthält die Belegliste (`handle`, `doc_key`, `source`, `page`, `heading_path`, `score`, `taint`) und `omitted` (Anzahl und Handles der weggelassenen Kandidaten). Handles sind anfragelokal kurz (`[1]`…`[n]`), Token-sparend.
7. Token-Zählung: `ceil(utf8_chars / chars_per_token)`, Default `chars_per_token` = 3,0 (**Ziel**, Messung `E-P1`), konfigurierbar je Modell (`D-123`).

Zusammenfassungsstufen (Zoom-Leiter) und Evidenzsignale sind nicht Teil von 1.0 (`D-61`).

### 8.7 Graph (`D-58`)

Feature `graph`, Default aus in `contextra` und `contextra-cli`. Die Entscheidungen `R-03` (`CsrBase` + `GraphDelta`, Zero-Copy-PPR, 0 `.expect()`) bleiben gültig, sind aber erst Voraussetzung, wenn das Feature eingeschaltet werden soll. Einschaltkriterium: Hybrid mit Graph schlägt Hybrid ohne Graph auf der Eval-Suite um ≥ 0,02 nDCG@10 und erfüllt die Graph-Gates aus §10.2.

**Unabhängig vom Feature `graph`:** `SUPERSEDES`-Links zwischen Dokumenten sind Dokument-Metadaten; die Hybrid-Suche blendet ersetzte Fassungen unter demselben `seq` aus. Dafür gilt (Erratum `E-53`):

1. **Eigenschaft des Korpus, nicht der Treffermenge.** Ein unter `seq` ersetztes Dokument ist in keinem Signal Kandidat, unabhängig davon, ob die ersetzende Fassung zur Anfrage passt oder wie sie rangiert. Der Ausschluss wirkt vor dem Top-k (`QueryScope.allowed`, `D-71`), nicht als Nachfilter.
2. **Löschen der Quelle belebt nichts.** Wird die ersetzende Fassung gelöscht, bleibt das Ziel ersetzt. Nur das ausdrückliche Entfernen des Links hebt die Ersetzung auf; Löschen des Ziels entfernt seinen Eintrag.
3. **Sichtrechte der Quelle zählen nicht, die Mandantengrenze schon.** Eine für den Anfragenden unsichtbare Fassung desselben Mandanten verdrängt trotzdem; über Mandanten hinweg verdrängt nichts. Folge: Das Fehlen der alten Fassung lässt auf eine neuere schließen.
4. **Ersetzt ist nicht gelöscht.** `ret_seq` bleibt unberührt; `include_superseded` und der direkte Zugriff sehen das Dokument weiter.

Automatische Extraktion (`open_ie`, `rule_based`) ist Default `Off` und wird nur per Eval-Nachweis eingeschaltet (Ingest-CPU).

### 8.8 MCP-Oberfläche

Tools in drei Stufen (`D-142`): ohne Flag nur Lesen — `contextra_search`, `contextra_recall` (Kontext-Packer), `contextra_get`, `contextra_collections`, `contextra_explain`; mit `--allow-write` zusätzlich `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`; mit `--allow-erase` zusätzlich `contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run` (mit `confirm: true`), `contextra_compact`. Entfernt: `contextra_forget`, `contextra_cloud_query`, `contextra_consolidate`. Das Python-Paket in `contextra-mcp` entfällt (`contextra-py` nach 1.0). `tools/list` zeigt nur die freigegebenen Tools. Fehler sind für LLMs lesbar: Klasse (`ErrorClass`, `D-110`), Code, Ursache, nächster Schritt; nie Dokumenttext oder Geheimnisse (`D-125`).

**Rev. 14 (`D-158`, `D-162`).** `contextra_search` liefert das versionierte Trefferformat aus PS §6.5 (`schema`, `content_provenance`, `boundary`, `source`, `section_path`, `chunk_index`, `page`, `score`, `text`), `k` höchstens 50, Standard 10. Der Begrenzer ist je Sitzung zufällig (≥ 128 Bit). NUL und ungültiges UTF-8 werden abgelehnt, `notifications/initialized` wird still verarbeitet, fehlende Signale stehen in `degraded`. `contextra_ingest` gibt es nicht.

### 8.9 Algorithmenkatalog (`D-64`)

Die Einordnung aller im System oder im Archiv vorhandenen Verfahren (behalten, hinter Feature, nur Eval-Variante, zurückholen, verwerfen) steht verbindlich in `docs/ENTSCHEIDUNGEN.md` `D-64`, präzisiert durch die Rückholtabelle `D-124`. Kein verworfenes Verfahren wird ohne neuen Registereintrag mit Messbeleg zurückgeholt.

### 8.10 Lokale Oberfläche `contextra-gui` (`D-65`)

**Status (`D-144`).** Zurückgestellt nach 1.0; das Crate verlässt in `F1.9` den Workspace. Die Regeln unten gelten bei Wiederaufnahme.

**Zweck.** Betrieb, Prüfung und Löschung auf einem Arbeitsplatz für den IT-Verantwortlichen im Pilotbetrieb; kein Endnutzerprodukt. Detailspezifikation: `crates/contextra-gui/PLAN.md`.

**Nicht-Ziele.** Installer, Auto-Update, Tray, Netzwerk- oder Web-Zugriff, Mehrbenutzerbetrieb, Ingest, eigene Inferenz, Steuerung durch Agenten (`E1` / `G.3` endgültig verworfen — Agenten nutzen `contextra mcp`, Menschen CLI/GUI, `D-85`).

**Verbindliche Regeln.**

1. Bibliothek, gestartet über `contextra gui` (Feature `gui` in `contextra-cli`, Default aus). Kein zweites Binary (`D-48`).
2. Interne Abhängigkeiten nur `contextra` und `contextra-types`.
3. Genau ein Worker-Thread besitzt die Datenbank; die Oberfläche blockiert nie auf ihr. Kanäle sind begrenzt und blockieren die Laufzeit des Workers nicht.
4. Commands entstehen nur aus Nutzerklicks, nie aus Dokumentdaten. Dokumentdaten werden nur als Klartext dargestellt.
5. Löschen: Vor `erase` wird der Plan erneut ermittelt und mit dem angezeigten verglichen; bei Abweichung Abbruch. Die verbleibende Lücke bis zum Abschluss von `erase` ist dokumentiert (`E6`).
6. Einzellöschung (`delete` **und** `erase` auf Dokumentebene) bleibt gesperrt, bis `D-49` (`F0.3`) umgesetzt ist.
7. Dialogtexte versprechen nur, was §5.5 erlaubt. Logs enthalten weder Inhalte noch Suchtexte.

**Befunde am Code (2026-12-03).**

- `EraseTarget::Document` löst am HEAD nur den Basisschlüssel auf; die Chunk-Auflösung aus §5.3 ist Soll bis `F0.3` (daher Regel 6).
- `ErasePlanSummary::docs` ist bei Collection-Zielen 0. Der Planvergleich aus Regel 5 erkennt neue Dokumente deshalb nicht; `GUI-A4` setzt eine echte Zahl aus der Engine voraus (`G.2`).
- Ein blockierendes `std::sync::mpsc::recv` im Worker hielte die `current_thread`-Laufzeit samt Hintergrund-Tasks (auch Erasure-Worker) an; Kanäle sind `tokio::sync::mpsc`.

**Entscheidungsstand (final, `D-85`).**
- `E1` / `G.3` (Agentensteuerung): endgültig verworfen.
- `E2`: exklusiver `DirLock` durch den laufenden Prozess (`contextra gui` oder `contextra mcp`), kein IPC-Multiplexer in 1.0.
- `E3` / `P12`: `egui`/`eframe` endgültig bestätigt (kein Tauri).
- `E4`–`E6`: nach `D-65` bestätigt.
- `E7`: **0 Advisory-Ausnahmen in `deny.toml` (`P5`/`R-7` ungebrochen).** `cargo deny --all-features check` ist mit `eframe` 0.33.3 rot (`RUSTSEC-2026-0192` in `ttf-parser 0.25.1`, sowie `BSL-1.0`, `OFL-1.1`, `Ubuntu-font-1.0`). `contextra-gui` bleibt hinter Feature `gui` (Default aus) und ist **nicht Teil der Freigabe 1.0**; eine Freigabe erfolgt erst nach 1.0 mit einer Advisory-freien `eframe`/Font-Backend-Version (rein permissive Lizenzen zulässig, `Ubuntu-font-1.0` über `default_fonts = false`/Systemfonts vermeiden).

---
