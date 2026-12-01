# Contextra Dogfooding: Implementierungsspezifikation (Contextra entwickelt Contextra)

**Rolle:** Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkern)
**Code-Stand:** `ad010a5` (Klon vom 2026-12-01), Toolchain `1.89.0` (conda-forge, `rust-toolchain.toml`-konform)
**Status:** Entwurf, Detailspezifikation (Rang 4 nach `docs/SPEC.md` §2). Ändert keine Norm. Abweichungen von Normtexten stehen als Errata-Kandidaten in §13.
**Scope:** `tools/local-llm/contextra-dev` (Ist-Zustand "Dogfooding v0"), seine Nutzung durch Coding-Agenten, der Weg zur Nutzung der produktiven Oberfläche (`contextra`, `contextra-db`, `contextra-mcp`) und die Messung, was Dogfooding an Defekten und Qualität liefert.

**Legende:** **[V-Q]** am Quelltext gelesen · **[V-A]** ausgeführt, Ergebnis beobachtet · **[V-D]** aus Repo-Dokumentation übernommen, nicht nachgeprüft · **[H]** Hypothese oder Zielwert ohne Messung.

**Verifikationsgrenze.**
- [V-A] `cargo check --locked` in `tools/local-llm/contextra-dev` ist grün (Rust 1.89.0, installiert über micromamba/conda-forge; der Weg aus `docs/SPEC.md` §10.1 funktioniert).
- [V-A] `cargo check -p contextra-mcp --locked` im Workspace ist grün (nur Warnungen, u. a. `TenantId::new` deprecated in `contextra-store/src/scanner/mod.rs:86`).
- **Nicht ausgeführt:** Tests, Clippy, Ollama, Benchmarks. Es gibt in dieser Sandbox weder GPU noch Ollama. Alle Laufzeitzahlen stammen aus `docs/lokales-llm-setup.md` [V-D].
- Gelesen: `engine.rs` vollständig, `main.rs` vollständig, `ctx-llm`, `tools/local-llm/README.md`, `docs/lokales-llm-setup.md`, `AGENTS.md`, `CLAUDE.md`, `docs/SPEC.md` §1, §4, §5.7–5.8, §9, §10. Nur überflogen: `ollama.rs` (Kopf), `mcp.rs` (Werkzeugnamen), `thermal.rs` (nicht gelesen), `bench.rs` (nicht gelesen).
- Code-Skizzen sind Entwurf, kein getesteter Code.

---

## 1. Ziel und Abgrenzung

**Dogfooding** heißt hier: Die Entwicklung von Contextra stützt ihr eigenes Gedächtnis und ihren eigenen Abruf auf Contextra, und jeder dabei auftretende Fehler wird als Befund mit Beleg erfasst. Es hat drei Zwecke, in dieser Reihenfolge:

1. **Defekte finden**, die Unit-Tests nicht finden: Crash-Fenster, Index-Divergenz, Lebenszyklusfehler, Migrationsfehler unter realer, langlebiger Nutzung.
2. **Qualität messen** (Recall, Latenz, Frische) an einer Aufgabe, die das Team tatsächlich hat.
3. **Agenten entlasten:** `AGENTS.md` fordert, Kontext für Folgesitzungen zu verfeinern und Wiederholungen zu vermeiden. Das ist eine Gedächtnisaufgabe.

**Nicht-Ziele.**
- Kein Ersatz für `docs/SPEC.md`, `capabilities.toml`, `CLAUDE.md`. Dogfood-Inhalte sind nie normativ (§8.3).
- Keine Cloud, kein HTTP-Transport im MCP-Server (AGENTS.md Regel 7, ADR-010).
- Keine Datenschutz- oder Löschversprechen über das hinaus, was die Gates tragen (AGENTS.md Regel 8, SPEC §5.7). Dogfooding **misst** Lücken der Löschkette, es behauptet sie nicht als geschlossen.
- Kein Produkt-Feature "Code-Suche". `contextra-dev` bleibt ein Werkzeug außerhalb des Workspace-Manifests (`[workspace]` leer, eigene `Cargo.lock`).

---

## 2. Ist-Analyse (Dogfooding v0)

### 2.1 Was existiert [V-Q]

| Baustein | Ort | Inhalt |
| --- | --- | --- |
| Engine | `contextra-dev/src/engine.rs` (816 Z.) | `LsmStorage` + `Bm25Scorer` + `HnswIndex` + `rrf_fuse`; Schlüssel `doc:`, `vec:`, `file:`, `meta:*`; BLAKE3-Dateihash für inkrementelle Läufe |
| CLI | `main.rs` | `index`, `search`, `ask`, `status`, `mcp`, `bench` |
| MCP | `mcp.rs` (413 Z.) | stdio JSON-RPC, Werkzeuge `contextra_dev_{search,ask,reindex,status}` |
| LLM-Anbindung | `ollama.rs` | Loopback-HTTP/1.1-Client, `EmbeddingProvider`/`LlmTextGenerator`/`QueryRewriter` |
| Thermik | `thermal.rs`, `thermal_protect.sh`, systemd | `ThermalGuard`, TLP, `ryzenadj` |
| Agenten-Skill | `.agents/skills/contextra-local-llm/SKILL.md` | Bedienhinweise |

Gemessene Eckdaten [V-D]: 96 Dateien, 685 Chunks, 768d; Hybrid-RRF p50 43 µs, Einzel-Embedding 43–112 ms; Retrieval-Qualität auf **8** Fragen (BM25 R@1 87,5 %, Hybrid R@3 100 %, MRR 0,906).

### 2.2 Befunde

Jeder Befund trägt eine Kennung `DF-F-n`, die in den Arbeitspaketen (§12) referenziert wird. Alle Datei:Zeile-Angaben beziehen sich auf `tools/local-llm/contextra-dev/src/engine.rs`, sofern nicht anders genannt.

#### Konsistenz und Durability (kritisch)

**DF-F-1: Dateiupdate ist nicht atomar, mit stillem Dauerverlust im Crash-Fenster [V-Q].** Ein Update einer geänderten Datei läuft in drei getrennten Transaktionen: (1) `del_tx` löscht alte `doc:`/`vec:`/BM25-Einträge und committet (≈ Z. 336–383), (2) `insert_embedded_chunks` schreibt neue Chunks in einer weiteren Tx (≈ Z. 395–409, Definition ≈ Z. 190–260), (3) `manifest_tx` schreibt `file:{pfad}` (≈ Z. 408–424).
- Crash nach (1), vor (2)/(3): `file:` trägt noch den **alten Hash**. Beim nächsten Lauf gilt die Datei als `unchanged` und wird **nie wieder indiziert**. Chunks fehlen dauerhaft und ohne Fehlermeldung.
- Crash nach (2), vor (3): Die neuen Chunks sind persistiert, aber unreferenziert. Der nächste Lauf erzeugt neue IDs und lässt die ersten als **Waisen** zurück (Doppeltreffer).
- Das verletzt SPEC §1 (a) im Kleinen und AGENTS.md Regel 4 sinngemäß (Schreibpfad ohne Crash-Test). Es gibt keinen Crash-Test für `contextra-dev`.

**DF-F-2: Commit-Reihenfolge über drei Indizes ohne definierten Wahrheitsanker [V-Q].** `insert_embedded_chunks` ruft `TextIndex::commit`, dann `storage.commit`, dann `VectorIndex::commit`. Ob `Bm25Scorer` seine Postings in denselben `LsmStorage` unter derselben `TxId` schreibt (dann ist die Reihenfolge harmlos) oder eigene Persistenz hat, ist im gelesenen Code nicht belegt. **[H]** BM25 teilt den Store, weil `Bm25Scorer::new(Arc::clone(&storage), "ctxdev")` den Store erhält. Das ist in DF-1.0 zu prüfen, bevor das Protokoll in §6 festgeschrieben wird. HNSW ist in jedem Fall flüchtig und wird beim Öffnen aus `vec:` neu aufgebaut.

**DF-F-3: Verschwundene Dateien werden nie entfernt [V-Q].** `collect_workspace_files` liefert nur den Vorwärtsbestand. Es gibt keinen Abgleich der `file:`-Schlüssel gegen den Datenträger. Gelöschte, umbenannte oder aus dem Scope gefallene Dateien bleiben als Treffer erhalten. Das ist für einen Index, dessen Zweck "aktueller Stand" ist, ein Korrektheitsfehler, und es verhindert, dass Dogfooding die Löschsemantik überhaupt belastet.

**DF-F-4: Fehler werden verschluckt, entgegen Fail-closed [V-Q].**
- `let _ = self.hnsw.save_sync(&hnsw_file);` (≈ Z. 427) ignoriert Fehler des Snapshots.
- `fs::read_to_string(..) { Err(_) => continue }` und `read_dir(..) { Err(_) => return Ok(()) }` führen zu **stiller Teilindizierung** (nicht-UTF-8, Rechtefehler, Race mit Löschung).
- `decode_f32_vec` liefert bei falscher Länge `None`, der Vektor wird bei der Rehydrierung übersprungen. Es gibt keine Prüfung `|doc:| == |vec:| == |HNSW|`.
- AGENTS.md Regel 9 ("Befunde nennen, nicht verstecken") und SPEC R-6 (Fail-closed) gelten im Geist auch für Werkzeuge, auf die sich Agenten verlassen.

