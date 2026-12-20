# D-208 — Wurzelkorrektur, Hybrid-Entscheidung und Implementierungsspezifikation (P01–P20)

**Status:** Angenommen 2026-12-18 (Rev. 3 — konsolidiert & widerspruchsfrei) · **Code-Basis:** `HEAD 6a0c70380` · **Ergänzt / Präzisiert:** `D-184`, `D-185`, `D-186`, `D-187`, `D-195`, `D-196`, `D-197`, `D-198`, `D-201`, `D-202`, `D-203`, `D-204`, `D-207` · **SPEC:** §2.5, §4, §5, §6, §8, §9, §10, Anhang A

**Kurzfassung.** Der 8,5-Stunden-End-to-End-Lauf vom 17./18.12.2026 (`evidence/bench-20261217T164344Z-f9e595156/`, Commit `f9e595156`, 286 Schritte, 233 grün, 50 rot, 1 Timeout, 1 Partial, 1 Info) sowie die Tiefenanalysen (`PROBLEM_DOSSIER.md`, beide Deep-Research-Berichte unter `docs/` und die Store-Entwürfe in `docs/physical-ai/`) belegen das harte Durability- und Löschfundament des Kerns (5/5 erschöpfende Power-Loss-P6-Tests, 753/753 Store-Tests über 6 Läufe ohne Flake, 11.244 echte `fsync`/`fdatasync`-Syscalls via `strace`, 50 `SIGKILL`-Zyklen mit 4.788 quittierten Writes und 0 Verlusten, 0 Byte-Residuen nach Löschung gegenüber 2 bei SQLite). Zugleich trennen die Analysen **fünf Mess- und Test-Artefakte** sauber von **realen Produkt-, Korrektheits- und Architekturdefekten**. Dieses Dokument fixiert den Stand am `HEAD 6a0c70380` (16 bearbeitete Befundgruppen / 18 Commits), entscheidet die **Hybridlösung aus `docs/physical-ai/`** endgültig, legt die drei Produkt-Phasen (**Phase 1–3**, klar getrennt von den optionalen `kern9`-**Wellen 0–3** in `D-207 §6.1`) sowie die Experimente **`EXP-1`–`EXP-7`** (klar getrennt von den Architektur-Achsen `E1`–`E10` in `D-207 §2.1`) fest und verknüpft `PROBLEM_DOSSIER.md` (`P01`–`P20`) 1:1 mit den Backlogs.

**Namenskonvention (widerspruchsfrei zu `D-207`):**
- **Produkt-Phasen (`D-208`):** `Phase 1` (Stabilisierung & Abnahme, entspricht `D-207 S0/S1`), `Phase 2` (Leistung, Vektor, Concurrency & Store-Entscheidung = Format-unabhängige Spur A + `S2a` Härten / `S2b` Neubau, Release 1.0 / Gate A), `Phase 3` (Physical AI, DE-Retrieval, Kalibrierung & Formale Härtung, Release 1.1 / Gate B).
- **Store-Neubau-Wellen (`D-207 §6.1`):** `Welle 0`–`Welle 3` bezeichnen ausschließlich die vier Bauwellen des optionalen Format-9-Kerns (`S2b`, `kern9`).
- **Experimente (`D-208`):** `EXP-1`–`EXP-7` (ergänzen/konkretisieren `M1`–`M7` aus `D-207 §5.2`); `E1`–`E10` sind ausschließlich die Architektur-Achsen aus `D-207 §2.1`.
- **Aufwand (`D-207 §0.1 A5`):** Angabe in Code-Umfang (LoC) und Mindest-Messlaufzeit, nicht in Personenwochen.

---

## 1. Evidenz-Bereinigung (`evidence/` & `target/` vom 17./18.12.2026)

### 1.1 Fünf entlarvte Mess- und Test-Artefakte (kein falscher Umbau)

| Alarm aus Baseline 17.12. | Verifizierte Wurzelursache | Verbindliche Konsequenz |
| --- | --- | --- |
| **Write Amplification 38,8× / 116×** | `WAL_ZERO_BUF_BYTES = 64 KiB` (`crates/contextra-store/src/lsm/actor.rs`) triggert unter Linux 7.3.3 (`ext4` Large Folios ab Linux 6.16) `folio_account_dirtied`, sodass `/proc/self/io write_bytes` je ~2–3-KiB-Commit volle 64 KiB verbucht (~16× Verzerrung; real am Blockgerät ~2,96× im WAL-Mikrotest, ~6,0–6,1× real in Format 8 bei `grp = 1` durch Prezero + Doppelflush `SST` + `CSG2`). | 4-KiB-Prezero + Hintergrund-Pre-Warming umgesetzt (`9f7752f15`, `B-544`); `upsert_batch` (`B-751`) ergänzen; WA ausschließlich über `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD messen (`B-1060` / `EXP-1`). |
| **Single-Commit 7,34 ms (`wal_bench`)** | `iter_custom` legt je Sample einen frischen Store an und amortisiert `prezero + sync_all + sync_dir` über zu wenige Iterationen. Stationär liegen `engine_core_bench` (`2,337 ms`) und `lsm_commit_probe_bench` (`2,433 s` Batch in `evidence/`, `2,819 s` / MAD `441 ms` im isolierten Vorlauf `target/criterion/lsm_commit_probe/`) bei ~1,1× Roh-`fdatasync` (`2,208 ms`). | `wal_bench` auf stationären Store umstellen (`B-548`); kein Umbau der Krypto-Schicht (`encode_frame_aead` kostet `1,47–9,11 µs`). |
| **SIMD `dot n = 385` Proptest rot** | Kein AVX2-Tail-Bug (AVX2 ist 3,5× genauer als Scalar), sondern ein numerisch unzulässiges Testorakel (`1e-4` absolut ohne Konditionszahl $\sum |a_i b_i|$ bei Auslöschung). | **Erledigt (`372ff672c`, `B-251`):** exaktes `f64`-Orakel mit Higham-Mary-Schranke + 0-ULP-Tail-Test. |
| **ASan-RSS-Spike (+83,2 MiB)** | ASans 256-MiB-Standard-Quarantäne und Shadow-Memory machen `/proc/self/statm`-RSS-Assertions unter ASan methodisch ungültig. | ASan-Guard in `redb_operation_sequence` + `ASAN_OPTIONS=quarantine_size_mb=16:detect_leaks=1` umgesetzt (`404ab9346`). **Zusatzbefund aus `evidence/`:** `ps_speicher::f01_updates` flakete auch im normalen Release-Lauf (`stress__contextra__par_1`, `+45,25 MiB`) → `CountingAlloc` (`B-904`) + Umbau & Ursachenprüfung in `B-752`. |
| **Public-API NaN-Overhead (7,2–9,4×)** | Produktive Such- und Indexpfade nutzen bereits `compute_distance_trusted` (`112,2 ns` vs. `806,4 ns` bei `dim = 384`); der Benchmark misst eine unbenutzte Referenzfunktion. | Fused `validate_and_norm_sq` mit branchloser SIMD-Bitmaske (`0x7F80_0000`) + `ValidatedVec<'a>` (`B-252`); Hotpath nicht doppelt validieren. |

