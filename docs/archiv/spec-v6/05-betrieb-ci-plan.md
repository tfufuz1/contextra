<!-- Teil von docs/SPEC.md (MSA v6.0). Index: docs/SPEC.md. Nur diesen Teil lesen. -->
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

**Stand und Ziel (`D-113`).** Am `HEAD ec076072c` blockiert nur `ubuntu-latest`; macOS und Windows laufen mit `continue-on-error`. Ab `F0.5` blockieren alle drei. Ab `F0.5` laufen zusätzlich `python3 tools/docs_consistency.py --self-test && python3 tools/docs_consistency.py` (`D-106`) und das Sprachgate `tools/check_wording.py` (`D-101`).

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
| Recall@10 auf echten Embeddings, `ef=64` | 0,604 nur Zufallsdaten | ≥ 0,95; CI-Fixture 5 000 × 384 f16, R1 ≥ 25 000 Chunks (`D-121`, `D-122`) |
| **Flat-Scan 20k×384 SQ8 + Rescoring** | – | p50 ≤ 1 ms (`D-53`); Schwelle selbst ist Ziel (`E-V1`) |
| Hybrid-Query 100k×384 | nicht gemessen | BM25: p50 ≤ 10 ms, p95 ≤ 30 ms (`D-153`) |
| **`recall` (Packer) über 50 Kandidaten** | – | ≤ 0,5 ms zusätzlich zur Hybrid-Query (`D-52`) |
| Hyperedge-Insert | 515 µs/Kante | ≤ 5 µs (`D-45`, nur für Feature `graph`) |
| Analyzer kurz DE | 3,68 µs | ≤ 2,5 µs (`D-45`) |
| **Ingest ohne Embedding** | – | ≥ 2000 Chunks/s Markdown, ≥ 200 Seiten/s PDF-Text (`D-50`) |
| **Re-Ingest unveränderter Ordner** | – | 0 Embedding-Aufrufe, ≥ 10× schneller als Erst-Ingest (`D-51`) |
| **RSS 100k Chunks × 384 d** | – | Pflicht ≤ 1 GiB, Ziel ≤ 512 MiB, nur BM25 (`D-153`) |
| **Query-p99 während Compaction** | – | ≤ 2× Leerlauf-p99 (`D-55`) |
| **Kaltstart bis erste Antwort (100k Chunks)** | – | erste Suche Pflicht ≤ 5 s, Ziel ≤ 2 s (`D-153`) |
| Recall@10 bei ≤ 20 % gelöschten Knoten (Reparatur), darüber Neuaufbau | 0,436 nach 50 % (`partial_rebuild`, Zufallsdaten) | ≥ 0,95 auf echten Embeddings (`D-122`) |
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
Der Binary-Vertrag (Unterbefehle, Flags, JSON-Form, Umgebungsvariablen) steht in `tests/e2e/README.md` und ist Teil dieser Norm (`D-147`). Bis `F0.5` ist Linux das Gate; die Plattformspalte gilt ab `F0.5` (`W-89`).

| `E2E-0` | Release-Binary, frisches Verzeichnis: `ingest` eines Fixture-Ordners (MD, PDF, DOCX) → `search` findet Kanarienwort mit Quelle → `delete` → `search` leer → Neustart → weiterhin leer | Linux, macOS, Windows |
| `E2E-1` | MCP über Stdio: `initialize` → `insert` (langes Dokument, ≥ 3 Chunks) → `search` (ab `F2.3`: `recall` mit Budget) → `delete` → kein Chunk auffindbar | alle |
| `E2E-2` | Start ohne Embedder: Server läuft, BM25-only mit `degraded`; Start mit Provider holt `pending` nach | Linux |
| `E2E-3` | `kill -9` während Bulk-Ingest; Neustart setzt fort, kein halbes Dokument sichtbar | Linux, Windows |
| `GUI-A1` | Start ohne Embedding-Provider: Modus BM25-only mit Hinweis, kein Fehler | Linux |
| `GUI-A2` | `Shutdown` endet im Zeitlimit; Sperre frei, zweite Instanz öffnet | Linux |
| `GUI-A3` | Löschen wirkt: einfügen, finden, `erase` über die GUI-Schicht, Suche leer | Linux |
| `GUI-A4` | Dry-Run stimmt: angezeigte Dokumentzahl entspricht der tatsächlich gelöschten | Linux |

