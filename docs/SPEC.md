# Contextra – Master-Spezifikation (MSA v4.1)

*Stand 05.12.2026 · v4.1 = v4.0 + Erratum `E-50` (vertikale Verschmelzung, `D-66`…`D-77`, HEAD `ad9f3cd99`) · v4.0: Basis Branch `mvcc/wp-03b-registration`, HEAD `b739c6ab0` · Status: normativ · Register: `docs/ENTSCHEIDUNGEN.md` Rev. 9 (`D-01`…`D-77`)*

> **v4.1 (Rev. 9).** Contextra ist ein Prozess mit **einer** Wahrheit: ein Commit-Batch je Transaktion mit einem `fsync`, eine Sequenzdomäne `CommitSeq`, ein dichter Slot-Raum je Collection mit einer Sichtbarkeitstabelle, Indizes als abgeleitete Sichten, die mit demselben Flush persistiert werden. Herleitung und Befunde `A-01`…`A-20`: `docs/architektur-neuentscheidung-2026-12-05.md`. Wo ältere Abschnitte widersprechen, gilt §6.9.

> **Verifikationsgrenze.** Grundlage dieser Fassung sind: (1) Code-Lesung am HEAD; (2) Build und Start des Release-Pfads `contextra-mcp-server` (Debug-Profil) mit fünf Provider-Werten, alle Exit 1 (`B-08`); (3) Auswertung von `evidence/bench-20261202T011303Z-b792f7f32/` (248 Criterion-Benchmarks, 45 davon nicht belastbar), `evidence/2026-12-01-*`, `evidence/2026-11-30-*`, `target/criterion/` und `benchmarks/results/local_llm_contextra_bench.md`; (4) gezielte Lektüre von `docs/concepts/*` und des Archivstands vom 10.11.2026 (Commit `b0ec208dc`, damals `crates/archive/`; nur gelesen, **nicht gebaut**). Für diese Fassung lief **keine** Testsuite und **kein** Benchmark neu. Jede Zielzahl ist ein Gate, kein Messwert; Messwerte sind als solche markiert.

---

## 0. Lesekarte

Ein Coding-Agent liest vor jeder Änderung **§1–§4 und §11** sowie genau den Abschnitt seines Arbeitspakets.

| Thema | Abschnitt | Register |
| --- | --- | --- |
| Produkt, Zielgruppe, Nicht-Ziele | §1 | `D-46`, `D-61` |
| Rangfolge der Quellen | §2 | – |
| Crate-Karte, Ringe, Rückbau, Archiv | §3 | `D-27`…`D-33`, `D-50`, `D-58`, `D-62` |
| Engineering-Regeln | §4 | `D-36`, `D-55`, `D-56`, `D-57` |
| Dokumentmodell, Löschung, Collections | §5 | `D-01`, `D-06`, `D-34`, `D-49` |
| Store, WAL, MVCC, Ports, Checkpoint | §6 | `D-26`, `D-31`, `D-35`, `D-40`…`D-42`, `D-56`, `D-67`, `D-69` |
| **Commit- und Sichtbarkeitsmodell (Kern der Verschmelzung)** | **§6.9** | **`D-66`…`D-70`** |
| Ingest, Inferenz, Embedding-Ökonomie | §7 | `D-48`, `D-50`, `D-51` |
| Abruf: Hybrid-Suche, Vektor, Text, Graph, Kontext-Packer, MCP | §8 | `D-37`, `D-39`, `D-43`, `D-44`, `D-52`…`D-54`, `D-58`, `D-59`, `D-70`…`D-73`, `D-75` |
| Ressourcen, Plattformen, Betrieb | §9 | `D-55`, `D-57` |
| CI, Benchmarks, Abnahme | §10 | `D-38`, `D-45`, `D-59` |
| Arbeitsplan | §11 | `D-47`, `D-76` |
| Verschlüsselung at rest | §6.8 | `D-63` |
| Algorithmenkatalog (behalten, zurückholen, verwerfen) | §8.9 | `D-64` |

Große generierte Berichte (`docs/CONTEXTRA_INTERFACE_SPECIFICATION_*.md`, `docs/crate-coupling-report.md`) nie vollständig laden. `docs/concepts/*` ist **informativ**; verbindlich ist nur, was §1–§11 oder das Register daraus übernehmen.

---

## 1. Produktauftrag und messbare Ziele

**Auftrag.** Contextra ist die lokale, nachvollziehbare Wissensschicht für LLMs und Agenten in europäischen Unternehmen: Dokumente einlesen, mit Quellenangabe finden, unter einem Token-Budget als Kontext liefern, Zugriffsrechte beachten, nachweisbar löschen, Qualität messen. Auslieferung als Rust-Bibliothek (`contextra`), als ein Binary `contextra` (CLI und Stdio-MCP-Server) und später als Python-Paket.

**Zielgruppe (`D-46`).** Unternehmen mit eigenem Entwickler- oder IT-Team, die LLMs mit eigenen Daten auf eigener Hardware betreiben. Referenzgerät ist ein Büro-Rechner (4 Kerne, 8 GB RAM, SSD); größere Server sind zulässig, aber nicht Bemessungsgrundlage.

**Nicht-Ziele (`D-46`, `D-61`).** Kein Agenten-Framework, keine eigene LLM-Inferenz (kein Candle, kein KV-Cache-Store), kein Modell-Routing per Bandit, keine Git-artige Versionierung (Branches, Merges, Prolly-Trees), kein Krypto-Shredding je Löscheinheit, keine signierten Löschbeweise, kein Netzwerk-Listener im MCP-Server, keine Rechtsberatung (AVV-/Art.-30-Generatoren).

**Produktziele in Prioritätsreihenfolge:**

1. **(P0) Benutzbarkeit.** Auf einem frischen Rechner: Binary starten, Ordner einlesen, Frage stellen, Treffer mit Quelle erhalten, Dokument löschen, Treffer verschwinden. Das ist der Abnahmetest `E2E-0` (§10.4); er läuft gegen das Release-Binary ohne Testfeatures.
2. **(P1) Retrieval-Qualität und Latenz.** Hybrid ≥ bester Einzel-Retriever auf der Eval-Suite (§10.5); parallele Signale; genau 1× Hydration nach der Fusion; Hybrid-Query p50 ≤ 2 ms, p99 ≤ 8 ms auf R1 (100k Chunks, 384 d, ohne Embedding).
3. **(P2) Ressourcenschonung.** Feste Speicherobergrenze mit Buchführung statt OOM (`D-55`); 100k Chunks à 384 d ≤ 512 MiB RSS ohne Modell; Kontext-Packer spart LLM-Token (`D-52`); Embedding wird nie doppelt gerechnet (`D-51`).
4. **(P3) Crash-Sicherheit und saubere Nebenläufigkeit.** Kein Verlust bestätigter Commits; Snapshot-Isolation über `last_applied_seq` (nie `u64::MAX` im Lesepfad); widerspruchsfreie Lock-Ordnung; Torn Tail und Korruption werden unterschieden (`D-56`).
5. **(P4) Ehrliche, atomare Löschung.** Löschen eines Dokuments entfernt **alle** seine Chunks in einer Transaktion (`D-49`); `erase` mit G1-ReadGate und G3-Dateisystem-Purge (`D-34`); Garantiegrenze nach `AGENTS.md` Regel 8.
6. **(P5) Produktionsreife.** 0 Panics im Produktionspfad, `unsafe` nur in `contextra-sys`/`contextra-simd`, `deny.toml` ohne Ausnahmen, CI grün auf Linux, macOS und Windows (`D-57`).

---

## 2. Quellen und Rangfolge

Bei Widerspruch gewinnt die niedrigere Rangzahl:

1. **`docs/SPEC.md` (MSA v4.0)**
2. **`docs/ENTSCHEIDUNGEN.md` (Rev. 8)**
3. **`capabilities.toml`** (wird je Arbeitspaket auf §3.1 gezogen)
4. **Code am HEAD mit grünen Tests**
5. **Crate-Doku** (`crates/<crate>/{AGENTS,TASKS,PLAN,SPEC,API}.md`), `TASKS.md`
6. **Informativ:** `docs/concepts/*`, `docs/beratung-produktstrategie-2026-12-03.md`, Evidenzberichte, `docs/archiv-extrakt-2026-11-10.md` (Archiv = Commit `b0ec208dc`)

---

## 3. Ziel-Architektur

### 3.1 Crate-Karte

Ring 0 ist frei von `tokio`. `[dev-dependencies]` dürfen `contextra-testkit` und niedrigere Ringe nutzen. **Status** beschreibt den HEAD.

| Crate | Ring/Klasse | Zweck | Interne `[dependencies]` | Unsafe | Status |
| --- | --- | --- | --- | --- | --- |
| `contextra-types` | 0/B | Grundtypen, `ContextraError` ≤ 24 B | – | nein | vorhanden |
| `contextra-ports` | 0/B | Traits (`Clock`, `Rng`, `Vfs`, `StorageEngine`, `EmbeddingProvider`, `Erasure*`) | `types` | nein | vorhanden |
| `contextra-sync` | 0/A | Sync-Fassade (`parking_lot` / `cfg(contextra_loom)`) | – | nein | vorhanden |
| `contextra-sys` | 0/A | OS-Schicht: `mmap`, `DirLock`, `write_atomic`, `sync_dir`, `FsClass`, `PlatformCaps` | – | **Insel** | vorhanden |
| `contextra-simd` | 0/A | Distanz-Kernels (AVX2, AVX-512, NEON) mit NaN/Inf-Prüfung | `types` (opt.) | **Insel** | vorhanden |
| `contextra-crypto` | 0/A | `KeyManager`, `WalHmac` (MFW3), `hkdf_expand`/`ledger_mac` | `ports`, `types` | nein | vorhanden |
| `contextra-vector` | 0/A | Flat-Scan (Grundpfad) + HNSW (Beschleuniger), SQ8, Vektorsegmente per `mmap`, ACORN (`D-70`) | `mvcc`, `ports`, `simd`, `sys`, `types` | nein | vorhanden; Flat-Pfad fehlt, Persistenz unverdrahtet (`A-14`, `A-16`) |
| `contextra-text` | 0/A | BM25/WAND, deutscher Analyzer, Delta-Postings, SIEVE-Cache | `ports`, `types` | nein | vorhanden |
| `contextra-graph` | 0/A | CSR-Graph, PPR, Hyperedges — **Feature `graph`, Default aus** (`D-58`) | `ports`, `types` | nein | vorhanden |
| `contextra-rank` | 0/A | Gewichtetes RRF, Top-k, `ProvenanceRecord` | `ports`, `types` | nein | vorhanden |
| `contextra-store` | 1/B | LSM, WAL, Manifest, SIEVE-Block-Cache, Löschkern, `txn/` (Pins, Staging-Puffer, SSI; aus `mvcc`) | `crypto`, `ports`, `sync`, `sys`, `types` | nein | vorhanden |
| `contextra-checkpoint` | 1/B | Backup und Restore mit Index-Rebuild-Vertrag | `ports`, `types` | nein | vorhanden |
| `contextra-ingest` | 2/A | **neu** (`D-50`): Format-Extraktion, Normalisierung, strukturbewusster Chunker | `types` | nein | im Archiv, nicht gebaut |
| `contextra-infer-http` | 2/A | **umbenannt aus `contextra-infer-ollama`** (`D-48`): Ollama- und OpenAI-kompatible Embedding-/Rerank-Endpunkte | `ports`, `types` | nein | vorhanden (OpenAI-Dialekt nur Embedding) |
| `contextra-infer-onnx` | 2/A | ~~Optional: In-Process-Embedding und Cross-Encoder~~ | – | – | **entfernt** (`E-52`) |
| `contextra-engine` | 3/C | Collections, Dokumentmodell, Batch-Commit, Sichtbarkeitstabelle, Hybrid-Suche, Kontext-Packer, Löschkette | `checkpoint`, `graph` (opt.), `mvcc`, `ports`, `rank`, `store`, `text`, `types`, `vector` | nein | vorhanden; `graph` am HEAD Pflicht (`A-17`, `D-73`) |
| `contextra` | 4/C | Öffentliche Fassade und Builder | `engine`, `ports`, `types` | nein | vorhanden; keine Kante mehr zu `contextra-db` (`E-51`) |
| `contextra-mcp` | 4/C | MCP-Protokoll und Tools (Bibliothek, Stdio, kein HTTP) | `contextra`, `ports`, `rank`, `types` | nein | vorhanden |
| `contextra-gui` | 4/C | **neu** (`D-65`): lokale Oberfläche (Bibliothek, §8.10); `eframe` nur hinter Feature `window` | `contextra`, `types` | nein | Grundgerüst, Alpha |
| `contextra-cli` | 4/C | **neu** (`D-48`): Binary `contextra` mit `mcp`, `ingest`, `search`, `recall`, `delete`, `eval`, `doctor`, `backup`, `restore`, `reembed`, `ingest-worker` | `contextra`, `mcp`, `ingest`, `infer-http` (opt.), `infer-onnx` (opt.), `gui` (opt.), `ports`, `types` | nein | Grundgerüst: `gui` (`D-65`), `mcp` |
| `contextra-testkit` | T | Mocks, `CrashVfs`, `FaultVfs`, Referenzmodell | `ports`, `types` | nein | vorhanden |
| `contextra-bench` | T | Mikro-, `redb`- und End-to-End-Benchmarks | `contextra`, `engine`, `ports`, `rank`, `store`, `text`, `types`, `vector` | nein | vorhanden |
| `tests/arch` | T | Architektur- und Unsafe-Insel-Gate | – | nein | vorhanden |