### 1.2 Weitere kritische Befunde direkt aus `evidence/` & `target/`

1. **Sanitizer-Abdeckungslücke durch Früh-Abbruch (`AB-2` noch ungedeckt):** Weil `cargo test` nach dem ersten roten Target abbrach, liefen im 17.12.-Lauf real nur **3/13 ASan-Store-Targets**, **4/13 TSan-Store-Targets**, **0/19 TSan-Engine-Targets**, **1/15 ASan/TSan-Vector-Targets** sowie **5/294 Miri-Store-Tests**. `AB-2` (Store-Abnahme in `D-207 §1.5`) verlangt alle **13 Store-Targets** vollständig grün; das Produkt-Gate von Phase 1 verlangt zusätzlich alle Engine- (19) und Vector-Targets (15) grün.
2. **Thermisches Throttling & Swap in `storebench` und `competitive_kv`:** `harness_storebench` lief unter **94,2 °C** (über 88 °C-Gate), 34 Swap-Seiten und `n = 3 < 5` (mechanisch unentschieden, 1/4 Kriterien gewonnen); `competitive_kv` war wegen **8.589 Swap-Seiten** `INVALID`. Alle künftigen Messläufe unterliegen zwingend `B-1071` (`MemorySwapMax=0`, `no_turbo=1`, Start `< 75 °C`, Pause `≥ 85 °C`, `INVALID ≥ 88 °C`, `n ≥ 5`, Vergleichsläufe `n ≥ 10`).
3. **`sys_bench::durability/write_all_durable_4k` nicht belastbar (CV 37,07 %)** und **`scale__30000` Hybrid-Inversion:** Bei 30k Dokumenten war Hybrid-p50 (`6,013 ms`) schneller als Vector-only-p50 (`6,149 ms`), was bestätigt, dass `RECALL_EF_FLOOR = 800` die gesamte Suchlatenz dominierte (in `c04fc47a4` auf `128` korrigiert).
4. **Veraltetes Benchmark-Label:** `crates/contextra-store/benches/memtable_bench.rs:122` heißt noch `new_full_key_blake3_sharding`, nutzt aber längst `XxHash3_64` (bereinigt in `B-548`).

### 1.3 Explizite Anti-Liste (wo keine Zeit investiert wird)

1. **Kein Rewrite des AVX2-`dot`-Tail-Kernels** (Kernel ist korrekt).
2. **Kein Downgrade von AES-256-GCM-SIV auf AES-GCM** (Krypto `< 0,15 %` der Commit-Latenz; Nonce-Misuse-Resistenz bleibt Pflicht).
3. **Kein Wechsel von `XxHash3_64` auf `foldhash` im MemTable-Sharding** (`foldhash` bricht Determinismus, `D-185`).
4. **Kein `io_uring` als Pflicht-WAL-Pfad** (`< 0,1 %` Latenzgewinn bei Millisekunden-`fdatasync`, blockiert durch Docker-Seccomp und `RLIMIT_MEMLOCK = 8 MiB`).
5. **Kein `mmap` als Lesepfad** (`D-196`: `SIGBUS`, Page-Cache-Verdrängung auf Jetson UMA, fehlende DRAM-Nullung).
6. **Kein Wechsel auf SQLite oder eine `redb`-Hybridlösung als Zielarchitektur** (Abschnitt 2).

### 1.4 Bereits am `HEAD 6a0c70380` bearbeitete Befunde (16 Gruppen / 18 Commits, Verifiziert / Statisch geprüft)

| Commit | ID | Gegenstand | Status am `HEAD 6a0c70380` |
| --- | --- | --- | --- |
| `05c88d1f0` | `B-201` | `O_DIRECT`-Wrapper (`AlignedBuffer`, `open_direct_readonly`) in `contextra-sys` | **Erledigt** |
| `ac0346e3b` | P20-Teil | Clippy `.ok()` in `text/memory_index.rs`, `ingest/fuzz` `cargo-fuzz = true`, `EntityId` ab 1 im Graph-Bench | **Erledigt** (Follow-up: `EntityId(NonZeroU64)` `B-57`) |
| `bc555b32c` | P09-Teil | `pin_with_view`-Retry + `pin_view_hook` in `build_scope` | **Teilbehoben** (`ViewSlot` + `get()` + Loom offen: `B-714`) |
| `4f5755268` | P10-Teil | `e2e_3` pollt auf erstes WAL-Segment statt 400-ms-Sleep | **Teilbehoben** (atomare Collection-Anlage offen: `B-55`) |
| `1bc76992e` | P08-Teil | `erase_replacement_name` gegen `ENAMETOOLONG` + IO-Ursache | **Erledigt** |
| `372ff672c` | `B-251` | SIMD `dot`-Proptest: `f64`-Orakel + Higham-Mary-Schranke + 0-ULP-Tail-Test | **Erledigt** |
| `a8f899768` | `B-541` | TSan `chaos_power_cut` Self-Dispatch via `current_exe()` | **Erledigt** |
| `9f7752f15` | `B-544` | `WAL_ZERO_BUF_BYTES = 4 KiB` + Hintergrund-Pre-Warming für Segmentrotation | **Erledigt** |
| `10573c085` | `B-205` | `fallocate_reserve`, `pwritev2_dsync`, `pwritev2_dontcache` in `contextra-sys` | **Erledigt** |
| `427667c71` | `B-540` | `EraseReserve::fill()` nutzt `fallocate(0)` mit Fallback auf Nullung | **Erledigt** |
| `514c8a1c8`, `3c768ac10` | `B-56a/b` | PII-freies `ErasureIoStage`, `erase_segments_cost` unter `flush_mutex`, `PendingBackupLease` → `Busy` | **Erledigt** |
| `fe6f36292` | `B-902` | Loom-Attrappe `loom_erasure` entfernt, `bench_all.py`-Regex korrigiert | **Erledigt** |
| `0067b28bc` | `B-1067` | `r1_measure_smoke` 3/3 grün (16 Metriken) | **Erledigt** |
| `9af012a9d` | `B-545` | 128-Byte-Padding für `BlockCache`-Shards & `BudgetLedger` | **Erledigt** |
| `c04fc47a4` | `B-358` | HNSW-Klippe 20k→30k (`search_into >=`, `RECALL_EF_FLOOR = 128`, `calibrate_ef` in `finish_build`) | **Erledigt** |
| `404ab9346`, `6a0c70380` | `B-543` *(geschlossen → `B-752`)* | ASan-RSS-Guard in `redb_operation_sequence`, `ASAN_OPTIONS` im Runner, `compact_now` vor Baseline in `ps_speicher` | **Teilbehoben** (`CountingAlloc` `B-904` + `ps_speicher` `B-752`) |

