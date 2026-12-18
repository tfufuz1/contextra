# Backlog: `contextra-bench`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-bench --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-bench`).
- **Änderungen wirken auf:** niemandem.
- **Neue Kennungen:** `B-1050` bis `B-1099`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-43a` | P1 | **Stand:** Code erledigt, Tests grün (`cargo test -p contextra-bench`, 25 Unit- und Smoke-Tests), Clippy `--all-targets` grün, Zero-Panic-Clippy (`--lib --bins`, `-F`) grün. Neu: `--mit-wal-rest` (Build ohne `close()`), Sidecar `r1_build.json`, WAL-Bytes vor Öffnen, RSS nach Öffnen, Ingest und `--queries` (Standard 1.000). **Offen:** Messlauf mit 100.000 Chunks. Bisher gab es nur den Rauchtest mit 200 Chunks; der Speicher des Entwicklungsrechners reichte für den 100k-Lauf nicht zuverlässig (`iso.sh`-Schwelle 2.500 MiB frei, oft 2.0–2.7 GiB). Danach: `B-43d` und `B-43e` entscheiden. | — | `D-184` | Ungeprüft |
| `B-34` | P1 | Lauf auf dem Referenzgerät R1 (der Entwicklungsrechner hat dessen Eckdaten: 4C/8T, 9 GB, ext4; andere Programme vorher schließen): `cargo build --release --locked -p contextra-bench --bin r1-measure && target/release/r1-measure --data-dir <ext4-Pfad> --r1-bestaetigt`. Zielwerte: SPEC §7. Bis dahin **Ungeprüft auf R1**. | — | `D-153` | Ungeprüft |
| `B-1067` | P0 | `tests/r1_measure_smoke.rs` auf das exakte 16-Metriken-Pflichtset (inkl. `pss_anon_nach_oeffnen` und `oeffnen_engine_ms`) aktualisieren. | — | `D-208` | Verifiziert |
| `B-1068` | P1 | Benchmark-Artefakte beheben: `wal_bench` auf stationären Store ohne Sample-Neuanlage in `iter_custom` umstellen; `hnsw_bench` sauber zwischen SQ8-`FlatIndex` und echtem `f32`-Vergleich trennen. | — | `D-208` | Verifiziert |
| `B-1071` | P1 | Verbindliche Messhygiene in allen Benchmark-Harnesses erzwingen: `MemorySwapMax=0` (0 Swap-Seiten), `no_turbo=1` / Thermik `< 85 °C`, `n ≥ 5`, `POSIX_FADV_DONTNEED`-Kaltcache, `HdrHistogram` mit Coordinated-Omission-Korrektur, `cgroup memory.current` für SQLite-Vergleiche, ARM64-CI + Apache-Otava-Regressionscheck. | — | `D-208` | Soll |
| `B-1060` | P1 | **M1** Schreibverstärkung für AB-5 (inkl. Hardware-Experimente `E1`/`E2` nach `D-208`): heutiger Kern mit `grp = 1` (Schwelle `< 6×`) und `grp = 16`, `redb` und Format-9-Schreibmuster (`4-KiB-Prezero` vs. `fallocate` vs. `O_DIRECT\|RWF_DSYNC`); Messung zwingend über `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD (nicht `/proc/self/io`); 100.000 Dokumente; NVMe und eMMC. | `B-544` | `D-207`, `D-208` | Ungeprüft |
| `B-1069` | P2 | Echte deutsche Retrieval-Evaluation auf GermanQuAD, MIRACL-de, GerDaLIR und BEIR mit MIT-/Apache-2.0-Modellen (`multilingual-e5-small`/`nomic-embed-text-v2` auf R0, `Qwen3-Embedding-0.6B`/`BGE-M3` auf R2/R1; keine CC-BY-NC-Modelle wie `jina-embeddings-v3`/`v5`); Gate `ΔnDCG@10 ≥ +0,03`, `ECE ≤ 0,05`, `AUROC ≥ 0,80`. | `B-715`, `B-1071` | `D-202`, `D-208` | Soll |
| `B-1070` | P3 | `PREEMPT_RT`-Isolations- und Jitter-Abnahme (`cyclictest`/`rtla` unter paralleler Ingest- und Compaction-Last: Max `≤ 150 µs` R2 / `≤ 250 µs` R0) sowie `try_observe` `p99,9 ≤ 50 µs` (0 Allocs). | `B-46`, `B-1071` | `D-204`, `D-208` | Soll |
| `B-1061` | P1 | **M3** HEAD gegen `redb` neu messen: Punktlesen, fehlende Schlüssel, Scan 500 und 10.000, gemischte Last, Wiederanlauf mit 1 Mio. Schlüsseln nach `SIGKILL`. Stand: `redb_comparative_bench` (store) und `competitive_kv` stehen im `bench_all`-Plan; Wiederanlauf mit 1 Mio. Schlüsseln nach `SIGKILL` fehlt. | — | `D-207` | Ungeprüft |
| `B-1062` | P1 | **M4** RAM-Bilanz je Pool bei 10.000, 50.000 und 100.000 Dokumenten (`smaps_rollup`, DHAT) und Anteil, der ohne Formatbruch behebbar ist. Stand: `r1-measure` liefert `smaps_rollup`/PSS und RSS je Phase, `scale-100k` RSS-Spitze; DHAT-Pool-Bilanz fehlt. | — | `D-207` | Ungeprüft |
| `B-1063` | P1 | **M7** Wo bleibt die Öffnungszeit? Spans bei 10.000, 30.000 und 100.000 Dokumenten, mit und ohne Log-Rest, getrennt nach Speicherkern, Laden der Indizes und Datensatz-Scan. (`engine_open/reopen_2k_chunks` in `engine_core_bench` misst die Gesamtzeit bei 2.000 Chunks; `r1-measure` und `scale-100k` trennen jetzt `Engine::open` (WAL-Replay, Schlüssel, Manifeste, Indexladen) von `collection()` und melden Frames und Segmente aus dem `OpenReport`; mit/ohne Log-Rest über `--mit-wal-rest`. Offen: Aufteilung von `Engine::open` in Kern/Indexladen/Datensatz-Scan braucht Zeitwerte aus dem Produktionscode über `Clock`; Messwerte bei 10k–100k stehen im Nachtlauf aus.) Vorwert: 325 ms bei 10.000, davon rund 27 ms im Kern. | — | `D-184`, `D-207` | Ungeprüft |
| `B-1064` | P1 | **M5** `O_DIRECT` gegen gepuffert mit `fadvise`: Punktlesen, 30 Records Nachbewertung, Log-Anhängen; NVMe, eMMC, Jetson mit GPU-Last. Stand: `sys_bench` misst `o_direct_point_read_4k` gegen gepuffert; Nachbewertung (30 Records), Log-Anhängen, eMMC und Jetson fehlen (Hardware). | `B-201` | `D-196`, `D-207` | Ungeprüft |
| `B-1065` | P4 | **M6** Allokator: `glibc`, `glibc` mit zwei Arenen, `mimalloc`, je 3 × 30 min. Stand: nicht begonnen; braucht Allokator-Umschaltung im Messprozess und 3 × 30 min je Variante. | `B-537` | `D-207` | Ungeprüft |

