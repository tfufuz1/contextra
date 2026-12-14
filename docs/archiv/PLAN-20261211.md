# Implementierungsspezifikation: Vertikale Verschmelzung (Contextra)

| Feld | Wert |
| --- | --- |
| Stand | 11.12.2026 (Revision 2, ersetzt die Fassung vom 10.12.2026) |
| Repository | `github.com/tfufuz1/contextra`, Shallow-Clone (`--depth 1`) |
| Untersuchter HEAD | `main` @ `89c9f46` („Shell-Commit“, 11.12.2026). Der Bezugs-Commit der Vorfassung (`3b5fa56d1`) ist im Shallow-Clone nicht auflösbar. |
| Normquellen (Rang 1 und 2) | `docs/SPEC.md` (MSA v5.0) mit `docs/spec/01…05-*.md`; `docs/ENTSCHEIDUNGEN.md` mit `docs/entscheidungen/01…09-*.md`. Höchste vergebene ID: `D-150`. **Neue Entscheidungen beginnen bei `D-151`.** |
| Weitere Quellen | `CLAUDE.md`, `crates/*/PLAN.md` (Rang 4), `docs/fehlerinventar.md`, `tests/arch/src/lib.rs` (Gate-Quellcode) |
| Prüfmethode | Code gelesen, `grep`/`wc`, und **gebaut**: Rust 1.89.0 (conda-forge), `cargo check --workspace --lib --bins --locked` und `cargo check -p contextra-engine --tests --locked --keep-going`, dazu der Lint `unused_crate_dependencies`. **Nicht ausgeführt:** `cargo test`, Loom, Nextest, `cargo deny`, Fuzz, E2E, Benchmarks, Windows/macOS. |
| Markierung | **[B]** Build-Ergebnis dieser Revision · **[C]** am Code gelesen · **[D]** aus Dokument übernommen · **[A]** Behauptung aus der Reduktionsanalyse, hier nicht nachgeprüft · **[E]** Empfehlung dieser Spezifikation |
| Status | Entwurf zur Freigabe. Keine Änderung am Repository. |

---

## 0. Zusammenfassung

1. **Die Verschmelzung ist im Quellcode weitgehend vollzogen, in den Tests nicht.** [B][C] Schreibpfad nur über `LsmStorage::submit_commit`, `EngineApplier`, `VisTable`, `QueryScope`, `csg2.rs`, `store_format = 7` sind da. Die Engine hat nur noch 4 003 Zeilen. `cargo check --workspace --lib --bins --locked` ist **grün**, einschließlich `contextra-cli` und `contextra-mcp`. Befund `FA-01` ist damit veraltet.
2. **Die Absicherung der Engine ist faktisch null.** [B] Drei der fünf `[[test]]`-Targets der Engine kompilieren nicht: `integration` (120 Fehler, bindet 40 Dateien mit 7 559 Zeilen ein), `document_lifecycle` (1), `supersedes_semantics` (1). Dazu kommt ein Konfigurationsfehler: 20 Meldungen `unexpected cfg condition value` (`entity-extraction`, `auto-extraction-opt-out`). `cargo test --workspace` scheitert deshalb schon beim Bauen. Die alte Annahme „`begin_transaction` nur in 5 Dateien“ war zu eng: Es sind 38 von 40 eingebundenen Dateien betroffen.
3. **Das Gate „`TxBuffer` = 0 außerhalb `store`“ existiert im Code nicht** [C]. Die Treffer in `contextra-vector` sind `VectorTxBuffer`, ein eigener Typ. `vector`, `text` und `graph` haben keine Kante zu `store`. `graph` nutzt nichts mehr davon (D-150 ist umgesetzt). Der angebliche Widerspruch (Vorfassung R2) löst sich auf. Es bleibt eine Namenskollision und ein SPEC-Satz, der ein nicht vorhandenes Gate beschreibt.
4. **Der Hebel der Reduktion liegt bei parallelen Mechanismen, nicht bei Copy-Paste.** Gemessen: 140,7k Zeilen in `src` (inklusive Inline-Tests), 71,4k in `tests/`-Ordnern der Crates. Realistisch sind **2,5 bis 5k Zeilen Produktionscode** und etwa 3 bis 5k Zeilen Testcode, wenn die Pakete RP-1 bis RP-10 (Kapitel 7) in der Reihenfolge aus Kapitel 8 laufen. Die Zahlen sind nach **gemessen (M)** und **geschätzt (S)** getrennt.
5. **Zwei Empfehlungen der Reduktionsanalyse widersprechen der Norm und werden geändert:** (a) „`sys` auf `sync_dir`, ACL und `mmap` reduzieren, Durable-Write in `io_seam`“ verletzt `R-4` und `D-109` („Schreiben nur über `sys`“). Stattdessen: **eine** Implementierung in `sys`, `Vfs`/`RealFs` delegiert nur. (b) „`ByteReader` in `contextra-types`“ ist zulässig (Ring 0, ohne `unsafe`), bleibt aber ein Paket nach P5, weil `csg2`, `journal` und `mfw5` bis dahin noch geändert werden.
6. **Ein neu gefundener, konkreter Fehler** [C]: `signals.rs:82` rechnet `candidate_k * 2` ohne Prüfung. `candidate_k = k.saturating_mul(4).max(50)`, und `k` wird in der Engine nirgends begrenzt. Mit `overflow-checks = true` (R-9) ist das ein Panic für `k > usize::MAX / 8`. Das ist ein R-1-Verstoß und ein Fernabsturz. Behebung in RP-5, Phase P0.
7. **Empfehlung:** P0 (Baseline, Testtriage, Doku), danach die risikoarmen Reduktionen RP-1/2/3/5, dann P1 bis P6 nach Plan, dann die formatnahen Reduktionen RP-7/8, zuletzt der Altpfad-Rückbau RP-9 mit der API-Verengung. Vor Beginn die Rückfragen RF-1 bis RF-10 aus Kapitel 9 beantworten.

### 0.1 Änderungen gegenüber der Fassung vom 10.12.2026

| Punkt | Vorfassung | Jetzt |
| --- | --- | --- |
| Baseline | „nicht gebaut“ | Build gemessen (Kap. 3.1) |
| B-1 Engine-Tests | „fünf Dateien, Bauen zu prüfen“ | 38 Dateien, drei Targets rot, `cfg`-Fehler (Kap. 3.4, Anhang C) |
| R2 `TxBuffer`-Gate | Widerspruch, Umbau von `vector`/`graph` | Gate nicht implementiert, Namenskollision, kein Umbau (RF-2) |
| `graph` und `TxBuffer` | `csr/visibility.rs` nutzt `TxBuffer` | stimmt nicht mehr, `D-150` umgesetzt |
| `FA-01` (`mcp`/`cli` bauen nicht) | offen | bauen im Workspace (lib+bins); Rückkehr in `default-members` zu prüfen (P0.7) |
| `GX-9` (Testdateien nicht registriert) | im Inventar | veraltet: alle Dateien sind eingebunden, der Binary baut nicht |
| `SB-18` | im Inventar als offen geführt | im Inventar selbst als erledigt (Update 10.12.), Anhang-Behauptung veraltet |
| Reduktion | nicht im Plan | Kapitel 7 (RP-1 bis RP-10), Kapitel 8 (Reihenfolge) |
| Rückfragen | R1 bis R7 | umbenannt RF-1 bis RF-10 (Verwechslung mit Code-Regeln `R-1…R-12` entfällt) |
| Neue Entscheidungs-ID | „ab D-150“ | **ab D-151** (`D-150` ist vergeben) |

---

## 1. Geltung und Arbeitsregeln

### 1.1 Rangfolge [D]

Bei Widerspruch gilt die niedrigere Nummer (SPEC §2, `D-106`):

1. `docs/SPEC.md` mit `docs/spec/01…05`. Vor jeder Änderung §1–§4 und §11 lesen, dazu den Abschnitt des Arbeitspakets.
2. `docs/ENTSCHEIDUNGEN.md` mit `docs/entscheidungen/01…09`. IDs werden nie neu vergeben.
3. `capabilities.toml`: Ringe und erlaubte Kanten (`may_depend_on`), geprüft durch `tests/arch`.
4. `PLAN.md` je Crate.
5. Code am HEAD mit grünen Tests.
6. `API.md`, `README.md` je Crate.
7. Informativ: `docs/concepts/*`, `docs/research/*`, `evidence/`.

### 1.2 Repository-Regeln [D] (CLAUDE.md)

- **Git:** keine Branches, keine Worktrees. Alles direkt auf `main`.
- **Rückfrage vor Änderung** an `docs/SPEC.md`, `docs/spec/*`, `docs/ENTSCHEIDUNGEN.md`, `docs/entscheidungen/*`, `capabilities.toml`, `rust-toolchain.toml`, Benchmark-Baselines und den geschützten Dateien aus `.claude/settings.json`. Rückfrage außerdem bei Produktentscheidungen, Datenverlustrisiko und Formatänderungen auf der Platte.
- **Pro Schritt:** Befund am Code prüfen, Baseline, Test zuerst (rot aus dem genannten Grund), umsetzen, `fmt`, beide `clippy`-Läufe, Tests mit `--locked`, bei Nebenläufigkeit ≥ 50 Läufe und Loom, Rot-Probe je neuem Gate, danach `PLAN.md` §3 und §15 des Crates aktualisieren.
- **Größe je PR:** S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. Reine Löschungen zählen mit.
- **Keine Tests abschwächen**, nicht ignorieren, keine Grenzwerte anheben, um Gates grün zu machen.
- **Löschen von Tests** ist nur zulässig, wenn die Datei ausschließlich Verhalten prüft, das eine Entscheidung entfernt hat (Präzedenz `SB-18`). Je Datei steht Grund und Entscheidungs-ID im Fehlerinventar.

### 1.3 Harte Code-Regeln [D] (SPEC §4)

| Regel | Inhalt | Gate |
| --- | --- | --- |
| R-1 | Kein `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!`, Indexierung `[]` im Produktionscode, kein ungeprüfter Überlauf. Kein stilles Verwerfen (`D-93`). | `cargo clippy --workspace --lib --bins --locked -- -F …` |
| R-2 | `unsafe` nur in `contextra-sys` und `contextra-simd`, je Block `// SAFETY:`. Schlüsseltypen ohne `Clone`, `Default`, `Serialize`. | `tests/arch` |
| R-3 | Zeit nur über `Clock`, Zufall nur über `Rng`. Keine `HashMap`/`HashSet` in Entscheidungslogik. | Lint, `tests/arch` |
| R-4 | Durable Write nur über `contextra-sys`. Nach fehlgeschlagenem `sync_*` ist der Handle vergiftet, kein zweiter `fsync`. | `D-93`-Gate, `SYNC_AUSNAHMEN` |
| R-5 | Kein `.await` unter synchronem Lock. Lock-Rangordnung `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`. | `debug_assertions` |
| R-6 | `size_of::<ContextraError>() <= 24`. Neue Varianten nur am Ende. | `const _: () = assert!` |
| R-7 | Supply Chain: `advisories.ignore = []` ab `F1.5`. Kein `bincode`, `sled`, `lru`, `scc`, `flatbuffers`. | `cargo deny check` |
| R-8 | CRC-32 für Frames und Blöcke, BLAKE3 für Vollintegrität, XXH3 nur für Hot-Path-Hashes. | Review |
| R-9 | `overflow-checks = true` auch in `release` und `bench`. | Cargo-Profile |
| R-10 | `fsync`-EIO im WAL: alle Commits des Batches `DurabilityOutcomeUnknown`, Engine `Poisoned`, kein Retry. ENOSPC: `ReadOnlyDegraded`. | Fault-Matrix |
| R-11 | Jedes Produktversprechen hat einen E2E-Test gegen das Release-Binary ohne Testfeatures. | `tests/e2e` |
| R-12 | Jedes neue Gate wird einmal absichtlich rot gefahren. Der rote Lauf steht im PR-Bericht. | PR-Vorlage |

---

## 2. Ziel, Nicht-Ziele und Messgrößen

### 2.1 Ziel der Verschmelzung [D] (SPEC §6.1, §6.9; D-66…D-70)

| Element | Entscheidung | Wirkung |
| --- | --- | --- |
| Eine Uhr | `CommitSeq(u64)`, vergeben vom WAL-Writer-Aktor je Batch | Jede Sichtbarkeitsprüfung nimmt dieselbe Sequenz. |
| Ein Commit | Ein Batch = ein WAL-Frame `MFW5` = ein `fsync` | Dokument ist in allen Signalen sichtbar oder in keinem. |
| Ein Slot-Raum | `ChunkSlot(u32)` dicht je `(TenantId, CollectionId, GenerationId)`, append-only | Bitmaps für ACL, Filter, Löschung, `has_vector`. |
| Eine Sichtbarkeitstabelle | `VisTable`: `ins_seq[slot]`, `ret_seq[slot]`; sichtbar ⇔ `ins ≤ s < ret` | `O(1)`, lock-frei für Leser. |
| Eine Persistenzeinheit | Ein Flush schreibt SST, Vektor-, Text- und Sichtbarkeitssegment und genau einen Manifest-Eintrag mit `applied_seq = S` | Start ohne Neuaufbau. |
| Ein Abfrage-Scope | `QueryScope { seq, tenant, allowed, exclude_tainted }` einmal je Anfrage | Löschung und ACL wirken vor Score und Top-k. |

### 2.2 Reduktionsprinzip dieser Revision [E]

Zur Verschmelzung gehört, dass jede Aufgabe **einen** Mechanismus hat. Verbindliche Zielzustände:

| Aufgabe | Ein Mechanismus | Heute (Mehrfach) |
| --- | --- | --- |
| Binär lesen/schreiben, CRC-Footer | `ByteReader`/`ByteWriter`/`seal_crc`/`open_crc` in `contextra-types` | 5 Leser-Typen [C], siehe RP-7 |
| Atomar und dauerhaft schreiben | eine Implementierung in `contextra-sys`; `Vfs`/`RealFs` delegieren | `sys::durable`, `sys::durability`, `vector::persistence::durable`, `RealFs::write_atomic_with`, `io_seam::copy_durable_blocking`, 12 Einträge in `SYNC_AUSNAHMEN` [C], siehe RP-8 |
| Speicher-Attrappe für Tests | `contextra_testkit::InMemoryStorageEngine` plus Wrapper für Fehler und Zähler | 48 `impl StorageEngine for` in 45 Dateien [C], siehe RP-6 |
| Metadatenfilter | `contextra_types::FilterExpr` | `engine/src/filter.rs` (429 Zeilen, ohne Nutzer) [C], siehe RP-3 |
| Schreiben | `submit_commit` | alter `put/commit`-Pfad im Store (`txn/buffer.rs` 1 459 Zeilen) [C], siehe RP-9 |
| Konstruktor des Stores | `LsmStorage::open(LsmConfig)` plus Optionen | 7 Konstruktoren [C], siehe RP-10 |

### 2.3 Nicht-Ziele [D]

