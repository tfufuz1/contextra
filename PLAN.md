# Implementierungsspezifikation: Vertikale Verschmelzung (Contextra)

| Feld | Wert |
| --- | --- |
| Stand | 10.12.2026 |
| Repository | `github.com/tfufuz1/contextra`, geklont nach `/tmp/contextra` |
| Untersuchter HEAD | `main` @ `3b5fa56d1` (Commit „Store Q1 SB-26 …“) |
| Normquellen (Rang 1 und 2) | `docs/SPEC.md` (Index, MSA v5.0) mit `docs/spec/01…05-*.md`; `docs/ENTSCHEIDUNGEN.md` (Index) mit `docs/entscheidungen/01…09-*.md`. Hinweis: Die Datei heißt im Repo `ENTSCHEIDUNGEN.md`, nicht `ENTSCHEDUNGEN.md`. |
| Weitere Quellen | `CLAUDE.md` (Arbeitsregeln), `crates/*/PLAN.md` (Rang 4), `docs/fehlerinventar.md` |
| Prüfmethode | Statische Lektüre von SPEC, Register und PLAN sowie `ls`/`grep`/`wc` am Code. **Es wurde in dieser Sitzung weder `cargo build` noch `cargo test` ausgeführt.** Jede Aussage ist markiert: **[C]** am Code geprüft, **[D]** aus Dokument übernommen, **[E]** Empfehlung dieser Spezifikation. |
| Status | Entwurf zur Freigabe. Keine Änderung am Repository. |

---

## 0. Zusammenfassung

1. **Die Verschmelzung ist im Code weiter als in den Dokumenten.** [C] Die Crates `contextra-sync` und `contextra-rank` sind aus dem Workspace verschwunden. Der Ordner `crates/contextra-engine/src/transaction/` existiert nicht mehr. Die Engine schreibt über `LsmStorage::submit_commit` (4 Aufrufstellen in `collection/mod.rs`). `EngineApplier` implementiert `CommitApplier` (`apply/mod.rs`). `csg2.rs` und `store_format = 7` sind im Store vorhanden.
2. **Die Dokumente hinken hinterher.** [C][D] Der SPEC-Kopf nennt HEAD `ec076072c`. Der Engine-PLAN nennt Basis `5b38220` und beschreibt Zustände, die es nicht mehr gibt (`transaction/`, 22 940 Zeilen Engine-Code). Heute sind es 4 003 Zeilen. Die Statustabelle im Store-PLAN §3 ist veraltet, das Änderungsprotokoll §15 ist aktueller.
3. **Harte Widersprüche, die vor weiterer Umsetzung zu klären sind:**
   - **Gate V3E** lautet in SPEC §11 „Arch-Gate `TxBuffer` = 0 außerhalb `store`“. [C] Heute nutzen `contextra-graph` (`csr/visibility.rs`) und `contextra-vector` (`hnsw/staging.rs`, `hnsw/types.rs`, `hnsw/mod.rs`) den `TxBuffer`. Das Register (`D-118`, Abschnitt `tests/arch`) sagt dagegen „nur sinkend“.
   - **`store_format`:** SPEC §5.1 und `D-111` nennen 6. Das Register-Kapitel 6 sagt „bleibt 7“. Der Code schreibt 7. Der Store-PLAN (§10.2) hält „E-1 Ja (`store_format` 7)“ für am 10.12.2026 durch den Nutzer entschieden. Im Register gibt es dafür keinen Eintrag.
   - **Test-Altlast:** [C] Fünf Testdateien in `crates/contextra-engine/tests/` rufen das entfernte `begin_transaction()` auf. `Cargo.toml` setzt `autotests = false`, sodass nur explizit gelistete Tests gebaut werden. Ob diese Dateien gebaut werden, ist zu prüfen. Ein stiller Ausfall wäre ein Gate-Loch.
4. **Größte technische Lücken** (Details in Kapitel 6): G-1 (Manifest-Slots vor dem Commit, blockiert den sauberen Commit-Pfad), Delta-Segmente ohne mmap-Lesepfad, Store-API mit 478 `pub fn` (Ziel ≤ 250), `graph` ist in `default-members` (Ziel: aus dem Default), Index-Traits in `ports` sind noch `async` (G-2), ein rotes Store-Test (632 von 633 grün laut Änderungsprotokoll).
5. **Empfehlung:** Die Phasen P0 bis P9 in der Reihenfolge aus Kapitel 6 abarbeiten. Vor Beginn von P1 die Rückfragen R1 bis R4 aus Kapitel 7 beantworten. Jeder Schritt braucht einen roten Test zuerst und eine Rot-Probe je neuem Gate (R-12).

---

## 1. Geltung und Arbeitsregeln

### 1.1 Rangfolge [D]

Bei Widerspruch gilt die niedrigere Nummer (SPEC §2, `D-106`):

1. `docs/SPEC.md` mit `docs/spec/01…05`. Vor jeder Änderung §1–§4 und §11 lesen, dazu den Abschnitt des Arbeitspakets.
2. `docs/ENTSCHEIDUNGEN.md` mit `docs/entscheidungen/01…09`. Ersetzte Einträge tragen „ersetzt durch D-1xx“. IDs werden nie neu vergeben.
3. `capabilities.toml`: Ringe und erlaubte Kanten (`may_depend_on`), geprüft durch `tests/arch`.
4. `PLAN.md` je Crate: Umsetzungsschritte, Gates, Abhängigkeiten.
5. Code am HEAD mit grünen Tests.
6. `API.md`, `README.md` je Crate.
7. Informativ: `docs/concepts/*`, `docs/research/*`, `evidence/`.

### 1.2 Repository-Regeln [D] (CLAUDE.md)

- **Git:** keine Branches, keine Worktrees. Alles direkt auf `main`, committen und pushen.
- **Rückfrage vor Änderung** an: `docs/SPEC.md`, `docs/spec/*`, `docs/ENTSCHEIDUNGEN.md`, `docs/entscheidungen/*`, `capabilities.toml`, `rust-toolchain.toml`, Benchmark-Baselines und den geschützten Dateien aus `.claude/settings.json`.
- **Rückfrage** nur bei Produktentscheidungen, Datenverlustrisiko, Formatänderungen auf der Platte oder geschützten Dateien.
- **Pro Schritt:** Befund am Code prüfen, Baseline laufen lassen, Test zuerst (rot aus dem genannten Grund), umsetzen, `fmt`, beide `clippy`-Läufe, Tests mit `--locked`, bei Nebenläufigkeit ≥ 50 Läufe und Loom, rote Probe je neuem Gate, danach `PLAN.md` §3 und §15 aktualisieren.
- **Größe je PR** [D]: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen.
- **Keine Tests abschwächen**, nicht ignorieren, keine Grenzwerte in Gates anheben, um sie grün zu machen.

### 1.3 Harte Code-Regeln [D] (SPEC §4, R-1 bis R-12)

| Regel | Inhalt | Gate |
| --- | --- | --- |
| R-1 | Kein `unwrap`, `expect`, `panic!`, `todo!`, `unreachable!`, Indexierung `[]` im Produktionscode. `#[allow]` hilft nicht (`-F`). Kein stilles Verwerfen (`D-93`). | `cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used …` |
| R-2 | `unsafe` nur in `contextra-sys` und `contextra-simd`, je Block `// SAFETY:`. Schlüsseltypen ohne `Clone`, `Default`, `Serialize`. | `tests/arch` |
| R-3 | Zeit nur über `Clock`, Zufall nur über `Rng`. Keine `HashMap`/`HashSet` in Entscheidungslogik, stattdessen `BTreeMap`/`ahash`. | Lint, `tests/arch` |
| R-4 | Durable Write nur über `contextra-sys` (`fsync`, `sync_dir`, `write_atomic`). Nach fehlgeschlagenem `sync_*` ist der Handle vergiftet, kein zweiter `fsync`. | `D-93`-Gate, Arch-Gate „kein `sync_all` außerhalb `sys`“ |
| R-5 | Kein `.await` unter synchronem Lock. Store-Lock-Rangordnung: `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`. | `debug_assertions`-Prüfung |
| R-6 | `size_of::<ContextraError>() <= 24`. Neue Varianten nur am Ende anhängen. Jede Variante hat eine `ErrorClass` (vollständiges `match`). | `const _: () = assert!(…)` |
| R-7 | Supply Chain: `advisories.ignore = []` ab `F1.5`. Kein `bincode`, `sled`, `lru`, `scc`, `flatbuffers`. | `cargo deny check` |
| R-8 | CRC-32 für Frames und Blöcke, BLAKE3 für Vollintegrität, XXH3 nur für Hot-Path-Hashes. | Code-Review |
| R-9 | `overflow-checks = true` auch in `release` und `bench`. | Cargo-Profile |
| R-10 | `fsync`-EIO im WAL: alle Commits des Batches `DurabilityOutcomeUnknown`, Engine `Poisoned`, kein Retry. ENOSPC: `ReadOnlyDegraded`, `erase` über Neuschreib-Reserve. | Crash- und Fault-Matrix §10.3 |
| R-11 | Jedes Produktversprechen hat einen E2E-Test gegen das Release-Binary ohne Testfeatures. | `tests/e2e` |
| R-12 | Jedes neue Gate wird einmal absichtlich rot gefahren. Der rote Lauf steht im PR-Bericht. | PR-Vorlage |