---

## 2. Grundsatzentscheidung: Hybridlösung (`docs/physical-ai/`) vs. Format 8 vs. Format 9 (`kern9`)

### 2.1 Verbindliche Bewertung der drei Hybrid-Varianten aus `docs/physical-ai/`

Anhand der realen Messwerte aus `evidence/bench-20261217T164344Z-f9e595156/` (`redb_comparative_bench` und `storebench`) lautet die verbindliche Entscheidung:

1. **Variante H1 (`redb` als voller KV-/Record-Store + eigene `CSG2`/SQ8/BM25-Schicht) — ENDGÜLTIG VERWORFEN (schädlich):**
   - **Realdaten widerlegen jeden Geschwindigkeitsvorteil:** In `redb_comparative_bench` schlägt Contextra Format 8 `redb` bereits bei sequenziellem Schreiben (`437,3 ms` vs. `586,6 ms`, **1,34× schneller**), zufälligem Lesen (`1,28 µs` vs. `1,71 µs`, **1,34× schneller**) und kopierendem Range-Scan (`119,1 µs` vs. `162,0 µs`, **1,36× schneller**) und liegt bei gemischter Last gleichauf (`41,27 ms` vs. `41,84 ms`). Der einzige Vorsprung von `redb` (`80,0 µs` geliehener Scan) ist ein reines API-Thema (`Vec<KvPair>`-Allokation → behoben durch `BorrowingCursor`, `B-549` auf Format 8 bzw. `B-530` auf Format 9).
   - **Architekturbrüche:** `redb` erzeugt 44–60× CoW-Write-Amplification auf kleinen Updates (zerstört eMMC-Lebensdauer), behält gelöschte Nutzdaten in der CoW-Freelist bis `compact()` (bricht `verify-erased` & `INV-ENOSPC-1`), bietet kein natives `O_DIRECT` (Page-Cache-Verdrängung auf Jetson UMA) und zerreißt `INV-COMMIT-1` zwischen `redb` und `CSG2`.
2. **Variante H2 / `D-207` Fallback `F2` (Format-9-Wert-Log + `redb` nur für 48-Byte-Hash-Zeiger) — NICHT NOTWENDIG als Zielarchitektur (reiner Notfall-Fallback):**
   - Auch mit `redb` müssen ~7.500 LoC des neuen Kerns (Wert-Log, Superblock, Commit-Thread, Erasure, Index-Caches) selbst gebaut werden. Der Verzicht auf den ~1.400-LoC-Schlüssellauf-Index erkauft eine **zweite Commit-Datei** (`store.sb` + `redb`), den Verlust von `O_DIRECT` auf dem Schlüsselindex und eine externe Ring-1-Speicherabhängigkeit.
   - **Verbindlicher `F2`-Trigger (identisch zu `D-207 §1.5`):** `F2` bleibt ausschließlich schlafender Notfall-Fallback — ausgelöst **nur**, wenn bei Pfad B (`S2b` Neubau) die eigenen Key-Runs in `kern9`-Welle 1 am Stop-Loss scheitern (oder `F1` in denselben Gates scheitert und kein reines `kern9` gebaut werden kann).
3. **Variante H3 (`K5`: Wert-Log + CoW-B-Tree für Katalog/Relationen) — VERWORFEN:** Zwei Engines für einen kleinen Katalog erhöhen die Komplexität ohne Messgewinn.

### 2.2 Verbindliches Stage-Gate: Format 8 vs. reines Format 9 (`kern9`)

Die großen Engpässe der 17.12.-Baseline (Large-Folio, HNSW-Klippe/Rebuild, SQ8/ARM64, Cutover, `RESERVE`, `BlockCache`, `load_records`) liegen zu ~85 % **oberhalb oder unabhängig von Format 8**. Gleichzeitig trägt Format 8 ~41.400 LoC Altlasten (`SSTable` + `CSG2`-Doppelpersistenz, `B-511`, O(N)-Erase, `tokio` im Store).

**Verbindlicher Zwei-Spuren-Plan (harmonisiert mit `D-207 §1.5 & §6.0`):**

1. **Phase 1 (`D-207 S0/S1`) sofort auf Format 8 abschließen:** Alle offenen P0/P1-Korrekturen (Korrektheit, Sanitizer-Vollabdeckung, Messhygiene `B-1071`, Hardware-Experimente `EXP-1`/`EXP-2`) und Abnahme `AB-1`..`AB-6` (`B-539`). Zulässig im heutigen Kern sind ausschließlich Befund-Korrekturen aus Phase 1 und formatunabhängige Leistungs-/Lesepfad-Korrekturen (`B-55b` als Crash-Lücken-Korrektur, `B-546` `O_DIRECT`, `B-547` Replay, `B-549` `BorrowingCursor`), **keine** Format-8-Sackgassen (`Csg2Kind::Meta` o. Ä.) und kein Format-9-Code vor `B-539`.
2. **Spur A (Format-unabhängig, sofort parallel in Phase 2 / Release 1.0):** ARM64-NEON-`u8` (`B-250`), Batch-SIMD & Cross-ISA-Determinismus (`B-252`, `B-58`), SQ8-Only-`FlatIndex` (`B-350`), segmentiertes ParlayANN-HNSW (`B-359`), `ComputePool` (`B-50b`), `ViewSlot` (`B-714`), `SstableReader` `O_DIRECT` (`B-546`), `BorrowingCursor` (`B-549`), Clean-Open-Index-Cache (`B-43e`), `mlock`-Vault (`B-202`) und Argon2id `p = 4` (`B-302`).
3. **Binäre Go/No-Go-Entscheidung nach `B-539` (`D-207 §1.5`):**
   - **Pfad A (`S2a` Format-8-Härtung für Release 1.0):** Wenn `AB-1`..`AB-4` grün sind und höchstens eine von `AB-5`/`AB-6` verfehlt wird. Format 9 wird vor **Release 1.2** neu bewertet (`D-207 §1.5`).
   - **Pfad B (`S2b` reines Format 9 `kern9` in den `D-207`-Wellen 0–3, ~12.400 neue LoC, −41.400 Altcode):** Wenn ein zweiter struktureller Defekt in `AB-1`..`AB-4` auftritt **oder** `AB-5` (reale Geräte-WA `< 6×` ohne Sammeln) **und** `AB-6` (Erase-Schreibkosten) verfehlt werden.