Keine Multi-Dokument-Transaktionen (`D-46`). Kein `redb`-Adapter. Kein Graph in 1.0 (`D-134`). Keine GUI in 1.0 (`D-144`). Keine Formatmigration vor 1.0 (`D-92`). Kein Krypto-Shredding je Dokument (`D-125`). Keine Entitätsextraktion, kein Decay (`D-64`).
**Zusätzlich für die Reduktion:** Kein Reduktionspaket ändert ein Plattenformat. Wo ein Paket das nicht einhalten kann, ist es Rückfrage und nicht Teil dieses Plans.

### 2.4 Messgrößen (Ziele mit Messvorbehalt, `D-117`)

| Größe | Ziel | Messung | Status |
| --- | --- | --- | --- |
| `fsync` je Commit-Batch (B-1) | ≤ 1 | `strace -c`, Zähler über `CrashVfs` | offen |
| Kaltstart 100k Chunks (B-7) | ≤ 1 s bis erste Antwort | Kaltstart-Gate | offen |
| Snapshot-Suche vs. Suche (B-2) | ≤ 1,2× bei 10⁶ Retires | Churn-Test T-4 | offen |
| Insert-p99 10k vs. 100k | ≤ 1,5× | Benchmark | offen |
| Flat 20k × 384 p50 (B-8) | ≤ 1 ms, Filter 1 % ≤ 150 µs | Benchmark | offen |
| RRF 2×10k | ≤ 600 µs | `D-39`-Bench | offen |
| Hybrid 100k × 384 | p50 ≤ 2 ms, p99 ≤ 8 ms | Bench | offen |
| Argon2id | Ableitung ≤ 1 s auf R1 | Messung | offen |
| Replay-RSS | < 64 MiB bei 256 MiB WAL | `T-REPLAY-RSS-1` | laut Store-PLAN erst rot (258 MiB), danach behoben, nicht nachgemessen |
| **Reduktion (neu)** | Produktionszeilen, `pub fn` Store ≤ 250, Dependency-Einträge in `Cargo.lock`, Anzahl `SYNC_AUSNAHMEN`, Anzahl `impl StorageEngine` außerhalb `store`/`testkit` | `tools/cc/reduction_report.sh` (RP-0) | Basiswerte in Kap. 3.3 |

---

## 3. Ist-Zustand am HEAD `89c9f46`

### 3.1 Baseline [B]

| Prüfung | Ergebnis |
| --- | --- |
| `cargo check --workspace --lib --bins --locked` | **grün** (inklusive `contextra-cli`, `contextra-mcp`, `tests/arch`, `tests/e2e`, `contextra-graph`, `contextra-ingest`) |
| `cargo check -p contextra-engine --tests --locked --keep-going` | **rot**: `integration` (120 Fehler), `document_lifecycle` (1), `supersedes_semantics` (1). `v3e_red` und `catalog` kompilieren. Warnung: `retired_ratio` (`pub(crate)`, unbenutzt). |
| Fehlerklassen in `integration` | 20× unbekannter `cfg`-Wert (`entity-extraction`, `auto-extraction-opt-out`); 33× entfernte Typen (`Contextra`, `ContextraConfig`, `Collection`, `DistanceMetric`, `Language`, `chunker`, `transaction`, `collection::crud`); 8× `contextra_graph` nicht auflösbar; 15× Methoden von `HnswIndex`, die es nicht mehr gibt (`search`, `insert`, `commit`, `rollback`, `rollback_to_tx`, `search_at`, `stats`, `len`, `last_tx_id`, `delete`); 1× `GraphTraversalStrategy::PathRag`; 2× `DocId` aus `contextra_vector` |
| `unused_crate_dependencies` (lib, bins) | siehe RP-1 |
| `cargo test`, Loom, Nextest, `cargo deny`, E2E, Fuzz, Windows, macOS | **nicht ausgeführt** |

**Folge:** `cargo test --workspace --locked` kann am HEAD nicht grün werden, weil der Engine-Test-Build abbricht. Die Gate-Definition `tools/cc/gate.sh` ist in P0.1 zu prüfen, ob sie das verdeckt (etwa durch `--lib` oder `default-members`).

### 3.2 Verschmelzungs- und Rückbaubestand je Element

| Element | Soll | Befund am Code | Bewertung |
| --- | --- | --- | --- |
| `contextra-sync` → `store/sync.rs` (`D-128`) | verschmolzen | Crate fehlt, `sync.rs` im Store [C] | erledigt, Register-Marker `C ✗` veraltet |
| `contextra-rank` → `engine/search/fusion.rs` (`D-135`) | verschmolzen | Crate fehlt, `fusion.rs` (160 Zeilen) [C] | erledigt, Register-Marker veraltet |
| `contextra-mvcc`/SSI (`D-83`) | entfällt | `store/txn/{buffer,pins,mod}.rs`, kein `ssi.rs` [C] | erledigt. `txn/pins.rs` (1 934 Zeilen) ist die **Snapshot-Registry** (I-10) und bleibt. |
| Engine-Altpfad `transaction/`, `chunker/`, `extraction/`, `orchestration/`, Decay | entfernt | Verzeichnisse fehlen [C] | erledigt im Quellcode, **nicht in den Tests** |
| `submit_commit` als einziger Schreibpfad | `V3E` | 4 Aufrufe in `collection/mod.rs`, je 1 in `engine.rs`, `commit/mod.rs` [C] | weitgehend erledigt (Prüfschritt P1.2) |
| `CommitApplier`-Port | `apply_batch`, `freeze_at`, `freeze_delta`, `restore` | vorhanden; `restore(&FrozenViews)` statt `SegmentBytes` (E-5-Abweichung) [C][D] | vorhanden |
| `EngineApplier`, `VisTable` | in der Engine | `apply/{mod 545, views 165, vis_table 217, cutover_tests 108}` [C] | vorhanden |
| `QueryScope`, parallele Signale | einziger Lese-Eingang | `search/scope.rs`, `signals.rs` mit `rayon::join` [C] | vorhanden. **Signale sind linear:** Vektor = Cosine über `vec_tail`, Text = eigenes BM25 über `text_tail` [C]. `contextra-vector` und `contextra-text` haben **keinen** Aufrufer im Engine-`src` [B]. |
| `TxBuffer` außerhalb `store` | Gate „= 0“ | **Gate existiert nicht** (`tests/arch` nutzt `"TxBuffer::new("` nur als Verbotsmuster im Store-Öffnungspfad). `VectorTxBuffer` in `vector/hnsw/staging.rs` ist ein eigener Typ; `vector`/`text`/`graph` haben keine Kante zu `store`. `graph` nutzt keinen `TxBuffer` mehr [C] | Befund B-3 aufgelöst (RF-2) |
| `store_format` | 6 (SPEC `02` und `03`) / 7 (Code, Store-PLAN E-1) | Code: 7 (`manifest/entry.rs`) [C]. `docs/spec/02-architektur-regeln.md:22` und `03-dokument-store.md:13` sagen 6 [C] | **Widerspruch offen** (RF-1) |
| `CSG2`-Segmente | Format und Leser | `csg2.rs`, `segments.rs`, `lsm/recovery.rs`, `erasure/purge_*.rs` [C]; Delta-Flush, `restore` (Store-PLAN §15) [D] | im Gange (P4) |
| Schlüsselhülle (`sealed_blob.rs`, `CSB1`) | `D-63` | vorhanden [C]; Argon2id-Messung offen [D] | weitgehend erledigt |
| `contextra-ingest` | in den Workspace | 13 983 Zeilen `src`, in `members` und `default-members`, **kein Crate hängt davon ab** [C] | Wiring offen (`F0.6`) |
| `contextra-checkpoint` | umbauen (`D-137`) | 5 435 Zeilen; die einzige Kante ist `engine`, im Engine-`src` ohne Referenz [B] | Entscheidung RF-5 |
| `contextra-graph` | optional (`D-134`) | in `members` **und** `default-members`; Engine hat optionale Kante `graph`, im `src` ohne Referenz [C] | offen (RF-4) |
| Index-Traits in `ports` | synchron (`D-72`) | `StorageEngine` ist `BoxFuture`-basiert [C]; Index-Traits laut Engine-PLAN noch `async` (nicht erneut geprüft) [D] | offen (P8) |
| `mcp`, `cli` | zurück in `default-members` | bauen (lib+bins) [B]; Tests unbekannt | P0.7 |

### 3.3 Größen und Basiswerte der Reduktion

Zählung mit `wc -l`: roh, inklusive Kommentare und Inline-Tests. Die Basiswerte sind der Bezug für `reduction_report.sh`.

| Crate | `src` Zeilen | `pub fn` | `tests/` Zeilen |
| --- | --- | --- | --- |
| `contextra-store` | 41 542 | 478 | 26 249 |
| `contextra-ingest` | 13 983 | 109 | 5 314 |
| `contextra-vector` | 12 065 | 260 | 2 037 |
| `contextra-text` | 9 964 | 104 | 8 658 |
| `contextra-types` | 9 299 | 148 | 2 360 |
| `contextra-testkit` | 8 730 | 139 | 2 759 |
| `contextra-graph` | 7 951 | 59 | 2 765 |
| `contextra-mcp` | 5 851 | 70 | 2 984 |
| `contextra-checkpoint` | 5 435 | 101 | 4 481 |
| `contextra-infer-http` | 5 505 | 60 | 532 |
| `contextra-ports` | 5 360 | 36 | 649 |
| `contextra-engine` | 4 003 | 58 | 8 737 |
| `contextra-simd` | 3 955 | 37 | 2 354 |
| `contextra-sys` | 2 804 | 59 | 209 |
| `contextra-gui` (ausgeschlossen) | 2 070 | 15 | 237 |
| `contextra-crypto` | 1 518 | 26 | 1 050 |
| `contextra-cli` | 345 | 2 | 0 |
| `contextra` (Fassade) | 305 | 14 | 0 |
| **Summe** | **140 685** | | **71 375** |

`pub fn` ist eine grobe Grep-Zählung. Abnahmewerte liefert der Zähltest aus P7.

### 3.4 Befunde

| ID | Befund | Beleg | Maßnahme |
| --- | --- | --- | --- |
| B-1 | Engine-Test-Build rot (Kap. 3.1). 38 von 40 eingebundenen Dateien sind betroffen. Zwei weitere (`collection_differential_oracle`, `collection_tenant_isolation_veto_f10`) meldeten selbst keinen Fehler, hängen aber im selben Binary. | [B] | P0.2 (Triage, Anhang C), P1.5 |
| B-2 | Rotes Store-Test `test_concurrent_get_and_flush_latency` laut Store-PLAN Q1 in die Wall-Clock-Gruppe `heavy` verschoben, Grenzwert 5 ms unverändert. Nicht ausgeführt. | [D] | P0.1 |
| B-3 | `TxBuffer`-Gate nicht implementiert; Namenskollision `VectorTxBuffer`. | [C] | RF-2, P2.4 |
| B-4 | Engine-PLAN veraltet (beschreibt `transaction/`, `chunker/`, 22 940 Zeilen). | [D] | P0.3 |
| B-5 | Register-Marker `D-128`, `D-135` (`C ✗`) veraltet. | [D][C] | P0.3 (nach RF) |
| B-6 | Store-PLAN §3-Tabelle (WPS-11…14 „nicht begonnen“) hinkt §15 hinterher. | [D] | P0.3 |
| B-7 | Fehlerinventar `GX-9` (Dateien nicht registriert) und `FA-01` (`mcp`/`cli` bauen nicht) sind überholt. | [C][B] | P0.3 |
| B-8 | **Überlauf** `candidate_k * 2` in `search/signals.rs:82`; `k` unbegrenzt. Verstoß gegen R-1 und R-9. | [C] | RP-5 |
| B-9 | **Windows (ungeprüft):** `RealFs::sync_dir` öffnet das Verzeichnis mit `File::open(..).sync_all()` [C]. Auf Windows scheitert das Öffnen eines Verzeichnisses so üblicherweise [E]. `sys::sync_dir` behandelt das gesondert. CI läuft laut `.github/workflows/ci.yml` nur als eine Datei; Windows-Läufe sind für `F0.5` vorgesehen. | [C][E] | RP-8, Test erst mit Windows-Runner |
| B-10 | `tests/arch` zählt `SYNC_AUSNAHMEN` mit 12 Einträgen (Stand 2026-12-09): `checkpoint/hardlink_cloner`, `testkit/conformance`, `testkit/bench_support`, `store/{sstable/builder, manifest/rollover, manifest/core, wal/mfw5, io_seam, lsm/actor, io_seam/append_file, io_seam/real_fs, erasure/journal}`. Die Liste darf nur sinken. | [C] | RP-8 |
| B-11 | Das Benchmark-Crate `benchmarks/contextra-bench` meldet in `main.rs` und beiden Bins fast alle Abhängigkeiten als unbenutzt (`anyhow`, `tokio`, `hdrhistogram`, `rand`, `engine`, `store`, `text`, `vector`, …). | [B] | RP-1 (Schritt 4, Rückfrage RF-8 wegen Benchmark-Dateien) |

### 3.5 Prüfprotokoll der Reduktionsanalyse (Anhang)

Jede Aussage des Anhangs wurde gegen den HEAD geprüft. **Bestätigt** heißt: am Code oder im Build reproduziert. **Korrigiert** heißt: im Kern richtig, Zahl oder Deutung geändert. **Widerlegt** heißt: stimmt am HEAD nicht.