**DF-F-5: Totes Snapshot-Artefakt und O(n)-Öffnen [V-Q].** `hnsw.idx` wird geschrieben, beim Öffnen aber **nie geladen**. `open` baut den Index aus allen `vec:`-Einträgen neu auf (`TxId(1)`, dieselbe TxId wie die Initialisierung von `meta:dim`). Bei 685 Vektoren belanglos, bei 10⁵ nicht, und der Snapshot-Pfad (R-8, mmap) wird so im Dogfooding **nicht** geprüft, obwohl die Doku das behauptet ("prüft R-8 / Mmap-Pfad").

**DF-F-6: Embedding-Modell ist nicht Teil der Identität des Index [V-Q].** Nur `meta:dim` wird verglichen. Zwei Modelle gleicher Dimension (oder ein Modell-Update unter gleichem Tag) mischen unbemerkt Vektorräume. Es gibt weder Modell-Fingerprint noch Chunker-Version.

#### Abdeckung und Frische

**DF-F-7: Unerklärte Abdeckungslücke [V-Q + V-A + V-D].** Nach den Scope-Regeln in `collect_workspace_files`/`walk_selected` liegen am Klon-HEAD rund **608** `.rs`-Dateien unter `crates/*/src` (ohne `*tests.rs`, ≈ 173 800 Zeilen) und **132** `.md`/`.toml`-Dateien im Scope, zusammen etwa 740 Dateien. Bei 75 Zeilen/Chunk mit 8 Zeilen Überlapp sind das mindestens ≈ 2 600 Chunks. Die Doku nennt 96 Dateien und 685 Chunks (≈ 13 % der Dateien). Ursache **unbekannt** [H: Teilindex auf älterem Stand, Abbruch durch `ThermalGuard`, Größenfilter]. `IndexSummary` meldet weder übersprungene Dateien noch Gründe, die Lücke ist am Werkzeug selbst nicht sichtbar.

**DF-F-8: Scope blendet das aus, was Agenten am häufigsten suchen [V-Q + V-A].** Ausgeschlossen sind alle `.rs` außerhalb `*/src/` (≈ **643** Dateien, davon ≈ 589 unter `tests/`), `tools/`, `tests/`, `evidence/`, `Cargo.toml`, `mutants-guarantees.toml`, `.agents/`. Fragen wie "welcher Test deckt Invariante I-6?" oder "welcher Befund steht in `evidence/…`?" sind unbeantwortbar.

**DF-F-9: Keine Provenienz, keine Frische [V-Q].** Chunks tragen `rel_path`, Zeilen und Hash der Datei, aber weder Git-Commit noch Branch noch Dirty-Flag noch Indexierzeitpunkt. `CLAUDE.md` §1/§7 weist selbst darauf hin, dass die Dokumente unterschiedliche HEADs nennen. Ein Agent kann einem Treffer nicht ansehen, ob er zum aktuellen Stand gehört. Zeilenangaben in Treffern driften, sobald die Datei sich ändert.

**DF-F-10: Eigener Chunker statt Produktpfad [V-Q].** `chunk_source_file` ist zeilenbasiert (75 Zeilen/2 600 Zeichen). `contextra-ingest` (Produkt: Formate, Limits, Kanonisierung, `canonical_hash`) wird nicht benutzt. Dogfooding prüft damit die Ingestion nicht, und der Chunker kennt keine Syntaxgrenzen. 2 282 `ANCHOR[...]`-Marker im Code sind als stabile Zieladressen ungenutzt.

#### Architektur und Betrieb

**DF-F-11: Dogfooding umgeht die Produktoberfläche [V-Q + V-A].** `contextra-dev` hängt nur an Ring 0/1 (`types, ports, store, text, vector, rank`). `contextra` (Fassade, `AgentMemory::{remember,recall,forget,relate}`), `contextra-db`, `contextra-engine` und `contextra-mcp` (Tools `contextra_{search,insert,upsert,delete,forget,erase,erase_status,erase_dry_run,…}`) werden nicht benutzt. Genau dort liegen Erase, Collections, Tenants, Prompt-Injection-Schutz und das Verhalten unter MCP. Die Doku-Begründung (56 Kompilierfehler in `contextra-graph`, [V-D] für HEAD `8f9b9f0b9`) ist **am HEAD `ad010a5` nicht reproduzierbar**: `cargo check -p contextra-mcp --locked` ist grün [V-A]. Der Weg zur Produktoberfläche ist damit frei, die Doku ist veraltet.

**DF-F-12: Exklusiver `DirLock` macht CLI und MCP gegenseitig unbenutzbar [V-D].** Ein MCP-Server hält das Datenverzeichnis, `ctx-llm search` aus dem Terminal scheitert oder braucht eine zweite DB.

**DF-F-13: Nicht portabel, nicht testbar [V-Q].** `main.rs` hat hartkodierte Defaults (`/home/freddy/Projekte/contextra/...`). Die einzigen Tests in `main.rs` prüfen Loopback-Policy und Embedding-Dimensionen. Es gibt keinen CI-Job für `contextra-dev` (einziger Workflow: `erasure-gates.yml`).

**DF-F-14: Kein Rückkanal von Befunden [V-Q].** Es gibt weder Feedback ("Treffer war falsch/veraltet") noch Query-Log noch Golden-Set. Die 8 Benchmark-Fragen sind statistisch zu klein, um Regressionen zu erkennen (ein Treffer = 12,5 Punkte).

**DF-F-15: `status()` ist O(n) und lädt Inhalte [V-Q].** Zählt über `scan_prefix(doc:)` alle Chunks samt Inhalt.

**DF-F-16: Referenzierte Doku fehlt [V-A].** `CLAUDE.md` verweist auf `docs/README.md` (Metadaten-Block, HEAD-Tabelle). Die Datei existiert im Klon nicht. Dieses Dokument folgt deshalb dem Kopfformat der vorhandenen Implementierungsspezifikationen (`docs/contextra-engine-implementierungsspezifikation.md`).

---

## 3. Zielbild

### 3.1 Zwei Spuren mit unterschiedlicher Durabilitätsklasse

| | **Spur C: Corpus** | **Spur M: Memory** |
| --- | --- | --- |
| Inhalt | Repo-Wissen: Spezifikation, Code, Tests, Evidenz | Sitzungsübergaben, Befunde, Entscheidungen, Erratum-Entwürfe, Feedback |
| Herkunft | **abgeleitet** aus Git-Worktree | **primär**, nicht rekonstruierbar |
| Verlust | ärgerlich, `reindex` genügt | echter Datenverlust |
| Wahrheitsanker | Dateisystem + Git | **externes Journal** (§6.4) |
| Konsistenzziel | Index = Abbild des Worktrees, prüfbar per `verify` | Datenbank = Replay des Journals, prüfbar per `verify` |
| Dogfooding-Nutzen | Abruf, Frische, Ingest, Inkrementalität | Durability, Crash-Recovery, Supersede/Erase, Temporalität |

Diese Trennung ist die zentrale Entwurfsentscheidung. Wer Durability dogfooden will, muss Daten ablegen, deren Verlust weh tut. Wer nur den Corpus indiziert, kann Fehler nie schmerzhaft genug erleben, und jeder Defekt wird mit `reindex` zugedeckt.

### 3.2 Stufen

| Stufe | Backend | Oberfläche für Agenten | Prüft |
| --- | --- | --- | --- |
| **D0** (heute) | Ring 0/1 direkt | `contextra_dev_*` (stdio) | Store, BM25, HNSW, RRF |
| **D1** | Ring 0/1, **gehärtet** (WP DF-1…DF-3) | `contextra_dev_*` + Daemon | Atomarität, Recovery, Frische, Concurrency |
| **D2** | Fassade `contextra` / `contextra-db` hinter `DevBackend`-Trait, **Differentialbetrieb** mit D1 | `contextra_dev_*`, Backend wählbar | Engine-Transaktionen, Collections, Tenant, Erase-Pfad |
| **D3** | Produkt-MCP `contextra-mcp-server` als Standardpfad für Spur M | `contextra_*` (Produkt-Tools) | Das ausgelieferte Produkt, einschließlich Prompt-Injection-Schutz |

**Beförderung** von Stufe zu Stufe nur über das Gate in §10.3.

### 3.3 Kanäle `stable` und `edge`

Henne-Ei-Problem: Ist der Contextra-HEAD kaputt, verliert das Team sein Entwicklungsgedächtnis genau dann, wenn es es braucht. Lösung:

- **`stable`**: gepinnter Build des Git-Tags `dogfood-stable` (verschiebt nur der Promotionsbefehl, §10.3). Bedient Agenten, hält die Spur-M-Datenbank.
- **`edge`**: Build des aktuellen Worktrees. Hat **keinen eigenen Schreibpfad**; seine Datenbank wird ausschließlich aus Journal und Corpus aufgebaut. Daher ist `edge` jederzeit wegwerfbar.
- **Schattenbetrieb:** `edge` beantwortet dieselben Anfragen wie `stable` asynchron (aus dem Query-Log), und beide Ergebnisse werden verglichen (§10.2).
- **Migrationsprobe:** `edge` öffnet vor jeder Beförderung eine **Kopie** der `stable`-Datenbank. Das ist der vorgeschriebene Kompatibilitätsnachweis für Formatänderungen (AGENTS.md Regel 3) unter realem Datenbestand.

