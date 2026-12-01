# PLAN.md — `contextra-store` (Schwachstellen, Optimierung, Arbeitspakete)

> Stand 2026-11-30 · HEAD `a462065129a5` · Entscheidungen: `SPEC.md` §1 (`DEC-xx`) · Externe Grenze: `API.md` · Live-Status: `STATUS.md`.
> **Verifikationsgrenze:** Alle IST-Aussagen aus Quelltext-Lektüre. Keine Gate-Zeile wurde ausgeführt. Befehle setzen `export RUSTUP_TOOLCHAIN=stable` voraus (Toolchain-Pin 1.89 laut `CLAUDE.md` §3 in der Sandbox nicht erfüllbar). `[H]` = Hypothese, erst messen.
> Notation: `Create/Modify/Delete <Pfad>`; Pfade relativ `crates/contextra-store/`. „Matrix" = Feature-Matrix `DEC-17`.

## 1. Schwachstellen- & Optimierungsmatrix
Prioritäten: **P0** Blocker/Safety · **P1** Architektur/Korrektheit · **P2** Performance/Wartbarkeit. Spalte *WP* verweist auf §2.

| ID | Komponente | IST-Schwachstelle (Kategorie) | Maßnahme / Trade-off | Prio | WP |
|---|---|---|---|---|---|
| V-01 | `tests/chaos_task_massacre.rs` | Instabil im 10×-Lauf (Crash-Safety/Concurrency, nicht reproduziert; DEC-10) | Seed-fixierte Reproduktion, Ursache fixen oder belegen. Trade-off: Zeit vs. Risiko versteckter Race im Commit/Flush | **P0** | WP-03 |
| V-02 | `tests/failed_commit_seq_gap_restart.rs` | **Behoben (WP-2B Stufe 1):** auf `WalFaults::arm` migriert (DEC-09) + dichte WAL-Seqs (Lösung (b)); 4/4 Tests grün | Erledigt; `tests/chaos_task_massacre.rs` bleibt separat offen | **P0** | WP-03 |
| V-03 | `lsm/lock_order.rs` vs `lsm/mod.rs` | Zwei Normen; `flush`↔`commit` invertiert dokumentiert; 4 Locks fehlen; nicht erzwungen (Concurrency/Wartbarkeit) | Registry-SSoT + Test (+ Lockdep in WP-07). Trade-off: Test-Pflege vs. Drift-Schutz | P1 | WP-02, WP-07 |
| V-04 | `lsm/engine.rs`, `lsm/ops.rs` | Kein Closed-Zustand; Schreiben nach `close()` unbehindert; `close()`→`flush()` kann bei aktivem Purge still `Ok` ohne Flush liefern (Correctness/API) | `closed`-Flag + Purge-Wartelogik (DEC-21). Trade-off: zusätzliches Atomic-Load je Schreibaufruf (vernachlässigbar) | P1 | WP-04 |
| V-05 | `ops/write.rs`, `wal/*` | Irreversibler fsync-Fehler nur als `ContextraError::Storage(String)` (Fehlersemantik; Engine INV-E3 braucht typisierten „Ausgang unbekannt") | Typisierter Fehler (DEC-12), **BLOCKED** auf H-1 | P1 | WP-06 |
| V-06 | `lsm/config.rs` | `LsmConfig: Serialize` serialisiert Passphrase im Klartext (Security) | `skip_serializing` + redigiertes `Debug` (DEC-14) | P1 | WP-05 |
| V-07 | `Cargo.toml`, `capabilities.fragment.toml`, README, `lib.rs`-Doc | Drift: ungenutzte Deps `uuid`/`memmap2`; `contextra-sync` im Manifest ungenutzt; falsche Konsumentenliste/Magic/Feature-Aussagen (API-Kopplung/Wartbarkeit) | Bereinigung (DEC-02/05/13) | P1 | WP-01 |
| V-08 | `lib.rs`/`scanner/**` | `inspect` wirkungslos, Scanner im Standard-Build (Wartbarkeit/Angriffsfläche) | Gate (DEC-05) | P1 | WP-01 |
| V-09 | `util.rs`, `kv/mod.rs` | Totcode/Namensdublette (`RecordSealer`) (Wartbarkeit/API-Kopplung) | Löschen (DEC-06/07) | P2 | WP-01 |
| V-10 | `lsm/engine.rs` | `pub` Felder `snapshot_registry`, `ssi_validator`; ungated `next_seq_no_for_test` (API-Kopplung) | Accessor + Gate (DEC-08/20); Feld-Demotion nach H-3 | P1 | WP-04 |
| V-11 | Persistenzformate | Fixtures vorhanden für SST V1/V3 und Format-Compat-Tests, aber kein Golden-Set für **WAL V3 (`MFW3`)**, **Manifest `CMAN` v2/`MFMN`**, **SSTable V4** im Verzeichnis `tests/fixtures/` nachweisbar (Testlücke, vor Perf-Änderungen nötig) | Golden-Fixtures + Lese-Tests (DEC-04) | P1 | WP-08 |
| V-12 | `sync.rs` (Loom) | `.expect` trotz `deny(expect_used)` (Safety-Lint unter `cfg(loom)`) | Poison-tolerant (DEC-18) | P2 | WP-02 |
| V-13 | Loom | Nur `StoreGate` modelliert; Fence/Visibility-Atomics ungeprüft (Concurrency-Testlücke) | Modelle (DEC-16) | P2 | WP-09 |
| V-14 | `memtable.rs`, `sstable/reader.rs`, `reader_ext.rs`, `stream.rs` | `MemTable::iter()/iter_latest()` und `SstableReader::iter()` materialisieren Vec mit Klonen [H] (Allokation/Latenz, Speicherspitzen bei Scan/Compaction/Scanner) | Streaming/Callback-Varianten, Benchmark-Gate. Trade-off: API-Zusatz vs. Kopien | P2 | WP-10 |
| V-15 | Modulgraph | Zyklen `sstable→lsm`, `util→lsm`, `erasure→lsm` (Architektur) | Konstanten/Health auslagern + `layering_guard` (DEC-22) | P2 | WP-12 |
| V-16 | Lock-Disziplin | Ränge nicht zur Laufzeit geprüft (Concurrency) | Debug-Lockdep via `task_local` (DEC-01 b) | P2 | WP-07 |
| V-17 | Lints/Matrix | Vorbestehende `clippy -D warnings`-Fehler in `contextra-store` (laut alter `AGENTS.md`, nicht reproduziert); Feature-Matrix nie als Ganzes gefahren (Wartbarkeit) | Matrix real fahren, Schuld abbauen (DEC-17) | P2 | WP-11 |
| V-18 | Commit-Pfad | I/O unter `commit_mutex` serialisiert alle Commits (Latenz/Durchsatz, D-26) | **Keine Änderung** (DEC-11); Optimierung nur mit Benchmark + Modell. Messpunkt: `benches/lsm_commit_probe_bench.rs`, `lsm_concurrency_bench.rs` | — | — |
| V-19 | `close()` + Erasure | `flush()` still `Ok` bei aktivem Purge (Korrektheit) | in WP-04 gelöst | P1 | WP-04 |
| V-20 | Observer | 1 ms Standard-Latenz-Deadline; Timeout → Circuit-Breaker (Latenz/Verlust von Notifications) [H: Wirkung unter Last unbekannt] | Messen (`wal_bench`/Chaos), keine Änderung geplant | — | — |
| V-21 | Commit-/Scan-Pfad (Messung 01.12.2026, PR 1) | Gemessen auf validiertem ext4-Medium: fsync je Einzel-Commit = 1 (keine Dir-/Manifest-Syncs im Regelpfad); D-04-Fenster im Standardpfad inaktiv (`wal_flusher_window_micros: Some(0)`), Ursache 1 aus N-12 gilt für den Standardpfad nicht; fsync = 71 % der Commit-Zeit; `sequential_write` 1,26× redb, `mixed_workload` 1,68×, `range_scan` 3,15× (API-bedingt, H-4) | Gelöst für D-04 (Test `commit_flusher_window_single_writer`). Keine weitere Software-Optimierung belegt, die mehr als wenige Prozent bringt | P1 | WP-16 |

## 2. Disjunkte Arbeitspakete
**Disjunktheitsregel:** Zwei WPs dürfen parallel laufen (gleiche *Welle*) nur, wenn ihre `Modify/Create/Delete`-Mengen disjunkt sind. Gemeinsame Basisdateien (`Cargo.toml`, `src/lib.rs`, `capabilities.fragment.toml`, `README.md`, `src/util.rs`) gehören **ausschließlich** WP-01 (Welle 1). Sequentielle WPs dürfen Dateien früherer Wellen erneut ändern (Merge-Reihenfolge = DAG).

### 2.1 DAG und Wellen
```
W1: WP-01
W2: WP-02  WP-03  WP-04  WP-05  WP-08  WP-09      (alle hängen nur an WP-01)
W3: WP-06 (←WP-02,WP-03,WP-04, BLOCKED bis H-1)   WP-10 (←WP-08)
W4: WP-07 (←WP-02,WP-06)
W5: WP-12 (←WP-04,WP-07,WP-10)
W6: WP-11 (←alle)
```
Kanten: WP-02→{WP-06,WP-07}; WP-03→WP-06; WP-04→{WP-06,WP-12}; WP-06→WP-07; WP-07→WP-12; WP-08→WP-10; WP-10→WP-12; {WP-01..WP-10,WP-12}→WP-11. Azyklisch. Disjunktheit je Welle: siehe Dateitabelle §2.2.

### 2.2 Dateibesitz (Modify/Create/Delete)
| WP | Welle | Dateien |
|---|---|---|
| WP-01 | 1 | M `Cargo.toml`, M `capabilities.fragment.toml`, M `src/lib.rs`, M `README.md`, M `src/util.rs`, D `src/kv/mod.rs` (+Verzeichnis) |
| WP-02 | 2 | M `src/lsm/lock_order.rs`, M `src/lsm/mod.rs`, M `src/sync.rs`, C `tests/lock_order_registry.rs` |
| WP-03 | 2 | M `tests/failed_commit_seq_gap_restart.rs`, M `tests/chaos_task_massacre.rs`, M `src/wal/fault.rs` (nur falls API-Lücke) |
| WP-04 | 2 | M `src/lsm/engine.rs`, M `src/lsm/ops.rs`, C `tests/lsm_lifecycle_closed.rs` |
| WP-05 | 2 | M `src/lsm/config.rs`, M `tests/durability_mode_feature_gate.rs`, C `tests/lsm_config_secret.rs` |
| WP-08 | 2 | C `tests/fixtures/wal_v3_*.wal`, `manifest_cman_v2.bin`, `manifest_mfmn_legacy.bin`, `sst_v4_multi_block.sst`; C `tests/format_golden_wal_v3.rs`, `tests/format_golden_manifest.rs`, `tests/format_golden_sstable_v4.rs` |
| WP-09 | 2 | C `tests/loom_fence.rs`, C `tests/loom_visibility.rs`, M `src/loom_api.rs`; M `src/lib.rs` **nur** `#[cfg(loom)]`-Block (Merge nach WP-01; kein anderes W2-WP berührt `lib.rs`) |
| WP-06 | 3 | M `src/lsm/ops/write.rs`, M `src/lsm/group_commit.rs`, M `src/wal/flusher.rs`, M `src/wal/io.rs`, M `src/wal/mod.rs` (`PoisonCause`-Mapping), C `tests/durability_outcome_unknown.rs` |
| WP-10 | 3 | M `src/memtable.rs`, M `src/sstable/reader.rs`, M `src/sstable/reader_ext.rs`, M `src/sstable/stream.rs`, M `benches/memtable_bench.rs`, M `benches/sstable_bench.rs` |
| WP-07 | 4 | M `src/lsm/lock_order.rs` (Lockdep-Helfer), M `src/lsm/ops/write.rs`, M `src/lsm/ops/compaction.rs`, M `src/lsm/recovery.rs`, M `src/erasure/purge_lsm.rs`, M `src/erasure/mod.rs`, M `src/compaction/engine.rs`, M `src/wal/io.rs` |
| WP-12 | 5 | C `src/limits.rs`, C `src/health.rs`, M `src/lib.rs`, M `src/sstable/{builder,reader}.rs`, M `src/util.rs`, M `src/erasure/{mod,purge_lsm}.rs`, M `src/lsm/{engine,guard}.rs`, C `tests/layering_guard.rs` |
| WP-11 | 6 | alle Dateien, die `cargo clippy --all-targets -- -D warnings` meldet; M `STATUS.md`; keine Logikänderung |

### WP-01 — Basis: Struktur- & Doku-Wahrheit
1. **Ziel:** Manifest-/Root-Drift beseitigen, Totcode entfernen, Feature `inspect` real machen. **DEC:** 02, 05, 06, 07, 13 (+DEC-04 README-Korrektur).
2. **Scope:** *Modify* `Cargo.toml` (entferne `uuid`, `memmap2`; `[[test]]`-Einträge mit `required-features = ["inspect"]` für Tests, die `scanner`/`StoreInspector` nutzen, z. B. `determinism_injection_test`), `capabilities.fragment.toml` (`may_depend_on` auf `contextra-crypto, -mvcc, -ports, -sys, -types`), `src/lib.rs` (Moduldoc: Konsumenten = engine/db/bench; `#[cfg(all(not(loom), feature="inspect"))]` auf `pub mod scanner`; Entfernen `pub use util::{RecordAuthenticator,RecordSealer,SealedEnvelope}`), `src/util.rs` (Sealer-Traits/Envelope löschen, falls `rg` keine Nutzung in `src/` zeigt), `README.md` (Faktenabgleich: Deps, `CMAN` v2, Features, keine nicht existierenden Methoden; Verweis auf `API.md`/`SPEC.md`). *Delete* `src/kv/mod.rs`. **Out-of-Scope:** `capabilities.toml`/`docs/SPEC.md` (Handoff H-2), Logikänderungen.
3. **Depends on:** — · **Unblocks:** alle.
4. **Schritte:** (a) `rg -n "uuid|memmap2" src tests benches examples fuzz` ⇒ 0 Treffer außer Kommentaren bestätigen; entfernen. (b) `rg -n "RecordSealer|RecordAuthenticator|SealedEnvelope|crate::scanner|scanner::" .` ⇒ interne Nutzung prüfen. (c) Edge: `src/scanner/tests.rs` (`#[cfg(test)]`) kompiliert nur mit Feature ⇒ Gate auf Modulebene lässt Tests entfallen, keine Warnung wegen `deny(dead_code)`. (d) Edge: Fuzz-Crate (`fuzz/Cargo.toml`) prüfen, ob es `scanner`/Sealer nutzt. (e) README/`lib.rs`: Zahlen nicht hartkodieren (Testdateien per `ls tests | wc -l` angeben oder weglassen). (f) `STATUS.md`-Eintrag Ergebnis der Matrix (erste reale Ausführung, DEC-17).
5. **Gate:** `cargo check -p contextra-store --all-targets --locked`; dito je Matrix-Zeile (`--features inspect`, `fault-injection,test-hooks`, `legacy-wal-key`, `block-cache-v2`, `docid-128`, `memory-only-storage`); `cargo check --workspace --locked` (Engine/DB/Bench kompilieren); `cargo clippy -p contextra-store -- -D warnings` (Lib ohne Tests); `cargo machete`/`cargo udeps` falls vorhanden; `cargo nextest run -p contextra-store --locked` (Ergebnis ehrlich in `STATUS.md`).

### WP-02 — Lock-Registry als SSoT
1. **Ziel:** DEC-01 (a) + DEC-18. 2. **Scope:** *Modify* `src/lsm/lock_order.rs` (Ränge laut SPEC §4.1; neue Konstanten `RANK_PENDING_COMMIT_QUEUE=250`, `RANK_PENDING_SEALED_WALS=420`, `RANK_WAL_HANDLE=450`; `RANK_FLUSH_MUTEX=190`; `RANK_DOCUMENT_INTENT=990`; `pub const LOCK_ORDER: &[(&str, u32)]`), `src/lsm/mod.rs` (Moduldoc: Hierarchie-Prosa ersetzen durch Verweis auf `lock_order`; Konstanten/Reexports unverändert), `src/sync.rs` (Loom-`RwLock`-Adapter ohne `.expect`), *Create* `tests/lock_order_registry.rs`. **Out:** Code-Akquisitionsstellen (WP-07).
3. **Depends:** WP-01 · **Unblocks:** WP-06, WP-07.
4. **Schritte:** (a) Registry-Tabelle ↔ `LOCK_ORDER` ↔ SPEC §4.1 abgleichen (SPEC bei Abweichung zuerst korrigieren, `AGENTS.md` §3). (b) Test 1: jede `LOCK_ORDER`-Konstante eindeutig, streng monoton nach Rang-Reihenfolge der Doku. (c) Test 2: Textscan `src/**` auf `.lock().await`/`.read().await`/`.write().await`-Folgen **innerhalb einer Funktion** (grobe Heuristik) und Verifikation, dass nie ein höherer vor einem niedrigeren Rang erscheint; Whitelist für bekannte Scope-Blöcke dokumentieren. (d) Test 3: jedes Feld vom Typ `tokio::sync::{Mutex,RwLock}`/`parking_lot::RwLock`/`std::sync::Mutex` in `LsmStorage`, `Wal`, `Manifest`, `StoreErasureKernel` hat einen Eintrag (Scan der `struct`-Definitionen). (e) **Prüfpunkt [H]:** Akquisitionsreihenfolge `StoreErasureKernel::state` ↔ `flush_mutex` in `erasure/mod.rs` lesen; falls `flush→kernel`, Rang 150 anpassen und in `SPEC.md` §4.1 nachziehen. (f) Loom-Adapter: `unwrap_or_else(|e| e.into_inner())` auf `LockResult`.
5. **Gate:** `cargo test -p contextra-store --test lock_order_registry --locked`; `cargo clippy -p contextra-store --all-targets -- -D warnings` (nur betroffene Dateien neu fehlerfrei); `RUSTFLAGS="--cfg loom" cargo check -p contextra-store --tests`.

### WP-03 — Fault-Injection-Test reparieren, Flake klären (P0)
1. **Ziel:** DEC-09, DEC-10. 2. **Scope:** *Modify* `tests/failed_commit_seq_gap_restart.rs` (Ersatz `FAIL_APPEND_FOR_TX` → `storage.faults().arm(TxMatch::…, Action::…)`; `FaultGuard` hält Regel; Feature `fault-injection`), `tests/chaos_task_massacre.rs` (Reproduktions-Härtung: fester Seed, Iterationsschleife per Env `CHAOS_ITERS`), `src/wal/fault.rs` nur wenn `arm` die benötigte Fehlerart nicht abbildet. **Out:** Produktionsfixes außerhalb `wal/fault.rs` ⇒ als Folgepaket aufnehmen (neues WP, `PLAN.md` + `STATUS.md`).
3. **Depends:** WP-01 · **Unblocks:** WP-06.
4. **Schritte:** (a) `Action`/`TxMatch` in `wal/fault.rs` lesen; passende Kombination für „Append schlägt für TxId fehl". (b) Test: Commit 1 ok, Commit 2 (armiert) schlägt fehl, `drop(storage)`, Neustart; erwartet: Commit 1 sichtbar, Commit 2 nicht; `next_seq_no` ohne Lücken-Fehlverhalten (Erwartungswert aus Testtext übernehmen, nicht abschwächen). (c) Chaos-Test: 50× mit festem Seed, `--test-threads` 1 und Standard; bei Fehler Stack/Log sichern, Race lokalisieren (Kandidaten **[H]**: Intent-Cleanup nach Abbruch, Flush↔Purge-Fence, Observer-Timeout, Group-Commit-Queue-Abschluss). (d) Ergebnis in `STATUS.md` (Handoff-Notiz).
5. **Gate:** `cargo test -p contextra-store --features fault-injection,test-hooks --test failed_commit_seq_gap_restart --locked`; `for i in $(seq 50); do cargo test -p contextra-store --test chaos_task_massacre --locked || break; done`; `cargo test -p contextra-store --features fault-injection,inspect,legacy-wal-key,test-hooks --locked` kompiliert vollständig.

### WP-04 — `LsmStorage`-Oberfläche & Lifecycle
1. **Ziel:** DEC-03 (Teil), 08, 20, 21. 2. **Scope:** *Modify* `src/lsm/engine.rs` (Feld `closed: AtomicBool` über `crate::sync::atomic`; `fn snapshot_registry(&self)->&Arc<SnapshotRegistry>`; Gate `next_seq_no_for_test` → `#[cfg(any(test, feature="test-hooks"))]`; `ssi_validator`-Feld `pub(crate)`; `close()` idempotent + Purge-Wartelogik), `src/lsm/ops.rs` (Closed-Guard in `put/put_if_absent/put_batch/delete*/commit`), *Create* `tests/lsm_lifecycle_closed.rs`. **Out:** Engine-Migration auf Accessor (H-3), Änderungen in `lsm/ops/write.rs`.
3. **Depends:** WP-01 · **Unblocks:** WP-06, WP-12.
4. **Schritte:** (a) `rg -n "\.ssi_validator" ../ -g '*.rs'` ⇒ externe Nutzung ausschließen (Stand Audit: keine) bevor Demotion. (b) `closed` mit `Ordering::Release` setzen, `Acquire` prüfen; Fehler `ContextraError::Storage("storage closed")`. (c) `close()`: `closed.swap(true)`; bei `true` ⇒ `Ok(())`; sonst `wait_shutdown`, dann Flush-Schleife: `force_flush` wiederholen solange `FlushPurgeFence::is_purge_active()`, Abbruchgrenze über `Clock` (z. B. 30 s, Konstante), danach `Storage`-Fehler „flush postponed by active purge". (d) Edge: `close()` parallel zu laufendem `commit` ⇒ Commit mit `InFlightGuard` darf abschließen; Neustart-Test. (e) Edge: Lesen nach `close()` bleibt erlaubt.
5. **Gate:** `cargo test -p contextra-store --test lsm_lifecycle_closed --locked`; `cargo test -p contextra-store --locked`; `cargo check --workspace --locked`; Crash-Test (Repo-Regel 4, da `close`/Flush-Pfad): bestehende `crash_kill_durability` unverändert grün (30×).

### WP-05 — Config-Härtung
1. **Ziel:** DEC-14, DEC-19. 2. **Scope:** *Modify* `src/lsm/config.rs` (`#[serde(skip_serializing)]` auf `encryption_passphrase`; `impl Debug for LsmConfig` mit `"<redacted>"`; Entfernen `DurabilityMode::validate_against_features` samt `FeatureRing`-Import), `tests/durability_mode_feature_gate.rs` (migrieren auf `validate_durability`), *Create* `tests/lsm_config_secret.rs`. **Out:** Typwechsel der Passphrase.
3. **Depends:** WP-01 · **Unblocks:** WP-11.
4. **Schritte:** (a) `rg -n "validate_against_features" crates` ⇒ Store-Test + Fassaden-eigene Methode (`contextra/src/performance_profile.rs`, unabhängig) bestätigen. (b) Round-Trip-Test: `serde_json::to_string(&cfg)` enthält Passphrase nicht; `Deserialize` akzeptiert weiterhin (Feld `default`). (c) `format!("{cfg:?}")` enthält Passphrase nicht. (d) Doc-Kommentar: keine Zeroization-Garantie.
5. **Gate:** `cargo test -p contextra-store --test lsm_config_secret --test durability_mode_feature_gate --locked`; `cargo check --workspace --locked`.

### WP-06 — Typisierte Durability-Fehler (BLOCKED bis H-1)
1. **Ziel:** DEC-12. 2. **Scope:** *Modify* `src/lsm/ops/write.rs`, `src/lsm/group_commit.rs`, `src/wal/flusher.rs`, `src/wal/io.rs`, `src/wal/mod.rs`; *Create* `tests/durability_outcome_unknown.rs`. **Out:** Variante in `contextra-types` (H-1), Engine-Anpassung (INV-E3, Engine-Paket).
3. **Depends:** WP-02, WP-03, WP-04, **H-1** · **Unblocks:** WP-07.
4. **Schritte:** (a) Fehlerpfad im Commit: `wal.poison_cause()` ∈ {FsyncFailed,WriteFailed,TruncateFailed,HmacChainDiverged} ⇒ kein Truncate, Rückgabe der typisierten Variante; `None|TornWrite` ⇒ bisheriger Rollback. (b) Alle wartenden Gruppen-Commit-Follower erhalten dieselbe Variante. (c) Intent-Locks/HMAC-Rollback-Zustand konsistent halten (kein Teil-Apply). (d) Edge: zweiter Commit nach Poison ⇒ sofortiger Fehler ohne I/O. (e) Neustart: Replay entscheidet (RAM-Poison weg).
5. **Gate:** `cargo test -p contextra-store --features fault-injection,test-hooks --test durability_outcome_unknown --locked` (fsync-Fehler via `faults().fail_next_syncs(n, errno)`); `crash_kill_durability` 30×; `cargo check --workspace --locked`; Benchmark `wal_bench`, `lsm_commit_probe_bench` ohne Regression (`cargo bench -p contextra-store`, Baseline-Regel Repo-Regel 6).

### WP-07 — Lockdep-Adoption (Debug) 
1. **Ziel:** DEC-01 (b). 2. **Scope:** *Modify* `src/lsm/lock_order.rs` (`#[cfg(debug_assertions)] task_local! HELD: RefCell<Vec<u32>>`, `async fn lock_ranked/read_ranked/write_ranked(rank, &lock)` mit Rangprüfung `debug_assert!`; Release-Build: identische Signatur, `#[inline(always)]`, kein Overhead), Akquisitionsstellen in `src/lsm/ops/write.rs`, `src/lsm/ops/compaction.rs`, `src/lsm/recovery.rs`, `src/erasure/purge_lsm.rs`, `src/erasure/mod.rs`, `src/compaction/engine.rs`, `src/wal/io.rs` (nur Aufrufe umstellen, keine Logik).
3. **Depends:** WP-02, WP-06 · **Unblocks:** WP-12.
4. **Schritte:** (a) Pro Stelle Rang aus Registry. (b) `HELD` je Task: Spawned Tasks starten leer (korrekt, Guards sind task-lokal). (c) Edge: Guard-Drop in beliebiger Reihenfolge ⇒ Stack-Pop nach Wert, nicht LIFO-erzwingend. (d) Panics sind Debug-only und in Tests gewünscht; Produktionspfad bleibt panic-frei (Release). (e) Alle bestehenden Stress-/Chaos-Tests müssen ohne Rangverletzung laufen.
5. **Gate:** `cargo test -p contextra-store --locked` (Debug) vollständig; `cargo test -p contextra-store --features fault-injection,test-hooks --locked`; `cargo bench -p contextra-store --bench lsm_commit_probe_bench` (Release: ±Rauschen gegenüber Baseline); `cargo clippy --all-targets -- -D warnings` auf geänderten Dateien.

### WP-08 — Golden-Fixtures Persistenzformate
1. **Ziel:** DEC-04. 2. **Scope:** *Create* Fixtures + Tests laut §2.2. **Out:** Formatänderungen.
3. **Depends:** WP-01 · **Unblocks:** WP-10.
4. **Schritte:** (a) Vorhandenes prüfen: `tests/fixtures/{sst_v1_single_version.sst, sst_v3_multi_block.sst}`, `tests/sstable_format_v2_compat.rs`, `sstable_format_v3_to_v4_compat.rs`, `manifest_replace_rank_compat.rs` — Lücken gegen DEC-04 ableiten, nichts duplizieren. (b) Fixtures **deterministisch** erzeugen (ManualClock, feste Schlüssel, fester HMAC-Schlüssel) per einmaligem Generator-Test (`#[ignore]`, dokumentiert), Binärdateien einchecken; Prüfsummen (`blake3`) im Test festschreiben. (c) Lesetests: WAL V3 mit HMAC-Kette, V2-Lesen, Torn-Tail-Fixture (abgeschnittener Frame) ⇒ Open-Heal-Ergebnis; Manifest `CMAN` v2 + `MFMN`-Legacy ⇒ gleiche `reconstruct_valid_sstables`-Menge; SST V4 mit mehreren Blöcken + Bloom ⇒ `get_at`/`stream` identisch. (d) Edge: Bitflip je Region ⇒ definierter Fehler (kein Panic).
5. **Gate:** `cargo test -p contextra-store --test format_golden_wal_v3 --test format_golden_manifest --test format_golden_sstable_v4 --locked`; Fixtures per `git diff --stat` unverändert bei Re-Run.

### WP-09 — Loom-Erweiterung
1. **Ziel:** DEC-16. 2. **Scope:** laut §2.2. **Out:** Tokio-Commit-Pfad.
3. **Depends:** WP-01 · **Unblocks:** WP-11.
4. **Schritte:** (a) `#[cfg(loom)] #[path = "lsm/fence.rs"] mod fence_model;` neben `gate_model` (nur dieser Block in `lib.rs`). (b) `loom_api`: schmale Wrapper (`FenceModel`, `VisibilityModel`) über **Produktionscode**. (c) Modelle: `enter_flush`‖`enter_purge` ⇒ nie beide `true`; `publish_visibility` monoton unter 2 Publishern; Leser sieht nie Sichtbarkeit > publizierter Wert. (d) Orderings nicht ändern ohne Modellbeleg.
5. **Gate:** `RUSTFLAGS="--cfg loom" cargo test -p contextra-store --test loom_gate --test loom_fence --test loom_visibility --release --locked` (mit `LOOM_MAX_PREEMPTIONS` gemäß Repo-Praxis).

### WP-10 — Allokations-/Latenz-Optimierung (nach Messung)
1. **Ziel:** V-14. **DEC:** 04 (Format unverändert), 03. 2. **Scope:** laut §2.2. **Out:** Formate, Commit-Pfad.
3. **Depends:** WP-08 · **Unblocks:** WP-12.
4. **Schritte:** (a) **Zuerst messen** (`cargo bench -p contextra-store --bench memtable_bench --bench sstable_bench`; Speicherprofil falls verfügbar); Hypothese verwerfen, wenn kein Effekt. (b) Callback-/Iterator-Varianten (`for_each_latest`, `SstableStream`-Nutzung statt `iter()` in Scan/Compaction-Pfaden) zusätzlich anbieten, alte Methoden unverändert lassen (Tier B). (c) Nutzer von `iter()`/`iter_latest()` per `rg` listen und nur dort umstellen, wo Messung Gewinn zeigt. (d) Edge: Tombstone-Bit-Maskierung, Sortierinvarianten, `scan_*_into_matching` Semantik unverändert.
5. **Gate:** `cargo test -p contextra-store --locked`; `proptest`-Kampagnen (`tests/campaign_prop_lsm_ops.rs`), Differential `tests/differential/redb_operation_sequence.rs`, Golden-Tests WP-08; Bench-Vergleich vor/nach (Baseline-Update nur mit dokumentierter Verbesserung); Fuzz `fuzz_memtable_concurrent` Smoke-Lauf.

### WP-12 — Schichtung & Zyklenabbau
1. **Ziel:** DEC-22. 2. **Scope:** laut §2.2. **Out:** Crate-Split.
3. **Depends:** WP-04, WP-07, WP-10 · **Unblocks:** WP-11.
4. **Schritte:** (a) `rg -n "crate::lsm" src/sstable src/util.rs src/erasure` ⇒ exakte Symbole. (b) `limits.rs`: `MAX_KEY_SIZE`, `MAX_VALUE_SIZE` (Re-Export in `lsm/mod.rs` bleibt ⇒ API.md §3.1-Konstanten stabil). (c) `health.rs`: `StorageHealth` (Re-Export `lsm::StorageHealth`, `lsm::engine::StorageHealth` bleiben als `pub use`). (d) `LsmState`-Zugriff der Erasure-Purge über `StoreDeps`-Feld statt Typ-Import. (e) `DirLock`/`DurabilityMode`-Kante lösen. (f) `layering_guard.rs`: Matrix SPEC §2.1, Tests-Module ausgenommen. (g) Prüfen/entscheiden `erasure→compaction`-Kante (SPEC §2.1 „IST-Kante prüfen").
5. **Gate:** `cargo check -p contextra-store --all-targets --locked` (Matrix); `cargo test -p contextra-store --test layering_guard --locked`; `cargo check --workspace --locked`; öffentliche Pfade unverändert (`cargo public-api`/`rg`-Diff auf `API.md` §3).

### WP-11 — Lint-Schuld & Matrix-Abschluss
1. **Ziel:** DEC-17. 2. **Scope:** laut §2.2. **Out:** Logik.
3. **Depends:** alle · **Unblocks:** —.
4. **Schritte:** (a) `cargo clippy -p contextra-store --all-targets -- -D warnings` je Matrix-Zeile; Fehler in `contextra-crypto`/`contextra-testkit` (laut alter `AGENTS.md`) ⇒ Handoff an jeweilige Crates, nicht hier beheben. (b) Pro Fehler minimale Korrektur, keine Unterdrückung ohne Begründung (`#[allow]` nur mit Kommentar). (c) `STATUS.md`: Matrix-Ergebnis tabellarisch. (d) `API.md`/`SPEC.md` Verifikationsstatus von „nicht ausgeführt" auf realen Stand setzen.
5. **Gate:** Matrix grün oder jeder Rest als benannter Blocker in `STATUS.md`; `cargo nextest run -p contextra-store --locked` + `--features fault-injection,test-hooks`.

## 3. Empfohlene Startreihenfolge
1. **WP-03** (P0, unabhängig im Ergebnis; kann parallel zu WP-01 *gelesen/diagnostiziert* werden, Merge nach WP-01). 2. **WP-01** (Basis; entsperrt Wellen). 3. Welle 2 parallel: WP-02, WP-04, WP-05, WP-08 (WP-09 optional). 4. H-1 anstoßen → WP-06. 5. WP-10 nach WP-08. 6. WP-07, WP-12, WP-11.

## 4. Externe Handoffs (außerhalb `crates/contextra-store`)
| ID | Ziel-Crate/Datei | Inhalt | Blockiert |
|---|---|---|---|
| H-1 | `contextra-types` (`ContextraError`) | Variante bzw. Typ für „Durability-Ausgang unbekannt" (Name wie Engine-Spec: `DurabilityOutcomeUnknown`) | WP-06 |
| H-2 | `capabilities.toml`, `docs/SPEC.md` §3.1 + Anhang A | `contextra-sync` aus `crates.contextra-store.may_depend_on` entfernen (Erratum); README/Store-Impl-Spec-Verweise | nichts (nur Konsistenz) |
| H-3 | `contextra-engine` (`src/erasure/mod.rs:121`) | `storage.snapshot_registry` → `storage.snapshot_registry()` | spätere Feld-Demotion |
| H-4 | `contextra-ports` (`StorageEngine::scan`) | Rückgabetyp `Vec<(Vec<u8>, Vec<u8>)>` erzwingt zwei Kopien je Eintrag (ca. 1000 von 1090 Allokationsblöcken je 500-Eintrag-Scan, Messung DHAT). Ziel: Ausgabe als `Bytes` oder Callback/Iterator | Range-Scan unter 3× redb (WP-16) |
| H-5 | `contextra-ports` (`StorageEngine::commit`/`put`) | `BoxFuture` in der Trait-Signatur (`src/storage.rs:97,158`) erzwingt eine Box-Allokation je Aufruf (ca. 2,2 KB je Commit, DHAT). Niedrige Priorität, Wirkung auf Zeit nicht gemessen | nichts Kritisches |
