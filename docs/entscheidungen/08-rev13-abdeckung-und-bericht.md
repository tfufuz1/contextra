# Register Teil 8: Rev. 13, Abdeckung, Matrizen und Abschlussbericht

*Stand 08.12.2026, HEAD vor Rev. 13 `ec076072c`. Rang 2 (Register). Dieser Teil belegt Vollständigkeit; er trifft keine neuen Entscheidungen außer den hier ausdrücklich genannten Statusübertragungen (`D-107`).*

**Lesart der Blöcke.** Block A = Prüfhypothesen `AS-01`…`AS-16` des Auftrags. Block B = die 23 Einträge (alle Crates, `tests/arch`, `tests/e2e`, `contextra-bench`) mit Disposition, Gate, Arbeitspaket und `PLAN.md`. Block C = Querschnitt: Befunde des Fehlerinventars, Prüfaufträge `PA-35`…`PA-40`, Forschungsberichte, Statusübertrag `D-79`…`D-105`, SPEC-Abschnitte.

## 1. Abdeckungsmatrix

### 1.1 Block A: Prüfhypothesen (Volltext Teil 7 §1)

| ID | Ergebnis | Entscheidung |
| --- | --- | --- |
| `AS-01` | bestätigt und schlimmer: baut nicht, 12 Workspace-Abhängigkeiten fehlen, Metadaten `ring = "4"`, keine … | `D-139` |
| `AS-02` | bestätigt: `mvcc` bei `vector`/`engine`, `graph` in `engine` Pflicht, `crypto`/`sys` in `capabilities` für … | `D-108` |
| `AS-03` | bestätigt: `bench → rank` nicht erlaubt, SPEC nennt `bench → contextra`, Code nicht | `D-148` |
| `AS-04` | bestätigt (sechs Crates) | `D-108`, Diff Teil 9 |
| `AS-05` | bestätigt: SPEC §2, §11, §8.4, §8.10, Register `D-77`-Gate, `README.md` | `D-106` |
| `AS-06` | bestätigt: `docs/concepts`, `architektur-neuentscheidung`, `archiv-extrakt`, `beratung`, … | `D-119` |
| `AS-07` | Nutzer hat beide Kopien unter `docs/` gelöscht (nicht committet); Kopie in `docs/research/archive/` ist … | `D-119` |
| `AS-08` | bestätigt: `PA-35`…`PA-40` „keiner ist entschieden“; 22 P0-Zeilen, davon 11 erledigt; `D-104`/`D-105` fehlen … | `D-111`, `D-116`, `D-117` |
| `AS-09` | bestätigt: nur als Text im Arch-Gate; `D-71` und `D-100` tragen trotzdem „✔ Code“ | `D-107`, `D-140` |
| `AS-10` | wörtlich widerlegt (`ST-28` erledigt; `__tx_intent` nur in Store-Ablehnung und Tests); echte Lücke: Engine … | `D-115`, `D-118` |
| `AS-11` | bestätigt: `chunker/`, `extraction/`, `decay_controller.rs`, `orchestration/`, `transaction/` | `D-140` |
| `AS-12` | bestätigt: `python/contextra_mcp`, `python/tests`, `pyproject.toml` | `D-142` |
| `AS-13` | bestätigt | `D-143`, `D-144` |
| `AS-14` | bestätigt: `cli → infer-http`, `contextra` darf es nicht | `D-141` |
| `AS-15` | bestätigt (12 Dateien in `src`/Tests dieser drei Crates; 19 im Workspace) | `D-126`, `D-133`, `D-134` |
| `AS-16` | bestätigt, Einzelauflösung `W-54` | `D-120`…`D-124` |

Abdeckung Block A: 16/16.

### 1.2 Block B: 23 Einträge