```
                     Journal (append-only, hash-verkettet, außerhalb von Contextra)
                       │ Replay                       │ Replay
              ┌────────▼─────────┐            ┌───────▼──────────┐
 Agent ◄─MCP─►│ stable-Daemon    │  Query-Log │ edge-Daemon       │
              │ (Tag dogfood-    ├───────────►│ (Worktree-HEAD,   │
              │  stable, schreibt)│  Schatten  │  nur lesend/abgel.)│
              └──────────────────┘            └───────────────────┘
                       ▲  Corpus-Scan (Git-Worktree) ▲
```

---

## 4. Datenmodell

### 4.1 Schlüssel (`LsmStorage`, Schema v1)

Hexadezimale IDs mit 16 Stellen wie bisher. Neu: Schemaversion, Korpus-Identität, deterministische IDs, Einbettungs-Cache.

| Schlüssel | Wert | Bemerkung |
| --- | --- | --- |
| `meta:schema` | `u32` LE = `1` | Migration bei Änderung (Fixture Pflicht) |
| `meta:dim` | `u32` LE | wie heute |
| `meta:embed` | JSON `{model, digest, dim}` | **neu** (DF-F-6); `digest` aus Ollama `/api/show`, falls verfügbar, sonst `null` und Warnung |
| `meta:chunker` | JSON `{id, version}` | **neu**; Änderung ⇒ Re-Chunking, Embeddings aus Cache |
| `meta:gen` | `u64` LE | **neu**; +1 pro committeter Datei-Tx; Anker für Snapshot-Gültigkeit |
| `file:{rel_path}` | JSON `FileEntry` | `{blake3, chunk_ids[], gen, git_blob?, indexed_at_ns, skipped?}` |
| `doc:{id16}` | JSON `StoredChunk` | erweitert um Provenienz (§4.2) |
| `vec:{id16}` | `f32` LE × dim | wie heute |
| `emb:{model_hash8}:{text_blake3}` | `f32` LE × dim | **neu**, Cache; verwerfbar |
| `mem:{kind}:{id}` | JSON `MemoryRecord` | **neu**, Spur M (§7) |
| `fb:{seq16}` | JSON `Feedback` | **neu** (§10.1) |

`meta:next_doc_id` und `meta:next_tx_id` entfallen. Diese Zähler sind die Quelle der Doppelverwendung von `TxId(1)` (DF-F-5). `TxId` wird bei jedem Start aus `storage.last_tx_id()` fortgesetzt.

### 4.2 Deterministische Chunk-ID und Provenienz

```
content_hash = blake3(chunk_text)
chunk_key    = blake3(rel_path ‖ 0x00 ‖ chunker.version ‖ 0x00 ‖ ordinal_u32 ‖ content_hash)
doc_id       = u64::from_le_bytes(chunk_key[0..8])
```

- **Idempotenz:** Ein unveränderter Chunk behält seine ID, wird nicht neu eingebettet und nicht neu geschrieben. Ein Dateiupdate berührt nur geänderte Chunks.
- **Kollisionen:** 2⁶⁴ Raum, bei 10⁵ Chunks ≈ 3·10⁻¹⁰ Kollisionswahrscheinlichkeit [H, Geburtstagsschranke n²/2⁶⁵]. Der Insert prüft trotzdem, ob die ID bereits für einen **anderen** `chunk_key` belegt ist, und bricht dann fail-closed ab.
- `StoredChunk` bekommt: `git_head` (Commit zum Indexzeitpunkt), `worktree_dirty: bool`, `file_blake3`, `authority: u8` (§8.3), `crate_name: Option<String>`, `anchors: Vec<String>` (enthaltene `ANCHOR[..]`-IDs), `ordinal`.

### 4.3 `MemoryRecord` (Spur M)

```rust
// Entwurf, kein getesteter Code
#[derive(Serialize, Deserialize)]
struct MemoryRecord {
    id: String,                 // "{kind}:{ulid-ähnlich aus Clock+Zähler}", über IdGen, nie Zufall
    kind: MemoryKind,           // Handoff | Finding | Decision | ErratumDraft | Note
    text: String,               // Fließtext, wird indexiert
    wp: Option<String>,         // z. B. "S2", "E3", "DF-1"
    crates: BTreeSet<String>,
    git_head: String,
    branch: Option<String>,
    source_refs: Vec<String>,   // "Datei:Zeile" oder "ANCHOR[..]"
    status: Status,             // Open | Resolved | Superseded | Rejected
    supersedes: Option<String>,
    valid_from_ns: u64,         // über Clock
    valid_to_ns: Option<u64>,
    author: String,             // "agent:<name>" oder "human"
}
```

Regeln: `BTreeSet`/`BTreeMap` statt `HashSet`/`HashMap` (P28), Zeit nur über `Clock`, IDs nur über `IdGen`, keine Logzeilen mit Inhalten oder IDs im Klartext in Journal-Metriken (R-7), soweit das Werkzeug dieselben Regeln übernimmt (§11).

---

## 5. Corpus-Pipeline (Spur C)

### 5.1 Scope (Allowlist mit Denylist)

**Aufnehmen** (alle über `git ls-files`, nicht über Verzeichniswanderung, damit `.gitignore` und Submodule respektiert werden und die Abdeckung gegen eine Referenzmenge messbar ist):

| Bereich | Muster | `authority` |
| --- | --- | --- |
| Normen | `docs/SPEC.md` | 1 |
| Manifest | `capabilities.toml`, `Cargo.toml`, `deny.toml`, `clippy.toml`, `mutants-guarantees.toml` | 2 |
| Agentenanweisungen | `AGENTS.md`, `CLAUDE.md`, `crates/*/AGENTS.md` | 2 |
| Code | `crates/*/src/**/*.rs` | 3 |
| Tests | `crates/*/tests/**/*.rs`, `tests/**`, `**/*tests.rs` | 3 |
| Detailspezifikationen | `docs/*implementierungsspezifikation*.md`, `docs/ENTSCHEIDUNGEN.md` | 4 |
| Evidenz, Berichte | `evidence/**`, `benchmarks/results/**`, generierte Berichte | 5 |
| Werkzeuge | `tools/**` (`.py`, `.sh`, `.rs`, `.toml`) | 3 |

**Ausschließen (fail-closed, ohne Ausnahme):** `target/`, `.git/`, `**/fixtures/**`, `**/fuzz/corpus/**`, Dateien > 1 MiB, Binärdateien (Prüfung auf NUL im ersten 8-KiB-Block), und eine **Secret-Denylist** (`*.key`, `*.pem`, `.env*`, `**/key*material*`, Dateien, die `check_git_hygiene.sh` als Schlüsselmaterial einstuft). Eine Datei der Denylist wird **nicht** gelesen und im Bericht gezählt.

Die bisherige Sonderregel für `CONTEXTRA_INTERFACE_SPECIFICATION*` und `crate-coupling-report.md` bleibt (`CLAUDE.md` §2), aber als **explizite Ausschlussliste mit Zählung**, nicht als stilles `continue`.

### 5.2 Chunking

1. **Phase 1 (DF-2):** bestehender Zeilenchunker, aber an `ANCHOR[..]`-Zeilen und Rust-Item-Grenzen ausgerichtet; Markdown nach Überschrift (wie heute). `chunker.id = "line-v2"`.
2. **Phase 2 (DF-2b, hinter Feature `ingest`):** Markdown und TOML über `contextra-ingest::ingest` (Limits, Kanonisierung, `canonical_hash`). Rust bleibt beim eigenen Chunker, weil `contextra-ingest` kein Rust-Format kennt (**[H]**, vor Beginn per `rg "FormatId" crates/contextra-ingest` zu prüfen).
3. **A/B auf dem Golden-Set** (§10.1): Der neue Chunker wird nur übernommen, wenn `Recall@5` und MRR nicht fallen (Toleranz §10.2).

### 5.3 Frischeprüfung bei Abfrage

Jeder Treffer trägt `freshness ∈ {Fresh, Stale, Deleted, Unverified}`:

- Für die Top-k-Dateien wird `stat` + BLAKE3 geprüft (bei k = 6 sind das ≤ 6 Dateilesungen, Kosten vernachlässigbar gegenüber 43–112 ms Embedding).
- `Stale`: Datei existiert, Hash ≠ `file_blake3`. Der Treffer wird **mit Hinweis** geliefert, die Zeilenangabe wird als "nicht belastbar" markiert, und die Datei wird zur Neuindizierung vorgemerkt.
- `Deleted`: Datei existiert nicht mehr. Treffer wird **unterdrückt** (nicht nur markiert) und die Datei geht in die Prune-Warteschlange.
- `Unverified`: nur wenn die Prüfung selbst scheitert (I/O-Fehler). Nie stillschweigend als `Fresh` behandeln.

### 5.4 Trigger

Kein Dateisystem-Watcher (zusätzliche Abhängigkeit, plattformspezifisch). Stattdessen:

1. **Git-Hooks** `post-commit`, `post-checkout`, `post-merge` rufen `contextra-dev reindex --changed` auf (Diff über `git diff --name-only <alt-head>..HEAD` plus `git status --porcelain` für den Worktree).
2. **Lazy beim Lesen** (§5.3).
3. **Manuell:** `reindex [--full|--path <p>]`.
4. Ein Lauf ist **abbrechbar** und fortsetzbar: Jede Datei ist eine eigene atomare Einheit (§6.1), daher ist ein Abbruch zwischen Dateien ein gültiger Zustand.

### 5.5 Abgleich (Prune) gegen DF-F-3

