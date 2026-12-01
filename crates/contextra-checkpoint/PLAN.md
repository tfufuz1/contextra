# PLAN.md — `contextra-checkpoint`: Arbeitspakete

> Stand: 2026-12-01 (abgeglichen mit `docs/SPEC.md` MSA v3.1, Basis `a46206512` / `a4dfa1e79`). Entscheidungen `DEC-xx`, Belege `EV-xx`, externe Punkte `EXT-xx`: `SPEC.md`. Status der Pakete: nur `STATUS.md`.
> Pfade relativ zu `crates/contextra-checkpoint/`, sofern nicht mit `crates/` beginnend.
> *Einordnung in Master-Plan (`docs/SPEC.md` §9):* `WP-04` (`.tmp`-Fix/`S-07`) + Index-Rebuild-Restore-Vertrag entsprechen `R1.3`; `ReadGate`-Entfernung entspricht `R0.3a` (`D-34`); `Cargo.toml`-Bereinigung + Test-Konsolidierung (`R-9`) entsprechen `R0.1`/`R3.1`.

## 1. Schwachstellenmatrix
Klassen: C Correctness · S Crash-Safety · N Concurrency · P Performance · K Kopplung/API · T Testlücke.

| ID | Komponente | IST-Schwachstelle (Beleg) | Kl. | Maßnahme → Trade-off | Prio | WP |
|---|---|---|---|---|---|---|
| F-01 | Restore | Restore auf LSM entfernt Checkpoints, DB unöffenbar (EV-01…03) | C,S | `DEC-01` → kein Time-Travel | P0 | WP-02, WP-05 |
| F-02 | Port-Restore | ohne Barriere/Gate/Lock (EV-02) | C | `DEC-02` | P0 | WP-05 |
| F-03 | Cloner | löscht Quelle (EV-05) | S | `DEC-13` | P0 | WP-04 |
| F-04 | TxId | Wiederverwendung HWM-ID und Namespace-Kollision (EV-10, EV-11) | C,N | `DEC-03` → API-Zusatz, Format | P0 | WP-06 |
| F-05 | Index | falscher Datensatz bei gleicher `seq_no` (EV-04) | C | `DEC-05` | P0 | WP-05 |
| F-06 | Orphan | `flush` umgeht Vfs, nicht atomar; defekte Datei wird leer (EV-07a/b) | S | `DEC-08` | P0 | WP-03 |
| F-07 | Recovery | löscht blockierte Orphans, fremde Namespaces (EV-08) | C | `DEC-11` | P0 | WP-05 |
| F-08 | Guards | Err/Cancel verliert Zustand (EV-08) | C | `DEC-09` | P1 | WP-02 |
| F-09 | Guard-Konstruktoren | Orphans verschwinden (EV-07c); CWD-Pfade | C,K | `DEC-10` | P1 | WP-02 (Guards), WP-07 (Store) |
| F-10 | Pins | nach Neustart kein Schutz; Overwrite leckt | C | `DEC-05`, `DEC-07` → O(n)-Open | P1 | WP-05, WP-07 |
| F-11 | Index | Races durch Mutation ohne Lock (Code) | N | `DEC-06` | P1 | WP-05 |
| F-12 | Schlüssel | reservierter Name, Namespace-Verschachtelung (EV-13, EV-14) | C | `DEC-04` | P1 | WP-06 |
| F-13 | Manifest | Downgrade auf ungeprüft; Scan ohne Verify | C | `DEC-14` | P1 | WP-08 |
| F-14 | Orphan | Lost-Update `is_dirty`/parallele Writer (Code) | N | `DEC-08` | P1 | WP-03 |
| F-15 | Cloner | `.tmp`, kein fsync, errno 17 (EV-06) | S,C | `DEC-13` | P1 | WP-04 |
| F-16 | Drop | Cache stale bei Unpin-Fehler | C | `DEC-15` | P1 | WP-05 |
| F-17 | Tests | kein LSM-Test; Mock verdeckt F-01 (EV-01) | T | Integrationstest in `contextra-db` | P0 | WP-10 |
| F-18 | Hygiene | tote Dateien/cfg/Doku (EV-15) | K | `DEC-16` | P2 | WP-04 (cfg), WP-09 |
| F-19 | List/Load | `load_checkpoint`-Miss und `restore` scannen den Namespace voll, `value`-Kopien | P | erst messen (`benches/checkpoint_bench.rs`), keine Optimierung ohne Baseline | P2 | WP-09 |
| F-20 | Blake3 | Optimierungsfokus „parallel hashen“: Payload sind kleine Manifeste | P | **verworfen** bis Profil Gegenteil zeigt | P2 | – |
| F-21 | `with_clock` | stille Clock-Divergenz bei geteilter Registry | C | `tracing::warn!` bei `Arc::get_mut == None` | P2 | WP-07 |

