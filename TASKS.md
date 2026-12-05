# TASKS.md — Schrumpfendes Arbeitspaket-Backlog (Contextra)

> **Stand:** 2026-12-03 · **Basis-HEAD:** `b739c6ab0` (Branch `mvcc/wp-03b-registration`) · **Normative Quelle:** `docs/SPEC.md` §11 (MSA v4.0, Phasen `F0`–`F4`, `D-47`), Entscheidungen `docs/ENTSCHEIDUNGEN.md` Rev. 8 (`D-01`…`D-64`) · **Befundquellen:** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`, `docs/beratung-produktstrategie-2026-12-03.md` · **Archiv-Übernahmen:** `docs/archiv-extrakt-2026-11-10.md` (Commit `b0ec208dc`)
>
> **Pflegeregeln (Anti-Bloat):**
> 1. Immer **genau ein** Paket bearbeiten; Dateigrenzen des Pakets strikt einhalten (`AGENTS.md` Regel 10).
> 2. Nach Grün-Lauf von `./scripts/verify.sh` und grünem Paket-Gate das Paket **aus dieser Datei und der Crate-`TASKS.md` entfernen** und als Einzeiler in `PROGRESS.log` protokollieren.
> 3. Neue Blocker oder entdeckte Bugs zuerst hier bzw. in der Crate-`TASKS.md` als eigenes Paket eintragen, dann Code ändern.
> 4. **Detail-Spezifikation je Crate:** `crates/<crate>/TASKS.md` (Pakete, Gates) → `crates/<crate>/PLAN.md` (Hintergrund). Diese Datei hält Reihenfolge, Abhängigkeiten und Phasen-Gates.
> 5. **Abnahme gegen das Produkt (R-11):** Ein Paket mit Nutzerwirkung gilt erst als fertig, wenn die betroffenen `E2E-*`-Tests (`docs/SPEC.md` §10.4) gegen das Release-Binary **ohne** Testfeatures laufen. **Rot-Probe (R-12):** Jedes neue Gate wird einmal mit absichtlich falschem Code rot gesehen.
> 6. **Alt-IDs:** `R0.1`…`R4.1` (MSA v3.2) leben als Inhalt der F-Pakete weiter; die Zuordnung steht am Ende dieser Datei.
>
> **Norm-Hinweis:** Das Fehlerinventar (Rang 5) fordert den Rückbau des „kompletten Erasure-Apparats“. `docs/SPEC.md` §5 + Erratum `E-34` (Rang 1) behalten den **schlanken G1/G3-Löschkern**; dieser Backlog folgt der SPEC.

---

## §0 Verifizierter Ist-Stand (HEAD `b739c6ab0`)

| Bereich | Stand |
| --- | --- |
| **Produkt** | **Nicht benutzbar.** `contextra-mcp-server` beendet sich mit jedem Wert von `CONTEXTRA_EMBEDDING_PROVIDER` mit Exit 1 (B1, `crates/contextra-mcp/src/config.rs`). `contextra_delete` löscht nur den Basisschlüssel; Chunks `{id}:chunk:{i}` bleiben auffindbar (B2). Kein Format-Import (kein `contextra-ingest`). |
| Build | `cargo check --workspace --all-targets --locked` grün (Stand Rev. 7). `contextra-infer-ollama`, `contextra-infer-onnx` sind keine Workspace-Member. |
| CI | nur `ubuntu-latest` (`.github/workflows/ci.yml`). |
| Clippy (`-D warnings`) | rot in `store`, `graph`, `text`, `engine`, `mcp`, `bench`, `db`, `contextra` (Zählung Rev. 7). |
| Umgesetzt aus Rev. 7 | XXH3-MemTable-Sharding (`769521cd0`; Concurrent Puts 17,8 → 2,89 ms); MVCC `WP-03` A/B (`5e6017a09`, `64753b794`). |
| Offen aus Rev. 7 | `MFW4`, `bloom_hash_id`, `SealedMap` im Store, `multi_get_at`, `fuse_weighted`, `tokio::join!` im Hybrid-Pfad, `FilterIndex` in der Engine, `DeltaPostingBuffer`, `CsrBase`, `SearchScratch`; `bincode` an 37 Stellen. |
| Vorhandene Bausteine | `ModelFingerprint` (`crates/contextra-types/src/model_fingerprint.rs:33`), `ResourceBudget`/`TokenBudget` (`crates/contextra-types/src/types/budget.rs`, Default 2 GiB), `embed_batch` (`crates/contextra-infer-ollama/src/embedding.rs:133`). |
| Bekannte Messwerte (R1) | `evidence/bench-20261202T011303Z-b792f7f32/`: RRF 2×10k 11,46 ms · SSI 1000 Reads 97 µs · `range_scan` 3,83× `redb` · `mixed` 1,83× · `lsm_open_close` 50,5 ms · SST ungecacht 9,4 µs · Filtered 1 % 809 µs · Hyperedge 515 µs/Kante · `journal_append/append_always_sync` 5,77 ms. |

---

## Phase F0 — Durchstich (ein benutzbares Produkt)

**Phasen-Gate:** `E2E-0` (ohne PDF/DOCX) auf Linux, macOS, Windows grün; `E2E-1` (mit `search`) und `E2E-2` grün; CI-Matrix grün.

> **Teilung `F0.2` (2026-12-05):** Am HEAD kompiliert `infer-ollama` nicht (13 Fehler lib, 55 Tests) und `infer-onnx` löst `ort` rc.15 auf (rustc 1.92 > 1.89). Reihenfolge, je ein Zyklus; das Gate von `F0.2` gilt nach `F0.2d`:
> - `F0.2b-R` Rest aus `F0.2b` (Regel 3): Kompatibilitäts-Fixture mit Datenverzeichnis des Stands `420a6e176`, das der neue Code mit und ohne Embedder öffnet. Offen außerdem: Nachholen läuft nur einmal beim Start; ein während der Sitzung zurückkehrender Provider wird nicht erneut versucht. Scope: `crates/contextra-engine/tests/`, `crates/contextra-mcp/src/degraded.rs`.
> - `F0.2c` Fingerprint je Collection, `ModelMismatch`. Gate: „Abweichung ⇒ `ModelMismatch`, nichts geschrieben“.
>   - Befund (2026-12-05): `ContextraError::ModelMismatch` (SPEC R-6) fehlt am HEAD. Scope-Erweiterung `F0.2c`: `crates/contextra-types/src/error{,_dto}.rs`, `crates/contextra-engine/src/collection/`, `crates/contextra-mcp/src/`, `crates/contextra-cli/src/mcp.rs`. Gate zusätzlich: `verify.sh --workspace` (types).
> - `F0.2d` `infer-onnx`: `ort = "=2.0.0-rc.12"`, `load-dynamic`, Member. Gate: `verify.sh -p contextra-infer-onnx`.

- **[ ] `F0.2` Inferenz-Anbindung `contextra-infer-http`, Provider-Fabrik, Fingerprint, degradierter Modus (`D-48`)**
  - **Scope:** `crates/contextra-infer-ollama/` → umbenannt `crates/contextra-infer-http/`, `crates/contextra-infer-onnx/`, `crates/contextra-mcp/src/config.rs`, `crates/contextra-mcp/Cargo.toml`, `crates/contextra-cli/` (nur minimaler Unterbefehl `mcp`, vorgezogen aus `F0.4`, weil `E2E-2` ihn aufruft; Beschluss 2026-12-05), `Cargo.toml` (Member), `capabilities.toml`, `docs/SPEC.md` §3.1 + Anhang A (Regel 2)
  - **Depends on:** `F0.1`
  - **Inhalt:** Umbenennung, Dialekte `ollama` und `openai` (llama.cpp, vLLM, LM Studio, LocalAI); `embed_batch` (Default 32) aus `embedding.rs:133`; Circuit-Breaker bleibt. `futures-util`-Fix; `ort` mit `load-dynamic` statt `download-binaries`. Provider-Fabrik nach Archiv-Muster `contextra-mcp/src/config.rs:17-60` (`available_compiled_providers`, klare Fehlertexte). Fingerprint je Collection über vorhandenes `ModelFingerprint` (`{provider, model, dim, normalize, model_digest?}`); Abweichung ⇒ `ModelMismatch`. Ohne Provider: Start, BM25-only, `degraded: ["vector"]`, Chunks `embedding: pending`, Nachholen beim nächsten Start mit Provider. **Details:** `infer-ollama` `WP-01..04`, `infer-onnx` `WP-01..03`, `tests/arch` `WP-ARCH-02`.
  - **Gate:** `E2E-2` grün; Test „Fingerprint-Abweichung ⇒ `ModelMismatch`, nichts geschrieben“; `./scripts/verify.sh -p contextra-infer-http -p contextra-infer-onnx -p contextra-mcp`; `cargo tree` zyklenfrei.

- **[ ] `F0.3` Dokumentmodell mit atomaren Chunks + Migration (`D-49`)**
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
  - **Inhalt:** Matrix `ubuntu-latest`, `macos-latest`, `windows-latest` je PR (Build, Tests, `E2E-0`); nextest-Parser fail-closed (`PARSE_ERROR` statt `0 rot`), Log-/RSS-Cap je Schritt, `INVALID ⇒ FAIL`, `SETUP_DOMINIERT`/Einzellauf ⇒ FAIL; Pflicht-Benches (`hybrid_query_bench`, `ssi_validation_by_history_len`, `bloom_probe`, `hnsw_search_concurrent`, `bm25_query_*`); Fuzz-Manifeste ohne `[lints] workspace = true`-Bruch. **Details:** `bench` `WP-B-02a/b`, `WP-B-06`; `crypto` `WP-03`; `text` `WP-01`; `vector` `WP-01`; `mcp` `WP-01`.
  - **Gate:** CI grün auf drei OS; `python3 -m pytest tools/tests -q`; `cargo fuzz build` für alle 19 Targets; Re-Parse von `bench-20261202…` zeigt `store` 19+6, `db` 14+1, `graph` 3+1, `mcp` 4, `engine` 1, `contextra` 1, `testkit` 1.

---

## Parallelspur GUI (`D-65`, blockiert F0 nicht)

- **[ ] `G.1` Lesen** — **Scope:** `crates/contextra-gui/`, `crates/contextra-cli/`, `.github/workflows/ci.yml` · **Depends on:** `E7` (Nutzerentscheidung `cargo deny`), `F0.5` · **Details:** `crates/contextra-gui/TASKS.md` · **Gate:** `GUI-A1`, `GUI-A2`.
- **[ ] `G.2` Löschen** — **Scope:** `crates/contextra-gui/`, `crates/contextra-engine/src/erasure/` (Dokumentzahl) · **Depends on:** `G.1`, `F0.3`, `F1.2` · **Gate:** `GUI-A3`, `GUI-A4`.
- `G.3` (Agent-Intents) ist gesperrt bis zum Beschluss `E1`/`E2`.

---

## Phase F1 — Korrektheit

**Phasen-Gate:** Clippy 0; Crash-Matrix `docs/SPEC.md` §10.3 grün; `deletion_e2e` 3× stabil; `cargo deny` ohne Ausnahme.

- **[ ] `F1.0` MVCC `WP-03` abschließen (`D-40`, Erratum `E-45`) — *laufend auf diesem Branch***
  - **Scope:** `crates/contextra-mvcc/`
  - **Depends on:** –
  - **Inhalt:** Restteil von `WP-03` (A und B committet: `5e6017a09`, `64753b794`) laut `crates/contextra-mvcc/TASKS.md`.
  - **Gate:** `./scripts/verify.sh -p contextra-mvcc`; `loom__mvcc` grün.

- **[ ] `F1.1` Clippy-Nullstand (`G-01`)**
  - **Scope:** `crates/contextra-{store,graph,text,mvcc,engine,mcp,db}/`, `crates/contextra/`, `benchmarks/contextra-bench/` (mechanische Lint-Fixes, je Crate ein PR)
  - **Depends on:** –
  - **Inhalt:** Reihenfolge `mvcc` → `text` → `store` → `engine` → `mcp` → `contextra`/`db`/`bench` → `graph` (zuletzt, Feature `graph`); `indexing_slicing`, Truncation-Casts, `HashMap`→`BTreeMap`, `std::env`/`Instant`/`thread_rng` → Ports; `TenantId::new` → `try_new`; keine pauschalen `allow`. **Details:** `crates/<crate>/TASKS.md` `WP-G1`/`WP-01`.
  - **Gate:** `cargo clippy --workspace --all-targets --locked -- -D warnings` = 0.

- **[ ] `F1.2` Löschkern fertig, `EraseTarget::Document` (`docs/SPEC.md` §5, `D-34`, `P-08`, `M-08`)**
  - **Scope:** `store`, `engine`, `ports`, `types`, `text`, `vector`, `graph`, `contextra`, `testkit`, `mcp/tools_erase.rs`
  - **Depends on:** `F1.1`, `F0.3`
  - **Inhalt:** `KernelStoreScanner` (`K-51`/`ResolvedScope`), lazy `Journal::open` (≤ 64 KiB), dynamische `expected_layers`; `TextErasure`/`HnswErasure` (Leak-Fix + on-disk Compact-Save/Unlink)/`GraphErasure` in `LayerRegistry`; `drop_collection` crash-resumierbar; `EraseTarget::Document` löst die Chunk-Liste über das Dokument-Manifest auf; Ursache von `test_tdel_1` (60-s-Hang) und `test_tenant_drop_collection_…` per Repro beheben; `INV-FSYNC-1` + `docs/erasure/13-contextra-testkit.md` (oder Verweise entfernen). **Details:** `store` `WP-E0`, `vector` `WP-02`, `text` `WP-02`, `engine` `WP-00b`, `contextra` `WP-03`, `testkit` `WP-TK-02`.
  - **Gate:** `./scripts/verify.sh --workspace --nextest`; `deletion_e2e` 3× stabil.

- **[ ] `F1.3` Fundament `sys`/`types`/`ports`: Fehlervarianten, `FsClass`, Windows (`R-4`, `R-6`, `D-04`, `D-07`, `D-09`, `D-57`)**
  - **Scope:** `crates/contextra-{sys,types,ports}/`
  - **Depends on:** `F1.1`
  - **Inhalt:** `ContextraError ≤ 24 B` + `Poisoned`/`DurabilityOutcomeUnknown`/`DirSyncUnavailable`/`AlreadyLocked` + neu `Overloaded { retry_after_ms }`, `ReadOnlyDegraded`, `ModelMismatch(Box<…>)`, `UnsupportedFilesystem { class }`; kanonisches `DurabilityMode`; `DirLock` (`File::try_lock`, kein Unlink-on-Drop), `write_atomic`, `sync_dir`, `PlatformCaps`; Miri-Isolation `fsync`. `FsClass` aus Archiv `contextra-durable-fs/src/lib.rs:50-110` **plus** echte Erkennung (Linux `statfs` `f_type`, macOS `f_fstypename`, Windows `GetDriveTypeW`/`GetVolumeInformationW`), Ablehnung Netz/FUSE/Cloud-Sync/exFAT/FAT; Windows-Rename `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`; Löschen gemappter Dateien erst nach Drop des letzten Halters (`Pending`). **Details:** `types` `WP-03/04`, `sys` `WP-02`, `ports` `WP-04`.
  - **Gate:** `./scripts/verify.sh --workspace`; `miri__sys__{sb,tb}` grün; Tests auf drei OS inkl. „Löschen unter lebender Map“ (Windows).

- **[ ] `F1.4` Store/WAL: `MFW4`, Gap-Regel, ENOSPC, Loom (`B-05`, `B-06`, `D-01`–`D-06`, `D-41`, `D-56`, `D-55`)**
  - **Scope:** `crates/contextra-{store,sync,testkit}/`, `crates/contextra-checkpoint/` (nur Folgeanpassungen)
  - **Depends on:** `F1.3`, `F0.5`
  - **Inhalt:** Loom-Cfg `contextra_loom` + `SnapshotRegistry`-Handle statt `self: &Arc<Self>`; `MFW4` + Golden-Fixtures + Crash-Tests; Gap-Regel (gültiger Folge-Frame mit lückenloser `seq_no` ⇒ `WalCorruption { segment, offset }`, sonst Torn Tail kürzen); ENOSPC ⇒ `ReadOnlyDegraded` (Reads und `erase` laufen weiter); Flusher-Drain/Poison typisiert; `LeaderCancelGuard` ohne `try_lock`; 19 FAIL + 6 TIMEOUT triagieren. Rev. 7 `store` `WP-P1`: SSTable **V5** mit `bloom_hash_id` (XXH3), Golden-Fixtures V4/V5, Crash-Test. **Details:** `store` `WP-M2`/`WP-P1`, `sync`, `testkit`.
  - **Gate:** `./scripts/verify.sh -p contextra-store -p contextra-sync --fault --nextest` (Store 3×); Fault-Tests „Bitflip mitten im Segment“ (fail-stop) und „abgeschnittenes Ende“; ENOSPC-Test; `bloom_probe` ≤ 15 ns; `MemTable Concurrent Puts` ≤ 1,8 ms; `loom__{engine,mvcc,store}`, `san__{asan,tsan}__store`, `miri__store__{sb,tb}` 0 failed.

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
  - **Inhalt:** `acl_labels` (≤ 32) im Dokument-Manifest, `Principal { labels }` je Anfrage, Bitmap je Label (`RoaringBitmap`), Filter vor dem Ranking und erneut bei der Hydration; dokumentierte Grenze BM25-Statistik je Collection.
  - **Gate:** Property-Test: kein Treffer, Packer-Block oder `get` ohne passendes Label.

- **[ ] `F2.5` Eval-Suite, Goldsets, RRF-Kalibrierung, Dogfooding (`D-59`, `P-09`, `M-06`)**
  - **Scope:** `crates/contextra-cli/src/eval.rs`, `benchmarks/contextra-bench/` (Goldsets, Harness), `tools/local-llm/contextra-dev/`
  - **Depends on:** `F0.4`
  - **Inhalt:** `contextra eval` (Recall@k, MRR, nDCG@10, p50/p95/p99); Goldset DE-Unternehmenskorpus ≥ 200 Fragen (≥ 20 % unbeantwortbar), Repo-Korpus ≥ 60 Fragen; `--calibrate` für RRF-Gewichte je Collection; mRRF/Resonanz als Varianten messen; echter `ProvenanceRecord`, Szenario B real, Fixture `results.json` ersetzt. **Details:** `bench` `WP-B-03/04`.
  - **Gate:** Hybrid ≥ bester Einzel-Retriever auf beiden Goldsets; Freigabe-Grenzen §10.5 als CI-Check gegen gespeicherte Baseline.

---

## Phase F3 — Leistung

**Phasen-Gate:** Benchmark-Gates `docs/SPEC.md` §10.2 auf R1 (Criterion, CV < 15 %), RSS-Gate, Eval-Grenzen gehalten.

- **[ ] `F3.1` `contextra-db` auflösen, Keyspace (`D-28`, `D-37`, `G-02`)**
  - **Scope:** `crates/contextra-{db,engine,types}/`, `crates/contextra/`, `Cargo.toml`, `capabilities.toml`, `docs/SPEC.md` §3.1 + Anhang A
  - **Depends on:** `F1.2`
  - **Inhalt:** `contextra-db` auflösen (45 Tests triagieren, 13–14 rote beheben); `TenantId::DEFAULT = TenantId(1)` + crash-sichere Keyspace-Migration `t:0:`→`t:1:`; `AutoExtractionState` je Collection, Default `Off` (`D-64`); atomares `relate_*` (Feature `graph`); `types_bench` real; `.panic-baseline.json`-Ratchet. **Details:** `db` `WP-DB-01..03`, `types` `WP-05`, `contextra` `WP-05`, `engine` `WP-06/08`.
  - **Gate:** `./scripts/verify.sh --workspace --nextest`; `tests/arch` grün; Migrationsfixture + Crash-Test.

- **[ ] `F3.2` Store-Lesepfad und Scans (`D-05`, `D-40`, `D-42`, `S-05`, `P-11`, `P-13`, `P-15`)**
  - **Scope:** `crates/contextra-{ports,store,mvcc,sys,testkit}/`
  - **Depends on:** `F1.4`
  - **Inhalt:** `KvPair = (Bytes, Bytes)`, lazy k-Way-Merge mit `limit`-Pushdown, `record_prefix`, `observer`-Klon nur bei `has_observers()`; SSI `O(R·log K)`, `with_sequence_log` entfernen; `SealedMap::advise`; `multi_get_at`; Zero-Copy-SST-Lesepfad; Open-/Build-Latenz. **Details:** `ports` `WP-05/06`, `store` `WP-R2`/`WP-P2`/`WP-P3`, `mvcc` `WP-04`/`WP-06`, `sys` `WP-04`, `testkit` `WP-TK-03`.
  - **Gate (`docs/SPEC.md` §10.2):** `range_scan` ≤ 1,2× `redb` (Ist 3,83×), `mixed_workload` ≤ 1,3× (Ist 1,83×), `random_read` ≤ 0,8× (Ist 0,93×), `sequential_write` ≤ 1,5×; SSI 1000 Reads ≤ 30 µs, Historie 1M/1k ≤ 2,0×; SST-Punktzugriff ungecacht ≤ 2 µs; `lsm_open_close` ≤ 5 ms.

- **[ ] `F3.3` Rank-Kern, Hybrid parallel, `FilterIndex`, Teilausfall-Semantik (`D-39`, `D-44`, `P-01`, `P-12`, `P-17`)**
  - **Scope:** `crates/contextra-{rank,engine}/`
  - **Depends on:** `F3.1`, `F3.2`
  - **Inhalt:** `fuse_weighted` über `DocId` (sort-merge, `select_nth_unstable`), Defaults `60 / 1.0 / 0.65 / 0.35` als eine Konstante, kalibrierbar; `tokio::join!(vector, text)`; Kandidatenpool `max(4·k, 50)`; RAM-`FilterIndex` (`RoaringBitmap`, nutzt die ACL-Bitmaps aus `F2.4`); `PinGuard`; genau 1× Hydration via `multi_get_at`; `supersedes` snapshot-treu unter demselben `seq`; `BestEffortDegrade` (Default, `degraded`-Feld), `FailFast`, `RequirePrimarySignal`; `AtomicU64`-Zähler. **Details:** `rank` `WP-RK-04`/`WP-RK-05`, `engine` `WP-11/12/13/14/15`.
  - **Gate:** RRF 2×10k ≤ 600 µs; `hybrid_query_bench` p50 ≤ 2 ms, p99 ≤ 8 ms, ≤ 256 KiB/Query @ 100k × 384; Stdio-Overhead `contextra_search` p50 ≤ 0,5 ms, p99 ≤ 2 ms (`mcp` `WP-05`); Eval-Grenzen gehalten; `stress__{contextra,engine}`, `san__tsan__engine` 0 rot.

- **[ ] `F3.4` Vektor: Flat/HNSW adaptiv, lesender Suchpfad, Delete-and-Backfill, gefilterte Ausführung (`D-53`, `D-43`, `D-64`, `P-02`, `P-05`, `P-06`, `P-16`)**
  - **Scope:** `crates/contextra-{vector,simd}/`
  - **Depends on:** `F1.3`
  - **Inhalt:** Flat-Scan über SQ8 + f32-Rescoring unter `flat_threshold = 20 000`, Hintergrundaufbau beim Übergang, Rückfall bei `compact()` < 50 %; Ausführungsarten A/B/C mit Laufzeit-Fallback B → A; Delete-and-Backfill (2-Hop-Kandidaten, Diversitäts-Heuristik, deterministische Entry-Point-Nachfolge) als Standard statt `partial_rebuild`; Telemetrie gesampelt/`try_write`, Epoch-`VisitedSet`, `SearchScratch`; fusioniertes `all_finite` (Scalar/AVX2/AVX-512/NEON); 2 Mmap-Tests (Ursache klären); `KernelTable` `pub(crate)`; geclusterte Recall-Datensätze. **Details:** `vector` `WP-06`, `simd` `WP-02/03/04`, `INV-SIMD-FUSED-2`.
  - **Gate:** Flat 20k×384 p50 ≤ 1 ms; Filtered 1 % ≤ 150 µs; Recall@10 ≥ 0,95 geclustert (`ef = 64`), ≥ 0,93 nach 50 % Löschung **ohne** Neuaufbau; `search_k10` p50 ≤ 150 µs, 8 Threads ≥ 5,5×; `compute_distance` ≤ 1,2× `simd_auto`; Kaltstart ≤ 1 s bei 100k Chunks.

- **[ ] `F3.5` Text: Skalierung, Korrektheit, `heading_path`-Feld (`P-07`, `R-02`, `D-45`, `D-64`)**
  - **Scope:** `crates/contextra-text/`
  - **Depends on:** `F1.5`
  - **Inhalt:** `'0'`-Prefix-Bug (Repro zuerst), In-RAM-`TombstoneSet`, `DeltaPostingBuffer`, SIEVE-Cache, `docid-128`, Compound-Splitter je Komponente + ≥ 500-Golden; BM25-Feldgewichte Body 1,0 / `heading_path` 2,0 / Titel 2,0. **Details:** `text` `WP-04/06/07/08/09`.
  - **Gate:** Insert 10k vs. 1k ≤ 12×; 0 LSM-Scans in `wand.rs`; Golden 500/500; `bm25_query_3terms` p50 ≤ 1 ms @ 100k, 100k/10k ≤ 4×; Analyzer DE kurz ≤ 2,5 µs; Eval-Gewinn oder -Gleichstand durch Feldgewichte belegt.

- **[ ] `F3.6` Ressourcenbudget, Admission, Compaction-Drossel (`D-55`)**
  - **Scope:** `crates/contextra-types/src/types/budget.rs`, `crates/contextra-{store,engine,infer-http}/`
  - **Depends on:** `F1.4`, `F3.2`
  - **Inhalt:** Vorhandenes `ResourceBudget` auf Default 25 % RAM (≥ 256 MiB) mit Anteilen 25/25/20/25/5 verdrahten; Schreibseite wartet bis `write_deadline`, dann `Overloaded { retry_after_ms }`; Query-Semaphor; begrenzte Embedding-Warteschlange; Compaction-Drossel 64 MiB/s in Schritten ≤ 1 MiB.
  - **Gate:** RSS 100k × 384 d ≤ 512 MiB ohne Modell; Query-p99 unter Compaction ≤ 2× Leerlauf; Überlast-Test liefert `Overloaded` statt OOM.

- **[ ] `F3.7` Graph hinter Feature (`D-58`, `P-03`, `P-04`, `D-45`) — *blockiert 1.0 nicht***
  - **Scope:** `crates/contextra-graph/`, Feature-Verdrahtung in `crates/contextra/` und `crates/contextra-cli/`
  - **Depends on:** `F1.1`
  - **Inhalt:** Feature `graph`, Default aus; `SUPERSEDES` bleibt Dokument-Metadatum. Für das Einschalten: `CsrBase` + `GraphDelta` + `GraphWriterState`, Zero-Copy-`SnapshotGraphView`, 0 `.expect()` in `cow.rs`, 3 Release-FAILs + 1 TIMEOUT, TSan-Races; Codecs `CGE3`/`CGP3`/`CGH3` ohne `bincode`. **Details:** `graph` `R2.3a-1..4` (in `crates/contextra-graph/TASKS.md` als `F3.7-1..4`).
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

> **Befund (2026-12-05) `DB-TEST-1`:** `verify.sh --workspace` ist schon auf `420a6e176` rot: `contextra-db --lib` `tests::test_drop_removes_all_data` (`lib.rs:631`, `Erased` beim Neuanlegen nach `drop_collection`) und `tests::test_stats_live_data_and_weak_reference_lifecycle` (`lib.rs:403`). Scope: `crates/contextra-db/`, `crates/contextra-engine/src/contextra_impl/collections.rs`.