| Eintrag | Ring/Klasse | Disposition | Erstes WP | Erstes Gate (Schwelle) | `PLAN.md` |
| --- | --- | --- | --- | --- | --- |
| `contextra-checkpoint` | 1 / B | umbauen (`D-137`) | `F1.5` | Restore-Crash-Test (nie Mischzustand) | `crates/contextra-checkpoint/PLAN.md` |
| `contextra-cli` | 4 / C | ausbauen (`D-143`) | `F0.2` | `E2E-0`…`E2E-3` (grün) | `crates/contextra-cli/PLAN.md` |
| `contextra-crypto` | 0 / A | umbauen (`D-131`) | `F1.6` | R-2 Typliste (0 Verstöße) | `crates/contextra-crypto/PLAN.md` |
| `contextra-engine` | 3 / C (Komposition) | umbauen (`D-140`) | `V3E` | Hybrid-Query 100k×384 (p50 ≤ 2 ms, p99 ≤ 8 ms) | `crates/contextra-engine/PLAN.md` |
| `contextra-graph` | 0 / A | zurückstellen nach 1.0 (`D-134`) | `F1.7` | Build ohne `graph` (kein Treffer) | `crates/contextra-graph/PLAN.md` |
| `contextra-gui` | 4 / C | zurückstellen nach 1.0 (`D-144`) | `F1.9` | Advisory-frei (keine Ausnahme) | `crates/contextra-gui/PLAN.md` |
| `contextra-infer-http` | 2 / A | umbauen (`D-138`) | `F0.2` | `E2E-2` (grün) | `crates/contextra-infer-http/PLAN.md` |
| `contextra-ingest` | 2 / A | umbauen und in den Workspace aufnehmen (`D-139`) | `F0.6` | Ingest Markdown (≥ 2 000 Chunks/s (Ziel)) | `crates/contextra-ingest/PLAN.md` |
| `contextra-mcp` | 4 / C | umbauen (`D-142`) | `F1.8` | `E2E-1` (grün) | `crates/contextra-mcp/PLAN.md` |
| `contextra-ports` | 0 / B (Fundament mit Trait-Vertrag) | umbauen (`D-127`) | `V3E` | Ring-0 ohne `tokio` (0 Verstöße) | `crates/contextra-ports/PLAN.md` |
| `contextra-rank` | 0 / A | verschmelzen in `contextra-engine` (`D-135`) | `V1` | RRF 2×10k (≤ 600 µs) | `crates/contextra-rank/PLAN.md` |
| `contextra-simd` | 0 / A (Unsafe-Insel) | behalten (`D-130`) | `F1.3` | Unsafe-Insel (0) | `crates/contextra-simd/PLAN.md` |
| `contextra-store` | 1 / B (Fundament mit Formatvertrag) | umbauen (`D-136`) | `V0` | `fsync` je Commit-Batch (≤ 1) | `crates/contextra-store/PLAN.md` |
| `contextra-sync` | 0 / A | verschmelzen in `contextra-store` (`D-128`) | `V3R` | Loom L1–L3 (grün) | `crates/contextra-sync/PLAN.md` |
| `contextra-sys` | 0 / A (Unsafe-Insel) | behalten und ausbauen (`D-129`) | `F0.5` | Unsafe-Insel (0 Verstöße) | `crates/contextra-sys/PLAN.md` |
| `contextra-testkit` | T | behalten (`D-145`) | `V0` | Test-Features nicht im Release (0) | `crates/contextra-testkit/PLAN.md` |
| `contextra-text` | 0 / A | umbauen (`D-133`) | `F2.4` | Analyzer kurz DE (≤ 2,5 µs) | `crates/contextra-text/PLAN.md` |
| `contextra-types` | 0 / B (Fundament mit Typvertrag) | umbauen (`D-126`) | `F1.3` | Fehlergröße (≤ 24 B) | `crates/contextra-types/PLAN.md` |
| `contextra-vector` | 0 / A | umbauen (`D-132`) | `V1` | HNSW `search_k10` 100k×384 (p50 ≤ 150 µs) | `crates/contextra-vector/PLAN.md` |
| `contextra` | 4 / C | umbauen; Composition Root (`D-141`) | `F0.2` | Fassadengröße (≤ 20 `pub fn` auf `Contextra`) | `crates/contextra/PLAN.md` |
| `contextra-arch-tests` | T | behalten und erweitern (`D-146`) | `F0.5` | `cargo test -p contextra-arch-tests --locked` (grün) | `tests/arch/PLAN.md` |
| `contextra-e2e` | T | behalten (`D-147`) | `F0.4` | `E2E-0`…`E2E-3` (grün) | `tests/e2e/PLAN.md` |
| `contextra-bench` | T | behalten (`D-148`) | `V1` | Vollständiger Lauf (0 FAIL, 0 INVALID) | `benchmarks/contextra-bench/PLAN.md` |

Abdeckung Block B: 23/23. Jede `PLAN.md` hat die 15 Pflichtabschnitte und beidseitige §14-Kanten (`tools/docs_consistency.py` K3, K6).

### 1.3 Block C: Querschnitt

| Gegenstand | Umfang | Abgedeckt | Ort |
| --- | --- | --- | --- |
| Offene Befunde Fehlerinventar §1 | 159 | 159 (28 geschlossen, 131 mit WP und Plan-Schritt) | `docs/fehlerinventar.md` §0 |
| Erledigte Befunde Fehlerinventar §2 | 21 | 21 (bleiben geschlossen) | `docs/fehlerinventar.md` §2 |
| P0-Befunde (`D-116`) | 22 | 22 | Teil 6 `D-116` |
| Prüfaufträge `PA-35`…`PA-40` | 6 | 6 entschieden | Teil 6 `D-117`, SPEC §10.6 |
| Forschungsberichte `R1`…`R6` | 6 | 6 bewertet | `docs/research/INDEX.md`, Teil 6 `D-120`…`D-125` |
| Widersprüche zwischen Berichten | 14 Themen | 14 aufgelöst | Teil 7 §3 |
| Rot-Team-Widersprüche | `W-80`…`W-129` | 50/50 mit Auflösung | Teil 7 §4 |
| Nachträge | `W-130`…`W-137` | 8/8 | Teil 7 §5 |
| Statusübertrag `D-79`…`D-105` | 27 | 27 | §4 |
| SPEC-Abschnitte v4.4 | alle | jeder geänderte Abschnitt mit Grund | §5 |

## 2. Produktzusagen gegen Release-Tests (SPEC §1)

Nur Tests gegen das Release-Binary ohne Testfeatures belegen eine Zusage (R-11). Komponententests stützen, ersetzen aber nicht.