## 2. DAG
```
WP-10 (rot) ───────────────────────────────┐
WP-04 ──────────────────────────────────┐  │
WP-01 ─┬─ WP-02 ────────────────────────┤  │
       ├─ WP-03 ────────────────────────┤  │
       └─ WP-05 ─ WP-06 ─ WP-07 ─ WP-08 ┴──┴─ WP-09
```
Parallel zulässig: {WP-10, WP-04, WP-01}; nach WP-01: {WP-02, WP-03, WP-05, WP-04, WP-10}. `src/store.rs` gehört nacheinander WP-01 → 05 → 06 → 07 → 08 (nie gleichzeitig). Startreihenfolge: **WP-10 + WP-04 → WP-01 → WP-05 + WP-02 → WP-03 → WP-06 → WP-07 → WP-08 → WP-09**.

## 3. Standard-Gate (jedes WP)
```bash
export RUSTUP_TOOLCHAIN=stable
cargo test -p contextra-checkpoint --locked
cargo clippy -p contextra-checkpoint --all-targets --locked --no-deps -- -D warnings
cargo check --workspace --locked
cargo test -p contextra-db --locked --test instance_orphan_registry_test --test checkpoint_layer_bounds --test checkpoint_stress
```
`cargo nextest run -p contextra-checkpoint --locked`, falls installiert (in diesem Audit nicht ausgeführt). MSRV 1.89 gesondert (`CLAUDE.md` §3).

**Teständerungs-Regel:** Tests, die destruktives Verhalten festschreiben, werden durch Tests des neuen Vertrags **ersetzt**. Jede Ersetzung steht im PR als Tabelle *alt → neu → DEC*. Die in `AGENTS.md` geschützten Suiten behalten ihre Aussagen zu TxId-Monotonie und Isolation.

**Fremdtest-Regel (parallele WPs):** Macht ein WP einen Test in einer Datei eines parallelen WP rot (z. B. WP-02 in einer Datei von WP-05), editiert es sie nicht. Es meldet einen Handoff in `STATUS.md` und merged erst, nachdem der Eigentümer den Test angepasst hat, oder beide werden nacheinander gemergt.

## 4. Arbeitspakete

### WP-01 — Basis-Schnittstellen (verhaltensneutral)
1. **Ziel:** Dateigrenzen und gemeinsame Signaturen schaffen. `DEC-01, 03, 04, 05, 07, 11`.
2. **Create:** `src/{keys,barrier,index,tx_alloc,recovery}.rs`. **Modify:** `src/lib.rs` (mod), `src/store.rs` (verschieben), `src/orphan.rs` (nur Feld `RecoveryReport::retained_checkpoints`, `is_empty`/`total_recovered` unverändert in der Bedeutung). **Out:** Verhaltensänderung, Guards, Cloner.
3. **Depends:** – · **Unblocks:** WP-02, WP-03, WP-05.
4. Schritte: `CheckpointIndex` 1:1 nach `index.rs`; TxId-Funktionen und Zählerfelder hinter `pub(crate)`-Vorform von `CheckpointTxAllocator` (altes Verhalten); `recover_orphaned_{pins,checkpoints}` nach `recovery.rs`; Schlüsselformate byte-identisch nach `keys.rs`; `barrier::{RollbackPlan, plan, apply}` vollständig nach `SPEC.md` §7. Noch ungenutzte Items: `#[allow(dead_code)]` am jeweiligen `mod` in `lib.rs`, entfernt in WP-09. `retained_checkpoints` mit `#[serde(default)]`, vorerst leer.
5. **Gate:** Standard; Unit-Test `plan` für `<`, `==`, `>` samt `INTERNAL_BASE`; Golden-Test der Schlüsselbytes.