---

## 2. Ziel, Nicht-Ziele und Messgrößen

### 2.1 Ziel der Verschmelzung [D] (SPEC §6.1, §6.9; D-66…D-70)

Die vertikale Verschmelzung ersetzt die bisherigen Parallelwahrheiten (zwei Uhren, Saga mit vier Commits, Index-eigene Tombstones, Hash-IDs, Neuaufbau aus JSON beim Start) durch fünf gemeinsame Elemente:

| Element | Entscheidung | Wirkung |
| --- | --- | --- |
| Eine Uhr | `CommitSeq(u64)`, vergeben vom WAL-Writer-Aktor je Batch (`D-66`, `D-79`) | Jede Sichtbarkeitsprüfung nimmt dieselbe Sequenz. Zeitbezüge laufen über den `TimeIndex`. |
| Ein Commit | Ein Batch = ein WAL-Frame `MFW5` = ein `fsync` (`D-67`) | Dokument ist in allen Signalen sichtbar oder in keinem. |
| Ein Slot-Raum | `ChunkSlot(u32)` dicht je `(TenantId, CollectionId, GenerationId)`, append-only (`D-68`, `D-88`) | Bitmaps für ACL, Filter, Löschung und `has_vector`. |
| Eine Sichtbarkeitstabelle | `VisTable`: `ins_seq[slot]`, `ret_seq[slot]`, Sichtbarkeit `ins ≤ s < ret` (`D-68`, `D-94`) | `O(1)`, lock-frei für Leser, keine Kopie je Suche. |
| Eine Persistenzeinheit | Ein Flush schreibt SST, Vektor-, Text- und Sichtbarkeitssegment und genau einen Manifest-Eintrag mit `applied_seq = S` (`D-69`) | Start ohne Neuaufbau und ohne JSON-Parsing. |
| Ein Abfrage-Scope | `QueryScope { seq, tenant, allowed, exclude_tainted }` einmal je Anfrage (`D-71`, `D-140`) | Alle Signale sehen denselben Stand, Löschung und ACL wirken vor Score und Top-k. |

### 2.2 Nicht-Ziele [D]

- Keine Multi-Dokument-Transaktionen, keine SQL-Serializability (`D-46`).
- Kein `redb`-Adapter (`D-60` ist durch `D-67`/`D-69` ersetzt).
- Kein Graph in 1.0 (`D-134`); `graph` nur optional.
- Keine GUI in 1.0 (`D-144`).
- Keine Formatmigration vor 1.0 (`D-92`): Altbestände werden neu eingelesen.
- Kein Krypto-Shredding je Dokument (`D-125`) und keine „fälschungssichere“ Quittung (`D-75`).
- Keine Entitätsextraktion, kein Decay, keine Workflow-Automaten (`D-64`).

### 2.3 Messgrößen (Ziele mit Messvorbehalt, SPEC §10.2 und §10.6)

Alle Werte sind **Ziele**, bis eine Messung auf R1 sie ersetzt (`D-117`).

| Größe | Ist laut Dokument (Vor-Verschmelzung) | Ziel nach V4 | Messung | Status |
| --- | --- | --- | --- | --- |
| `fsync` je Commit-Batch (B-1) | 4–5 je Dokument | ≤ 1 je Batch | `strace -c` | offen (Gate F0.5/V3E) |
| Bytes je Chunk 384 d (B-4) | ≈ 4 KB JSON + Text 2× | Text 1×, Vektor nur im Segment | Messung im Store-Test | offen |
| Kaltstart 100k Chunks (B-7) | voller HNSW-Aufbau | ≤ 1 s bis erste Antwort | Kaltstart-Gate | offen (V4) |
| Snapshot-Suche vs. Suche (B-2) | `O(Kandidaten × Protokoll)` | ≤ 1,2× bei 10⁶ Retires | Churn-Test T-4 | offen (V1) |
| Insert-p99 10k vs. 100k (D-70) | HNSW synchron im Commit | ≤ 1,5× | Benchmark | offen (V1) |
| Allokationen je Query (B-3) | Kopie des Protokolls | keine proportional zur Indexgröße | zählender Allocator | offen (V1) |
| Flat 20k × 384 p50 (B-8) | kein Flat-Pfad | ≤ 1 ms, Filter 1 % ≤ 150 µs | Benchmark | offen (V1) |
| RRF 2×10k | — | ≤ 600 µs | `D-39`-Bench | offen (AP-6) |
| Hybrid-Query 100k × 384 (R1) | — | p50 ≤ 2 ms, p99 ≤ 8 ms | Bench | offen (AP-5…7) |
| Argon2id m/t/p | 64 MiB / 3 / 1 | Ableitung ≤ 1 s auf R1 | Messung | offen (WPS-09 Rest) |
| Streaming-Replay RSS | — | < 64 MiB bei 1 GiB WAL | `T-REPLAY-RSS-1` | laut Änderungsprotokoll umgesetzt, Gate prüfen |

---

## 3. Ist-Zustand am HEAD `3b5fa56d1`

### 3.1 Verschmelzungs- und Rückbaubestand je Element

| Element | Soll laut Dokument | Befund am Code | Bewertung |
| --- | --- | --- | --- |
| `contextra-sync` → `store/src/sync.rs` (`D-128`, `V3R`) | verschmolzen | Crate fehlt in `crates/`, `sync.rs` im Store vorhanden [C] | **erledigt.** Register-Tabelle in SPEC §3.1 zeigt „erledigt“, die Zeile `D-128` im Register trägt noch `C ✗`. Dokumentdrift. |
| `contextra-rank` → `engine/search/fusion` (`D-135`, `V1`) | verschmolzen | Crate fehlt, `engine/src/search/fusion.rs` vorhanden [C] | **erledigt.** Engine-PLAN §3 nennt `rank` noch als Abhängigkeit. Dokumentdrift. |
| `contextra-mvcc` / SSI (`D-83`, `V3`) | SSI entfällt | `store/src/txn/{buffer,pins,mod}.rs`, kein `ssi.rs` [C] | **erledigt.** |
| `contextra-checkpoint` (`D-109`) | eigenes Crate bleibt | Crate vorhanden, Kante aus `engine` [C] | Beschlossene Abweichung gegen `D-77`. Hardlink-Entfernung (`D-137`) ist zu prüfen. |
| Engine-Altschreibpfad `transaction/` (`D-118`, `D-140`, `V3E`) | entfernen | Ordner fehlt [C] | **erledigt im Quellcode.** Offen: die Tests (Kap. 3.3). |
| Engine `begin_transaction` | keine neuen Aufrufer | Keine Definition in `crates/*/src` [C]; Aufrufe nur in `crates/contextra-engine/tests/` (5 Dateien) [C] | **Gate-Loch zu prüfen** (siehe 3.3). |
| `submit_commit` als einziger Schreibpfad | `V3E` | 4 Aufrufe in `engine/src/collection/mod.rs`, je 1 in `engine.rs`, `commit/mod.rs` [C] | **weitgehend erledigt.** Prüfen: jede Dokumentoperation hat genau einen Aufruf. |
| `CommitApplier`-Port (`D-86`) | `apply_batch`, `freeze_at`, `freeze_delta`, `restore` | `contextra-ports/src/commit_applier.rs`: alle vier Methoden, `restore` ohne Default [C] | **vorhanden.** Abweichung zu `E-5`: `restore` nimmt `&FrozenViews`, nicht `SegmentBytes` (Änderungsprotokoll Store §15). |
| `EngineApplier` (`V3E`, AP-3) | Vektor-, Text-, Zeitsicht | `engine/src/apply/{mod,views,vis_table,cutover_tests}.rs` [C] | **vorhanden.** Reife und Vollständigkeit der Tests prüfen. |
| `VisTable` Live (`G-6`) | in der Engine | `engine/src/apply/vis_table.rs` [C]; `store/src/vis_table.rs` enthält Kodierung [C] | **Richtig verteilt.** |
| `QueryScope` (`D-71`, `D-140`) | einziger Lese-Eingang | `engine/src/search/scope.rs`, `signals.rs` mit `rayon::join` [C]; `contextra-vector/src/index.rs` [C] | **vorhanden.** Prüfen, ob alle Pfade (`get`, `explain`, `export`) nur `&QueryScope` nehmen (`W-121`). |
| Chunker, Extraktion, Orchestrierung, Decay (`D-140`) | entfernen | `chunker/`, `extraction/`, `orchestration/`, `transaction/` fehlen [C] | **erledigt.** Engine-PLAN §3.1 ist veraltet. |
| `TxBuffer` außerhalb des Stores (Gate V3E) | „= 0“ (SPEC §11) bzw. „nur sinkend“ (Register) | Nutzer: `contextra-graph/src/csr/visibility.rs`; `contextra-vector/src/hnsw/{staging,types,mod}.rs` [C] | **Gate verletzt bzw. widersprüchlich.** Siehe R2. |
| CSG2-Segmentcontainer (`WPS-02`, `V4`) | Format und Leser | `store/src/csg2.rs`, `segments.rs`, `lsm/recovery.rs`, `erasure/purge_*.rs` nutzen es [C] | **im Gange.** Store-PLAN §15: Teilweise erledigt. |
| `store_format` (`D-111`, `D-92`) | 6 (SPEC), 7 (Register Kap. 6 und Store-PLAN E-1) | Code: `store_format = 7` in `manifest/entry.rs` [C] | **Widerspruch.** Siehe R1. |
| Schlüsselhülle `keys.hdr` (`D-63`, `WPS-09`) | Argon2id, AEAD für abgeleitete Dateien | `sealed_blob.rs` (`CSB1`) vorhanden [C] (Änderungsprotokoll: Teil A und B erledigt) | **weitgehend erledigt.** Argon2-Messung offen. |
| Ingest-Crate (`D-139`, `F0.6`) | in den Workspace aufnehmen | `crates/contextra-ingest/src` mit Formaten, Limits, Pipeline; in `members` [C] | **erledigt.** Fuzz-Targets und Limits prüfen. |
| GUI (`D-144`, `F1.9`) | aus dem Workspace | in `exclude` [C] | **erledigt.** |
| Graph (`D-134`, `F1.7`, `V5`) | nicht in `default-members`, Feature `graph` in `engine` | in `members` **und** `default-members` [C]; `engine` hat optionale Kante [C] | **offen.** Siehe R5. |
| Ports async-Index-Traits (`G-2`, `D-72`) | synchron | `VectorIndex::insert(tx: TxId, …)` und `TextIndex::search(query, k)` sind noch `async` (laut Engine-PLAN §3.4, nicht erneut geprüft) | **offen (V5/F3.7).** |