**Später (nach Freigabe 1.0, je mit Aufnahmekriterien §3.3):** `contextra-py` (PyO3, nach API-Freeze), `privacy-lite` (PII-Erkennung, nur bei belegtem Bedarf). `contextra-mcp` verliert sein eigenes Binary; `contextra-mcp-server` lebt bis zur Umstellung als Alias weiter.

### 3.2 Rückbau (unverändert gegenüber v3.2, sofern nicht erledigt)

1. `crates/contextra-db/` aufgelöst (`E-52`); `contextra` und `contextra-bench` binden `contextra-engine` (`D-28`, `E-51`).
1a. `D-77`: `contextra-rank` → `engine/src/search/fusion/` (`V1`); `contextra-mvcc` → `store/src/txn/` (**erledigt**, `E-54`), `contextra-sync` → `store/src/sync.rs` (`V3`, offen); `contextra-checkpoint` → `store/src/checkpoint/` (`V4`).
2. Toter Code nach `D-29`…`D-31`, `D-33`, `D-34` (Compliance-Mantel, Alt-Purger, `vault`/`mlock`, Lizenz-Gate, `diskann`, `quantize_rabitq`, tote `graph`-/`rank`-Module, `bincode`, `flatbuffers`).
3. `contextra-mcp`: das Mock-only-Provider-Gerüst in `config.rs` entfällt zugunsten der Provider-Fabrik aus `D-48`.

### 3.3 Aufnahmekriterien für neue oder zurückgeholte Crates

Ein Crate wird nur Workspace-Member, wenn im selben PR: (1) `capabilities.toml`, §3.1 und Anhang A synchron sind (`AGENTS.md` Regel 2); (2) jeder Parser fremder Daten ein Fuzz-Target hat, das in CI baut; (3) mindestens ein Benchmark mit Schwelle aus §10 existiert; (4) CI auf Linux, macOS und Windows grün ist; (5) optionale Abhängigkeiten hinter Features liegen; (6) eine Zeilenobergrenze im PR begründet ist.

**Befristete Ausnahme (`E-47`).** `contextra-gui` und das Grundgerüst `contextra-cli` sind Member, obwohl (3) Benchmark und (4) CI auf drei OS noch fehlen. Beides ist Abnahmebedingung für `G.1` (§11); bis dahin sind beide Crates nicht Teil eines Release.

### 3.4 Archiv (Stand 10.11.2026, Commit `b0ec208dc`)

Das frühere Verzeichnis `crates/archive/` war bitgleich mit `crates/` in Commit `b0ec208dc` und wurde am 2026-12-03 gelöscht; der Stand bleibt über Git abrufbar (`D-62`). Was übernommen wird, steht mit Datei, Zeilen, Ziel-WP und nötiger Anpassung in `docs/archiv-extrakt-2026-11-10.md`:

| Archiv-Quelle (`b0ec208dc:crates/…`) | Übernahme nach | WP |
| --- | --- | --- |
| `contextra-ingest/src/{limits,ir,extractor,registry,pipeline,detect}`, `formats/text`, `chunking/prose` | `contextra-ingest` | `F0.4` |
| `contextra-ingest/src/{safe,formats/{pdf,docx,email},chunking/{paged,email}}`, Tests, Fuzz | `contextra-ingest` | `F2.1` |
| `contextra-privacy/src/entity_recognizer.rs` (nur Erkenner) | `contextra-ingest` Feature `pii` | `F2.1` |
| `contextra-agent/src/dlq.rs` (nur Muster) | Ingest-Fehlerliste | `F2.1` |
| `contextra-durable-fs/src/lib.rs:50-110` (`FsClass`, Cloud-Sync-Pfade) | `contextra-sys`, ergänzt um echte FS-Erkennung | `F1.3` |
| `contextra-mcp/src/config.rs:17-60`, `Cargo.toml` (Features) | `contextra-cli`, `contextra-mcp` | `F0.2` |
| alle übrigen Crates | – | nicht übernommen (`D-61`, `D-64`) |

---

## 4. Engineering-Regeln (R-1 bis R-12)

