# TASKS.md — Schrumpfendes Arbeitspaket-Backlog (Contextra)

> **Rev. 10 (2026-12-07, HEAD `55e121e26`):** Erratum `E-54` + `D-79`…`D-87` final entschieden (`MFW5` Klartext+AEAD mit `commit_unix_ms`, Schritt-2-Slot+Seq+FCW, WAL-Writer-Aktor → Applier-Task über `CommitApplier`, `t:{tenant}:c:{col_id}:r:{slot_be32}`, `OnceLock`-`VisTable`, `has_vector`-Bitmap, zweiphasiges Generationen-`compact()`, Rückbau Observer/SSI, explizites `contextra migrate`, Windows `DirSyncStatus`, GUI nach 1.0, `-F`-Clippy-Gate).
> **Rev. 9 (2026-12-05, HEAD `ad9f3cd99`):** Neue **Phase V** (vertikale Verschmelzung, `D-66`…`D-76`) vor `F0.3`; `F0.3` geht in `V3` auf. Norm `docs/SPEC.md` §6.9, Herleitung `docs/architektur-neuentscheidung-2026-12-05.md`.
>
> **Stand:** 2026-12-07 · **Basis-HEAD:** `55e121e26` · **Normative Quelle:** `docs/SPEC.md` §11 (MSA v4.2, Phasen `V`, `F0`–`F4`), Entscheidungen `docs/ENTSCHEIDUNGEN.md` Rev. 10 (`D-01`…`D-87`) · **Befundquellen:** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`, `docs/beratung-produktstrategie-2026-12-03.md` · **Archiv-Übernahmen:** `docs/archiv-extrakt-2026-11-10.md` (Commit `b0ec208dc`)
>
> **Pflegeregeln (Anti-Bloat):**
> 1. Immer **genau ein** Paket bearbeiten; Dateigrenzen des Pakets strikt einhalten (`AGENTS.md` Regel 10).
> 2. Nach Grün-Lauf von `./scripts/verify.sh` und grünem Paket-Gate das Paket **aus dieser Datei entfernen** (Zeile in der Crate-`PLAN.md` streichen) und als Einzeiler in `PROGRESS.log` protokollieren.
> 3. Neue Blocker oder entdeckte Bugs zuerst hier als eigenes Paket eintragen (Details als Zeile im Abschnitt „Arbeit“ der Crate-`PLAN.md`), dann Code ändern.
> 4. **Einziges Backlog.** Es gibt keine Crate-`TASKS.md` mehr. Diese Datei hält Pakete, Reihenfolge, Abhängigkeiten und Phasen-Gates; die Crate-`PLAN.md` hält je Crate die Teilaufgaben mit ID und Gate (Abschnitt „Arbeit“). „**Details:** `crate` `ID`“ verweist dorthin. Frühere Crate-Backlogs: `git show ad9f3cd99:crates/<crate>/TASKS.md`.
> 5. **Abnahme gegen das Produkt (R-11):** Ein Paket mit Nutzerwirkung gilt erst als fertig, wenn die betroffenen `E2E-*`-Tests (`docs/SPEC.md` §10.4) gegen das Release-Binary **ohne** Testfeatures laufen. **Rot-Probe (R-12):** Jedes neue Gate wird einmal mit absichtlich falschem Code rot gesehen.
> 6. **Alt-IDs:** `R0.1`…`R4.1` (MSA v3.2) leben als Inhalt der F-Pakete weiter; die Zuordnung steht am Ende dieser Datei.
>
> **Norm-Hinweis:** Das Fehlerinventar (Rang 5) fordert den Rückbau des „kompletten Erasure-Apparats“. `docs/SPEC.md` §5 + Erratum `E-34` (Rang 1) behalten den **schlanken G1/G3-Löschkern**; dieser Backlog folgt der SPEC.

---

## §0 Verifizierter Ist-Stand (HEAD `55e121e26`)

| Bereich | Stand |
| --- | --- |
| **Produkt** | **Teilweise benutzbar.** `contextra mcp` funktioniert mit `ollama`/`openai`/`none` (degradiert) + Fingerprint-Prüfung (`E-48`/`E-49`). Offen: CLI-Unterbefehle `ingest`/`search`/`delete` (`F0.4`) und atomare Chunk-Löschung (`V3`; heute `{id}:chunk:{i}`). |
| Build | `cargo check --workspace --all-targets --locked` grün. `contextra-db` und `contextra-infer-onnx` entfernt (`E-52`). |
| CI | nur `ubuntu-latest` (`.github/workflows/ci.yml`). |
| Clippy (`-D warnings`) | rot in `store`, `graph`, `text`, `engine`, `mcp`, `bench`, `contextra` (Zählung Rev. 7, ohne `db`). |
| Umgesetzt bis `55e121e26` | XXH3-MemTable-Sharding (`769521cd0`); MVCC `WP-03` + `U-02` (`m7_full_register_does_not_reject_disjoint_transactions` 1/1 grün am `55e121e26`); `BX-03` (`truncate_epoch` + fsync-Probe); Harness-Härtung (`2d53bbe65`, `BX-14/15/19/21/22`); `K-028`/Observer-Probe/nextest-Overrides (`55e121e26`, `BX-04..08, BX-20`); `MFW4` (per-Op CRC-32 in `wal/v4.rs`); `multi_get_at` im Store (`lsm/ops/read.rs:181`). |
| Offen aus Rev. 7–10 | `MFW5` (Batch-Frame Klartext+AEAD), `bloom_hash_id` (SSTable V5), `SealedMap` im Store, `multi_get_at`-Nutzung + `fuse_weighted` + `tokio::join!` (bzw. `rayon::join` ab `V5`) im Hybrid-Pfad, `FilterIndex` in der Engine; `bincode` in `types`/`text`/`graph`. |
| **Rev. 9/10 (HEAD `55e121e26`)** | 4–5 durable Commits je Insert (`A-05`), löschende Kompensation (`A-07`), zwei Sichtbarkeitsuhren (`A-01`), HNSW-Neuaufbau aus JSON bei jedem Öffnen (`A-13`), Vektor-Persistenz unverdrahtet (`A-14`), kein Flat-Pfad (`A-16`); Abhilfe Phase V (`D-66`…`D-85`). |
| Vorhandene Bausteine | `ModelFingerprint` (`crates/contextra-types/src/model_fingerprint.rs:33`), `ResourceBudget`/`TokenBudget` (`crates/contextra-types/src/types/budget.rs`, Default 2 GiB), `embed_batch` (`crates/contextra-infer-ollama/src/embedding.rs:133`). |
| Bekannte Messwerte (R1) | `evidence/bench-20261202T011303Z-b792f7f32/`: RRF 2×10k 11,46 ms · SSI 1000 Reads 97 µs · `range_scan` 3,83× `redb` · `mixed` 1,83× · `lsm_open_close` 50,5 ms · SST ungecacht 9,4 µs · Filtered 1 % 809 µs · Hyperedge 515 µs/Kante · `journal_append/append_always_sync` 5,77 ms. |

---

## Phase V — Vertikale Verschmelzung (`D-66`…`D-76`, Erratum `E-50`)

**Warum zuerst:** Ein Insert kostet heute 4–5 `fsync` (`A-05`), der Vektorindex wird bei jedem Öffnen aus JSON neu gebaut (`A-13`), Sichtbarkeit vergleicht zwei verschiedene Uhren (`A-01`), und die Kompensation löscht Daten (`A-07`). Jedes spätere Paket (Dokumentmodell, Löschkern, Filter, ACL, Packer) baut auf Commit, Sequenz und Slot auf. Herleitung: `docs/architektur-neuentscheidung-2026-12-05.md`; Norm: `docs/SPEC.md` §6.9.
**Pilotpfad (`D-76`, Prüfung Strategiepapier: `docs/architektur-neuentscheidung-2026-12-05.md` §4):** `V0` → `V1` → `V2` → `V3` → `F0.4` (Text/Markdown + minimaler PDF/DOCX-Worker aus `F2.1`) → `F2.3` Packer → `F2.4` ACL + Taint → **Pilot**. `V4`, `V5`, `F3.x` erst danach. LSM bis zum Pilot eingefroren außer Batch-Frame und `CommitSeq` je Batch.
**Phasen-Gate (bis Pilot, `V0`–`V3`):** B-1 (≤ 1 `fsync` je Commit), T-1/T-6/T-7a grün, `./scripts/verify.sh --workspace --nextest`. **Nach Pilot (`V4`/`V5`):** B-7 (Kaltstart 100k ≤ 1 s), T-13/T-14.

- **[ ] `V0` Rot-Tests der Hypothesen (nur Tests, kein Produktcode)**
  - **Scope:** `crates/contextra-engine/tests/`, `crates/contextra/tests/`, `crates/contextra-testkit/` (Modell)
  - **Depends on:** –
  - **Inhalt:** T-1 Property „jedes Signal liefert zu jedem `s = snapshot_seq()` exakt die Modellmenge; ein nach `s` eingefügtes Dokument belegt keinen Top-k-Platz“ (`A-01`); T-3 Snapshot über Neustart (`A-02`); T-7a gescheitertes Update (Fehler im Graph- oder Text-Commit injiziert) ⇒ alter Zustand in **allen** Signalen (`A-07`); T-7b Committed-Marker scheitert 3× ⇒ nie stilles `Ok` (`A-09`); T-8 zwei Mandanten, Rollback im zweiten (`A-10`); T-13 Neustart-Äquivalenz 200 Anfragen nach `kill -9` (`A-13`); T-14 korruptes Dokument ⇒ kein stilles Auslassen; T-15 `as_of`/TTL gegen Uhrmodell; T-17 gleiche Anfrage 1000× am selben `seq` unter Schreiblast byte-gleich; Subprozess-Zeugenprotokoll (`K-020`: Eltern assertieren ≥ 1 ACK vor Kill); `MFW5`-Klassifikationstests (`Torn`/`Ambiguous`/`Corrupt`). Messung (kein Gate): `fsync`-Zahl je Insert (`strace -c`), Open-Zeit und RSS-Spitze bei 10k/100k, Anzahl Intent-Keys nach N Inserts.
  - **Zusatz `PA-24` & `D7`-Triage (`D-83`, `D-87`):** Belegtest, der ohne Konfliktprüfung auf Dokumentebene eine Ghost-Chunk-Anomalie zeigt (zwei konkurrierende Upserts/Deletes desselben Dokuments; legitimiert FCW in `V3`); Triage und Übernahme der 4 realen Defektklassen aus `ad9f3cd99:crates/contextra-db/tests/` (`drop_collection`-Reste, Dimensions-Mismatch, Snapshot-Isolation, Orphan-Recovery) nach `crates/contextra/tests/`.
  - **Gate:** Jeder Test rot aus dem benannten Grund **oder** begründet widerlegt; Ergebnis je Hypothese in `KNOWLEDGE.md` (`K-033`…).

- **[ ] `V1` `CommitSeq`, `QueryScope`, Flat-Scan (`D-66`, `D-70`, `D-71`, `D-79`)**
  - **Scope:** `crates/contextra-types/` (`CommitSeq` ohne `From<u64>`/`From<TxId>`, `ChunkSlot`, `QueryScope`), `crates/contextra-mvcc/src/snapshot.rs` (gelocktes `pin_current`/`gc_horizon` + Loom L1), `crates/contextra-ports/src/vector_index.rs` (`search_at`-Default und `search` ohne Sequenz entfernen), `crates/contextra-vector/src/flat/` (neu), `crates/contextra-simd/` (SQ8-Scan-Kernel), Aufrufer in `crates/contextra-engine/`
  - **Depends on:** `V0`
  - **Inhalt:** `CommitSeq` und `TxId` ohne Umwandlung; Store gibt `CommitSeq` je Batch aus; gelocktes `SnapshotRegistry::pin_current` (Loom L1); alle Lese-APIs nehmen `&QueryScope`; exakter SIMD-Scan über SQ8 + f32-Rescoring `max(2k, 64)`, prüft `allowed` direkt; HNSW als Hintergrund-Beschleuniger: Suche = `HNSW(covered) ∪ Flat(tail)`, Start antwortet flach, bevor der Graph fertig ist; `contextra-rank` geht in `engine/src/search/fusion/` auf (`D-77`), `ProvenanceRecord` nach `types`; RRF-Default `1.0 / 0.65 / 0.35` als **eine** Konstante statt vier Stellen `1/3` (`A-21`); Arch-Gate „kein `u64::MAX` im Query-Pfad“.
  - **Gate:** `./scripts/verify.sh --workspace`; `loom` L1 grün; B-8 Flat 20k×384 p50 ≤ 1 ms, 1 %-Filter ≤ 150 µs; T-18 Flat gegen Brute Force Recall 1,0.

- **[ ] `V2` `ChunkSlot` und Sichtbarkeitstabelle (`D-68`, `D-79`)**
  - **Scope:** `crates/contextra-engine/src/collection/` (Slot-Zähler, `OnceLock`-`VisTable`), `crates/contextra-vector/src/hnsw/{seq_log,vector_index_impl,types,deletion}.rs`, `crates/contextra-text/src/inverted/`
  - **Depends on:** `V1`
  - **Inhalt:** dichte append-only Slots; inhaltsgleiche Chunks behalten beim Ersetzen ihren Slot; `OnceLock`-`VisTable` (4096 Slots/Page, 1024 Pages inline, ohne `arc-swap`, `ins`/`ret` zwingend mit `NEVER = u64::MAX` initialisiert) als einzige Sichtbarkeit; HNSW, Flat und Text indizieren über Slots; `seq_log.rs`, `deleted_nodes`, `tbs:` entfernen; Update = neuer Slot + `Retire`.
  - **Gate:** T-1 grün; T-11 Differenzialtest; T-4 Churn 10⁵: RSS beschränkt, Suche bei 10⁶ Retires ≤ 1,2× frisch (B-2).

- **[ ] `V3` Ein Commit (`MFW5`), WAL-Writer-Aktor → Applier-Task (`CommitApplier`), Dokument-Manifest, explizite Migration (`D-67`, `D-74`, `D-49`, `D-79`…`D-83`, `D-86`, `D-87`; übernimmt `F0.3`)**
  - **Scope:** `crates/contextra-ports/` (`CommitApplier`), `crates/contextra-store/src/{wal,lsm/ops}/` (`MFW5` Klartext+AEAD mit `commit_unix_ms` + `WalCheckpoint.retired_hwm_seq`, Streaming-Replay, 3-Wege-Tail-Klassifikation, WAL-Writer-Aktor + Applier-Task, `TimeIndex`), `crates/contextra-engine/src/{transaction,collection}/`, `crates/contextra-mcp/src/{server_tools,tools_crud}.rs`, `crates/contextra-cli/src/{migrate,wal}.rs`, `crates/contextra-types/` (`CollectionId`, `GenerationId`, Datensatzformat, `NeedsMigration`, `WalTailAmbiguous`), Fixtures unter `crates/contextra-engine/tests/fixtures/`
  - **Depends on:** `V2`
  - **Inhalt:** Vorbereiten (slot-los) → WAL-Writer-Aktor (FCW auf Dokument-Manifest-`expected_version`, Vergabe `CommitSeq`, `commit_unix_ms` + dichte `ChunkSlot`s je `(TenantId, CollectionId)`, `MFW5`, ein `fsync`) → Applier-Task über `CommitApplier` (rein synchron, inkl. `has_vector`-Bitmap) → Publizieren (`watch<CommitSeq>`); Rückbau `transaction/{intent,compensating_actions,cleanup,db_transaction_commit,db_transaction_rollback}.rs`, Intent-Recovery, `WalObserver`/`ObserverRegistry`, SSI (`ssi.rs`, `committed.rs`, `ReadSet`), `commit_mutex`/`LeaderCancelGuard`/`truncate_epoch`/`prepare_batch`; Datensatz `t:{tenant}:c:{col_id}:r:{slot_be32}` binär, Text einmal, kein Vektor; Dokument-Manifest `t:{tenant}:c:{col_id}:dm:{doc_key}` mit `chunk_slots` + `gen`, idempotentes `upsert`; MCP/CLI bündeln bis 64 Dokumente/4 MiB; explizite Migration `contextra migrate` (Alt-Schema `{id}:chunk:{i}`, JSON-Dokumente, Intent-Keys) mit Checkpoint davor und gestreamter Intent-Auflösung; ~~`contextra-mvcc` → `store/src/txn/`~~ **Umzug erledigt (`E-55`)**, `contextra-sync` → `store/src/sync.rs` (`D-77`).
  - **Gate:** B-1 ≤ 1 `fsync` je Commit; Loom L2/L3 grün; T-6 Crash je Absturzpunkt; T-7a grün; `MFW5`-Klartext/AEAD + Legacy `MFW2`/`3`/`4` + 1-GiB-RSS-Gate (< 64 MiB); `E2E-1` grün; Migrationsfixture alt → neu; Ingest ohne Embedding ≥ 2000 Chunks/s (R1).

- **[ ] `V4` Verschmolzener Flush (`FlushBarrier`), Segmente, Start ohne Neuaufbau (`D-69`, `D-70`, `D-80`, `D-84`) — nach dem Pilot (`D-76`)**
  - **Scope:** `crates/contextra-store/src/{manifest,lsm}/` (Manifest-Eintrag mit Segmenten und `applied_seq`), `crates/contextra-vector/src/{persistence,segment}/` (Vektorsegment, HNSW-Snapshot mit `covered`; `durable.rs` → `contextra-sys`; ungenutzte Persistenzteile löschen), `crates/contextra-text/src/` (Posting-Segmente, Merge), `crates/contextra-engine/src/collection/mod.rs` (`load_index` entfernen), `crates/contextra-checkpoint/` → `crates/contextra-store/src/checkpoint/` (Segmente klonen, `D-77`)
  - **Depends on:** `V3`
  - **Inhalt:** `FlushBarrier` durch die Pipeline (`WAL-Rotate(S) → FreezeAt(S)`); ein Flush schreibt SST, Vektor-, Text-Segment, Sichtbarkeitstabelle und optional den HNSW-Snapshot unter einem Manifest-Eintrag; Start = Manifest + `mmap` + Streaming-WAL-Tail; HNSW-Hintergrundaufbau parallel, Suche bis dahin flach; Prüfsumme je Block lazy (`V-14`); SQ8 Default.
  - **Gate:** B-7 Kaltstart 100k ≤ 1 s bis erste Antwort; T-13, T-14; Crash-Test je Flush-Schritt; Golden-Fixtures je Segmentformat; Insert-p99 10k vs. 100k ≤ 1,5×.

- **[ ] `V5` Synchrone Index-Traits, Graph-Feature (`D-72`, `D-73`) — nach dem Pilot (`D-76`)**
  - **Scope:** `crates/contextra-ports/` (Index-Traits), `crates/contextra-{vector,text,graph,engine}/`, `crates/contextra/`, `crates/contextra-cli/`, `Cargo.toml`, `capabilities.toml`
  - **Depends on:** `V4`
  - **Inhalt:** `VectorIndex`/`TextIndex`/`GraphIndex` synchron; Rechen-Pool; `rayon::join` für Signale; `block_on` entfernen (`A-18`); `contextra-graph` optional hinter `graph`.
  - **Gate:** Build und Tests mit/ohne `graph`; Arch-Gate „kein `block_on`/`tokio` in Ring 0“; B-3 zählender Allocator.

---

## Phase F0 — Durchstich (ein benutzbares Produkt)

**Phasen-Gate:** `E2E-0` (ohne PDF/DOCX) auf Linux, macOS, Windows grün; `E2E-1` (mit `search`) und `E2E-2` grün; CI-Matrix grün.

> **Teilung `F0.2` (2026-12-05):** Am HEAD kompiliert `infer-ollama` nicht (13 Fehler lib, 55 Tests) und `infer-onnx` löst `ort` rc.15 auf (rustc 1.92 > 1.89). Reihenfolge, je ein Zyklus; das Gate von `F0.2` gilt nach `F0.2d`:
> - `F0.2b-R` Rest aus `F0.2b` (Regel 3): Kompatibilitäts-Fixture mit Datenverzeichnis des Stands `420a6e176`, das der neue Code mit und ohne Embedder öffnet. Offen außerdem: Nachholen läuft nur einmal beim Start; ein während der Sitzung zurückkehrender Provider wird nicht erneut versucht. Scope: `crates/contextra-engine/tests/`, `crates/contextra-mcp/src/degraded.rs`.
> - `F0.2c` Fingerprint je Collection, `ModelMismatch`. Gate: „Abweichung ⇒ `ModelMismatch`, nichts geschrieben“.
>   - Befund (2026-12-05): `ContextraError::ModelMismatch` (SPEC R-6) fehlt am HEAD. Scope-Erweiterung `F0.2c`: `crates/contextra-types/src/error{,_dto}.rs`, `crates/contextra-engine/src/collection/`, `crates/contextra-mcp/src/`, `crates/contextra-cli/src/mcp.rs`. Gate zusätzlich: `verify.sh --workspace` (types).
> - `F0.2d` `infer-onnx`: entfällt, `contextra-infer-onnx` ist entfernt (`E-52`).

- **[ ] `F0.2` Inferenz-Anbindung `contextra-infer-http`, Provider-Fabrik, Fingerprint, degradierter Modus (`D-48`, `D-85`, `D-86`; `F0.2a`/`b` erledigt, offen `F0.2b-R` & `F0.2c`)**
  - **Scope:** `crates/contextra-infer-http/`, `crates/contextra-mcp/src/config.rs`, `crates/contextra-mcp/Cargo.toml`, `crates/contextra-cli/`, `crates/contextra-types/src/error{,_dto}.rs`, `crates/contextra-engine/src/collection/`
  - **Depends on:** `F0.1`
  - **Inhalt:** Dialekte `ollama` und `openai` (llama.cpp, vLLM, LM Studio, LocalAI); `embed_batch` (Default 32); Circuit-Breaker bleibt (`contextra-infer-onnx` endgültig entfernt per `E-52`/`D-85`). Fingerprint je Collection über `ModelFingerprint` (`{provider, model, dim, normalize, model_digest?}`); Abweichung ⇒ `ModelMismatch` (`F0.2c`). Ohne Provider: Start, BM25-only, `degraded: ["vector"]`, Chunks `embedding: pending` (`has_vector = false`, `D-86`), Nachholen beim nächsten Start oder bei Rückkehr des Providers in der Sitzung (`F0.2b-R`). **Details:** `infer-http`, `tests/arch` `WP-ARCH-02`.
  - **Gate:** `E2E-2` grün; Test „Fingerprint-Abweichung ⇒ `ModelMismatch`, nichts geschrieben“; `./scripts/verify.sh -p contextra-infer-http -p contextra-mcp`; `cargo tree` zyklenfrei.

- **[ ] `F0.3` Dokumentmodell mit atomaren Chunks + Migration (`D-49`) — in `V3` aufgegangen (Rev. 9); Inhalt gilt dort mit `ChunkSlot` statt `xxh3`-Chunk-ID**
  - **Scope:** `crates/contextra-engine/src/collection/` (Dokument-API, Manifest), `crates/contextra-mcp/src/{server_tools,tools_crud}.rs`, `crates/contextra-types/` (Schlüsselformat `dm:`), Migrationsfixture unter `crates/contextra-engine/tests/fixtures/`
  - **Depends on:** `F0.1`
  - **Inhalt:** Manifest `t:{tenant}:c:{col}:dm:{doc_key}` (`content_hash`, Chunk-Liste, Quelle, ACL-Labels, Fingerprint, `version`); `insert`/`upsert`/`delete` je Dokument **eine** Transaktion; `upsert` mit gleichem `content_hash` = No-op; Chunk-IDs `xxh3_64(tenant ‖ col ‖ doc_key ‖ chunk_index)` mit Kollisionsprüfung; `contextra_upsert` → `col.upsert()`; einmalige Migration des Alt-Schemas `{id}:chunk:{i}` über `source_id`. **Details:** `engine` (neues WP), `mcp` `WP-02a/03`.
  - **Gate:** `E2E-1` grün (mit `search`); Crash-Test je Absturzpunkt der Dokument-Transaktion (`CrashVfs`, Regel 4); Migrationsfixture alt → neu (Regel 3).

- **[ ] `F0.4` `contextra-cli` + `contextra-ingest` (Text) (`D-48`, `D-50`)**
  - **Scope:** `crates/contextra-cli/` (neu, Binary `contextra`), `crates/contextra-ingest/` (neu; nur `limits`, `ir`, `extractor`, `registry`, `pipeline`, `detect` (Text), `formats/text/{txt,markdown,encoding}`, `chunking/prose`), `Cargo.toml`, `capabilities.toml`, `docs/SPEC.md` §3.1 + Anhang A
  - **Depends on:** `F0.2`, `F0.3`
  - **Inhalt:** Unterbefehle `mcp`, `ingest <pfad>`, `search`, `delete`, `doctor`; `contextra-mcp` wird reine Bibliothek (Stdio bleibt einziger Transport, Regel 7). Ingest-Module aus `b0ec208dc` nach `docs/archiv-extrakt-2026-11-10.md` §2.1, Tests und Fixtures zuerst. Chunker v1: 300/450/60 Wörter, Überlappung nur bei Fließtext, `heading_path`, `section_id`. Stdio-Server drain-/flush-korrekt (4 rote Tests, Ursache je Test). **Details:** `mcp` `WP-04`.
  - **Gate:** `E2E-0` ohne PDF/DOCX grün auf drei OS; Chunker-Golden-Tests; Ingest Markdown ohne Embedding ≥ 2000 Chunks/s (R1).

- **[ ] `F0.5` CI-Matrix drei OS, Runner fail-closed, Fuzz-Manifeste (`D-57`, `M-01`, `M-03`, `M-04`, `B-04`, `D-38`) — *parallel zu F0.1–F0.4 möglich*
  - **Scope:** `.github/workflows/ci.yml`, `tools/{contextra_bench_all,bench_micro,bench_overnight,bench_verify}.py`, `tools/tests/`, `crates/{crypto,mcp,text,vector}/fuzz/Cargo.toml`
  - **Depends on:** –
  - **Inhalt:** Matrix `ubuntu-latest`, `macos-latest`, `windows-latest` je PR (Build, Tests, `E2E-0`); `[profile.bench]` behält `overflow-checks = true` (`D-87`); CI-Ablaufdatum-Check für `deny.toml` (`Audit F-28`); `#[ignore = "<WP-ID>: <Grund>"]`-Zähler-Gate (`Audit F-17`); `tests/arch` prüft auch `build-dependencies` und `benchmarks/` (`Audit F-20`); `competitive_kv` auf feste Batch-Parität mit `redb` deckeln (`BX-10/13`); Nutzerpfad-Anonymisierung in Tools/Evidenz (`F8`/`BX-18`); Pflicht-Benches (`hybrid_query_bench`, `bloom_probe`, `hnsw_search_concurrent`, `bm25_query_*`; `ssi_validation_by_history_len` entfällt per `D-83`); Fuzz-Manifeste ohne `[lints] workspace = true`-Bruch. **Details:** `bench` `WP-B-02a/b`, `WP-B-06`; `crypto` `WP-03`; `text` `WP-01`; `vector` `WP-01`; `mcp` `WP-01`.
  - **Gate:** CI grün auf drei OS; `python3 -m pytest tools/tests -q`; `cargo fuzz build` für alle 19 Targets; Re-Parse von `bench-20261202…` zeigt `store` 19+6, `db` 14+1, `graph` 3+1, `mcp` 4, `engine` 1, `contextra` 1, `testkit` 1.