### 3.2 Größen (gemessen am HEAD)

| Crate | Zeilen `src` | `pub fn` gesamt | Zielwert laut Dokument |
| --- | --- | --- | --- |
| `contextra-engine` | 4 003 | 58 | ≤ 150 `pub fn` (AP-10), ≤ 17 000 Zeilen (AP-9) |
| `contextra-store` | 41 478 | 478 | ≤ 250 `pub fn` (WPS-13) |
| `contextra-vector` | 12 356 | 260 | Rückbau laut `F3.4` |
| `contextra-text` | 9 964 | 104 | — |
| `contextra-ports` | 6 940 | 65 | — |

Die Zählung ist eine grobe Grep-Zählung über `pub fn` und `pub async fn`. Sie dient dem Vergleich, nicht als Abnahmewert. Die Abnahme nutzt den Zähltest aus AP-10.

### 3.3 Befunde aus dieser Analyse, die in keinem Dokument stehen

- **B-1 Engine-Tests auf entferntem API.** Fünf Dateien in `crates/contextra-engine/tests/` rufen `begin_transaction()` auf, u. a. `invariant_isolation.rs`, `tx_recovery_and_erasure.rs`, `snapshot_isolation_fcw.rs`, `multi_index_transaction.rs`, `tx_fault_injection.rs`. Die Definition existiert nicht mehr. `Cargo.toml` hat `autotests = false`. Ob diese Dateien in einem `[[test]]`-Eintrag stehen, ist zu prüfen. Liegen sie nicht in der Liste, gehen sie im Gate verloren. Liegen sie darin, bricht der Test-Build. Der Befund ist **vor P1 zu klären**.
- **B-2 Store-Test rot.** Das Änderungsprotokoll (Store-PLAN §15, WPS-10) nennt „Store-Suite 632/633“ mit einem fehlschlagenden Test `test_concurrent_get_and_f…` (Name im Protokoll abgeschnitten). Dieser Test ist vor allen weiteren Store-Änderungen zu identifizieren und zu klassifizieren (Test- oder Produktfehler).
- **B-3 Gate-Widerspruch zu `TxBuffer`.** Siehe 3.1 und R2.
- **B-4 Engine-PLAN veraltet.** Engine-PLAN §3.1 beschreibt `transaction/` mit 1 461 Zeilen, `chunker/`, `extraction/`, `orchestration/`. Diese Verzeichnisse fehlen. Der PLAN-Basisstand `5b38220` liegt hinter dem HEAD `3b5fa56d1`. Der PLAN ist vor P1 zu aktualisieren (CLAUDE.md: „Widerspruch zwischen Plan und Code: Plan im selben Commit korrigieren“).
- **B-5 Dokumentdrift im Register.** `D-128` (`sync`) und `D-135` (`rank`) tragen `C ✗`, obwohl der Code die Verschmelzung zeigt. Der Marker ist zu aktualisieren, sobald R1–R4 beantwortet sind (eine Register-Änderung braucht Rückfrage).
- **B-6 Änderungsprotokoll und Statustabelle im Store-PLAN.** Die Tabelle in §3 führt WPS-11…14 als „nicht begonnen“. Das Protokoll §15 vom 10.12.2026 zeigt Fortschritt bei WPS-03, 04, 05, 06, 08, 09, 10. Die Tabelle ist zu synchronisieren.

---

## 4. Zielarchitektur nach der Verschmelzung

### 4.1 Schreibpfad [D] (SPEC §6.9, D-67, D-79, D-80, D-86, D-89)

```
Aufrufer
  │  DocumentWrite { collection, doc_key, chunks, source, acl_labels, expected_version }
  ▼
Engine::commit/   (lock-frei, außerhalb des Aktors)
  │  Validierung (Dimension, NaN/Inf, Größe, CollectionName, Fingerprint)
  │  Embedding oder pending-Markierung, kanonische Kodierung, BLAKE3-Inhalts-Hash
  │  UpsertPlan (NoOp | PutManifestOnly | ReplaceChunks) unter Snapshot-Pin
  │  -> PreparedCommit (ohne Slot-Vergabe)
  ▼
LsmStorage::submit_commit(CommitRequest::SubmitBatch{…})
  │  WAL-Writer-Aktor (einziger Schreiber der Log-Datei):
  │    1. FCW: expected_version des Manifests prüfen
  │    2. CommitSeq vergeben (I-WAL-1: strikt +1 je Segment)
  │    3. ChunkSlots vergeben (dicht, je (Tenant, Collection, Gen))
  │    4. MFW5-Frame schreiben, EIN fsync (spawn_blocking)
  │    5. Batch an Applier übergeben (gebundener Kanal, Backpressure D-55)
  ▼
EngineApplier::apply_batch(&DurableBatch)   (einziger Schreiber der Sichten)
  │  VisTable: ins_seq/ret_seq, has_vector-Bitmap
  │  Vektor-Tail (SQ8 + f32), Text-Tail, Filter-, ACL- und Taint-Bitmaps
  ▼
Publikation: visible_seq.store(seq, Release) + watch::Sender<CommitSeq>
  ▼
CommitOutcome::Committed(receipt) an den Aufrufer
```

Garantien: Abbruch der Aufrufer-Future ändert weder Schreiben noch Anwendung noch Publikation. Ein `apply_batch`-Fehler ist eine Invariantenverletzung und vergiftet live. Im Replay führt er zu `WalApplyFailed { seq }` ohne Überspringen.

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

### 4.3 Flush und Start [D] (D-69, §6.9 Start, §5.4 Phase A/B)

- **Flush bis `S`:** `FlushBarrier` → `WAL-Rotate(S)` → `freeze_delta(since, S)` → Segmente schreiben (Temp, `sync_all`, `rename`, `sync_dir`) → **ein** Manifest-Eintrag mit `applied_seq = S`.
- **Segmentkette:** Delta-Segmente werden an eine Kette gehängt. Laden „spätere gewinnt“ je Slot bzw. je `(Term, Slot)`. Ein Compaction-Job verdichtet die Kette (Merge-Faktor 4, Kettenlänge 8, Startwerte ohne Messung).
- **Start:** Manifest lesen → Segmente öffnen (Block-Prüfsumme beim ersten Zugriff) → `restore(&FrozenViews)` → WAL-Frames `> S` streamen → Lesefreigabe. **Kein** `scan_prefix` über Collection-Inhalte, kein JSON-Parse, kein HNSW-Aufbau vor der ersten Antwort.
- **Generationswechsel (`compact`):** Phase A (Hintergrund) schreibt Datensätze unter `g + 1` in eine Stage-SST. Phase B ist ein einziger `CompactCutover`-Frame, der den Wechsel atomar aktiviert. Der Aktor verwirft ihn bei `Conflict` oder `Erased`. Crash-Verhalten nach `D-149` (SPEC §5.4).

### 4.4 Löschung [D] (SPEC §5.2, §5.3, §5.5; D-01, D-34, D-98…D-102, D-125)