### 10.5 Eval-Suite und Freigabe (`D-170`, PS §9)

**MVP.** Realkorpus im Repository, ≥ 50 handgeprüfte Abfragen, unabhängige Python-BM25-Referenz; Messgrößen R@10, MRR, nDCG@10, Median- und Maximal-Nutzlast; ein gesättigter Benchmark ist kein Beleg. Gates G-BUG, G-DE, G-MEM, `E2E-0`, G-RET, G-DEL, G-DUR, G-INJ, G-UX (PS §9.1) laufen gegen das Release-Binary ohne `#[ignore]`.

**Nach dem MVP** (kein Freigabe-Gate): `contextra eval` misst Recall@k, MRR, nDCG@10, p50/p95/p99 auf Goldsets und meldet N und Teststärke. Pflicht-Goldsets: (a) deutscher Unternehmenskorpus mit 450 Fragen (≥ 20 % ohne Antwort) auf ≥ 25 000 realen Chunks; (b) Repo-Korpus mit ≥ 60 Fragen. **Freigabe:** Nicht-Unterlegenheit gegenüber dem letzten Release — Δ nDCG@10 ≥ −0,02 und Δ Recall@10 ≥ −0,02 (einseitiger gepaarter t-Test, α = 0,05) auf dem zusammengelegten Goldset, p95 ≤ +20 %. **Verbesserungen** (neuer Default) brauchen Δ ≥ +0,02 mit gepaartem t-Test und Benjamini-Hochberg-Korrektur über alle Varianten des Experiments. Unter 450 Fragen ist das Ergebnis `INVALID`; das blockiert `F4.1`, nicht einzelne PR. Recall-Gates laufen auf eingefrorenen echten Embeddings; Zufallsvektoren nur als Belastungstest.

### 10.6 Werte mit Messvorbehalt (`D-117`)

Jeder Wert hier ist ein **Ziel**. Er gilt als Default, bis das Experiment auf R1 einen Messwert liefert; dann ersetzt der Messwert das Ziel per Registereintrag.

| Wert | Ziel | Experiment (Datensatz, Gerät, Schwelle) | Rückfall | WP |
| --- | --- | --- | --- | --- |
| `flat_threshold` | 20 000 | `E-V1`: N ∈ {5k, 10k, 20k, 40k} × d ∈ {384, 768}, R1; größtes N mit Flat-p50 ≤ HNSW-p50 bei Recall@10 ≥ 0,95 | gemessener Crossover | `F3.4` |
| HNSW-Neuaufbau-Anteil | 20 % gelöschte Knoten | `E-V2`: Kadenz 10/15/20/25 %, 4 Seeds, 500 Anfragen, R1 | letzter Punkt mit Recall@10 ≥ 0,95 | `F3.4` |
| Filter-Umschaltgrenze | `|allowed| ≤ flat_threshold` | `E-V3`: Selektivität 0,1/1/5/20 %, 500 Filteranfragen | gemessene Grenze | `F3.4` |
| Fusion | RRF `k = 60`, 1,0/0,65/0,35 | `E-F1`: CC `α ∈ {0,3…0,8}`, RRF `k ∈ {10, 20, 60}`, Goldset §10.5 | RRF bleibt | `F2.5` |
| BM25 `k1`/`b` | 1,2 / 0,75 (`D-156`) | `E-T1`: `k1 ∈ {0,9; 1,2; 1,5}`, `b ∈ {0,4; 0,75}` | Bestand | `F3.5` |
| `heading_path`-Gewicht | 2,0 | `E-T1` | 1,0 | `F3.5` |
| `chars_per_token` | 3,0 | `E-P1`: 1 000 deutsche Chunks, Tokenizer von ≥ 3 Modellfamilien; p95-Budgetüberlauf ≤ 5 % | Tabelle je Modell | `F2.3` |
| MMR, Nachbar-Expansion | aus | `E-P2`: 350 QA-Fälle unter 1 500/3 000 Tokens | aus | `F2.3` |
| Block-Cache SIEVE | SIEVE | `E-S1`: SIEVE vs. S3-FIFO, Trefferquote | SIEVE | `F3.2` |
| `compact_retired_ratio` | nach `D-95` | `F3.4`-Messung (10–30 %) | Bestand | `F3.4` |
| `erase_rewrite_window` | 5 s (`D-99`) | `F3.6`-Messung | Bestand | `F3.6` |
| Argon2id m/t/p | 64 MiB / 3 / 1 | Ableitungszeit auf R1 ≤ 1 s | m = 32 MiB | `F1.6` |
| Worker-Speicherlimit | 512 MiB | 95. Perzentil PDF-Korpus | 1 GiB | `F2.1` |
| Rerank-Latenz | p50 ≤ 100 ms bei 50 Paaren | `E-R1`, R1 | Rerank bleibt aus | `F3.3` |