---

## Parallelspur GUI (`D-65`, `D-85`, zurückgestellt nach 1.0)

- **[ ] `G.1` Lesen** *(Code fertig: Suche, Dokument, Statusleiste, `GUI-A1`/`GUI-A2` grün; offen: CI drei OS über `F0.5`, Bench, `E7`)* — **Scope:** `crates/contextra-gui/`, `crates/contextra-cli/`, `.github/workflows/ci.yml` · **Depends on:** Nach 1.0 mit Advisory-freiem `eframe` (`D-85`), `F0.5` · **Details:** `crates/contextra-gui/PLAN.md` · **Gate:** `GUI-A1`, `GUI-A2`.
- **[ ] `G.2` Löschen** — **Scope:** `crates/contextra-gui/`, `crates/contextra-engine/src/erasure/` (Dokumentzahl) · **Depends on:** `G.1`, `V3`, `F1.2` · **Gate:** `GUI-A3`, `GUI-A4`.
- `G.3` (Agent-Intents) ist endgültig verworfen (`D-85`).

---

## Phase F1 — Korrektheit

**Phasen-Gate:** Clippy 0; Crash-Matrix `docs/SPEC.md` §10.3 grün; `deletion_e2e` 3× stabil; `cargo deny` ohne Ausnahme.