| Aussage | Urteil | Befund |
| --- | --- | --- |
| Engine-Testbinary `integration` kompiliert nicht, 120 Fehler, 3 rote Targets | **bestätigt** [B] | exakt 120 / 1 / 1 |
| Anomalie `begin_transaction` ohne Definition | **bestätigt** [C] | 5 Dateien rufen es auf, keine Definition; aber der Binary bricht schon an der Namensauflösung |
| `contextra-cli` kompiliert nicht (4 Fehler) | **widerlegt** [B] | `cargo check --workspace --lib --bins` ist grün. Bei `--all-targets` nicht geprüft. |
| `checkpoint` hat in der Engine keine Referenz | **bestätigt** [B] | Lint `unused_crate_dependencies` und `grep` |
| `engine` nutzt `tracing` nicht | **bestätigt** [B] | |
| `text`, `vector` in der Engine nur in Tests | **bestätigt** [B] | Lint meldet beide im Lib-Build als unbenutzt |
| `hardlink_cloner.rs`: kein Produktaufrufer | **korrigiert** [C] | `checkpoint/src/store.rs:947` ruft `DefaultHardlinkCloner`. Kein Crate außerhalb von `checkpoint` nutzt `checkpoint`. Zusätzlich steht die Datei in `SYNC_AUSNAHMEN` mit Ablösung in `F1.5`. |
| `engine/src/filter.rs` (429 Zeilen) ohne Nutzer | **bestätigt** [C] | nur `pub mod filter` und der Test `filter_metadata_eval`. Die Zahl „≈ 170 Zeilen“ der ersten Fassung war falsch. |
| Ungenutzte Abhängigkeiten (Liste) | **bestätigt** [B] | `types→bytes`, `ports→ahash`, `simd→bytemuck`, `text→{bytes,tracing}`, `checkpoint→bytes`, `engine→{checkpoint,text,vector,tracing}`, `infer-http→{futures,regex}`, `vector→rand`; `graph→serde_json`, `contextra→contextra-ports` per `grep` ohne Treffer. Das Crate `contextra` hat Lib und Bin; der Lint meldet dort Fehlalarme. |
| `types→bytes` unbenutzt | **bestätigt** [B], aber `grep` liefert 44 Namenstreffer | Beleg ist der Compiler-Lint, nicht `grep` |
| Verwaiste Dateien `checkpoint/src/{guard,meta,orphan}/tests.rs`, `infer-http/src/xml_escape.rs` | **bestätigt** [C] | `guard.rs`, `meta.rs`, `orphan.rs` haben Inline-`mod tests`; `lib.rs` von `infer-http` hat kein `mod xml_escape`. Summe 550 Zeilen (300 + 97 + 134 + 19). |
| 48 `impl StorageEngine for` | **bestätigt** [C] | 48 Stellen in 45 Dateien. Die Zeilensumme (6 232) und die 790 exakten Dubletten sind **nicht nachgeprüft** [A]. |
| Drei `InMemoryStorageEngine` | **korrigiert** [C] | `testkit/src/in_memory_store.rs` ist die einzige so benannte Struktur. Die anderen heißen `MockStorage`, `FaultMockStorage`, `TrackingMockStorage`, `MVCCMockStorage` u. a. (mindestens 17 Strukturen). |
| 5 handgebaute Binärleser | **bestätigt** [C] | `erasure/journal.rs::ByteReader`, `wal/mfw5.rs::PayloadCursor`, `record.rs::Cursor`, `lsm/catalog_state.rs::Reader`, `graph/codec.rs::Reader`. Ersparnis „400–700 Zeilen“ korrigiert auf **250–450** (so auch die zweite Fassung des Anhangs, [A]). |
| Fünf Varianten „atomar schreiben“ | **bestätigt** [C] | Dazu `Vfs::write_atomic` und `write_atomic_private` in `ports`. Zwei APIs in `sys` (`durability.rs` 611 Zeilen, `durable.rs` 719 Zeilen). `vector` nutzt `sys::durable::write_atomic_bytes` und eine eigene `persistence::durable`. |
| `sys`-Items ohne Produktaufrufer (`durable_flush_file`, `write_all_durable`, `DurableFile`, `atomic_rename_durable`) | **bestätigt** [C] | 0 Treffer außerhalb `sys`; Treffer nur in `sys/{benches,examples,tests}` |
| Empfehlung: Durable-Write in `io_seam` (`Vfs`), `sys` auf `sync_dir`/ACL/`mmap` kürzen | **widerlegt als Norm** | verletzt `R-4`, `D-109`, `W-73`. Ersatz: RP-8. |
| `vis_table.rs` Encode/Decode „null Referenzen“ | **teilweise widerlegt** [C] | `csg2.rs` nutzt `vis_table::ret_to_wire` und `ins_from_wire` (Zeilen 718, 763). Ob der Rest (`Snapshot`-Kodierung) tot ist, zeigt RP-4. |
| Store-Module `pub` → `deny(dead_code)` greift nie, ca. 40 Treffer nach Verengung | **plausibel, nicht nachgeprüft** [A] | Methode übernommen (RP-4) |
| Zählung 312 tote Symbole, 88 nirgends, 224 nur Tests | **nicht nachgeprüft** [A] | Namensbasierte Heuristik, nur Kandidatenliste |
| `with_erase_enabled`, `unblock_slots`, `recover_and_clean`, `validate_filter_expr_bounds` ohne Aufrufer | **nicht nachgeprüft** [A] | RP-4, Einzelentscheidung je Symbol |
| `SB-18` (43 unverdrahtete Store-Tests) veraltet | **bestätigt** [D] | im Inventar als erledigt, 41 Dateien gelöscht |
| `CLAUDE.md`: Engine schreibt über `begin_transaction` | **bestätigt** [C] | veraltet; Korrektur in P0.3 (CLAUDE.md ist nicht in der Rückfrageliste, die Änderung gehört in denselben Commit wie der Plan) |
| `LsmStorage` hat 7 Konstruktoren | **bestätigt** [C] | `new`, `new_with_recovery_policy`, `open_with_recovery_policy`, `new_with_merge_operator` (`lsm/recovery.rs`), `open`, `open_with_applier`, `open_with_merge_operator` (`lsm/engine.rs`) |
| Überlauf `candidate_k * 2` | **bestätigt** [C] | `signals.rs:82`; `collection/mod.rs:286` setzt `candidate_k = k.saturating_mul(4).max(50)`; keine Obergrenze für `k` |
| `open_full` 845 Zeilen, Funktionslängen, Klonquote 2,9 %/3,7 % | **nicht nachgeprüft** [A] | RP-10 prüft `open_full` vor dem Zerlegen |
| `parse_manifest_key` verwirft kaputte Schlüssel still | **nicht nachgeprüft** [A] | RP-4, Prüfliste |

---

## 4. Zielarchitektur nach der Verschmelzung

### 4.1 Schreibpfad [D] (SPEC §6.9, D-67, D-79, D-80, D-86, D-89)

```
Aufrufer
  │  DocumentWrite { collection, doc_key, chunks, source, acl_labels, expected_version }
  ▼
Engine::commit/   (lock-frei, außerhalb des Aktors)
  │  Validierung (Dimension, NaN/Inf, Größe, CollectionName, Fingerprint, k-Grenzen)
  │  Embedding oder pending-Markierung, kanonische Kodierung, BLAKE3-Inhalts-Hash
  │  UpsertPlan (NoOp | PutManifestOnly | ReplaceChunks) unter Snapshot-Pin
  │  -> PreparedCommit (ohne Slot-Vergabe, Manifest mit ChunkSlotRef)
  ▼
LsmStorage::submit_commit(CommitRequest::SubmitBatch{…})
  │  WAL-Writer-Aktor (einziger Schreiber der Log-Datei):
  │    1. FCW: expected_version des Manifests prüfen
  │    2. CommitSeq vergeben (I-WAL-1: strikt +1 je Segment)
  │    3. ChunkSlots vergeben (dicht), ChunkSlotRef::New(i) auflösen
  │    4. MFW5-Frame schreiben, EIN fsync (spawn_blocking)
  │    5. Batch an Applier übergeben (gebundener Kanal, Backpressure D-55)
  ▼
EngineApplier::apply_batch(&DurableBatch)   (einziger Schreiber der Sichten)
  │  VisTable: ins_seq/ret_seq, has_vector-Bitmap
  │  Vektor-Tail (SQ8 + f32), Text-Tail, Filter-, ACL- und Taint-Bitmaps
  ▼
Publikation: visible_seq.store(seq, Release) + watch::Sender<CommitSeq>
  ▼
CommitOutcome::Committed(receipt)
```

Abbruch der Aufrufer-Future ändert weder Schreiben noch Anwendung noch Publikation. Ein `apply_batch`-Fehler ist eine Invariantenverletzung und vergiftet live. Im Replay führt er zu `WalApplyFailed { seq }` ohne Überspringen.

### 4.2 Lesepfad [D] (D-70, D-71, D-72, D-103)

```
pin_current()  ->  SnapshotGuard (max_pin_age, Default 60 s, über Clock)
  ▼
QueryScope { seq, tenant, allowed = FilterIndex ∩ ACL ∖ erased ∖ (taint falls exclude), exclude_tainted }
  ▼
rayon::join( VectorSignal(&scope), TextSignal(&scope) )
  │  Vektor: HNSW([0, covered)) ∪ Flat([covered, next_slot)), Schnitt mit allowed ∩ has_vector
  │  Text: BM25/WAND, Statistik über allowed
  ▼
Fusion (RRF, eine Konstante k = 60, Gewichte 1,0/0,65/0,35 als Startwerte)
  ▼
Hydration: genau ein multi_get_at, ACL-Zweitprüfung
  ▼
Packer (recall) oder Rückgabe
```

**Ist-Abweichung [C]:** Heute besteht „Flat“ aus einem linearen Scan über `vec_tail` und das Text-Signal aus einem eigenen BM25 über `text_tail` im Engine-`src`. `HNSW` aus `contextra-vector` und der invertierte Index aus `contextra-text` sind **nicht angeschlossen**. Das ist gewollter Übergangsstand (D-70: Kein Commit wartet auf HNSW), aber ohne eigenes Arbeitspaket. Der Anschluss steht in P8.4.

### 4.3 Flush und Start [D] (D-69, §6.9, §5.4)

- **Flush bis `S`:** `FlushBarrier` → `WAL-Rotate(S)` → `freeze_delta(since, S)` → Segmente schreiben (Temp, `sync_all`, `rename`, `sync_dir`) → **ein** Manifest-Eintrag mit `applied_seq = S`.
- **Segmentkette:** Delta-Segmente hängen an einer Kette. „Spätere gewinnt“ je Slot bzw. `(Term, Slot)`. Compaction verdichtet (Merge-Faktor 4, Kettenlänge 8, Startwerte ohne Messung).
- **Start:** Manifest lesen → Segmente öffnen → `restore(&FrozenViews)` → WAL-Frames `> S` streamen → Lesefreigabe. Kein `scan_prefix` über Inhalte, kein JSON-Parse, kein HNSW-Aufbau vor der ersten Antwort.
- **Generationswechsel (`compact`):** Phase A (Hintergrund) schreibt unter `g + 1` in eine Stage-SST. Phase B ist ein `CompactCutover`-Frame. Crash-Verhalten nach `D-149`.

### 4.4 Löschung [D] (SPEC §5.2, §5.3, §5.5; D-01, D-34, D-98…D-102, D-125)

| Stufe | Wirkung | Mechanismus |
| --- | --- | --- |
| `delete` (Retire) | ab `CommitSeq` unsichtbar in allen Signalen | `Retire{slot}` je Chunk + `DeleteManifest` in einem Batch |
| `erase` G1 (gated) | sofort unsichtbar, auch für ältere Snapshots | `erased_bitmap` in `QueryScope.allowed`, `StoreGate` auf Roh-KV |
| `erase` G3 (purge) | physisch aus aktiven Dateien entfernt | Flush + WAL-Rotation/Unlink, Neuschreiben der Segmente, Scanner mit Positivkontrolle (`D-102`) |
| Quarantäne | blockiert `Sealed` | `Pending { blocker: Quarantine }` |
| Leases | blockiert Löschung | `FileLeaseRegistry`, `Pending { blocker: Lease }` (`W-90`) |

Wortwahl (`D-101`): Antworten nennen eine Löschung nur mit `stage ∈ {retired, gated, purging, purged}`.

### 4.5 Crate-Zielkanten [D] (SPEC §3.1) mit Ist-Stand

| Crate | Ring | Zielkanten | Ist [B][C] |
| --- | --- | --- | --- |
| `types` | 0/B | — | `bytes` unbenutzt; erhält `ByteReader`/`ByteWriter` (RP-7) |
| `ports` | 0/B | `types` | `ahash` unbenutzt; Index-Traits noch async (P8) |
| `sys` | 0/A | — | zwei Atomic-Write-APIs (RP-8) |
| `simd` | 0/A | `types` (opt.) | `bytemuck` unbenutzt |
| `crypto` | 0/A | `ports`, `types` | — |
| `vector` | 0/A | `simd`, `ports`, `sys`, `types` | kein Abnehmer im Engine-`src`; `rand` nur Test |
| `text` | 0/A | `ports`, `types` | `bytes`, `tracing` unbenutzt; Index mit eigenen Tombstones (I-7 verletzt, F2.4) |
| `graph` | 0/A | optional | in `default-members` (RF-4) |
| `store` | 1/B | `crypto`, `ports`, `sys`, `types` | 478 `pub fn` (Ziel ≤ 250) |
| `checkpoint` | 1/B | `ports`, `sys`, `types` | kein Abnehmer, Hardlink-Pfad (RF-5) |
| `infer-http` | 2/A | `ports`, `types` | `futures`, `regex` unbenutzt; Abnehmer nur `cli` |
| `ingest` | 2/A | `types` | kein Abnehmer im Workspace |
| `engine` | 3/C | `checkpoint`, `crypto`, `graph` (opt.), `ports`, `store`, `text`, `types`, `vector` | `checkpoint`, `text`, `vector`, `tracing` unbenutzt (RP-1) |
| `contextra` | 4/C | `engine`, `ports`, `types`, `infer-http` (opt.), `ingest` (opt.) | `ports` unbenutzt |
| `mcp`, `cli` | 4/C | `contextra`, `types` / `mcp` | bauen (lib+bins), nicht in `default-members` |
| `testkit` | T | `ports`, `types` | zielt auf einzige Speicher-Attrappe (RP-6) |

**Hinweis zu `capabilities.toml`:** Das Entfernen einer ungenutzten Kante senkt nur die tatsächliche Kantenmenge; `may_depend_on` bleibt eine Obergrenze. Für RP-1 ist `capabilities.toml` deshalb nicht zu ändern. Wo das Soll-Register (`D-140`) die Kante nennt, wird die Kante bei der Anbindung wieder aufgenommen (P8.4, RF-5).

---

## 5. Verbindliche Invarianten

Jede Invariante braucht einen Test oder ein Gate, das bei Verletzung rot wird.