## Wissen für Änderungen

- `r1-measure` (`src/bin/r1_measure.rs`, Logik `src/r1.rs`) misst RSS (Kaltstart/Ende/Spitze `VmHWM`), Kaltstart bis erste Suche, BM25 p50/p95, Top-1-Nutzlast und Trefferquote/Recall@10 auf 60 deutschen Fragen (Komposita, Umlaute). Die Messphase läuft bewusst in einem frischen Kindprozess, sonst verfälscht das Allokator-Erbe der Build-Phase den RSS.
- **Ehrlichkeitsregel im Code:** `Metric::new` setzt den Status nur dann auf „Ziel erreicht/Pflicht …“, wenn `--r1-bestaetigt` gesetzt ist **und** `HostInfo::is_r1()` (8 CPUs, 7,5–9,6 GiB `MemTotal`, ext4 am Datenpfad) zutrifft. Sonst steht überall `Ungeprüft auf R1`. Diese Logik nicht aufweichen; der Test `status_nie_erreicht_ohne_r1` und `tests/r1_measure_smoke.rs` sichern sie (R-12 rot/grün geprüft).
- Grenzen: Page-Cache wird nicht geleert (Kaltstart ist dateicache-warm); Zufallsvektoren statt Embeddings; nur BM25-Anfragen ohne Vektorsignal; der Datenpfad muss auf R1 ein ext4 sein, `/tmp` ist hier `tmpfs` und würde als Nicht-R1 gewertet.
- Clippy-Fallen im Benchmark-Code: `Instant::now` braucht `#[allow(clippy::disallowed_methods)]` mit Begründung „Benchmark misst Wandzeit“ (P28); `.ok()`/`unwrap_or_default()` sind verboten (`D-93`) — `/proc`-Lesefehler werden als `Result` weitergereicht, nie als 0 gemeldet. `#[tokio::main]` meiden (erzeugt `allow(expect_used)`), Runtime explizit bauen.
- Neue Adapter für Drittsysteme (Tantivy, LanceDB) erst zusammen mit der echten Anbindung anlegen; `adapters.rs` enthält absichtlich nur Traits (kein `Ok` ohne Arbeit).
- Benchmark-Baselines (`baseline_*.json`) sind geschützt; Berichte nur nach `target/reports/`.

**MCP-Tools (`contextra-mcp`, Stand `0d61e6ef6`)** — 14 Tools; neue Tools müssen an vier Stellen konsistent sein, sonst schlagen die Zähler-Tests an:

- `sandbox.rs` `TOOL_REGISTRY` (Kategorie `DatabaseRead|Write|Erase`), das handgeschriebene `tools/list` in `server_dispatch.rs`, der Match in `server_tools.rs::call_tool` und die Direktmethoden-Liste in `server_dispatch.rs`. `tools/list` ist **nicht** aus dem Register generiert (doppelte Pflege).
- Zähler/Erwartungslisten: `src/tests.rs` (`tools.len()`, `EXPECTED_TOOLS`), `tests/dispatch_direct_tests.rs`, `tests/tool_registry_classification.rs`.
- `contextra_recall` (`tools_recall.rs`): die `install.key`-Rahmung erzeugt ausschließlich `CollectionHandle::recall`; mcp rahmt nichts selbst. Der Kontext läuft als Feld `text` durch `injection_guard.process_result` (Strict redigiert den **ganzen** Kontext) und trägt `content_provenance = retrieved_untrusted_data`. Fehler enthalten keinen Klartext. `contextra_compact` ist `DatabaseWrite` (nur mit `--allow-write`).
- `idle_does_not_terminate` (`tests.rs`) ist grün und aussagekräftig (120 s pausierte Uhr, danach `ping`, EOF über `shutdown`). Bei scheinbarem Hänger zuerst Cargo-Lock und `/tmp`-Platz prüfen, nicht den Server.
- Lokale Läufe einzeln über `tools/cc/iso.sh` starten. `/tmp` ist ein tmpfs und zählt als RAM: keine Cargo-Targets und keine großen Testdaten dort ablegen.

Wissen zu `RESERVE` und vollem Datenträger steht nur noch im Backlog von [`contextra-store`](../../crates/contextra-store/BACKLOG.md).