<<<<<<< HEAD
- ~~`F1.0` MVCC `WP-03` abschließen~~ — **entfällt (`D-83`: `U-02` am `HEAD 55e121e26` grün, SSI entfällt in `V3`).**
=======
- **[ ] `F1.0` MVCC `WP-03` abschließen (`D-40`, Erratum `E-45`) — *ruht bis `PA-24` (`V0`); entfällt, wenn SSI gelöscht wird (`D-77`)***
  - **Scope:** `crates/contextra-store/src/txn/` und `crates/contextra-store/tests/txn/` (Crate `contextra-mvcc` aufgelöst, `E-54`)
  - **Depends on:** –
  - **Inhalt:** Restteil von `WP-03` (A und B committet: `5e6017a09`, `64753b794`) laut `git show ad9f3cd99:crates/contextra-mvcc/TASKS.md`.
  - **Gate:** `./scripts/verify.sh -p contextra-store`; `RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --test loom_txn --locked` grün.
>>>>>>> origin/store/v3-mvcc-to-txn

- **[ ] `F1.1` Clippy-Nullstand (`G-01`, `D-85`)**
  - **Scope:** `crates/contextra-{store,graph,text,mvcc,engine,mcp}/`, `crates/contextra/`, `benchmarks/contextra-bench/` (mechanische Lint-Fixes, je Crate ein PR)
  - **Depends on:** –
  - **Inhalt:** Reihenfolge `mvcc` → `text` → `store` → `engine` → `mcp` → `contextra`/`bench` → `graph` (zuletzt, Feature `graph`); `indexing_slicing`, Truncation-Casts, `HashMap`→`BTreeMap`, `std::env`/`Instant`/`thread_rng` → Ports; `TenantId::new` → `try_new`; keine pauschalen `allow`. Verbindliches Gate: `-F`-Clippy-Integritätsgate (`D-85`). **Details:** `crates/<crate>/TASKS.md` `WP-G1`/`WP-01`.
  - **Gate:** `cargo clippy --workspace --all-targets --locked -- -D warnings` = 0 und `cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` = 0.

