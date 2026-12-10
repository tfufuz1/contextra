# Übergabe `contextra-store` (Stand 2026-12-10, HEAD `28ed6656a`)

Für die nächsten Implementierer. Normativ bleiben SPEC, Register und `PLAN.md` dieses Crates; dieses Dokument fasst nur den Arbeitsstand der Queue Q0–Q13 zusammen. Details je Schritt stehen in `PLAN.md` §15 und in `docs/fehlerinventar.md`.

## 1. Erledigt

| Schritt | Commit | Inhalt |
| --- | --- | --- |
| Q0 | `6576e1fa2` | `PLAN.md` auf 15 Pflichtabschnitte, Baseline, Befunde `SB-25`…`SB-27` |
| Q1 | `8463788df`, `3b5fa56d1`, `04485e60e` | Loom kompiliert wieder (`SB-25`), Seq-Kodierung über `vis_table.rs` (`SB-26`), Open-Race unter der Verzeichnissperre (`SB-28`) |
| Q2 | `28ed6656a` | Restore-Lücke nach Purge (`SB-29`): Der WAL-Schnitt schreibt die Sichten als Segment-Delta |

Außerhalb der Queue (FA-01, Fassade auf V3E): bench `922b9a169`, mcp `b6aa75ee6`. Offen: `FA-02`…`FA-05`, cli kompiliert nicht.

## 2. Nächste Schritte (strikt in dieser Reihenfolge)

| Schritt | Größe | Stopp vorher? | Kern |
| --- | --- | --- | --- |
| **Q3** `CSG2`-Format finalisieren | M | **⚠ Rückfrage** | Ist-Layout gegen §3.2 tabellieren (Header 64 B, SQ8 + f32, Blockindex, Footer, Nonce `prefix[8]‖block_idx[4]`, AAD). Erst nach Entscheidung angleichen, danach Golden-Fixtures `vec`/`txt`/`vis` in `tests/fixtures/golden/` |
| Q4 Open-Pfad ohne Neuaufbau | M–L, `/deep` | mmap-Port nur als Vorlage | Arch-Gate „0 `scan_prefix` im Open-Pfad“, `T-13` mit Sichten, `hnsw_snapshot` beim Restore, RSS messen |
| Q5 Dateiklassen-Inventur, `T-GC-2` | M | nein | `quarantine/`, `wal.quarantine/`, WAL in die Inventur aufnehmen; `T-INV-1` nach jeder Crash-Zeile |
| Q6 WAL-Hot-Path, `SB-23` | M, `/deep` | `sync_data` nur nach Rückfrage | `E-ST2`-Messung, `fsync`-Zähler-Gate, Quittung der Vorgruppe vor dem Poison-Check |
| Q7 `RESERVE`, ENOSPC (`SB-20`) | L, `/deep` | bei Abweichung von §3.1/`D-98` | Reserve beim ersten Öffnen, nie `Sealed` bei NoSpace |
| Q8 Messungen, Merge als Job | M | nein | `E-ST1`, Segment-Merge unter `io_budget` |
| Q9 Lesepfad, `SB-19` | L | Baselines nur nach Rückfrage | Block-Cache hält `max_ram_mb` nicht ein |
| Q10 `SB-22` | – | **⚠ nur Vorlage** | SST-Metadaten im Klartext |
| Q11 `SB-24` | L | **⚠ Vorlage vor Code** | Generation entfernen, Delta statt Abweisung |
| Q12 Test-Infrastruktur | S | nein | R-9-Zählung, Crash-Matrix-Tabelle im testkit (Zeilen aus Q2 aufnehmen, siehe §4) |
| Q13 Altpfad-Rückbau | – | **blockiert** | Erst, wenn `begin_transaction` keine Aufrufer mehr in Engine-Code und -Tests hat |

## 3. Arbeitsumgebung: Stolpersteine