- **R-1 Zero-Panic & Lints.** Workspace-Lints (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock` = `deny`) bleiben. Die letzten Produktions-`.expect()` in `crates/contextra-graph/src/csr/inner/cow.rs` entfallen.
- **R-2 Unsafe-Inseln.** `#![forbid(unsafe_code)]` außer in `contextra-sys` und `contextra-simd`; jeder Block mit `// SAFETY:`.
- **R-3 Determinismus.** Zeit über `Clock`, Zufall über `Rng`, keine `std::collections::HashMap`/`HashSet` in Entscheidungslogik; persistente Strukturen `BTreeMap`/`BTreeSet`.
- **R-4 Durable Write (`INV-FSYNC-1`).** `DirLock` über `File::try_lock` ohne Unlink-on-Drop; `write_atomic` mit `.{ziel}.{pid}.{counter}.tmp`; nach fehlgeschlagenem `sync_all`/`sync_data`/`sync_dir` ist der Handle vergiftet (`ContextraError::Poisoned`), **kein** zweiter `fsync`. `sync_dir` liefert auf Windows `Err(DirSyncUnavailable)` statt `Ok(())`; Windows-Strategie siehe §9.3.
- **R-5 Lock-Ordnung.** Ring 0 ohne `tokio`; kein `.await` unter synchronem Lock. Store-Rangordnung (unter `debug_assertions` geprüft): `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 200 COMMIT_MUTEX → 250 PENDING_COMMIT_QUEUE → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 450 WAL_PTR_RWLOCK → 500 WAL_TRUNCATE → 550 WAL_HMAC → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 850 DOCUMENT_INTENT → 900 OBSERVER_REGISTRY → 950 BLOCK_CACHE → 960 ERASURE_GATE`. Neue Locks aus `D-55` (`BudgetLedger`) sind lock-frei (`AtomicU64`).
- **R-6 Fehlerdesign.** `const _: () = assert!(size_of::<ContextraError>() <= 24);`. Neue Varianten am Ende: `Poisoned { reason: Box<str> }`, `DurabilityOutcomeUnknown { reason: Box<str> }`, `DirSyncUnavailable { path: Box<str> }`, **`Overloaded { retry_after_ms: u32 }`**, **`ReadOnlyDegraded`**, **`ModelMismatch(Box<ModelMismatchDetail>)`**, **`UnsupportedFilesystem { class: FsClass }`** (`D-55`, `D-48`, `D-57`).
- **R-7 Supply Chain.** 0 Advisory-Ausnahmen ab `R1.3`; kein `bincode`, `flatbuffers`, `sled`, `scc`, `lru`, `ed25519-dalek`. Neue schwere Abhängigkeiten (Parser, `ort`, `reqwest`) nur hinter Features in Ring 2.
- **R-8 Prüfsummen.** CRC-32 IEEE (`crc32fast`) für Frames, Blöcke, Header; BLAKE3 für Vollintegrität und Inhalts-Hashes (`content_hash`, `D-51`); XXH3 nur für nicht-kryptografische Hot-Path-Hashes (`D-41`).
- **R-9 Build-Profile.** `[profile.release]` `lto = "thin"`; `[profile.release-dist]` `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`; Test-Binaries ≤ 8 je Crate.
- **R-10 Fehlerpfad bei I/O (`D-56`, `D-55`).** `fsync`-EIO im WAL ⇒ alle Commits des Batches `DurabilityOutcomeUnknown`, Engine `Poisoned`, kein Retry. ENOSPC bei Flush/Compaction ⇒ Job-Abbruch mit Aufräumen, Engine `ReadOnlyDegraded` (Reads laufen, Writes erhalten den Fehler, `erase` bleibt möglich). CRC-Fehler mitten im Log ⇒ fail-stop mit `WalCorruption { segment, offset }`, keine stille Kürzung.
- **R-11 Abnahme gegen das Produkt.** Jedes Produktversprechen aus §1 hat einen Test gegen das Release-Binary ohne Testfeatures (§10.4). Tests mit Mock-Embedder ersetzen ihn nicht.
- **R-12 Rot-Probe je Gate.** Jedes neue Gate (Test, Bench-Schwelle, Lint-Skript) wird im PR einmal absichtlich gebrochen; der rote Lauf steht im PR-Bericht.

---

## 5. Dokumentmodell, Löschung und Collections

### 5.1 Dokumentmodell (`D-49`)

- Ein **Dokument** (`DocKey`, vom Aufrufer vergeben, ≤ 256 Byte UTF-8) besteht aus 1…n **Chunks**. Das Dokument-Manifest `t:{tenant}:c:{col}:dm:{doc_key}` hält: `content_hash` (BLAKE3 über normalisierten Volltext), `chunk_count: u32`, `chunk_ids: [DocId]`, `source` (Pfad/URI, MIME, Seiten), `acl_labels`, `embedding_fingerprint`, `ingested_at`, `version: u64`.
- **Einfügen, Ersetzen und Löschen eines Dokuments sind genau eine Transaktion.** Ersetzen schreibt die neuen Chunks und tombstoned alle Chunks der Vorversion, die nicht wiederverwendet werden. Ein Abbruch hinterlässt entweder die alte oder die neue Version, nie eine Mischung.
- **Idempotenz.** `upsert` mit unverändertem `content_hash` und gleichem `embedding_fingerprint` ist ein No-op und liefert die bestehende `version`.
- **Chunk-Identität (`D-68`).** Extern stabil ist `(doc_key, chunk_index)`; der Chunk-Index ist deterministisch aus dem Chunker (§7.3). Intern trägt jeder geschriebene Chunk einen dichten `ChunkSlot(u32)` je Collection; das Manifest hält `chunk_slots: [ChunkSlot]` statt `chunk_ids`. Slots sind append-only: Ein Ersetzen vergibt neue Slots und setzt die alten auf `Retire`. Hash-IDs mit Kollisionsprüfung entfallen.
- **Datensatz (`D-69`).** Je Slot `r:{slot}` binär: Header (Formatversion, `doc_key`, `chunk_index`, `section_id`, Flags), Metadaten kompakt kodiert, Chunk-Text genau einmal. Kein JSON, kein Vektor im Datensatz.
- **Migration (Regel 3).** Bestände mit Alt-Schema `{id}:chunk:{i}` und Metadatum `source_id` werden beim ersten Öffnen einmalig in Dokument-Manifeste überführt (crash-sicher, idempotent, Fixture + Test).

### 5.2 `delete(doc_key)` — Retire

Liest das Manifest unter dem Snapshot der Transaktion und schreibt **einen** Batch: `Retire{slot}` für jeden Chunk und `KvDelete` des Manifests (`D-67`). Die Anwendung setzt `ret_seq[slot] = CommitSeq` in der Sichtbarkeitstabelle (§6.9); damit ist das Dokument ab diesem `CommitSeq` in **allen** Signalen unsichtbar, ohne Text-Tombstone-Keys und ohne Index-Mutation (`D-01`, `D-68`). Vektor- und Textdaten der Slots bleiben bis `erase()`/`compact()` physisch vorhanden; ohne diese gibt es keine Zusage physischer Entfernung.

**Crash-Konsistenz:** Es gibt keinen Zustand zwischen Signalen. Nach einem Absturz ist der Batch vollständig im WAL (Replay wendet ihn an) oder gar nicht.

### 5.3 `erase(target, opts)` — schlanke Löschkette (`D-34`)

Unverändert gegenüber v3.2 §5.2: Ziele `Document | Collection | Tenant`; G1 synchron über `StoreGate` (~1 ns Fast-Path ohne offene Jobs); G3 über `erasure_worker` in der Reihenfolge `TextErasure → GraphErasure → VectorErasure → purge_store`. Offene Härtungen `R0.3a`: `KernelStoreScanner` auf `ResolvedScope` (`K-51`), Journal lazy (≤ 64 KiB), dynamische `expected_layers`, Layer-Verdrahtung im Collection-Lifecycle. `EraseTarget::Document` löst über das Manifest **alle** Chunks auf (`D-49`). Auf Plattformen mit lebender `mmap` gilt eine Datei erst nach Freigabe der letzten Map als gelöscht (§9.3).

### 5.4 `drop_collection` und `compact`

Unverändert: `drop_collection` über `drop_collection_with_erasure`, Namenswiederverwendung erst nach `ErasureState::Completed` (`D-06`). `compact()` ist expliziter GC über LSM, Text-Postings und Vektorindex. Alt-Verzeichnis `erasure/ledger.log` wird protokolliert und ignoriert.

---

## 6. Store, MVCC, Ports, Checkpoint

### 6.1 Leitlinie (`D-60`)

Der eigene LSM-Store bleibt und wird zum **Rückgrat der Verschmelzung** (`D-67`, `D-69`; ersetzt `D-60`): Er vergibt `CommitSeq`, schreibt den typisierten Batch-Frame und führt den verschmolzenen Flush aus, der SST und Index-Segmente in einem Manifest-Eintrag festschreibt. Ein `redb`-Adapter ist kein Austauschkriterium mehr; die Kernbefunde liegen in `engine` und `vector`.

### 6.2 MemTable (`S-01`, `D-41`) — umgesetzt

XXH3-64 über den gesamten Key, 16 Shards, 16-Wege-Merge mit synchronen Batches à 256 Keys, kein Read-Guard über `.await` (Commit `769521cd0`). Messung (R1, `target/criterion`, 2026-12-02): `MemTable Concurrent Puts` alt 17,8 ms → neu 2,89 ms. Offenes Gate `D-41`: ≤ 1,8 ms.

### 6.3 WAL und Durability (`D-31`, `D-56`)

- `DurabilityMode::{Synced (Default), Buffered, MemoryOnly}`. Unverschlüsselt `MFW4` (CRC-32, ohne HMAC), verschlüsselt `MFW3`; Replay liest `MFW2`/`MFW3`/`MFW4` (Fixtures Pflicht). **Status:** `MFW4` ist am HEAD nicht implementiert.
- **Gap-Regel (`D-56`).** Beim Replay gilt der erste ungültige Frame an Offset *o* als **Torn Tail** (abschneiden), wenn danach kein gültiger Frame mit größerer, lückenlos anschließender `seq_no` folgt; existiert ein solcher, ist es **Korruption** (fail-stop, `WalCorruption { segment, offset }`). Batches werden strikt seriell geschrieben und gesynct. Test: Fault-Injection „Bitflip mitten im Segment“ vs. „abgeschnittenes Ende“.
- **Group-Commit.** Leader-basiert ohne Leerlauf-Timer (`D-04`); `commit_mutex` über `fsync` (`D-26` Option B). Ein adaptives Fenster wird nicht eingeführt (`D-61`; Messung `WAL_GroupCommit_Throughput`: Fenster 0/100/500 µs ohne belastbaren Unterschied).
- `LeaderCancelGuard` auf `parking_lot::Mutex`; Poison-Drain quittiert nur `Append`; Write-Pfad durchgängig `bytes::Bytes`.
- **Batch-Frame (`D-67`).** `MFW4` wird direkt als typisierter Batch-Frame entworfen: Kopf (`CommitSeq`, Op-Anzahl, Länge, CRC-32), danach Ops `PutRecord{slot}`, `PutVector{slot, dim, f32le[]}`, `Retire{slot}`, `PutManifest{doc_key}`, `KvPut`, `KvDelete`. **Eine** `CommitSeq` je Frame (heute je Operation, `crates/contextra-store/src/lsm/ops/write.rs:597-598`). Replay wendet Frames vollständig oder gar nicht an.

### 6.4 Lesepfad (`D-42`)

Versiegelte SSTables über `contextra_sys::SealedMap` zero-copy, ohne `spawn_blocking`; `MADV_RANDOM` für Punktzugriffe, `MADV_SEQUENTIAL` für Scans. Dateien werden erst nach Drop des letzten Reader-`Arc` gelöscht (Pflicht auf Windows, §9.3). Bloom-Filter in SSTable **V5** mit XXH3-128 (`D-41`). Port `StorageEngine::multi_get_at` (additiv). **Status:** offen.

### 6.5 `StorageEngine`-Port (`S-05`)

`KvPair = (Bytes, Bytes)` für alle Scan-/Batch-Methoden; lazy k-Way-Merge mit Seek und `limit`-Pushdown; `MAX_SCAN_MERGE_ACCUMULATOR = 100_000` auf allen ungeboundeten Pfaden; `ReadSet::record_prefix` in `scan_prefix_tracked`.

### 6.6 MVCC (`D-40`, Erratum `E-45`)

SSI-Validierung `O(R · log K)` unabhängig von der Historie; `exact: BTreeMap<Bytes, VecDeque<u64>>`, `by_seq`, `coarse_by_seq`. **Status:** in Umsetzung (Branch `mvcc/wp-03b-registration`).

### 6.7 Checkpoint (`S-07`)

Klont `.sst`, Vektor- und Text-Segmente, Sichtbarkeitstabelle, optionalen HNSW-Snapshot und `MANIFEST` (nie `.tmp`) per Hardlink bzw. Kopie, `sync_all` + `sync_dir`. Checkpoints sind Schicht der Löschkette und werden bei `erase` mitgelöscht; `LegalHold` hält sie zurück und blockiert die Löschung sichtbar. Ein Checkpoint belegt daher nie zugleich Inhalt und erfolgte Löschung (`D-75`, `A-22`). Restore öffnet wie ein Start (§6.9): kein Index-Neuaufbau; fehlt der HNSW-Snapshot, antwortet die Suche flach, bis der Hintergrundaufbau fertig ist. CLI: `contextra backup`/`restore` (§9.4).

### 6.8 Verschlüsselung at rest (`D-63`)

- **Befund:** `KeyManager::try_new` leitet den Schlüssel per HKDF-SHA256 direkt aus der Passphrase ab (`crates/contextra-crypto/src/crypto.rs:99-120`). HKDF ist nicht speicherhart; eine schwache Passphrase ist offline schnell zu raten.
- **Entscheidung:** Zufälliger 256-Bit-Datenschlüssel (DEK), umhüllt mit einem KEK = Argon2id(Passphrase, Salt 16 B). Defaults: `m = 64 MiB`, `t = 3`, `p = 1` (Gate: Ableitung ≤ 1 s auf R1). Datei `keys.hdr`: `magic b"CKH1" | kdf_id:u8 | m_kib:u32le | t:u32le | p:u8 | salt[16] | nonce[12] | wrapped_dek[48] | crc32:u32le`, geschrieben über `write_atomic`. Passphrasenwechsel = nur neu umhüllen, keine Daten neu verschlüsseln. HKDF bleibt für Teilschlüssel je Datei.
- **Migration (Regel 3):** Bestand ohne `keys.hdr` ⇒ alten Schlüssel per HKDF ableiten, als DEK übernehmen und mit Argon2id-KEK umhüllen; Daten bleiben unverändert. Fixture alt/neu + Crash-Test zwischen Header-Schreiben und `sync_dir`.

### 6.9 Commit- und Sichtbarkeitsmodell (`D-66`…`D-70`, Erratum `E-50`)

**Eine Uhr.** `CommitSeq(u64)` (`contextra-types`) wird vom Store je Commit-Batch vergeben. `TxId` ist nur die Identität eines offenen Puffers und nicht in `CommitSeq` umwandelbar. Jede Sichtbarkeitsprüfung in Store, Vektor, Text, Graph, Filter, TTL und `as_of` nimmt `CommitSeq`; Zeitbezüge werden über den Zeit→Sequenz-Index des Stores übersetzt. Lese-APIs ohne Sequenz gibt es nicht.

**Ein Commit.**
1. *Vorbereiten* (außerhalb jeder Sperre): Embedding, Validierung (Dimension, NaN/Inf, Textgröße, Fingerprint), Tokenisierung, SQ8-Kodierung, Slot-Vergabe aus dem Collection-Zähler.
2. *Anhängen:* ein Batch-Frame (§6.3), ein `fsync` (Group-Commit).
3. *Anwenden* unter `CommitSeq`: MemTable, Sichtbarkeitstabelle, Vektor-Tail, Text-RAM-Segment, `FilterIndex`, ACL- und Taint-Bitmaps. Die Anwendung ist rein, ohne I/O und ohne fachlichen Fehlerpfad.
4. *Publizieren:* `visible_seq = CommitSeq`. Leser pinnen nur publizierte Sequenzen.

Kompensation, Intent-Marker und Stage-Marker gibt es nicht. Scheitert Schritt 2, ist nichts geschehen. Nach Schritt 2 ist der Commit durabel, und Schritt 3 ist deterministisch aus dem Frame wiederholbar (Replay).

**Ein Slot-Raum.** `ChunkSlot(u32)` je Collection, dicht, append-only; beim Ersetzen behalten inhaltsgleiche Chunks (gleicher Inhalts-Hash und Fingerprint) ihren Slot. Die **Sichtbarkeitstabelle** `ins_seq[slot]`, `ret_seq[slot]` ist die einzige Sichtbarkeitsquelle aller Signale: `visible(slot, s) ⇔ ins_seq ≤ s < ret_seq`. Kein Index führt eigene Tombstones oder Versionsprotokolle. `compact()` erzeugt eine neue Generation mit dichter Renummerierung und tauscht sie atomar im Manifest.

**Eine Persistenzeinheit.** Ein Flush bis `S` schreibt SST, Vektorsegment (f32 + SQ8, slot-geordnet), Text-Segment (Lexikon + Postings über Slots + Längen), Sichtbarkeitstabelle und optional den HNSW-Snapshot (mit `covered`) und referenziert sie in **einem** Manifest-Eintrag mit `applied_seq = S` (Temp → `sync_all` → `rename` → `sync_dir`). Vektorsegmente liegen außerhalb der LSM-Compaction.

**Start.** Manifest lesen → Segmente `mmap`en (Prüfsumme je Block bei erstem Zugriff) → WAL-Frames `> S` anwenden → Lesefreigabe. Kein `scan_prefix` über Collection-Inhalte, kein JSON-Parse, kein HNSW-Aufbau vor der ersten Antwort. Ein defekter Datensatz oder ein defektes Segment ergibt einen typisierten Fehler oder eine Quarantäne mit Zähler, nie ein stilles Auslassen.

**Vektor (`D-70`).** Suche = `HNSW([0, covered)) ∪ Flat([covered, next_slot))`, beide gegen `QueryScope`. Unter `flat_threshold` gibt es keinen Graphen. Der HNSW wird im Hintergrund parallel nachgeführt; ein Commit wartet nie auf ihn. Tail-Grenze Default 8 192 Slots, darüber Backpressure (§9.1).

**Rückbau am HEAD:** `crates/contextra-engine/src/transaction/` bis auf einen Batch-Builder, `crates/contextra-vector/src/hnsw/seq_log.rs`, Text-Keys `pl:`/`plb:`/`dl:`/`fw:`/`tbs:`, `StoredDocument`/`StoredDocumentMeta` (JSON), `Collection::load_index`, Intent-Recovery in `lifecycle.rs`/`maintenance.rs`. Migration (Regel 3): Altbestand wird einmalig in Slots, Datensätze und Segmente überführt; Intent-Keys werden gelöscht; Fixture + Crash-Test.

---

## 7. Ingest, Inferenz und Embedding-Ökonomie

### 7.1 Inferenz-Anbindung (`D-48`)

- **Provider-Fabrik** in `contextra-cli`: `--embedder {ollama | openai | onnx | none}` (Env `CONTEXTRA_EMBEDDER`), dazu `--embed-url`, `--embed-model`. `openai` deckt OpenAI-kompatible Server ab (llama.cpp, vLLM, LM Studio, LocalAI). Features: `http` (Default an im Binary), `onnx` (Default aus).
- **Embedding-Fingerprint je Collection:** `{provider, model, dim, normalize, model_digest?}` wird bei der ersten Einfügung festgeschrieben. Abweichung beim Öffnen oder Einfügen ⇒ `ModelMismatch`; Wechsel nur über `contextra reembed` (baut den Vektorindex neu, Text bleibt).
- **Degradierter Betrieb:** Ohne Embedder oder bei Ausfall startet der Server trotzdem. Suche läuft BM25-only und meldet `degraded: ["vector"]`. Einfügungen werden gespeichert und textindexiert, Chunks tragen `embedding: pending`; `contextra reembed --pending` oder der nächste Start mit Provider holt sie nach (begrenzte Warteschlange, `D-55`).
- Zeitlimits: Embedding 10 s je Batch, Rerank 10 s; höchstens 1 Wiederholung; Circuit-Breaker aus `infer-ollama` bleibt.

### 7.2 Ingest-Pipeline (`D-50`)

```
Datei ─► Erkennung ─► Extraktion (Worker-Prozess) ─► Normalisierung ─► Chunking ─► Hash-Abgleich ─► Batch-Embedding ─► 1 Tx je Dokument
```

- **Formate**, je ein Feature in `contextra-ingest`, in dieser Reihenfolge: `text` (TXT, Markdown, Quellcode, CSV, JSON, HTML) → `pdf` (nur Textebene, kein OCR) → `docx` → `email` (EML, MBOX; MSG später) → `xlsx` → `pptx` → `odf`. Alte OLE-Formate (DOC, PPT) sind kein Ziel für 1.0.
- **Isolation:** Extraktion fremder Binärformate läuft im Unterprozess `contextra ingest-worker` (gleiches Binary; stdin/stdout, längenpräfixierte Rahmen u32 LE, ≤ 64 MiB; ein Dokument je Aufruf). Ein Absturz oder Zeitlimit betrifft nur dieses Dokument. Text-Formate dürfen im Prozess laufen.
- **Grenzen** (`IngestLimits` aus dem Archiv, Startwerte): Eingabe 256 MiB, dekomprimiert 1 GiB, Kompressionsverhältnis 100:1, Archiv-Einträge 10 000, Verschachtelung 8, XML-Tiefe 256, Zeit 60 s, Chunks 50 000 je Dokument. Verletzung ⇒ `LimitExceeded`, nichts wird geschrieben.
- **Normalisierung:** Unicode NFC, Steuerzeichen entfernt, Spracherkennung `de | en | und`.
- **PII-Markierung (Feature `pii`, Default an im Binary):** deterministische Erkennung mit Prüfziffern (IBAN ISO 7064 Mod 97-10, Luhn, deutsche Steuer-ID, E-Mail, Telefon) setzt `pii: [typ]` als Chunk-Metadatum. Nutzen: Filter, gezieltes `erase`, Warnhinweis im Packer. Keine Pseudonymisierung in 1.0.
- **Fehlerliste statt Abbruch:** Dokumente, die an Grenzen, Parser oder Embedding scheitern, landen mit Ursache und Zähler in `t:{tenant}:ingest_failed:` und werden bei `contextra ingest --retry-failed` erneut versucht. Ein Fehler stoppt nie den ganzen Lauf.
- **Prompt-Injection-Markierung:** Der Guard aus `contextra-mcp/src/prompt_injection/` läuft beim Ingest und setzt `taint: suspicious` als Chunk-Metadatum. Der Kontext-Packer kennzeichnet solche Blöcke (§8.6). Das ist eine Markierung, kein Schutzversprechen.

### 7.3 Chunker (`D-50`)

Reine Funktion `(Text, ChunkConfig) → Vec<Chunk>`, deterministisch, Golden-Tests. Einheit: Wörter nach UAX #29. Version 1: Ziel 300, Maximum 450, Minimum 60 Wörter; Überlappung 40 Wörter **nur** bei unstrukturiertem Text. Grenzen in Priorität: Überschrift > Absatz/§ > Listengruppe > Satz > Wort. Tabellen zeilenweise mit wiederholter Kopfzeile. Jeder Chunk trägt `heading_path` (≤ 6 Ebenen), `section_id`, `page` (falls bekannt). `heading_path` wird dem Embedding-Text **vorangestellt**; in BM25 wird es als eigenes Feld mit Gewicht 2,0 (Body 1,0) indexiert. Im Belegtext wird es nicht wiederholt. Eine Änderung von `ChunkConfig` erhöht `chunk_cfg_version` und erzwingt Neu-Chunking beim nächsten `upsert`.

### 7.4 Embedding-Ökonomie (`D-51`)

- **Batching:** Embedding über `embed_batch` mit `embed_batch_size` (Default 32); eine Embedding-Anfrage gleichzeitig je Provider (Default), konfigurierbar.
- **Ableitungs-Cache:** Schlüssel `blake3(normalisierter Chunk-Text ‖ heading_path) ‖ fingerprint_id`. Bei `upsert` und Re-Ingest werden unveränderte Chunks **nicht** neu eingebettet; der Vektor wird aus dem bestehenden Slot übernommen.
- **Exakte Dubletten:** Chunks mit identischem Inhalts-Hash innerhalb einer Collection teilen einen Vektor; die zweite Fundstelle wird als Alias gespeichert (Treffer nennt alle Quellen).
- **Query-Embedding-Cache:** SIEVE, 256 Einträge, Schlüssel normalisierte Anfrage + Fingerprint.
- **Bulk-Ingest:** `contextra ingest <ordner>` bündelt Dokumente in Commits bis 64 Dokumente oder 4 MiB (je Dokument atomar, Commit bündelt mehrere). Begründung: Ein `fsync` kostet auf R1 ~5,8 ms (`journal_append/append_always_sync`, `target/criterion`), ein Commit je Chunk begrenzt den Durchsatz auf ~170 Chunks/s.
- **Wiederaufnahme:** Ingest-Fortschritt je Datei (`path`, `mtime`, `size`, `content_hash`) liegt im Store; ein abgebrochener Lauf setzt fort, unveränderte Dateien werden übersprungen. Sichtbarer Fortschritt auf stderr bzw. als MCP-Progress.

---

## 8. Abruf

### 8.1 Mandanten-Keyspace (`D-37`)

`TenantId::DEFAULT = TenantId(1)`, `TenantId(0)` = `SYSTEM`; alle Schlüssel unter `t:{tenant}:...`; eine Collection-Registry; einmalige Migration ungescopeter Altbestände.

### 8.2 Hybrid-Pipeline (`D-44`, `D-39`, `D-54`)

1. **Snapshot-Pin** (`PinGuard`) auf eine publizierte `CommitSeq` vor jedem Signal (§6.9).
2. **`QueryScope` (`D-71`):** `QueryScope { seq, tenant, allowed, exclude_tainted }` mit `allowed = FilterIndex(Metadaten) ∩ AccessFilter(Principal) ∖ OffeneLöschjobs(G1) ∖ Taint` als `RoaringBitmap` über `ChunkSlot`; `exclude_tainted` je Anfrage (MCP-Modus `privileged`). Jedes Signal und die Hydration nehmen ausschließlich `&QueryScope`; Sichtbarkeit prüft jedes Signal in `O(1)` gegen die Sichtbarkeitstabelle. Varianten ohne Scope existieren nicht.
3. **Parallele Signale:** `rayon::join(vector(&scope), text(&scope))` auf dem Rechen-Pool (synchrone Index-Traits, `D-72`); Graph nur mit Feature `graph` und gesetzten Ankern. Kandidatenpool je Signal `max(4·k, 50)`.
4. **Fusion** über `fuse_weighted` (`ChunkSlot`, sort-merge, Top-k per `select_nth_unstable`). Defaults `k_rrf = 60`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35`, **kalibrierbar je Collection** über `contextra eval --calibrate` (`D-59`). mRRF und Resonanz-Bonus (`fusion/resonance.rs`) bleiben Eval-Varianten und werden nur Default, wenn sie auf beiden Goldsets ≥ 0,02 nDCG@10 gewinnen. Teilausfälle folgen `BestEffortDegrade` (Default, mit `degraded`-Feld); `FailFast` und `RequirePrimarySignal` sind je Query wählbar.
5. **Optionales Reranking** (Cross-Encoder, `onnx` oder `http`) über `max(rerank_k, 4·k)` Kandidaten.
6. **Genau 1× Hydration** der Top-k-Slots via `multi_get_at` über `r:{slot}` unter `seq` (binär, ohne JSON); `supersedes` unter demselben `seq`. Unsichtbare Kandidaten erreichen die Hydration nie.

**Status:** Am HEAD laufen die Signale sequenziell; `FilterIndex`, `fuse_weighted`, `multi_get_at` fehlen (`P-17`). Das Vektorsignal ignoriert den Snapshot (`search_filtered` ohne `seq`) und verwirft Unsichtbares erst bei der Hydration (`A-01`).

### 8.3 Vektorindex: adaptiv flach oder HNSW (`D-53`, `D-43`)

- **Flat als Grundpfad (`D-70`):** Der Flat-Scan durchsucht immer den Tail `[covered, next_slot)`, den der HNSW noch nicht abdeckt; Suche = `HNSW([0, covered)) ∪ Flat(tail)`. Ein Commit wartet nie auf den HNSW-Einbau; Tail-Grenze Default 8 192 Slots. SQ8 ist Default. Daten liegen in Vektorsegmenten (§6.9), gelesen per `mmap`.
- **Flat-Modus:** Bis `flat_threshold` Vektoren je Collection (Default 20 000) gibt es keinen HNSW-Graphen. Suche = exakter SIMD-Scan über SQ8-Codes mit f32-Rescoring der Top `max(2·k, 64)`. Recall@k = 1,0 (bis auf SQ8-Rescoring-Grenze), keine Graph-Bauzeit beim Ingest, kein Graph-RAM.
- **Übergang:** Überschreitet die Collection den Schwellwert, baut ein Hintergrundjob den HNSW-Graphen; bis zur Veröffentlichung bleibt Flat aktiv. Unterhalb von `0,5 · flat_threshold` (nach Löschungen) wird der Graph bei `compact()` verworfen.
- **HNSW-Suchpfad (`D-43`):** strikt lesend, Telemetrie gesampelt per `try_write`, thread-lokaler `SearchScratch` mit Epoch-`VisitedSet`, SQ8-Rescoring, `ef_search ≥ 2·k`.
- **Löschen ohne Neuaufbau:** Gelöschte Knoten werden per Delete-and-Backfill repariert (Eingangsnachbarn erhalten Kandidaten aus der 2-Hop-Umgebung, Auswahl über die Diversitäts-Heuristik; Entry-Point-Nachfolge deterministisch). Das ersetzt `partial_rebuild` als Standardpfad (`P-02`: Recall 0,436 nach 50 % Löschung).
- **Gefilterte Ausführung** nach Selektivität σ = |allowed| / N: (A) σ·N ≤ `max(4096, 2·ef·m)` ⇒ exakter Flat-Scan über `allowed`; (B) sonst ACORN-Traversierung; (C) σ ≥ 0,5 ⇒ ungefilterte Suche mit Overfetch `⌈k/σ⌉·1,2` und Nachfilter. Liefert (B) nach `ef` Pops weniger als k Treffer, fällt die Query auf (A) zurück.

### 8.4 Volltext (`R-02`)

**Segmentmodell (`D-69`):** Postings über `ChunkSlot` in unveränderlichen Segmenten (Lexikon, delta-kodierte Slots, TF, Längen) plus ein RAM-Tail-Segment, das mit dem Flush (§6.9) zum Segment wird; Hintergrund-Merge. Löschung ausschließlich über die Sichtbarkeitstabelle; die Keys `pl:`/`plb:`/`dl:`/`fw:`/`tbs:` entfallen und damit `O(df)`-Rewrite, Cross-Tx-Leak und Lost Update (`crates/contextra-text/PLAN.md` N-02/N-03/N-07). 0 LSM-Zugriffe je Query (Fix `'0'`-Präfix `K-003` entfällt mit den Keys), SIEVE-Cache für Segmentblöcke mit Byte-Budget (`D-55`), `compound_splitter` je Teilkomponente mit ≥ 500 Komposita-Golden-Test. **BM25-Statistik** (`idf`, `avgdl`) wird je Collection global berechnet, nicht je Zugriffsklasse (Grenze siehe §8.5).

### 8.5 Zugriffsfilter (`D-54`)

- Jedes Dokument trägt `acl_labels: Vec<Box<str>>` (≤ 32). Eine Anfrage trägt einen `Principal { labels }`; erlaubt ist ein Dokument, wenn es kein Label hat **oder** mindestens ein Label mit dem Principal teilt. Je Label hält die Collection eine `RoaringBitmap`.
- Der Filter wirkt **vor** dem Ranking (§8.2 Schritt 2); Hydration prüft das Label zusätzlich (Defense in Depth).
- **Grenze (dokumentiert, Regel 8):** Rangwerte können über die globale BM25-Statistik indirekt von nicht zugänglichen Dokumenten beeinflusst sein. Wer strikte Trennung braucht, nutzt getrennte Collections oder Tenants.
- Der Stdio-MCP-Server setzt den Principal aus seiner Startkonfiguration (`--principal-labels`); er authentifiziert keine Nutzer.

### 8.6 Kontext-Packer `recall` (`D-52`)

`recall(query, RecallOptions { budget_tokens, tokenizer, max_chunks_per_doc = 3, neighbor_expand = 1, mmr_lambda = 0.7, order = StableFirst, render = Compact })`:

1. Kandidaten: Hybrid-Suche mit `k = 50`.
2. Diversität: MMR über die gespeicherten Vektoren (λ = 0,7); höchstens `max_chunks_per_doc` je Dokument.
3. Nachbarn: benachbarte Chunks derselben `section_id` werden zusammengeführt, überlappende Spannen vereinigt.
4. Auswahl: gierig nach `score / token_cost` bis `budget_tokens` (Sicherheitsmarge 3 %). Passt ein Block nicht mehr ganz, wird er auf das Satzfenster mit der höchsten Dichte an Anfrage-Termen gekürzt (Satzgrenzen, nie mitten im Satz), statt ihn zu verwerfen; ein einzelner Block über Budget wird nur so aufgenommen (Fortschrittsgarantie).
5. Ordnung: `StableFirst` sortiert ausgewählte Blöcke nach `(doc_key, chunk_index)` — gleiche Treffer ergeben byte-gleiche Präfixe und nutzen den Prefix-Cache des Inferenz-Servers; alternativ `EdgesFirst` (Rang 1, n, 2, n−1 … gegen „Lost in the Middle“).
6. Rendering: `[1] Titel › Abschnitt (Seite) …Text…`; Antwort enthält die Belegliste (`handle`, `doc_key`, `source`, `page`, `heading_path`, `score`, `taint`) und `omitted` (Anzahl und Handles der weggelassenen Kandidaten). Handles sind anfragelokal kurz (`[1]`…`[n]`), Token-sparend.
7. Token-Zählung: Port `TokenCounter`; Default-Schätzer `ceil(utf8_chars / 3.6)` für Deutsch, exakt, wenn der Provider einen Tokenizer liefert.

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

Tools: `contextra_search`, `contextra_recall` (Kontext-Packer), `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`, `contextra_compact`, `contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run` (nur mit `allow_erase` + `confirm: true`). Entfernt: `contextra_forget`, `contextra_cloud_query`, `contextra_consolidate`. Schreib-Tools nur mit `--allow-write`. Fehler sind für LLMs lesbar: Code, Ursache, nächster Schritt.

### 8.9 Algorithmenkatalog (`D-64`)

Die Einordnung aller im System oder im Archiv vorhandenen Verfahren (behalten, hinter Feature, nur Eval-Variante, zurückholen, verwerfen) steht verbindlich in `docs/ENTSCHEIDUNGEN.md` `D-64`. Kein verworfenes Verfahren wird ohne neuen Registereintrag mit Messbeleg zurückgeholt.

### 8.10 Lokale Oberfläche `contextra-gui` (`D-65`)

**Zweck.** Betrieb, Prüfung und Löschung auf einem Arbeitsplatz für den IT-Verantwortlichen im Pilotbetrieb; kein Endnutzerprodukt. Detailspezifikation: `crates/contextra-gui/PLAN.md`.

**Nicht-Ziele.** Installer, Auto-Update, Tray, Netzwerk- oder Web-Zugriff, Mehrbenutzerbetrieb, Ingest, eigene Inferenz, Steuerung durch Agenten (offen als `E1`, ohne Beschluss kein Code).

**Verbindliche Regeln.**

1. Bibliothek, gestartet über `contextra gui` (Feature `gui` in `contextra-cli`, Default aus). Kein zweites Binary (`D-48`).
2. Interne Abhängigkeiten nur `contextra` und `contextra-types`.
3. Genau ein Worker-Thread besitzt die Datenbank; die Oberfläche blockiert nie auf ihr. Kanäle sind begrenzt und blockieren die Laufzeit des Workers nicht.
4. Commands entstehen nur aus Nutzerklicks, nie aus Dokumentdaten. Dokumentdaten werden nur als Klartext dargestellt.
5. Löschen: Vor `erase` wird der Plan erneut ermittelt und mit dem angezeigten verglichen; bei Abweichung Abbruch. Die verbleibende Lücke bis zum Abschluss von `erase` ist dokumentiert (`E6`).
6. Einzellöschung (`delete` **und** `erase` auf Dokumentebene) bleibt gesperrt, bis `D-49` (`F0.3`) umgesetzt ist.
7. Dialogtexte versprechen nur, was `AGENTS.md` Regel 8 erlaubt. Logs enthalten weder Inhalte noch Suchtexte.

**Befunde am Code (2026-12-03).**

- `EraseTarget::Document` löst am HEAD nur den Basisschlüssel auf; die Chunk-Auflösung aus §5.3 ist Soll bis `F0.3` (daher Regel 6).
- `ErasePlanSummary::docs` ist bei Collection-Zielen 0. Der Planvergleich aus Regel 5 erkennt neue Dokumente deshalb nicht; `GUI-A4` setzt eine echte Zahl aus der Engine voraus (`G.2`).
- Ein blockierendes `std::sync::mpsc::recv` im Worker hielte die `current_thread`-Laufzeit samt Hintergrund-Tasks (auch Erasure-Worker) an; Kanäle sind `tokio::sync::mpsc`.

**Entscheidungsstand.** `E2`–`E6` nach `D-65` (egui vorläufig, P12 offen). Offen: `E1` (Agentensteuerung) und `E7` (Optionen: begründete `deny.toml`-Ausnahmen, anderes Framework, GUI zurückstellen).

**Offene Freigabebedingung.** `cargo deny --all-features check` ist mit `eframe` 0.33 rot (Lizenzen `BSL-1.0`, `OFL-1.1`, `Ubuntu-font-1.0`; `RUSTSEC-2026-0192`, `ttf-parser`). Der Default-Lauf ist grün, weil `eframe` hinter einem Feature liegt. Ohne Entscheidung (`E7`) wird die GUI nicht ausgeliefert; `deny.toml` erhält dafür keine stillen Ausnahmen (P5).

---

## 9. Ressourcen, Plattformen, Betrieb

### 9.1 Ressourcenbudget und Admission Control (`D-55`)

- **`ResourceBudget { max_memory_bytes }`** (Default: 25 % des physischen RAM, mindestens 256 MiB). Fester Schlüssel: MemTables 25 %, Block-Cache 25 %, Posting-Cache 20 %, Vektor-RAM (SQ8-Codes, Graph) 25 %, In-Flight 5 %. Buchführung über `AtomicU64`-Zähler (`BudgetLedger`), lock-frei.
- **Schreibseite:** Überschreitet die Summe aus MemTables und In-Flight ihren Anteil, wartet ein Commit bis `write_deadline` (Default 2 s) und erhält danach `Overloaded { retry_after_ms }`. Nie OOM.
- **Leseseite:** Semaphor `max_concurrent_queries` (Default = logische Kerne); Warten bis `query_deadline` (Default 1 s), danach `Overloaded`.
- **Inferenz:** Embedding-Warteschlange `embed_queue_max` (Default 1024 Chunks); Überlauf ⇒ `Overloaded`.
- **Compaction-Drossel:** `compaction_io_bytes_per_sec` (Default 64 MiB/s, 0 = unbegrenzt), Arbeit in Schritten ≤ 1 MiB mit Abbruchpunkten. Gate: Query-p99 während Compaction ≤ 2× Leerlauf-p99.
- **ENOSPC:** `ReadOnlyDegraded` (R-10); `contextra doctor` meldet den Zustand.

### 9.2 Plattformen (`D-57`)

Tier 1: `x86_64`/`aarch64` Linux (glibc), `aarch64`/`x86_64` macOS, `x86_64` Windows 10 22H2+/11 (MSVC). CI baut und testet alle drei Betriebssysteme bei jedem PR.

### 9.3 Dateisysteme und OS-Besonderheiten

- `contextra_sys::FsClass` klassifiziert das Datenverzeichnis. **Abgelehnt** (`UnsupportedFilesystem`): Netzlaufwerke (SMB, NFS), FUSE, Cloud-Sync-Ordner (OneDrive, Dropbox, iCloud Drive, Google Drive), exFAT/FAT32. Erlaubt mit Hinweis: btrfs, ZFS, APFS, ReFS (CoW: kein Überschreiben, `purged` heißt „nicht mehr in aktiven Dateien“).
- **Windows-Verzeichnis-Sync:** `rename` über `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`; `sync_dir` bleibt `DirSyncUnavailable`, Health-Feld `dir_sync: Unproven` bis ein Crash-Test auf NTFS es belegt.
- **Gemappte Dateien:** Windows kann gemappte Dateien nicht löschen; überall gilt: Retire nach Drop des letzten Map-Halters, Löschung danach; eine Datei mit lebender Map zählt als `Pending`, nicht `purged`.
- **Pfade:** Die Bibliothek errät keine Pfade; Standardverzeichnisse löst nur `contextra-cli` auf (`dirs`-Konvention je OS).

### 9.4 Betrieb

`contextra doctor` prüft: Plattform, `FsClass`, freier Platz, `DirLock`, Provider-Erreichbarkeit, Fingerprint-Konsistenz, `pending`-Embeddings, Zustand (`Running | ReadOnlyDegraded | Poisoned`). `contextra backup <ziel>` / `restore <quelle>` nutzen `contextra-checkpoint`. Logs nur auf stderr; keine Inhalte im Log (nur IDs, Längen, Hashes).

---

## 10. CI, Benchmarks, Abnahme

### 10.1 CI (`.github/workflows/ci.yml`)

Je PR blockierend auf `ubuntu-latest`, `macos-latest`, `windows-latest`: `fmt --check`, `clippy --workspace --all-targets -D warnings`, `test --workspace --locked`, `tests/arch`. Nur Linux: `cargo deny`, `cargo audit`, Erasure-Gates, Feature-Boundary, Release ohne Fault-Code, `cargo fuzz build` aller Targets. Nightly: Loom (`contextra_loom` für `sync`/`mvcc`, `loom` für übrige), Miri (`sys`, `simd`-Fallback, WAL-/Manifest-/Vektor-Parser), Fuzz-Smoke 60 s je Target, `E2E-0` auf allen drei OS.

### 10.2 Benchmark-Gates (Referenzhost R1)

**R1** = AMD Ryzen 5 3500U, 4C/8T, 9,6 GiB RAM, ext4, `fsync` wirksam. Messregeln `D-38`: Swap = 0, Thermik < 85 °C, CV < 15 %, kein `SETUP_DOMINIERT`, kein Einzellauf; sonst `INVALID ⇒ FAIL`. Absolute Werte gelten nur auf R1; auf anderen Hosts nur Verhältnis- und Skalierungsgates. Gates werden nur verschärft.

| Bereich | Messwert R1 (Quelle) | Gate |
| --- | --- | --- |
| RRF 2×10k | 11,46 ms (`bench-20261202`) | ≤ 600 µs (`D-39`) |
| SSI 1000 Reads | 97 µs | ≤ 30 µs; Historie 1M/1k ≤ 2,0× (`D-40`) |
| MemTable Concurrent Puts | 2,89 ms (`target/criterion`) | ≤ 1,8 ms (`D-41`) |
| SST-Punktzugriff ungecacht | 9,4 µs | ≤ 2 µs (`D-42`) |
| `range_scan` vs `redb` | 189 / 49 µs = 3,83× | ≤ 1,2× (`D-42`) |
| `mixed_workload` vs `redb` | 88,1 / 48,2 ms = 1,83× | ≤ 1,3× (`D-42`) |
| `random_read` vs `redb` | 0,91 / 0,98 µs = 0,93× | ≤ 0,8× (`D-42`) |
| `lsm_open_close` | 50,5 ms | ≤ 5 ms (`D-42`) |
| HNSW `search_k10` | 28,4 µs (kleiner Index) | 100k×384 p50 ≤ 150 µs (`D-43`) |
| Gefilterte Suche 1 % | 809 µs | ≤ 150 µs (`D-43`, `D-53`) |
| Recall@10 geclustert, `ef=64` | 0,604 nur Zufallsdaten | ≥ 0,95 (`D-43`) |
| **Flat-Scan 20k×384 SQ8 + Rescoring** | – | p50 ≤ 1 ms (`D-53`) |
| Hybrid-Query 100k×384 | nicht gemessen | p50 ≤ 2 ms, p99 ≤ 8 ms, ≤ 256 KiB Heap (`D-44`) |
| **`recall` (Packer) über 50 Kandidaten** | – | ≤ 0,5 ms zusätzlich zur Hybrid-Query (`D-52`) |
| Hyperedge-Insert | 515 µs/Kante | ≤ 5 µs (`D-45`, nur für Feature `graph`) |
| Analyzer kurz DE | 3,68 µs | ≤ 2,5 µs (`D-45`) |
| **Ingest ohne Embedding** | – | ≥ 2000 Chunks/s Markdown, ≥ 200 Seiten/s PDF-Text (`D-50`) |
| **Re-Ingest unveränderter Ordner** | – | 0 Embedding-Aufrufe, ≥ 10× schneller als Erst-Ingest (`D-51`) |
| **RSS 100k Chunks × 384 d** | – | ≤ 512 MiB ohne Modell (`D-55`) |
| **Query-p99 während Compaction** | – | ≤ 2× Leerlauf-p99 (`D-55`) |
| **Kaltstart bis erste Antwort (100k Chunks)** | – | ≤ 1 s ohne Modell-Laden (`D-42`, `D-53`) |
| Recall@10 nach 50 % Löschung | 0,436 (`partial_rebuild`, Zufallsdaten) | ≥ 0,93 geclustert, ohne Neuaufbau (`D-43`, `D-64`) |
| **Argon2id-Ableitung** | – | ≤ 1 s mit Defaults (`D-63`) |
| **`fsync` je Commit (B-1)** | 4–5 je Dokument (`A-05`, Code) | ≤ 1 je Commit-Batch, `strace -c` (`D-67`) |
| **Bytes je Chunk 384 d (B-4)** | ≈ 4 KB Vektor-JSON + Text 2× (`A-15`, Schätzung) | Text 1×, Vektor nur im Segment (`D-69`) |
| **Snapshot-Suche vs. Suche (B-2)** | `O(Kandidaten × Protokoll)` (`A-03`) | ≤ 1,2× bei 10⁶ Retires (`D-68`) |
| **Insert-p99 10k vs. 100k** | HNSW synchron im Commit | ≤ 1,5× (`D-70`) |
| **Allokationen je Query (B-3)** | Kopie des Versionsprotokolls je Suche | keine proportional zur Indexgröße (`D-72`) |

### 10.3 Crash- und Fault-Matrix

Pflicht für jede Änderung an WAL, Flush, Manifest, `write_atomic`, `fsync`, Dokument-Transaktion und Ingest-Fortschritt: deterministische Tests mit `CrashVfs`/`FaultVfs` je Absturzpunkt; Gap-Regel-Test (`D-56`); Kill-Test des Ingest-Workers; ENOSPC-Test (`ReadOnlyDegraded`). **Rev. 9:** Crash vor/nach Batch-Append (Dokument in allen Signalen oder in keinem, T-6); Crash an jedem Schritt des verschmolzenen Flushs (Manifest zeigt alt oder neu, nie gemischt); Neustart-Äquivalenz nach `kill -9` (T-13); korrupter Datensatz/Segment ⇒ typisierter Fehler oder Quarantäne (T-14).

### 10.4 Produkt-Abnahmetests (R-11)

| ID | Ablauf | Plattformen |
| --- | --- | --- |
| `E2E-0` | Release-Binary, frisches Verzeichnis: `ingest` eines Fixture-Ordners (MD, PDF, DOCX) → `search` findet Kanarienwort mit Quelle → `delete` → `search` leer → Neustart → weiterhin leer | Linux, macOS, Windows |
| `E2E-1` | MCP über Stdio: `initialize` → `insert` (langes Dokument, ≥ 3 Chunks) → `search` (ab `F2.3`: `recall` mit Budget) → `delete` → kein Chunk auffindbar | alle |
| `E2E-2` | Start ohne Embedder: Server läuft, BM25-only mit `degraded`; Start mit Provider holt `pending` nach | Linux |
| `E2E-3` | `kill -9` während Bulk-Ingest; Neustart setzt fort, kein halbes Dokument sichtbar | Linux, Windows |
| `GUI-A1` | Start ohne Embedding-Provider: Modus BM25-only mit Hinweis, kein Fehler | Linux |
| `GUI-A2` | `Shutdown` endet im Zeitlimit; Sperre frei, zweite Instanz öffnet | Linux |
| `GUI-A3` | Löschen wirkt: einfügen, finden, `erase` über die GUI-Schicht, Suche leer | Linux |
| `GUI-A4` | Dry-Run stimmt: angezeigte Dokumentzahl entspricht der tatsächlich gelöschten | Linux |

### 10.5 Eval-Suite und Freigabe (`D-59`)

`contextra eval` misst Recall@k, MRR, nDCG@10, p50/p95/p99 auf Goldsets. Pflicht-Goldsets: (a) deutscher Unternehmenskorpus mit ≥ 200 Fragen, davon ≥ 20 % ohne Antwort im Korpus; (b) Repo-Korpus mit ≥ 60 Fragen. Freigabe-Grenzen gegenüber dem letzten Release: Recall@10 −0,02, nDCG@10 −0,02, p95 +20 %. Hybrid muss auf beiden Goldsets ≥ bester Einzel-Retriever sein; sonst werden die RRF-Gewichte per `--calibrate` neu bestimmt, nicht das Gate gelockert.

---

## 11. Arbeitsplan (`D-47`, 1 WP = 1 PR)

Reihenfolge nach Nutzwert. Ein WP endet an seinem Gate.

| Phase | WP | Inhalt | Gate |
| --- | --- | --- | --- |
| **V Verschmelzung (`D-76`)** | V0 | Rot-Tests der Hypothesen `A-01`, `A-02`, `A-07`, `A-13` (T-1, T-3, T-7a, T-13 u. a.) | Tests rot aus dem richtigen Grund |
| | V1 | `CommitSeq`, `QueryScope`-Typen, Flat-Scan + HNSW als Hintergrund-Beschleuniger, RRF-Gewichte als eine Konstante (`D-66`, `D-70`, `D-71`, `A-21`) | B-8, T-18 |
| | V2 | `ChunkSlot`, Sichtbarkeitstabelle, `seq_log` entfernen (`D-68`) | T-1, T-4, T-11 |
| | V3 | Ein-Commit-Batch, Rückbau Saga, Dokument-Manifest, binärer Datensatz, Ingest-Bündel (`D-67`, `D-74`; übernimmt F0.3) | B-1, T-6, T-7a, `E2E-1` |
| | *Pilot* | nach `V3` + `F0.4` + `F2.3` + `F2.4` (`D-76`) | Pilot mit echten Daten |
| | V4 | Verschmolzener Flush, Vektor-/Text-Segmente, Start ohne Neuaufbau (`D-69`, `D-70`) — nach dem Pilot | B-7, T-13, T-14 |
| | V5 | Synchrone Index-Traits, Graph-Feature (`D-72`, `D-73`) — nach dem Pilot | Arch-Gate, Build mit/ohne `graph` |
| **F0 Durchstich** | F0.1 | `E2E-0`…`E2E-3` als rote Tests anlegen | Tests rot aus dem richtigen Grund |
| | F0.2 | `contextra-infer-ollama` → `contextra-infer-http` (+ OpenAI-Dialekt), Workspace, `capabilities.toml`; Provider-Fabrik, Fingerprint, degradierter Modus (`D-48`) | `E2E-2` grün |
| | F0.3 | Dokumentmodell + Migration (`D-49`) — **in V3 aufgegangen** | `E2E-1` (mit `search`) grün, Migrationsfixture |
| | F0.4 | `contextra-cli` mit `mcp`, `ingest` (Text-Formate, Chunker v1 aus dem Archiv), `search`, `delete`, `doctor` | `E2E-0` (ohne PDF/DOCX) grün auf drei OS |
| | F0.5 | CI-Matrix drei OS (`D-57`), Fuzz-Manifeste, Runner fail-closed | CI grün |
| **F1 Korrektheit** | F1.0 | MVCC `WP-03` abschließen (`D-40`, `E-45`), laufend | `loom__mvcc` grün |
| | F1.1 | Clippy-Nullstand | 0 Warnungen |
| | F1.2 | Löschkern fertig, `EraseTarget::Document` über Manifest | `deletion_e2e` 3× stabil |
| | F1.3 | Fundament `sys`/`types`/`ports`: Fehlervarianten R-6, `FsClass`, Windows-Rename | Tests auf drei OS |
| | F1.4 | WAL `MFW4`, SSTable V5, Gap-Regel, ENOSPC-Pfad (`D-41`, `D-56`, `D-55`) | Crash-Matrix §10.3 |
| | F1.5 | `bincode`-Ersatz (Default-Crates), Checkpoint-Fixes | Restore-Crash-Test, Checkpoint-Gates |
| | F1.6 | Argon2id-Schlüsselhülle + Migration (`D-63`) | Fixture, Crash-Test, Ableitung ≤ 1 s |
| | F1.7 | Dead-Code-Rückbau `rank`/`graph` nach `D-64` | `tests/arch` grün |
| **F2 Nutzen** | F2.1 | `contextra-ingest`: `pdf`, `docx`, `email`, Worker-Prozess, PII-Markierung, Fehlerliste (`D-50`) | `E2E-0` vollständig, Fuzz baut |
| | F2.2 | Embedding-Ökonomie, Bulk-Commit, Wiederaufnahme, `reembed` (`D-51`) | Re-Ingest-Gate, `E2E-3` |
| | F2.3 | Kontext-Packer `recall` + MCP-Tool (`D-52`); `E2E-1` auf `recall` | Packer-Gate, Golden-Tests |
| | F2.4 | Zugriffsfilter (`D-54`) | Property-Test: kein Treffer ohne Label |
| | F2.5 | Eval-Suite + Goldsets + Kalibrierung (`D-59`) | Hybrid ≥ bester Einzel-Retriever |
| **F3 Leistung** | F3.1 | `contextra-db` auflösen, Keyspace (`D-28`, `D-37`) | `tests/arch` |
| | F3.2 | Store-Lesepfad (`D-42`), Scans (`S-05`), SSI (`D-40`) | Store-Gates §10.2 |
| | F3.3 | Rank-Kern + Hybrid parallel + `FilterIndex` + Teilausfall-Semantik (`D-39`, `D-44`) | Hybrid-Gate |
| | F3.4 | Vektor: Flat/HNSW adaptiv, lesender Suchpfad, Delete-and-Backfill, gefilterte Ausführung (`D-53`, `D-43`) | Vektor-Gates |
| | F3.5 | Text-Skalierung, `heading_path`-Feld (`R-02`, `D-64`) | Text-Gates |
| | F3.6 | Ressourcenbudget, Admission, Compaction-Drossel (`D-55`) | RSS- und Compaction-Gate |
| | F3.7 | Graph hinter Feature, Default aus (`D-58`); blockiert 1.0 nicht | Build mit/ohne Feature |
| **F4 Freigabe** | F4.1 | Vollständiger validierter Messlauf auf R1, Nightly Deep-Checks | 0 FAIL, 0 INVALID |
| | F4.2 | Installer/Pakete je OS, SBOM, Sicherheits-Meldeweg (CRA), `backup`/`restore` | Release-Checkliste |
| **Nach 1.0** | – | `contextra-py`, `privacy-lite`, Graph einschalten (`D-58`), `xlsx`/`pptx`/`odf`/`html`, Zoom-Stufen | je §3.3 |

**Parallelspur GUI (`D-65`).** Blockiert weder F0 noch die Freigabe 1.0.

| WP | Inhalt | Vorbedingung | Gate |
| --- | --- | --- | --- |
| `G.0` | Grundgerüst: Crates, Schichten, Platzhalter, Mock | – | Crate-Tests, `tests/arch` (erledigt, ausgenommen `E7`) |
| `G.1` | Lesen: Suche, Dokument, Collections, Diagnose, Lock-Anzeige | `E7`, CI-Matrix (`F0.5`), Benchmark (§3.3) | `GUI-A1`, `GUI-A2` |
| `G.2` | Löschen: Plan, Ausführung, Status, Collection | `G.1`, `F0.3`, `F1.2`, Dokumentzahl im Löschplan | `GUI-A3`, `GUI-A4` |
| `G.3` | Agent-Intents | Beschluss `E1` und `E2` | erst nach Erratum |

Ausführliche Pakete (Scope, Abhängigkeiten, Alt-ID-Zuordnung `R0.1`…`R4.1`): `TASKS.md`.

---

## Anhang A – Entscheidungsregister (Kurzfassung)

Volltext: [`docs/ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) Rev. 9.

