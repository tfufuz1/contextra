# Contextra – Backlog (`BACKLOG.md`)

*Stand: 2026-12-14 · Einzige priorisierte Arbeitsliste (ersetzt alle archivierten `PLAN.md`, `HANDOFF.md` und `docs/archiv/fehlerinventar-rev13.md`, `D-179`).*

> **Evidenz-Regel:** Jeder Eintrag trägt seine Evidenzklasse (**Verifiziert**, **Statisch geprüft**, **Soll / Ziel**, **Ungeprüft**). Erledigte Einträge werden entfernt oder knapp in der Git-Historie geführt — kein endloses Anhängen.

---

## P0 — Sofort-Blocker

| ID | Bereich | Befund (Verifiziert) | Ziel / Fertig-Kriterium |
| --- | --- | --- | --- |
| `B-03` | Supply Chain (`deny.toml`) | `cargo deny check` ist grün, aber nur mit der Ausnahme `RUSTSEC-2025-0141` (`bincode`). `contextra-text` persistiert mit `bincode` (`TextIndexMetadata`, Vorwärtsindex, Legacy-`PostingList`): **Plattenformat**, Entfernung braucht eine Formatentscheidung. | `bincode` mit dem Formatschnitt (`D-175`) ersetzen; danach 0 Advisory-Ausnahmen. |
| `B-08` | `contextra-store` WAL-Recovery (**Datenverfügbarkeit**) | Nach `SIGKILL` scheitert `LsmStorage::open` mit `WalCorruption` („invalid WAL header magic“): Das neueste Segment ist vorab genullt, aber noch ohne Header (in 4 geprüften Verzeichnissen vollständig Nullen). `core::crash_kill_durability::test_crash_kill_durability` fällt in etwa jedem zweiten Lauf durch. | Vollständig genulltes neuestes Segment bei Recovery als unbeschrieben behandeln (Fälle mit Nicht-Null-Bytes bleiben fail-closed); deterministischer `CrashVfs`-Test zuerst. |
| `B-09` | `tests/e2e` | `e2e_2_degraded_then_backfill` scheitert reproduzierbar (3 von 3) mit „pending wurde nicht nachgeholt“. Ursache **ungeprüft**. | Ursache klären; `E2E-2` grün (`R-11`). |
| `B-06` | `contextra-mcp` Tests | `tests::idle_does_not_terminate` (`crates/contextra-mcp/src/tests.rs:977`, `start_paused`) kehrt nicht zurück und lastet die CPU aus; `cargo test --workspace` hängt dadurch. | Ursache finden; Test endet und bleibt aussagekräftig. |
| `B-07` | Rote Tests am HEAD | `contextra-store --test core`: `test_fault_injection_wal_middle_bitflip_detected` und beide `v0_red_mfw5_ambiguous_tail_*`; `contextra-mcp --test integration`: `test_mcp_insert_multi_chunk_document`, `test_mcp_insert_large_document_over_2000_tokens`. | Ursachen klären; alle fünf grün, ohne Abschwächung. |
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
| `B-17` | `contextra-types` / `store` | **`TY-01` & `TY-02`:** `ErasureState::Failed` fehlt in `gate_active()` (`crates/contextra-types/src/erasure.rs:483-494`) und liefert `false`, sodass Recovery (`crates/contextra-store/src/erasure/mod.rs:465`) für `Failed`-Jobs kein Gate installiert; `tst_types_05_state_transition_matrix` (`crates/contextra-types/tests/erasure_types.rs:401-413`) deckt `Failed::gate_active()` nicht ab. | `D-34`, `D-179` |
| `B-18` | `contextra-types` | **`TY-06`:** `TokenBudget::with_reserved(usize::MAX, 1)` (`crates/contextra-types/src/types/budget.rs:149-152`) addiert ungeprüft (`+` statt `saturating_add`) → Overflow-Panic. | `R-1` |
| `B-19` | `contextra-types` / `ports` | **`TY-03`, `TY-04`, `TY-05`, `TY-08` & `KeyScope`:** (1) `CollectionName` (`crates/contextra-types/src/ids.rs:394-423`) und `KeyScope` (`crates/contextra-ports/src/erasure.rs:87-90`) leiten `Deserialize` direkt ab und umgehen Validierung/Kanonisierung; (2) `CollectionName::try_new` (`ids.rs:402-423`) erlaubt führendes `_`; (3) `From<ErasureError>` (`erasure.rs:683-715`) mappt `IdempotencyConflict`, `ScopeAmbiguous`, `TenantViolation`, `NotFound`, `InvalidTransition`, `Cancelled` pauschal auf `Internal`; (4) `Entity.attributes` (`types/domain/misc.rs:129`) nutzt `AHashMap` statt `BTreeMap`. | `R-3`, `R-6` |
| `B-23` | `contextra-ports` | **`PP-1`, `PP-3`, `PP-4`:** (1) `impl Vfs for Arc<T>` (`crates/contextra-ports/src/vfs.rs:397-470`) leitet `set_readonly` nicht weiter (fällt auf No-Op `:347-349`); (2) `NoopCommitApplier::freeze_at` (`commit_applier.rs:414-419`) liefert immer `Ok(...)` entgegen Vertrag `:369-371` (Vertragstest fehlt); (3) `EmbeddingError::Unavailable` (`embedding.rs:167, 178`) wird auf `ContextraError::Internal` gemappt. | `R-6`, `D-178` |
| `B-24` | `contextra-engine` | **`EX-04` (Rest):** `CollectionView::freeze` (`crates/contextra-engine/src/apply/views.rs:437-474`) filtert keine retired Slots (`vis.is_retired_at`); `TextView::purge` (`views.rs:282-301`) bereinigt erst ab `PURGE_MIN_DEAD = 128` (`:188`). (Generationen- und Disk-Purge in `purge.rs`/`purge_segments.rs` sind behoben.) | `D-34`, `D-158` |
| `B-25` | `types` / `text` / `ingest` / `vector` / `infer-http` | **Doppelte Kerntypen neben `DistanceMetric`:** `DocId` (3×: `contextra-types/src/types/domain/ids.rs:168`, `contextra-text/src/types.rs:8`, `contextra-ingest/src/chunking/types.rs:17`), `ScoredDocument` (2×: `contextra-types/src/types/domain/document.rs:144`, `contextra-vector/src/types.rs:39`), `Clock`/`Rng` (`contextra-text/src/contract.rs:16, 19`, `contextra-infer-http/src/error.rs:122, 167`). | `D-178` |
| `B-26` | `contextra-engine` / `vector` | **Offene Engine-/Parameter-Reste:** (1) `Engine::open` (`crates/contextra-engine/src/engine.rs:325-397`, `apply/mod.rs:448-449`) baut den Textindex aus Rohtext (`analyze_text`) statt aus `CSG2`-Postings neu; (2) `PS-F07`-Rest: `reembed_bind_fingerprint` (`collection/mod.rs:705-723`, `actor.rs:716-727`) lehnt Modellwechsel mit `ModelMismatch` ab; (3) `DEFAULT_FLAT_THRESHOLD` (`contextra-vector/src/index.rs:22`: `20_000` Vektoren statt Byte-Budget); (4) `chars_per_token` (`contextra-engine/src/packer/mod.rs:55-56, 67`: `3.0` statt `2.5`). | `D-179` |
| `B-27` | `Cargo.toml` / `capabilities.toml` | **Workspace- & Reife-Bereinigung:** (1) `contextra-checkpoint` aus `default-members` (`Cargo.toml:35`) entfernen, solange es im Produktpfad ruht (`D-179`); (2) `contextra-ports` in `capabilities.toml:144` von `stable` auf `beta` setzen, bis `B-11` und `B-23` abgeschlossen sind. | `D-178`, `D-179` |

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
