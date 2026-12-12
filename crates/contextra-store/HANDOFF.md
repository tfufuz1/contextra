# Handoff `contextra-store`

**Stand: 2026-12-12.** Abschnitt 0 ist der aktuelle Stand; 1–6 stammen vom 11.12. (Schritt 6 ist inzwischen erledigt, die Stolpersteine gelten weiter).

Normativ bleiben SPEC, Register und `PLAN.md`. Dieses Dokument fasst den Arbeitsstand, den Kontext und die Stolpersteine für den nächsten Bearbeiter zusammen. Details je Schritt: `PLAN.md` §15.

## 0. Auftrag „`contextra-store` produktionsreif“ (ab 2026-12-12)

Ziel: kein bekannter Weg zu Datenverlust, dauerhaftem Blockieren, falscher Gesundmeldung oder ungeprüftem Gate. Reihenfolge: Korrektheit, dann Entfernen, dann Performance. Ein Paket = ein Commit auf `main`, nach jedem Paket ohne Rückfrage das nächste, nicht pushen.

| Paket | Befund | Stand |
| --- | --- | --- |
| AP-0 Gates | – | committet |
| AP-1 Eingabegrenzen (Wert 15 MiB, Nutzerentscheidung) | `SB-31`, `SB-35` | committet |
| AP-2 Backpressure | `SB-32` | committet (2 Commits, Loom `loom_budget`) |
| AP-3 ENOSPC-Rückkehr | `SB-33` | committet |
| AP-4 `health()` | `SB-34` | umgesetzt; committet, sobald die Gates grün sind (`git log` prüfen) |
| AP-5 `RESERVE`-Datei | `SB-20`, `D-98` | **als Nächstes** |
| AP-6 dauerhafter Quarantäne-Zeitstempel | `SB-30` | Formatfrage zuerst stellen |
| AP-7 Kaltstart · AP-8 ein Durable-Write-Weg über `sys` · AP-9 gemeinsamer Codec · AP-10 Altpfad entfernen · AP-11 Konstruktoren/`open_full` | | offen |
| AP-12 API-Fläche (`pub fn` ≤ 250; vorher PLAN §9 um `record::*`, `fingerprint_key`, `RealFs`, `DurabilityMode`, `SnapshotGuard` ergänzen) | | offen |
| AP-13 nur Entscheidungsvorlagen (`SB-22`, `SB-24`, `RF-1`, `RF-9`) · AP-14 Messungen nach `evidence/` | | offen |

**Offene Rückfrage an den Nutzer (`SB-37`, noch unbeantwortet):** ENOSPC beim WAL-Anhang vergiftet den Store, `R-10` verlangt `ReadOnlyDegraded`. Umsetzung braucht Abschneiden des Teilschreibrests (`set_len` + Sync, sonst Poison) und einen trotz Fehlschlag weiterzählenden Nonce-Zähler. Weg mit möglichem Datenverlust: **nicht ohne Zustimmung umsetzen.** Empfehlung: ja, eigenes Paket mit Absturztests.

**Sonst offen:** `write_deadline` fest 2 s; Budgetdruck und Fehler der SSTable-Compaction fehlen in `health()`; `engine` liest `health()` nicht; `SB-36` (`CompactCutover` in einem 64-MiB-Frame); `clippy` mit `--cfg contextra_loom` hat drei ältere Fehler in `sync.rs:37,69,74`; `target-vec/`, `target-loom-vec/` sind eingecheckt (13.880 Dateien, nie mitstagen oder nebenbei löschen); `I-STO-1…6` sind undefiniert (`SB-27`, nicht erfinden); PLAN §3/§6 enthalten veraltete Aussagen („Merge läuft inline“, „CSG2 Version 1“). `clippy`/`fmt` workspaceweit und CI auf GitHub sind für AP-0…4 nicht geprüft.

**Arbeitsumgebung:** `/tmp` läuft voll, deshalb `export TMPDIR=<repo>/target/tmp-<paket>`. Uncommittete Änderungen anderer Sitzungen nicht stagen.

## 1. Erledigt am 11.12.2026