| ID | Entscheidung |
| --- | --- |
| D-27…D-37 | unverändert aus MSA v3.2 (Konsolidierung, Rückbau, Löschkern, Keyspace); `D-32` (Ingest-Entfernung) **ersetzt durch `D-50`** |
| D-38…D-45 | unverändert aus Rev. 7 (Messvalidität, Hot-Path-Härtung); `D-45`-Graph-Gates gelten nur für Feature `graph` |
| **D-46** | Produktumfang Modell B: Kern + optionaler Ring; Zielgruppe Unternehmen mit IT-Team; Nicht-Ziele §1 |
| **D-47** | Reihenfolge F0–F4: Durchstich vor Optimierung |
| **D-48** | Inferenz: `contextra-infer-http` (Ollama + OpenAI-kompatibel), `onnx` optional, Fingerprint je Collection, degradierter BM25-Modus, Binary `contextra` in `contextra-cli` |
| **D-49** | Dokumentmodell: Dokument-Manifest, eine Tx je Dokument, idempotentes `upsert`, Migration |
| **D-50** | `contextra-ingest` zurück (Archiv), Formate als Features, Worker-Prozess, `IngestLimits`, Chunker v1 mit `heading_path` |
| **D-51** | Embedding-Ökonomie: Batching, Ableitungs-Cache, Dubletten-Alias, Query-Cache, Bulk-Commits, Wiederaufnahme |
| **D-52** | Kontext-Packer `recall` unter Token-Budget mit MMR, Nachbarn, stabiler Ordnung |
| **D-53** | Vektorindex adaptiv: Flat bis 20 000, HNSW darüber; gefilterte Ausführung A/B/C mit Fallback |
| **D-54** | Zugriffsfilter über ACL-Labels als Bitmap vor dem Ranking; dokumentierte Statistik-Grenze |
| **D-55** | Ressourcenbudget mit Buchführung, `Overloaded` statt OOM, Query-Semaphor, Compaction-Drossel, `ReadOnlyDegraded` |
| **D-56** | WAL-Gap-Regel: Torn Tail vs. Korruption |
| **D-57** | Tier-1 Linux/macOS/Windows, `FsClass`, Ablehnung von Netz- und Cloud-Sync-Ordnern, Map-sichere Löschung, CI-Matrix |
| **D-58** | Graph hinter Feature, Default aus, Einschaltkriterium |
| **D-59** | Eval-Suite als Freigabekriterium, RRF-Kalibrierung je Collection |
| ~~D-60~~ | Store-Feature-Stopp bis 1.0, Austauschkriterium `redb` — **ersetzt durch `D-67`/`D-69`** |
| **D-61** | Verworfene Konzeptideen mit Begründung |
| **D-62** | Verwertung des Archivs vom 10.11.2026 |
| **D-63** | Passphrase über Argon2id-KEK und umhüllten DEK statt HKDF direkt; Migration |
| **D-64** | Algorithmenkatalog: Einordnung aller Verfahren aus Code und Archiv |
| **D-65** | Lokale Oberfläche: Bibliothek `contextra-gui` (egui, vorläufig), Start über `contextra gui` hinter Feature, §8.10 |
| **D-66** | Eine Sequenzdomäne `CommitSeq` je Commit-Batch; `TxId` nur Puffer-Identität |
| **D-67** | Ein Commit = ein WAL-Batch-Frame = ein `fsync`; Indizes als abgeleitete Sichten; Rückbau von Intent, Saga und Kompensation |
| **D-68** | Dichte, append-only `ChunkSlot(u32)`; eine Sichtbarkeitstabelle für alle Signale (ersetzt Chunk-ID-Regel aus `D-49`) |
| **D-69** | Spaltenlayout (binärer Datensatz, Vektor- und Text-Segmente) und verschmolzener Flush mit einem Manifest-Eintrag; Start ohne Neuaufbau |
| **D-70** | Flat-Scan als Grundpfad (klein + Tail), HNSW als Hintergrund-Beschleuniger, SQ8 Default (präzisiert `D-53`) |
| **D-71** | `QueryScope` als einziger Lese-Eingang; Taint-Bitmap vor dem Ranking |
| **D-72** | Synchrone Index-Traits, Rechen-Pool, `async` nur an I/O-Rändern |
| **D-73** | `contextra-graph` als optionale Abhängigkeit (präzisiert `D-58`) |
| **D-74** | Ingest in Bündeln: Dokument = 1 Tx, bis 64 Dokumente/4 MiB = 1 Commit (präzisiert `D-51`) |
| **D-75** | Kontext-Quittung: Reproduzierbarkeit und Konsistenz, kein Fälschungsversprechen |
| **D-76** | Pilotpfad: `V0`–`V3`, Ingest, Packer, ACL+Taint → Pilot; `V4`/`V5`/`F3.x` danach; LSM bis zum Pilot eingefroren außer Batch-Frame (präzisiert `D-47`) |
| **D-77** | Crate-Zuschnitt: `mvcc`, `sync`, `checkpoint` → `store` (`V3`/`V4`); `rank` → `engine` (`V1`); `db` → `contextra`/`engine` (`F3.1`); Pläne in der Ziel-Crate |