- **[ ] `F1.2` Löschkern fertig, `EraseTarget::Document` (`docs/SPEC.md` §5, `D-34`, `P-08`, `M-08`)**
  - **Scope:** `store`, `engine`, `ports`, `types`, `text`, `vector`, `graph`, `contextra`, `testkit`, `mcp/tools_erase.rs`
  - **Depends on:** `F1.1`, `F0.3`
  - **Inhalt:** `KernelStoreScanner` (`K-51`/`ResolvedScope`), lazy `Journal::open` (≤ 64 KiB), dynamische `expected_layers`; `TextErasure`/`HnswErasure` (Leak-Fix + on-disk Compact-Save/Unlink)/`GraphErasure` in `LayerRegistry` (**Rev. 9:** nach `V4` = Segmente ohne retirierte Slots neu schreiben, Sichtbarkeit über die gemeinsame Tabelle); `drop_collection` crash-resumierbar; `EraseTarget::Document` löst die Chunk-Liste über das Dokument-Manifest auf; Ursache von `test_tdel_1` (60-s-Hang) und `test_tenant_drop_collection_…` per Repro beheben; `INV-FSYNC-1` + `docs/erasure/13-contextra-testkit.md` (oder Verweise entfernen). **Details:** `store` `WP-E0`, `vector` `WP-02`, `text` `WP-02`, `engine` `WP-00b`, `contextra` `WP-03`, `testkit` `WP-TK-02`.
  - **Gate:** `./scripts/verify.sh --workspace --nextest`; `deletion_e2e` 3× stabil.