| Zusage | Release-Beleg | Stand HEAD | Weg zum Beleg |
| --- | --- | --- | --- |
| P0 Benutzbarkeit | `E2E-0` (`e2e_0_ingest_search_delete_restart`, `e2e_0_pdf_docx`) | rot (`BX-01`: Binary kennt nur `gui`, `mcp`) | `F0.4`, `F2.1`; `cli` S2, `e2e` S1 |
| P1 Qualität und Latenz | Eval-Suite §10.5, Bench `Hybrid-Query` | keine Eval-Suite, ungemessen | `F2.5`, `F3.3`, `F4.1` |
| P2 Ressourcen | RSS-Bench 100k×384, `E2E-2` (keine Doppelberechnung) | ungemessen | `F2.2`, `F4.1` |
| P3 Crash-Sicherheit | `E2E-3` (`e2e_3_kill_during_bulk_ingest`), Crash-Matrix §10.3 | `E2E-3` rot (`BX-01`); Crash-Matrix nur Komponententests | `V0`, `V3E`, `F0.4`; `store` S1 |
| P4 Löschung | `E2E-1` (`e2e_1_mcp_delete_removes_all_chunks`), `T-SCAN-1` | `E2E-1` rot; `T-SCAN-1` fehlt | `V3E`, `F1.2`; `store` S7 |
| P5 Produktionsreife | `-F`-Clippy-Gate, `cargo deny`, CI drei OS | Linux blockierend, macOS/Windows `continue-on-error` | `F0.5`, `F1.1`, `F1.5` |

## 3. Zustands-, Fehler- und Eigentumsmatrizen

### 3.1 Zustandsmatrix Store-Handle (`D-136`)

| Von \ Ereignis | ENOSPC | Platz wieder frei | EIO bei `fsync` | Apply-Invariante verletzt | `close()` |
| --- | --- | --- | --- | --- | --- |
| `Running` | `ReadOnlyDegraded` | – | `Poisoned` | `Poisoned` | `Closed` |
| `ReadOnlyDegraded` | bleibt | `Running` (`ST-16`, `F1.4`) | `Poisoned` | `Poisoned` | `Closed` |
| `Poisoned` | bleibt | bleibt | bleibt | bleibt | `Closed`; Neustart nötig |

Lesen bleibt in `ReadOnlyDegraded` erlaubt; `erase` nutzt die Reserve (`D-98`). Aus `Poisoned` gibt es keinen Weg zurück ohne `open()` (R-10).

### 3.2 Zustandsmatrix Dokument und Löschung (`D-01`, `D-34`, `D-101`)

| Zustand | Sichtbar in Suche | Eingang | Ausgang | Meldung `stage` |
| --- | --- | --- | --- | --- |
| `pending` (ohne Vektor) | nur BM25 (`degraded`) | Commit ohne Provider | Backfill-Commit → `indexed` | – |
| `indexed` | ja | Commit mit Vektor | `delete` → `retired`; Ersetzung | – |
| `retired` (Tombstone) | nein | `delete` | `erase` → `gated` | `retired` |
| `gated` (G1-ReadGate) | nein, auch nicht für alte Pins | `erase` zugelassen | Lease/Pins frei → `purging` | `gated` |
| `purging` | nein | Purge-Job | alle Schichten bestätigt → `purged` | `purging` |
| `purged` | nein | Scanner mit Positivkontrolle ohne Treffer (`D-102`) | – | `purged` |

### 3.3 Fehlermatrix (aus §7 der `PLAN.md`-Dateien)