| Stufe | Wirkung | Mechanismus |
| --- | --- | --- |
| `delete` (Retire) | ab `CommitSeq` unsichtbar in allen Signalen | `Retire{slot}` je Chunk + `DeleteManifest` in einem Batch; `ret_seq` in `VisTable` |
| `erase` G1 (gated) | sofort unsichtbar, auch für ältere Snapshots | `erased_bitmap` in `QueryScope.allowed`, Pflichtprüfung auf Lesewegen, `StoreGate` auf Roh-KV |
| `erase` G3 (purge) | physisch aus aktiven Dateien entfernt | Flush + WAL-Rotation/Unlink, Neuschreiben betroffener Segmente ohne gelöschte Slots, Scanner mit Positivkontrolle (`D-102`) |
| Quarantäne | blockiert `Sealed` | `Pending { blocker: Quarantine }` bis Verwerfen oder Ablauf (`D-91`) |
| Leases | blockiert Löschung | `FileLeaseRegistry`, `Pending { blocker: Lease }` (`W-90`) |

**Wortwahl** (`D-101`): Antworten nennen eine Löschung nur mit `stage ∈ {retired, gated, purging, purged}`. Verbotene Formulierungen stehen in `tools/check_wording.py`.

### 4.5 Crate-Zielkanten [D] (SPEC §3.1)

| Crate | Ring | Zielkanten | Disposition | Erstes WP | Ist (Stand Kap. 3) |
| --- | --- | --- | --- | --- | --- |
| `types` | 0/B | — | umbauen (`D-126`) | `F1.3` | `bincode`/`sha2`-Reste zu prüfen |
| `ports` | 0/B | `types` | umbauen (`D-127`) | `V3E` | async-Index-Traits offen (G-2) |
| `sys` | 0/A | — | behalten (`D-129`) | `F1.3` | `durable.rs` übernommen |
| `simd` | 0/A | `types` (opt.) | behalten (`D-130`) | `F1.3` | — |
| `crypto` | 0/A | `ports`, `types` | umbauen (`D-131`) | `F1.6` | Argon2id-Messung offen |
| `vector` | 0/A | `simd`, `ports`, `sys`, `types` | umbauen (`D-132`) | `V1` | `TxBuffer`-Nutzung in `hnsw/` (R2) |
| `text` | 0/A | `ports`, `types` | umbauen (`D-133`) | `F2.4` | Scope-API (G-3) prüfen |
| `graph` | 0/A | unverändert, optional | zurückstellen (`D-134`) | `F1.7` | in `default-members` (R5) |
| `store` | 1/B | `crypto`, `ports`, `sys`, `types` | umbauen (`D-136`) | `V3E` | 478 `pub fn` (Ziel ≤ 250) |
| `checkpoint` | 1/B | `ports`, `sys`, `types` | umbauen (`D-137`) | `F1.5` | Hardlink-Reste prüfen |
| `infer-http` | 2/A | `ports`, `types` | umbauen (`D-138`) | `F0.2` | — |
| `ingest` | 2/A | `types` | umbauen und aufnehmen (`D-139`) | `F0.6` | im Workspace |
| `engine` | 3/C | `checkpoint`, `crypto`, `graph` (opt.), `ports`, `store`, `text`, `types`, `vector` | umbauen (`D-140`) | `V3E` | `rank` und `transaction/` entfernt |
| `contextra` | 4/C | `engine`, `ports`, `types`, `infer-http` (opt.), `ingest` (opt.) | umbauen (`D-141`) | `F0.2` | Fassade prüfen (≤ 20 `pub fn`) |
| `mcp` | 4/C | `contextra`, `types` | umbauen (`D-142`) | `F1.8` | drei Rechte-Stufen prüfen |
| `cli` | 4/C | `contextra`, `mcp` | ausbauen (`D-143`) | `F0.4` | Unterbefehle prüfen |
| `gui` | 4/C | — | zurückgestellt (`D-144`) | `F1.9` | erledigt |
| `testkit` | T | `ports`, `types` | behalten (`D-145`) | `V0` | Vertragstests dorthin (`D-127`) |

---

## 5. Verbindliche Invarianten

Jede Invariante braucht einen Test oder ein Gate, das bei Verletzung rot wird.

| ID | Aussage | Quelle | Prüfung |
| --- | --- | --- | --- |
| I-1 | `commit_seq` aufeinanderfolgender Frames im Segment ist strikt `+1`. Nach Fehler keine Wiederverwendung (Poison). | `I-WAL-1`, `D-81` | Proptest, Gapless-Test |
| I-2 | Sichtbarkeit: `visible(slot, s) ⇔ ins_seq ≤ s < ret_seq`. `NEVER = u64::MAX` verlässt `vis_table.rs` nie. | `D-68`, `D-79`, `D-94` | Differenzialtest T-11 gegen Referenzmodell |
| I-3 | `apply_batch` mit `seq ≤ applied_seq` ist No-op und `Ok` (Replay-Idempotenz). Eine Lücke ist `ApplyInvariantViolation`. | `I-PORT-2`, `D-90` | `replay_is_idempotent`, `apply_gap_is_invariant_violation` |
| I-4 | Genau ein `fsync` je Commit-Batch. | `D-67`, B-1 | `strace -c`-Gate, Zähler über `CrashVfs` |
| I-5 | Ein Dokument ist in allen Signalen sichtbar oder in keinem (atomar über Crash). | `D-67`, `D-49`, T-6 | Crash-Matrix je Absturzpunkt |
| I-6 | Slots sind dicht und append-only je `(tenant, col, gen)`. Wiederverwendung nur bei byte-gleicher Kodierung, gleichem Fingerprint und `has_vector`. | `D-68`, `D-88` | T-4 Churn, Property-Test |
| I-7 | Kein Index führt eigene Tombstones oder Versionsprotokolle. | `D-68` | Arch-Gate und Code-Review (Suche nach `tbs:`, `pl:`, `seq_log`) |
| I-8 | Löschung wirkt vor jedem Score: `allowed` schließt G1-gesperrte Slots aus. BM25-Statistik nur über `allowed`. | `D-100`, `D-125`(4) | Property-Test „Scores unabhängig von unzugänglichen Dokumenten“ |
| I-9 | ACL und Taint wirken vor Score und Top-k. | `D-54`, `D-71`, `D-125`(4) | T-20, Property-Test ACL |
| I-10 | `pin_current` lädt `visible` innerhalb des `active`-Locks. `gc_horizon = min(visible, active.min())` unter demselben Lock. | `D-83`, Loom L1 | Loom L1 |
| I-11 | Abgelaufene Pins liefern `SnapshotExpired { seq }`, nie Daten und nie ein leeres Ergebnis. | `D-103` | Frist-Test mit `ManualClock` |
| I-12 | `fsync`-EIO: `DurabilityOutcomeUnknown` für alle Commits des Batches, Handle vergiftet, kein Retry. | R-10, `D-56` | Fault-Tests `T-OUT-1…4` |
| I-13 | Keine verschluckten Fehler (`let _ =`, `.ok()`, nur `warn!`), besonders bei Schreiben und `fsync`. | `D-93`, R-1 | Gate `let_underscore_must_use` |
| I-14 | Zeit nur über `Clock`, Zufall nur über `Rng`, keine `HashMap` in Entscheidungslogik. | R-3 | Lint und Arch-Gate |
| I-15 | Lock-Rangordnung nach R-5 wird unter `debug_assertions` geprüft. | R-5 | Debug-Tests |
| I-16 | Ringe und Kanten entsprechen `capabilities.toml`. Kein Test-Feature gelangt in den Release-Baum. | §3.1, CLAUDE.md | `tests/arch` |
| I-17 | Vektoren gelten als Klartext: gleiche Löschkette, gleiche Verschlüsselung, nie in Logs. | `D-125`(1) | Log-Audit-Test, Typliste R-2 |
| I-18 | Ein `delete` ist keine physische Löschung. Antworten nennen nur die erreichte `stage`. | `D-101` | `tools/check_wording.py` |
| I-19 | Kein Commit wartet auf HNSW-Einbau. Der HNSW wird im Hintergrund nachgeführt. | `D-70` | T-18, Insert-Latenz-Gate |
| I-20 | Nach einem Restore liefert die Suche flach, bis ein fehlender HNSW-Snapshot neu aufgebaut ist. Die Suche bricht nicht ab. | `D-70`, §6.7 | Restore-Test |

---

## 6. Arbeitspakete

Die Phasen folgen SPEC §11 (`D-115`) und den `PLAN.md`-Schritten. Jede Phase nennt den Ist-Stand aus Kapitel 3. Was dort als „erledigt“ steht, wird nicht noch einmal gebaut, sondern über das Gate belegt.

### Phase P0: Baseline und Dokumentbereinigung (WP `V0`, Doku)

**Ziel.** Der Ausgangsstand ist belegt, Befunde B-1…B-6 sind geklärt, die Dokumente stimmen mit dem Code überein.