| ID | Aussage | Quelle | Prüfung |
| --- | --- | --- | --- |
| I-1 | `commit_seq` aufeinanderfolgender Frames im Segment strikt `+1`. Nach Fehler keine Wiederverwendung. | `I-WAL-1`, `D-81` | Proptest, Gapless-Test |
| I-2 | `visible(slot, s) ⇔ ins_seq ≤ s < ret_seq`. `NEVER = u64::MAX` verlässt `vis_table.rs` nie. | `D-68`, `D-94` | Differenzialtest T-11 |
| I-3 | `apply_batch` mit `seq ≤ applied_seq` ist No-op und `Ok`. Eine Lücke ist `ApplyInvariantViolation`. | `I-PORT-2`, `D-90` | `replay_is_idempotent`, `apply_gap_is_invariant_violation` |
| I-4 | Genau ein `fsync` je Commit-Batch. | `D-67` | `strace -c`, `CrashVfs`-Zähler |
| I-5 | Ein Dokument ist in allen Signalen sichtbar oder in keinem (atomar über Crash). | `D-67`, T-6 | Crash-Matrix |
| I-6 | Slots dicht und append-only je `(tenant, col, gen)`. | `D-68`, `D-88` | T-4 Churn |
| I-7 | Kein Index führt eigene Tombstones oder Versionsprotokolle. | `D-68` | Arch-Gate (Suche `tbs:`, `pl:`, `seq_log`) |
| I-8 | Löschung wirkt vor jedem Score; BM25-Statistik nur über `allowed`. | `D-100` | Property-Test |
| I-9 | ACL und Taint wirken vor Score und Top-k. | `D-54`, `D-71` | T-20 |
| I-10 | `pin_current` lädt `visible` innerhalb des `active`-Locks. | `D-83` | Loom L1 |
| I-11 | Abgelaufene Pins liefern `SnapshotExpired { seq }`. | `D-103` | `ManualClock`-Test |
| I-12 | `fsync`-EIO: `DurabilityOutcomeUnknown`, Handle vergiftet, kein Retry. | R-10 | `T-OUT-1…4` |
| I-13 | Keine verschluckten Fehler (`let _ =`, `.ok()`, nur `warn!`). | `D-93` | Gate `let_underscore_must_use` |
| I-14 | Zeit nur über `Clock`, Zufall nur über `Rng`. | R-3 | Lint |
| I-15 | Lock-Rangordnung nach R-5 unter `debug_assertions`. | R-5 | Debug-Tests |
| I-16 | Ringe und Kanten entsprechen `capabilities.toml`. | §3.1 | `tests/arch` |
| I-17 | Vektoren gelten als Klartext. | `D-125` | Log-Audit-Test |
| I-18 | Ein `delete` ist keine physische Löschung. | `D-101` | `tools/check_wording.py` |
| I-19 | Kein Commit wartet auf HNSW. | `D-70` | T-18 |
| I-20 | Nach Restore liefert die Suche flach, bis der HNSW-Snapshot neu aufgebaut ist. | `D-70` | Restore-Test |
| **I-21** | **Plattenformate bleiben byte-identisch.** Jedes Reduktionspaket mit Codec- oder Durable-Bezug hat vorher Golden-Fixtures aus dem *alten* Code. | neu, §2.3 | Golden-Roundtrip je Format |
| **I-22** | `SYNC_AUSNAHMEN`, `MOCK_STORAGE_AUSNAHMEN` und die `pub`-Modulliste des Stores dürfen nur sinken. | neu | `tests/arch` |
| **I-23** | Jede Abhängigkeit in `[dependencies]` hat einen Nutzer im Ziel (`lib`/`bin`); Test-Nutzung steht in `[dev-dependencies]`. | neu | `tools/cc/unused_deps.sh` |
| **I-24** | Jede `.rs`-Datei unter `src/` und `tests/` ist über `mod`, `#[path]` oder `[[test]]` erreichbar. | neu | `tools/check_orphan_rs.py` |
| **I-25** | Kein Produktionspfad rechnet mit Eingabewerten ohne `checked_*`/`saturating_*` oder vorherige Obergrenze (`k`, Größen, Zähler). | R-1, R-9 | Clippy `arithmetic_side_effects` auf den Eingangspfaden von `engine` und `mcp` (Warnung → Fehler nach RP-5) |

---

## 6. Arbeitspakete der Verschmelzung (Phasen P0 bis P9)

Die Phasen folgen SPEC §11 (`D-115`) und den `PLAN.md`-Schritten der Crates. Was in Kapitel 3 als „erledigt“ steht, wird nicht noch einmal gebaut, sondern über das Gate belegt. Die Reduktionspakete RP-n (Kapitel 7) sind an den Stellen eingeordnet, die Kapitel 8 festlegt.

### Phase P0: Baseline, Testtriage und Dokumentbereinigung

**Ziel.** Der Ausgangsstand ist belegt, die Engine-Tests sind klassifiziert, die Dokumente stimmen mit dem Code überein.

| Schritt | Inhalt | Test zuerst | Gate |
| --- | --- | --- | --- |
| P0.1 | Baseline auf `89c9f46`: `tools/cc/gate.sh fast` lesen (verdeckt es den roten Engine-Build?), `cargo fmt --check`, beide `clippy`-Läufe (die Zero-Panic-Warnungen der Engine: ca. 10 `as`-Casts in `packer`, 6 `.ok()` in `parse_manifest_key` [A]), `cargo test --workspace --lib --locked`, `cargo deny check`. Roten Store-Test (B-2) und jeden roten Engine-Test notieren. | — | Liste roter Tests im PR-Bericht, ausgeführt statt vermutet |
| P0.2 | **Engine-Testtriage** nach Anhang C (RF-6): Das Binary `integration` wird auf die kompilierenden Module reduziert. Jedes nicht portierte Modul steht in einer Ratschen-Liste `ENGINE_TEST_PORTIERUNG` in `tests/arch` (nur sinkend, je Eintrag Klasse, Zielpaket, Datum). Die `cfg(feature = …)`-Zeilen für entfernte Features entfallen mit den Dateien der Klasse L. | `cargo check -p contextra-engine --tests --locked` | Build grün; Liste der ausgeschlossenen Module vollständig (7 559 Zeilen minus portiert minus gelöscht = Rest in der Liste) |
| P0.3 | Dokumente synchronisieren (erst nach RF-1, RF-2, RF-9): SPEC-Kopf (HEAD), `store_format` in `spec/02` und `spec/03`, `D-128`/`D-135`-Marker, Engine-PLAN §3 und Basis, Store-PLAN §3-Tabelle, Fehlerinventar (`GX-9`, `FA-01` schließen, B-1 bis B-11 als neue Einträge), `CLAUDE.md` („Engine schreibt über `begin_transaction`“ → `submit_commit`). | `tools/docs_consistency.py` rot, solange Stand und HEAD abweichen | `docs_consistency.py` grün |
| P0.4 | Registereintrag **`D-151`**: `store_format = 7`, Begründung, Wirkung auf SPEC §5.1 und §6.3. Weitere Einträge für Entscheidungen aus RF-2, RF-3, RF-5, RF-7. IDs fortlaufend ab `D-151`. | — | Eintrag beschlossen, SPEC angepasst |
| P0.5 | Rot-Tests in `v3e_red.rs` prüfen: `vectors_survive_close_reopen`, `st36_lost_update_rejected`, `delete_document_removes_every_chunk_across_restart`, `get_and_explain_hidden_doc_is_not_found`, `bm25_scores_independent_of_hidden_docs`, `erase_and_recall_and_reembed_e2e`. Jeder muss aus dem genannten Grund rot sein. | — | Rotgründe im PR-Bericht |
| P0.6 | **RP-0** (Messbericht) einführen. | `reduction_report.sh` rot ohne Baseline-Datei | Basiswerte aus Kap. 3.3 festgehalten |
| P0.7 | `mcp` und `cli` in `default-members` zurückholen, wenn `cargo test -p contextra-mcp -p contextra-cli --locked` grün ist (`FA-01`). Bis zur Portierung auf `CollectionHandle` (`F0.2`, `F1.8`) können Teile fehlen; dann bleibt der Eintrag im Inventar mit Befund. | Testlauf | `default-members` gemäß Ergebnis |

**Fertig, wenn:** Baseline dokumentiert, Triage-Liste eingecheckt, `integration` baut, `docs_consistency.py` grün.

### Phase P1: Commit-Pfad (WP `V3E`, kritischer Pfad)

**Ziel.** Jede Dokumentoperation läuft über genau einen `submit_commit`. Der Altpfad der Engine ist nicht erreichbar, die Tests der Klassen C und T (Anhang C) laufen gegen die neue API.

#### P1.1 Manifest-Slot-Auflösung (G-1, AP-1)

**Problem [D].** SPEC §6.9 Schritt 1 verbietet Slot-Vergabe im Vorbereitungsschritt. Die Engine muss aber `chunk_slots` ins Manifest schreiben, bevor der Aktor Slots vergibt. Das Manifest liegt in `StagedOp::PutManifest` als fertige Bytes vor.

**Entscheidung (RF-3), Empfehlung Option A:**

```rust
/// Verweis auf einen Slot im Manifest, aufgelöst vom Aktor vor dem Schreiben.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChunkSlotRef {
    /// Wiederverwendeter Slot aus der Vorversion (D-88).
    Existing(ChunkSlot),
    /// Index in die `PutChunk` desselben Batches; der Aktor setzt den vergebenen Slot ein.
    New(u32),
}
```

Der Aktor löst `New(i)` gegen die vergebenen Slots auf, **bevor** er den Frame schreibt, und prüft, dass jedes `New(i)` auf ein `PutChunk` desselben Batches zeigt, sonst `Rejected(InvalidInput)`. Option B (Engine reserviert Slots) widerspricht SPEC §6.9.

**Test zuerst:** `manifest_slots_match_receipt`, `manifest_with_dangling_new_ref_is_rejected`. **Fertig, wenn:** WAL enthält nur aufgelöste Manifeste; `store_format` bleibt wie RF-1 entschieden. **Größe:** M.

#### P1.2 Commit-Schicht der Engine (AP-2)

**Ist [C]:** `engine/src/commit/{mod 84, prepare 255}.rs`; `submit_commit` in `collection/mod.rs` (4×), `engine.rs`, `commit/mod.rs`. **Prüfen:** Läuft jede Operation (`insert`, `upsert`, `delete`, `erase`, Bulk) über `commit/`, und gibt es keine zweite Schreibfunktion?

```rust
pub struct DocumentWrite {
    pub collection: CollectionName,
    pub doc_key: DocKey,                 // ≤ 256 Byte UTF-8
    pub chunks: Vec<IngestChunk>,
    pub source: ManifestSource,
    pub acl_labels: BTreeSet<Box<str>>,  // ≤ 32
    pub expected_version: ExpectedVersion,
}
pub enum ExpectedVersion { Any, Absent, Exactly(u64) }
pub enum WriteOutcome {
    Committed { seq: CommitSeq, version: u64 },
    Unchanged { version: u64 },          // UpsertPlan::NoOp, kein Commit
}
```

Abbildung `CommitOutcome → Result` (`D-89`): `Committed` → `Ok`; `Rejected(e)` → `Err(e)` (inklusive `Conflict`, `Overloaded`, `ReadOnlyDegraded`); `DurabilityOutcomeUnknown` → `Err(DurabilityOutcomeUnknown)`, der Zustand ist danach per `get` unter neuem Pin abfragbar. `ExpectedVersion::Any` liest die aktuelle Version unter Pin; ein FCW-Konflikt wird gemeldet, nicht wiederholt (`ST-36`).

**Test zuerst:** `st36_lost_update_rejected`, `delete_document_removes_every_chunk_across_restart`, Property „Atomarität je Dokument gegen Crash“ (Klasse C, Anhang C). **Größe:** L.

#### P1.3 Applier vollständig (AP-3)

**Ist [C]:** `EngineApplier` mit `apply_batch` und `freeze_at`, `VisTable` (`pages: Box<[OnceLock<Box<VisPage>>; 1024]>`, 4 096 Slots je Page), `cutover_tests.rs`. Regeln je Op: `PutRecord` → `ins_seq`, Text-Tail, Filter-Bitmaps; `PutVector` → Vektor-Tail, `has_vector`; `Retire` → `ret_seq`, **`retired_slots += 1` für den Compaction-Auslöser** (`D-95`); `PutManifest` → ACL- und Taint-Bits, SUPERSEDES-Index; `KvDelete` auf `dm:` → Manifest-Spiegel entfernen; kein I/O.

**Zusatz aus dem Build [B]:** `retired_ratio` (`pub(crate)`) ist unbenutzt, der Compaction-Auslöser nach `D-95` ist also nicht verdrahtet. Entweder verdrahten (Test `compaction_triggers_at_retired_ratio`) oder `D-95` im Register zurückstellen. **Nicht** still löschen.

**Test zuerst:** `vectors_survive_close_reopen` (ST-02), `replay_is_idempotent`, `apply_gap_is_invariant_violation`, Loom L-ENG-1, `live_state_equals_replay_state`.

#### P1.4 Rückbau des Engine-Altpfads (AP-4)

**Ist [B][C]:** `transaction/` fehlt; `begin_transaction` hat keine Definition. Offen sind nur die Tests (Klasse T, Anhang C).

1. Die fünf Dateien der Klasse T werden **nicht mechanisch übersetzt**, sondern auf Verhalten abgebildet: `snapshot_isolation_fcw` → `st36_lost_update_rejected` (existiert in `v3e_red.rs`, nur ergänzen); `tx_fault_injection` → `T-OUT-1…4`; `multi_index_transaction` → I-5 (Atomarität über Signale, Crash-Matrix); `tx_recovery_and_erasure` → Neustart nach `erase` (P4, `deletion_e2e`); `invariant_isolation` → Snapshot-Pin über `QueryScope`.
2. Datei streichen, sobald ihr Verhalten nachweislich von einem Nachfolgetest abgedeckt ist (Eintrag in `ENGINE_TEST_PORTIERUNG` entfernen, Fehlerinventar nennt den Nachfolger).

#### P1.5 Gate V3E abnehmen

- `delete_document_removes_every_chunk_across_restart`, `T-OUT-1…4`, `one_fsync_per_document` (Zähler über `CrashVfs`), `E2E-1` mit `search`.
- Klassen C und T aus Anhang C portiert und grün.
- `v3e_red.rs` vollständig grün, keine `#[ignore]` ohne Verweis auf ein Arbeitspaket.
- `document_lifecycle` kompiliert und ist grün.

---

### Phase P2: Sichten und Abruf (WP `V1`)

**Ziel.** Alle Signale nutzen denselben `QueryScope`. Vektor und Text laufen parallel. Der Snapshot-Pin hat eine Frist. Eingabegrenzen sind erzwungen.

| Schritt | Ist [C] | Soll | Test zuerst | Gate |
| --- | --- | --- | --- | --- |
| P2.1 `QueryScope` | `search/scope.rs` (167) | einmal je Anfrage, alle Signale über `&QueryScope` (Zeigergleichheit) | `signals_share_one_scope` | grün |
| P2.2 Parallelität | `signals.rs` (245) nutzt `rayon::join` | keine geteilten Mutable-Zustände | Stresstest ≥ 50 Läufe | Hybrid-Gate |
| P2.3 Vektor-Signal | linearer Scan über `vec_tail` | `allowed ∩ has_vector`, `HNSW([0,covered)) ∪ Flat([covered,next))` (HNSW erst P8.4) | `vector_signal_respects_seq` (A-01) | B-8 |
| P2.4 `TxBuffer`-Gate (RF-2) | nicht vorhanden | Arch-Test: Typname `TxBuffer` mit Wortgrenze nur in `contextra-store`; `VectorTxBuffer` → `VectorStaging` umbenannt | Arch-Test (rot, solange die Umbenennung fehlt) | Rot-Probe R-12 |
| P2.5 Text-Signal (G-3) | eigenes BM25 über `text_tail` | `search(&TextQuery, &allowed)`, Statistik über `allowed` (`D-100`) | Property: Scores unabhängig von unzugänglichen Dokumenten | Property-Test |
| P2.6 Pin-Frist | `SnapshotGuard` mit `max_pin_age` | Wartungstakt 1 s widerruft, Zugriff → `SnapshotExpired` | `pin_expiry_mock_clock` | I-11 |
| P2.7 Fusion | `search/fusion.rs` (160) | eine RRF-Konstante, `select_nth_unstable` für Top-k | RRF-Bench 2×10k | ≤ 600 µs |
| P2.8 Eingabegrenzen (**RP-5**) | `k` unbegrenzt, `candidate_k * 2` ungeprüft | `MAX_QUERY_K`, `checked`/`saturating` auf allen Eingangspfaden (`search`, `recall`, MCP) | `search_with_huge_k_is_rejected_not_panicking` (Proptest über `k ∈ [0, usize::MAX]`) | I-25 |
| P2.9 Ports-Altlast (G-2) | `VectorIndex`/`TextIndex` async | keine neuen Nutzer; Ersatz in P8.1 | Arch-Gate „keine neuen Nutzer alter Traits“ | — |