## 11. Arbeitsplan (`D-168`, PS §10)

Jede Phase endet mit einem Gate, dessen Nachweis reproduzierbar im Repository liegt. Die Schritte stehen in §10 der `PLAN.md` je Crate, Abschnitt „Rev. 14“.

| Phase | Inhalt | Crates (`PLAN.md`) | Exit-Gate |
| --- | --- | --- | --- |
| 0 Hygiene | Entscheidungen festhalten, Git-Artefakte entfernen, `default-members`, Reifegrade, README, Feature-Freeze, F-12, F-13 | `types`, `store`, `cli`, `mcp`, `gui`, `graph`, `checkpoint` | `cargo build` baut das Produkt; Index ohne `target*`; Doku-Gate grün |
| 1 Kernfehler | F-02, F-04, F-05, F-06, F-07, NUL-Prüfung, `engine()` schließen | `engine`, `store`, `contextra`, `mcp` | G-BUG |
| 2 Textsuche | `contextra-text` in die Engine, `TextTail` löschen, Stemmer, Analyzer-Fingerabdruck | `text`, `engine`, `tests/arch` | G-DE, F-01-Test, Referenz innerhalb 0,01 R@10 |
| 3 Ingest und CLI | Fassaden-Ingest, Chunker, `recall`-Quelle, CLI `ingest`/`search`/`delete`/`purge`, MCP-Format | `ingest`, `contextra`, `engine`, `cli`, `mcp`, `tests/e2e` | `E2E-0`, Median-Nutzlast < 2 KB, G-UX |
| 4 Löschung und Schutz | physisches `delete`, `--soft`, `purge`, Verifikation, MCP-Sperre, Begrenzer, Angriffsset | `engine`, `contextra`, `cli`, `mcp`, `testkit` | G-DEL, G-INJ |
| 5 Messung | Realkorpus, Referenz, 20k/100k Chunks, `kill -9` in CI, Loom, AST-Gate `u64::MAX` | `contextra-bench`, `tests/arch`, `tests/e2e`, `store` | G-RET, G-MEM, G-DUR |
| 6 Nutzertest | fünf Personen; Hybrid-Messung, falls lokales Modell vorhanden | – | Protokoll und Entscheidung dokumentiert |

### 11.1 Frühere Arbeitspakete (Zuordnung, nicht mehr Reihenfolge)

`PLAN.md` und Fehlerinventar führen noch die WP-Kennungen aus Rev. 13. Maßgeblich für Reihenfolge und Umfang ist die Phasentabelle; ein WP, dessen Inhalt keiner Phase dient, ruht.