**Erratum `E-46` (2026-12-03):** MSA v3.2 → v4.0. Änderungen: Produktdefinition (§1 „Soloentwickler-Fokus“ → Unternehmen mit IT-Team); `D-32` ersetzt; neue Crates `contextra-ingest`, `contextra-cli`, Umbenennung `contextra-infer-ollama` → `contextra-infer-http`; neue Fehlervarianten (R-6); neue Persistenzformate (Dokument-Manifest, Ingest-Fortschritt, Fingerprint, `keys.hdr`) mit Migrationspflicht (Regel 3); Arbeitsplan R0–R4 → F0–F4 (Inhalte von R0–R4 bleiben als WPs erhalten); Graph-Default aus. Belege: Startversuch `contextra-mcp-server` Exit 1 bei allen Providern (`crates/contextra-mcp/src/config.rs`, `create_embedding_provider`); Chunk-Löschlücke `crates/contextra-mcp/src/tools_crud.rs` (`handle_delete` → `col.delete(id)`) gegen `server_tools.rs` (`{id}:chunk:{i}`); Messwerte §10.2.

Ältere Errata (`E-34`, `E-43`, `E-44`, `E-45`) gelten unverändert; Wortlaut in `docs/ENTSCHEIDUNGEN.md`.

**Erratum `E-47` (2026-12-03, Basis `HEAD ce8ccd9e7`) — Lokale Oberfläche (`D-65`).** Normänderungen: §3.1 (neues Crate `contextra-gui`; `contextra-cli` als Grundgerüst mit optionaler Kante `gui`), §3.3 (befristete Ausnahme), neuer §8.10, §10.4 (`GUI-A1`…`A4`), §11 (Spur `G.0`…`G.3`); `deny.toml`: `contextra-gui` als `tokio`-Wrapper. Belege: `crates/contextra-gui/Cargo.toml` (interne Kanten), `crates/contextra-engine/src/erasure/api.rs:93-133` (`erase` auf Dokumentebene löst nur Basisschlüssel auf), `crates/contextra-engine/src/erasure/api.rs:212-249` (`docs` zählt nur `DocScope::Set`), `crates/contextra-gui/src/worker.rs` (Plan-Bindung).