| Schritt | Inhalt | Test zuerst | Gate |
| --- | --- | --- | --- |
| P0.1 | Baseline auf HEAD `3b5fa56d1`: `tools/cc/gate.sh fast`, `cargo test --workspace --locked`, `cargo clippy` beide Läufe, `cargo deny check`. Roten Store-Test identifizieren und klassifizieren (B-2). | — | Liste roter Tests im PR-Bericht |
| P0.2 | B-1 klären: Für jede der fünf Engine-Testdateien entscheiden, ob sie gebaut wird. Wenn nicht: Migrations- oder Löschentscheidung nach R6. | `cargo test -p contextra-engine --locked --no-run` | Build der Engine-Tests grün oder dokumentiert ausgeschlossen |
| P0.3 | Dokumente synchronisieren (erst nach Rückfrage R1–R4): SPEC-Kopf (HEAD, Stand), `D-128`/`D-135`-Marker, Engine-PLAN §3 und Basis, Store-PLAN §3-Tabelle. | `tools/docs_consistency.py` rot, solange Stand und HEAD abweichen | `docs_consistency.py` grün |
| P0.4 | Formatentscheidung als Registereintrag (neue ID ab `D-150`, nie vorhandene IDs wiederverwenden): `store_format` 7, Begründung, Wirkung auf SPEC §5.1 und §6.3. | — | Registereintrag beschlossen, SPEC angepasst |
| P0.5 | Rot-Tests prüfen. `crates/contextra-engine/tests/v3e_red.rs` enthält bereits `vectors_survive_close_reopen`, `st36_lost_update_rejected`, `delete_document_removes_every_chunk_across_restart`, `get_and_explain_hidden_doc_is_not_found`, `bm25_scores_independent_of_hidden_docs`, `erase_and_recall_and_reembed_e2e`. Jeder muss aus dem genannten Grund rot sein, sonst ist er ein Befund. | — | Rotgründe im PR-Bericht |

**Fertig, wenn:** Baseline dokumentiert, B-1…B-6 als Befund im Fehlerinventar (`docs/fehlerinventar.md`) mit ID und Arbeitspaket eingetragen, `docs_consistency.py` grün.

### Phase P1: Commit-Pfad (WP `V3E`, kritischer Pfad)

**Ziel.** Jede Dokumentoperation läuft über genau einen `submit_commit`. Der Altpfad ist nicht mehr erreichbar, der Arch-Gate ist erfüllt.

#### P1.1 Manifest-Slot-Auflösung (G-1, AP-1)

**Problem [C/D].** SPEC §6.9 Schritt 1 verbietet Slot-Vergabe im Vorbereitungsschritt. Die Engine muss `chunk_slots` aber ins Manifest schreiben, bevor der Aktor Slots vergibt. Das Manifest liegt in `StagedOp::PutManifest` als fertige Bytes vor (`store/src/lsm/actor.rs`, Engine-PLAN §3.4, nicht erneut geprüft).

**Entscheidung nötig (R3).** Empfehlung **Option A**:

```rust
/// Verweis auf einen Slot im Manifest, aufgelöst vom Aktor vor dem Schreiben.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChunkSlotRef {
    /// Wiederverwendeter Slot aus der Vorversion (D-88).
    Existing(ChunkSlot),
    /// Index in das `PutChunk` desselben Batches; der Aktor setzt ihn auf den vergebenen Slot.
    New(u32),
}
```

Der Aktor löst `New(i)` gegen `CommitReceipt.slots` auf, **bevor** er den Frame schreibt. Er validiert, dass jedes `New(i)` auf ein `PutChunk` desselben Batches zeigt, sonst `Rejected(InvalidInput)`. Option B (Engine reserviert Slots) widerspricht SPEC §6.9 und ist ausgeschlossen.

**Test zuerst:** `manifest_slots_match_receipt` (rot, solange Manifeste ungültige Slots tragen).
**Fertig, wenn:** Test grün, WAL enthält nur aufgelöste Manifeste, `store_format` unverändert zu R1.
**Größe:** M.

#### P1.2 Commit-Schicht der Engine (AP-2)

**Ist [C]:** `engine/src/commit/{mod,prepare}.rs` vorhanden; Aufrufe in `collection/mod.rs` (4) und `engine.rs` (2). **Offen:** Prüfen, ob `insert`, `upsert`, `delete` ausnahmslos über `commit/` laufen und keine zweite Schreibfunktion existiert.

Soll-Schnittstelle (aus AP-2):

```rust
pub struct DocumentWrite {
    pub collection: CollectionName,
    pub doc_key: DocKey,                 // ≤ 256 Byte UTF-8 (G-5, SPEC §5.1)
    pub chunks: Vec<IngestChunk>,        // aus contextra-ingest, chunk_index deterministisch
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

**Abbildung `CommitOutcome → Result`** (`D-89`):
- `Committed(receipt)` → `Ok`
- `Rejected(e)` → `Err(e)`, inklusive `Conflict`, `Overloaded`, `ReadOnlyDegraded`
- `DurabilityOutcomeUnknown` → `Err(DurabilityOutcomeUnknown)`; der Dokumentstatus ist danach über `get` unter neuem Pin abfragbar.
- Abbruch der Aufrufer-Future ändert nichts am Commit.

**Regeln:**
- `ExpectedVersion::Any` liest die aktuelle Version unter Pin und setzt sie als `expected_version`. Ein FCW-Konflikt wird **nicht** automatisch wiederholt, sondern als `Conflict` gemeldet (`ST-36`).
- Upsert nutzt `UpsertPlan` aus `store::record` (`D-88`). Wiederverwendung nur bei byte-gleicher Kodierung, gleichem Fingerprint und `has_vector[slot]`.
- Delete liest das Manifest, schreibt `Retire` je `chunk_slot` und `DeleteManifest{expected_version}`.

**Test zuerst:** `st36_lost_update_rejected`, `delete_document_removes_every_chunk_across_restart`, Property „Atomarität je Dokument gegen Crash“.
**Größe:** L.

#### P1.3 Applier vollständig (AP-3)

**Ist [C]:** `EngineApplier` implementiert `apply_batch` und `freeze_at`. `views.rs` und `vis_table.rs` vorhanden. `cutover_tests.rs` vorhanden.

**Soll** (AP-3, `D-68`, `D-94`):

```rust
/// Sichtbarkeitstabelle; einziger Schreiber ist der Applier-Task.
pub(crate) struct VisTable {
    pages: Box<[OnceLock<Box<VisPage>>; 1024]>, // 4096 Slots je Page
    overflow: RwLock<Vec<Arc<VisPage>>>,
}

impl VisTable {
    /// Sichtbar in Snapshot s ⇔ ins ≤ s < ret. Ohne Eintrag: unsichtbar.
    pub(crate) fn visible(&self, slot: ChunkSlot, s: CommitSeq) -> bool;
    /// Lese-API liefert Option, nie den Sentinel NEVER (D-94).
    pub(crate) fn ins(&self, slot: ChunkSlot) -> Option<CommitSeq>;
}
```

Regeln je Op (`apply_batch`, §5.2 AP-3):
1. `PutRecord` → `ins_seq[slot] = seq`, Text-Tail tokenisieren, Filter-Bitmaps setzen.
2. `PutVector` → Vektor-Tail, `has_vector.insert(slot)`.
3. `Retire` → `ret_seq[slot] = seq`, `retired_slots += 1` für den Compaction-Auslöser (`D-95`).
4. `PutManifest` → ACL- und Taint-Bits für alle `chunk_slots` neu setzen, SUPERSEDES-Index.
5. `KvDelete` auf `dm:`-Schlüssel → Manifest-Spiegel entfernen.
6. Kein I/O. Keine Allokation unbegrenzter Größe.

**Test zuerst:** `vectors_survive_close_reopen` (ST-02), `replay_is_idempotent`, `apply_gap_is_invariant_violation`, Loom L-ENG-1, `live_state_equals_replay_state`.
**Fertig, wenn:** alle grün, ST-02 im Fehlerinventar geschlossen.

#### P1.4 Rückbau des Altpfads und Gate-Auflösung (AP-4, Gate V3E)

**Ist [C]:** `transaction/` fehlt. `TxBuffer` wird außerhalb des Stores noch verwendet (`graph/csr/visibility.rs`, `vector/hnsw/{staging,types,mod}.rs`). Die Engine-Tests (B-1) sind zu prüfen.

**Vorgehen:**
1. Entscheidung R2 einholen.
2. Bei „Gate = 0“: `vector/hnsw/staging.rs` auf eine eigene, store-unabhängige Staging-Struktur umstellen. Die Staging-Logik ist RAM-intern und braucht keinen Store-Typ. Analog `graph/csr/visibility.rs`. Das Gate wird auf `TxBuffer` im Workspace = 0 außer `store` geprüft.
3. Bei „nur sinkend“: Gate in `tests/arch` mit Obergrenze je Crate (Ist-Wert einfrieren), die nur sinken darf. Die Umsetzung wandert in `V1`/`V5`.
4. Engine-Tests (B-1): je Datei entscheiden: migrieren auf `submit_commit`-API oder mit Begründung entfernen. **Abschwächen oder Löschen ist ein Anti-Pattern nach CLAUDE.md und braucht Rückfrage R6.**

**Test zuerst:** Arch-Gate `TxBuffer-Nutzer außerhalb store = 0` (rot, solange Nutzer existieren); Rot-Probe je Gate (R-12).

#### P1.5 Gate V3E abnehmen

**Abnahme (SPEC §11):**
- `delete_document_removes_every_chunk_across_restart` grün
- `T-OUT-1` bis `T-OUT-4` grün (Outcome-Tests, `D-89`)
- Arch-Gate `TxBuffer` gemäß R2
- `E2E-1` mit `search` grün (MCP über Stdio)
- `one_fsync_per_document` (Zähler über `CrashVfs`) grün
- `v3e_red.rs` vollständig grün, keine `#[ignore]`-Marker ohne Verweis auf ein WP

