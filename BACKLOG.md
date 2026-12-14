# Contextra – Backlog (`BACKLOG.md`)

*Stand: 2026-12-14 · Einzige priorisierte Arbeitsliste (ersetzt alle archivierten `PLAN.md`, `HANDOFF.md` und `docs/archiv/fehlerinventar-rev13.md`, `D-179`).*

> **Evidenz-Regel:** Jeder Eintrag trägt seine Evidenzklasse (**Verifiziert**, **Statisch geprüft**, **Soll / Ziel**, **Ungeprüft**). Erledigte Einträge werden entfernt oder knapp in der Git-Historie geführt — kein endloses Anhängen.

---

## P0 — Sofort-Blocker (CI / Gates aktuell rot am HEAD `514dd2537bc1`)

| ID | Bereich | Befund (Verifiziert) | Ziel / Fertig-Kriterium |
| --- | --- | --- | --- |
| `B-01` | `contextra-cli` | `cargo clippy --workspace --all-targets --locked -- -D warnings` schlägt mit **10 `indexing_slicing`-Fehlern** in `crates/contextra-cli/tests/verify_erased.rs` (Zeilen 60, 87–94, 114–115, 129) fehl. | Indizierungen durch `.get(...)` ersetzen oder Test-Attribut sauber setzen; `clippy --workspace --all-targets --locked -- -D warnings` grün. |
| `B-02` | `contextra-store` / `tests/arch` | `cargo test -p contextra-arch-tests --locked` schlägt in `d109_kein_sync_all_ausserhalb_sys` fehl: `crates/contextra-store/src/lsm/actor.rs` hat **2** `sync_all`-Aufrufe, Allowlist erlaubt höchstens **1**. | `sync_all` in `actor.rs` über `contextra-sys` führen; `contextra-arch-tests` komplett grün. |
| `B-03` | Supply Chain (`deny.toml`) | `cargo deny check licenses bans sources` schlägt fehl: (1) `licenses`: `bzip2-1.0.6` (`libbz2-rs-sys` ← `bzip2` ← `zip` in `contextra-ingest` dev-dep) nicht erlaubt; (2) `bans`: `tokio 1.54.1` verletzt `wrappers`; (3) veraltete Wrapper `contextra-graph`, `contextra-rank`; (4) befristete Advisory-Ausnahme `RUSTSEC-2025-0141` (`bincode`). | `zip`-Features/Dev-Deps bereinigen, `deny.toml` aktualisieren, `bincode` entfernen; `cargo deny check` mit 0 Fehlern und 0 Advisory-Ausnahmen grün. |
| `B-04` | CI (`.github/workflows/ci.yml`) | Job `graph-feature-matrix` (`mit`) ruft `cargo check -p contextra-engine --features graph --all-targets --locked` auf — schlägt fehl (`contextra-engine` hat kein Feature `graph`). | CI-Job an tatsächliche Crate-Features anpassen (`contextra-graph` separat prüfen oder Feature sauber definieren). |
| `B-05` | `contextra-engine` Tests | `autotests = false` blendet **28 Top-Level-Dateien** unter `crates/contextra-engine/tests/*.rs` aus (werden nie kompiliert), darunter 5 Dateien mit undeklariertem `#[cfg(feature = "entity-extraction")]`. | Triage: relevante Tests in `[[test]]` portieren, obsolete/entfernte-Feature-Tests löschen; 0 unkompilierte Testdateien. |

---

## P1 — Formatneutrale Stabilisierung auf `store_format = 7` (`D-173`, `D-175`, `D-178`)

| ID | Bereich | Aufgabe (Statisch geprüft / Soll) | Entscheidung |
| --- | --- | --- | --- |
| `B-10` | `contextra-types` | `impl Default for TenantId` (`crates/contextra-types/src/types/domain/ids.rs:89`) entfernen, damit `Principal::default()` nicht mehr still `TenantId(0)` (`SYSTEM`) ist. | `D-173` |
| `B-11` | `contextra-ports` | Ungenutzte async Traits `VectorIndex` (`src/vector_index.rs`) und `TextIndex` (`src/text_index.rs`) entfernen (0 Produktionsaufrufer). | `D-178` |
| `B-12` | `types` / `vector` / `simd` | Dreifache `DistanceMetric` kanonisch in `contextra-types` vereinen; `contextra-simd` behält internen Kernel-Selektor ohne Workspace-Abhängigkeit. | `D-178` |
| `B-13` | `contextra-vector` / `store` | Lesepfad für 1.0 auf **`pread` + budgetierten S3-FIFO-Block-Cache** umstellen; `mmap` aus Default-Features von `contextra-vector` entfernen. | `D-174` |
| `B-14` | `contextra-store` | `RESERVE`-Datei (`SB-20`) umsetzen; danach WAL-`ENOSPC` von `Poisoned` auf `ReadOnlyDegraded` (Handle schließen, neues Segment bei Rückkehr) mit `CrashVfs`-Test umstellen. | `D-176` |
| `B-15` | `contextra-bench` / `testkit` | Stub-Adapter `TantivyAdapterSketch` und `LanceDbAdapterSketch` (`benchmarks/contextra-bench/src/adapters.rs`), die Erfolg ohne Arbeit zurückmelden, entfernen oder als reine Trait-Doku ohne Fake-`Ok` umbauen; veralteten `cfg(feature = "stage2")`-Kommentar in `contextra-testkit/src/contract/seal.rs` bereinigen. | Anti-Pattern (`CLAUDE.md`) |
| `B-16` | `tests/arch` & `ignore`-Abbau | Alle 13 `#[ignore]`-Tests im Workspace prüfen und Produkt-Blocker abbauen (`v0_red_d94_kein_u64_max_in_seq_pfad`, `pa24_document_anomaly`, `tests/e2e/tests/e2e.rs:66` `e2e_0_pdf_docx`, `e2e_2_degraded_then_backfill`). | `R-11`, `D-169` |