**Erratum `E-48` (2026-12-05, Basis `HEAD 420a6e176`) — `contextra-infer-http` im Workspace (`D-48`, WP `F0.2a`).** Normänderung: §3.1 Status. Neue Kanten in `capabilities.toml`: `contextra-infer-http` → `ports`, `types` (entspricht §3.1). Belege: `Cargo.toml` (`members`), `crates/contextra-infer-http/Cargo.toml` (`default = ["client", "ports-compat"]`), `crates/contextra-infer-http/src/client/config.rs` (`Dialect`), `crates/contextra-infer-http/tests/openai_dialect.rs`.

**Erratum `E-49` (2026-12-05, Basis `HEAD 420a6e176`) — `contextra mcp` und degradierter Betrieb (`D-48`, WP `F0.2b`).** Normänderungen: §3.1 Status `contextra-cli`; Kanten `contextra-cli` → `contextra`, `mcp`, `infer-http`, `ports` (laut §3.1 vorgesehen; `infer-http` vorerst nicht optional). `deny.toml`: `contextra-cli`, `contextra-infer-http` als `tokio`-Wrapper. Neue Persistenzform: Dokument mit leerem `embedding` und Metadatum `embedding: "pending"`; `__meta:dimension` wird bei Start ohne Embedder nicht geschrieben. Ältere Builds finden `pending`-Dokumente nicht korrekt (kein Downgrade). Belege: `crates/contextra-engine/src/collection/crud/insert.rs` (`insert_pending`), `crates/contextra-engine/src/contextra_impl/lifecycle.rs` (`open_text_only`), `crates/contextra-engine/tests/pending_embeddings.rs`, `crates/contextra-cli/src/mcp.rs`.