4. **Migrationsregel (widerspruchsfrei zu `D-207 §0.1 A1` und `SPEC §5.3`):**
   - **Vor Release 1.0 (Pfad B):** Keine Bestände im Feld → Format 8 wird mit `UnsupportedStoreVersion` abgelehnt (bei realen Pilotdaten Exportwerkzeug im alten Kern vor `kern9`-Welle 3).
   - **Ab Release 1.0 (Pfad A → späteres Format 9 vor 1.2):** Ab Release 1.0 gilt Migrationspflicht (`SPEC §5.3`); ein späterer Formatwechsel liefert ein explizites Export-/Migrationswerkzeug.

---

## 3. Konkrete Implementierungsspezifikation — Phase 1 (offene P0/P1-Reste & Abnahme)

### 3.1 Atomare Collection-Anlage (`B-55`: `ports` → `store` → `engine`)

- **Ursache:** `CreateCollection` und `BindFingerprint` laufen in zwei Commits; ein Absturz dazwischen hinterlässt eine Collection mit `expected_dim = 0` ohne Modellfingerabdruck.
- **Vertrag:** `CommitRequest::CreateCollection` (`crates/contextra-ports`) trägt optional `expected_dim: Option<u32>` und `fingerprint_bytes: Option<Vec<u8>>` direkt in einem atomaren `MFW5`-Frame (Format 9: ein Log-Frame). Bestehende Aufrufer ohne Fingerabdruck übergeben `None`.
- **Abnahme:** `FaultFs`-Crash-Matrix (`EXP-5`: `p6_ingest_create_collection_prefix_matrix`) beweist, dass nach Neustart niemals eine Collection ohne ihren gebundenen Fingerabdruck sichtbar ist.

### 3.2 Snapshot-Isolation beim Cutover (`B-714`: `contextra-engine`)

- **Ursache:** Der Retry-Fix (`bc555b32c`) verhindert leere Scopes, verschiebt aber bei einem Cutover einen bereits gezogenen Pin auf eine neuere Sequenz; `get()` und Produktions-Loom fehlen.
- **Vertrag (`crates/contextra-engine/src/collection/mod.rs`, `src/apply/mod.rs`, `src/search/scope.rs`):**
  - `ViewSlot { current: Arc<CollectionView>, previous: Option<Arc<CollectionView>> }` hält `previous`, solange aktive Pins `< current.cutover_seq()` existieren.
  - `ConsistentSnapshot { pin: LsmPin, view: Arc<CollectionView> }` über `acquire_consistent_snapshot()` für `build_scope()`, `explain()` und `get()`: bei `pin.commit_seq() < current.cutover_seq()` deterministische Wahl von `previous` (0 Retries bei 1 Cutover); bei ≥ 2 überlappenden Cutovern Retry-Schleife mit hartem Limit `MAX_CUTOVER_RETRIES = 64` → `Err(ContextraError::Conflict)` statt Endlosschleife (`INV-CUTOVER-1`).
- **Abnahme:** `crates/contextra-engine/tests/loom_cutover_snapshot.rs` unter `RUSTFLAGS="--cfg contextra_loom"` beweist 0 leere Scopes und 0 Sequenz-Sprünge.

### 3.3 Typ-Sicherheit `EntityId(NonZeroU64)` (`B-57`: `types` → `graph`)

- **Vertrag (`crates/contextra-types/src/types/domain/ids.rs:258`):** `pub struct EntityId(NonZeroU64)` mit `pub const fn new(raw: u64) -> Option<Self>` und `pub const fn get(self) -> u64` (*Illegal State Unrepresentable*). Alle Aufrufer in `contextra-graph` und Benchmarks umstellen.
- **Abnahme:** Compile-Time-Garantie + Unit-Test `EntityId::new(0).is_none()`.

### 3.4 Verifikations-, Sanitizer-, Gate- & Benchmark-Hygiene

- **Miri-Partitionierung (`B-542`, `contextra-store`):** Reine Codec-/MemTable-/Bloom-/SSTable-Tests gegen `InMemoryVfs` mit `cfg!(miri)`-skalierten Iterationen (`< 3 min`); `RealFs`-Tests mit `#[cfg_attr(miri, ignore = "requires OS fsync")]` markieren. **Verboten:** Fake-`fsync` in `contextra-sys`.
- **`CountingAlloc` (`B-904`, `contextra-testkit`) & `ps_speicher` (`B-752`, `contextra`):** `crates/contextra-testkit/src/counting_alloc.rs` (`CountingAlloc<A: GlobalAlloc>` mit `snapshot()` / `reset_peak()`) + `#[cfg(not(sanitize = "address"))]` in `crates/contextra/tests/ps_speicher.rs`; Ursache des Release-Parallel-Spikes (`+45,25 MiB` in `stress__contextra__par_1`) prüfen und beheben.
- **Vollständige Sanitizer-Abdeckung (`B-539` / `AB-2`):** Alle **13 `contextra-store`-Targets** (für `AB-2`) sowie alle **19 Engine- und 15 Vector-Targets** (für Phase-1-Exit-Gate) unter ASan (`ASAN_OPTIONS=detect_stack_use_after_return=1:quarantine_size_mb=16:detect_leaks=1`) und TSan vollständig grün (kein Abbruch nach Target 3/13 bzw. 4/13).
- **`pub fn`-Konsolidierung & API-Gate (`B-357`, `contextra-vector`; `B-952`, `tests/arch`):** Exakt 14 interne `pub fn` in `contextra-vector` auf `pub(crate)` zurückstufen (`acorn/naive_reference.rs` 3, `hnsw/sq8_bias.rs` 2, `persistence/header.rs` 4, `persistence/node.rs` 2, `distance.rs` 3 → `126 → 112 ≤ 120`). Danach das String-Zähl-Gate durch `cargo-public-api` (Nightly) + `syn`-AST-Prüfung (Stable PR) und `cargo-semver-checks` ersetzen.
- **`contextra-adapt` (`B-1152`):** Basis-Unit-Tests ergänzen und im Runner `--all-features` übergeben (beseitigt 0-Test-FAIL).
- **Benchmark-Korrekturen (`B-548`, `B-360`, `B-1071`):**
  - `crates/contextra-store/benches/wal_bench.rs` auf stationären Store ohne Sample-Neuanlage umstellen; `memtable_bench.rs:122` von `blake3` auf `xxh3` umbenennen (`B-548`).
  - `crates/contextra-vector/benches/hnsw_bench.rs` sauber zwischen echtem `f32`-Flat-Scan und SQ8-`FlatIndex` trennen (`B-360`).
  - Verbindliche Messhygiene (`B-1071`): `MemorySwapMax=0`, `no_turbo=1`, Start `< 75 °C`, Pause `≥ 85 °C`, `INVALID ≥ 88 °C`, `n ≥ 5` (Vergleichsläufe `n ≥ 10`), `POSIX_FADV_DONTNEED`, `HdrHistogram` mit Coordinated-Omission-Korrektur, `cgroup memory.current`.