- **Gemeinsamer Arbeitsbaum.** Parallele Sitzungen ändern andere Crates, ohne zu committen. Am 2026-12-10 baute `contextra-testkit` wegen eines offenen `ports`/`graph`-Umbaus nicht, und damit liefen auch die Store-Tests nicht. Ausweg ohne Worktree:
  ```sh
  git archive HEAD | tar -x -C /tmp/q2    # eigene geänderte Dateien danach hineinkopieren
  cd /tmp/q2 && CARGO_TARGET_DIR=<repo>/target/q2 cargo nextest run --locked -p contextra-store
  ```
  Zum Committen im echten Baum nur die eigenen Dateien mit explizitem `git add <pfad>` stagen.
- `cargo fmt --all --check` ist durch fremde Dateien rot (`tests/arch`). Deshalb `cargo fmt -p contextra-store --check` verwenden.
- Ein voller Lauf der Store-Suite dauert etwa 5 Minuten (607 Tests). Die Loom-Läufe brauchen jeweils `--release` und einen eigenen `CARGO_TARGET_DIR`.
- `tests/arch` hat drei fremde Altbefunde (ports, `d109`, `d94` Engine), die nicht aus dem Store kommen.

## 4. Fachliche Hinweise aus Q2

- **Jeder Pfad, der WAL-Segmente entfernt, muss die Sichten bis zum Schnitt als Segmente sichern.** Das gilt für Flush und Purge-Schnitt, beide über `ChainBase::from_manifest` und `write_fused_artifacts`. Ein `FusedFlush` ohne Artefakte, der `applied_seq` vorschiebt, erzeugt eine stille Restore-Lücke. Den Test dafür (`T-SEG-4`) nicht abschwächen.
- `close()` schreibt immer einen vollständigen Flush und **verdeckt** Restore-Lücken. Restore-Tests deshalb mit Absturz bauen (`drop` ohne `close`).
- Eine SST-Waise aus einem abgebrochenen Flush landet beim Öffnen in `quarantine/` und blockiert `Sealed` bis zum Fristablauf (`D-91`, Standard 7 Tage). Tests setzen `quarantine_retention = Duration::ZERO`.
- `D-99`-Folge: Ein `Restricted`-Auftrag verlässt das Gate nur über `Completed`. `Gated → Failed` ist unzulässig, `fail` führt dort nach `Quarantined`, und das ist gate-aktiv. `T-SEG-5` sichert das ab. Wer `gate_active()` oder die Zustandsübergänge in `contextra-types` ändert, muss `T-SEG-5` und `D-99` neu prüfen, denn gesperrte Slots stehen ohne Nutzdaten in den Segmenten.
- Neue Crash-Zeilen für Q12: `purge_flush_crash_after_segments_before_manifest`, `purge_flush_crash_after_manifest_before_sync_dir` (`tests/core/wps_erase_segments.rs`).
- Altbestände, die die Lücke schon erlitten haben, sind nicht heilbar; `open` fällt dort wie bisher auf Replay zurück.

## 5. Regeln (Kurzfassung, vollständig in `CLAUDE.md`)

- **Rückfrage vor:** Formatänderungen auf der Platte (`store_format`, Manifest, SST, WAL, `CSG2`), SPEC/Register, `capabilities.toml`, Toolchain, Benchmark-Baselines, Produktentscheidungen, Datenverlustrisiko.
- **Je Schritt:** Befund prüfen → Test zuerst rot → kleinste korrekte Korrektur → `fmt`, beide `clippy`-Läufe, Tests 50×, Loom → Rot-Probe dokumentieren → `PLAN.md` §3/§15 und Fehlerinventar → commit + push auf `main`.
- **Im Produktionscode verboten:** `unwrap`, `expect`, `panic!`, `[]`-Indexierung, `let _ =` und `.ok()` auf Schreib- oder `fsync`-Pfaden, neue Aufrufer von `begin_transaction`.
