<!-- Teil von docs/SPEC.md (MSA v4.4). Index: docs/SPEC.md. Nur diesen Teil lesen. -->
# SPEC Teil 5: Betrieb, CI, Arbeitsplan

## 9. Ressourcen, Plattformen, Betrieb

### 9.1 Ressourcenbudget und Admission Control (`D-55`)

- **`ResourceBudget { max_memory_bytes }`** (Default: 25 % des physischen RAM, mindestens 256 MiB). Fester Schlüssel: MemTables 25 %, Block-Cache 25 %, Posting-Cache 20 %, Vektor-RAM (SQ8-Codes, Graph) 25 %, In-Flight 5 %. Buchführung über `AtomicU64`-Zähler (`BudgetLedger`), lock-frei.
- **Schreibseite:** Überschreitet die Summe aus MemTables und In-Flight ihren Anteil, wartet ein Commit bis `write_deadline` (Default 2 s) und erhält danach `Overloaded { retry_after_ms }`. Nie OOM.
- **Leseseite:** Semaphor `max_concurrent_queries` (Default = logische Kerne); Warten bis `query_deadline` (Default 1 s), danach `Overloaded`.
- **Inferenz:** Embedding-Warteschlange `embed_queue_max` (Default 1024 Chunks); Überlauf ⇒ `Overloaded`.
- **Compaction-Drossel:** `compaction_io_bytes_per_sec` (Default 64 MiB/s, 0 = unbegrenzt), Arbeit in Schritten ≤ 1 MiB mit Abbruchpunkten. Gate: Query-p99 während Compaction ≤ 2× Leerlauf-p99. Auslösung von `compact()` nach §5.4 (`D-95`).
- **ENOSPC:** `ReadOnlyDegraded` (R-10) mit Neuschreib-Reserve für `erase` (`D-98`); Rückkehr in den Normalbetrieb, sobald freier Platz ≥ `erase_reserve_bytes` + MemTable-Anteil (Prüfung alle 5 s). `contextra doctor` meldet den Zustand.
- **Lese-Halter:** `max_pin_age` 60 s (`D-103`, §6.9); `max_active_snapshots` bleibt Admission-Grenze (`Overloaded`).

### 9.2 Plattformen (`D-57`)

Tier 1: `x86_64`/`aarch64` Linux (glibc), `aarch64`/`x86_64` macOS, `x86_64` Windows 10 22H2+/11 (MSVC). CI baut und testet alle drei Betriebssysteme bei jedem PR.

### 9.3 Dateisysteme und OS-Besonderheiten

- `contextra_sys::FsClass` klassifiziert das Datenverzeichnis. **Abgelehnt** (`UnsupportedFilesystem`): Netzlaufwerke (SMB, NFS), FUSE, Cloud-Sync-Ordner (OneDrive, Dropbox, iCloud Drive, Google Drive), exFAT/FAT32. Erlaubt mit Hinweis: btrfs, ZFS, APFS, ReFS (CoW: kein Überschreiben, `purged` heißt „nicht mehr in aktiven Dateien“).
- **Windows-Verzeichnis-Sync (`D-84`):** `rename` über `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)`; `sync_dir` liefert `Ok(DirSyncStatus::UnsupportedOnPlatform)` (kein Self-Poisoning), Health-Feld `dir_sync: Unproven` bis ein Crash-Test auf NTFS es belegt.
- **Gemappte Dateien:** Windows kann gemappte Dateien nicht löschen; überall gilt: Retire nach Drop des letzten Map-Halters, Löschung danach; eine Datei mit lebender Map zählt als `Pending`, nicht `purged`. Die Frist `max_pin_age` (§6.9, `D-103`) begrenzt, wie lange ein Halter das Entfernen aufhält.
- **Pfade:** Die Bibliothek errät keine Pfade; Standardverzeichnisse löst nur `contextra-cli` auf (`dirs`-Konvention je OS).

### 9.4 Betrieb