- **[ ] `F1.3` Fundament `sys`/`types`/`ports`: Fehlervarianten, `FsClass`, Windows (`R-4`, `R-6`, `D-04`, `D-07`, `D-09`, `D-57`, `D-84`)**
  - **Scope:** `crates/contextra-{sys,types,ports}/`
  - **Depends on:** `F1.1`
  - **Inhalt:** `ContextraError ≤ 24 B` + `Poisoned`/`DurabilityOutcomeUnknown`/`DirSyncUnavailable`/`AlreadyLocked` + `Overloaded { retry_after_ms }`, `ReadOnlyDegraded`, `ModelMismatch(Box<…>)`, `UnsupportedFilesystem { class }`, `NeedsMigration`, `WalTailAmbiguous`; kanonisches `CollectionName` (`1..=64` ASCII `[a-zA-Z0-9_-]`, `Audit F-14`, `D-87`); kanonisches `DurabilityMode`; `DirLock` (`File::try_lock`, kein Unlink-on-Drop), `write_atomic`, `sync_dir` → `Result<DirSyncStatus>` (`Synced | UnsupportedOnPlatform`, kein Self-Poisoning auf Windows, `D-84`), `PlatformCaps`; Miri-Isolation `fsync` (Nightly gepinnt). `FsClass` aus Archiv `contextra-durable-fs/src/lib.rs:50-110` **plus** echte Erkennung (Linux `statfs` `f_type`, macOS `f_fstypename`, Windows `GetDriveTypeW`/`GetVolumeInformationW`), Ablehnung Netz/FUSE/Cloud-Sync/exFAT/FAT; Windows-Rename `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`; Löschen gemappter Dateien erst nach Drop des letzten Halters (`Pending`). **Details:** `types` `WP-03/04`, `sys` `WP-02`, `ports` `WP-04`.
  - **Gate:** `./scripts/verify.sh --workspace`; `miri__sys__{sb,tb}` grün; Tests auf drei OS inkl. „Löschen unter lebender Map“ und „Windows `DirSyncStatus` ohne Poison“ (`D-84`).