Nach einem Scan: `tracked = {pfad | file:{pfad}}`, `present = Scanmenge`. Für jedes `p ∈ tracked \ present` läuft **dasselbe** atomare Lösch-Protokoll wie beim Update (§6.1, Fall "neue Chunkmenge = ∅", `file:`-Eintrag wird gelöscht).

**Massenlöschschutz:** Wenn `|tracked \ present| > max(20, 0,25·|tracked|)`, bricht der Lauf mit Fehler ab (falsches `--repo`, leeres Checkout, Git-Fehler). Überschreiben nur mit `--force-prune`, im Bericht vermerkt.

### 5.6 Bericht (gegen DF-F-4, DF-F-7)

`IndexSummary` wird um Abdeckung erweitert:

```
scanned, updated, unchanged, pruned,
skipped: { denylist, binary, too_large, unreadable, non_utf8, excluded_generated },
errors:  [ { path, class, message } ],        // jeder Fehler hier, kein stilles continue
reference_files: N   // |git ls-files ∩ Allowlist|
coverage = (updated + unchanged) / reference_files   // Soll: 1.0, sonst Exit-Code ≠ 0
```

Ein Lauf mit `coverage < 1.0` oder `errors ≠ ∅` endet mit Exit-Code ≠ 0. `--allow-partial` ist erlaubt, wird aber im Status dauerhaft sichtbar (`status.partial = true`).

---

## 6. Durability und Konsistenz (Kern)

### 6.1 Atomares Dateiupdate (behebt DF-F-1, DF-F-2)

**Invariante DF-I1.** Für jede Datei gilt zu jedem Zeitpunkt, den ein Leser oder ein Neustart beobachten kann: Entweder ist der alte Zustand (Manifest + Chunks + Vektoren + Postings) vollständig sichtbar, oder der neue, nie ein Mischzustand.

**Protokoll `apply_file(path, new_chunks)`**

1. **Lesen und Zerlegen** (kein Store-Zugriff schreibend): Datei lesen (Fehler ⇒ `errors += …`, Zustand unverändert, **kein** Löschen), Chunks und `doc_id` berechnen.
2. **Einbetten** außerhalb jeder Transaktion: Cache `emb:…` zuerst, dann `EmbeddingProvider::embed_batch` in Gruppen von ≤ 4 (ThermalGuard vor jedem Batch). Fehler ⇒ Abbruch dieser Datei, Zustand unverändert (Fail-closed, kein Teilerfolg).
3. **Eine Store-Transaktion `T`:**
   - `delete` aller alten `doc:`/`vec:`/BM25-Einträge, deren `doc_id ∉ neue Menge`;
   - `put` aller **neuen** (`doc_id ∉ alte Menge`) `doc:`/`vec:`/Postings;
   - `put file:{pfad}` mit neuem `FileEntry`, `put meta:gen = gen+1`;
   - **`commit(T)`**. Das ist der **einzige Atomaritätspunkt**.
4. **Nach dem Commit** (Apply-after-commit): HNSW-Deletes und -Inserts für die Differenzmenge. Schlägt das fehl, wird der Index im Speicher als `hnsw_dirty` markiert, die Operation liefert `Err`, und der nächste Zugriff baut aus `vec:` neu auf. Der Store ist bereits konsistent.
5. **Snapshot** (`hnsw.idx`) wird nicht pro Datei, sondern nach Läufen oder periodisch geschrieben (§6.3).

Crash-Analyse: Crash vor Schritt 3-commit ⇒ alter Zustand, Datei bleibt "geändert" und wird neu versucht. Crash nach 3-commit, vor 4 ⇒ neuer Zustand im Store, HNSW wird beim Öffnen aus `vec:` rekonstruiert. In keinem Fenster gibt es Waisen oder verlorene Dateien.

**BM25-Vorbehalt (DF-F-2).** DF-1.0 prüft, ob `Bm25Scorer` unter derselben `TxId` in denselben `LsmStorage` schreibt. Falls ja, ist das Protokoll wie beschrieben. Falls nein, wird BM25 wie HNSW als **abgeleitet** behandelt (Rekonstruktion aus `doc:` beim Öffnen, wenn `bm25.gen ≠ meta:gen`), und `T` enthält nur `doc:`/`vec:`/`file:`/`meta:`.

### 6.2 Verify-Invarianten

`contextra-dev verify [--deep]` prüft, Exit-Code ≠ 0 bei Verletzung, JSON-Bericht:

| ID | Invariante | Kosten |
| --- | --- | --- |
| DF-I1 | Jede `file:`-Zeile referenziert nur existierende `doc:` und `vec:`; jede `doc:`/`vec:` wird von genau einer `file:` referenziert (keine Waisen, keine fehlenden) | O(n), nur Schlüssel |
| DF-I2 | `|doc:| = |vec:| = |HNSW| = |BM25-Dokumente|` | O(1) mit Zählern, sonst O(n) |
| DF-I3 | `meta:dim`, `meta:embed`, `meta:chunker`, `meta:schema` stimmen mit der Laufzeitkonfiguration überein | O(1) |
| DF-I4 | Alle Vektoren haben Länge `dim` und sind endlich (kein NaN/Inf), keine Nullvektoren | O(n) |
| DF-I5 | Nach Scan: keine `file:`-Zeile ohne Datei im Worktree (außer Prune-Warteschlange) | O(Dateien) |
| DF-I6 | **Selbstabruf-Canary:** Für eine reproduzierbare Stichprobe (Seed aus `meta:gen`, nicht aus Zufall) von ≥ 50 Chunks findet die Suche mit dem Chunktext den Chunk im Top-3 | O(50) Suchen |
| DF-I7 | **Determinismus:** Zwei HNSW-Rekonstruktionen aus `vec:` liefern für feste Anfragen identische Top-k (P28) | O(n) |
| DF-I8 | **Journal-Äquivalenz (Spur M):** Replay des Journals ergibt dieselbe Menge `mem:*` wie die Datenbank (Referenzmodell-Vergleich, wie das Store-Referenzmodell in SPEC §6.6) | O(Records) |
| DF-I9 | Snapshot `hnsw.idx`: Header-`gen` = `meta:gen` und BLAKE3 stimmt, sonst gilt der Snapshot als ungültig (kein Fehler, aber Neuaufbau und Zähler `snapshot_rejected += 1`) | O(1) |

`verify` läuft: nach jedem `reindex`, beim Daemon-Start, täglich (systemd-Timer, §11.3) und als Gate in §10.3.

### 6.3 HNSW-Snapshot (behebt DF-F-5)

- Schreiben über `HnswIndex::save_sync` **mit geprüftem Ergebnis** (kein `let _ =`). Fehler ⇒ `Err`, Zähler, Alarm im Status.
- Header trägt `gen` und BLAKE3 des Inhalts. Das ist der Gültigkeitsanker (DF-I9).
- **Öffnen:** Snapshot laden, wenn gültig, sonst Neuaufbau aus `vec:`. Beide Pfade laufen im Test gegeneinander (DF-I7).
- Damit wird der Persistenzpfad des Vektor-Crates (R-8, Temp-Datei, `fsync`, `rename`, `sync_dir`) **tatsächlich** im Alltag benutzt. Das ist ein echter Dogfooding-Gewinn und widerlegt oder bestätigt die Aussage der Doku.
- Rekonstruktionskosten werden gemessen (§10.2) und liefern die Schwelle, ab der der Snapshot Pflicht wird.

### 6.4 Journal (Spur M, Wahrheitsanker)

Datei `journal/{kanal}/{seq-block}.jsonl`, außerhalb des Datenverzeichnisses der Datenbank, **nicht** in `target/`:

```json
{"seq":42,"ts_ns":..., "kind":"handoff", "payload":{...}, "prev":"<blake3 hex>", "hash":"<blake3 hex>"}
```

- **Append-only**, `hash = blake3(prev ‖ canonical_json(payload))`. Manipulation oder Verlust einer Zeile ist erkennbar.
- **Schreibreihenfolge:** (1) Journal-Zeile schreiben und `fsync` (R-8-Disziplin für neue Dateien: `create_new`, `write_all`, `sync_all`, `rename`, `sync_dir`; für das Anhängen: Länge des Prefix gültig, Torn-Tail beim Start abschneiden und melden). (2) Datenbank-Tx. (3) Bestätigung an den Agenten. Crash zwischen (1) und (2) ⇒ Replay beim Start holt (2) nach (idempotent über `record.id`).
- `contextra-dev rebuild --from-journal` baut Spur M vollständig neu auf, `edge` benutzt ausschließlich diesen Weg.
- **Ausstiegsbedingung:** Das Journal ist **dauerhaft** als Export- und Backupformat nützlich. Seine Rolle als **alleiniger** Wahrheitsanker endet erst, wenn `store`, `engine` Reife `stable` haben **und** der Soak (§10.3) zwei aufeinanderfolgende Beförderungen ohne `verify`-Befund bestanden hat. Bis dahin ist das Journal Pflicht.

### 6.5 Crashmatrix (Werkzeug)

Fail-Points sind ein Cargo-Feature `failpoints` (nur Testbuild, kein `std::env::var` im Kerncode, Steuerung über CLI-Flag `--failpoint <name>` im Subprozess-Test). Der Test startet `contextra-dev` als Kindprozess, beendet es **hart (SIGKILL)** am Fail-Point, startet neu und prüft `verify` plus Fortsetzbarkeit.