**Fertig, wenn:** Messwerte E-V1…E-V3 dokumentiert, Hybrid-Gate grün, `A-01` und `P-17` geschlossen.

---

### Phase P3: Segmente und verschmolzener Flush (WP `V4`)

**Ziel.** Flush schreibt Delta, Kaltstart liest Segmente, Kette bleibt beschränkt.

**Ist laut Store-PLAN §15 [D], nicht erneut verifiziert:** `WPS-02` (Format im Code, Golden und Fuzz offen), `WPS-03` (`restore(&FrozenViews)`, mmap-Weitergabe offen), `WPS-04` (Delta-Flush und `freeze_delta`), `WPS-05` (GC per Mengendifferenz).

| Schritt | Inhalt | Test zuerst | Gate |
| --- | --- | --- | --- |
| P3.1 | Golden-Fixtures `tests/fixtures/golden/csg2_*` (Klartext und AEAD) mit `CHECKSUMS.blake3`, Fuzz-Target `fuzz_csg2_decode` ≥ 10 Min. ohne Panic. **Rückfrage zum `CSG2`-Layout vor jeder Änderung (Store-Übergabe Q3).** | Golden-Roundtrip | Fuzz baut und läuft |
| P3.2 | Zero-copy-Lesepfad (`SealedMap`/`Bytes::from_owner`) in unverschlüsselten Stores (`D-42`); verschlüsselte lesen in Heap-Puffer. | `T-SEG-1 reopen_restores_views_from_segments` | Kaltstart-Gate B-7 |
| P3.3 | Open-Pfad ohne `scan_prefix`. | Arch-Zähler | grün |
| P3.4 | Kettenlänge ≤ 8, Merge-Faktor 4 (Startwerte). | `T-FLUSH-2` | Messung E-ST1 |
| P3.5 | Flush-Kosten proportional zum Delta. | `T-FLUSH-1` (100k Bestand, 100 Neuzugänge: Bytes ≤ 10 × Delta) | Gate |
| P3.6 | Crash-Matrix Flush: nach Segmenten vor Manifest; nach Manifest vor `sync_dir`. | `CrashVfs` je Punkt | grün |
| P3.7 | Verschlüsselungsumfang abgeleiteter Dateien (RF-9). | `T-ENC-1` (keine Klartextterme) | grün |

**Fertig, wenn:** `T-SEG-1…3`, `T-FLUSH-*`, `T-13` (Neustart-Äquivalenz, 200 Anfragen bitgleich nach `kill -9`) grün. **Die Crash-Matrix aus P3.6 ist Vorbedingung für RP-7, RP-8 und RP-10.**

---

### Phase P4: Löschkern über Segmente (WP `F1.2`)

| Schritt | Inhalt | Test zuerst |
| --- | --- | --- |
| P4.1 | Purge-Phase 4 „G3-Neuschreiben“ (`erasure/purge_segments.rs`): Slots mit Nutzdaten im Scope neu kodieren, Vektor: Nullzeile, Text: keine Postings | `T-ERASE-SEG-1` |
| P4.2 | Crash-Matrix G3 (`tests/core/wps_erase_segments.rs`) | grün |
| P4.3 | Leases (`W-90`): `Pending { blocker: Lease }` | Test |
| P4.4 | Scanner-Nachweis für Segmente, Positivkontrolle je Segmentart (`D-102`) | `T-SCAN-1` |
| P4.5 | `T-GATE-1 gated_slot_has_no_payload_in_segment` | Canary-Vektor im Rohbytescan nicht auffindbar |
| P4.6 | `erase_rewrite_window` (5 s, `D-99`), Messung `F3.6` | Messung |
| P4.7 | E2E `deletion_e2e` 3× stabil | `tests/e2e` |

**Fertig, wenn:** `T-SCAN-1`, `T-GATE-1`, `deletion_e2e` (3×) grün, `Sealed` erst nach Nachweis.

---

### Phase P5: WAL-Hot-Path und Replay (WPS-07, WPS-08; WP `F3.2`)

| Schritt | Soll | Gate |
| --- | --- | --- |
| P5.1 WAL-Hot-Path | Handle je Batch, `spawn_blocking` für Write und `fsync` in einem Aufruf, `bytes::Bytes` durchgängig. **Nutzt die `sys`-Primitive aus RP-8, sobald RP-8 Schritt 8.4 erreicht ist.** | `strace -c` ≤ 1 `fsync` je Batch |
| P5.2 Replay-Budget | `ReplayBudgetExceeded { needed, limit }` statt `warn!` (E-4); Flushschwelle `min(write_share, Budget/2)`, Untergrenze 64 KiB | `T-REPLAY-RSS-1` < 64 MiB bei 256 MiB WAL (nachmessen) |
| P5.3 Replay-Apply | `WalApplyFailed { seq }`, fail-stop | Test |

`ReplayBudgetExceeded` steht am Ende der Fehler-Enum (R-6); `size_of ≤ 24` ist zu prüfen.

---

### Phase P6: Schlüsselhülle (WPS-09; WP `F1.6`)

| Schritt | Ist [D] | Soll | Gate |
| --- | --- | --- | --- |
| P6.1 | `keys.hdr` einzige Schlüsselquelle (Teil A erledigt) | `SALT`/`KDF` entfernt | `T-ENC-2` |
| P6.2 | `sealed_blob.rs` (`CSB1`), `actor_state`, `time_index` AEAD (Teil B erledigt) | `.csg` ebenso (P3.7) | `T-ENC-1` |
| P6.3 | Argon2id-Messung offen | ≤ 1 s auf R1, sonst m = 32 MiB | Messung |
| P6.4 | `SecretString`, `serde(skip)` | keine `String`-Passphrasen (`AU-S02`) | Typliste R-2 |

---

### Phase P7: Rückbau und API-Fläche (WP `V3R`, `F1.8`, `F1.5`)

| Schritt | Inhalt | Test zuerst | Gate |
| --- | --- | --- | --- |
| P7.1 Store-API | 478 `pub fn` auf ≤ 250 (WPS-13). **Läuft nach RP-9 und RP-10** (Kapitel 8). Nutzung nur durch `engine` und Tests. | Zähltest mit Schwelle 250 (rot) | Zähltest grün |
| P7.2 Engine-API | AP-10: `Engine::open`, `CollectionHandle::{insert, upsert, delete, get, search, recall, erase, explain}`, Rest `pub(crate)`. Heute 58, Obergrenze 150. | Zähltest | grün |
| P7.3 Engine-Reste (AP-9) | Feature-Namen in `Cargo.toml` (`entity-extraction`, `auto-extraction-opt-out` fehlen dort bereits; sie stehen noch in Tests und werden mit Klasse L entfernt) | `tests/arch`-Entfernungsliste | Feature-Liste leer |
| P7.4 `vector`-Rückbau (`F3.4`) | `partial_rebuild.rs`, `compat/` | Arch-Test | grün |
| P7.5 `checkpoint` (`F1.5`, `D-137`) | Hardlinks entfernen, Kopie über `sys` (RP-8, Schritt 8.6) | Restore-Crash-Test (Kill während Restore ⇒ altes oder neues Verzeichnis, nie Mischung) | grün |
| P7.6 Abhängigkeiten (R-7) | `bincode` in `types`/`text`/`graph`, `sha2`, `docid-128` entfernen | `cargo deny check` mit `ignore = []` | grün |
| P7.7 Fassade (`D-141`) | ≤ 20 `pub fn` auf `Contextra`, Verwaltung über `admin()` (heute 14 `pub fn`) | Zähltest | grün |

---

### Phase P8: Synchrone Ports, optionaler Graph, Anschluss der Indexe

| Schritt | Inhalt | Test zuerst | Gate |
| --- | --- | --- | --- |
| P8.1 Index-Traits synchron (`D-72`, G-2) | `VectorIndex`, `TextIndex`, `GraphIndex` ohne `async`; `async` nur an Netz-I/O (`EmbeddingProvider`, `Reranker`) | Arch-Test: kein `block_on`, kein `tokio` in Ring 0 | grün |
| P8.2 Graph optional (`D-134`) | `contextra-graph` aus `default-members` (RF-4); Kante in `engine` nur hinter Feature `graph` (Default aus; `engine/src` hat heute keine Referenz) | Build ohne Feature | beide Builds grün |
| P8.3 Graph-Rückbau (`D-134`) | `community/`, `percolation`, `path_rag`, `hyperedge`, `cascade` entfernen | `tests/arch` | grün |
| **P8.4 Anschluss HNSW und invertierter Index** | Die Engine nimmt `contextra-vector` und `contextra-text` wieder als `[dependencies]` auf. Ein Hintergrundjob führt den HNSW aus `FrozenViews` nach (`covered`-Zähler). Text läuft über den invertierten Index mit Statistik über `allowed`. Der Index führt **keine** eigenen Tombstones (I-7; heute verletzt: `text/inverted/index_struct.rs`). | `hnsw_catches_up_without_blocking_commit` (I-19), `restore_serves_flat_until_hnsw_ready` (I-20), Differenzialtest HNSW∪Flat gegen reinen Flat-Scan | Insert-p99 ≤ 1,5×, Flat- und Hybrid-Bench |

**Rückfrage RF-4** vor P8.2. P8.4 hängt von `F2.4` (Text-Umbau) und `F3.4` (Vektor-Rückbau) ab und ist der größte offene Block der Verschmelzung. Er braucht ein eigenes Teil-PLAN im Engine-`PLAN.md` (AP-6 bis AP-8).

---

### Phase P9: Messung und Abnahme (WP `F4.1`, `F4.2`, `F2.5`)

- **Eval-Suite:** `contextra eval` mit Goldsets (`D-121`): Unternehmenskorpus mit 450 Fragen (mindestens 20 % ohne Antwort, mindestens 25 000 Chunks), Repo-Korpus mit mindestens 60 Fragen.
- **Freigabe:** Δ nDCG@10 ≥ −0,02 und Δ Recall@10 ≥ −0,02 (einseitiger gepaarter t-Test, α = 0,05), p95 ≤ +20 %. Unter 450 Fragen ist das Ergebnis `INVALID`.
- **Messlauf R1:** alle Werte aus SPEC §10.6 per Experiment, mit Messart im Register.
- **E2E-Abnahme:** `E2E-0` bis `E2E-3` gegen das Release-Binary ohne Testfeatures auf Linux, macOS, Windows (`W-89`).
- **Reduktionsabnahme:** `reduction_report.sh` zeigt gegenüber der Baseline die in Kapitel 7 zugesagten Rückgänge.
- **Pilot:** nach `F2.5` mit echten Daten (`D-76`).

---

## 7. Reduktionspakete (RP)

Jedes Paket ändert **kein Plattenformat** (I-21) und folgt dem Ablauf aus 1.2. „Ersparnis“ trennt **M** (gemessen am HEAD) und **S** (geschätzt, ungeprüft).

### RP-0 Messbericht

**Inhalt:** `tools/cc/reduction_report.sh` schreibt `evidence/reduction/<Datum>.txt` mit: Zeilen je Crate (`src`, `tests`), `pub fn` je Crate, Anzahl Pakete in `Cargo.lock`, Anzahl `SYNC_AUSNAHMEN`, Anzahl `impl StorageEngine for` außerhalb `store` und `testkit`, Anzahl verwaister `.rs`-Dateien, Länge der Liste `ENGINE_TEST_PORTIERUNG`. Die Basisdatei steht in `tools/reduction_baseline.txt` (nicht in den geschützten Benchmark-Baselines). **Gate:** Der Lauf ist rot, wenn ein Wert über der Basisdatei liegt (Ratsche). **Größe:** S.

### RP-1 Ungenutzte Abhängigkeiten

**Beleg [B]:** Lint `unused_crate_dependencies` (lib, bins), gegengeprüft per `grep`.

| Crate | Abhängigkeit | Aktion |
| --- | --- | --- |
| `contextra-engine` | `contextra-checkpoint`, `tracing` | entfernen (kein Treffer im `src`) |
| `contextra-engine` | `contextra-text`, `contextra-vector` | nach `[dev-dependencies]`; als `[dependencies]` zurück mit P8.4 |
| `contextra-types` | `bytes` | entfernen (Lint; `grep` zeigt nur Namenstreffer) |
| `contextra-ports` | `ahash` | entfernen |
| `contextra-simd` | `bytemuck` | entfernen |
| `contextra-text` | `bytes`, `tracing` | entfernen (`bytes` zuvor auf Test-Nutzung prüfen, dann `[dev-dependencies]`) |
| `contextra-checkpoint` | `bytes` | nach `[dev-dependencies]` |
| `contextra-vector` | `rand` | nach `[dev-dependencies]` |
| `contextra-infer-http` | `futures`, `regex` | entfernen |
| `contextra-graph` | `serde_json` | entfernen, **nach** Bestätigung durch den Lint (`grep` ohne Treffer, Lint-Ausgabe lag abgeschnitten vor) |
| `contextra` (Fassade) | `contextra-ports` | entfernen nach `cargo check -p contextra --lib` allein (Lib+Bin-Fehlalarm des Lints beachten) |
| `contextra-mcp`, `contextra-cli` | `tracing_subscriber` | prüfen, ob nur das Binary es braucht |
| `benchmarks/contextra-bench` | nahezu alle | RF-8 |

**Vorgehen:** (1) `tools/cc/unused_deps.sh` einführen: `RUSTFLAGS=-D unused_crate_dependencies cargo check --lib` je Crate mit nur einem Target; Crates mit Lib und Bin werden je Target geprüft. Rot, solange die Liste nicht leer ist. (2) Je Crate eine Änderung am `Cargo.toml`, danach `cargo check --workspace --lib --bins --locked` und für jedes Crate mit baubaren Tests `cargo check -p <crate> --tests --locked`. Verifikation mit `--all-targets` ist für `engine` erst nach P0.2 möglich. (3) `Cargo.lock` mit `--locked` prüfen; `cargo deny check` darf nicht schlechter werden.
**Ersparnis:** 0 Zeilen; Cargo-Lock-Einträge und Build-Zeit (S, in RP-0 gemessen). **Risiko:** niedrig; Feature-gebundene Nutzung (`cfg`) kann der Lint übersehen. **Größe:** S je Crate-Gruppe.

### RP-2 Verwaiste Dateien