---

### Phase P2: Sichten und Abruf (WP `V1`)

**Ziel.** Alle Signale nutzen denselben `QueryScope`. Vektor und Text laufen parallel. Der Snapshot-Pin hat eine Frist.

| Schritt | Ist [C] | Soll | Test zuerst | Gate |
| --- | --- | --- | --- | --- |
| P2.1 `QueryScope` | `search/scope.rs` vorhanden | Felder nach §2.1, Konstruktion einmal je Anfrage, alle Signale über `&QueryScope` (Zeigergleichheit) | `signals_share_one_scope` | grün |
| P2.2 Parallelität | `signals.rs` nutzt `rayon::join` | keine geteilten Mutable-Zustände, `rayon`-Pool fest | Loom-freier Stresstest, ≥ 50 Läufe | Hybrid-Gate |
| P2.3 Vektor-Signal | `vector/src/index.rs` nimmt `QueryScope` | `allowed ∩ has_vector`, HNSW([0,covered)) ∪ Flat([covered,next)) | `vector_signal_respects_seq` (A-01) | B-8, B-2 |
| P2.4 Text-Signal (G-3) | Text-Scope-API prüfen | `search(&TextQuery, &allowed)`, Statistik über `allowed` (`D-100`) | Property: Scores unabhängig von unzugänglichen Dokumenten | Property-Test |
| P2.5 Pin-Frist | `SnapshotGuard` mit `max_pin_age` | Wartungstakt 1 s widerruft, Zugriff → `SnapshotExpired` | `pin_expiry_mock_clock` | I-11 |
| P2.6 Fusion | `search/fusion.rs` vorhanden | eine RRF-Konstante, `select_nth_unstable` für Top-k | RRF-Bench 2×10k | ≤ 600 µs |
| P2.7 Ports-Altlast (G-2) | `VectorIndex`/`TextIndex` async | in V1 keine neuen Nutzer; Ersatz in P8 | Arch-Gate „keine neuen Nutzer alter Traits“ | — |

**Fertig, wenn:** E-V1…E-V3 (Schwellen aus §10.6) als Messung dokumentiert, Hybrid-Gate grün, A-01 und P-17 geschlossen.

---

### Phase P3: Segmente und verschmolzener Flush (WP `V4`)

**Ziel.** Flush schreibt Delta, Kaltstart liest Segmente, Kette bleibt beschränkt.

**Ist (Store-PLAN §15, Stand 10.12.2026, nicht erneut verifiziert):**

| WPS | Inhalt | Ist laut Protokoll |
| --- | --- | --- |
| WPS-02 | `CSG2`-Format, Manifest-`SegmentRef`, Golden-Fixtures, Fuzz | Format im Code (`csg2.rs`); Golden und Fuzz offen (Store-PLAN §3) |
| WPS-03 | Segmentleser, `restore`-Port, Open ohne Neuaufbau | `restore(&FrozenViews)` im Port, Open liest Segmente; mmap-Weitergabe offen |
| WPS-04 | Delta-Freeze, Flush-Kette | Delta-Flush und `freeze_delta` umgesetzt |
| WPS-05 | GC abgeleiteter Dateien | Mengendifferenz gegen Manifest-Referenzen umgesetzt |

**Schritte:**

| Schritt | Inhalt | Test zuerst | Gate |
| --- | --- | --- | --- |
| P3.1 | Golden-Fixtures `tests/fixtures/csg2_*` (Klartext und AEAD) mit `CHECKSUMS.blake3`, Fuzz-Target `fuzz_csg2_decode` ≥ 10 Min. ohne Panic | Golden-Roundtrip | Fuzz baut und läuft |
| P3.2 | Zero-copy-Lesepfad: `SealedMap`/`Bytes::from_owner` für Segmente in unverschlüsselten Stores (`D-42`). Verschlüsselte Stores lesen in Heap-Puffer. | `T-SEG-1 reopen_restores_views_from_segments` | Kaltstart-Gate B-7 ≤ 1 s bei 100k |
| P3.3 | Keine Überladung der Open-Phase: Arch-Zähler „0 Aufrufe `scan_prefix` im Open-Pfad“ | Arch-Test | grün |
| P3.4 | Kettenlänge ≤ 8, Merge-Faktor 4 (Startwerte) | `T-FLUSH-2 chain_merge_keeps_chain_le_8` | Messung E-ST1 |
| P3.5 | Flush-Kosten proportional zum Delta | `T-FLUSH-1 flush_cost_scales_with_delta` (100k Bestand, 100 Neuzugänge: geschriebene Bytes ≤ 10 × Delta) | Gate |
| P3.6 | Crash-Matrix Flush: Absturz nach Segmentschreiben vor Manifest, nach Manifest vor `sync_dir` | `CrashVfs`-Test je Punkt | grün |
| P3.7 | Verschlüsselungsumfang: abgeleitete Dateien in verschlüsselten Stores AEAD (E-2) | `T-ENC-1` umgedreht auf „keine Klartextterme“ | Test grün, SPEC §6.8 ergänzt (R4) |

**Messung E-ST1** (`D-117`): Flush-Dauer und RSS-Spitze für N ∈ {10k, 100k, 1M} × Delta ∈ {0,1 %, 1 %, 10 %}, Referenzhost R1.

**Fertig, wenn:** `T-SEG-1`, `T-SEG-2`, `T-SEG-3`, `T-FLUSH-*`, `T-13` (Neustart-Äquivalenz mit Sichten, 200 Anfragen bitgleich nach `kill -9`) grün.

---

### Phase P4: Löschkern über Segmente (WP `F1.2`)

**Ziel.** G1 und G3 wirken auf alle Dateien, inklusive Segmente. Scanner-Nachweis gilt für Segmente.

| Schritt | Ist [C/Protokoll] | Soll | Test zuerst |
| --- | --- | --- | --- |
| P4.1 | Purge-Phase 4 „G3-Neuschreiben“ in `erasure/purge_segments.rs` (Protokoll WPS-06, Teil 1) | Slots mit Nutzdaten im Scope neu kodieren, Vektor: Nullzeile, Text: keine Postings | `T-ERASE-SEG-1 erase_document_purges_vector_and_text_segments` |
| P4.2 | Crash-Matrix G3 (Protokoll Teil 2a) | — | `tests/core/wps_erase_segments.rs` grün |
| P4.3 | Leases (Protokoll Teil 2b, `W-90`) | — | `Pending { blocker: Lease }` getestet |
| P4.4 | Scanner-Nachweis für Segmente (`D-102`) | Positivkontrolle je Segmentart, Messart `Complete` für Schlüssel- und Slot-Prüfung | `T-SCAN-1` |
| P4.5 | `T-GATE-1 gated_slot_has_no_payload_in_segment` | Canary-Vektor im Rohbytescan nicht auffindbar | grün |
| P4.6 | `erase_rewrite_window` (5 s, `D-99`), Messung F3.6 | Ein Neuschreiben je Datei je Fenster | Messung |
| P4.7 | E2E-Gate `deletion_e2e` 3× stabil | — | `tests/e2e` |

**Fertig, wenn:** `T-SCAN-1` grün, `T-GATE-1` grün, `deletion_e2e` dreimal hintereinander grün, `Sealed` erst nach Nachweis.

---

### Phase P5: WAL-Hot-Path und Replay (WPS-07, WPS-08; WP `F3.2`)

| Schritt | Ist [Protokoll] | Soll | Gate |
| --- | --- | --- | --- |
| P5.1 WAL-Hot-Path (WPS-07) | offen laut Protokoll; Gate `strace` (Q6) | Handle je Batch, `spawn_blocking` für Write und `fsync` in einem Aufruf, `bytes::Bytes` durchgängig | `strace -c` zeigt ≤ 1 `fsync` je Batch |
| P5.2 Replay-Budget (WPS-08) | `ReplayBudgetExceeded { needed, limit }` statt `warn!` umgesetzt (E-4) | Flushschwelle `min(write_share, Budget/2)`, Untergrenze 64 KiB | `T-REPLAY-RSS-1` < 64 MiB bei 256 MiB WAL |
| P5.3 Replay-Apply (`D-90`) | `WalApplyFailed { seq }` | Im Replay fail-stop ohne Überspringen | Test |