| Nr. | WP | Inhalt | Crates (`PLAN.md`) | Gate |
| --- | --- | --- | --- | --- |
| 1 | `V0` | Rot-Tests `T-1`, `T-3`, `T-7a`, `T-13`, `T-REUSE-1`, `T-OUT-1`, `T-APPLY-1`, `T-QUAR-1`, `T-RMW-1`, `T-SCAN-1`; Format-Golden-Fixtures `store_format` 6 (`D-111`); Gates `D-93`, `D-94` aktiv; Crash-Matrix als Tabelle (`D-145`) | `store`, `testkit`, `tests/arch` | Tests rot aus dem richtigen Grund |
| 2 | `V3E` | Engine schreibt nur über `submit_commit` mit `PutManifest`/`expected_version`; `CommitApplier` für Vektor-, Text-, Zeitsicht; Altpfad `transaction/` entfernt (`D-118`, `D-140`); behebt `ST-02`, `ST-13`, `ST-36`, `A-05`, `A7` | `engine`, `store`, `ports` | `delete_document_removes_every_chunk_across_restart`, `T-OUT-1`…`4`, Arch-Gate `TxBuffer` = 0 außerhalb `store`, `E2E-1` mit `search` |
| 3 | `F0.2` | Provider-Fabrik in `infer-http`, Composition Root `contextra` (`D-138`, `D-141`), Fingerprint, degradierter Modus, Loopback-Regel (`D-125`) | `infer-http`, `contextra`, `cli` | `E2E-2` grün; Arch-Gate Fassadenkanten |
| 4 | `F0.6` | `contextra-ingest` als Member: Ring 2, Kante `types`, Abhängigkeiten nur der Text-Formate, Nicht-1.0-Formate entfernt (`D-139`) | `ingest` | `cargo build -p contextra-ingest --locked`, Fuzz-Targets bauen |
| 5 | `F0.4` | CLI `ingest`, `search --json`, `delete`, `doctor`; Chunker v1 in `ingest`; `engine/src/chunker` entfällt (`D-143`) | `cli`, `ingest`, `contextra`, `engine` | `E2E-0` (Text-Formate) grün auf Linux |
| 6 | `F0.5` | CI drei OS blockierend (`D-113`), `capabilities.toml` nach Register Teil 9, `docs_consistency.py` und `check_wording.py` in CI, E2E-Job, Loom- und Fuzz-Build-Jobs (`BX-09`), Ausgabepfade generierter Berichte (`D-119`) | `tests/arch`, `tests/e2e`, Werkzeuge | CI grün auf drei OS; Rot-Probe je neuem Gate |
| 7 | `F1.1` | Clippy-Nullstand (`-F`-Gate, `D-85`), Triage `D-93`-Fundstellen | alle | 0 Warnungen |
| 8 | `V1` | `QueryScope` (`D-140`), `SnapshotRegistry::pin_current` + Loom L1, Flat-Scan + HNSW-Beschleuniger, `rank` → `engine` (`D-135`), eine RRF-Konstante, `max_pin_age` (`D-103`) | `engine`, `vector`, `rank`, `store`, `mcp`, `contextra-bench` | B-8, T-18, Loom L1, Frist-Test mit `MockClock` |
| 9 | `V3R` | `sync` → `store` (`D-128`), Observer-Testreste (`ST-23`), Truncate-Nebenläufigkeit (`BX-03`), Modul-Doku `store/src/lib.rs` | `store`, `sync` | Loom L2/L3, `tests/arch` |
| 10 | `F1.8` | Rückbau Fremdmodule in `engine`, `infer-http`, `mcp`; MCP-Rechte-Stufen (`D-142`) | `engine`, `infer-http`, `mcp` | `tools/list` je Stufe; Zeilenzahl sinkt |
| 11 | `F1.9` | `gui` aus dem Workspace (`D-144`) | `gui`, `cli` | `cargo deny check` ohne `eframe`-Ausnahme |
| 12 | `F2.3` | Kontext-Packer `recall` + MCP-Tool, Marker `D-123`, Token-Schätzung | `engine`, `crypto`, `mcp`, `cli` | Golden-Test byte-gleich; `E2E-1` auf `recall` |
| 13 | `F2.4` | Zugriffsfilter (`D-54`), BM25-Statistik über `allowed` (`D-100`, `D-133`), Direktzugriffe durch `QueryScope` (`W-121`) | `engine`, `text` | Property-Tests: kein Treffer ohne Label; Scores unabhängig von unzugänglichen Dokumenten |
| 14 | `F2.1` | Ingest `pdf`, `docx`, `email`, Worker-Prozess mit Limits (`D-139`), PII-Markierung, Fehlerliste | `ingest`, `cli` | `E2E-0` vollständig, Fuzz baut, Worker-Kill-Test |
| 15 | `F2.2` | Embedding-Ökonomie, Bulk-Commit, Wiederaufnahme, `reembed` (`D-51`, `W-93`) | `engine`, `cli` | Re-Ingest-Gate, `E2E-3` |
| – | *Pilot* | nach Nr. 1–15 (`D-76`) | – | Pilot mit echten Daten |
| 16 | `F1.2` | Löschkern fertig, `EraseTarget::Document`, `D-99`, Scanner mit Positivkontrolle (`D-102`), `stage` in Antworten, SSD-Grenze (`D-125`) | `store`, `engine`, `mcp`, `cli`, `testkit` | `deletion_e2e` 3× stabil, `T-SCAN-1` grün |
| 17 | `F1.3` | `types`/`ports`/`sys`/`simd`: `ErrorClass` (`D-110`), `FsClass` echt, `DirSyncStatus`, `SnapshotExpired`, NaN an der Einfügegrenze | `types`, `ports`, `sys`, `simd` | Tests auf drei OS |
| 18 | `F1.4` | SSTable V5, ENOSPC-Pfad mit Reserve (`D-98`), `wal inspect\|repair` | `store`, `cli` | Crash-Matrix §10.3 |
| 19 | `F1.5` | `bincode`/`sha2`/`docid-128` entfernen (`D-126`, `D-133`), `checkpoint` ohne Hardlinks über `sys` (`D-137`), `serde_json` ohne Advisory | `types`, `text`, `graph`, `checkpoint` | `cargo deny` mit `ignore = []`, Restore-Crash-Test |
| 20 | `F1.6` | Argon2id-Schlüsselhülle, `WalHmac` entfernen, `SecretString` (`D-131`) | `crypto`, `store` | Ablehnungs-Fixture ohne `keys.hdr`, Ableitung ≤ 1 s |
| 21 | `F1.7` | Rückbau `graph`-Module (`D-134`) | `graph`, `engine` | `tests/arch` grün |
| 22 | `V4` | Verschmolzener Flush, Vektor-/Text-Segmente, Start ohne Neuaufbau, Teildateien, Scanner für Segmente (`D-69`, `D-70`, `D-80`, `D-98`, `D-99`, `D-102`) | `store`, `vector`, `text`, `sys`, `engine` | B-7, T-13, T-14, Kaltstart-Gate |
| 23 | `F2.5` | Eval-Suite, Goldsets (`D-121`), Experimente `E-F1`, `E-A1` | `cli`, `contextra-bench` | §10.5 |
| 24 | `F3.1`…`F3.6` | Leistung: Keyspace/Typen-Bench, Store-Lesepfad + `E-S1` (`PA-39`), Hybrid parallel + Rerank-Feature (`E-R1`), Vektor (`E-V1`…`E-V3`, `PA-38`), Text (`E-T1`, `PA-36`), Ressourcenbudget | je WP | §10.2, §10.6 |
| 25 | `V5`/`F3.7` | Synchrone Index-Traits; `graph` optional, Default aus, nicht in `default-members` (`D-72`, `D-73`, `D-134`) | `engine`, `graph` | Build mit/ohne `graph` |
| 26 | `F4.1` | Vollständiger Messlauf auf R1 (`PA-37`), Nightly Deep-Checks | `contextra-bench` | 0 FAIL, 0 INVALID |
| 27 | `F4.2` | Pakete je OS, SBOM, Meldeweg, `backup`/`restore` (`D-137`) | `cli`, `checkpoint` | Release-Checkliste |
| – | nach 1.0 | `contextra-py`, `privacy-lite`, Graph als Default, `gui`, weitere Formate, Worker-Sandbox | – | je §3.3 |

Erledigt oder aufgegangen: `F0.1` (Rot-Tests `E2E-0`…`E2E-3` liegen in `tests/e2e`), `F0.3` (in `V3`/`V3E`), `F1.0` (`D-83`), der Store-Teil von `V2` und `V3` (Code am HEAD, `D-104`, `D-105`); der Vektor-Teil von `V2` (`seq_log`, `A-03`, `A-04`) geht in `V1` auf (`W-137`). GUI-Pakete `G.1`/`G.2` nach 1.0 (`D-144`).

---

## Anhang A – Entscheidungsregister

Entscheidungen (`D-01`…`D-170`), Wortlaut aller Errata (`E-xx`), Prüfaufträge (`PA-xx`) und Widersprüche (`W-xx`) stehen ausschließlich in [`docs/ENTSCHEIDUNGEN.md`](../ENTSCHEIDUNGEN.md) (Rev. 13). Befunde stehen in [`docs/fehlerinventar.md`](../fehlerinventar.md). Dieser Anhang führt keine Kurzfassung.