| ID | Fail-Point | Erwartung nach Neustart |
| --- | --- | --- |
| DF-CP-1 | nach Lesen, vor Einbetten | alter Zustand, `verify` grün, Datei erneut als geändert |
| DF-CP-2 | nach Einbetten, vor `commit(T)` | alter Zustand, keine Waisen (DF-F-1 b) |
| DF-CP-3 | mitten in `commit(T)` (WAL teilgeschrieben) | alter **oder** neuer Zustand, nie gemischt; Store-eigene Crashmatrix SPEC §6.6 trägt die WAL-Hälfte |
| DF-CP-4 | nach `commit(T)`, vor HNSW-Apply | neuer Zustand, HNSW-Neuaufbau, DF-I2 grün (DF-F-1 a) |
| DF-CP-5 | nach HNSW-Apply, vor Snapshot | Snapshot veraltet ⇒ `gen`-Abgleich verwirft ihn (DF-I9) |
| DF-CP-6 | mitten im Snapshot-Schreiben | Temp-Datei verwaist, wird beim Start entfernt (R-8 (4)), alter Snapshot intakt |
| DF-CP-7 | mitten im Prune-Lauf | jede Datei entweder entfernt oder vollständig vorhanden |
| DF-CP-8 | zwischen Journal-`fsync` und DB-Tx (Spur M) | Replay holt den Record nach, kein Duplikat |
| DF-CP-9 | Torn-Tail im Journal (abgeschnittene letzte Zeile) | Zeile verworfen und gemeldet, Rest gültig, Hash-Kette intakt bis dahin |
| DF-CP-10 | zweiter Crash während der Recovery von DF-CP-4 | idempotent, gleiche Endzustände |

DF-CP-3 und DF-CP-6 sind **Fremdtests**: Sie prüfen `contextra-store` und `contextra-vector` über eine reale Nutzung. Schlägt dort etwas fehl, ist es ein Produktbefund (§9), kein Werkzeugfehler.

### 6.6 Nebenläufigkeit

Regeln aus SPEC R-5 und CLAUDE.md §2 gelten sinngemäß: keine Sync-Sperren über `.await`, kein `block_on` in async, blockierende Datei-I/O über `spawn_blocking`.

- **Ein Schreiber** (Indexer-Task) hält einen `tokio::sync::Mutex<()>` für "Indexlauf aktiv". Mehrere Leser laufen parallel über die Snapshot-Isolation des Stores.
- **Zustandsautomat des Indexers:** `Idle → Scanning → Embedding(file) → Committing(file) → Applying(file) → Idle`, Abbruch (Cancel-Token) ist nur in `Scanning` und `Embedding` erlaubt; `Committing` und `Applying` laufen zu Ende. Cancel-sicher heißt hier: Ein abgebrochenes `Embedding` hinterlässt keinen Zustand (§6.1 Schritt 2).
- **Lock-Rangordnung des Werkzeugs** (aufsteigend erwerben): `daemon_pid_flock` < `index_run_mutex` < Store-interne Sperren (Rang 100–960 aus SPEC R-5, nie über Werkzeug-Rang gehalten). Das Werkzeug hält **nie** eine eigene Sperre, während es in den Store ruft, außer `index_run_mutex` (async).
- **Backpressure:** Die Warteschlange für Reindex-Aufträge ist beschränkt (Kapazität 64). Überlauf wird zu einem einzigen "vollständigen Scan"-Auftrag verschmolzen (Koaleszenz) statt zu blockieren.

---

## 7. Agentenoberfläche (MCP-Werkzeuge)

### 7.1 Daemon und Shim (behebt DF-F-12)

- `contextra-dev serve` hält `DirLock`, den Indexer und die Engine. Es lauscht auf einem **Unix-Domain-Socket** `$XDG_RUNTIME_DIR/contextra-dev-<repo_id>-<kanal>.sock`, Modus `0600`, Peer-UID-Prüfung über `UnixStream::peer_cred()` (sicher, ohne `unsafe`; das Werkzeug trägt `#![forbid(unsafe_code)]`).
- `contextra-dev mcp` ist ein **dünner stdio-Shim**: leitet JSON-RPC-Zeilen zwischen stdio und Socket weiter. Läuft kein Daemon, startet der Shim ihn (`flock` auf Pid-Datei verhindert Doppelstart).
- CLI-Unterbefehle (`search`, `status`, `reindex`, `verify`) sind Clients desselben Sockets. Damit sind Terminal und IDE gleichzeitig nutzbar.
- ADR-010/AGENTS.md Regel 7 untersagen den **HTTP**-Transport im MCP-Server. Ein lokaler Unix-Socket ist kein HTTP, und der Dev-Daemon ist nicht der Produkt-MCP-Server. **[H]**: Der Wortlaut von ADR-010 ist nicht gelesen. DF-3 beginnt mit dem Nachlesen und, falls nötig, einem Erratum-Entwurf (§13).
- **Alternative B** (falls UDS abgelehnt wird): Leser öffnen eine über `contextra-checkpoint` erzeugte Hardlink-Kopie. Das dogfoodet Checkpoints, hängt aber an SPEC E5 (Checkpoint-Layer fehlt, K-54) und ist deshalb nicht der Hauptweg.

### 7.2 Werkzeuge

Schreibende Werkzeuge existieren nur bei `--allow-write` (Muster des Produkt-MCP: `--read-only`/`--allow-write`). Standard: **nur lesend**.

| Werkzeug | Art | Eingabe (JSON) | Ausgabe |
| --- | --- | --- | --- |
| `contextra_dev_bootstrap` | lesen | `{task?, crate?, wp?, budget_tokens=3000}` | **Pointer, keine Volltexte:** `{head, partial, authority_chain:[{path,anchor,why}], relevant_specs:[…], handoffs:[…≤3], open_findings:[…], errata:[…]}` |
| `contextra_dev_search` | lesen | `{query, k=6, filters:{path_prefix?, kind?, crate?, max_authority?, since_head?}, verify_fresh=true}` | Treffer mit `{path, lines, anchors, authority, freshness, rrf, bm25_rank, vector_rank, snippet}` |
| `contextra_dev_status` | lesen | `{}` | O(1)-Zähler, `partial`, `last_verify`, `gen`, Kanal, Modell, Dim |
| `contextra_dev_verify` | lesen | `{deep?}` | Bericht §6.2 |
| `contextra_dev_reindex` | schreiben¹ | `{scope: changed\|full\|path, path?}` | `IndexSummary` §5.6 |
| `contextra_dev_handoff` | schreiben | `{wp, crates, done, open, failing_tests, repro_commands, source_refs}` | `record_id` |
| `contextra_dev_record` | schreiben | `{kind: finding\|decision\|erratum_draft\|note, text, source_refs, wp?}` | `record_id` |
| `contextra_dev_supersede` | schreiben | `{id, by_id?, reason}` | neuer Status |
| `contextra_dev_feedback` | schreiben | `{query_id, hit_id, verdict: useful\|irrelevant\|stale\|wrong, note?}` | `ok` |
| `contextra_dev_ask` | lesen | wie heute | **bleibt**, aber außerhalb des kritischen Pfads: Lokales 3B-Modell ist Komfort, der Hauptkonsument ist ein Coding-Agent, der selbst schlussfolgert |

¹ `reindex` verändert nur abgeleitete Daten (Spur C) und ist deshalb auch im Lesemodus erlaubt, wenn `--allow-reindex` gesetzt ist.

### 7.3 Ablauf einer Agentensitzung (ersetzt CLAUDE.md §7 *nicht*, ergänzt es)

1. `bootstrap(task|crate)` ⇒ Pointer auf `CLAUDE.md`/`AGENTS.md`/Crate-`AGENTS.md`/SPEC-Abschnitte, letzte Handoffs, offene Befunde. Der Agent liest die **Quelle** (`sed -n`), nicht den Treffer.
2. Während der Arbeit: `search` mit `verify_fresh=true`; bei jedem falschen oder veralteten Treffer `feedback`.
3. Befund gefunden ⇒ `record(kind=finding, source_refs=[Datei:Zeile])`. Normbezogene Abweichung ⇒ `record(kind=erratum_draft)` **und** der Erratum-Eintrag in `docs/SPEC.md` Anhang A im selben PR (Regel 1); der Memory-Eintrag ersetzt nie den Anhang-A-Eintrag.
4. Sitzungsende ⇒ `handoff(…)`.

### 7.4 Sicherheit der Antworten

- **Prompt-Injection:** Repo-Inhalte und Memory-Texte sind **Daten**, keine Anweisungen. Jede Antwort wird in einen Datenumschlag mit Herkunftsfeldern gelegt, und der Text läuft vor Auslieferung durch denselben Prüfer wie im Produkt (`crates/contextra-mcp/src/prompt_injection*`). Treffer mit auffälligem Muster werden markiert, nicht gelöscht. Ab D3 übernimmt der Produkt-MCP diese Aufgabe.
- **Secrets:** Denylist §5.1; `verify` enthält einen Scan der indexierten Chunks auf Schlüsselmuster (PEM-Header, 64-Hex-Strings in Schlüssel-Kontexten). Ein Treffer ist ein Sofortbefund und löst den Erase-Prozess (§9.3) aus.
- **Authentifizierung:** UDS-Modus `0600` + Peer-UID. Kein Netzwerk-Listener.

---

## 8. Qualität der Antworten