**Erratum `E-50` (2026-12-05, Basis `HEAD ad9f3cd99`) — MSA v4.1, vertikale Verschmelzung (`D-66`…`D-77`).** Normänderungen: Kopf, §0, §3.1 (Status `vector`, `engine`), §5.1 (Chunk-Identität, Datensatz), §5.2 (Löschen über `Retire`), §6.1 (ersetzt `D-60`), §6.3 (Batch-Frame), §6.7 (Checkpoint ohne Neuaufbau), neuer §6.9, §8.2–§8.4, §10.2, §10.3, §11 (Phase V). Neue Persistenzformate mit Migrationspflicht: Batch-Frame, `r:{slot}`, Vektor-/Text-Segmente, Sichtbarkeitstabelle, Manifest-Eintrag mit `applied_seq`. Belege: `crates/contextra-engine/src/transaction/db_transaction_commit.rs:224-385`, `crates/contextra-engine/src/transaction/compensating_actions.rs:255-330`, `crates/contextra-vector/src/hnsw/vector_index_impl.rs:289-307,346-351`, `crates/contextra-vector/src/hnsw/seq_log.rs:194-211`, `crates/contextra-store/src/lsm/ops/write.rs:597-598`, `crates/contextra-engine/src/collection/mod.rs:81-101,579-609`, `crates/contextra-vector/src/hnsw/types.rs:600-604,795-801,1190-1212`, `crates/contextra-mcp/src/server_tools.rs:306`. Herleitung: `docs/architektur-neuentscheidung-2026-12-05.md`. Verifikation: statisch, kein Lauf.