| Eintrag | Fall | Verhalten | Beleg |
| --- | --- | --- | --- |
| `contextra-checkpoint` | EIO/ENOSPC beim Kopieren | Abbruch, Ziel-Temp entfernt, Quelle unberührt | Schritt 2 |
| `contextra-checkpoint` | Kill während Restore | altes oder neues Verzeichnis, nie Mischung | Restore-Crash-Test |
| `contextra-checkpoint` | Lease abgelaufen (Prozessende) | Lease ist prozessgebunden; nach Neustart frei | Schritt 3 |
| `contextra-cli` | Fehler aus der Bibliothek | Meldung auf stderr mit Klasse und nächstem Schritt, Exit-Code nach Tabelle | E2E |
| `contextra-cli` | SIGKILL während `ingest` | Neustart setzt fort, kein halbes Dokument | `E2E-3` |
| `contextra-cli` | Datenverzeichnis auf Netzlaufwerk | `UnsupportedFilesystem` | `doctor`-Test |
| `contextra-crypto` | EIO beim Schreiben von `keys.hdr`/`install.key` | `Err`; alte Datei bleibt gültig | Crash-Test Schritt 4 |
| `contextra-crypto` | Falsche Passphrase | `ContextraError` Klasse `Input`, kein Hinweis auf Teilergebnis | Unit-Test |
| `contextra-crypto` | Store ohne `keys.hdr` bei aktivierter Verschlüsselung | `UnsupportedStoreVersion` (`D-92`) | Ablehnungs-Fixture |
| `contextra-crypto` | Abbruch, Poison | synchron; kein Lock | – |
| `contextra-engine` | `Conflict` (FCW) | Aufrufer erhält Klasse `Conflict`; kein stilles Überschreiben | `st36_lost_update_rejected` |
| `contextra-engine` | `DurabilityOutcomeUnknown` | weitergereicht; Dokumentstatus über `CommitSeq` abfragbar | `T-OUT-*` |
| `contextra-engine` | Provider fehlt | Chunks `pending`, Suche `degraded` | `E2E-2` |
| `contextra-engine` | Abbruch einer Suche | Pin wird beim Drop freigegeben | Unit-Test |
| `contextra-engine` | `SnapshotExpired` | Anfrage neu starten | Frist-Test (`V1`) |
| `contextra-graph` | alle Fälle | nur relevant mit Feature `graph`; Fehler degradieren die Suche (`BestEffortDegrade`) | Engine-Tests mit Feature |
| `contextra-infer-http` | Dienst nicht erreichbar | `Degraded`; Ingest läuft weiter mit `pending` | `E2E-2` |
| `contextra-infer-http` | Entfernter Endpunkt ohne Freigabe | Fehler Klasse `Input` beim Bauen | Schritt 2 |
| `contextra-infer-http` | Abbruch der Anfrage | keine Seiteneffekte (zustandslos) | Unit-Test |
| `contextra-infer-http` | Dimension weicht ab | `ModelMismatch` | Unit-Test |
| `contextra-ingest` | Parser-Absturz im Worker | nur dieses Dokument scheitert, Eintrag in Fehlerliste | Worker-Kill-Test |
| `contextra-ingest` | Grenze überschritten | `LimitExceeded`, nichts geschrieben | Unit-Tests je Grenze |
| `contextra-ingest` | Abbruch durch Nutzer | laufender Worker wird beendet; kein Commit | `E2E-3` |
| `contextra-ingest` | EIO beim Lesen der Quelle | Fehlerliste, Lauf geht weiter | Unit-Test |
| `contextra-mcp` | Tool ohne Freigabe | Fehler Klasse `Input` mit Hinweis auf Flag | `tools_list_per_tier` |
| `contextra-mcp` | Engine-Fehler | `class`, `code`, `cause`, `next_step`; nie Inhalt | Kanarien-Test (`D-125`) |
| `contextra-mcp` | Abbruch (stdin geschlossen) | laufende Anfrage endet, Pins frei, Store schließt sauber | Unit-Test |
| `contextra-ports` | EIO/ENOSPC | nicht im Port; Implementierer melden `ContextraError` | – |
| `contextra-ports` | `apply_batch` scheitert | `ApplyInvariantViolation` ⇒ Store vergiftet (`WalApplyFailed`, `D-90`) | `T-APPLY-1` (`store`) |
| `contextra-ports` | Abbruch eines `async`-Ports | darf keinen halben Zustand hinterlassen; Provider sind zustandslos | `E2E-2` |
| `contextra-simd` | NaN/Inf in Eingabe | `vector` lehnt beim Einfügen mit `InvalidInput` ab; Kernel sieht nie NaN | Test in `vector` Schritt 4 |
| `contextra-store` | EIO bei WAL-`fsync` | alle Commits des Batches `DurabilityOutcomeUnknown`, Handle `Poisoned`, kein Retry (R-10) | `T-OUT-1`…`4` |
| `contextra-store` | ENOSPC bei Flush/Compaction/WAL | Job-Abbruch mit Aufräumen, `ReadOnlyDegraded`; `erase` nutzt Reserve (`D-98`) | ENOSPC-Test §10.3 |
| `contextra-store` | Abbruch (`async`-Aufrufer fällt weg) | Commit läuft im Aktor weiter; Ergebnis bleibt gültig; kein halber Zustand | Cancel-Test Schritt 2 |
| `contextra-store` | Poison | `parking_lot`; logische Vergiftung über Handle-Zustand | `T-APPLY-1` |
| `contextra-store` | CRC-Fehler mitten im Log | fail-stop `WalCorruption { segment, offset }` | Fixtures |
| `contextra-store` | `D-93` | keine `let _ =` auf `Result` in Schreibpfaden | `tests/arch` |
| `contextra-sync` | Poison | `parking_lot` kennt kein Poisoning; Loom-Typen spiegeln das | Loom-Tests `store` |
| `contextra-sys` | EIO bei `fsync` | `Err`, Handle vergiftet (`Poisoned`), kein zweiter `fsync` (R-4) | `FaultVfs`-Test in `store`; `sys` Unit-Test mit injiziertem Fehler |
| `contextra-sys` | ENOSPC bei `write_atomic` | `Err`, temporäre Datei entfernt, Ziel unverändert | neuer Test Schritt 3 |
| `contextra-sys` | Windows ohne Verzeichnis-Sync | `Ok(UnsupportedOnPlatform)`, kein Self-Poisoning | `D-84`-Test |
| `contextra-sys` | Abbruch | synchron, nicht abbrechbar | – |
| `contextra-testkit` | Injektion EIO/ENOSPC/Kill | deterministisch je Absturzpunkt | Matrixzeilen |
| `contextra-text` | EIO/ENOSPC beim Segment-Schreiben | an den Flush; `ReadOnlyDegraded` (R-10) | Crash-Matrix `store` |
| `contextra-text` | Kodierfehler beim Lesen | `Integrity`-Klasse, fail-stop | Fuzz |
| `contextra-text` | Abbruch, Poison | kein `async`, `parking_lot` | – |
| `contextra-types` | Neue Fehlervariante | nur am Ende anhängen; `class()` muss sie einordnen (Compilerfehler sonst) | Arch-Gate `D-110` |
| `contextra-types` | `D-93` | keine `let _ =`-Ausnahmen | `tests/arch` `d93_expect_kategorien_gelten` |
| `contextra-vector` | NaN/Inf im Vektor | `InvalidInput` beim Einfügen (`D-130`) | Schritt 4 |
| `contextra-vector` | EIO/ENOSPC beim Segment-Schreiben | Fehler an den Flush; Store `ReadOnlyDegraded` (R-10) | `store` Crash-Matrix |
| `contextra-vector` | Abbruch des Neuaufbaus | alter Graph bleibt aktiv; halbfertiger Graph wird verworfen | Schritt 3 |
| `contextra-vector` | Poison | keine `std`-Mutex; `parking_lot` | – |
| `contextra` | alle Store-/Engine-Fehler | unverändert weitergereicht, Klasse über `class()` | Fassadentests |
| `contextra` | Provider-Konfiguration ungültig | Fehler Klasse `Input` beim `open` | Schritt 1 |
| `contextra-arch-tests` | Gate verletzt | Test rot mit Fundstelle | Rot-Probe je Gate |
| `contextra-e2e` | Binary fehlt | Test bricht mit Hinweis auf `cargo build --release` ab | – |
| `contextra-bench` | Messregel verletzt | `INVALID` ⇒ `FAIL` | `bench_inventory_gate.py --self-test` |
| `contextra-bench` | tmpfs als Tempdir | `INVALID` (`PA-37`) | Schritt 2 |