**Hinweis.** `ReplayBudgetExceeded` ist eine neue Fehlervariante. Sie steht am Ende der Enum-Liste (R-6). Die Größenprüfung `size_of ≤ 24` bleibt zu prüfen.

---

### Phase P6: Schlüsselhülle (WPS-09; WP `F1.6`)

| Schritt | Ist [Protokoll] | Soll | Gate |
| --- | --- | --- | --- |
| P6.1 `keys.hdr` als einzige Schlüsselquelle | umgesetzt (Teil A) | `SALT`/`KDF` entfernt | `T-ENC-2 store_without_keys_hdr_rejected` |
| P6.2 Verschlüsselung der abgeleiteten Dateien | umgesetzt (Teil B: `sealed_blob.rs`, `CSB1`) | `.csg`, `actor_state`, `time_index` AEAD | `T-ENC-1` |
| P6.3 Argon2id-Messung | offen (SB-22, Q10) | ≤ 1 s auf R1, sonst m = 32 MiB | Messung |
| P6.4 `SecretString` | `LsmConfig::encryption_passphrase` mit `serde(skip)` | keine `String`-Passphrasen (`AU-S02`) | Typliste R-2 |

---

### Phase P7: Rückbau und API-Fläche (WPS-12, WPS-13, AP-9, AP-10; WP `V3R`, `F1.8`, `F1.5`)

| Schritt | Inhalt | Test zuerst | Gate |
| --- | --- | --- | --- |
| P7.1 Store-API | 478 `pub fn` auf ≤ 250 (WPS-13), nur Nutzung durch `engine` und Tests | Zähltest mit Schwelle 250 (rot) | Zähltest grün |
| P7.2 Engine-API | AP-10: `Engine::open`, `CollectionHandle::{insert, upsert, delete, get, search, recall, erase, explain}`, Rest `pub(crate)` | Zähltest `pub fn ≤ 150` (heute 58, Test prüft Obergrenze) | Zähltest grün |
| P7.3 Fremdmodule Engine (AP-9) | `extraction/`, `decay_controller.rs`, `orchestration/`, `hyperedge_worker`, `adapters/`, `backends.rs` sind laut Kap. 3 bereits entfernt. Restprüfung: Feature-Namen in `Cargo.toml` (`entity-extraction`, `auto-extraction-opt-out`, `graph-connectivity-health`, `reranking`). | `tests/arch`-Entfernungsliste | Feature-Liste leer |
| P7.4 `vector`-Rückbau (`F3.4`) | `partial_rebuild.rs`, `compat/` (laut Protokoll offen) | Arch-Test | `tests/arch` grün |
| P7.5 `checkpoint` (`F1.5`, `D-137`) | Hardlinks entfernen, Kopie über `sys` | Restore-Crash-Test (Kill während Restore ⇒ altes oder neues Verzeichnis, nie Mischung) | Test grün |
| P7.6 Abhängigkeiten (`R-7`) | `bincode` in `types`/`text`/`graph`, `sha2`, `docid-128` entfernen | `cargo deny check` mit `ignore = []` | grün |
| P7.7 `contextra`-Fassade (`D-141`) | ≤ 20 `pub fn` auf `Contextra`, Verwaltung über `admin()` | Zähltest | grün |

---

### Phase P8: Synchrone Ports und optionaler Graph (WP `V5`, `F3.7`, `F1.7`)

| Schritt | Inhalt | Test zuerst | Gate |
| --- | --- | --- | --- |
| P8.1 Index-Traits synchron (`D-72`, G-2) | `VectorIndex`, `TextIndex`, `GraphIndex` ohne `async`; `async` nur an Netz-I/O (`EmbeddingProvider`, `Reranker`) | Arch-Test: kein `block_on`, kein `tokio` in Ring 0 | `tests/arch` grün |
| P8.2 Graph optional (AP-14, `D-73`, `D-134`) | `contextra-graph` aus `default-members`; Kante in `engine` nur hinter Feature `graph` (Default aus). SUPERSEDES bleibt Manifest-Metadatum. | Build ohne Feature (rot, solange Pflichtkante) | Builds mit und ohne Feature grün |
| P8.3 Graph-Rückbau (`D-134`) | `community/`, `percolation`, `path_rag`, `hyperedge`, `cascade`, Feature `graph-connectivity-health` entfernen | `tests/arch` | grün |

**Rückfrage R5** vor P8.2, weil `default-members` das `capabilities.toml`-Gate berührt.

---

### Phase P9: Messung und Abnahme (WP `F4.1`, `F4.2`, `F2.5`)

- **Eval-Suite:** `contextra eval` mit Goldsets (`D-121`): deutscher Unternehmenskorpus mit 450 Fragen, mindestens 20 % ohne Antwort, mindestens 25 000 reale Chunks; Repo-Korpus mit mindestens 60 Fragen.
- **Freigabe:** Δ nDCG@10 ≥ −0,02 und Δ Recall@10 ≥ −0,02 (einseitiger gepaarter t-Test, α = 0,05), p95 ≤ +20 %. Unter 450 Fragen ist das Ergebnis `INVALID`.
- **Messlauf R1:** Alle Werte aus §10.6 (`flat_threshold`, `compact_retired_ratio`, `erase_rewrite_window`, Argon2id, Worker-Speicherlimit, Rerank-Latenz) per Experiment, mit Messart im Register.
- **E2E-Abnahme:** `E2E-0` bis `E2E-3` gegen das Release-Binary ohne Testfeatures auf Linux, macOS, Windows (`W-89`).
- **Pilot:** nach `F2.5` mit echten Daten (`D-76`).

---

## 7. Rückfragen vor Beginn

Nach CLAUDE.md sind diese Entscheidungen beim Nutzer einzuholen, bevor die jeweilige Phase beginnt. Die Empfehlung steht jeweils dabei.

| Nr. | Frage | Wirkung | Empfehlung | Blockiert |
| --- | --- | --- | --- | --- |
| **R1** | `store_format`: 6 (SPEC §5.1, `D-111`) oder 7 (Code, Store-PLAN E-1 vom 10.12.2026)? | Plattenformat, SPEC und Register müssen angeglichen werden | **7** bestätigen und als Registereintrag `D-150` festhalten. Der Store-PLAN nennt die Entscheidung bereits. | P0.4, P3 |
| **R2** | Gate V3E „`TxBuffer` = 0 außerhalb `store`“ (SPEC §11) oder „nur sinkend“ (Register)? | Umbau von `vector/hnsw/staging.rs` und `graph/csr/visibility.rs` vor V3E, oder Gate-Lockerung | **„= 0“ bis V3E**, weil `TxBuffer` ein Store-Typ ist und in RAM-Sichten nichts zu suchen hat. Staging in den Crates selbst umsetzen. | P1.4 |
| **R3** | Manifest-Slot-Auflösung G-1: Option A (`ChunkSlotRef`, Aktor löst auf) oder Option B (Engine reserviert Slots)? | Format des Manifest-Payloads, SPEC §6.9-Konsistenz | **Option A** (SPEC-konform). | P1.1, P1.2 |
| **R4** | Verschlüsselungsumfang abgeleiteter Dateien (E-2): in SPEC §6.8 aufnehmen, wie im Store-PLAN entschieden? | SPEC-Änderung, Garantiegrenze §5.5 Nr. 4 | **Ja** aufnehmen. | P3.7 |
| **R5** | `contextra-graph` aus `default-members` nehmen (D-134, F1.7)? | `capabilities.toml`, CI-Matrix | **Ja**, nur im Workspace. | P8.2 |
| **R6** | Die fünf Engine-Testdateien mit `begin_transaction` (B-1): migrieren, oder entfernen? | Abschwächung von Tests ist laut CLAUDE.md verboten | **Migrieren** auf `submit_commit`-API. Löschen nur nach ausdrücklicher Zustimmung. | P0.2, P1.4 |
| **R7** | Ersatz der async-Index-Traits (G-2) erst in V5, wie im Engine-PLAN? | Zeitplan | **Ja**, in P8. | P8.1 |

---

## 8. Gates und Messungen (Übersicht)