---

## P2 — Gebündelter Formatschnitt `store_format = 8` vor 1.0 (`D-175`)

Erst starten, wenn P0 und die formatneutralen P1-Fixes abgeschlossen sind. Genau **ein** gebündelter Formatbruch vor 1.0 (danach Migrationspflicht):

| ID | Thema | Umfang (Soll / Ziel) | Entscheidung |
| --- | --- | --- | --- |
| `B-20` | Tombstone-Manifest | Quellendatensatz (`aktiv | retired | purged`), damit `erase` auch nach normalem `delete` zuverlässig alle Slots findet. | `D-158`, `D-175` |
| `B-21` | Verschlüsselte SST-Metadaten (`SB-22`) | SSTable-Schlüsselgrenzen/Metadaten bei aktivierter Verschlüsselung nicht mehr im Klartext ablegen. | `D-175` |
| `B-22` | Zwei Manifest-Generationen *(optional)* | Erhöhte Crash-Festigkeit unter Windows ohne POSIX-`rename`-Garantie. | `D-175` |

---

## P3 — Produkt-, OEM- und Release-1.0-Fertigstellung (`D-171`, `D-172`, `D-177`, `D-179`)

| ID | Bereich | Aufgabe (Soll / Ziel / Ungeprüft) | Entscheidung |
| --- | --- | --- | --- |
| `B-30` | Lizenz-Umstellung | `Cargo.toml`, `deny.toml` und Lizenzdateien vor Release 1.0 von `MIT OR Apache-2.0` auf Dual-Licensing (**AGPLv3 + kommerzielle OEM-Lizenz**) umstellen. | `D-172` |
| `B-31` | OEM-Schnittstelle | C-ABI-Fassade sowie Python-/Node-Bindings auf Basis von `contextra` (Ring 4) entwerfen und bauen. | `D-171` |
| `B-32` | CLI & MCP-Vertrag | Fehlende Betriebs-Befehle (`doctor`, `wal inspect|repair`, `reembed`) sowie `contextra_recall` (mit `install.key`-Rahmung nach `D-177`) und `contextra_compact` im MCP-Server nachziehen. | `D-171`, `D-177` |
| `B-33` | Plattform-CI & E2E | Windows-CI (`windows-latest`) scharf schalten (`continue-on-error` entfernen), macOS nachziehen; `E2E-0`…`E2E-3` gegen Release-Binary ohne Testfeatures grün. | `D-179`, `R-11` |
| `B-34` | R1-Referenzmessung | Vollständige Messung auf R1 (100k × 384): RSS ≤ 512 MiB (Pflicht ≤ 1 GiB), Kaltstart ≤ 2 s (Pflicht ≤ 5 s), BM25 p50 ≤ 10 ms / p95 ≤ 30 ms, deutscher Prüfkorpus (≥ 50 Fragen, Komposita/Umlaute). | `D-153`, `D-179` |
| `B-35` | `contextra-checkpoint` | Fail-closed Restore-Pfad mit Löschsperre erst dann produktiv verdrahten, wenn Format 8 stabil ist; bis dahin ruhend halten. | `D-179` |

---

## Nach 1.0 (bewusst zurückgestellt)

- `contextra-graph` als Default-Feature (nur mit gemessenem nDCG@10-Gewinn ≥ +0,02)
- `supersedes`-Dokumentketten (`D-178`)
- Zeitliche Gültigkeit je Chunk (`valid_from`/`valid_to`, `D-179`)
- Vertrauensstufe / Abstention (`E-A1`, `D-179`)
- Dünner, zustandsloser HTTP-/MCP-Wrapper für Pilot-Demos (`D-171`)
- `contextra-gui` (ausgelagert)