### 3.4 Eigentumsmatrix (wer schreibt, wer liest, wer löscht)

| Artefakt | Eigentümer | Schreibt | Liest | Löscht |
| --- | --- | --- | --- | --- |
| WAL (`MFW5`) | `store` | WAL-Writer-Aktor | Recovery | Truncate nach Flush (`store`) |
| SST V5, Manifest, Katalog | `store` | Flush/Compaction | Lesepfad, Recovery | Compaction, Purge |
| Index-Sichten (`.vseg`, `.tseg`, HNSW, `vis_table`) | Inhalt `engine` (`CommitApplier`), Persistenz `store` (ab `V4`) | Applier-Task, Flush | Suche (`engine`) | Purge (`store`), Neuaufbau (`vector`) |
| Quarantäne | `store` | Recovery (`WalTailPolicy::Quarantine`) | `wal inspect` | `erase`, `wal repair` |
| Lösch-Ledger, Reserve | `store` | Löschkern | Scanner, `erase_status` | Löschkern |
| `keys.hdr`, `install.key` | `crypto` (Format), `contextra` (Ort) | Erstinstallation, Passphrasenwechsel | `store`, Packer | nie automatisch |
| Sicherungen | `checkpoint` | `backup` mit Lease | `restore` | Nutzer |
| IR und Chunks (flüchtig) | `ingest` | Worker | `engine` | – |
| Messergebnisse `evidence/` | `contextra-bench` | Bench-Läufe | Register, SPEC §10.6 | Nutzer |
| `PLAN.md` | jeweiliges Crate | Agent je Schritt | alle | – |

## 4. Statusübertrag `D-79`…`D-105` (`D-107`)

Die alten Marker („✔ Code“, „✔ Lauf“) gelten als **C** bzw. **T**. **T** steht nur, wo der Baseline-Lauf (§6) einen benannten Test grün zeigte; sonst ◐. **M** ist überall „–“, weil kein Messlauf auf R1 vorliegt. Restarbeit nach SPEC §11.