### WP-02 — Guards
1. `DEC-01, 09, 10`.
2. **Modify:** `src/guard.rs` (inkl. Inline-Tests), `tests/guard_exit_paths.rs`, `tests/guard_proptest.rs`. **Out:** `store.rs`, `orphan.rs`.
3. **Depends:** WP-01 · **Unblocks:** WP-09.
4. Schritte: `rollback`/`rollback_blocking` über `barrier::apply`; `take()` erst nach `Ok` (für `rollback_blocking` in Tokio-Kontext bleibt Fehler → Drop → Orphan); `unpin` analog; Metrik genau einmal nach Ausgang; vier Konstruktoren `#[deprecated]`, Drop-Log `error` bei privater Registry (Flag-Feld); crate-interne Aufrufer der Deprecated-Pfade ausschließlich in Tests mit `#[allow(deprecated)]`.
5. **Gate:** Standard; je Ausgang {Ok, `last_tx_id`-Err, Refuse, `rollback`-Err, Future-Drop an jedem `.await`} genau ein Endzustand (I-9, proptest); Mock zählt `rollback_to_tx == 0`.

### WP-03 — Orphan-Persistenz
1. `DEC-08`.
2. **Modify:** `src/orphan.rs`. **Create:** `tests/orphan_persistence.rs`. **Out:** Entfernen der Globals (WP-09).
3. **Depends:** WP-01 · **Unblocks:** WP-09.
4. Schritte: ein State-Mutex + Generation; `io_lock`; `write_snapshot` für `persist_sync`, `flush`, `drain_*`, `clear_*`; Std-Atomic-Write mit eindeutigem Temp-Namen; `try_open`; Korrupt-Quarantäne; Edge Cases: Pfad ohne Elternverzeichnisanteil, `""`, Rename-Fehler, leere Datei (= korrupt), Registrierung während laufendem Flush, Cancel des Flush-Futures. JSON-Format byte-kompatibel.
5. **Gate:** Standard; EV-07a/b als Regressionstests; `FaultVfs`-Fehlerinjektion je Schritt; Stresstest N Registrierer ∥ Flush ∥ `clear_orphan_pin`, danach Reload == RAM; Loom-Modell der Generation, falls `cfg(loom)` dafür eingeführt wird (Testdatei `tests/loom_orphan.rs`, dann Scope-Erweiterung in `STATUS.md` melden).

### WP-04 — Cloner (`R1.3` / `S-07`)
1. `DEC-13`, Cloner-Anteil `DEC-16`, `docs/SPEC.md` §6.5 (`S-07`).
2. **Modify:** `src/hardlink_cloner.rs`, `tests/hardlink_cloner_tests.rs`. **Out:** `store.rs::create_hardlink_clone` (Signatur unverändert).
3. **Depends:** – · **Unblocks:** WP-09.
4. Schritte nach `DEC-13` (1)–(6) und `S-07`: ausschließlich `.sst`- und `MANIFEST`-Dateien klonen (niemals `*.tmp`), `sync_all` auf kopierten Dateien und `sync_dir` auf Zielverzeichnis; `cfg(loom)`-Mock, `cfg(feature="mvcc")`-Impl, `allow(unexpected_cfgs)` löschen. Edge Cases: Ziel per Symlink = Quelle; Ziel in Quelle und umgekehrt; fehlende Quelle (kein Ziel anlegen); Nicht-UTF-8-Namen; Teilfehler. `AlreadyExists` ⇒ `ContextraError::Io`.
5. **Gate:** Standard; EV-05/EV-06 als Regression; `cfg(unix)`-Inode-Gleichheit; Quellverzeichnis nach jedem Fehlerpfad bytegleich (I-13).