- **Batch-Schreibpfad (`B-751`, `contextra`):** `CollectionHandle::upsert_batch(&self, writes: Vec<DocumentWrite>) -> Result<Vec<WriteOutcome>>` (`MAX_BATCH_DOCS = 64`), intern gechunked an `MAX_RECORD_BYTES` / `GROUP_MAX_ITEMS`, ein atomarer Commit & `fdatasync` je Batch.

---

## 4. Konkrete Implementierungsspezifikation — Phase 2 (Spur A + Store-Entscheidung `S2a`/`S2b`, Release 1.0)

### 4.1 ARM64-NEON, 4-Vektor-Batching & Cross-ISA-Determinismus (`B-250`, `B-252`, `B-58`)

- **ARM64-NEON (`B-250`, `crates/contextra-simd/src/kernels/neon.rs`):** `dot_product_u8_neon`, `euclidean_distance_sq_u8_neon`, `cosine_similarity_parts_u8_neon` mit Laufzeit-Dispatch `is_aarch64_feature_detected!("dotprod")` (`vdotq_u32` für R2 Jetson Orin NX) und `vmull_u8` + `vpadalq_u16` für ARMv8.0-Baseline (R0 Cortex-A53).
- **4-Vektor-Batch & Fused Validation (`B-252`, `crates/contextra-simd/src/dispatch.rs`):**
  - `batch_dot_u8_i8_x4(query_i8: &[i8], vecs_u8: [&[u8]; 4], out_i32: &mut [i32; 4]) -> Result<()>` (AVX2 `vpmaddubsw` mit `i16`-Sättigungsschutz `query_i8 ∈ [-63, 63]` bzw. Zwischenreduktion alle 128 Elemente; AVX-512-VNNI `vpdpbusd`; NEON `sdot`/`vmull`).
  - Vektorisiertes `euclidean_distance_sq_f32_u8` + Umstellung von `quantize/mod.rs:548-593` (`asymmetric_dist`/`symmetric_dist`).
  - Fused `validate_and_norm_sq_avx2`/`neon` (Bitmaske `0x7F80_0000` + L2-Norm in einem Durchlauf) hinter `ValidatedVec<'a> { slice: &'a [f32], norm_sq: f32 }` (`crates/contextra-vector/src/distance.rs`).
- **Cross-ISA-Determinismus (`B-58`, Gate A-5 / Release 1.0):** SQ8-Bulk-Scan mit **bit-exakter `i32`-Akkumulation** (`u8×i8 -> i32`, `batch_dot_u8_i8_x4`); Top-`3·k`-`f32`-Rescoring mit **fester, FMA-freier `f64`-Reduktion** (`canonical_distance_f64`: 8 interleavte `f64`-Akkumulatoren, Rest nach `i % 8`, fester binärer Endbaum `(((s0+s1)+(s2+s3))+((s4+s5)+(s6+s7)))`, kein `mul_add`) und Tie-Break `(distance.total_cmp, slot)`. Die schnellen `f32`-SIMD-Kernel selbst sind **nicht** Teil der Bitgleichheitszusage (`SPEC §2.1` Produktversprechen 4; `< 12 µs` Overhead → bit-identische SHA-256-Ranking-Digests über AVX-512, AVX2, NEON und Scalar, getestet in `ranking_sha256_gleich_ueber_alle_isas`).

### 4.2 Vektor-RAM-Korrektur & segmentiertes ParlayANN-HNSW (`B-350`, `B-359`)

- **SPEC-Korrektur (§5.7 & `D-207 §3.8`):** 100.000 × 384 d SQ8 (`38,1 MiB`) + HNSW-Topologie `M = 16` (`~184 B/Vektor` → `18,4 MiB`) = **56,5 MiB real** (passt in `Edge`-Vektor-Pool `72 MiB` und das Phase-2-Vektor-Gate `≤ 60 MiB`).
- **SQ8-Only-RAM (`B-350`):** `raw: Vec<f32>` aus `FlatIndex::Page` entfernen (−65 bis −72 % Vektor-RAM) + L2-Normalisierung beim Insert für `DistanceMetric::Cosine`; Top-`3·k`-Nachbewertung über `RescoreReader` (auf eMMC im L1-Pfad abschaltbar).
- **Segmentiertes HNSW & Lock-freier Parallel-Build (`B-359`, `crates/contextra-vector/src/segmented_hnsw.rs`):**
  - `VectorViewSnapshot { segments: Vec<Arc<ImmutableHnswSegment>>, flat_tail: Sq8FlatTail }` (max. 4 unveränderliche Segmente `4k → 8k → 16k → 32k`, `MAX_HNSW_SEGMENT_VECTORS = 32_768`, `FLAT_TAIL_FLUSH_THRESHOLD = 4_096`, `HNSW_MIN_VECTORS = 5_000` auf Edge/Standard; `Micro` bleibt bis `20k–50k` auf SQ8-Flat).
  - Vollständig **Lock-freier ParlayANN-Batch-Build** (`B = 512`, sortiertes `(target, source)`-Backlink-Patching, bit-deterministisch über Thread-Zahlen) + `calibrate_ef(64, seed)` auf Raster `[32, 48, 64, 96, 128, 200, 400]` + `Patience = 12` + Software-Prefetch `prefetch_read_l1(sq8_ptr(neighbors[i+2]))` + ACORN-1 (`B-351`).
  - **Ziel:** Settle(30k) `≤ 10 s` (Ziel `≤ 4 s`), Search p50 (1 Thread) `≤ 1,5 ms` bis 100k.

### 4.3 Concurrency, Cache, `O_DIRECT` & Zero-Copy-Cursor (`B-546`, `B-549`, `B-50b`)