| Eintrag | Kurz | E | C | T | M | Restarbeit |
| --- | --- | --- | --- | --- | --- | --- |
| `D-79` | Schritt-2-Vergabe im Aktor | ✔ | ◐ (Store ✔, Engine ✗) | ◐ | – | `V3E`, `V1` (`pin_current`) |
| `D-80` | Aktor + Applier-Task | ✔ | ◐ (nur `NoopCommitApplier`) | ◐ | – | `V3E` |
| `D-81` | `MFW5`, Tail, Replay | ✔ | ✔ | ◐ | – | Nachweis `V0` (`A1`…`A9`), Replay-RSS `F3.2` |
| `D-82` | Observer-Rückbau | ✔ | ✔ (Store) | ◐ | – | Testreste `V3R` |
| `D-83` | FCW statt SSI | ✔ | ◐ (Store ✔, Engine ✗) | ◐ | – | `V3E` (`ST-36`) |
| `D-84` | `DirSyncStatus` | ✔ | ◐ | ◐ | – | `F1.3` |
| `D-85` | Bereinigung, `-F`-Gate | ✔ (präzisiert `D-144`) | ◐ | ◐ | – | `F1.1`, `F1.9` |
| `D-86` | Ring-Grenze `CommitApplier`, Generationen | ✔ | ◐ | ◐ | – | `V3E`, `V4` |
| `D-87` | `TimeIndex`, Profil- und Arch-Gates | ✔ | ✔ | ◐ | – | `F0.5`, `F4.1` |
| `D-88` | Slot-Reuse byte-gleich | ✔ | ✔ | ◐ | – | `T-REUSE-1` in `V0` |
| `D-89` | Dreiwertiges `CommitOutcome` | ✔ | ✔ | ◐ | – | `T-OUT-*` in `V0` |
| `D-90` | `apply_batch` total, Reservierung | ✔ | ◐ | ✗ | – | `T-APPLY-1` in `V0` |
| `D-91` | Quarantäne, `WalTailPolicy` | ✔ | ◐ | ✗ | – | `T-QUAR-1` in `V0`, Name `V3R` |
| `D-92` | Keine Migration bis 1.0 | ✔ | ✔ | ◐ | – | Fixtures `V0` |
| `D-93` | Kein stilles Verwerfen | ✔ | ✔ | ✔ (`d93_expect_kategorien_gelten`) | – | Triage `F1.1` |
| `D-94` | `NEVER` privat | ✔ | ✔ | ✔ (`v0_red_d94_kein_u64_max_in_seq_pfad`) | – | – |
| `D-95` | Auto-`compact()` | ✔ | ✗ | ✗ | – | `F3.4` Messung |
| `D-96` | Wortlaut P3 | ✔ | – | – | – | Sprachgate `F0.5` |
| `D-97` | FCW-Reichweite | ✔ | ◐ | ◐ | – | `V3E` |
| `D-98` | ENOSPC-Reserve | ✔ | ◐ | ✗ | – | `F1.4` |
| `D-99` | Löschkosten bündeln | ✔ | ✗ (`ST-12`) | ✗ | – | `F1.2` |
| `D-100` | BM25 über `allowed` | ✔ (Status korrigiert) | ✗ (`QueryScope` fehlt) | ✗ | – | `V1`, `F2.4` |
| `D-101` | Garantiegrenze §5.5 | ✔ | – | – | – | `check_wording.py` `F0.5` |
| `D-102` | Echte Positivkontrolle | ✔ | ◐ (`KA-01`) | ✗ (`T-SCAN-1`) | – | `F1.2` |
| `D-103` | Pin-Frist | ✔ | ◐ | ◐ | – | `V1` |
| `D-104` | Ein Katalogzustand, `store_format` 6 | ✔ | ✔ | ✔ (`s2_live_state_equals_replay_state`) | – | Fixtures `V0` |
| `D-105` | Erasure-Gate, Schlüssel mit Generation | ✔ | ✔ | ✔ (`st10_record_key_separates_generations`) | – | – |

Vorbehalt: Die **T**-Häkchen nennen Testnamen aus Teil 6 und den `PLAN.md`; ob jeder dieser Tests im Baseline-Lauf einzeln lief, ist nur über die Gesamtsumme (§6) belegt, nicht je Test.

## 5. Änderungsprotokoll SPEC v4.4 → v5.0

Ermittelt durch Vergleich jedes Abschnitts mit dem Stand vor `e45d7996f` (`git show e45d7996f^:…`). Nicht aufgeführte Abschnitte sind wortgleich übernommen.