### WP-05 — Index, CRUD, Restore, Recovery-Barriere
1. `DEC-01, 02, 05, 06, 11, 12, 15`.
2. **Modify:** `src/store.rs`, `src/index.rs`, `src/store/tests.rs`, `src/recovery.rs` (nur Orphan-Checkpoint-Recovery nach `DEC-01`/`DEC-11`), `tests/checkpoint_systematic_crash.rs`, `tests/crash_recovery_and_tenant_isolation.rs`, `tests/time_travel_correctness.rs`, `tests/cache_concurrency_pinning.rs`, `tests/concurrency.rs`, `tests/error_paths_and_boundaries.rs`, `tests/txid_monotonicity_and_recovery.rs` (nur durch `DEC-01` erzwungen). **Out:** Pin-Recovery und Re-Pin (WP-07), `tx_alloc.rs`, `manifest.rs`.
3. **Depends:** WP-01 · **Unblocks:** WP-06.
4. Schritte: Restore-Pfade nach `DEC-02` (`ReadGate`-Prüfung entfällt ab `R0.3a`/`D-34`); Multi-Map; `*_locked`-Helfer; gemeinsamer Persistpfad für Trait-`save_checkpoint` inkl. Validierung vor Lock; Überschreiben entpinnt immer; Drop-Reihenfolge `DEC-15`.
5. **Gate:** Standard; EV-02, EV-04, EV-09 als Tests; proptest über Folgen create/overwrite/drop mit kleinen `seq_no`: I-5 gegen refcountenden Mock; Test `list ∥ drop` mit Barrier-Mock (I-6); Restore und Recovery: Mock zählt `rollback_to_tx == 0` (I-1); EV-08-Recovery-Fall als Regression (I-11); `rg "rollback_to_tx\(" src/store.rs src/recovery.rs` ohne Produktionstreffer (Port-Weiterleitungen existieren nicht).

### WP-06 — TxId-Allocator und Schlüsselregeln
1. `DEC-03, 04`.
2. **Modify:** `src/tx_alloc.rs`, `src/keys.rs`, `src/store.rs`, `src/lib.rs` (Re-Export), `tests/txid_monotonicity_and_recovery.rs`, `src/store/tests.rs`. **Create:** `tests/key_format_migration.rs`, `tests/fixtures/legacy_tx_counter.json`.
3. **Depends:** WP-05 · **Unblocks:** WP-07.
4. Schritte nach `DEC-03`/`DEC-04`; Reihenfolge Migration: Alt-Zähler lesen → Scan → global persistieren → erst dann vergeben; Alt-Schlüssel lesen, nie mehr schreiben, nicht löschen; Skip des Alt-Zählers per exaktem Schlüssel. Edge Cases: Limit 1 000 000 mit angebrochenem Block; Persistierfehler gibt keine ID aus; Cancel während Persistieren; korrupter Zähler ⇒ Err.
5. **Gate:** Standard; proptest: Multimenge aller an die Engine gegebenen TxIds duplikatfrei über 2 Namespaces, parallele Tasks, Reopen, Fehlerinjektion (I-3); Fixture-Migrationstest (Root-Regel 3); EV-13/14 als Ablehnungstests. Repo-Regel 4: Fault-Injection am HWM-Write.

### WP-07 — Open und Pin-Recovery
1. `DEC-07, 10`.
2. **Modify:** `src/recovery.rs`, `src/store.rs` (`open*`, `with_clock`, Deprecations), `tests/checkpoint_systematic_crash.rs`, `tests/crash_recovery_and_tenant_isolation.rs`, `src/store/tests.rs`. **Out:** Registry-Interna.
3. **Depends:** WP-06 · **Unblocks:** WP-08.
4. Schritte: Pin-Recovery → `repin_all` → Verwerfen alter Pin-Einträge; bei Teilfehler gesetzte Pins lösen; Laufzeit-`recover_orphaned_pins` unter `write_lock` und mit I-5-Schranke (Store führt Zählung seiner Pins je `seq_no`).
5. **Gate:** Standard; Crash-Matrix: Abbruch nach pin / put / commit / defuse / delete-commit / unpin, jeweils Reopen mit flüchtig-pinnendem Mock, I-5, I-7, I-11; `rg "rollback_to_tx\(" src --glob '!**/tests*'` ohne Produktionstreffer (Inline-`mod tests` und Test-Mocks ausgenommen).