- **`BlockCache` (`B-545` erledigt; Feinschliff):** 128-Byte-Padding umgesetzt (`9af012a9d`); im Hotpath zusätzlich bedingtes `if freq.load(Relaxed) < 3` zur Vermeidung unnötiger Atomic-RMWs auf heißen Blöcken.
- **`SstableReader` `O_DIRECT` & `RWF_DONTCACHE` (`B-546`, `crates/contextra-store/src/sstable/reader.rs`):** Anbindung an `AlignedBuffer` + `open_direct_readonly` (beendet Double Buffering), Linux-6.14-`pwritev2_dontcache` für Streaming/Compaction und QD4-Batch-Prefetch für Top-`3·k`-Rerank.
- **`ComputePool` (`B-50b`, `crates/contextra-engine/src/compute_pool.rs`):** `ComputePool::run(&self, class: LatencyClass, f: F)` mit getrennten `L1_PERMITS` / `L2_PERMITS` und `tokio::sync::oneshot`; 1-Core-`rayon::join`-Bypass; kein blockierendes `rayon` auf Tokio-Workern.
- **Zero-Copy-`BorrowingCursor` (`B-549` Format 8 / `B-530` Format 9):** `advance(&mut self) -> Result<Option<(&[u8], &[u8])>>`, exponentielles Auto-Readahead (`8 → 256 KiB`), Prefix-Kompression (`restart_interval = 16`); Ziel: Range-Scan `≤ 80 µs`, 0 Allokationen.

### 4.4 Kaltstart & Pipelined WAL-Replay (`B-43e`, `B-547`)

- **Clean Open (`Edge`/`Standard` `≤ 50 ms`, davon Speicherkern `≤ 15 ms` + Index-Cache `≤ 35 ms`; `Micro ≤ 300 ms`, Kaltcache, `B-43e` — Format-unabhängig in Spur A):** Flache binäre Index-Snapshots (Metadaten, FST, SQ8-Codes, `VisTable` mit `covered_seq` + `fingerprint`) ersetzen den `load_records`-SSTable-Vollscan beim `Engine::open` (auf Format 8 über den bestehenden Dateipfad, bei Pfad B später über `IndexCache` `B-536`).
- **Crash Open (`≤ 500 ms` bei 10k Frames, `B-547`):** Profilabhängiges `WAL_CHECKPOINT_MAX_FRAMES` (`Micro 1_000`, `Edge 2_000`, `Standard 4_000`), `INSTANT_REPLAY_FRAME_LIMIT = 2_000` (+ `DegradedSignal::IndexCatchingUp`) und parallele `rayon`-Batch-Pipeline (`REPLAY_BATCH_FRAMES = 256` über `CommitApplier::replay_batches_parallel`) bei strikt sequenzieller `CommitSeq`-Apply-Reihenfolge.

### 4.5 WAL-I/O, Sicherheit & Store-Entscheidung (`B-202`, `B-302`, `B-529`, `B-535`, `B-204`)

- **WAL-I/O & `IO_ALIGN = 4_096 [F]` (`INV-LOG-1` strikt gewahrt):** Alle versiegelten Dateien, Blöcke, Superblock-Plätze **und** Format-9-Log-Gruppen enden strikt an **`4-KiB`-Grenzen** (kein 512-B-Sub-Page-Overwrite, Recovery-Regel `D-207 §3.7.4` bleibt 100 % intakt). Der aktive WAL-Schreibmodus (`pwrite + fdatasync` gepuffert + `POSIX_FADV_DONTNEED` nach Versiegelung vs. `O_DIRECT | pwritev2(RWF_DSYNC)` auf 4-KiB-Grenzen) sowie `Prezero` vs. `fallocate` (Kippbedingung `M1`: Nullung `> 40 %` und `fallocate ≤ 1,5×` langsamer ⇒ `Micro`/`Edge` ohne Nullung) werden durch `EXP-1`/`EXP-2`/`M5` entschieden. Bei `O_DIRECT`-WAL lesen aktive Segmente ausschließlich aus dem In-RAM-Commit-Puffer oder per `O_DIRECT` (nie Mischbetrieb `O_DIRECT`-Write + gepuffertes Read). Dazu `AdaptiveBatchPolicy { ewma_sync_us, max_delay_us: 300 | 1500, min_siblings: 2 }` (`0 µs` für P0/Solo).
- **Lock-Rangordnungen (sauber nach Kern getrennt):**
  - **Format 9 / Workspace (`SPEC §4.1 R-5`, `D-207 §3.5`):** Compile-Time `RankedMutex<T, const RANK: u16>`: `5 DOC_STRIPES (nur bis Gated) → 10 LANES → 20 PUBLISH → 30 VIEW → 40 INDEX_BUILD → 45 INDEX_GRAPH → 50 KEYS → 60 PINS → 70 BLOCK_CACHE`.
  - **Format 8 Ist-Kern (`D-197`):** `flush_mutex < erasure_kernel < manifest_mutex` (entfällt mit `B-537`).
- **Compliance-Krypto für Release 1.0 (unabhängig vom Store-Pfad):**
  - **`mlock`-Vault (`B-202`, `crates/contextra-sys/src/vault.rs`, Gate A-7 / Release 1.0):** `LockedRegion::new(len)` (`mlock` + `MADV_DONTDUMP` + `ZeroizeOnDrop`) ausschließlich für Schlüsselmaterial & Krypto-Scratchpads (`≤ 512 KiB`, passt sicher in `RLIMIT_MEMLOCK = 8 MiB`); niemals `mlockall`.
  - **Argon2id (`B-302`, Release 1.0):** `KdfParams::DEFAULT` auf `p = 4` (`m = 64 MiB, t = 3`) für `Edge / Standard / Regulated` (`Micro` bleibt auf `m = 19 MiB, t = 3, p = 1`, `SPEC §9.1`).
  - **Zweistufiges DSGVO-Löschen (FADE, `B-535` / `B-300`):** Sofortiger `Subject-DEK`-Widerruf auf `keys/subjects.kdb` + fristgebundene Segment-Relocation (`≤ MAX_FILE_BYTES`) + Doppel-Checkpoint vor `unlink`.
- **Allokator-Regel (`M6`):** `#[global_allocator]` (`mimalloc` / `jemalloc`) ausschließlich in Binaries (`contextra-cli`), niemals in Library-Crates.

---

## 5. Konkrete Implementierungsspezifikation — Phase 3 (Physical AI, DE-Retrieval, Formale Härtung, Release 1.1)

### 5.1 Retrieval-Qualität, `FusionMode::Convex` & Embedding-Lizenz-Policy (`B-715`, `B-710`, `B-1069`)

- **Verbindliche MIT-/Apache-2.0-Lizenz-Policy (ab sofort gültig):** Nicht-kommerzielle CC-BY-NC-Modelle (insbesondere `jina-embeddings-v3`/`v5`) sind in Produkt-Defaults, Presets und Empfehlungen **ausgeschlossen**:
  - **R0 (`Micro`):** `multilingual-e5-small` oder `nomic-embed-text-v2` (MIT/Apache-2.0).
  - **R2 (`Edge`) / R1 (`Standard`/`Regulated`):** `Qwen3-Embedding-0.6B` oder `BGE-M3` (Apache-2.0/MIT).
  - Voll-PLAID im Edge-RAM (~389 MiB) sowie unrealistische Behauptungen wie „5M × 768d in 112 MiB“ (selbst 1-Bit-RaBitQ ≥ 515 MiB) sind verworfen.