**Beleg [C]:** `checkpoint/src/guard/tests.rs` (300), `meta/tests.rs` (97), `orphan/tests.rs` (134) sind in keinem Modulbaum (`guard.rs`, `meta.rs`, `orphan.rs` haben Inline-`mod tests`); `infer-http/src/xml_escape.rs` (19) fehlt in `lib.rs`.
**Vorgehen:** (1) `tools/check_orphan_rs.py` (I-24): versteht `mod x;`, `x/mod.rs`, `#[path]`, `[[test]]`, `[[bench]]`, `[[example]]`, `build.rs`, `include!`; Fuzz-Ordner sind eigene Workspaces. Rot, solange Waisen existieren. (2) Je Datei die Testnamen mit dem Inline-Modul vergleichen; was fehlt, wird in das Inline-Modul verschoben und läuft dort. Dann Datei löschen. (3) `xml_escape.rs` gegen `client::xml_escape` vergleichen, bei Gleichheit löschen. (4) Kandidaten [A], die das Skript bestätigen oder verwerfen muss: `ingest/tests/ole_support/mod.rs` (293), `text/tests/support/fast_ram_storage.rs` (125).
**Ersparnis:** 550 (M) bis 968 (M+A). **Risiko:** gering, aber verlorene Testfälle sind möglich, deshalb Schritt 2. **Größe:** S.

### RP-3 `engine/src/filter.rs` und `MetadataFilter`

**Beleg [C]:** 429 Zeilen, `pub mod filter` in `lib.rs`, einziger Nutzer ist `tests/filter_metadata_eval.rs` (128). `types/filter.rs:17` erwähnt eine Konvertierung des Legacy-Typs.
**Vorgehen:** (1) Fälle in `filter_metadata_eval.rs` mit `types/tests/filter_expressions_suite.rs` vergleichen; fehlende Fälle nach `types` übernehmen (Test zuerst). (2) `pub mod filter`, Datei und Testdatei entfernen. (3) Kommentar in `types/filter.rs` korrigieren; Engine-PLAN und API-Doku nachziehen. Der `SearchQuery`-Filter läuft über `FilterExpr`.
**Ersparnis:** 429 + 128 = **557 (M)**. **Risiko:** gering (`pub`-Bruch, aber kein Nutzer im Workspace; Engine ist vor 1.0). **Größe:** S.

### RP-4 Sichtbarkeit verengen und toten Code löschen

**Problem [C][A]:** `store` setzt `deny(dead_code)`, aber die Module sind `pub`; der Lint greift nicht. Eine Heuristik per Namenssuche (Anhang) nennt 312 Symbole nur mit Definition und Testnutzung, davon 88 ohne jede Referenz. Die Liste ist **Kandidatenliste, kein Löschbefehl**.
**Methode (Compiler statt Heuristik):** je Crate die `pub mod` in `lib.rs` auf `pub(crate)` stellen, wo kein Crate außerhalb sie nutzt; `cargo check --workspace --all-targets --keep-going` zeigt die Brüche; `rustc` meldet danach exakte `dead_code`-Warnungen. Tests in `tests/`, die interne Pfade brauchen, wandern als Inline-Test (`#[cfg(test)]`) ins Crate. **Ein Test-Feature im Release-Baum ist verboten (I-16).**
**Entscheidung je Symbol**, Tabelle im PR: löschen · `#[cfg(test)]` (nur Tests nutzen es) · **verdrahten** (fehlende Anbindung, etwa `retired_ratio`, `unblock_slots`, `recover_and_clean`, `validate_filter_expr_bounds`) · behalten (öffentliche API, begründet, etwa `with_erase_enabled`).
**Reihenfolge:** `store` (zuerst, Anhang nennt ca. 40: `io_budget::StoreIoBudget`, `wal/mfw5.rs::{inspect_wal_dir, repair_wal_dir}`, `segments`-Konstanten, `retain_key_versions`, `vis_table`-Snapshot-Kodierung ohne `ret_to_wire`/`ins_from_wire`), dann `types`, `engine`, `sys`, `checkpoint`. **`vector` und `text`:** Sichtbarkeit verengen ja, Symbole löschen **nicht** vor P8.4, weil `search_core`, `commit_core`, `open_segment`, `flush_segment`, `resolve_tombstones` für den Anschluss gebraucht werden könnten.
**Prüfliste weiterer Funde [A]:** `parse_manifest_key` verwirft kaputte Schlüssel still (I-13, typisierter Fehler statt `None`/`.ok()`); `let _ = x;` als Platzhalter in `lsm/actor.rs` (Zeilen 916, 1543, 1721); `catch_unwind` in `metrics_names.rs` (an die `MetricsSink`-Grenze); `memtable.rs:475` und `budget.rs:128-171` (`let _ =`).
**Gate:** Liste der `pub`-Module des Stores in `tests/arch` (`STORE_PUBLIC_MODULES`, nur sinkend, I-22).
**Ersparnis:** 0,7k sicher (88 Symbole ohne Referenz, S) bis 2,6k (S). **Risiko:** niedrig bis mittel (API-Fläche). **Größe:** je Crate M. **Einordnung:** nach P3, weil `store` bis dahin aktiv umgebaut wird (Merge-Konflikte), und vor P7.1.

### RP-5 Eingabegrenzen und Panic-Pfade

**Beleg [C]:** `collection/mod.rs:286` setzt `candidate_k = k.saturating_mul(4).max(50)`; `signals.rs:82` rechnet `(candidate_k * 2) as u64`. Bei `k > usize::MAX / 8` ist `candidate_k` `usize::MAX`, die Multiplikation läuft in `overflow-checks = true` in einen Panic. Eine Grenze für `k` fehlt in der Engine.
**Vorgehen:** `MAX_QUERY_K` (RF-8) als Konstante an `SearchQuery`; `SearchQuery::validate()` liefert `Err(InvalidInput)`; Kapazitätshinweise per `saturating_mul` und `min(searchable.len())`; `recall` prüft `opts.candidate_k`; MCP und `contextra`-Fassade reichen `k` nicht ungeprüft durch.
**Test zuerst:** Proptest `search_with_huge_k_is_rejected_not_panicking` (Debug-Profil: heute rot durch Panic). **Gate:** Clippy `arithmetic_side_effects` auf `engine/src/search` und `engine/src/commit` als Fehler (I-25).
**Ersparnis:** keine (Fehlerbehebung). **Risiko:** gering. **Größe:** S. **Einordnung:** P2.8, vorgezogen nach P0.

### RP-6 Speicher-Attrappen auf `testkit` zusammenführen

**Beleg [C]:** 48 `impl StorageEngine for` in 45 Dateien, davon nur zwei in Produktionscode mit Gewicht (`store/src/tenant_codec.rs`, `store/src/lsm/ops.rs`) und `store/src/engine/memory_only.rs` (Rolle zu klären: Produktfunktion oder Attrappe?). Mindestens 17 Mock-Strukturen mit Namen wie `MockStorage`, `FaultMockStorage`, `TrackingMockStorage`, `MVCCMockStorage`, `VersionedMockStorage`, `MockPersistentStorage` in `checkpoint` (13), `text` (8), `engine`, `graph`. Einzige zentrale Implementierung: `testkit/src/in_memory_store.rs`. Die Zeilen- und Dublettenzahl (6 232 / 790) ist [A].
**Vorgehen:** (1) Konformanzsuite ist `testkit/src/contract/conformance.rs` (der Anhang nennt einen anderen Pfad); prüfen, ob sie `get_at_seq`, `multi_get_at`, `scan` und Fehlersemantik abdeckt, Lücken schließen. (2) `testkit` bekommt Wrapper `FaultStorage<S>` (Fehler beim n-ten Aufruf), `CountingStorage<S>` (Aufrufzähler), `VersionedStorage` falls `InMemoryStorageEngine` keine Versionssicht hat. (3) Pro Crate zwei Commits: **(a)** migrierte Tests laufen gegen alte und neue Attrappe (Gleichwertigkeitsbeweis), **(b)** alte Attrappe löschen. Reihenfolge: `checkpoint`, `engine` (nur die nach P0.2 verbleibenden), `graph`, danach `text`. (4) `text`-Tests der Klasse „Tombstone“ (`tombstone_update`, `tombstone_read_your_writes`, `docid_128_tombstone_resolution`, `index_purge_proptests`) prüfen eigene Index-Tombstones (I-7) und werden **nicht migriert**, sondern mit dem Index-Umbau (`F2.4`, P8.4) ersetzt. `text` migriert deshalb erst danach (RP-6b). (5) Dev-Kanten `text → testkit` und `graph → testkit` sind neu; ob `tests/arch` und `capabilities.toml` sie zulassen, ist zu prüfen (RF-7).
**Gate:** `MOCK_STORAGE_AUSNAHMEN` in `tests/arch` (Dateiliste, nur sinkend, I-22).
**Ersparnis:** 790 exakte Dubletten (A), realistisch 1,5 bis 3k Zeilen Testcode (S). **Risiko:** mittel (Mocks mit Fehlerinjektion tragen Semantik). **Größe:** M je Crate.

### RP-7 Gemeinsamer Binär-Codec

**Beleg [C]:** fünf Leser: `erasure/journal.rs::ByteReader`, `wal/mfw5.rs::PayloadCursor`, `record.rs::Cursor`, `lsm/catalog_state.rs::Reader`, `graph/src/codec.rs::Reader`. Dazu handgeschriebene Schreib-Helfer und mehrfach das Muster `body ‖ crc32`.
**Ziel-API in `contextra-types` (Ring 0, ohne `unsafe`, ohne `tokio`):**

```rust
/// Kleines Fehlersignal; jede Crate bildet es per `map_err` auf den eigenen Fehler ab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodecFault { Truncated { need: usize, have: usize }, CrcMismatch, Overflow }

pub struct ByteReader<'a> { /* Slice + Position, nur `get(..)`, kein `[]` */ }
impl<'a> ByteReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self;
    pub fn u8(&mut self) -> Result<u8, CodecFault>;
    pub fn u16_le(&mut self) -> Result<u16, CodecFault>;
    pub fn u32_le(&mut self) -> Result<u32, CodecFault>;
    pub fn u64_le(&mut self) -> Result<u64, CodecFault>;
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], CodecFault>;
    pub fn str_u16(&mut self) -> Result<&'a str, CodecFault>;   // Längenpräfix u16
    pub fn bytes_u32(&mut self) -> Result<&'a [u8], CodecFault>; // Längenpräfix u32
    pub fn remaining(&self) -> usize;
}
pub struct ByteWriter { /* Vec<u8> */ }   // Gegenstücke, `str_u16` prüft die Länge
pub fn seal_crc(body: &[u8]) -> Vec<u8>;                         // body ‖ crc32
pub fn open_crc(framed: &[u8]) -> Result<&[u8], CodecFault>;
```

Die Fehlertypen `ContextraError`, `ErasureError` und `CodecError` bleiben unverändert (R-6: `size_of ≤ 24`).
**Vorgehen:** (1) **Golden-Fixtures zuerst**, erzeugt mit dem *alten* Code, für `MFW5`-Frames (alle Op-Arten), Journal-Frames (`encode_frame`-Varianten, Layer-, Exception-, Scope-Codecs), `CatalogState`, `record` (Chunk, Manifest), Graph-Codec; je Format Leer-, Maximal- und mindestens ein abgeschnittener Fall mit erwartetem Fehler. (2) Fuzz-Target `fuzz_byte_reader`. (3) Reihenfolge der Umstellung: `catalog_state`, `record`, `graph/codec`, `journal`, **zuletzt `mfw5`** (Hot-Path; Bench `T-WAL-1` vorher und nachher, Abweichung ≤ 3 %, Startwert ohne Messung). (4) Alte Leser und Schreib-Helfer (`write_str_u16`, `write_bytes_u32`, `put_str`) in den umgestellten Modulen löschen. Die 360 `*_le_bytes`-Stellen im Store werden **nur** in umgestellten Modulen ersetzt. (5) CRC-Muster in `segments.rs`, `erasure/pending.rs`, `manifest/core.rs`, `catalog_state.rs` auf `seal_crc`/`open_crc`; `csg2.rs` ist zu prüfen [A].
**Gate:** Golden-Roundtrip je Format; Arch-Regel „keine neue Struktur `*Reader`/`*Cursor` über Bytes außerhalb `types`“ (heuristisch).
**Ersparnis:** 250 bis 450 Zeilen (S; der Anhang korrigiert selbst von 400–700 auf diese Spanne). Der Hauptnutzen ist einheitliche Bounds-Prüfung. **Risiko:** niedrig bis mittel. **Größe:** M je Format. **Einordnung:** nach P5, Vorbedingung P3.6.

### RP-8 Eine Durable-Write-Implementierung

**Beleg [C]:** Atomares Schreiben und `fsync` existieren in: `sys/durability.rs::write_atomic` (611 Zeilen Datei), `sys/durable.rs::{AtomicFileWriter, write_atomic_bytes}` (719 Zeilen Datei, mit `FsOps`-Seam, `DurableError`, `CommitReceipt`), `vector/persistence/durable` (eigener `AtomicFileWriter`, `DurabilityState`, `sweep_stale_tmp`), `store/io_seam/real_fs.rs::write_atomic_with` (mit Modus `private`, 0600), `store/io_seam.rs::copy_durable_blocking`, `manifest/rollover.rs`, `sstable/builder.rs`, `checkpoint/hardlink_cloner.rs` und `RealFs::sync_dir`. `tests/arch` führt dafür 12 `SYNC_AUSNAHMEN`.
**Korrektur an der Reduktionsanalyse:** Die vier `sys`-Elemente ohne Aufrufer außerhalb `sys` (`durable_flush_file`, `write_all_durable`, `DurableFile`, `atomic_rename_durable`) sind **die Bausteine, die R-4 für den Store vorsieht**. Sie sind ungenutzt, weil der Store noch nicht umgezogen ist. Sie werden **übernommen, nicht gelöscht**. Gelöscht wird nur, was nach der Umstellung übrig bleibt.
**Zielzustand:** Eine Implementierung in `sys` (Basis `durable.rs`, weil sie Seam, Vergiftung und Quittung hat; Entscheidung RF-7). `Vfs`/`RealFs` bleiben die **Test-Naht** (`CrashVfs`, `FaultVfs`) und rufen `sys` auf. `RealFs::sync_dir` ruft `sys::sync_dir` (B-9). Der Modus `private` und das Namensschema der Temp-Dateien (`MANIFEST.new.<pid>.<rand>`) werden Optionen der `sys`-Funktion.
**Schritte:**
- 8.0 Aufrufer von `durability::*` und `durable::*` außerhalb `sys` zählen, im PR festhalten.
- 8.1 Optionen `AtomicWriteOptions { private, tmp_scheme }` in `sys` (Test zuerst: Modusbits 0600 auf Unix, Namensschema, Aufräumen alter Temp-Dateien).
- 8.2 `RealFs::write_atomic[_private]` und `copy_durable_blocking` delegieren an `sys`.
- 8.3 `RealFs::sync_dir` → `sys::sync_dir`. Test: Verzeichnis fehlt ⇒ `NotFound` bleibt. Windows-Test erst mit Windows-Runner (`F0.5`); bis dahin ist B-9 offen und im Inventar vermerkt.
- 8.4 Pfade der `SYNC_AUSNAHMEN` einzeln umstellen, je Eintrag ein PR: `sstable/builder.rs`, `manifest/rollover.rs`, `manifest/core.rs`, `io_seam/append_file.rs` (WAL, mit `DurableFile`), `wal/mfw5.rs`, `io_seam.rs`, `lsm/actor.rs`, `io_seam/real_fs.rs`, `erasure/journal.rs`. Danach den Eintrag und `max` in `tests/arch` senken.
- 8.5 `vector/persistence/durable.rs` auf `sys::durable`.
- 8.6 `checkpoint/hardlink_cloner.rs::publish` auf `sys` (zusammen mit P7.5).
- 8.7 `testkit/bench_support.rs` auf `sys`; `testkit/contract/conformance.rs` bleibt als dauerhafte, begründete Ausnahme (prüft `VfsFile`).
- 8.8 Doppelte `sys`-API löschen; `sys/PLAN.md` und `API.md` nachführen (RF-7).
  Stand 14.12.2026: `reopen_and_dup2`, `fsmeta`, `map` entfernt, `write_atomic` ist nur noch eine Hülle um `durable` (`sys` ES-9, ES-10). Offen bis zur Store-Umstellung: die vier Bausteine und die Hülle.