**Erratum `E-51` (2026-12-05, Basis `HEAD ad9f3cd99`) — Konsumenten von `contextra-db` entkoppelt (`D-28`, Vorlauf `F3.1`):** Die Fassade `contextra` und `contextra-bench` binden `contextra-engine` (bzw. `contextra-ports` für `QueryRewriter`, `TextEmbeddingEngine`, `DriftStatusProvider`) direkt ein. Belege am Code: `crates/contextra/Cargo.toml` (Abhängigkeit `contextra-engine`), `crates/contextra/src/lib.rs:46-52` (Re-Exports), `crates/contextra/src/query_rewriter.rs:27`, `crates/contextra/src/builder.rs:32-81,160`, `crates/contextra/src/agent_memory.rs:31`, `benchmarks/contextra-bench/Cargo.toml` (`contextra-engine`), `benchmarks/contextra-bench/src/{main.rs,beir_eval.rs,bin/scale_100k.rs}`. Entfernt: die fünf nicht eingebundenen Quelldateien `benchmarks/{competitive_bench,migration_benchmarks,relate_bench,rrf_scale_bench,scale_bench}.rs` (in keinem `Cargo.toml`, `context_compaction` existiert nicht). `contextra-db` bleibt bis zur Testtriage (`F3.1`) Workspace-Mitglied, hat aber keinen Konsumenten mehr außer seinen eigenen Tests und Examples. Verifikation: siehe Bericht; kein Lauf in diesem Erratum-Eintrag selbst.

**Erratum `E-52` (2026-12-05, Basis `HEAD ad9f3cd99`) — Entfernung von `contextra-db` und `contextra-infer-onnx` (`D-28`, `D-48`):** Beide Crates sind ohne Konsumenten. `contextra-db` war die Fassade vor `contextra`; alle Re-Exports stammen aus `contextra-engine` und `contextra-ports`, nur die Tests und Examples waren eigen (47 Testdateien, 4 Examples, `fuzz/`). Die Tests bleiben über `git show ad9f3cd99:crates/contextra-db/tests/<datei>` erreichbar; eine Übernahme nach `crates/contextra/tests/` ist nicht erfolgt. `contextra-infer-onnx` war außerhalb des Workspace und ohne Nutzer. Belege: `Cargo.toml` (Mitglieder und `[workspace.dependencies]` ohne beide Einträge), `capabilities.toml` (Block `[crates.contextra-db]` entfernt), `deny.toml` (Wrapper-Liste), `tests/arch/src/lib.rs` (`RING_TABLE` ohne beide Einträge; Fixture des Abwärts-Tests auf `contextra`), `Cargo.lock`. Verifikation: `cargo tree` ohne Kante auf `contextra-db`; siehe Bericht.

**Erratum `E-53` (2026-12-05, Basis `HEAD cc648ddad`) — Semantik von `SUPERSEDES` (§8.7), vom Auftraggeber bestätigt.** Befund: `crates/contextra-engine/src/collection/search/hybrid/query.rs:568-597` leitet die Menge ersetzter Dokumente nur aus den Links der geprüften Treffer ab; passt die neue Fassung nicht zur Anfrage, wird die alte ausgeliefert. Normänderung: §8.7 Regeln 1–4. Umgesetzt in `crates/contextra-engine/src/collection/crud/supersedes.rs` (Format v1; Grenzen: `TASKS.md`, `F-09`). Grenze zu `erase`: Einträge, in denen das gelöschte Dokument nur Quelle ist, behalten dessen gehashte `DocId`.

**Erratum `E-54` (2026-12-07, Basis `HEAD c1bde28`) — `contextra-mvcc` in `contextra-store` aufgenommen (`D-77`, Teil von `V3`).** Normänderungen: §3.1 (Zeile `contextra-mvcc` entfällt; `contextra-store` führt das Modul `txn/` und streicht `mvcc` aus den Abhängigkeiten). `capabilities.toml`: Abschnitt `crates.contextra-mvcc` entfernt; `contextra-mvcc` aus `may_depend_on` von `engine`, `store`, `vector` gestrichen (`vector` nutzte es nie im Code, `crates/contextra-vector/Cargo.toml`). Der Code ist verhaltensgleich verschoben (`crates/contextra-store/src/txn/{buffer,pins,ssi,seq_log,committed}.rs`; Tests `tests/txn/`). Einzige Verhaltens-Nähe: Der unerreichbare `_`-Arm in `crates/contextra-store/src/lsm/ops/write.rs` (`validate_commit_ops`) entfällt, weil `IndexOp` im eigenen Crate vollständig bekannt ist. Der tote `cfg(feature = "mvcc")`-Block in `crates/contextra-checkpoint/src/hardlink_cloner.rs` ist entfernt (das Feature war nie definiert). **SSI bleibt unverändert erhalten:** `PA-24` ist offen; Löschen oder Behalten ist eine eigene Entscheidung (`D-77`). `contextra-sync` → `store/src/sync.rs` bleibt offen. Neue interne Kanten: keine (`engine` bindet `store` bereits).