- **Fusion & Rohfeature-Kalibrierung (`B-715` + `B-710`, Release 1.1 / Gate B-6):** `FusionMode::{WeightedRrf, ConvexCombination { alpha, bm25_scale }}` und `RetrievalConfidenceFeatures { dense_top1_cos, dense_margin_1_2, bm25_top1_norm, signal_agreement }` (Platt `< 500` Labels, PAVA `≥ 1_000` Labels, Split-Conformal — niemals auf RRF-Rangscores).
- **Offline-Evaluation (`EXP-6`, `B-1069`):** GermanQuAD (2.044 Queries), MIRACL-de, GerDaLIR, BEIR + 200 Abstention-Queries mit Paired-Bootstrap (`10_000` Resamples, 95-%-BCa-CI) + Benjamini-Hochberg. Gate: `ΔnDCG@10 ≥ +0,03`, `ECE ≤ 0,05`, `AUROC ≥ 0,80`.

### 5.2 Physical AI & `PREEMPT_RT` (`B-46`, `B-1070`, Release 1.1 / Gate B-2)

- **Wait-freier L0→L1-Übergang (`B-46`):** Vorallokierter, lock- und allokationsfreier Ringpuffer (`rtrb`-SPSC-Stripes + P0-Coalescing-Tabelle) + `ContextraBuilder::pin_housekeeping_cpus`; kein blockierendes I/O oder `fsync` im `Drop` von Steuerebenen-Handles. Ziel: `try_observe` `p99,9 ≤ 50 µs` (R1/R2) / `≤ 100 µs` (R0), 0 Allokationen.
- **`PREEMPT_RT`-Jitter-Abnahme (`EXP-7`, `B-1070`):** `isolcpus=managed_irq`, `nohz_full`, `irqaffinity`, `rcu_nocbs` (Jetson: `nvpmodel -m 0`, `jetson_clocks`). 1-h-`cyclictest` + `rtla timerlat` unter `scale-100k`-Last: Max-Jitter `≤ 150 µs` (R2) / `≤ 250 µs` (R0), 0 `minflt`/`majflt` im RT-Thread.

### 5.3 Formale Härtung & Verifikationspyramide (`B-903`, Release 1.1)

- **3-Backend-Concurrency-Facade (`crates/contextra-store/src/sync.rs`):** `std` / `contextra_loom` / `contextra_shuttle` mit `compile_error!` bei Doppelaktivierung; reduzierte Shards (`SHARD_COUNT = 2`, `STRIPES = 4`) unter Loom/Shuttle; `tests/arch` Anti-Mock-Loom-Gate.
- **Erweiterte Verifikation:** Shuttle-PCT-Läufe, `Kani ≥ 6` Harnesses (Codecs/Frame-Parser), `cargo-mutants ≥ 85 %`, VOPR-DST, LazyFS + `dm-log-writes` + 1.000 harte Stromtrennungen (Feldfreigabe), ARM64-CI + Apache-Otava-Regressionsdetektion.

---

## 6. Pflicht-Experimente (`EXP-1`–`EXP-7`), Exit-Gates & 1:1-Rückverfolgung (`P01`–`P20`)

### 6.1 Hardware- & Verifikations-Experimente (`EXP-1`–`EXP-7`, gekoppelt mit `D-207 M1`–`M7`)

| ID | `D-207` | Dossier | Gegenstand | Gate / Entscheidungsfunktion |
| --- | --- | --- | --- | --- |
| `EXP-1` | `M1` | P01 | Block-WA (`/sys/block/*/stat`, cgroup v2 `io.stat`, SMART/EXT_CSD) `grp = 1` vs. `16`, 4-KiB-Prezero vs. `fallocate` vs. `O_DIRECT\|RWF_DSYNC` (`4 KiB`) | Entscheidet `AB-5` (`< 6×`), `M1`-Nullungs-Kippbedingung & WAL-I/O (`B-1060`) |
| `EXP-2` | `M1`/`M5` | P01, P03 | NVMe + eMMC FUA/RMW-Vergleich (`4 KiB` `O_DIRECT\|RWF_DSYNC` vs. `pwrite+fdatasync`, `AdaptiveBatchPolicy`) | Entscheidet WAL-I/O auf NVMe/eMMC (`B-1060`) |
| `EXP-3` | `M5` | P13 | Cold- vs. Warm-I/O-Matrix (6 Modi inkl. `RWF_DONTCACHE`, `O_DIRECT` QD1/QD4, `/proc/meminfo Cached`) + S3-FIFO vs. SIEVE vs. CLOCK | Entscheidet `M5` & Cache-Eviction (`B-1064`) |
| `EXP-4` | — | P06 | SQ8-SIMD-Roofline auf `x86_64` & `aarch64` (`perf stat` GB/s + bitgleiche `i32` über 5 Backends) | Verifiziert `B-250`, `B-252`, `B-58` |
| `EXP-5` | `M2` | P10 | `e2e_kill_discriminator` (`before_commit` Exit 3 vs. `mid_ingest` Exit 0) + `p6_ingest_create_collection_prefix_matrix` | Verifiziert `B-55` |
| `EXP-6` | — | P16 | `german_hybrid_eval` (GermanQuAD, MIRACL-de, GerDaLIR, 200 Abstention-Queries, Platt/PAVA + Split-Conformal) | Gate B-6: `ΔnDCG@10 ≥ +0,03`, `ECE ≤ 0,05`, `AUROC ≥ 0,80` (`B-1069`) |
| `EXP-7` | — | P17 | `rt_jitter_probe` (1 h `cyclictest` + `rtla timerlat` unter `scale-100k`-Last, 0 Page-Faults im RT-Thread) | Gate B-2: Max `≤ 150 µs` (R2) / `≤ 250 µs` (R0) (`B-1070`) |

### 6.2 Exit-Gates je Produkt-Phase