**Test zuerst je Schritt:** vorhandene `CrashVfs`-Matrizen (P3.6, P4.2) unverändert grün; Test „nach fehlgeschlagenem `sync_*` folgt kein zweiter `fsync`“ (Zähler); `one_fsync_per_document`.
**Gate:** `SYNC_AUSNAHMEN` von 12 auf ≤ 1 (testkit/conformance); Rot-Probe: ein `sync_all` in `store` einfügen.
**Ersparnis:** obere Grenze in `sys` ist die kleinere der beiden Dateien (≤ 611 Zeilen); der Anhang schätzt 500 bis 800 insgesamt (S). Der größere Gewinn ist ein einziger Ort für die Reihenfolge der `fsync`s und weniger `unsafe`-Fläche (Win32-Block in `atomic_rename_durable`, falls er ungenutzt bleibt). **Risiko:** mittel bis hoch (Durability). **Größe:** je Pfad M. **Einordnung:** nach P5 und RP-7 Schritt 1; P5.1 nutzt die Primitive.

### RP-9 Rückbau des alten `put/commit`-Pfads im Store

**Beleg [C]:** `store/src/txn/buffer.rs` (1 459 Zeilen, `TxBuffer`), `lsm/ops/write.rs::commit_internal`, die Schreibmethoden des `StorageEngine`-Ports. `txn/pins.rs` (1 934) und `txn/mod.rs` (22) **bleiben** (Snapshot-Registry, I-10). Verbleibende Aufrufer des Altpfads außerhalb `store`: `text` (`lib.rs`, `wand.rs`, `erasure.rs`, `inverted/index_struct.rs`), `graph` (Tests), `checkpoint/store.rs`. Prod-Implementierer: `store/tenant_codec.rs` (Wrapper), `lsm/ops.rs`.
**Vorbedingungen:** `text` schreibt über den Applier-Pfad (`F2.4`, P8.4), `graph` ist hinter Feature (P8.2) oder portiert, `checkpoint` liest nur (RF-5), RP-6 hat die Attrappen zusammengeführt (weniger Impl-Stellen anzupassen).
**Schritte:** (1) Inventar aller Aufrufer von `put`/`commit` des Ports (Test: Arch-Zähler „Aufrufer außerhalb `store`/`testkit` = 0“). (2) Port aufteilen: Lese-API (`get`, `get_at_seq`, `multi_get_at`, `scan`) bleibt; Schreib-API entfällt. (3) `tenant_codec` auf Lese-API plus `submit_commit`-Adapter. (4) `commit_internal`, `txn/buffer.rs` und die Methoden löschen. (5) `store`-Konstanten und Fehlerpfade, die nur der Altpfad nutzte, über RP-4 bereinigen.
**Gate:** Typ `TxBuffer` kommt nirgends mehr vor; `StorageEngine` hat keine Schreibmethoden.
**Ersparnis:** 1 459 (M) plus `commit_internal`, Port-Methoden und deren Implementierungen in Attrappen; der Anhang nennt „mehrere tausend“ (S, nicht gemessen). **Risiko:** hoch. **Größe:** L, in Teilen. **Einordnung:** nach P8.4 (Kapitel 8).

### RP-10 Store-Konstruktoren und `open_full`

**Beleg [C]:** sieben Konstruktoren (`new`, `new_with_recovery_policy`, `open_with_recovery_policy` als reiner Alias, `new_with_merge_operator`, `open`, `open_with_applier`, `open_with_merge_operator`). `open_full` (`lsm/recovery.rs:196`) hat laut Anhang 845 Zeilen [A].
**Vorgehen:** (1) Länge und Verzweigungstiefe von `open_full` messen. (2) Ein Einstieg `LsmStorage::open(config)` und `LsmStorage::open_with(config, LsmOpenOptions { applier, merge_operator, recovery_policy })`; Aliase löschen (zählt für P7.1). (3) `open_full` in benannte Phasen zerlegen (Verzeichnissperre, Manifest-/Formatprüfung, WAL-Replay mit Budget, Segment-Restore, Waisenaufräumung, Aktorstart); reine Umgliederung ohne Verhaltensänderung.
**Test zuerst:** Differenzialtest alt gegen neu über eine Aufzählung von Crash-Zuständen (`CrashVfs`-Präfixe): gleicher `OpenReport`, gleiche Sichten. Vorbedingung: Crash-Matrizen P3.6, P4.2 und `T-CUT-1` grün.
**Ersparnis:** gering in Zeilen, hoch in Prüfbarkeit. **Risiko:** hoch (Crash-Recovery). **Größe:** L. **Einordnung:** zuletzt vor P7.1.

### Gesamtbilanz der Ersparnis

| Paket | Produktion | Test | Beleg |
| --- | --- | --- | --- |
| RP-1 | 0 | 0 | M (Manifeste) |
| RP-2 | 19 | 531 (bis 949) | M |
| RP-3 | 429 | 128 | M |
| RP-4 | 700 bis 2 600 | — | S |
| RP-5 | 0 | — | — |
| RP-6 | — | 1 500 bis 3 000 | S (790 Dubletten: A) |
| RP-7 | 250 bis 450 | — | S |
| RP-8 | bis 611 (obere Grenze in `sys`), Anhang 500–800 | — | S |
| RP-9 | 1 459 und mehr | Attrappen-Methoden | M (Teil), S |
| RP-10 | gering | — | — |
| Klasse L der Engine-Tests (RF-6) | — | 2 357 | M |
| **Summe** | **ca. 2,9 bis 5,8k** | **ca. 4,5 bis 6,4k** | |

Das entspricht etwa 2 bis 4 % des `src`-Bestands (140,7k Zeilen). Ein größerer Wert ist mit diesen Paketen nicht begründbar; ein Hebel jenseits davon wäre die Entscheidung über das Crate `checkpoint` (5 435 Zeilen, RF-5) oder `ingest` (13 983 Zeilen, ohne Abnehmer), und das sind Produktentscheidungen.

---

## 8. Reihenfolge und Abhängigkeiten

### 8.1 Gesamtreihenfolge

```
P0  Baseline, Triage, Doku, RP-0
 ├─ RP-5 (Eingabegrenzen)        ┐ unabhängig, sofort nach P0.1
 ├─ RP-1 (Abhängigkeiten)        │ kein Format, kein Verhalten
 ├─ RP-2 (Waisen)                │
 └─ RP-3 (filter.rs)             ┘
P1  Commit-Pfad (V3E)            ← braucht Testklassen C und T aus Anhang C
P2  Sichten und Abruf (V1)
P3  Segmente und Flush (V4)      ← liefert Crash-Matrix P3.6
P4  Löschkern (F1.2)
 └─ RP-4 (Sichtbarkeit, toter Code; store, types, engine, sys, checkpoint)
P5  WAL-Hot-Path, Replay (F3.2)
P6  Schlüsselhülle (F1.6)
 ├─ RP-6a (Attrappen: checkpoint, engine, graph)
 ├─ RP-7  (Binär-Codec; Golden zuerst)
 └─ RP-8  (Durable-Write; je Pfad)
P7  Rückbau, API (außer P7.1)
P8  Sync-Ports, Graph optional, P8.4 Index-Anschluss
 ├─ RP-6b (Attrappen: text)
 ├─ RP-9  (Altpfad-Rückbau)
 └─ RP-10 (Konstruktoren, open_full)
P7.1 Store-API ≤ 250
P9  Messung und Abnahme
```

### 8.2 Warum diese Folge

| Entscheidung | Grund |
| --- | --- |
| RP-5, RP-1, RP-2, RP-3 früh | Sie berühren weder Format noch Verhalten und sind einzeln zurückrollbar. RP-5 behebt einen echten Fehler. |
| RP-4 nach P3/P4 | `store` wird bis dahin aktiv umgebaut; Sichtbarkeitsänderungen in `lib.rs` würden mit jedem WPS kollidieren. |
| RP-7 und RP-8 erst nach P5 | `csg2`, `journal`, `mfw5` und die Durable-Pfade ändern sich in P3 bis P5 noch. Golden-Fixtures aus altem Code sind erst danach stabil. Die Crash-Matrizen (P3.6, P4.2) sind die Sicherheitsleine. |
| RP-8 vor P7.5 | `checkpoint` soll bei der Hardlink-Entfernung die `sys`-Primitive nutzen und keine neue Kopie bauen. |
| RP-6a vor RP-9 | Je weniger Attrappen das `StorageEngine`-Trait implementieren, desto kleiner ist der Eingriff beim Rückbau der Schreib-API. |
| RP-6b (`text`) nach P8.4 | Die Tombstone-Tests entfallen mit dem Index-Umbau (I-7); sie zu migrieren wäre verlorene Arbeit. |
| RP-9 nach P8.4 | `text` ist der letzte Nutzer des Altpfads, solange der Index nicht über den Applier schreibt. |
| RP-10 zuletzt | `open_full` ist Crash-Recovery; Zerlegen braucht alle Crash-Matrizen und das Differenzialverfahren. |

### 8.3 Parallelisierbarkeit

Parallel zulässig (keine gemeinsamen Dateien, kein gemeinsamer Zustand): RP-1 ‖ RP-2 ‖ RP-3 ‖ RP-5; P2 ‖ P4-Vorarbeit in verschiedenen Crates; RP-6a je Crate. **Nicht parallel:** zwei Pakete, die dieselbe `lib.rs` verengen (RP-4), zwei Pakete im selben Format (RP-7 je Format ist seriell), RP-8 je Pfad seriell gegen die `SYNC_AUSNAHMEN`-Tabelle.

---

## 9. Rückfragen vor Beginn

Nach CLAUDE.md sind diese Entscheidungen beim Nutzer einzuholen, bevor die jeweilige Phase beginnt. Die Empfehlung steht jeweils dabei. Ersetzt die bisherigen R1 bis R7.

| Nr. | Frage | Wirkung | Empfehlung | Blockiert |
| --- | --- | --- | --- | --- |
| **RF-1** | `store_format`: 6 (`spec/02`, `spec/03`, `D-111`) oder 7 (Code, Store-PLAN E-1 vom 10.12.2026)? | Plattenformat; SPEC `02` Zeile 22 und `03` Zeilen 13/14 sowie Register | **7** bestätigen und als `D-151` festhalten | P0.3, P0.4, P3 |
| **RF-2** | Wortlaut des Gates V3E: „`TxBuffer` = 0 außerhalb `store`“ (SPEC §11, Register `D-118`) trifft auf `VectorTxBuffer` und ist als Gate nicht implementiert. Neu fassen als „Typ `TxBuffer` mit Wortgrenze nur in `contextra-store`“ und `VectorTxBuffer` in `VectorStaging` umbenennen? | SPEC-/Register-Text; kein Umbau von `vector`/`graph` | **Ja** | P2.4 |
| **RF-3** | G-1: Option A (`ChunkSlotRef`, Aktor löst auf) oder B (Engine reserviert Slots)? | Manifest-Payload; Konsistenz mit SPEC §6.9 | **A** | P1.1, P1.2 |
| **RF-4** | `contextra-graph` aus `default-members` nehmen (`D-134`, `F1.7`)? | CI-Matrix | **Ja**, im Workspace belassen | P8.2 |
| **RF-5** | `contextra-checkpoint` (5 435 Zeilen, kein Abnehmer, Kante der Engine ungenutzt): behalten und mit `F1.5` anbinden, oder entfernen? Produktentscheidung (`PLAN.md` führt es als „umbauen“; `capabilities.toml` ist geschützt). | Umfang bis 5,4k Produktions- und 4,5k Testzeilen; Kantenliste | **Behalten.** Jetzt nur die ungenutzte Engine-Kante entfernen (RP-1), Hardlink-Pfad mit P7.5 ablösen. | RP-1 (Kante), P7.5 |
| **RF-6** | Engine-Testtriage nach Anhang C: Klasse L (10 Dateien, 2 357 Zeilen, prüfen nur entfernte Features nach `D-140`) löschen, den Rest portieren? Löschen von Tests ist Anti-Pattern, Präzedenz `SB-18`. | 7 559 Zeilen Testcode | **Ja**, mit Einzelnachweis je Datei (Anhang C) und Abgleich mit `ingest` für die Chunker-Tests | P0.2 |
| **RF-7** | `sys`: Welche der zwei Atomic-Write-APIs bleibt, werden die ungenutzten Bausteine (`DurableFile`, `durable_flush_file`, `write_all_durable`, `atomic_rename_durable`) übernommen? Berührt `sys/PLAN.md`, `API.md` und evtl. `capabilities.toml` (Dev-Kanten `text → testkit`, `graph → testkit` für RP-6). | Durability-Semantik | **`durable.rs` als Basis, Bausteine übernehmen**, `Vfs` bleibt Test-Naht | RP-6, RP-8 |
| **RF-8** | `MAX_QUERY_K` (Startwert) und Umgang mit `benchmarks/contextra-bench` (fast alle Abhängigkeiten unbenutzt; Baselines sind geschützt, der Quellcode nicht). | Eingabevertrag; Benchmark-Crate | **1 000**, Kandidaten ≤ 8 × `k`; Bench-Quellen aufräumen, Baselines unberührt | RP-5, RP-1 |
| **RF-9** | Verschlüsselungsumfang abgeleiteter Dateien (E-2) in SPEC §6.8 aufnehmen? | SPEC-Änderung, Garantiegrenze §5.5 Nr. 4 | **Ja** | P3.7 |
| **RF-10** | Ersatz der async-Index-Traits (G-2) erst in P8, wie im Engine-PLAN? | Zeitplan | **Ja** | P8.1 |

---

## 10. Gates und Messungen (Übersicht)