| PLAN-Schritt | Commit | Inhalt | Geprüft |
| --- | --- | --- | --- |
| 1 (V-3) | `88e397d88` | `proc_resource_leaks`: alle Tests teilen `PROCESS_METRICS` (auch `t_replay_rss_1` per `blocking_lock`); FD-Assert zählt nur Zuwachs. `differential_redb_under_memory_pressure_large_values` führt den Proptest-Körper (`prop_memory_pressure_large_values`) im Kindprozess aus (Env `CONTEXTRA_DIFFERENTIAL_ISOLATED_CHILD`). Grenzwerte unverändert. | 3× paralleles `cargo test` grün; die geforderten 10 Läufe `cargo test` + `nextest` **nicht** gemacht |
| 2 (V-2/`SB-19`) | `82314ca97` | Block-Cache = 25 % von `max_ram_mb` (SPEC §11, `spec/05` Z. 8); 512-MiB-Boden und 8-GiB-Deckel aus `create_block_cache_with_shards` entfernt. Neu `BlockCache::capacity_bytes`, Test `block_cache_respects_budget` (`lsm/tests/recovery_tests.rs`). | Rot-Probe 512 MiB statt 16 MiB; Suite grün; Bench nur Hinweis (Maschine belastet), Baselines unverändert |
| 3 (V-1/`Q3`) | `2b032a000`, `744c63ce1` | `CSG2_VERSION` 1→2. Vektor-Nutzlast mit fester Zeilenbreite (`VectorLayout` in `src/csg2.rs`): Bitmap, SQ8-Parameter je Zeile `lo/step/csum/norm_sq`, SQ8-Codes, f32, je 64 B ausgerichtet. v1 → `UnsupportedStoreVersion`. Golden `tests/fixtures/golden/csg2_v2_{vec,txt,vis}_{plain,aead}.csg`. Nutzer hat die Formatänderung freigegeben. | Suite grün, beide clippy-Läufe, Fuzz 2× 600 s ohne Fund |

## 2. Nächste Schritte (Empfehlung)

1. **Schritt 6** (`SB-23`): Quittung der dauerhaften Vorgruppe vor der Poison-Prüfung, `fsync`-Zähler. Nebenläufigkeit → 50 Läufe plus Loom (`loom_gate`, `loom_txn`). `sync_data` nur nach Messung und Rückfrage.
2. **Schritt 4** (L): Open ohne Volllesen, mmap-Weitergabe, HNSW-Snapshot. Braucht eine Port-Änderung in `contextra-ports` (Partner-PLAN §14). Der Zero-copy-Scan baut jetzt auf `VectorLayout` auf.
3. Danach 5 → 8; 7 unabhängig; 9 nach 7; 10/11 nach 6; 12–14 zuletzt; 13 blockiert (Aufrufer von `begin_transaction`).

## 3. Offene Punkte aus dieser Sitzung

- **Fuzz-Abdeckung `fuzz_csg2_decode`:** nur 181 Kanten. Zufallsbytes kommen kaum an der BLAKE3-Prüfung des Footers vorbei, die Vektor-Prüflogik wird praktisch nicht erreicht. Nötig ist ein strukturierter Fuzz-Einstieg, der aus beliebiger Nutzlast einen gültigen Container baut (`encode_csg2_container`) und dann dekodiert.
- **SQ8-Formeln doppelt:** `csg2.rs::sq8_quantize_row` muss mit `contextra-vector` `flat.rs::quantize_into` übereinstimmen. `store` darf nicht von `vector` abhängen, deshalb gibt es keinen Test über beide Crates. Wer eine Seite ändert, ändert beide und erzeugt neue Fixtures **unter neuer Version** (Fixtures sind unveränderlich; die einmalige Neuerzeugung am 11.12. war vor jeder Nutzung).
- **AEAD-Fixtures sind nicht reproduzierbar** (Nonce aus dem `KeyManager`-Zähler). Nur die Klartext-Fixtures werden byte-identisch geprüft (`format_golden_csg2_v2_plain_writer_is_byte_identical`).
- **v1-Datenverzeichnisse** werden nicht migriert, sondern fail-stop abgelehnt (vor 1.0 vertretbar). Wer lokale Daten von vor dem 11.12. hat, baut neu auf.
- **`SB-19`-Rest:** Der Replay-RSS wächst je Zwischen-Flush um ca. 0,7 MiB (offene L0-Reader). Nicht bearbeitet.
- **Bench `sstable_bench`:** Werte vorher/nachher stehen in §15. `get_x10` meldete +23 % gegen eine verrauschte Basis; bei ruhiger Maschine erneut messen.
- **RF-1** (Format-Nummer `store_format` 6 vs. 7) bleibt offen. Die `CSG2`-Container-Version ist davon getrennt.