| Datei | Abschnitt alt | Abschnitt neu | Änderung | Grund | Entscheidung |
| --- | --- | --- | --- | --- | --- |
| `SPEC.md` | Kopf, §0 Lesekarte | gleich | v4.4 → v5.0; Lesekarte nennt `PLAN.md`, §10.6, Register Teile 6–9 | Versionsstand und neue Teile | `D-106` |
| `01` | Kopf | gleich | Hinweis v5.0, Verifikationsgrenze v5.0 | Nachvollziehbarkeit | `D-106`, `D-107` |
| `01` | §2 Quellen und Rangfolge | gleich | vier Ränge → sieben Ränge mit `PLAN.md` (4) und `API.md`/`README.md` (6) | ein Ort je Aussage; Pläne brauchen Rang | `D-106` |
| `02` | §3.1 Crate-Karte | §3.1 Crate-Karte (`D-108`, `D-114`, …) | neue Spalten Kanten HEAD, Zielkanten, Disposition, E/C/T/M, Erstes WP | „vorhanden“ war nicht prüfbar; Kanten wichen von Manifesten ab (`AS-04`) | `D-107`, `D-108`, `D-126`…`D-148` |
| `02` | §3.2 Rückbau | §3.2 Rückbau (`D-109`, `D-115`) | Status je Punkt; `durable.rs` als erledigt (`W-130`) | Rückbau war teils erledigt, teils falsch beschrieben | `D-109`, `D-115` |
| `02` | §3.3 Aufnahmekriterien | gleich | Kriterien (7) `PLAN.md`, (8) Member und baut | `ingest` war Crate ohne Build (`AS-01`) | `D-108` |
| `02` | §3.4 Archiv | §3.4 Archiv (Commit `b0ec208dc`, …) | Tabelle neu gefasst, Bezug zu `ingest` | `ingest` kehrt aus dem Archiv zurück | `D-119`, `D-139` |
| `02` | §4 R-1…R-12 | gleich | R-5 Rangliste aus `lock_order.rs` (inkl. 970); R-6 `class()` | R-5 fehlte Rang 970 (`ST-24`); Fehlerklassen fehlten | `D-112`, `D-110` |
| `03` | Kopf | gleich | Hinweis v5.0 | – | `D-106` |
| `03` | §5.1 Dokumentmodell | gleich | `store_format` 6 und Formatbestand 1.0 | Formatumfang war verstreut | `D-111` |
| `03` | §5.5 Garantiegrenze | gleich | neuer Punkt 4 Datenträger (SSD/FTL), Nummern 5, 6 | Physik der SSD begrenzt Überschreiben | `D-125` |
| `03` | §6.7 Checkpoint | gleich | keine Hardlinks, Schreiben über `sys`, Datei-Lease | Durable-Pfad außerhalb `sys`; Pin-Frist bricht lange Sicherungen (`W-90`) | `D-137`, `D-109` |
| `04` | Kopf | gleich | Hinweis v5.0 | – | `D-106` |
| `04` | §7.2 Ingest-Pipeline | gleich | Formate 1.0, Worker-Prozess mit Grenzen, Garantiegrenze | Sandbox nicht lieferbar; Parser-Abstürze isolieren | `D-139`, `D-114` |
| `04` | §7.3 Chunker | gleich | Eigentümer `ingest` | zwei Chunker im Code (`AS-11`) | `D-139` |
| `04` | §8.2 Hybrid-Pipeline | gleich | Fusion RRF k = 60 Default, CC als Experiment, Rerank optional, Status | Forschung uneinig; Messung entscheidet | `D-120`, `D-124` |
| `04` | §8.3 Vektorindex | gleich | `flat_threshold` als Ziel, Neuaufbau ab 20 %, Filterregel | Wert war ungemessen (`R1`) | `D-122` |
| `04` | §8.6 Kontext-Packer | gleich | MMR/Nachbarn aus, deterministischer Marker, Token-Faktor 3,0 | Marker war nicht byte-stabil | `D-123` |
| `04` | §8.8 MCP-Oberfläche | gleich | drei Rechte-Stufen, Tool-Liste | zu viele sichtbare Tools; Cloud-Tool widerspricht Nicht-Zielen | `D-142` |
| `04` | §8.9 Algorithmenkatalog | gleich | Verweis auf Rückholkatalog | Rückholvorschläge `R2` entschieden | `D-124` |
| `04` | §8.10 `contextra-gui` | gleich | nach 1.0, außerhalb des Workspace | Advisory in `eframe`-Baum, nicht 1.0 | `D-144` |
| `05` | Kopf | gleich | Hinweis v5.0 | – | `D-106` |
| `05` | §10.1 CI | gleich | drei OS blockierend ab `F0.5` | macOS/Windows liefen mit `continue-on-error` | `D-113` |
| `05` | §10.2 Benchmark-Gates | gleich | Spalte Ziel/Messwert | Werte ohne R1-Lauf waren als Messwerte lesbar | `D-107`, `D-117` |
| `05` | §10.4 Abnahme | gleich | Vertragshinweis auf `tests/e2e/README.md` | Flags und Formate fehlten in SPEC | `D-147` |
| `05` | §10.5 Eval-Suite (`D-59`) | §10.5 Eval-Suite (`D-59`, `D-121`) | N = 450, gepaarter t-Test, BH-FDR, Nicht-Unterlegenheit | +0,02-Gate ohne Teststärke | `D-121` |
| `05` | – | §10.6 Werte mit Messvorbehalt | neu | Ziele und Messwerte trennen; `PA-35`…`PA-40` | `D-117` |
| `05` | §11 Arbeitsplan (`D-47`) | §11 Arbeitsplan (`D-47`, `D-115`) | 27 Pakete in neuer Reihenfolge, `V3` geteilt in `V3E`/`V3R`, `V2`-Rest in `V1` | Engine-Anschluss blockiert alles Weitere; `V2` war nicht ganz erledigt (`W-137`) | `D-115` |
| `05` | Anhang A | gleich | Verweis auf Register Teile 6–9 | – | `D-106` |

Registerdateien 02–05: Einträge `D-29`, `D-35`, `D-36`, `D-37`, `D-43`, `D-49`, `D-53`, `D-59`, `D-61`, `D-62`, `D-64`, `D-71`, `D-77`, `D-85`, `D-100` und Erratum `E-57` tragen einen Hinweis „Rev. 13“ mit dem ersetzenden Eintrag (Teil 6 §1m). Wortlaut der alten Einträge unverändert.

## 6. Baseline am HEAD

| Prüfung | Befehl | Ergebnis |
| --- | --- | --- |
| Workspace-Tests | `cargo test --workspace --locked --no-fail-fast -q` (Log außerhalb `target/`) | 105 Testbinaries, 2 711 bestanden, **1 rot**, 19 ignoriert |
| roter Test | `contextra-vector` `deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes` | Verhältnis 1,88 statt ≤ 1,5; Zeitmessung unter Volllast, methodisch schwach (`AU-T01`, `W-136`) |
| `docs_consistency.py --self-test` | – | grün: saubere Fixture ohne Befund, 8 Rot-Proben schlagen an |
| `docs_consistency.py` | – | grün nach Rev. 13 (vorher 12 Befunde, siehe §7) |
| Nicht ausgeführt | `fmt`, beide `clippy`-Läufe, Loom, `cargo deny`, E2E | kein Code geändert; E2E ist bekannt rot (`BX-01`) |

## 7. Rot-Probe des Konsistenzskripts (R-12)

Der Selbsttest baut eine saubere Fixture und bricht sie je Prüfung einmal: K1 eine nicht vergebene Entscheidungskennung, K2 fehlende Datei, K3 `PLAN.md` mit nur einer Überschrift, K4 entfernte Cargo-Kante, K5 Verweis auf `TASKS.md`, K6 fehlendes Gegenstück, K7 „TBD“, K8 „spurlos“. Jede Probe muss genau ihre Prüfung rot machen. Der erste echte Lauf fand 12 Befunde: 4 Kennungen eines fremden Namensraums (`W-135`), 2 Verweise auf den noch fehlenden Research-Index, 2 Verweise auf nicht existierende Dokumente in einer Begründung, `TASKS.md` im README, 3 offene Formulierungen in `D-106`. Alle sind behoben oder als begründete Ausnahme im Skript geführt.