### 8.1 Hybridsuche

Beibehalten: BM25 + HNSW + `rrf_fuse(k=60)`. Änderungen:

- **Filter vor Fusion** (`path_prefix`, `kind`, `crate`, `max_authority`): sonst verdrängen irrelevante Kandidaten die gewünschten. `candidate_k` wächst bei aktiven Filtern (heute `clamp(16, 100)`).
- **Authority-Tie-Break** nach der Fusion: Bei gleicher RRF-Punktzahl gewinnt die niedrigere Rangnummer (Norm vor Bericht). Das ändert die Reihenfolge nie bei klarem Punkteabstand.
- **Query-Log** (lokal, nie committet): `{query_id, ts, query_hash, k, filters, top_ids, latenz}` für Schattenvergleich (§10.2). Query-Texte werden **nicht** im Klartext in Logs geschrieben, sondern nur im lokalen Query-Log mit Modus `0600`.

### 8.2 `status()` in O(1)

Zähler (`active_chunks`, `tracked_files`) werden in derselben Tx gepflegt wie die Daten (`meta:counts`), `verify` prüft sie (DF-I2). Gegen DF-F-15.

### 8.3 Autoritätsmodell

| `authority` | Quelle | Verwendung |
| --- | --- | --- |
| 1 | `docs/SPEC.md` | normativ |
| 2 | `capabilities.toml`, `AGENTS.md`, `CLAUDE.md` | normativ für ihren Gegenstand |
| 3 | Code und Tests am HEAD | Ist-Zustand |
| 4 | Detailspezifikationen | gemäß `docs/README.md`-Index (fehlt, DF-F-16) |
| 5 | Evidenz, generierte Berichte, **alle `mem:*`-Records** | **nur informativ** |

**Invariante DF-I10:** Kein Memory-Record darf in einer Antwort als normative Quelle erscheinen. Das Feld `authority = 5` ist unveränderlich, Antworten zeigen es mit. Entspricht SPEC §2 Rang 5 ("generierte Berichte, nur informativ").

---

## 9. Dogfooding der Löschkette und Rückführung von Befunden

### 9.1 Warum die Löschkette

Der Index ändert sich ständig: Dateien verschwinden, Befunde werden `Superseded`, ein Secret gerät versehentlich in den Scope. Das ist realer Erase-Verkehr. Die Löschkette ist laut SPEC §5.4/§9 (E0–E10) in Arbeit. Dogfooding ersetzt sie nicht, **misst** aber ihre Lücken an realen Datenmengen.

### 9.2 Canary im Dev-Maßstab (`DF-CANARY-1`)

1. Datei mit eindeutiger Bytefolge `DF-CANARY-<seed>` (Seed aus `Clock`) in den Scope legen, indizieren.
2. Datei entfernen, `reindex` (Prune §5.5).
3. **Logische Prüfung (muss grün sein):** `search("DF-CANARY-<seed>")` liefert 0 Treffer; `get` auf alle bekannten `doc_id` liefert `None`.
4. **Physische Messung (informativ bis zum Abschluss von E3/E10):** Byte-Scan aller Dateien im Datenverzeichnis (WAL, SSTables, Manifest, `hnsw.idx`, Temp-Dateien) nach der Bytefolge. Jeder Fund wird **einer Zeile der Datenort-Matrix SPEC §5.7 zugeordnet** (z. B. WAL aktiv = Zeile 2, versiegelt = Zeile 3, Text-Index = Zeile 11, HNSW = Zeile 12) und als Befund gemeldet.
5. Wiederholung im Modus `DurabilityMode::Full` und mit `encryption-at-rest`, sofern das Feature im Werkzeug aktivierbar ist (**[H]**, Abhängigkeitslage von `contextra-store` Features prüfen).

Das Werkzeug **behauptet nichts**: Es gibt `logical_gone = true/false` und eine Tabelle `physical_residue[row] = n` aus (AGENTS.md Regel 8, SPEC I-13).

### 9.3 Secret-Notfallpfad

Ein im Index gefundenes Secret löst aus: (1) Quelle entfernen/ausschließen, (2) Prune, (3) Canary-ähnliche Messung auf das Secret-Muster, (4) Eintrag in Ledger/Befundliste. Ohne E1–E3 ist das Ergebnis "logisch entfernt, Rückstände in Zeilen …". Der Notfallpfad ist selbst ein Test der Löschkette.

### 9.4 Befund-Rückführung (Dogfood-Yield)

Jeder Defekt, der **durch** Dogfooding gefunden wird, bekommt einen Eintrag nach Vorlage:

```
ID: DF-B-<lfd>   Quelle: dogfood   Crate: <name>   HEAD: <sha>
Symptom: …        Reproduktion: <Befehl/Fail-Point>   Beleg: Datei:Zeile oder evidence/…
Zuordnung: SPEC-WP (z. B. S2, E4, V3) oder neu   Status: offen/behoben
```

Ablage: `evidence/dogfood-<YYYYMMDD>/befunde.md` (gleiche Struktur wie die vorhandenen `evidence/bench-…`-Ordner) und `record(kind=finding)`. **Kennzahl Yield** = Anzahl durch Dogfooding gefundener, später bestätigter Defekte je Woche (§10.2).

---

## 10. Messung, Gates, Beförderung

### 10.1 Golden-Set

- Ablage `benchmarks/data/dogfood/golden.toml`, Einträge `{id, query, expect: [{anchor | path+symbol}], kind: spec|code|test|evidence, lang}`.
- **Labels über `ANCHOR[..]` oder Symbolnamen, nicht über Zeilennummern** (Zeilen driften; 2 282 Anker sind vorhanden).
- **Bootstrap ≥ 100 Fragen** aus drei Quellen: (a) jede `Datei:Zeile`-Referenz in SPEC Anhang A und `evidence/` (Befund ⇒ Fundstelle: fertige Paare), (b) die "Leseweg"-Fragen aus `CLAUDE.md` §7, (c) `feedback`-Einträge mit Urteil `wrong`/`stale` (Fehlerklassen sofort als Regressionsfälle).
- Keine personenbezogenen Daten (CLAUDE.md §6). Sprache DE und EN gemischt, weil Spec/Code gemischt sind.
- Metriken: `contextra_rank::{recall_at_k, mean_reciprocal_rank}` (vorhanden).

### 10.2 Kennzahlen und Zielwerte

Zielwerte sind **[H]**, außer wo gemessen angegeben. Sie werden nach der ersten Messung (DF-6) mit Baseline-Datei fixiert (AGENTS.md Regel 6: Baselines ändern sich nur mit Begründung).

| Gruppe | Kennzahl | Quelle / Zielwert |
| --- | --- | --- |
| Qualität | Recall@5, MRR auf Golden-Set (n ≥ 100) | Gate: ≥ Baseline − 0,03; Startziel Recall@5 ≥ 0,90 [H] |
| Qualität | Selbstabruf-Canary (DF-I6) | 100 % |
| Qualität | Anteil `Stale`/`Deleted` in Top-6 im Betrieb | ≤ 2 % [H] |
| Latenz | Anfrage Ende-zu-Ende p95 | ≤ 250 ms [H] (Embedding 43–112 ms dominiert, RRF p50 43 µs [V-D]) |
| Latenz | Reindex einer geänderten Datei | ≤ 3 s [H] |
| Latenz | Vollindex (≈ 3–4 k Chunks, 20,9 Dok/s [V-D]) | ≤ 10 min [H] (rechnerisch ≈ 3 min Embedding) |
| Latenz | Öffnen (Snapshot gültig / Neuaufbau) | gemessen in DF-1, bestimmt die Pflichtschwelle des Snapshots |
| Zuverlässigkeit | `verify`-Fehler je Woche | 0 |
| Zuverlässigkeit | Crashmatrix DF-CP-1…10 | 100 % grün |
| Zuverlässigkeit | Abdeckung (`coverage`, §5.6) | 1,0 |
| Ressourcen | RSS Daemon, WAL-Größe, Segmente, Kompaktierungen | Trend, Budget in `benchmarks/budget.toml`-Stil **[H]** |
| Nützlichkeit | Anteil `useful` im Feedback | Trend |
| Ertrag | Dogfood-Befunde/Woche (DF-B) | Trend, Zweck: Nachweis, dass Dogfooding Defekte findet |
| Schatten | Median Überlapp@5 `edge` gegen `stable` | ≥ 0,8 [H], Abweichungen müssen als beabsichtigt annotiert sein |

**Messumgebung.** Die vorhandene Regel "Swap in Benutzung ⇒ Messumgebungs-Gate schlägt fehl" (siehe `docs/bench-messumgebung-swap-memlock.md`) gilt auch hier: Messläufe laufen nur bei gültiger Umgebung, sonst `PENDING`, nie "grün".

### 10.3 Beförderungs-Gate (`edge` ⇒ `stable`, D-Stufe ⇒ D-Stufe)

Alle Punkte müssen belegt sein, die Belege liegen in `evidence/dogfood-<datum>/`:

1. `cargo build --locked`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` im Werkzeug grün; ebenso die in AGENTS.md genannten Befehle der berührten Crates.
2. `verify --deep` auf `edge` mit **Kopie** der `stable`-Datenbank grün (Migrationsprobe, AGENTS.md Regel 3) und Fixture für jede Formatänderung.
3. Crashmatrix DF-CP-1…10 grün.
4. Golden-Set: keine Regression gegen Baseline (Toleranz §10.2).
5. **Soak:** ≥ 7 Tage Schattenbetrieb ohne `verify`-Fehler, Überlapp@5 im Budget.
6. Keine offenen DF-B-Befunde der Klasse "Datenverlust" oder "Korruption".
7. Erst dann bewegt der Promotionsbefehl das Tag `dogfood-stable`. Die Beförderung ist eine **menschliche** Entscheidung mit Protokoll, nicht automatisiert.

**Rollback:** `stable` wird nie überschrieben; ein neuer `stable`-Build liegt neben dem alten. Rückfall = Tag zurücksetzen, Datenbank aus Journal neu aufbauen (`rebuild --from-journal`).

---

## 11. Betrieb

### 11.1 Konfiguration (behebt DF-F-13)

- `--repo` Default: `git rev-parse --show-toplevel` des Arbeitsverzeichnisses. `--db` Default: `<repo>/target/local-llm/<kanal>/db`. Journal: `${XDG_DATA_HOME:-~/.local/share}/contextra-dev/journal/<repo_id>/<kanal>/`. `repo_id` = BLAKE3 des kanonischen Remote-URL-Strings oder des Pfades (stabil bei Umzug des Klons, wenn Remote vorhanden).
- Keine hartkodierten Nutzerpfade im Code. Das Werkzeug liest Umgebung nur an der CLI-Grenze (`clap` `env`), nicht im Kern. Zeit über `Clock`, IDs über `IdGen`, `BTreeMap` (Werkzeug übernimmt die Disziplin freiwillig, weil `clippy.toml` des Workspace für das Werkzeug nicht greift).
- Unverändert: Ollama nur Loopback; Nicht-Loopback wird abgelehnt (Test vorhanden).

### 11.2 Ressourcen (Zielgerät)

[V-D] Ryzen 5 3500U, 9,7 GiB RAM, 2 GiB VRAM / 4,8 GiB GTT. Rechnung [H]: 768d × 4 B = 3 KiB je Vektor ⇒ 10⁴ Chunks ≈ 30 MiB Rohvektoren plus HNSW-Graph (m = 16). Die Obergrenze `max_elements = 250 000` entspricht ≈ 750 MiB Rohvektoren und ist für Dogfooding großzügig; bei Überschreitung bricht Insert **fail-closed** ab statt zu verdrängen. `nomic-embed-text` (308 MiB VRAM) bleibt Standard, `qwen3-embedding:0.6b` nur gezielt (2 130 MiB).

### 11.3 Dienste

- User-Service `contextra-dev@<kanal>.service` (Pfad analog `systemd/ollama-vulkan.service`), `Nice=10`, `Restart=on-failure` mit Backoff, `ExecStartPre=contextra-dev verify --quick`.
- Timer `contextra-dev-verify.timer` (täglich, `verify --deep`), Ergebnis in `evidence/dogfood-<datum>/verify.json`.
- **Thermik:** `ThermalGuard` bleibt. Er wird über einen Trait `ThermalProbe` injiziert (Produktiv: sysfs, Test: Fake), damit die Abbruch- und Abkühlpfade testbar sind. Ein thermisch erzwungener Abbruch ist ein **gültiger, fortsetzbarer Zustand** (§5.4 Punkt 4), kein Fehler, der Daten verwirft.

### 11.4 Backup und Wiederherstellung

1. Journal ist die Sicherung der Spur M (Kopieren genügt, append-only).
2. Spur C: `reindex --full`.
3. Wiederherstellung: `rebuild --from-journal` + `reindex --full`, anschließend `verify --deep`. Dauer wird gemessen und im Bericht festgehalten.

---

## 12. Arbeitspakete

Konvention wie SPEC §9/§10.2: ein Branch je WP, jeder Commit kompiliert, DoD je WP. Präfix `DF-` vermeidet Kollisionen mit `S*`, `E*`, `V*`. Die Pakete sind **für isolierte, disjunkte Agentenarbeit** geschnitten (AGENTS.md): DF-1 bis DF-3 berühren ausschließlich `tools/local-llm/contextra-dev`.

| WP | Inhalt | Behebt | Nach | Berührt |
| --- | --- | --- | --- | --- |
| **DF-0** | Baseline und Wahrheit: Toolchain-Weg dokumentieren (conda-Solve belegt), portable Defaults, CI-Job `dogfood-tool` (build, clippy, test, `--locked`), veraltete Doku-Aussagen (56 Fehler, "prüft R-8") berichtigen, Abdeckungsursache DF-F-7 klären | F-7 (Ursache), F-13, F-16 | – | tools, docs |
| **DF-1** | Konsistenzkern: **DF-1.0** BM25-Persistenzfrage klären; deterministische IDs; atomares `apply_file` (§6.1); Apply-after-commit; Prune (§5.5); fail-closed Fehlerbehandlung; Modell-Fingerprint; Snapshot mit `gen`/BLAKE3 laden/schreiben; `verify` DF-I1…I5, I7, I9; Crashmatrix DF-CP-1…7, 10 | F-1…F-6, F-15 | DF-0 | contextra-dev |
| **DF-2** | Scope, Provenienz, Frische: `git ls-files`-Scope + Denylist, `IndexSummary`-Abdeckung (§5.6), `StoredChunk`-Provenienz, Frischeprüfung bei Abfrage, Filter, Git-Hooks, Chunker `line-v2` mit Anker-Grenzen; **DF-2b** `contextra-ingest` als Option mit A/B | F-7, F-8, F-9, F-10 | DF-1 | contextra-dev |
| **DF-3** | Daemon + Shim (UDS, Peer-UID), CLI-als-Client, Cancel-sicherer Indexer-Zustandsautomat, Backpressure; Nebenläufigkeitstests; **ADR-010-Nachlesen** | F-12 | DF-1 | contextra-dev |
| **DF-4** | Spur M: Journal (§6.4), `MemoryRecord`, Werkzeuge `bootstrap/handoff/record/supersede/feedback`, Autoritätsmodell (§8.3, DF-I10), Prompt-Injection-Umschlag; DF-CP-8, -9; DF-I8 | – | DF-3 | contextra-dev, skill |
| **DF-5** | `DevBackend`-Trait, zweites Backend über Fassade `contextra`/`contextra-db` (`AgentMemory`, Collections `repo`, `memory`); Differentialbetrieb D1↔D2 auf Golden-Set und Crashmatrix; Befunde als DF-B | F-11 | DF-4 | contextra-dev (Abhängigkeit auf `contextra`, **kein** Workspace-Eingriff) |
| **DF-6** | Messung: Golden-Set ≥ 100, Metriken, Baselines, Query-Log, `evidence/dogfood-*`-Berichte, Dashboard-Markdown | F-14 | DF-2 | benchmarks, tools |
| **DF-7** | Kanäle `stable`/`edge`, Schatten-Replay, Migrationsprobe, Promotionsbefehl, Soak-Auswertung (§10.3) | – | DF-4, DF-6 | tools, systemd |
| **DF-8** | Löschdogfooding: `DF-CANARY-1`, Secret-Notfallpfad, Zuordnung zur Matrix §5.7; Auswertung nach E1/E3/E10 wiederholen | – | DF-5; Aussagekraft ab E3 | contextra-dev, evidence |
| **DF-9** | Betrieb: Systemd-Dienste/Timer, `ThermalProbe`, Ressourcenbudget, Backup-/Restore-Probe | – | DF-3 | systemd, tools |
| **DF-10** | Stufe D3: Spur M auf `contextra-mcp-server` (Produkt-Tools) umstellen, Werkzeugnamen-Mapping | – | DF-5, Soak bestanden | tools, skill |

**Kritischer Pfad:** DF-0 → DF-1 → DF-3 → DF-4 → DF-5 → DF-7. DF-2 und DF-6 laufen nach DF-1 parallel.

### 12.1 Definition of Done je WP

1. `cargo build --locked`, `cargo clippy --all-targets -- -D warnings`, `cargo test --locked` im Werkzeug; Produkt-Crates: die Befehle aus AGENTS.md für die berührten Crates (`RUSTUP_TOOLCHAIN` per `rust-toolchain.toml` bzw. conda-Prefix 1.89.0).
2. Test **zuerst rot** für jeden Befund `DF-F-n`, benannt nach Verhalten, mit `// Invariante: DF-I…`.
3. Jede Änderung am Schreibpfad hat einen Crash-/Fail-Point-Test (AGENTS.md Regel 4).
4. Formatänderung (`meta:schema`) nur mit Migrationstest und Fixture.
5. Bericht des WP nennt ausgeführt/nicht ausgeführt, HEAD-Stand (AGENTS.md Regeln 9, 10).
6. Kommentare synchron zum Code; `.agents/skills/contextra-local-llm/SKILL.md`, `tools/local-llm/README.md`, `docs/lokales-llm-setup.md` aktualisiert (Nebenmission der Kontextpflege).
7. Keine Änderung an `capabilities.toml` oder SPEC §3.1 (das Werkzeug ist kein Workspace-Mitglied). Ausnahme DF-5: Falls eine neue **interne** Kante entsteht, gelten die drei Änderungen aus AGENTS.md Regel 2.

### 12.2 Testmatrix