- **[ ] `F1.4` Store/WAL: SSTable V5, ENOSPC, `encryption-at-rest` entfernen, Hygiene (`B-05`, `B-06`, `D-01`–`D-06`, `D-41`, `D-55`, `D-85`)**
  - **Scope:** `crates/contextra-{store,vector,testkit}/`, `crates/contextra-checkpoint/` (nur Folgeanpassungen), `Cargo.toml`
  - **Depends on:** `F1.3`, `F0.5`
  - **Inhalt:** ENOSPC ⇒ `ReadOnlyDegraded` (Reads und `erase` laufen weiter); SSTable **V5** mit `bloom_hash_id` (XXH3), Golden-Fixtures V4/V5, Crash-Test für den neuen Writer; leeres Feature `encryption-at-rest` entfernen (alle 8 Krypto-WAL-Tests immer aktiv, `D-85`); Hygiene: `purge_lsm.rs:819` auf `next_batch` (`C1`), `compute_pool.rs:72-90` (`B5`), `io_seam.rs:122` (`Audit F-30`), `wal/mod.rs:144-203` (`F6`). **Hinweis:** `MFW5`-Batch-Frame, 3-Wege-Tail-Klassifikation, WAL-Writer-Aktor und `contextra_loom` L2/L3 liegen in `V3`. **Details:** `store` `WP-M2`/`WP-P1`, `testkit`.
  - **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest` (Store 3×, inkl. `test-hooks`); ENOSPC-Test; `bloom_probe` ≤ 15 ns; `MemTable Concurrent Puts` ≤ 1,8 ms; `san__{asan,tsan}__store`, `miri__store__{sb,tb}` 0 failed.

- **[ ] `F1.5` Persistenz-Codecs ohne `bincode`, Checkpoint (`R-7`, `D-08`, `D-38`, `D-45`)**
  - **Scope:** `crates/contextra-{text,checkpoint,vector,engine}/`, `Cargo.toml`, `deny.toml`
  - **Depends on:** `F1.3`
  - **Inhalt:** LE-Codecs `CTM2`/`CTF2` + Golden-/Korruptionsfixtures; `bincode` in allen Default-Crates entfernt (Graph-Codecs `CGE3`/`CGP3`/`CGH3` in `F3.7`); Hardlink-Cloner (`.sst` + `MANIFEST`, `sync_dir`, `wal_tail_offset`, Rebuild-Restore); Checkpoint-Bench mit konstantem Zustand + Phasen-Spans. **Details:** `text` `R1.3`-Teil, `checkpoint` `WP-11`.
  - **Gate:** `./scripts/verify.sh --workspace --deny --nextest`; Checkpoint-Restore-Crash-Test; `create_checkpoint` 1 KB ≤ 100 µs, 100 KB ≤ 1,5 ms, Restore ≥ 50k Docs/s; `deny.toml` `advisories.ignore = []` (sobald `F3.7` oder Feature-Isolation `bincode` aus dem Default-Graphen entfernt hat).

- **[ ] `F1.6` Argon2id-Schlüsselhülle + Migration (`D-63`)**
  - **Scope:** `crates/contextra-crypto/`, Aufrufer von `KeyManager::try_new` in `store`/`engine`, `Cargo.toml` (`argon2`)
  - **Depends on:** `F1.3`
  - **Inhalt:** Zufälliger 256-Bit-DEK, KEK = Argon2id(Passphrase, Salt 16 B; `m = 64 MiB`, `t = 3`, `p = 1`); `keys.hdr` (`CKH1`, Format `docs/SPEC.md` §6.8) über `write_atomic`; Passphrasenwechsel = neu umhüllen; HKDF bleibt für Teilschlüssel je Datei. Migration: Bestand ohne `keys.hdr` ⇒ alter HKDF-Schlüssel wird DEK.
  - **Gate:** Ableitung ≤ 1 s (R1); Fixtures alt/neu; Crash-Test zwischen Header-Schreiben und `sync_dir`; falsche Passphrase ⇒ typisierter Fehler ohne Teildaten.

- **[ ] `F1.7` Restlicher Dead-Code-Rückbau (`M-07`, `D-33`, `D-64`)**
  - **Scope:** `crates/contextra-rank/` (~2,3k LOC: Isotonic, Platt, Conformal, Drift), `crates/contextra-graph/` (~4,9k LOC: K-Path, APPRH, Community, Perkolation, Reinforcement), `benchmarks/`
  - **Depends on:** `F1.1`
  - **Inhalt:** Nur Module mit **0 externen Nutzern** (`rg`-Nachweis im PR; Hilfe `tools/dead_code_pruner.py`) löschen; Einordnung nach `D-64`; `SystemClock` → `Clock`-Port. mRRF/Resonanz bleiben (Eval-Varianten). **Details:** `rank` `WP-RK-03`, `graph` `PLAN.md` Abschnitt Rückbau.
  - **Gate:** `cargo check --workspace --all-targets`; `tests/arch` grün.

---

## Phase F2 — Nutzen

**Phasen-Gate:** `E2E-0` vollständig (mit PDF/DOCX) und `E2E-3` grün; Eval: Hybrid ≥ bester Einzel-Retriever auf beiden Goldsets.

- **[ ] `F2.1` `contextra-ingest`: PDF, DOCX, E-Mail, Worker-Prozess, PII, Fehlerliste (`D-50`)**
  - **Scope:** `crates/contextra-ingest/` (Module `safe/`, `formats/{pdf,docx,email}`, `chunking/{paged,email}`, `pii/`), `crates/contextra-cli/src/ingest_worker.rs`, `Cargo.toml` (`zip`, `quick-xml`, `lopdf`, `mail-parser`; `cargo deny`)
  - **Depends on:** `F0.4`
  - **Inhalt:** Übernahme nach `docs/archiv-extrakt-2026-11-10.md` §2.1 (Tests/Fixtures/Fuzz zuerst); `safe/{archive,opc,xml}` vor jedem Office-Format; Unterprozess `contextra ingest-worker` mit `IngestLimits`, Timeout und Kill; Feature `pii` aus `contextra-privacy/src/entity_recognizer.rs` (E-Mail, IBAN Mod-97, Luhn, Steuer-ID, Telefon, IP, BIC; PLZ/Kennzeichen/Gazetteer aus) setzt `pii: [typ]`; Prompt-Injection-Markierung über vorhandenen Guard; Fehlerliste `t:{tenant}:ingest_failed:` nach Muster `contextra-agent/src/dlq.rs` + `contextra ingest --retry-failed`; `page`-Metadatum.
  - **Gate:** `E2E-0` vollständig auf drei OS; Fuzz-Targets `pdf`, `docx`, `email`, `safe_archive`, `safe_xml` bauen; Worker-Kill-Test; PDF-Text ≥ 200 Seiten/s (R1); PII-Golden-Test (gültige/ungültige Prüfziffern).

- **[ ] `F2.2` Embedding-Ökonomie, Bulk-Commit, Wiederaufnahme, `reembed` (`D-51`, `D-48`)**
  - **Scope:** `crates/contextra-cli/src/{ingest,reembed}.rs`, `crates/contextra-engine/src/collection/` (Bulk-Commit, Ableitungs-Cache), `crates/contextra-infer-http/` (Query-Cache)
  - **Depends on:** `F0.2`, `F0.3`, `F0.4`
  - **Inhalt:** `embed_batch` 32; Ableitungs-Cache `blake3(Chunk-Text ‖ heading_path) ‖ fingerprint`; exakte Dubletten teilen einen Vektor; SIEVE-Query-Cache (256); Bulk-Commits bis 64 Dokumente oder 4 MiB; Fortschritt je Datei (`path`, `mtime`, `size`, `content_hash`) mit Crash-Wiederaufnahme; `contextra reembed` bei Fingerprint-Wechsel.
  - **Gate:** Re-Ingest eines unveränderten Ordners: 0 Embedding-Aufrufe, ≥ 10× schneller als Erst-Ingest; `E2E-3` grün; Crash-Test Fortschrittsdatei.

- **[ ] `F2.3` Kontext-Packer `recall` + MCP-Tool `contextra_recall` (`D-52`)**
  - **Scope:** `crates/contextra-engine/src/recall/` (neu), `crates/contextra-ports/` (`TokenCounter`), `crates/contextra-mcp/src/` (Tool), `crates/contextra-cli/src/recall.rs`
  - **Depends on:** `F0.4`
  - **Inhalt:** Kandidaten k = 50 → MMR (λ = 0,7), ≤ 3 Chunks je Dokument → Nachbar-Chunks gleicher `section_id` zusammenführen → gierig nach `score / token_cost` (Marge 3 %), Kürzung auf dichtestes Satzfenster statt Verwerfen → `StableFirst` oder `EdgesFirst` → Rendering mit kurzen Handles und Belegliste. Default-Schätzer `ceil(chars / 3,6)`. `E2E-1` auf `recall` umstellen. MCP-Tools `forget`, `cloud_query`, `consolidate` entfernen (`docs/SPEC.md` §8.8).
  - **Gate:** Packer ≤ 0,5 ms zusätzlich zur Hybrid-Query; Property-Tests (Budget nie überschritten, deterministisch, kein Satzbruch); Golden-Tests; Eval: gleiche oder bessere Qualität bei ≤ 70 % der Token von Top-k.

- **[ ] `F2.4` Zugriffsfilter über ACL-Labels (`D-54`)**
  - **Scope:** `crates/contextra-engine/src/{collection,query}/`, `crates/contextra-types/` (`Principal`), `crates/contextra-mcp/src/config.rs` (Principal aus Startkonfiguration)
  - **Depends on:** `F0.3`
  - **Inhalt:** `acl_labels` (≤ 32) im Dokument-Manifest, `Principal { labels }` je Anfrage, Bitmap je Label (`RoaringBitmap`), Filter vor dem Ranking und erneut bei der Hydration; dokumentierte Grenze BM25-Statistik je Collection. **Rev. 9 (`D-71`):** Bitmaps über `ChunkSlot` in `QueryScope`; zusätzlich Taint-Bitmap: der vorhandene Injection-Wächter (`crates/contextra-mcp/src/prompt_injection/`) läuft **beim Ingest** und setzt das Taint-Bit, MCP-Modus `privileged` schließt markierte Chunks vor dem Ranking aus (Test T-20); G1-Löschjobs als Bitmap.
  - **Gate:** Property-Test: kein Treffer, Packer-Block oder `get` ohne passendes Label.

- **[ ] `F2.5` Eval-Suite, Goldsets, RRF-Kalibrierung, Dogfooding (`D-59`, `P-09`, `M-06`)**
  - **Scope:** `crates/contextra-cli/src/eval.rs`, `benchmarks/contextra-bench/` (Goldsets, Harness), `tools/local-llm/contextra-dev/`
  - **Depends on:** `F0.4`
  - **Inhalt:** `contextra eval` (Recall@k, MRR, nDCG@10, p50/p95/p99); Goldset DE-Unternehmenskorpus ≥ 200 Fragen (≥ 20 % unbeantwortbar), Repo-Korpus ≥ 60 Fragen; `--calibrate` für RRF-Gewichte je Collection; mRRF/Resonanz als Varianten messen; echter `ProvenanceRecord`, Szenario B real, Fixture `results.json` ersetzt. **Details:** `bench` `WP-B-03/04`.
  - **Gate:** Hybrid ≥ bester Einzel-Retriever auf beiden Goldsets; Freigabe-Grenzen §10.5 als CI-Check gegen gespeicherte Baseline.

---

## Phase F3 — Leistung

**Phasen-Gate:** Benchmark-Gates `docs/SPEC.md` §10.2 auf R1 (Criterion, CV < 15 %), RSS-Gate, Eval-Grenzen gehalten.

- **[ ] `F3.1` Keyspace (`D-37`, `G-02`); `contextra-db` ist entfernt (`E-52`)**
  - **Scope:** `crates/contextra-{engine,types}/`, `crates/contextra/`
  - **Depends on:** `F1.2`
  - **Inhalt:** `TenantId::DEFAULT = TenantId(1)` + crash-sichere Keyspace-Migration `t:0:`→`t:1:` (via `contextra migrate`, `D-81`); `AutoExtractionState` je Collection, Default `Off` (`D-64`); atomares `relate_*` (Feature `graph`); `types_bench` real. (Kein `.panic-baseline.json` — ersetzt durch `-F`-Clippy-Gate, `D-85`). **Details:** `types` `WP-05`, `contextra` `WP-05`, `engine` `WP-06/08`.
  - **Gate:** `./scripts/verify.sh --workspace --nextest`; `tests/arch` grün; Migrationsfixture + Crash-Test.

- **[ ] `F3.2` Store-Lesepfad und Scans (`D-05`, `D-42`, `S-05`, `P-11`, `P-13`, `P-15`)**
  - **Scope:** `crates/contextra-{ports,store,sys,testkit}/`
  - **Depends on:** `F1.4`
  - **Inhalt:** `KvPair = (Bytes, Bytes)`, lazy k-Way-Merge mit `limit`-Pushdown, `record_prefix`; `SealedMap::advise`; `multi_get_at`-Nutzung; Zero-Copy-SST-Lesepfad; Open-/Build-Latenz (SSI-Anteil entfällt ab `V3` per `D-83`). **Details:** `ports` `WP-05/06`, `store` `WP-R2`/`WP-P2`/`WP-P3`, `sys` `WP-04`, `testkit` `WP-TK-03`.
  - **Gate (`docs/SPEC.md` §10.2):** `range_scan` ≤ 1,2× `redb` (Ist 3,83×), `mixed_workload` ≤ 1,3× (Ist 1,83×), `random_read` ≤ 0,8× (Ist 0,93×), `sequential_write` ≤ 1,5×; SST-Punktzugriff ungecacht ≤ 2 µs; `lsm_open_close` ≤ 5 ms.

- **[ ] `F3.3` Rank-Kern, Hybrid parallel, `FilterIndex`, Teilausfall-Semantik (`D-39`, `D-44`, `P-01`, `P-12`, `P-17`)**
  - **Scope:** `crates/contextra-{rank,engine}/`
  - **Depends on:** `F3.1`, `F3.2`
  - **Inhalt:** `fuse_weighted` über `DocId` (sort-merge, `select_nth_unstable`), Defaults `60 / 1.0 / 0.65 / 0.35` als eine Konstante, kalibrierbar; `tokio::join!(vector, text)`; Kandidatenpool `max(4·k, 50)`; RAM-`FilterIndex` (`RoaringBitmap`, nutzt die ACL-Bitmaps aus `F2.4`); `PinGuard`; genau 1× Hydration via `multi_get_at`; `supersedes` snapshot-treu unter demselben `seq`; `BestEffortDegrade` (Default, `degraded`-Feld), `FailFast`, `RequirePrimarySignal`; `AtomicU64`-Zähler. **Details:** `rank` `WP-RK-04`/`WP-RK-05`, `engine` `WP-11/12/13/14/15`.
  - **Gate:** RRF 2×10k ≤ 600 µs; `hybrid_query_bench` p50 ≤ 2 ms, p99 ≤ 8 ms, ≤ 256 KiB/Query @ 100k × 384; Stdio-Overhead `contextra_search` p50 ≤ 0,5 ms, p99 ≤ 2 ms (`mcp` `WP-05`); Eval-Grenzen gehalten; `stress__{contextra,engine}`, `san__tsan__engine` 0 rot.

- **[ ] `F3.4` Vektor: Flat/HNSW adaptiv, lesender Suchpfad, Delete-and-Backfill, gefilterte Ausführung (`D-53`, `D-43`, `D-64`, `P-02`, `P-05`, `P-06`, `P-16`)** — *Rev. 9: Flat-Scan in `V1`, Segmente und Kaltstart in `V4`; hier verbleiben ACORN-Ausführungsarten, Delete-and-Backfill, `SearchScratch`, Recall-Gates.*
  - **Scope:** `crates/contextra-{vector,simd}/`
  - **Depends on:** `F1.3`
  - **Inhalt:** Flat-Scan über SQ8 + f32-Rescoring unter `flat_threshold = 20 000`, Hintergrundaufbau beim Übergang, Rückfall bei `compact()` < 50 %; Ausführungsarten A/B/C mit Laufzeit-Fallback B → A; Delete-and-Backfill (2-Hop-Kandidaten, Diversitäts-Heuristik, deterministische Entry-Point-Nachfolge) als Standard statt `partial_rebuild`; Telemetrie gesampelt/`try_write`, Epoch-`VisitedSet`, `SearchScratch`; fusioniertes `all_finite` (Scalar/AVX2/AVX-512/NEON); 2 Mmap-Tests (Ursache klären); `KernelTable` `pub(crate)`; geclusterte Recall-Datensätze. **Details:** `vector` `WP-06`, `simd` `WP-02/03/04`, `INV-SIMD-FUSED-2`.
  - **Gate:** Flat 20k×384 p50 ≤ 1 ms; Filtered 1 % ≤ 150 µs; Recall@10 ≥ 0,95 geclustert (`ef = 64`), ≥ 0,93 nach 50 % Löschung **ohne** Neuaufbau; `search_k10` p50 ≤ 150 µs, 8 Threads ≥ 5,5×; `compute_distance` ≤ 1,2× `simd_auto`; Kaltstart ≤ 1 s bei 100k Chunks.

- **[ ] `F3.5` Text: Skalierung, Korrektheit, `heading_path`-Feld (`P-07`, `R-02`, `D-45`, `D-64`)** — *Rev. 9: `DeltaPostingBuffer`/`TombstoneSet`/`plb:`-Fixes entfallen durch Segmentmodell (`V2`/`V4`); hier verbleiben Analyzer, Compound-Splitter, Feldgewichte, Segment-Merge-Tuning.*
  - **Scope:** `crates/contextra-text/`
  - **Depends on:** `F1.5`
  - **Inhalt:** SIEVE-Segmentblock-Cache, Compound-Splitter je Komponente + ≥ 500-Golden, WAND-Gleichstands-Fixes (`WP-06r`), BM25-Feldgewichte Body 1,0 / `heading_path` 2,0 / Titel 2,0, Segment-Merge-Tuning. (`'0'`-Prefix-Bug am HEAD bereits behoben; `TombstoneSet`, `DeltaPostingBuffer` und `docid-128` entfallen durch `V2`/`V4`.) **Details:** `text` `WP-04r/06r/09`.
  - **Gate:** Insert 10k vs. 1k ≤ 12×; 0 LSM-Scans in `wand.rs`; Golden 500/500; `bm25_query_3terms` p50 ≤ 1 ms @ 100k, 100k/10k ≤ 4×; Analyzer DE kurz ≤ 2,5 µs; Eval-Gewinn oder -Gleichstand durch Feldgewichte belegt.

- **[ ] `F3.6` Ressourcenbudget, Admission, Compaction-Drossel (`D-55`)**
  - **Scope:** `crates/contextra-types/src/types/budget.rs`, `crates/contextra-{store,engine,infer-http}/`
  - **Depends on:** `F1.4`, `F3.2`
  - **Inhalt:** Vorhandenes `ResourceBudget` auf Default 25 % RAM (≥ 256 MiB) mit Anteilen 25/25/20/25/5 verdrahten; Schreibseite wartet bis `write_deadline`, dann `Overloaded { retry_after_ms }`; Query-Semaphor; begrenzte Embedding-Warteschlange; Compaction-Drossel 64 MiB/s in Schritten ≤ 1 MiB.
  - **Gate:** RSS 100k × 384 d ≤ 512 MiB ohne Modell; Query-p99 unter Compaction ≤ 2× Leerlauf; Überlast-Test liefert `Overloaded` statt OOM.

- **[ ] `F3.7` Graph hinter Feature (`D-58`, `P-03`, `P-04`, `D-45`) — *blockiert 1.0 nicht***
  - **Scope:** `crates/contextra-graph/`, Feature-Verdrahtung in `crates/contextra/` und `crates/contextra-cli/`
  - **Depends on:** `F1.1`
  - **Inhalt:** Feature `graph`, Default aus; `SUPERSEDES` bleibt Dokument-Metadatum. Für das Einschalten: `CsrBase` + `GraphDelta` + `GraphWriterState`, Zero-Copy-`SnapshotGraphView`, 0 `.expect()` in `cow.rs`, 3 Release-FAILs + 1 TIMEOUT, TSan-Races; Codecs `CGE3`/`CGP3`/`CGH3` ohne `bincode`. **Details:** `graph` `R2.3a-1..4` (in `crates/contextra-graph/PLAN.md` als `F3.7-1..4`).
  - **Gate:** Build und Tests mit und ohne Feature. Einschalten nur bei: binär ≤ 1,5 µs/Kante, Hyperedge ≤ 5 µs/Kante, `5k/15k` vs. `1k/3k` ≤ 6×, `scale_100k` ≤ 4 GiB RSS, `stress__graph`/`san__tsan__graph` 0 rot **und** +0,02 nDCG@10.

---

## Phase F4 — Freigabe

- **[ ] `F4.1` Validierter Gesamtnachweis (`G-04`, `M-05`, `docs/SPEC.md` §10)**
  - **Scope:** gesamter Workspace auf R1 (`Swap = 0`, `ext4`/`xfs`, `RLIMIT_MEMLOCK` gesetzt, < 88 °C, sauberer Worktree); Nightly-Workflow
  - **Depends on:** `F3.1`–`F3.6`, `F2.5`
  - **Inhalt:** Vollständiger `contextra_bench_all.py`-Lauf + Deep-Checks (Loom ohne Attrappen, Miri `sb`+`tb`, ASan, TSan, alle Fuzz-Targets); Contention-Baseline ≥ 8 Kerne; Eval auf beiden Goldsets als Release-Baseline. **Details:** `bench` `WP-B-05`.
  - **Gate:** `./scripts/verify.sh --workspace --nextest --deny` + Benchmark-Abnahme **0 FAIL, 0 TIMEOUT, 0 PARTIAL, 0 SKIPPED, 0 INVALID**, Schwellen `docs/SPEC.md` §10.2; `E2E-0`…`E2E-3` grün auf allen Zielplattformen.

- **[ ] `F4.2` Auslieferung und Betrieb (`docs/SPEC.md` §9.4)**
  - **Scope:** `.github/workflows/release.yml`, `packaging/`, `crates/contextra-cli/src/{backup,restore,doctor}.rs`, `SECURITY.md`
  - **Depends on:** `F4.1`
  - **Inhalt:** Release-Artefakte je OS (Linux tar/deb, macOS signiert, Windows MSI/ZIP), SBOM, Sicherheits-Meldeweg (CRA), `contextra backup`/`restore` über Checkpoint, `doctor` mit `FsClass`, `dir_sync`, Budget, Fingerprint.
  - **Gate:** Release-Checkliste vollständig; Backup → Restore auf zweitem OS liefert identische `search`-Ergebnisse.

---

## Nach 1.0 (nicht planen, bevor F4 grün ist)

`contextra-py` (Wheels für drei OS), `privacy-lite` (Pseudonymisierung bei Cloud-Egress), Graph einschalten (`F3.7`-Gate), Formate `xlsx`/`pptx`/`odf`/`html` aus dem Archiv, Zoom-Stufen. Aufnahme jeweils nach `docs/SPEC.md` §3.3.

---

## Rückverfolgbarkeit

**Alt-ID → neues Paket:** `R0.1` → F0.5 · `R0.2` → F1.1 · `R0.3a` → F1.2 · `R0.3b` → F1.7 · `R1.1` → F1.3 · `R1.2` → F1.4 (MVCC-Teil `WP-03` → F1.0) · `R1.3` → F1.5 (Graph-Codecs → F3.7) · `R2.1` → F3.2 · `R2.2` → F3.5 · `R2.3a` → F3.7 · `R2.3b` → F3.4 · `R2.4` → F3.1 (db/Keyspace) + F3.3 (Rank/Hybrid) · `R3.1` → F0.2 (Inferenz) + F0.4 (MCP/Stdio) + F2.5 (Dogfooding/Eval) + F3.3 (`mcp` `WP-05`) · `R4.1` → F4.1.

**Befund → Paket:** `B1`/`B-07` → F0.2 · `B2` → F0.3 · `B-04` → F0.5 · `B-05`/`B-06` → F1.4 · `D-01..D-04`/`D-06` → F1.4 · `D-04`/`D-07`/`D-09` → F1.3 · `D-05` → F3.2 · `D-08` → F1.5 · `P-01` → F3.3 · `P-02`/`P-05`/`P-06` → F3.4 · `P-03`/`P-04` → F3.7 · `P-07` → F3.5 · `P-08` → F1.2/F3.3 · `P-09` → F2.5 · `P-11` → F3.2/F3.3 · `P-12` → F3.3 · `P-13` → F3.2 · `P-14` → F1.4 · `P-15` → F3.2 · `P-16` → F3.4 · `P-17` → F3.3 · `P-18` → F1.5 · `G-01` → F1.1 · `G-02` → F3.1 · `G-03` → F1.4/F3.4 · `G-04` → F4.1 · `M-01`/`M-03`/`M-04` → F0.5 · `M-02` → F1.4 · `M-05` → F4.1 · `M-06` → F2.5 · `M-07` → F1.7/F3.1 · `M-08` → F1.2.

**Entscheidung → Paket:** `D-48` → F0.2/F0.4 · `D-49` → F0.3 · `D-50` → F0.4/F2.1 · `D-51` → F2.2 · `D-52` → F2.3 · `D-53` → F3.4 · `D-54` → F2.4 · `D-55` → F1.4/F3.6 · `D-56` → F1.4 · `D-57` → F0.5/F1.3 · `D-58` → F3.7 · `D-59` → F2.5 · `D-63` → F1.6 · `D-64` → F1.7/F3.4/F3.5. *Erledigt:* `B-01`, `B-02`, `B-03`, `D-02`, `P-10`, `D-41` (MemTable-Teil).

> **Befund (2026-12-05) `DB-TEST-1` — gegenstandslos, `contextra-db` entfernt (`E-52`):** `verify.sh --workspace` ist schon auf `420a6e176` rot: `contextra-db --lib` `tests::test_drop_removes_all_data` (`lib.rs:631`, `Erased` beim Neuanlegen nach `drop_collection`) und `tests::test_stats_live_data_and_weak_reference_lifecycle` (`lib.rs:403`). Scope: `crates/contextra-db/`, `crates/contextra-engine/src/contextra_impl/collections.rs`.

## Audit-Restposten (Berichte vom 2026-12-05, Basis `ad9f3cd99`)

Erledigt (uncommitted): F1/F2, F4, F7/A-21, F-04, F-05, F-06, F-08, F-03 (`verify.sh --fault`; Miri/Deny bleiben optional), F-09 (Pool-Kappung), F-10, F-11 (get/Hydration/Links). Offen:

- [x] F-09 an der Wurzel (`E-53`): Rückwärtsindex `__sup:`, Ausschluss vor Top-k in allen Signalen, `unlink_memories`, einmaliger Backfill (`tests/supersedes_semantics.rs`). Dabei behoben: Tombstones verdeckten neu geschriebene Postings (BM25).
- [x] F-09: `scan_prefix_at` in `InMemoryStorageEngine` (`memory-only-storage`) nachgerüstet. Offen: kein Test fährt eine Collection auf diesem Backend.
- [ ] F-09 Restgrenzen: Saga-Kompensation stellt `__sup:`-Einträge nicht wieder her (`K-033`); Textsignal schließt nur bis zum Textindex-Limit 10 000 exakt aus; `__sup:`-Scan je Abfrage ist O(Verdrängungen), Phase V: Slot-Bitmap; kein Fault-Injection-Test für diesen Pfad.
- [ ] F-09 Nebenbefunde: `link_memories` liest mit `u64::MAX`; Doc-Kommentar `LinkRelation::Supersedes` hat die Richtung vertauscht (types, `--workspace`); Zyklenprüfung erlaubt den Link nach 1000 BFS-Schritten.
- [ ] Textindex: Delete + Upsert desselben `DocId` in einer Transaktion ist nicht unterstützt (nur committeter Stand sichtbar); die Engine vermeidet es in `commit_text_staged`, andere Aufrufer sind nicht abgesichert.
- [x] F5/M-7, F6: `U-02` (`m7_full_register_does_not_reject_disjoint_transactions`) am `55e121e26` grün; SSI entfällt ab `V3` (`D-83`).
- [ ] F3: Mandanten-Scope in `delete` (`F3.1`). F-07: 1× Hydration (`F3.3`).
- [x] P-02 (`WP-3`, 2026-12-06, `302978762`): `rebuild_region_sync` + Entfernung `try_relink_pruned_neighbors`; `test_partial_rebuild_node_degree_no_isolation` und Recall-Sonde 10/30/50 % grün.
- [ ] F-01, F-02, F-14, F-17, F-20, F-22, F-25…F-30, M1…M6, M-04, M-08, N-01, N-02, P-16, D-08: zugeordnet auf `F0.5`/`F1.1`/`F1.2`/`F1.3`/`F1.4`/`F1.5`/`F1.7`/`F3.4` (`D-84`…`D-87`).
- [ ] Rot im Workspace-Lauf: 6 Recall-/RAM-Tests in `contextra-vector` laufen im Debug-Profil in den 180-s-Timeout.
- [ ] Neue RRF-Defaults: Retrieval-Qualität noch nicht per Eval nachgemessen (`docs/SPEC.md` §10.2).