## 8. Abschlussbericht

### 8.1 Was entschieden ist

1. Rangfolge mit sieben Stufen; `PLAN.md` je Crate ist Rang 4 und Startpunkt jeder Umsetzung (`D-106`).
2. Status je Fähigkeit nur noch als E/C/T/M; Zahlen ohne R1-Messung heißen „Ziel“ (`D-107`, SPEC §10.6).
3. Erstes und wichtigstes Paket nach `V0` ist `V3E`: Die Engine schreibt nur noch über `submit_commit` und registriert einen echten `CommitApplier` (`D-115`, `D-140`). Bis dahin keine neuen Aufrufer des Altpfads (`D-118`).
4. Crate-Schnitt 1.0: `rank` → `engine`, `sync` → `store`, `checkpoint` bleibt ohne Hardlinks, `gui` verlässt den Workspace, `graph` optional und standardmäßig aus, `ingest` kehrt als einziger Chunker zurück (`D-109`, `D-134`, `D-139`, `D-144`).
5. Plattenformat 1.0 = `store_format` 6 einschließlich `install.key`; keine Migration bis 1.0 (`D-111`, `D-92`).
6. Fusion bleibt RRF k = 60; konvexe Kombination, MMR, Nachbarn, Reranker und Abstention nur nach Experiment auf eigenem Goldset (`D-120`, `D-123`, `D-124`).
7. Eval-Statistik: N = 450, gepaarter t-Test mit BH-FDR, Nicht-Unterlegenheit statt UND-Regel (`D-121`).
8. Fehler tragen eine `ErrorClass`; sie bestimmt Exit-Code und MCP-Antwort (`D-110`).
9. CI läuft ab `F0.5` auf drei Betriebssystemen blockierend; `docs_consistency.py` wird Gate (`D-113`).
10. Alle sechs offenen Prüfaufträge `PA-35`…`PA-40` sind mit Gate und Rückfall entschieden (`D-117`).

### 8.2 Verworfene oder korrigierte frühere Festlegungen

| Alt | Neu | Warum |
| --- | --- | --- |
| „✔ Code“ bei `D-71`, `D-100` | Status korrigiert (`D-107`) | `QueryScope` existiert im Code nicht |
| Archiv-Status von `ingest` | Workspace-Member (`D-139`) | zwei Chunker im Engine-Code; Ingest ist Kernauftrag P0 |
| Hardlink-Klon in `checkpoint` (`D-77`-Teil) | Kopie über `sys` (`D-137`) | eigener `fsync`-Pfad außerhalb `sys` |
| `flat_threshold` 20 000 als Festwert (`D-53`) | Ziel mit Messung (`D-122`) | nie auf R1 gemessen |
| Eval-Gate +0,02 mit UND-Regel (`D-59`) | Nicht-Unterlegenheit, N = 450 (`D-121`) | zu geringe Teststärke, verwirft echte Gewinne |
| SPEC §11 „`V2` erledigt“ | Vektor-Teil in `V1` (`W-137`) | `seq_log` steht noch in 9 Dateien |
| SPEC §3.2 „`durable.rs` → `sys` offen“ | erledigt (`W-130`) | Datei liegt bereits in `contextra-sys` |
| Sandbox für Parser (`D-61`, `E-57`) | Worker-Prozess mit Grenzen (`D-139`) | Sandbox ist auf drei OS vor 1.0 nicht lieferbar |
| LLM-Module in `infer-http` | entfernt (`D-138`) | widersprechen Nicht-Ziel „keine eigene LLM-Inferenz“ |

### 8.3 Nicht geprüft

- Kein Messlauf auf R1; alle Leistungszahlen bleiben Ziele.
- `fmt`, `clippy`, Loom, Miri, `cargo deny`, E2E in diesem Lauf nicht ausgeführt (kein Code geändert).
- Ob jeder in §4 genannte Test einzeln lief, ist nur über die Gesamtsumme belegt.
- Die Zuordnung der Inventarbefunde `A1`…`A9` zu `MFW5` ist eine Annahme; der Nachweis folgt mit den Rot-Tests in `V0`.
- Forschungsberichte: arXiv-Kennungen nicht einzeln gegen die Quelle geprüft (nur `R4` beschreibt eine Prüfung).
- `capabilities.toml` ist unverändert; der Soll-Stand steht nur in Teil 9.

### 8.4 Größte Risiken

1. `V3E` berührt Engine, Store und Ports gleichzeitig und macht viele Tests vorübergehend rot. Gegenmittel: drei getrennte Schritte, Brückenregel, Rot-Tests zuerst.
2. Ohne Referenzgerät R1 und ohne Goldset bleiben alle Qualitäts- und Leistungszusagen Ziele; Freigabe 1.0 wäre dann nicht belegbar.
3. `ingest` kommt mit ~30 000 Zeilen Archivcode zurück; Parser-Qualität bei realen PDFs ist unbekannt. Gegenmittel: nur vier Formate, Worker-Prozess, Fehlerquote im Pilot messen.