`contextra doctor` prüft: Plattform, `FsClass`, freier Platz, `erase_reserve` (`Ok | Missing | Unproven`, `D-98`), Swap (aktiv, verschlüsselt, unbekannt) und Core-Dump-Einstellung (nur Diagnose, `E-57`), `DirLock`, Provider-Erreichbarkeit, Fingerprint-Konsistenz, `pending`-Embeddings, `OpenReport.wal_tail_loss`, Quarantäne-Dateien mit Alter und blockierten `erase`-Jobs (`D-91`), Speicherformat (`UnsupportedStoreVersion` mit Hinweis auf Neu-Einlesen, `D-92`), Zustand (`Running | ReadOnlyDegraded | Poisoned`). `contextra wal inspect | repair` prüft und kürzt WAL-Präfixe (`--to-last-valid`, `--accept-tail-loss`, `--truncate-from-seq <seq>`, `--discard-quarantine`); `contextra backup <ziel>` / `restore <quelle>` nutzen `contextra-checkpoint`. Logs nur auf stderr; keine Inhalte im Log (nur IDs, Längen, Hashes).

---

## 10. CI, Benchmarks, Abnahme

### 10.1 CI (`.github/workflows/ci.yml`)

Je PR blockierend auf `ubuntu-latest`, `macos-latest`, `windows-latest`: `fmt --check`, `-F`-Clippy-Integritätsgate (`cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` sowie `clippy --all-targets -- -D warnings`, `D-85`), Gate „Kein stilles Verwerfen“ (`R-1`, `D-93`), `test --workspace --locked` (ohne `encryption-at-rest`-Feature-Ausblendung, alle 8 Krypto-WAL-Tests aktiv; jedes `#[ignore]` trägt `#[ignore = "<WP-ID>: <Grund>"]` mit Zähler-Gate, Ziel 0 bei `F4.1`, `D-87`), `tests/arch` (prüft `dependencies`, `build-dependencies` und `benchmarks/`, `D-87`; `u64::MAX`- und `from_wire`-Gate, `D-94`; Kategorie- und Obergrenzen-Prüfung der `D-93`-Ausnahmen; Typliste für Schlüsselmaterial nach `R-2`). Nur Linux: `cargo deny` (mit CI-Ablaufdatum-Check), `cargo audit`, Erasure-Gates, Sprachgate `tools/check_wording.py` mit `--self-test` (`D-101`), Feature-Boundary, Release ohne Fault-Code, `cargo fuzz build` aller Targets. Nightly: gezielte Loom-Modelle **L1** (Pin-Registry), **L2** (WAL-Writer-Aktor), **L3** (Applier/`visible_seq`) unter `contextra_loom` (Attrappe `loom__testkit` entfernt), Miri (Nightly-Toolchain auf festes Datum gepinnt: `sys`, `simd`-Fallback, WAL-/Manifest-/Vektor-Parser), Fuzz-Smoke 60 s (Priorität JSON-RPC & Prompt-Injection-Guard), `E2E-0` auf allen drei OS. `./scripts/verify.sh` gibt `<promise>COMPLETE</promise>` nur aus, wenn alle Pflicht-Gates des Pakets (bei Store inkl. `--fault` und `--features fault-injection,test-hooks`, `K-031`) grün sind.

### 10.2 Benchmark-Gates (Referenzhost R1)

**R1** = AMD Ryzen 5 3500U, 4C/8T, 9,6 GiB RAM, ext4, `fsync` wirksam. Messregeln `D-38`: Swap = 0, Thermik < 85 °C, CV < 15 %, kein `SETUP_DOMINIERT`, kein Einzellauf; sonst `INVALID ⇒ FAIL`. Absolute Werte gelten nur auf R1; auf anderen Hosts nur Verhältnis- und Skalierungsgates. Gates werden nur verschärft.

| Bereich | Messwert R1 (Quelle) | Gate |
| --- | --- | --- |
| RRF 2×10k | 11,46 ms (`bench-20261202`) | ≤ 600 µs (`D-39`) |
| SSI 1000 Reads | 97 µs | *entfällt ab `V3` (`D-83`: FCW ersetzt SSI)* |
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