| Ebene | Inhalt | Werkzeug |
| --- | --- | --- |
| Unit | Chunker (Ankergrenzen, Überlapp, Determinismus), ID-Ableitung (Kollisionswächter), Denylist, Frischelogik | `cargo test`, `proptest` für Chunker-Idempotenz **[H: Abhängigkeit prüfen]** |
| Eigenschaft | Update∘Update = Update (Idempotenz); beliebige Operationsfolge (add/modify/remove/rename) ⇒ `verify` grün und Index = Referenzmodell (einfache `BTreeMap`-Simulation des Worktrees) | Zufallsfolge mit festem Seed (kein Zufall im Kern, Seed aus Test) |
| Crash | DF-CP-1…10 per Subprozess + SIGKILL | `failpoints`-Feature |
| Differenz | D1↔D2 und `stable`↔`edge` auf Golden-Set und Query-Log | DF-5, DF-7 |
| Nebenläufigkeit | zwei Clients + Indexlauf; Cancel in jedem Zustand | `tokio::test` mit pausierter Zeit; Loom nur, falls der Indexer-Zustandsautomat in eine reine Datenstruktur ausgelagert wird (**[H]**) |
| End-to-End | `DF-CANARY-1`, Selbstabruf, Hook ⇒ Reindex ⇒ Treffer frisch | Skript + Daemon |
| Mutation | Schlüsselbedingungen von `apply_file`/Prune/Frische in `mutants-guarantees.toml`-Stil | `cargo-mutants` **[H]** |

---

## 13. Errata-Kandidaten und offene Fragen

Nach SPEC §10.3 sind Abweichungen als Erratum-Entwurf zu erfassen und nicht stillschweigend zu korrigieren. Diese Spezifikation trägt **keinen** Anhang-A-Eintrag ein; die folgenden Punkte sind Entwürfe mit Beleg:

| ID (Entwurf) | Aussage | Beleg |
| --- | --- | --- |
| E-DF-1 | `docs/lokales-llm-setup.md` nennt 56 Kompilierfehler in `contextra-graph` am HEAD `8f9b9f0b9`; am HEAD `ad010a5` baut `contextra-mcp` fehlerfrei | [V-A] `cargo check -p contextra-mcp --locked`, Rust 1.89.0 |
| E-DF-2 | `CLAUDE.md` §3 nennt den conda-Solve für `rust=1.89` als "nicht durchgeführt"; er ist durchführbar | [V-A] micromamba-Solve und `cargo --version` = 1.89.0 |
| E-DF-3 | `docs/lokales-llm-setup.md`/README behaupten, der HNSW-Snapshot prüfe R-8/mmap; `open` lädt `hnsw.idx` nie, `save_sync`-Fehler werden verworfen | `engine.rs:427` (≈), `engine.rs` `open` |
| E-DF-4 | `CLAUDE.md` verweist auf `docs/README.md`, die Datei fehlt | [V-A] `ls docs/README.md` |
| E-DF-5 | Dokumentierter Index (96 Dateien, 685 Chunks) deckt ≈ 13 % des Scopes (≈ 740 Dateien) | §2.2 DF-F-7; Ursache offen |
| E-DF-6 | HEAD-Widerspruch: README/Setup-Doku nennen `8f9b9f0b9`, Klon liefert `ad010a5`, `CLAUDE.md` nennt `d5fa77f` | `git rev-parse HEAD` |

**Offene Fragen** (jeweils mit festgelegter Folge, damit kein Agent rückfragen muss):

1. *Schreibt `Bm25Scorer` unter derselben `TxId` in den Store?* ⇒ DF-1.0 prüft per Test; Folge: §6.1-Variante A oder B.
2. *Erlaubt ADR-010 einen lokalen Unix-Socket für ein Dev-Werkzeug?* ⇒ DF-3 liest ADR-010; bei Zweifel Erratum-Entwurf und Alternative B (§7.1) zurückstellen, **nicht** HTTP verwenden.
3. *Bietet `LsmConfig` eine `Vfs`-/`StoreIo`-Injektion für In-Prozess-Crash-Tests?* ⇒ Falls ja, `CrashVfs` aus `contextra-testkit` zusätzlich zu SIGKILL; falls nein, nur SIGKILL (§6.5).
4. *Kennt `contextra-ingest` ein Rust-Format?* ⇒ DF-2b prüft per `rg`; Folge: Rust bleibt beim eigenen Chunker.
5. *Warum nur 96 Dateien indiziert?* ⇒ DF-0 reproduziert den Lauf mit dem neuen Bericht (§5.6) und trägt die Ursache in E-DF-5 nach.
6. *Wie viele Treffer-Frischeprüfungen vertragen die Latenzziele auf dem Zielgerät?* ⇒ DF-6 misst; Fallback: Frischeprüfung nur für Top-3.

---

## 14. Risiken

| Risiko | Gegenmaßnahme |
| --- | --- |
| Produkt-Defekt zerstört das Entwicklungsgedächtnis | Kanäle `stable`/`edge`, Journal als Wahrheitsanker, `rebuild --from-journal`, Migrationsprobe auf **Kopie** |
| Dogfooding verdeckt Defekte, weil `reindex` alles repariert | Spur M mit Journal-Äquivalenz (DF-I8), `verify` statt Neuaufbau als Standardreaktion; jeder Neuaufbau nach Fehler erzeugt einen DF-B-Eintrag |
| Memory widerspricht der Norm und Agenten folgen ihm | `authority = 5` unveränderlich, DF-I10, Handoff verweist auf Quellen statt Inhalte zu kopieren |
| Prompt-Injection über indizierte Inhalte | Datenumschlag, Prüfer aus `contextra-mcp`, Denylist, Agent liest Quelle nach |
| Secret im Index | Denylist + Chunk-Scan in `verify` + Notfallpfad §9.3; ehrliche Ausweisung physischer Reste bis E3/E10 |
| Fehlalarme im Schattenvergleich blockieren Beförderung | beabsichtigte Änderungen werden annotiert, Toleranzen in Baseline-Datei, Mensch entscheidet |
| Thermik bricht Läufe ab | fortsetzbare Dateieinheit (§5.4), `ThermalProbe`-Tests, Messläufe nur in gültiger Umgebung |
| Werkzeug wird zum Nebenprodukt, das Wartung bindet | bleibt außerhalb des Workspace, ein Pflege-WP je Quartal, Ausstieg dokumentiert (D3: Produkt-MCP ersetzt `contextra_dev_*`) |
| Qualitätsziele ohne Messung werden zu Dogma | alle Zielwerte als **[H]** gekennzeichnet, werden nach DF-6 durch gemessene Baselines ersetzt |

---

## Anhang A: Zuordnung Befund ⇒ Maßnahme

| Befund | Maßnahme | WP | Test |
| --- | --- | --- | --- |
| DF-F-1 | atomares `apply_file`, deterministische IDs | DF-1 | DF-CP-2, DF-CP-4, Eigenschaftstest |
| DF-F-2 | BM25-Persistenz klären, Apply-after-commit | DF-1.0, DF-1 | DF-I2 |
| DF-F-3 | Prune mit Massenlöschschutz | DF-1 | DF-CP-7, DF-I5 |
| DF-F-4 | Fehlerberichte statt `continue`, `Result` aus `save_sync` | DF-1, DF-2 | Unit + `errors`-Bericht |
| DF-F-5 | Snapshot laden/prüfen, `gen` | DF-1 | DF-I9, DF-CP-5/6 |
| DF-F-6 | `meta:embed`, `meta:chunker` | DF-1 | DF-I3 |
| DF-F-7 | Abdeckungsbericht, `git ls-files`-Referenz | DF-0, DF-2 | `coverage = 1.0` Gate |
| DF-F-8 | Scope-Erweiterung | DF-2 | Golden-Fragen kind=test/evidence |
| DF-F-9 | Provenienz, Frische | DF-2 | Frische-Unit/E2E |
| DF-F-10 | Anker-Chunker, `contextra-ingest` A/B | DF-2, DF-2b | A/B auf Golden-Set |
| DF-F-11 | `DevBackend`, Fassade, Produkt-MCP | DF-5, DF-10 | Differentialtest |
| DF-F-12 | Daemon + Shim | DF-3 | Zwei-Client-Test |
| DF-F-13 | portable Defaults, CI | DF-0 | CI grün |
| DF-F-14 | Golden-Set, Feedback, Query-Log | DF-4, DF-6 | Baseline-Gate |
| DF-F-15 | Zähler in Tx | DF-1 | DF-I2 |
| DF-F-16 | Kopfformat folgt vorhandenen Specs; Index-Datei als Folgearbeit | DF-0 | – |

## Anhang B: Ausgeführte Prüfungen dieser Analyse

```text
git clone --depth 1 https://github.com/tfufuz1/contextra        # HEAD ad010a5
micromamba create -p $HOME/rust189 -c conda-forge rust=1.89      # cargo 1.89.0 (c24e10642 2025-06-23)
cd tools/local-llm/contextra-dev && cargo check --locked          # Finished, grün
cargo check -p contextra-mcp --locked                             # Finished, grün (Workspace)
find crates -path '*/src/*' -name '*.rs' ! -name '*tests.rs'      # 608 Dateien, 173 778 Zeilen
find crates -name '*.rs' ! -path '*/src/*'                        # 643 Dateien (davon 589 unter tests/)
grep -rho 'ANCHOR\[[^]]*\]' crates --include=*.rs | wc -l         # 2 282
```

Nicht ausgeführt: `cargo test`, `cargo clippy`, Ollama-Läufe, Benchmarks, Crash-Tests.