| Phase | Verbindliches Exit-Gate |
| --- | --- |
| **Phase 1** *(S0/S1)* | 18/18 `check`-Gates grün, **alle** Store- (13), Engine- (19) und Vector-Targets (15) unter TSan & ASan+LSan vollständig grün, Miri-Partition (`B-542`) grün, 27/27 Fuzzer startbar, `scale-100k` Erase läuft durch, `EXP-1`/`EXP-2`-Daten von echter NVMe/eMMC-Hardware liegen vor, `B-539` entschieden. |
| **Phase 2** *(Release 1.0 / Gate A)* | Geräte-WA `≤ 3,5×` (R1/R2) / `≤ 4×` (R0), Clean Open `≤ 50 ms` (`Edge`/`Standard`, Kern `≤ 15 ms` + Index `≤ 35 ms`) / `≤ 300 ms` (`Micro`), Crash-Open (10k) `≤ 500 ms`, Settle(30k) `≤ 10 s`, Search p50 (1T) `≤ 1,5 ms` bis 100k, RSS @100k×384d `≤ 220 MiB` Ziel (`≤ 250 MiB` Hard-Gate, Vektor-RAM `≤ 60 MiB`, innerhalb `Edge`-Pool-Summe `332 MiB` / `0,88`-Grenze `450 MiB`), 100 Erases `≤ 5 s` (0 Byte-Treffer), Range-Scan `≤ 80 µs` (0 Allokationen), Cross-ISA SHA-256 bitgleich (`x86_64 == aarch64`), `mlock`-Vault (`≤ 512 KiB`) & Argon2id `p = 4` (`Edge+`) grün. |
| **Phase 3** *(Release 1.1 / Gate B)* | `ΔnDCG@10 ≥ +0,03` (GermanQuAD/MIRACL-de/GerDaLIR), `ECE ≤ 0,05`, `AUROC ≥ 0,80`, `try_observe` `p99,9 ≤ 50 µs` (R1/R2) / `≤ 100 µs` (R0, 0 Allocs), `cyclictest` Max `≤ 150 µs` (R2) / `≤ 250 µs` (R0), 3-Backend-Facade + Kani + VOPR grün, `r0/r1/r2_confirmed = true`. |

### 6.3 1:1-Rückverfolgungstabelle (`PROBLEM_DOSSIER.md` P01–P20 → `HEAD 6a0c70380` & Backlog)

| Dossier | Kernbefund (`PROBLEM_DOSSIER.md`) | Status am `HEAD 6a0c70380` | Backlog-Kennungen |
| --- | --- | --- | --- |
| **P01** | Write Amplification 38,8×/116× (Large-Folio-Artefakt + Format-8-Rest-WA ~6×) | Teilbehoben (`9f7752f15` 4-KiB-Prezero) | `B-751`, `B-1060`, `B-529`, `B-204` |
| **P02** | Doppelte Persistenz (`SST` + `CSG2`), 41k LoC, Härten vs. Format 9 vs. Hybrid | Entschieden (Hybrid verworfen; Stage-Gate `B-539`) | `B-539`, `B-527`..`B-537` |
| **P03** | Single-Commit-Latenz `wal_bench` 7,34 ms Artefakt & Pre-Warming-Stall | Teilbehoben (`9f7752f15` Pre-Warming) | `B-548` |
| **P04** | Kaltstart Clean Open (`load_records`) & Crash-Open (2,76 s / 10k WAL-Frames) | Offen | `B-43e`, `B-547`, `B-1063` |
| **P05** | HNSW-Klippe 20k→30k (`>` statt `>=`, `RECALL_EF_FLOOR = 800`, `RwLock`-Rebuild 106 s) | Teilbehoben (`c04fc47a4` Klippe behoben) | `B-359` |
| **P06** | SIMD/SQ8: ARM64-NEON-`u8` fehlt, `hnsw_bench`-Verwechslung, 4×-Batch, Cross-ISA | Offen | `B-250`, `B-252`, `B-58`, `B-360` |
| **P07** | RAM-Budget, `FlatIndex` Dual-RAM (`f32`+SQ8), SPEC-§5.7-Korrektur (56,5 MiB), `ps_speicher`-Spike | Teilbehoben (`404ab9346`, `6a0c70380`, SPEC korrigiert) | `B-350`, `B-904`, `B-752`, `B-1062` |
| **P08** | Physisches Löschen: `ENAMETOOLONG`, `ErasureIoStage`, `segment_merge`-Race, O(N)-Erase | Teilbehoben (`1bc76992e`, `514c8a1c8`, `3c768ac10`) | `B-535` |
| **P09** | Cutover-Race in `contextra-engine` (`pin_with_view` Retry → `ViewSlot` + `get()` + Loom) | Teilbehoben (`bc555b32c`) | `B-714` |
| **P10** | `e2e_3`-Kill: `EraseReserve::fill()` 500 ms + Zwei-Commit-Lücke `CreateCollection` | Teilbehoben (`4f5755268`, `10573c085`, `427667c71`) | `B-55` (`B-55a/b/c`) |
| **P11** | SIMD `dot n = 385` Proptest-Orakel | **Erledigt (`372ff672c`)** | — (`B-251` geschlossen) |
| **P12** | Public-API NaN-Overhead (7,2–9,4×) & fused SIMD-Finite-Prüfung | Offen | `B-252` |
| **P13** | Lesepfad: `SstableReader` ohne `O_DIRECT`, `RWF_DONTCACHE`, QD4, `EXP-3` | Teilbehoben (`05c88d1f0`, `10573c085`) | `B-546`, `B-1064` |
| **P14** | Concurrency: `BlockCache`-False-Sharing (32T), `rayon`-in-`tokio`, `memtable_bench`-Label | Teilbehoben (`9af012a9d` 128-B-Padding) | `B-50b`, `B-548` |
| **P15** | Range-Scan-Allokation (`Vec<KvPair>` vs. `redb` borrowed 80 µs) | Offen | `B-549` (Format 8), `B-530` (Format 9) |
| **P16** | Retrieval-Qualität (DE-Korpora `EXP-6`), `FusionMode::Convex`, Kalibrierung, Lizenz-Policy | Offen (Lizenz-Policy verbindlich) | `B-715`, `B-710`, `B-1069` |
| **P17** | Physical AI: `mlock`-Vault (`≤ 512 KiB`), `rtrb` `try_observe`, `PREEMPT_RT` (`EXP-7`) | Offen | `B-202`, `B-46`, `B-1070` |
| **P18** | Verifikation: `chaos_power_cut` TSan, Miri-Partition, `loom`-Hygiene, 3-Backend-Facade, Kani/VOPR | Teilbehoben (`a8f899768`, `fe6f36292`) | `B-542`, `B-903`, `B-539` |
| **P19** | Messhygiene (`MemorySwapMax=0`, Thermik `< 85 °C`, `HdrHistogram`, `memory.current`, Otava) | Offen | `B-1071` |
| **P20** | 6 Gate-Blocker (`clippy`, `EntityId`, `ingest/fuzz`, `r1_measure_smoke`, `adapt`, `pub fn`) | 4/6 erledigt (`ac0346e3b`, `0067b28bc`) | `B-57`, `B-1152`, `B-357`, `B-952` |