Pflicht für jede Änderung an WAL, Flush, Manifest, `write_atomic`, `fsync`, Dokument-Transaktion und Ingest-Fortschritt: deterministische Tests mit `CrashVfs`/`FaultVfs` je Absturzpunkt; 3-Wege-Tail-Klassifikationstests (`Torn` / `Ambiguous` unter `Quarantine` & `Fail` / `Corrupt`, `D-81`); Subprozess-Zeugenprotokoll (`K-020`: Eltern assertieren ≥ 1 ACK vor Kill); `MFW5` Klartext+AEAD-Fixtures; Ablehnungs-Fixtures für Altbestände (`MFW2`/`3`/`4`, `__tx_intent:*`, Store ohne `keys.hdr`) ⇒ `UnsupportedStoreVersion`, Verzeichnis bitgleich (`D-92`); Outcome-Tests `T-OUT-1`…`4` (`D-89`); Replay-Apply-Fehler ⇒ `WalApplyFailed` (`D-90`); Quarantäne blockiert `erase` (`D-91`); Streaming-Replay 1-GiB-RSS-Gate (< 64 MiB); Kill-Test des Ingest-Workers; ENOSPC-Test (`ReadOnlyDegraded`, danach `erase(…, Purged)` ⇒ `Sealed` über die Reserve, Crash zwischen Kürzen der Reserve und `rename`, `D-98`); Scanner-Rot-Probe je Schicht (blinde Prüfroutine ⇒ Nachweis ungültig, `T-SCAN-1`, `D-102`). **Rev. 9/10:** Crash vor/nach Batch-Append (Dokument in allen Signalen oder in keinem, T-6); Crash an jedem Schritt des verschmolzenen Flushs (Manifest zeigt alt oder neu, nie gemischt); Neustart-Äquivalenz nach `kill -9` (T-13); korrupter Datensatz/Segment ⇒ typisierter Fehler oder Quarantäne (T-14).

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
| **V Verschmelzung (`D-76`, `D-79`…`D-103`)** | V0 | Rot-Tests der Hypothesen `A-01`, `A-02`, `A-07`, `A-13` (T-1, T-3, T-7a, T-13 u. a.), Subprozess-Zeugenprotokoll, `MFW5`-Klassifikationstests, `PA-24`-Nachweis, Triage der 4 realen Defektklassen aus `ad9f3cd99:crates/contextra-db/tests/` (`D-87`), Rot-Tests `T-REUSE-1`, `T-OUT-1`, `T-APPLY-1`, `T-QUAR-1`, `T-RMW-1` (`docs/ENTSCHEIDUNGEN.md` §1h, `V0`-Testspezifikation), `PA-25`-Inventar, Gate `D-93` aktiv, Arch-Gate `D-94`, Rot-Test `T-SCAN-1` (`D-102`) | Tests rot aus dem richtigen Grund |
| | V1 | `CommitSeq`, `SnapshotRegistry::pin_current` (+ Loom L1), `QueryScope`, Flat-Scan + HNSW-Background-Accelerator, `contextra-rank` → `engine`, eine RRF-Konstante, Frist für Lese-Halter (`D-66`, `D-70`, `D-71`, `D-79`, `D-103`, `A-21`) | B-8, T-18, Loom L1, Frist-Test mit `MockClock` |
| | V2 | `ChunkSlot`, `OnceLock`-`VisTable` (mit `NEVER`, ohne `arc-swap`), `seq_log`/`tbs:` entfernen (`D-68`, `D-79`, `D-88`) | T-1, T-4, T-11, Reuse-Differenztest `T-REUSE-2` |
| | V3 | `MFW5` (Klartext + AEAD-verkettet, Streaming-Replay, 3-Wege-Tail-Klassifikation), WAL-Writer-Aktor (atomar `CommitSeq`+`ChunkSlot`+FCW) → Applier-Task (Loom L2/L3), Rückbau Saga/Intents/Observer/SSI/Legacy-Replay, Ablehnung von Altbeständen (`D-92`), `CommitOutcome` (`D-89`), totales `apply_batch` + Apply-Reservierung (`D-90`), Quarantäne als Löschschicht (`D-91`), Katalog/Fingerprint im Aktor (`D-97`), `mvcc`/`sync` → `store` (`D-67`, `D-74`, `D-80`…`D-83`; übernimmt F0.3) | B-1, T-6, T-7a, `E2E-1`, Ablehnungs-Fixtures, `T-OUT-1`…`4`, `T-APPLY-1`/`2`, `T-QUAR-1` grün |
| | *Pilot* | nach `V3` + `F0.4` + `F2.3` + `F2.4` (`D-76`) | Pilot mit echten Daten |
| | V4 | Verschmolzener Flush (`FlushBarrier`), Vektor-/Text-Segmente, Start ohne Neuaufbau, `vector/persistence/durable.rs` → `sys`, Teildateien ≤ `max_rewrite_file_bytes`, Flush ohne gesperrte Slots, Scanner für Vektor-/Textsegmente (`D-69`, `D-70`, `D-80`, `D-98`, `D-99`, `D-102`) — nach dem Pilot | B-7, T-13, T-14 |
| | V5 | Synchrone Index-Traits, Graph-Feature (`D-72`, `D-73`) — nach dem Pilot | Arch-Gate, Build mit/ohne `graph` |
| **F0 Durchstich** | F0.1 | `E2E-0`…`E2E-3` als rote Tests anlegen | Tests rot aus dem richtigen Grund |
| | F0.2 | `contextra-infer-ollama` → `contextra-infer-http` (+ OpenAI-Dialekt), Workspace, `capabilities.toml`; Provider-Fabrik, Fingerprint, degradierter Modus (`D-48`) | `E2E-2` grün |
| | F0.3 | Dokumentmodell (`D-49`) — **in V3 aufgegangen** | `E2E-1` (mit `search`) grün |
| | F0.4 | `contextra-cli` mit `mcp`, `ingest` (Text-Formate, Chunker v1 aus dem Archiv), `search`, `delete`, `doctor` | `E2E-0` (ohne PDF/DOCX) grün auf drei OS |
| | F0.5 | CI-Matrix drei OS (`D-57`), Fuzz-Manifeste, Runner fail-closed, Sprachgate (`D-101`) | CI grün, Rot-Probe Sprachgate |
| **F1 Korrektheit** | ~~F1.0~~ | ~~MVCC `WP-03` abschließen~~ — **entfällt (`D-83`: `U-02` am `55e121e26` grün, SSI entfällt in `V3`)** | – |
| | F1.1 | Clippy-Nullstand (`-F`-Integritätsgate, `D-85`) | 0 Warnungen |
| | F1.2 | Löschkern fertig, `EraseTarget::Document` über Manifest, gebündelte Löschkosten (`D-99`), Scanner mit echter Positivkontrolle und Messart (`D-102`), `stage` in Löschantworten (`D-101`) | `deletion_e2e` 3× stabil, `T-SCAN-1` grün, Zählertest `D-99` |
| | F1.3 | Fundament `sys`/`types`/`ports`: Fehlervarianten R-6 (inkl. `UnsupportedStoreVersion`, `WalTailAmbiguous`, `WalApplyFailed`), `FsClass`, Windows-`DirSyncStatus` + `MoveFileExW` (`D-84`), `SnapshotExpired` (`D-103`) | Tests auf drei OS |
| | F1.4 | SSTable V5 (`bloom_hash_id`), ENOSPC-Pfad (`ReadOnlyDegraded`, Neuschreib-Reserve `D-98`), `encryption-at-rest`-Feature entfernen (`D-85`), `C1`/`Audit F-30`/`F6` (`MFW5` in `V3`) | Crash-Matrix §10.3 |
| | F1.5 | `bincode`-Ersatz (Default-Crates), Checkpoint-Fixes | Restore-Crash-Test, Checkpoint-Gates |
| | F1.6 | Argon2id-Schlüsselhülle (`D-63`, ohne Migration per `D-92`) | Ablehnungs-Fixture Store ohne `keys.hdr`, Crash-Test, Ableitung ≤ 1 s |
| | F1.7 | Dead-Code-Rückbau `rank`/`graph` nach `D-64` | `tests/arch` grün |
| **F2 Nutzen** | F2.1 | `contextra-ingest`: `pdf`, `docx`, `email`, Worker-Prozess mit Linux-Sandbox (`E-57`), PII-Markierung, Fehlerliste (`D-50`) | `E2E-0` vollständig, Fuzz baut |
| | F2.2 | Embedding-Ökonomie, Bulk-Commit, Wiederaufnahme, `reembed` (`D-51`) | Re-Ingest-Gate, `E2E-3` |
| | F2.3 | Kontext-Packer `recall` + MCP-Tool (`D-52`, Blockgrenzen `E-57`); `E2E-1` auf `recall` | Packer-Gate, Golden-Tests |
| | F2.4 | Zugriffsfilter (`D-54`), BM25-Statistik über `QueryScope` (`D-100`) | Property-Test: kein Treffer ohne Label; Scores unabhängig von unzugänglichen Dokumenten |
| | F2.5 | Eval-Suite + Goldsets + Kalibrierung (`D-59`) | Hybrid ≥ bester Einzel-Retriever |
| **F3 Leistung** | F3.1 | Keyspace `t:1:`, `AutoExtractionState`, `types_bench` (`contextra-db` bereits entfernt per `E-52`) | `tests/arch` |
| | F3.2 | Store-Lesepfad (`D-42`, `SealedMap`), Scans (`S-05`), `multi_get_at` (ohne SSI-Anteil, `D-83`) | Store-Gates §10.2 |
| | F3.3 | Rank-Kern + Hybrid parallel + `FilterIndex` + Teilausfall-Semantik (`D-39`, `D-44`) | Hybrid-Gate |
| | F3.4 | Vektor: Flat/HNSW adaptiv, lesender Suchpfad, Delete-and-Backfill, gefilterte Ausführung (`D-53`, `D-43`) | Vektor-Gates, Messung `compact_retired_ratio` (`D-95`) |
| | F3.5 | Text-Skalierung, `heading_path`-Feld, Statistik-Cache (`R-02`, `D-64`, `D-100`) | Text-Gates, `D-44` mit 1/8/32 Labels |
| | F3.6 | Ressourcenbudget, Admission, Compaction-Drossel (`D-55`), Messung `erase_rewrite_window` (`D-99`) | RSS- und Compaction-Gate, Query-p99 im Lösch-Schwall ≤ 2× Leerlauf |
| | F3.7 | Graph hinter Feature, Default aus (`D-58`); blockiert 1.0 nicht | Build mit/ohne Feature |
| **F4 Freigabe** | F4.1 | Vollständiger validierter Messlauf auf R1, Nightly Deep-Checks | 0 FAIL, 0 INVALID |
| | F4.2 | Installer/Pakete je OS, SBOM, Sicherheits-Meldeweg (CRA), `backup`/`restore` | Release-Checkliste |
| **Nach 1.0** | – | `contextra-py`, `privacy-lite`, Graph einschalten (`D-58`), `xlsx`/`pptx`/`odf`/`html`, Zoom-Stufen | je §3.3 |