## 4. Arbeitsumgebung: Stolpersteine

- **Gemeinsamer Arbeitsbaum.** Parallele Sitzungen ändern andere Crates (am 11.12.: `vector`, `cli`, `contextra`, `crypto`, `engine`, auch `contextra-store/Cargo.toml`) und committen deren Dateien teils mit. Immer nur die eigenen Pfade per `git add <pfad>` stagen und nach dem Commit `git show --stat HEAD` prüfen. Baut ein Nachbar-Crate nicht, im HEAD-Abzug testen:
  ```sh
  git archive HEAD | tar -x -C /tmp/st && cd /tmp/st && CARGO_TARGET_DIR=<repo>/target/st cargo nextest run --locked -p contextra-store
  ```
- **Vor Formatarbeit den Partner-Stand prüfen:** `git log -5 -- crates/contextra-vector`. Am 11.12. stellte `vector` SQ8 parallel auf Parameter je Vektor um; daher der Nachtrag `744c63ce1`.
- `cargo fmt --all` formatiert auch fremde Dateien; vor dem Commit nur eigene Pfade stagen.
- Volle Store-Suite dauert 5–8 Minuten (Differenzialtests rund 2–3 Minuten); im Hintergrund laufen lassen. Fuzz: `cd fuzz && cargo +nightly fuzz run fuzz_csg2_decode -- -max_total_time=600`.
- `b3sum` ist nicht installiert. Prüfsummen neuer Fixtures liefert der ignorierte Test `csg2_golden_generate_missing` (`--ignored --nocapture`); er legt nur fehlende Dateien an.
- Unter `nextest` läuft jeder Test in einem eigenen Prozess. Die Isolierung aus Schritt 1 wirkt nur bei `cargo test`.

## 5. Fachliche Hinweise (weiter gültig aus der Übergabe vom 10.12.)

- Jeder Pfad, der WAL-Segmente entfernt, muss die Sichten bis zum Schnitt als Segmente sichern (Flush und Purge-Schnitt über `ChainBase::from_manifest` und `write_fused_artifacts`). `T-SEG-4` nicht abschwächen.
- `close()` verdeckt Restore-Lücken. Restore-Tests mit `drop` ohne `close` bauen.
- Eine SST-Waise landet in `quarantine/` und blockiert `Sealed` bis zum Fristablauf (`D-91`). In Tests `quarantine_retention = Duration::ZERO` setzen.
- `D-99`: Gesperrte Slots stehen ohne Nutzdaten in den Segmenten; im `CSG2`-Vektorlayout als Bit 0 mit Nullzeile. Änderungen an `gate_active()` erfordern eine neue Prüfung von `T-SEG-5`.
- Crash-Zeilen für die testkit-Matrix (Schritt 12): `purge_flush_crash_after_segments_before_manifest`, `purge_flush_crash_after_manifest_before_sync_dir`.

## 6. Notizen für mich selbst

- Die Regel „Test zuerst rot“ hat bei Schritt 2 und 3 echte Rot-Proben geliefert. Beibehalten.
- Format-Entscheidungen erst nach einem Blick auf die Verbraucher-Crates festlegen, nicht nur nach deren PLAN (der kann Stunden alt sein).
- Messungen bei parallel laufenden Builds nicht als Beleg werten; nur als Hinweis protokollieren.
- **Rückfrage vor:** Plattenformat (`CSG2`, WAL, SST, Manifest), SPEC/Register, `capabilities.toml`, Toolchain, Benchmark-Baselines, `sync_data`.