| Gate | Schwelle | Art | Phase |
| --- | --- | --- | --- |
| `fmt`, `clippy` beide Läufe | 0 Warnungen | CI | alle |
| `cargo test --workspace --locked` | grün | CI | alle |
| `cargo deny check` | `advisories.ignore = []` ab F1.5 | CI | P7 |
| `tests/arch` | Ringe, Kanten, `TxBuffer`, `unsafe`, `D-93`, `D-94`, `D-109`, `D-141` | CI | alle |
| `delete_document_removes_every_chunk_across_restart` | grün | Test | P1 |
| `T-OUT-1…4` (Outcome) | grün | Test | P1 |
| `one_fsync_per_document` / `strace -c` | ≤ 1 `fsync` je Batch | Test/Messung | P1, P5 |
| `st36_lost_update_rejected` | grün | Test | P1 |
| `vectors_survive_close_reopen` (ST-02) | grün | Test | P1 |
| Loom L1 (Snapshot-Registry) | grün | Loom | P1, P2 |
| Loom L2/L3 (Gate, Txn) | grün | Loom | P1 |
| Loom L-ENG-1/2 (Applier, Compaction) | grün | Loom | P1, P4 |
| Crash-Matrix §10.3 | grün je Absturzpunkt | Test | P3, P4 |
| `T-SEG-1…3`, `T-FLUSH-1…2`, `T-13` | grün | Test | P3 |
| Kaltstart 100k ≤ 1 s bis erste Antwort | ≤ 1 s | Messung | P3 |
| Insert-p99 10k vs. 100k | ≤ 1,5 × | Messung | P2 |
| Flat 20k × 384 p50 | ≤ 1 ms | Messung | P2 |
| RRF 2×10k | ≤ 600 µs | Messung | P2 |
| Hybrid 100k × 384 p50 / p99 | ≤ 2 ms / ≤ 8 ms | Messung | P2 |
| `T-REPLAY-RSS-1` | < 64 MiB | Test | P5 |
| Argon2id Ableitung | ≤ 1 s | Messung | P6 |
| `T-SCAN-1`, `T-GATE-1`, `T-ERASE-SEG-1` | grün | Test | P4 |
| `deletion_e2e` | 3× stabil | E2E | P4 |
| `E2E-0…E2E-3` | grün je Plattform | E2E | P9 |
| Zählung `pub fn` Store | ≤ 250 | Test | P7 |
| Zählung `pub fn` Engine | ≤ 150 | Test | P7 |
| Eval-Freigabe | Δ ≥ −0,02, p95 ≤ +20 % | Messung | P9 |

**Rot-Proben (R-12).** Jedes neue Gate wird im PR einmal absichtlich verletzt. Der rote Lauf steht im PR-Bericht.

---

## 9. Risiken und Rückfallstrategie

| Risiko | Wirkung | Gegenmaßnahme | Rückfall |
| --- | --- | --- | --- |
| R1 ungeklärt, Format entgleist | Migrationspflicht ab 1.0 | Vor P3 eine Entscheidung und einen Registereintrag | Format bleibt auf 6, Segmente als Nebenformat, bis entschieden |
| G-1 ungelöst | Manifest-Slots falsch, P1 nicht abnahmefähig | P1.1 als eigenes PR, Test zuerst | Engine vergibt Slots im Vorbereitungsschritt, Gate-Anpassung nur nach Registereintrag |
| Tests auf altem API bleiben unbemerkt aus | Gate V3E grün, obwohl Pfad ungetestet | B-1 als erster Schritt von P0 | — |
| `TxBuffer` in RAM-Sichten | Gate-Verstoß, unklare Ownership | R2 vor P1.4 | Gate auf „sinkend“ mit eingefrorenem Ist-Wert |
| Insert-Latenz durch Tokenisierung im Applier | Sichtbarkeit verzögert | Tokenisierung in Schritt 1 vorziehen, Messung Insert-p99 | Schreibbatch verkleinern |
| Zero-copy im verschlüsselten Store | Kaltstart langsamer | Heap-Puffer nur bei aktiver Verschlüsselung, Messung E-ST1 | Verschlüsselung der Segmente ausschalten, nur nach Registereintrag |
| Store-API 478 `pub fn` | Schwer wartbar, Bruch der Fassade | P7 nach P3–P6 | Bis 1.0 Zählschwelle anheben nur nach Registereintrag |
| Rotes Store-Test (B-2) | Basis unklar | P0.1 vor allem anderen | — |
| Async-Traits bleiben | Doppelte Abstraktion | P8 nach V1, keine neuen Nutzer | — |
| Messwerte nicht erreichbar | Ziel gerissen | Ziel bleibt Ziel, Messung ersetzt per Registereintrag (`D-117`) | Gemessener Wert wird neuer Default |

---

## 10. Definition of Done für das Gesamtprogramm

1. Alle Gates in Kapitel 8 sind grün auf Linux. Für `E2E-*` auf macOS und Windows (ab `F0.5`).
2. `v3e_red.rs` ist vollständig grün. Es gibt keine ungerechtfertigten `#[ignore]`-Marker.
3. `TxBuffer` gemäß der Entscheidung zu R2 geprüft.
4. Keine Datei im Repo enthält `begin_transaction`, `seq_log`, `pl:`/`tbs:`-Keys, `WalObserver`, SSI-Reste, `contextra-sync`, `contextra-rank`, `contextra-mvcc`.
5. `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md`, alle `crates/*/PLAN.md` und `docs/fehlerinventar.md` stimmen mit dem HEAD überein (`tools/docs_consistency.py` grün).
6. Messwerte stehen im Register mit Messart (`M`) und Fundstelle in `evidence/`.
7. Keine Löschaussage ohne Stufe (`stage`), keine Aussage „fälschungssicher“, keine Aussage „Checkpoint beweist Löschung“ (`D-75`, `D-101`, `A-22`).

---

## Anhang A: Befehle zum Nachprüfen der Befunde

```sh
cd /tmp/contextra

# Crate-Bestand und Workspace
ls crates/
grep -n "members\|exclude\|default-members" -A3 Cargo.toml

# Altpfad und Verschmelzung
ls crates/contextra-engine/src/transaction 2>&1
grep -rn "fn begin_transaction" crates --include=*.rs
grep -rln "begin_transaction" crates/contextra-engine/tests
grep -n "autotests" crates/contextra-engine/Cargo.toml

# TxBuffer außerhalb des Stores
grep -rln "TxBuffer" crates --include=*.rs | grep -v contextra-store

# Commit-Pfad
grep -rn "submit_commit" crates/contextra-engine/src --include=*.rs
grep -rn "impl CommitApplier" crates --include=*.rs

# Format
grep -rn "store_format" crates/contextra-store/src --include=*.rs | head

# Größen
for c in contextra-engine contextra-store contextra-vector contextra-text contextra-ports; do
  echo "$c: $(find crates/$c/src -name '*.rs' | xargs cat | wc -l) Zeilen, pub fn: $(find crates/$c/src -name '*.rs' | xargs grep -h 'pub fn\|pub async fn' | wc -l)"
done

# Plan-Stände
awk '/^## 15/{f=1} f' crates/contextra-store/PLAN.md | tail -n 12

# Baseline (P0.1)
tools/cc/gate.sh fast
cargo test --workspace --locked -q 2>&1 | tail -40
cargo deny check
```

## Anhang B: Quellen

| Quelle | Abschnitt | Verwendung |
| --- | --- | --- |
| `docs/SPEC.md` | Kopf, §0 Lesekarte, §1 | Rang, Stand |
| `docs/spec/01-auftrag-quellen.md` | §2 | Rangfolge |
| `docs/spec/02-architektur-regeln.md` | §3.1, §3.2, §3.3, §4 (R-1…R-12) | Crate-Karte, Rückbau, Regeln |
| `docs/spec/03-dokument-store.md` | §5.1…§5.5, §6.1…§6.9 | Dokumentmodell, Löschung, Commit-Modell |
| `docs/spec/04-ingest-abruf.md` | §7, §8 | Abruf, QueryScope (nicht im Detail gelesen) |
| `docs/spec/05-betrieb-ci-plan.md` | §10.2, §10.3, §10.4, §10.5, §10.6, §11 | Messgrößen, Gates, Arbeitsplan |
| `docs/ENTSCHEIDUNGEN.md` | Index, Namensraum, Supersede-Regel | Register-Struktur |
| `docs/entscheidungen/03-d66-d87.md` | D-66…D-70, D-71…D-78 | Verschmelzungskern |
| `docs/entscheidungen/06-rev13-entscheidungen.md` | D-106…D-148, Abschnitt Gates (`tests/arch`) | Rev. 13, Disposition je Crate |
| `docs/entscheidungen/07-rev13-widerspruchsregister.md` | W-46, AS-08 | Widersprüche |
| `CLAUDE.md` | Normative Quellen, Ablauf, Anti-Patterns | Arbeitsregeln |
| `crates/contextra-store/PLAN.md` | §1, §3, §10 (WPS-00…WPS-14), §10.2 (E-1…E-6), §15 | Store-Stand und Entscheidungen |
| `crates/contextra-engine/PLAN.md` | §1–§3, §5, §10 (AP-0…AP-15) | Engine-Zielbild und Pakete (Stand teilweise veraltet) |
| `crates/contextra-engine/Cargo.toml`, `Cargo.toml` (Workspace) | Abhängigkeiten, `autotests`, `members` | Gate-Prüfung |
| Repo-Code (`crates/*/src`) | siehe Kapitel 3 | Befunde [C] |
