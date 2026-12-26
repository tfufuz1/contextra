# Backlog: `contextra-bench`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-bench --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-bench`).
- **Änderungen wirken auf:** niemandem.
- **Neue Kennungen:** `B-1050` bis `B-1099`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1075` | P2 | **Rest der Messfehler-Durchsicht:** (a) Die Criterion-Ziele der Crates (`crates/*/benches`) sind nur stichprobenweise geprüft. (b) `ann_benchmarks`: dass QPS nur die Suchzeit zählt, belegt kein Test. (c) `r1-measure` meldet `page_cache_dropped: false`, obwohl `drop_page_cache_dir` (nur `fadvise`, unbewiesen) vorher läuft. (d) `bench_verify.py` zählt `SKIPPED` (z. B. fehlendes `strace`) nicht als Lücke im Exit-Code. | — | — | Statisch geprüft |
| `B-1074` | P3 | `contextra-store/benches/lsm_concurrency_bench.rs:bench_lsm_open_close` misst Öffnen und `drop`, nicht `close`, trotz des Namens `lsm_open_close`. Der in `D-207`/`D-184` genannte Vergleichswert (15,0 ms) hängt an dieser Messart: erst mit der nächsten Messung umstellen (`close().await` innerhalb der Uhr) oder umbenennen. | `B-1072` | `B-1063` | Statisch geprüft |
| `B-1073` | P2 | **Bench-Harness erledigt (FB-12, FB-16, FB-17); offene Laufzeit-/Hardware-Evidenzlücken (FB-18):** **Erledigt:** `testparse._strip_cfg_test_blocks` springt über Strings/Raw-Strings/Chars/Kommentare (0 Fehlalarme auf `infer-http`, FB-12); `FEATURE_BUILD_FAIL`-Fallback in `tools/bench/bench_all.py` greift nicht mehr bei `error[E`/`required-features` (FB-16); `probe_rustc_vv` + `collect_meta`/`write_env` in `tools/bench/bench_all.py` protokollieren `rustc -vV` separat für `stable`/Standard-Toolchain und `nightly` (`ctx.nightly`, mit Fehlerhandling ohne Absturz) in `env.txt` (FB-17). **Offen (reine Hardware-/Laufzeit-Evidenz, FB-18):** Criterion `n ≥ 5` auf ruhigem Gerät, `RLIMIT_MEMLOCK`-Nachweis, Thermik-Pausen unter Last, Miri/TSan `PARTIAL` (20 min), Loom-Modelle, Hybrid-Recall mit echten Embeddings. | — | `D-208`, `D-211` | Statisch geprüft |
| `B-1072` | P1 | **Messlauf auf ruhigem Gerät wiederholen.** Livelauf 2026-12-20 (`bench_all.py --gruppen bench`, 55 Schritte, 165 min; Lauf verifiziert, Messwerte ungeprüft): alle 30 Build-Schritte grün, alle 24 Messschritte `INVALID: Swap-I/O waehrend Messung` (1 bis 6676 Seiten; `hygiene.SWAP_MAX_PAGES = 0`), kein einziger echter Fehlschlag. Ursache ist die Umgebung: `vm.swappiness=100`, zram plus Swapdatei, Desktop-Prozesse (kodi, obsidian, plasmashell) lagern im Leerlauf Seiten aus (5 Seiten in 20 s ohne Last). Vorgehen: Desktop-Programme beenden, `--tune` mit `sudo` (swapoff) oder `vm.swappiness` senken, dann `bench_all.py --gruppen bench --tune`. Ungültige Messwerte nicht als Baseline übernehmen. | Gerät ohne Swap-Aktivität (Root) | `evidence/bench-live-bench/` (git-ignoriert nicht; untracked) | Ungeprüft |
| `B-43a` | P1 | **Stand:** Code erledigt, Tests grün (`cargo test -p contextra-bench`, 25 Unit- und Smoke-Tests), Clippy `--all-targets` grün, Zero-Panic-Clippy (`--lib --bins`, `-F`) grün. Neu: `--mit-wal-rest` (Build ohne `close()`), Sidecar `r1_build.json`, WAL-Bytes vor Öffnen, RSS nach Öffnen, Ingest und `--queries` (Standard 1.000). **Offen:** Messlauf mit 100.000 Chunks. Bisher gab es nur den Rauchtest mit 200 Chunks; der Speicher des Entwicklungsrechners reichte für den 100k-Lauf nicht zuverlässig (`iso.sh`-Schwelle 2.500 MiB frei, oft 2.0–2.7 GiB). Danach: `B-43e` kalibrieren. | — | `D-184` | Ungeprüft |
| `B-34` | P1 | Lauf auf dem Referenzgerät R1 (der Entwicklungsrechner hat dessen Eckdaten: 4C/8T, 9 GB, ext4; andere Programme vorher schließen): `cargo build --release --locked -p contextra-bench --bin r1-measure && target/release/r1-measure --data-dir <ext4-Pfad> --r1-bestaetigt`. Zielwerte: SPEC §7. Bis dahin **Ungeprüft auf R1**. | — | `D-153` | Ungeprüft |
| `B-1071` | P1 | **Rest:** `cargo deny check` (Werkzeug/Netz), ARM64-CI, Apache-Otava-Regressionscheck. Die Harness-Hygiene (Rust, Python, `storebench`) steht und blockiert keine Messung mehr. | — | `D-208` | Ungeprüft |
| `B-1060` | P1 | **Rest nach `D-223` (`EXP-1` gemessen, Single-Truth-8R wird gebaut):** `EXP-2` (4-KiB-Prezero vs. `fallocate(0)` vs. `O_DIRECT\|RWF_DSYNC`), eMMC (`R0`), `redb` im selben Aufbau, Verschlüsselung, SMART/EXT_CSD und cgroup-`io.stat` (Root); Wiederholung nach `B-584` mit `block-io --nur-geraet` (`src/block_io_geraet.rs`, Obergrenze). Anteile je Dateiart zählt `block-io --anteile` (`src/block_io_anteile.rs`). | `B-584` | `D-207`, `D-223` | Ungeprüft |
| `B-1069` | P3 | **Experiment `EXP-6` (Phase 3 / Release 1.1 Gate B-6):** Echte deutsche Retrieval-Evaluation auf GermanQuAD (2.044 Queries), MIRACL-de, GerDaLIR, BEIR + 200 Abstention-Queries mit MIT-/Apache-2.0-Modellen (`multilingual-e5-small`/`nomic-embed-text-v2` auf R0, `Qwen3-Embedding-0.6B`/`BGE-M3` auf R2/R1; keine CC-BY-NC-Modelle wie `jina-embeddings-v3`/`v5`), Paired-Bootstrap (`10_000` Resamples) + Benjamini-Hochberg; Gate `ΔnDCG@10 ≥ +0,03`, `ECE ≤ 0,05`, `AUROC ≥ 0,80`. | `B-715` | `D-202`, `D-208` | Soll |
| `B-1070` | P3 | **Experiment `EXP-7` (Phase 3 / Release 1.1 Gate B-2):** `PREEMPT_RT`-Isolations- und Jitter-Abnahme (1 h `cyclictest` + `rtla timerlat` unter `scale-100k`-Ingest/Compaction-Last, 0 Page-Faults im RT-Thread: Max `≤ 150 µs` R2 / `≤ 250 µs` R0) sowie `try_observe` `p99,9 ≤ 50 µs` (R1/R2) / `≤ 100 µs` (R0, 0 Allocs). | `B-46` | `D-204`, `D-208` | Soll |
| `B-1061` | P1 | **M3** HEAD gegen `redb` neu messen: Punktlesen, fehlende Schlüssel, Scan 500 und 10.000, gemischte Last, Wiederanlauf mit 1 Mio. Schlüsseln nach `SIGKILL`. Stand: `redb_comparative_bench` (store) und `competitive_kv` stehen im `bench_all`-Plan; Wiederanlauf nach `SIGKILL` steht (`--bench recovery_sigkill`, Contextra und `redb`, `--bench` = 1 Mio. Schlüssel, 5 Wiederholungen; bisher nur als Kurzlauf mit höchstens 12.000 Schlüsseln, zuletzt 2.000 am 2026-12-22). Offen: der Messlauf. | — | `D-207` | Ungeprüft |
| `B-1062` | P1 | **M4** RAM-Bilanz je Pool bei 10.000, 50.000 und 100.000 Dokumenten (`smaps_rollup`, DHAT) und Anteil, der ohne Formatbruch behebbar ist. Stand: `r1-measure` liefert `smaps_rollup`/PSS und RSS je Phase, `scale-100k` RSS-Spitze; DHAT-Pool-Bilanz fehlt. | — | `D-207` | Ungeprüft |
| `B-1063` | P1 | **M7** Wo bleibt die Öffnungszeit? Spans bei 10.000, 30.000 und 100.000 Dokumenten, mit und ohne Log-Rest, getrennt nach Speicherkern, Laden der Indizes und Datensatz-Scan. (`engine_open/reopen_2k_chunks` in `engine_core_bench` misst die Gesamtzeit bei 2.000 Chunks; `r1-measure` und `scale-100k` trennen jetzt `Engine::open` (WAL-Replay, Schlüssel, Manifeste, Indexladen) von `collection()` und melden Frames und Segmente aus dem `OpenReport`; mit/ohne Log-Rest über `--mit-wal-rest`. Offen: Aufteilung von `Engine::open` in Kern/Indexladen/Datensatz-Scan braucht Zeitwerte aus dem Produktionscode über `Clock`; Messwerte bei 10k–100k stehen im Nachtlauf aus.) Baseline 17.12.: `301,2 ms` Clean / `2.758,1 ms` WAL-Rest bei 10.000 (`15,0 ms` `lsm_open_close`). | — | `D-184`, `D-207`, `D-208` | Ungeprüft |
| `B-1064` | P1 | **M5 / Experiment `EXP-3`:** Cold- vs. Warm-I/O-Matrix (6 Modi inkl. `RWF_DONTCACHE`, `O_DIRECT` QD1/QD4, gepuffert mit `fadvise`, `/proc/meminfo Cached`) + S3-FIFO vs. SIEVE vs. CLOCK Eviction-A/B; Punktlesen, 30 Records Nachbewertung, Log-Anhängen; NVMe, eMMC, Jetson mit GPU-Last. Stand: `sys_bench` misst `o_direct_point_read_4k` gegen gepuffert; Rest offen. | — | `D-196`, `D-207`, `D-208` | Ungeprüft |
| `B-1065` | P4 | **M6** Allokator: `glibc`, `glibc` mit zwei Arenen, `mimalloc`, je 3 × 30 min. Stand: nicht begonnen; braucht Allokator-Umschaltung im Messprozess und 3 × 30 min je Variante. | `B-537` | `D-207` | Ungeprüft |
| `B-1051` | P4 | `benchmarks/results_old/` (3 Dateien) und `tools/baseline/` (2 Dateien) haben laut Suche keinen Nutzer: vor dem Löschen mit dem Nutzer klären. `tools/bench/bench_all.py` bleibt. (Die ungenutzten Abhängigkeiten `tracing`, `tracing-subscriber`, `libc` sind aus `Cargo.toml` und `Cargo.lock` entfernt.) | Entscheidung des Nutzers | — | Statisch geprüft |

## Messplan

Reihenfolge wie nummeriert. Für alle Läufe (außer 9): Desktop-Programme beendet, `swapoff`, ohne `iso.sh` (es drosselt), ein Lauf zugleich. Cargo-Targets vorher bauen. `<D>` = leeres Verzeichnis auf ext4, nie tmpfs.

| Nr. | Kennung | Befehl | Voraussetzung | Dauer |
| --- | --- | --- | --- | --- |
| 1 | `B-1072` | `python3 tools/bench/bench_all.py --gruppen bench --tune` | Root (`swapoff`) | 165 min (Lauf 2026-12-20, damals ungültig) |
| 2 | `B-1060` | `cargo build --release --locked -p contextra-bench --bin block-io && sudo systemd-run --scope -p IOAccounting=yes --uid="$USER" target/release/block-io --data-dir <D>` | Root: `io`-Controller ist nicht an die Nutzersitzung delegiert; `uid` muss `<D>` beschreiben können | unbekannt |
| 3 | `B-43a` | `cargo build --release --locked -p contextra-bench --bin r1-measure && target/release/r1-measure --data-dir <D> --docs 100000 --mit-wal-rest` | ≥ 2,5 GiB frei | unbekannt |
| 4 | `B-34` | `target/release/r1-measure --data-dir <D> --r1-bestaetigt` | Nr. 3 gebaut; R1-Eckdaten (8 CPUs, 7,5–9,6 GiB, ext4) | unbekannt |
| 5 | `B-712` | `cargo bench --locked -p contextra-bench --bench engine_core_bench -- engine_end_to_end --save-baseline b712` und `target/release/scale-100k --docs 100000` (Feld `erase`) | Für die 5-%-Abnahme eine Vorher-Messung auf dem Stand ohne `ComputePool`; `scale-100k` mit `cargo build --release --locked -p contextra-bench --bin scale-100k` | unbekannt |
| 6 | `B-50b` | `cargo bench --locked -p contextra-bench --bench engine_core_bench -- engine_end_to_end --baseline b712` | Baseline aus Nr. 5 | unbekannt |
| 7 | `B-716` | `cargo test --release --locked -p contextra-store --lib crash_open_10k_frames_unter_500ms -- --nocapture` | Misst nur die WAL-Dekodierung bei warmem Cache (der Test schreibt seine Daten selbst). Die geforderte Kaltcache-Messung mit Engine-Replay braucht noch ein Messprogramm | unbekannt |
| 8 | `B-546` | `cargo bench --locked -p contextra-sys --bench sys_bench -- direct_io_m5` auf NVMe und eMMC | eMMC-Gerät; Datenpfad nicht tmpfs | unbekannt |
| 9 | `B-542` | `cargo +nightly miri test -p contextra-store --locked --lib` | Nightly mit `miri`; keine Leistungsmessung, ruhiges Gerät unnötig | unbekannt (bis `sstable::tests` etwa 1000 s, vor den Kürzungen) |
| 10 | `B-1105` | `cargo build --release --locked -p storebench && target/release/storebench all --count 100000 --repeats 5 --out target/reports/storebench.json --entscheidung target/reports/ENTSCHEIDUNG.md` (ebenso `--count 50000`) | Kein Swap | unbekannt |

Ebenfalls offen und ohne feste Reihenfolge: `B-1061` (`cargo bench --locked -p contextra-bench --bench recovery_sigkill`).

## Spezifikationen

### `B-1071`: Rest der Messhygiene

- **Offen:** `cargo deny check`, ARM64-CI, Apache-Otava-Regressionscheck.
- **Regel.** Keine Baseline aus einem Lauf, dessen `grade_quality` nicht bestanden hat. Benchmark-Baselines ändern sich nur mit neuer Messung, nie um ein rotes Gate grün zu machen.

## Wissen für Änderungen

- `r1-measure` (`src/bin/r1_measure.rs`, Logik `src/r1.rs`) misst RSS (Kaltstart/Ende/Spitze `VmHWM`), Kaltstart bis erste Suche, BM25 p50/p95, Top-1-Nutzlast und Trefferquote/Recall@10 auf 60 deutschen Fragen (Komposita, Umlaute). Die Messphase läuft bewusst in einem frischen Kindprozess, sonst verfälscht das Allokator-Erbe der Build-Phase den RSS.
- **Ehrlichkeitsregel im Code:** `Metric::new` setzt den Status nur dann auf „Ziel erreicht/Pflicht …“, wenn `--r1-bestaetigt` gesetzt ist **und** `HostInfo::is_r1()` (8 CPUs, 7,5–9,6 GiB `MemTotal`, ext4 am Datenpfad) zutrifft. Sonst steht überall `Ungeprüft auf R1`. Diese Logik nicht aufweichen; der Test `status_nie_erreicht_ohne_r1` und `tests/r1_measure_smoke.rs` sichern sie (R-12 rot/grün geprüft).
- Grenzen: Der Seitencache wird vor dem Öffnen nur per `POSIX_FADV_DONTNEED` für die Datendateien verworfen (Metadaten bleiben warm); Zufallsvektoren statt Embeddings; nur BM25-Anfragen ohne Vektorsignal; der Datenpfad muss auf R1 ein ext4 sein, `/tmp` ist hier `tmpfs` und würde als Nicht-R1 gewertet.
- Clippy-Fallen im Benchmark-Code: `Instant::now` braucht `#[allow(clippy::disallowed_methods)]` mit Begründung „Benchmark misst Wandzeit“ (P28); `.ok()`/`unwrap_or_default()` sind verboten (`D-93`) — `/proc`-Lesefehler werden als `Result` weitergereicht, nie als 0 gemeldet. `#[tokio::main]` meiden (erzeugt `allow(expect_used)`), Runtime explizit bauen.
- Neue Adapter für Drittsysteme (Tantivy, LanceDB) erst zusammen mit der echten Anbindung anlegen; `adapters.rs` enthält absichtlich nur Traits (kein `Ok` ohne Arbeit).
- Benchmark-Baselines (`baseline_*.json`) sind geschützt; Berichte nur nach `target/reports/`.
- Lokale Läufe einzeln über `tools/cc/iso.sh` starten. `/tmp` ist ein tmpfs und zählt als RAM: keine Cargo-Targets und keine großen Testdaten dort ablegen.

Wissen zu `RESERVE` und vollem Datenträger steht nur noch im Backlog von [`contextra-store`](../../crates/contextra-store/BACKLOG.md).

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-bench` (`a67a88906`, Worktree `../contextra-wt/prod-bench`), **nicht in `main`**. Mitten in der Arbeit abgebrochen (contextra-bench und storebench).

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1081` | P2 | Messlücken: `drop_collection`, `erase_tenant`, `resume_erasures` und `verify_erased` haben kein Messziel, `erase` nur die Phase in `scale-100k`; `competitive_kv` prüft gelesene Treffer nicht (fehlende Schlüssel würden mitgemessen); Drosselerkennung steht doppelt in `r1.rs` und `storebench/measure.rs` (gehört nach `contextra-sys`); `tools/bench` wertet `invalid_reasons`, `found_after` und `written_per_disk_byte` noch nicht aus. | — | — | Statisch geprüft |
| `B-1076` | P1 | `AB-6` (`D-207`) ohne Messziel: `scale-100k` misst nur die Löschdauer, nicht die geschriebenen Bytes (Grenze 3× Bestand, `B-590`) und nicht, ob Gelöschtes noch auffindbar ist. | — | — | Statisch geprüft |
| `B-1077` | P1 | `engine_harness.rs:BenchStore::erase` verwirft `EraseOutcome.stage`: Eine Löschung unterhalb `Purged` wird als `Purged` gemessen. | — | — | Statisch geprüft |
| `B-1078` | P1 | Regressions-Gate offen: `regression_gate.rs` besteht bei fehlender Baseline und schreibt sie neu; leere Baseline (`{}`) und weniger Fälle als die Baseline bestehen; `compare-baseline` ignoriert unbekannte oder wertlose Argumente. | — | — | Statisch geprüft |
| `B-1079` | P2 | `contextra-bench --ann/--beir/--de-mini` läuft ohne Feature `external-benchmarks` still die Standardsuite und endet mit Exit 0. | — | — | Statisch geprüft |
| `B-1080` | P1 | `r1-measure` und `scale-100k` melden gedrosselte Läufe und Swap nicht (`--r1-bestaetigt` unter `iso.sh` ergäbe „Ziel erreicht“); `drop_page_cache_dir` verwirft schmutzige Seiten nicht (kein `sync` vor `DONTNEED`); `scale-100k` meldet unlesbares RSS/PSS als 0. | — | — | Statisch geprüft |