### WP-08 — Manifest
1. `DEC-14`.
2. **Modify:** `src/manifest.rs`, `src/store.rs` + `src/recovery.rs` (nur Aufruf `decode_entry`), `tests/manifest_fault_injection.rs`.
3. **Depends:** WP-07 · **Unblocks:** WP-09.
4. Edge Cases: Legacy-`metadata`, die selbst `meta`/`checksum` enthält (zählt nicht: nur Top-Level); Truncation; Schlüssel/Name-Mismatch; Nicht-Objekt-JSON.
5. **Gate:** Standard; Bit-Flip- und Truncation-proptest ⇒ nie `Ok` mit abweichender Meta bei Manifest-Form; Golden-Fixture des heutigen Formats.

### WP-09 — Hygiene (`R-9`, `D-32`)
1. `DEC-16`, F-19, F-21-Doku, `docs/SPEC.md` §3.2 #5 & §4 (`R-9`).
2. **Delete:** `src/guard/tests.rs`, `src/meta/tests.rs`, `src/orphan/tests.rs` (nach Fallabgleich). **Modify:** `Cargo.toml` (doppeltes `serde_json` entfernen; `autotests = false` + Konsolidierung auf ≤ 4–8 Test-Binaries nach `R-9`), `src/lib.rs` (Moduldoku, `allow(dead_code)` raus), `README.md`, `examples/checkpoint_memvfs.rs`, `benches/checkpoint_bench.rs`; Globals in `src/orphan.rs` **nur** wenn `EXT-06` erledigt, sonst bleiben sie.
3. **Depends:** WP-02, WP-03, WP-04, WP-08, WP-10.
4. README: Beispiel kompilierbar (`rust,no_run`), `CheckpointError` raus, Grenzen nach `DEC-04`, Reifeangabe „Produktionsreif“ streichen, bis P0 DONE. Hinweis: `capabilities.toml` führt `maturity = 'stable'`; Änderung ist Entscheidung des Repo-Eigners (nicht Teil dieses WP).
5. **Gate:** Standard; `cargo bench -p contextra-checkpoint --locked` Vorher/Nachher dokumentiert; `cargo deny check`.

### WP-10 — LSM-Integrationstest (außerhalb des Crates)
1. F-17, `DEC-01`.
2. **Create:** `crates/contextra-db/tests/checkpoint_lsm_restore.rs` (wandert in `R3.1` gemäß `D-28` nach `crates/contextra/tests/`). Ort: `contextra-db` hat `store` als Dev-Dependency; eine Dev-Kante `checkpoint → store` (gleicher Ring) deckt `docs/SPEC.md` §3.2 Regel 1 nicht. **Out:** jede Datei unter `crates/contextra-checkpoint/src`, `crates/contextra-store`.
3. **Depends:** – · **Unblocks:** WP-09.
4. Fälle: (a) create → restore → `list` enthält Checkpoint → Reopen ok; (b) neuere Tx ⇒ Err, nichts mutiert; (c) Port-Restore mit neuerer Tx ⇒ Err; (d) Guard-Rollback und Orphan-Recovery, danach Reopen ok; (e) Pins nach Reopen. Fälle, die erst spätere WPs grün machen, tragen `#[ignore = "F-xx, WP-yy"]`; das Entfernen des Attributs gehört zum Gate des genannten WP (einzige erlaubte Fremdänderung an dieser Datei).
5. **Gate:** vor Fix: `cargo test -p contextra-db --locked --test checkpoint_lsm_restore -- --ignored` **rot** (a, c); nach WP-02/05 grün (Fall e: WP-07). Zusätzlich EV-03 F1/F3 als Bericht an `EXT-01` (Test dort, nicht hier).

## 5. Nicht abgedeckt (externe Blocker)
`EXT-01`, `EXT-03`…`EXT-06` (`SPEC.md` §1; `EXT-02` entfallen durch `D-34`). „Produktionsreif“ für Time-Travel-Restore ist **ohne** `EXT-01` nicht erreichbar; dieser Plan macht das Crate datensicher, stellt aber kein Time-Travel her (für vollständigen DB-Restore gilt `docs/SPEC.md` §6.5 `S-07` in `Contextra::restore_checkpoint`).