**Parallelspur GUI (`D-65`, `D-85`).** Zurückgestellt nach 1.0 bis eine Advisory-freie `eframe`-Version vorliegt; `G.3` ist endgültig verworfen.

| WP | Inhalt | Vorbedingung | Gate |
| --- | --- | --- | --- |
| `G.0` | Grundgerüst: Crates, Schichten, Platzhalter, Mock | – | Crate-Tests, `tests/arch` (erledigt) |
| `G.1` | Lesen: Suche, Dokument, Collections, Diagnose, Lock-Anzeige | nach 1.0 + Advisory-freies `eframe` (`D-85`), CI-Matrix (`F0.5`), Benchmark (§3.3) | `GUI-A1`, `GUI-A2` |
| `G.2` | Löschen: Plan, Ausführung, Status, Collection | `G.1`, `V3` (Dokumentmodell), `F1.2`, Dokumentzahl im Löschplan | `GUI-A3`, `GUI-A4` |

Ausführliche Pakete (Scope, Abhängigkeiten, Alt-ID-Zuordnung `R0.1`…`R4.1`): `TASKS.md`.

---

## Anhang A – Entscheidungsregister

Entscheidungen (`D-01`…`D-103`), Wortlaut **aller** Errata (`E-xx`) und Prüfaufträge (`PA-xx`) stehen ausschließlich in [`docs/ENTSCHEIDUNGEN.md`](ENTSCHEIDUNGEN.md) (Rev. 12; Errata in §1e). Befunde stehen in [`docs/fehlerinventar.md`](fehlerinventar.md). Dieser Anhang führt keine Kurzfassung mehr, damit es keine zweite Fassung gibt (Bereinigung vom 2026-12-08).
