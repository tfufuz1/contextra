# Backlog: `contextra-bench`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-bench --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-bench`).
- **Änderungen wirken auf:** niemandem.
- **Neue Kennungen:** `B-1050` bis `B-1099`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-43a` | P1 | **Stand:** Code erledigt, Tests grün (`cargo test -p contextra-bench`, 25 Unit- und Smoke-Tests), Clippy `--all-targets` grün, Zero-Panic-Clippy **ungeprüft** (Lauf stand in der Warteschlange). Neu: `--mit-wal-rest` (Build ohne `close()`), Sidecar `r1_build.json`, WAL-Bytes vor Öffnen, RSS nach Öffnen, Ingest und `--queries` (Standard 1.000). **Offen:** Messlauf mit 100.000 Chunks. Bisher gab es nur den Rauchtest mit 200 Chunks; der Speicher des Entwicklungsrechners reichte für den 100k-Lauf nicht zuverlässig (`iso.sh`-Schwelle 2.500 MiB frei, oft 2.0–2.7 GiB). Danach: `B-43d` und `B-43e` entscheiden. | — | `D-184` | Ungeprüft |
| `B-34` | P1 | Lauf auf dem Referenzgerät R1 (der Entwicklungsrechner hat dessen Eckdaten: 4C/8T, 9 GB, ext4; andere Programme vorher schließen): `cargo build --release --locked -p contextra-bench --bin r1-measure && target/release/r1-measure --data-dir <ext4-Pfad> --r1-bestaetigt`. Zielwerte: SPEC §7. Bis dahin **Ungeprüft auf R1**. | — | `D-153` | Ungeprüft |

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

**`RESERVE` und WAL-`ENOSPC` (`D-98`, `D-176`, umgesetzt in `713d3ad6c`)** — Invarianten, die bei Änderungen an `crates/contextra-store/src/lsm/{actor,reserve,flush,recovery}.rs` erhalten bleiben müssen:

- `LsmConfig::erase_reserve_bytes` ist Default `0` (aus). Nur `ContextraBuilder::with_erase_reserve(true)` schaltet 128 MiB ein; die CLI (`commands.rs`, `mcp.rs`) tut das. Neue Einstiegspunkte des Produkt-Binarys müssen es ebenfalls aufrufen. Tests setzen kleine Werte (`wal_reserve.rs`: 4 KiB).
- Der Writer-Aktor sichert den Platz **vor** `admit_request` (`ensure_wal_space`): So gibt es bei ENOSPC nichts zurückzurollen und die Absage `Rejected(ReadOnlyDegraded)` ist wahr. Nicht hinter die Zulassung verschieben.
- `prepare_segment_rotation` behält ein vorgefülltes Segment ohne Header bei. Sonst bliebe ein unbeschriebenes, nicht letztes Segment zurück, das die Recovery als Korruption wertet.
- `RESERVE` wird über `AppendFile` geschrieben (`D-109`: kein `sync_all` außerhalb `contextra-sys`). Flush-/Compaction-ENOSPC und WAL-ENOSPC geben sie frei; `run_space_recovery` legt sie vor dem Aufheben von `ReadOnlyDegraded` neu an.
- Bekannte Grenze: ENOSPC beim Überschreiben bereits belegter Blöcke (Copy-on-Write-Dateisysteme) vergiftet weiter (`Poisoned`, ehrlich dokumentiert).
- **Ungeprüft:** echte volle Platte (Tests simulieren über `CrashVfs` und einen Wrapper), Windows/macOS, `E2E-0`…`E2E-3` mit eingeschalteter Reserve (gehört zu `B-33`).