| Gate | Schwelle | Art | Phase |
| --- | --- | --- | --- |
| `fmt`, beide `clippy`-Läufe | 0 Warnungen | CI | alle |
| `cargo check --workspace --all-targets --locked` | **grün** (heute rot) | CI | ab P0.2 |
| `cargo test --workspace --locked` | grün | CI | alle |
| `cargo deny check` | `advisories.ignore = []` ab F1.5 | CI | P7 |
| `tests/arch` | Ringe, Kanten, `TxBuffer`-Wortgrenze, `unsafe`, `D-93`, `D-94`, `D-109`, `D-141` | CI | alle |
| `ENGINE_TEST_PORTIERUNG` | nur sinkend, am Ende leer | Ratsche | P0 → P1 |
| `SYNC_AUSNAHMEN` | 12 → ≤ 1 | Ratsche | RP-8 |
| `MOCK_STORAGE_AUSNAHMEN` | nur sinkend | Ratsche | RP-6 |
| `STORE_PUBLIC_MODULES` | nur sinkend | Ratsche | RP-4 |
| `tools/cc/unused_deps.sh` | Liste leer | CI | RP-1 |
| `tools/check_orphan_rs.py` | 0 Waisen | CI | RP-2 |
| `reduction_report.sh` | keine Zahl über Baseline | CI | ab RP-0 |
| `search_with_huge_k_is_rejected_not_panicking` | grün | Proptest | RP-5 |
| `delete_document_removes_every_chunk_across_restart` | grün | Test | P1 |
| `T-OUT-1…4`, `st36_lost_update_rejected`, `vectors_survive_close_reopen` | grün | Test | P1 |
| `one_fsync_per_document` / `strace -c` | ≤ 1 `fsync` je Batch | Test/Messung | P1, P5 |
| Loom L1, L2/L3, L-ENG-1/2 | grün | Loom | P1, P2, P4 |
| Crash-Matrix §10.3 | grün je Absturzpunkt | Test | P3, P4 |
| `T-SEG-1…3`, `T-FLUSH-1…2`, `T-13` | grün | Test | P3 |
| Golden-Roundtrip je Format (RP-7) | byte-identisch | Test | RP-7 |
| Kaltstart 100k | ≤ 1 s | Messung | P3 |
| Insert-p99 10k vs. 100k | ≤ 1,5 × | Messung | P2, P8.4 |
| Flat 20k × 384 p50 / RRF 2×10k / Hybrid 100k | ≤ 1 ms / ≤ 600 µs / p50 ≤ 2 ms, p99 ≤ 8 ms | Messung | P2, P8.4 |
| `T-REPLAY-RSS-1` | < 64 MiB | Test | P5 |
| Argon2id | ≤ 1 s | Messung | P6 |
| `T-SCAN-1`, `T-GATE-1`, `T-ERASE-SEG-1`, `deletion_e2e` (3×) | grün | Test/E2E | P4 |
| `E2E-0…E2E-3` je Plattform | grün | E2E | P9 |
| Zählung `pub fn` Store / Engine / Fassade | ≤ 250 / ≤ 150 / ≤ 20 | Test | P7 |
| Eval-Freigabe | Δ ≥ −0,02, p95 ≤ +20 % | Messung | P9 |

**Rot-Proben (R-12).** Jedes neue Gate wird im PR einmal absichtlich verletzt. Der rote Lauf steht im PR-Bericht.

---

## 11. Risiken und Rückfallstrategie

| Risiko | Wirkung | Gegenmaßnahme | Rückfall |
| --- | --- | --- | --- |
| Engine-Tests bleiben ausgeschlossen | Gate V3E grün ohne Testabdeckung | Ratsche `ENGINE_TEST_PORTIERUNG`, Abnahme P1.5 verlangt Klassen C und T | Abnahme verweigern |
| Löschen von Tests der Klasse L verliert Chunker-Abdeckung | Lücke in `ingest` | Vorab Abgleich mit `ingest/tests` (RF-6) | Datei bleibt in der Liste, bis `ingest` abdeckt |
| RP-7 ändert Bytes unbemerkt | Format bricht (I-21) | Golden aus altem Code, Fuzz, Umstellung je Format | Revert je Format |
| RP-8 verändert Durability-Semantik | Datenverlust bei Crash | Crash-Matrix zuerst, Zähler für Doppel-`fsync`, je Pfad ein PR | Revert je Pfad; alte Pfade bleiben bis zum Gleichwertigkeitsbeweis |
| RP-8 löscht `sys`-Bausteine, die der Store braucht | Plan R-4 nicht erfüllbar | Übernehmen vor Löschen (RF-7) | — |
| RP-4 löscht Symbole, die P8.4 braucht | Doppelarbeit | `vector`/`text` nicht löschen vor P8.4 | Wiederherstellen aus Git |
| RP-6 verliert Fehlerinjektion der Attrappen | Tests prüfen weniger | Gleichwertigkeitsbeweis: alte und neue Attrappe nacheinander | alte Attrappe bleibt, bis gleich |
| Windows `sync_dir` (B-9) unbestätigt | Datenverlust-Risiko auf Windows | Windows-Runner (`F0.5`), Test vor Abnahme | Plattformaussage in Doku einschränken |
| `RF-1` ungeklärt | Migrationspflicht ab 1.0 | `D-151` vor P3 | Format bleibt 7, SPEC folgt dem Code |
| G-1 ungelöst | Manifest-Slots falsch | P1.1 als eigenes PR | Engine vergibt Slots im Vorbereitungsschritt, nur nach Registereintrag |
| Insert-Latenz durch Tokenisierung im Applier | Sichtbarkeit verzögert | Messung Insert-p99 | Batch verkleinern |
| P8.4 größer als geplant | Verschmelzung unvollständig | Eigenes Teil-PLAN, Messung je Teilschritt | Flat-Pfad bleibt Standard, HNSW per Feature |
| Messwerte nicht erreichbar | Ziel gerissen | Ziel bleibt Ziel, Messung ersetzt per Registereintrag (`D-117`) | gemessener Wert wird Default |
| Reduktionszahlen überschätzt | Erwartung verfehlt | M/S-Trennung, RP-0 misst nach jedem Paket | Zahlen im Plan nachführen |

---

## 12. Definition of Done für das Gesamtprogramm

1. Alle Gates in Kapitel 10 sind grün auf Linux; `E2E-*` auch auf macOS und Windows (ab `F0.5`).
2. `cargo check --workspace --all-targets --locked` ist grün. `ENGINE_TEST_PORTIERUNG` ist leer. `v3e_red.rs` ist vollständig grün, ohne ungerechtfertigte `#[ignore]`.
3. `TxBuffer` kommt nur noch in `contextra-store` vor, danach (RP-9) gar nicht mehr.
4. Keine Datei im Repo enthält `begin_transaction`, `seq_log`, `pl:`/`tbs:`-Keys, `WalObserver`, SSI-Reste, `contextra-sync`, `contextra-rank`, `contextra-mvcc`.
5. `SYNC_AUSNAHMEN` ≤ 1 (begründet). Genau eine atomare Schreib-Implementierung in `sys`.
6. Genau eine Speicher-Attrappe (`testkit`) plus Wrapper; `MOCK_STORAGE_AUSNAHMEN` leer oder begründet.
7. Ein Binär-Codec in `types`; alle fünf Leser migriert; Golden-Fixtures byte-identisch.
8. Keine ungenutzte Abhängigkeit, keine verwaiste `.rs`-Datei.
9. `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md`, alle `crates/*/PLAN.md` und `docs/fehlerinventar.md` stimmen mit dem HEAD überein (`tools/docs_consistency.py` grün).
10. Messwerte stehen im Register mit Messart (`M`) und Fundstelle in `evidence/`; `evidence/reduction/` enthält die Läufe von RP-0.
11. Keine Löschaussage ohne Stufe (`stage`), keine Aussage „fälschungssicher“, keine Aussage „Checkpoint beweist Löschung“ (`D-75`, `D-101`, `A-22`).

---

## Anhang A: Befehle zum Nachprüfen

```sh
# Werkzeugkette ohne rustup (conda-forge, Rust 1.89.0)
curl -sL https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.0.5-0.tar.bz2 | tar -xj -C /tmp bin/micromamba
MAMBA_ROOT_PREFIX=/tmp/mroot /tmp/bin/micromamba create -y -p /tmp/rustenv -c conda-forge rust=1.89.0
export PATH=/tmp/rustenv/bin:$PATH CARGO_HOME=/tmp/cargohome CARGO_TARGET_DIR=/tmp/tgt

# Baseline
cargo check --workspace --lib --bins --locked                    # grün
cargo check -p contextra-engine --tests --locked --keep-going    # rot: integration (120), document_lifecycle (1), supersedes_semantics (1)

# Ungenutzte Abhängigkeiten
RUSTFLAGS="-W unused_crate_dependencies" cargo check --workspace --lib --bins --locked 2>&1 | grep "extern crate"

# Engine-Befunde
grep -rln begin_transaction crates --include=*.rs
grep -rn "contextra_text\|contextra_vector\|contextra_checkpoint" crates/contextra-engine/src
grep -rn "filter::\|MetadataFilter" crates --include=*.rs | grep -v "^crates/contextra-engine/src/filter.rs"
sed -n 78,88p crates/contextra-engine/src/search/signals.rs      # candidate_k * 2
sed -n 284,288p crates/contextra-engine/src/collection/mod.rs   # saturating_mul(4)

# TxBuffer
grep -rn "TxBuffer" crates tests --include=*.rs | grep -v contextra-store
grep -n "contextra-store" crates/contextra-{vector,text,graph}/Cargo.toml   # keine Treffer

# Durable-Write
grep -n "SYNC_AUSNAHMEN" -A60 tests/arch/src/lib.rs | grep -E "pfad|max"
grep -rn "fn write_atomic\|struct AtomicFileWriter\|fn copy_durable_blocking" crates/*/src --include=*.rs
for s in durable_flush_file write_all_durable DurableFile atomic_rename_durable; do grep -rln "\b$s\b" crates --include=*.rs | grep -v contextra-sys; done

# Attrappen, Codec, Konstruktoren, Altpfad
grep -rn "impl.*StorageEngine for" crates --include=*.rs | wc -l                       # 48
grep -rn "struct ByteReader\|struct PayloadCursor\|struct Cursor\|struct Reader" crates/*/src --include=*.rs
grep -n "pub async fn new\|pub async fn open" crates/contextra-store/src/lsm/{engine,recovery}.rs
wc -l crates/contextra-store/src/txn/*.rs

# Waisen
ls crates/contextra-checkpoint/src/{guard,meta,orphan}/tests.rs crates/contextra-infer-http/src/xml_escape.rs
```

## Anhang B: Quellen

| Quelle | Abschnitt | Verwendung |
| --- | --- | --- |
| `docs/SPEC.md`, `docs/spec/01…05` | §1 bis §4, §5, §6.9, §10, §11 | Rang, Regeln, Commit-Modell, Gates |
| `docs/ENTSCHEIDUNGEN.md`, `docs/entscheidungen/03…06` | `D-66…D-70`, `D-106…D-150` | Verschmelzungskern, Disposition je Crate, Nachträge `D-149`, `D-150` |
| `CLAUDE.md` | Normative Quellen, Ablauf, Anti-Patterns | Arbeitsregeln |
| `crates/contextra-store/PLAN.md` | §3, §10, §15 | Store-Stand, WPS-Pakete, Q-Queue, Übergabe an Q3 |
| `crates/contextra-engine/PLAN.md` | §1 bis §5, §10 | Zielbild und Pakete (teilweise veraltet) |
| `docs/fehlerinventar.md` | `GX-9`, `GX-10`, `SB-18`, `FA-01`, `ST-36` | Bestehende Befunde |
| `tests/arch/src/lib.rs` | `SYNC_AUSNAHMEN`, `check_store_env_injection` | Ratschen-Gates |
| `Cargo.toml` (Workspace), `crates/*/Cargo.toml` | `members`, `default-members`, `[[test]]` | Struktur und Abhängigkeiten |
| Reduktionsanalyse (Anhang des Auftrags) | R1 bis R6, Befundtabellen, Bericht | Hypothesen, in Kap. 3.5 geprüft |
| Build dieser Revision | Rust 1.89.0, `cargo check`, Lint | [B]-Befunde |

## Anhang C: Triage der Engine-Tests (Stand `89c9f46`)

Alle 40 Module sind in `crates/contextra-engine/tests/integration.rs` eingebunden, 38 melden Fehler. Summe 7 559 Zeilen. Die Klassifikation ist ein **Vorschlag** (RF-6); die Prüfung je Datei steht im PR.

| Klasse | Behandlung | Dateien (Zeilen) | Summe |
| --- | --- | --- | --- |
| **L** Feature entfernt (`D-140`) | Löschen nach Einzelnachweis und Abgleich `ingest` | `chunker_golden_tests` 655, `chunker_hardening_tests` 181, `chunker_robustness` 82, `auto_extraction_wiring` 336, `auto_extraction_runtime_mode` 273, `auto_extraction_default_enabled` 40, `auto_triple_extraction` 144, `openie_determinism_and_provenance` 243, `rule_based_extraction_determinism` 206, `decay_and_expiry` 197 | 10 Dateien, 2 357 |
| **C** Crash und Durability | Portieren auf `Engine` + `CrashVfs` + `submit_commit`, **Priorität 1** (I-4, I-5, `D-89`) | `commit_crash_consistency` 339, `engine_commit_crash_points` 267, `engine_recovery_crash_windows` 303, `v0_red_hypotheses` 439 | 4 Dateien, 1 348 |
| **T** Altes Transaktions-API | Auf Verhalten abbilden (P1.4), nicht übersetzen | `invariant_isolation` 159 → Snapshot-Pin; `snapshot_isolation_fcw` 121 → `st36_lost_update_rejected`; `tx_fault_injection` 275 → `T-OUT-1…4`; `tx_recovery_and_erasure` 290 → Neustart nach `erase`; `multi_index_transaction` 132 → I-5 | 5 Dateien, 977 |
| **S** Suche und Scope | Portieren auf `QueryScope` (P2) | `query_builder_scope_acorn` 290, `hybrid_signal_failure_semantics` 129, `hybrid_adaptive_overfetch` 155 | 3 Dateien, 574 |
| **G** Graph | Hinter Feature `graph` (P8.2) | `hybrid_pathrag_snapshot` 135 | 1 Datei, 135 |
| **K** Kernverhalten | Portieren oder mit Nachfolgetest zusammenlegen | `invariant_determinism` 104, `invariant_durability` 134, `invariant_tenant_isolation` 156, `tenant_wrapper_coverage` 249, `tenant_index_persistence_reload` 148, `tenant_collection_handle_sharing` 90, `tenant_policy_required` 73, `collection_tenant_isolation_veto_f10` 34, `collection_differential_oracle` 113, `crud_error_robustness` 124, `export_import_roundtrip` 114, `filter_metadata_eval` 128 (stirbt mit RP-3), `hybrid_query_fusion` 118, `kv_lock_send_and_ordering` 103, `metrics_instrumentation` 254, `pending_embeddings` 123, `query_builder_time_travel` 103 | 17 Dateien, 2 168 |
| **Summe** | | | **40 Dateien, 7 559** |

Zusätzlich rote Einzel-Targets: `document_lifecycle` (1 Fehler) und `supersedes_semantics` (1 Fehler, `GX-10`; `E-53`-Regeln 1 bis 4 müssen portiert werden, **nicht** löschen).

**Portierungsreihenfolge:** C → T → S → K → G. Je portierter Datei wird der Eintrag aus `ENGINE_TEST_PORTIERUNG` entfernt, und der Nachfolgetest steht im Fehlerinventar.
