# TASKS.md — contextra-store (Ring 1 / Klasse B / `#![forbid(unsafe_code)]`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` (Befunde `B-05`, `B-06`, `D-01`–`D-06`, `D-09`, `G-01`–`G-03`, `M-02`) · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`
> **Normen:** `docs/SPEC.md` §4 (`R-1`, `R-4`, `R-5`, `R-9`), §5, §6, §9 · `docs/ENTSCHEIDUNGEN.md` `D-26`, `D-31`, `D-34` Rev. 6 · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 (`WP-xx`)
> **Leseweg:** `AGENTS.md` → `STATUS.md` → `TASKS.md` → `PLAN.md` (nur das zugewiesene `WP`) → gezielt `src/`.
>
> **Pflegeregeln:** (1) Genau **ein** Paket je Zyklus, Datei-Scope strikt einhalten. (2) Nach grünem Gate das Paket entfernen, Einzeiler in `PROGRESS.log`, `PLAN.md`/`STATUS.md` synchron halten. (3) Neue Befunde zuerst hier erfassen. (4) Rot-vor-Grün: jeder Fix beginnt mit einem reproduzierenden Test.

---

## §1 Verifizierter Ist-Stand (HEAD `ffd75a6b0`)

| Befund | Status am HEAD | Beleg |
| --- | --- | --- |
| `D-02` (Test `commit_tests` invertiert) | **ERLEDIGT:** Test heißt `test_group_commit_leader_holds_commit_mutex_during_disk_io_d26` und asserted `try_lock().is_err()` konsistent zu `D-26`. Offen bleibt nur `LeaderCancelGuard::drop` mit `try_lock()` | `src/lsm/tests/commit_tests.rs:391-440`, `src/lsm/ops/write.rs:738-780` |
| `D-03` Flusher | **OFFEN** | `src/wal/flusher.rs:396-403` (`has_more_in_flight` ⇒ `true` bei `guards_len == 0`), `try_recv`-Drain doppelt |
| `D-04` typisierte Poison-Fehler | **OFFEN** (`ContextraError::Poisoned`/`DurabilityOutcomeUnknown` fehlen in `types`) | `contextra-types/src/error.rs` |
| `B-05` ASan/TSan-Compile | **OFFEN** (Test-Hooks nicht gegated) | `legacy-wal-key`/`test-hooks` in `Cargo.toml:18,24,72` |
| Clippy (`-D warnings`) | **ERLEDIGT (`WP-G1`):** 0 Befunde in allen Feature-Kombinationen | `cargo clippy -p contextra-store --no-deps --all-targets --locked -- -D warnings` |
| `G-02` Panic-Fläche | **OFFEN:** 1 256 Stellen (489 `unwrap`, 753 `expect`, 14 `panic!`) im Nicht-Test-Code | `logs/037_panic_flaeche.log` |
| `D-05` Scan-Allokationen | **OFFEN:** `range_scan` 3,83× `redb` | `ports/src/storage.rs:242` (`Vec<(Vec<u8>, Vec<u8>)>`) |
| Erasure-Kern | **BLEIBT** (SPEC §5/`E-34` > Inventar-Text): `store/src/erasure/{filter,gate,journal,mod,pending,purge_lsm}.rs` ist der schlanke G1/G3-Kern; `ledger.rs`/`fence.rs`/`scanner/` sind bereits entfernt | `docs/SPEC.md` §5 Abs. 2, `src/erasure/` |

---

## §2 Offene Arbeitspakete

- [x] **`WP-G1` (`F1.1`) + `WP-G1b` (I/O-Seam) — Gate grün**
  - Clippy `-D warnings` = 0 (`--all-targets`, Features: default · `fault-injection,test-hooks` · `legacy-wal-key,test-hooks` · `memory-only-storage,encryption-at-rest,docid-128` · Vollkombination); `fmt` = 0; Deps `lru`/`quick_cache`/`uuid`/`memmap2`/`block-cache-v2` entfernt (`DEC-45`, `DEC-26`).
  - `io_seam/real_fs.rs`, `temp_path_for` (`.{ziel}.{pid}.{c}.tmp`), streamendes `copy_durable` (64 KiB, Temp-Bereinigung), Recovery räumt Alt-Temp-Schema; Tests `tests/core/io_seam_temp_names.rs` (inkl. `FaultVfs` fsync/write vor `rename`).
  - **Rest/Folgebefunde:** Temp-Namen `sstable/builder.rs` (`{name}.tmp.{pid}`), `wal/hmac.rs`, `manifest/rollover.rs` noch nicht auf `temp_path_for` (→ `WP-W1`); `wal/mod.rs` `secure_fs` (`tokio::fs`, → `WP-W1`); `test_wal_try_append_backpressure_when_queue_full` unter Volllast flaky (isoliert 3/3 grün, → `WP-T2`).

- [x] **`WP-E0` (`F1.2`) — Löschkern gehärtet — Gate grün**
  - (1) `K-51` erledigt (`test_k51_store_scanner_distinguishes_two_docs_in_same_tenant`), (2) Journal lazy + 64 KiB, (3) `expected_layers` = Store-Layer ∪ `plan.expected_layers`, (4) `test_tdel_1` grün (10/10, 60–90 ms; Ursache `K-011`: Tenant-Präfix-Scanner zählte Geschwisterdokument als Rest), (5) `tests/core/erasure_crash_phases.rs` (7 Crash-Punkte) — fand Live/Replay-Divergenz nach `Sealed` (`complete()` → `InvalidTransition`), behoben (`DEC-46`). Feature `inspect` entfernt.
  - **Folgebefunde:** (a) Journal-`TempFile` notiert `{sst}.erase.tmp`, `SstableBuilder` schreibt aber `{final}.tmp.{pid}` ⇒ Journal-gestützte Temp-Bereinigung greift nie (Recovery-Alt-Schema-Bereinigung fängt es ab) — vereinheitlichen mit `WP-W1`/Builder-Temp-Migration. (b) Verwaiste Ersatz-SSTable nach Crash zwischen `rename` und Manifest-`Replace` folgt `RecoveryPolicy` (`Adopt`/`Quarantine`); enthält keine Opferdaten, sollte aber per Journal als Erase-Rest erkannt und gelöscht werden. (c) `Sealed` ohne `purged`-Bit bleibt nach Neustart fail-closed (kein `complete()`), da `layer_remaining` nicht persistiert ist (Formatänderung nötig, Regel 3). (d) Power-Loss-Modell (`CrashVfs`) erst nach vollständiger `Vfs`-Migration von WAL/SSTable (`WP-W1`).

- [ ] **`WP-L1` (`F1.3`/`F1.4`) — `contextra_sys::DirLock`, `Poisoned`-Typisierung, fail-closed `close()`**
  - **Findings:** `D-04`, `D-07`, `D-01` (Lauf-2-OOM) · **Depends on:** `contextra-sys` `WP-02`, `contextra-types` `WP-03`
  - **Scope:** `src/util.rs` (lokaler `DirLock` `:81` → entfernen, `contextra_sys::DirLock` nutzen), `src/wal/{flusher,mod,file}.rs`, `src/lsm/**` (Open/Close)
  - **Spezifikation:**
    1. `PoisonCause` wird **nicht** mehr in `ContextraError::Storage(String)` serialisiert; Abbildung `PoisonCause → ContextraError::Poisoned{cause}` bzw. `DurabilityOutcomeUnknown` (fsync-Fehler nach Write; Ergebnis ungewiss). Aufrufer können per `matches!` unterscheiden; Test je Cause.
    2. Nach fehlgeschlagenem `fsync` bleibt der Handle irreversibel poisoned (`R-4`); `close()` meldet fail-closed.
    3. **OOM-Fix `differential_redb_under_memory_pressure_large_values`:** pro Proptest-Case eigenes `TempDir` (nie geteiltes Datenverzeichnis); DirLock-Kollision liefert einen typisierten `Err` (heute `Storage("Datenverzeichnis bereits in Benutzung")`, `src/util.rs:100`; mit `contextra-sys` `WP-02` eigene Variante) und **keinen** Panic mit `{:?}` des Eingabe-`Vec<u8>`; Proptest-Eingaben in Newtype mit gekürztem `Debug` (≤ 256 B) kapseln; `ProptestConfig { max_shrink_iters }` begrenzen; Test läuft unter `ulimit -v`-Wächter im Runner.
  - **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest`; `stress__store` Lauf 2 ohne RSS > 2 GiB.
  - **Stand 2026-12-02:** Lebensdauer-Teil umgesetzt (`DEC-47`: Lock-Anteile inkl. WAL-Rotation, `dir_lock_wait`, idempotentes fail-closed `close()`, Schreibsperre, Proptest-`Debug`/Shrink-Grenzen). **Blockiert/offen:** Spezifikation 1 (typisierte `Poisoned`/`DurabilityOutcomeUnknown`/`AlreadyLocked`, `contextra_sys::DirLock`) bis types `WP-03` + sys `WP-02`; `stress__store` Lauf 2 (RSS) nicht gemessen.
  - **Folgebefund (`WP-T2`):** `differential_lsm_vs_redb` (500 Fälle, ~2,4 s/Fall), `prop_model_based_lsm_simulation`, `differential_redb_under_memory_pressure_large_values` überschreiten das 180-s-Timeout; mit 10 Fällen besteht der erste.
  - **Stand 2026-12-03:** Spezifikation 1+2 umgesetzt: `contextra_sys::DirLock` (`.dirlock`, zusätzlich Alt-Datei `LOCK`), `ContextraError::{Poisoned, DurabilityOutcomeUnknown, AlreadyLocked}` bis zu den Followern (`src/wal/error.rs`, Tests `tests/fault/durability_outcome_typed.rs`). Je-Cause-Test der Typabbildung: `wal::error::tests::every_poison_cause_stays_typed` (End-to-End nur `FsyncFailed`/`WriteFailed`). **Offen:** `stress__store` Lauf 2 (RSS) nicht gemessen.

- [x] **`WP-F1` (`F1.4`) — Golden-Fixtures — Gate grün** *(2026-12-03: `tests/fixtures/golden/`, `tests/core/format_golden_compat.rs` für `MFW2`, `MFW3` (Klartext/verschlüsselt), `MFMN` v1, `CMAN` v2, `MFSX` V4, `MFST` (von Hand gebaut). `MFW4`-Fixture folgt mit `WP-W1`.)*

- [ ] **`WP-W1` (`F1.4`) — WAL v4 (`MFW4`), `DurabilityMode`, Flusher-Drain, `Bytes`-Write-Pfad**
  - **Findings:** `D-03`, `D-06`, `D-05` (Teil), `G-02` · **Depends on:** `WP-L1`, `contextra-types` `WP-04`
  - **Scope:** `src/wal/**`, `src/lsm/ops/write.rs`, `src/lsm/group_commit.rs`, `tests/fixtures/wal_*`
  - **Spezifikation:**
    1. `WAL_V4_HEADER` (`MFW4`): unverschlüsselt, CRC-32 IEEE je Eintrag (−64 B vs. `MFW3`); `MFW3` bleibt bei Encryption; Replay `MFW2`/`MFW3`/`MFW4`. **Migrationsnachweis (Regel 3):** Golden-Fixtures je Version + Abwärtskompatibilitätstest + Crash-Test (Torn Write im Header/Tail).
    2. `DurabilityMode::{Synced, Buffered, MemoryOnly}` (kanonisch aus `contextra-types`); `Buffered`/`MemoryOnly` dürfen **nie** `Synced`-Zusagen geben (Test).
    3. `.wal_integrity_key`: Rechte `0600` erzwingen (Prüfung beim Öffnen, Fehler bei Abweichung), Schlüssel als `Zeroizing<[u8; 32]>`, `KeyManager` einziger Standardpfad; `legacy-wal-key` nur hinter Feature.
    4. **`flusher.rs`:** (a) `has_more_in_flight`: Semantik explizit — `guards_len == 0` ⇒ klassischer Low-Level-Pfad **darf** das Fenster nutzen, muss aber dokumentiert und per Test (`batch_window_micros > 0`, direkte `Append`s) abgesichert sein; kein stilles Dauer-`true`. (b) Doppelten `try_recv`-Drain (`:368-388`, `:421-441`) in **einen** Helper `drain_ready(&mut rx, &mut batch, cap)` extrahieren. (c) Poison-Drain: `Append` → `Err(Poisoned)`; `Truncate`/`Scan`/`Rewrite` werden **beantwortet** (typisierter Fehler bzw. bei read-only `Scan` regulär), nie verworfen — kein `oneshot`-Sender darf ohne Antwort gedroppt werden (Test mit Zähler).
    5. `write.rs:~927`: `all_wal_entries` nur klonen, wenn `has_observers()`; Observer-Pfad `Arc<[WalEntry]>`/`Bytes` statt Deep-Clone.
  - **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest`; Golden-/Crash-Tests grün.

- [x] **`WP-M2` (`F1.4`) — `MemTable` 64-Bit-Hash-Sharding + 16-Wege-Merge — umgesetzt**
  - **Findings:** `D-01` (Skalierung) · **Depends on:** `WP-W1`
  - **Scope:** `src/memtable.rs`, `src/kv/**`, `tests/memtable_*`
  - **Spezifikation:** 16 Shards (Index = `hash64(key) & 15`, deterministischer fester Hasher, **kein** `RandomState`); Range-/Prefix-Scan = 16-Wege-`BinaryHeap`-Merge über Shard-Iteratoren in synchronen 256-Key-Batches; **kein** Guard über `.await`; Snapshot-Sichtbarkeit unverändert (`seq`-gefiltert). Differential-Test gegen Ein-Shard-Referenz (Proptest, deterministische Seeds).
  - **Gate:** `./scripts/verify.sh -p contextra-store --nextest`; Bench `memtable_*` ohne Regression > 5 %.
  - **Stand 2026-12-02 (`DEC-48`):** XXH3-64-Sharding, Merge, `next_batch`; Tests `memtable_shard_*` grün. Abhängigkeit auf `WP-W1` nicht benötigt (`PLAN.md` §4.2). `verify.sh` nicht Exit 0 (vorbestehende rote Tests, `WP-T2`). **Offen:** Bench-Gate auf ruhiger Maschine (Streuung > 5 %, Ergebnis nicht aussagekräftig); `memtable_bench`-Label `new_full_key_blake3_sharding` veraltet (→ `WP-P1`). `cargo doc -D warnings` scheitert vorbestehend an Intra-Doc-Links in `erasure/` (→ `WP-A1`).

  - **Stand 2026-12-03 (`MFW4`):** 1 umgesetzt (`wal/v4.rs`, Fixture `wal_v4.bin`, Gap-Regel `D-56`, Tests `wal_v4_format_and_modes`); 2 umgesetzt (`contextra_types::DurabilityMode`); Flusher: typisierter Poison-Drain, Ausnahme `guards == 0` entfernt (Tests `window_and_drain_tests`); Passphrase nicht serialisiert; Observer-Klon nur bei Observern. **Offen:** `Bytes` in `WalOp`/`TxBuffer` (253 Stellen), `Zeroizing`-Integritätsschlüssel, `MemoryOnly` legt die WAL-Datei noch an, `wal_bench`-Messung, `crash_kill_durability` 30×.

- [ ] **`WP-T2` (`F1.4`) — Cancel-Safety & Test-Härtung (19 FAIL + 6 TIMEOUT)**
  - **Findings:** `D-01`, `D-02` (Rest), `D-03` · **Depends on:** `WP-W1`
  - **Scope:** `src/lsm/ops/write.rs:738-780`, `src/lsm/tests/**`, `tests/**`
  - **Spezifikation:**
    1. `LeaderCancelGuard::drop`: `try_lock()` auf `pending_commit_queue` darf nicht still scheitern → Queue auf `parking_lot::Mutex` (`RANK 250`, synchron in `drop` zulässig, kurze Kritische Region, kein `.await`); `D-26` Zweitfreigabe `CommitOrderGate` + `ssi.forget_range` umsetzen oder per Erratum zurückstellen.
    2. Rote Tests einzeln triagieren — pro Test Ursache **vor** Fix in `KNOWLEDGE.md` (Race/Sleep/Latch/echter Bug): `test_system_pressure_wal_queue_backpressure_transition`, `test_blocking_util_increases_under_pool_load`, `test_commit_cancel_safety_future_dropped_leaves_chain_or_state_corrupt`, `compaction_output_names_survive_restart`, `test_orphan_transaction_isolation_and_no_leak_on_reuse`, `test_follower_timeout_chain_integrity`, `test_group_commit_latency_benchmark_zero_wait`, `test_sleeping_observer_does_not_delay_commits`, `test_temp_file_naming_collision_retry`, `test_out_of_order_append_hmac_chain_ordering`, `test_observer_fail_open_timeout_and_latency_unaffected`, `proof_concurrent_flush_and_truncate_no_panic`, `test_group_commit_fault_injection_all_participants_fail`, `test_group_commit_mid_batch_fsync_failure_atomicity`, `test_group_commit_follower_timeout_and_queue_recovery`, `test_group_commit_follower_timeout_preserves_other_followers`, `test_concurrent_commit_during_wal_rollback_preserves_hmac_chain`, `test_chaos_dropped_write_error_propagation_and_recovery`, `test_chaos_power_cut_sigkill_recovery`. Zeitabhängige Assertions → `tokio::time::pause`/Latches/`Clock`-Port statt `sleep`; Wanduhr-Latenz-Asserts → Benchmark.
    3. 6 TIMEOUTs (180 s, u. a. `test_compaction_stress…`, `test_sstable_bitflip_all_byte_positions`): Bit-Positionen **striden** (jede 8./64. Position + Randbytes) oder parametrisieren; Volllauf nur hinter einem neuen Opt-in-Feature/`#[ignore]` im Nightly-Deep-Check.
    4. `io_seam`-Test-Dateien ≤ 20 (`R-9`), Test-Binaries ≤ 8 (`autotests = false`).
  - **Selbst-Review 2026-12-03** (auf Nutzeranweisung statt frischer Sitzung; **keine unabhängige Gegenzeichnung**): zwei Befunde behoben (`rollback_to_tx` und `close()` bei leerer MemTable ignorierten die Vormerkung; 6/6 Abbruch-Tests grün). Weiter offen: Abbruch-Tests für Erasure-Tausch und Follower.
  - **Gate:** `stress__store` **3× Nextest**, 0 FAIL, 0 TIMEOUT.
  - **Stand 2026-12-02 (`DEC-49`, Teilumfang):** Punkt 1 umgesetzt (`parking_lot`, `forget_from` jetzt unter `commit_mutex`; `forget_range` damit für diesen Pfad nicht nötig). Behoben: WAL nach abgebrochenem Commit nicht mehr abspielbar (`tests/fault/commit_cancel_after_handoff.rs`); `crash_kill_durability` und `compaction_sst_name_restart` prüften nichts (`--exact`-Filter ohne Treffer). **Offen rot** (alle auch ohne die Änderung): `follower_timeout_chain`, `wal_backpressure::…blocks_until…`, `observer_fail_open…`, `chaos_dropped_write`, `orphan_transaction_isolation`, `wal_legacy_key_migration_store` (2), `wal_hmac_chain_ordering`, `wal_hmac_rollback_race`, `group_commit_fault_injection`, `mid_batch_fsync`, `group_commit_timeout` (2); 6 TIMEOUTs. Lastabhängig: `blocking_util`, `blocking_pool_load`, `observer_determinism`. **Offen:** Abbruch-Test für den Erasure-Tausch und für Follower; `MemoryOnly`-`.await` nach Commit-Flag (`WP-W1`); Commit-Latenz nach Lock-Verschiebung nicht gemessen.
  - **Stand 2026-12-03 (`WP-T2`):** `verify.sh -p contextra-store --fault --nextest` Exit 0; `--features fault-injection,test-hooks` 3× 604/604, mit `legacy-wal-key` 628/628, 0 TIMEOUT. Neuer Hook `hold_group_commit_linger`/`queued_followers`. Fallzahlen: `PROPTEST_CASES`, Tiefenlauf `CONTEXTRA_DEEP_TESTS=1` (noch in keinem Nightly-Job verdrahtet). **Offen:** Abbruch-Tests für Erasure-Tausch und Follower; `D-26` Zweitfreigabe; Befund: Abbruch der Leader-Task lässt alle Follower des Batches mit `Leader cancelled group commit` scheitern (Design `S-03`, kein Retry).
  - **`WP-W1` begonnen (2026-12-03):** erledigt sind 4(a) dokumentiert, 4(b) Drain-Helfer, 4(c) Poison-Drain, Rechteprüfung `.wal_integrity_key` (Teil von 3). Offen: 1 (`MFW4`, Golden-Fixtures), 2 (`DurabilityMode` aus `types`, fehlt dort), 3 (`Zeroizing`), gezielter Test für 4(a), 5.
  - **Stand 2026-12-03 (Abbruch-Tests):** Erasure-Tausch, WAL-Schnitt, Manifest-Append und Rollover abbruchsicher (rot-vor-grün: `erasure_crash_phases::cancelled_purge_*`, `manifest::rollover::cancel_tests`); Follower-Abbruch ohne Befund (`tests/fault/group_commit_follower_cancel.rs`). `D-26` Zweitfreigabe entfällt: laut `docs/ENTSCHEIDUNGEN.md` `D-26` abgeschlossen, kein `CommitOrderGate` ohne Engpassnachweis. Nextest ohne den unten genannten Proptest: 626/626 und mit `legacy-wal-key` 648/648; `verify.sh` **nicht** Exit 0.
  - **Folgebefunde geklärt (2026-12-03):** (a) Proptest: Modellfehler — Retention verwirft ungepinnte Historie; Modell pinnt jetzt Seq 0 (3000 Fälle grün). (b) `flush` (Rotation und Commit) und Kompaktierung abbruchsicher, vorher drei rote Tests (zwei mit Datenverlust). (c) Widerlegt: Open entfernt laut Manifest tote SSTables (`crash_between_swap_commit_and_pending_entry_leaves_no_orphan`). Gate: `verify.sh -p contextra-store --fault --nextest` Exit 0; `fault-injection,test-hooks` 3× 631/631, mit `legacy-wal-key` 653/653.
  - **Manifest-Randfälle (2026-12-03):** Echt: Bei `fsync`-Fehler im Manifest-Append löschten Kompaktierung (bestätigte Daten nach Reopen verloren) und `flush` die eingetragene Ausgabedatei; fix `OutputGuard::commit_via` (rot-vor-grün: `erasure_crash_phases::failed_manifest_sync_*`). Widerlegt (per Code): Rollover verwirft den Tot-Nachweis nicht, der Snapshot-Frame führt `dead` mit. Gate Exit 0 (551/551).
  - **Rollback & Open (2026-12-03):** Rollback verlor bei < 8 überlebenden Einträgen bestätigte Daten, machte den Store nach `flush` unöffenbar (veralteter `WalCheckpoint`) und löschte vor dem Manifest-Commit. Jetzt: Checkpoint vor dem WAL-Schnitt, immer neue SSTable, ein Manifest-Batch, dann Löschen. Open scheitert mit `MissingSstable` (Ausnahme: offener Rollback-Intent). Zwei Alt-Tests schrieben das alte Verhalten fest und wurden angepasst. Gate Exit 0 (556/556).
  - **Durable Pins (2026-12-03, Nutzerentscheidung):** `PINS` (atomar, CRC, Golden-Fixture `pins_v1.bin`), Laden vor dem Start-Flush; `contextra-checkpoint` darf nicht neu pinnen. Last-Flake `test_slow_observer_deregistered_fail_open` (1-ms-Limit) behoben. Gate Exit 0 (562/562).
  - **Offen:** (d) und (e) oben; Rollback ist nicht abbruchsicher (im laufenden Prozess fehlen dann ausgehängte SSTables bis zum Neustart); andere Crates nicht gegen `MissingSstable` geprüft; Fehler im Rollover nach durablem Append ohne eigenen Test.
  - **Stand 2026-12-03 (Rollback fail-closed):** Nicht vollendeter Rollback sperrt die Instanz (rot-vor-grün: `rollback_fail_closed`). **Offen:** Stress 3× nach `MFW4`, eigener Test für Rollover nach durablem Append.

- [ ] **`WP-X1` (`F1.4`) — Loom, Sanitizer & Miri**
  - **Findings:** `B-05`, `B-06` (store-Teil), `D-09`, `G-04` · **Depends on:** `contextra-mvcc` `WP-02`
  - **Scope:** `Cargo.toml`, `src/loom_api.rs`, `src/sync.rs`, `src/wal/tests/**`, `src/compaction/tests/**`, `tests/**`
  - **Spezifikation:**
    1. `B-05`: Tests, die `legacy_integrity_key_for_test`/`allow_legacy_fallback_for_test` nutzen, mit `#[cfg(all(feature = "legacy-wal-key", feature = "test-hooks"))]` gaten; ASan/TSan-Runner übergeben `--features test-hooks` nur dort, wo nötig.
    2. `B-06`: `loom__store` kompiliert erst, wenn `contextra-mvcc` unter `--cfg loom` baut (`E0658`, `arbitrary_self_types`) — Abhängigkeit zu `contextra-mvcc` `WP-02`; danach echte Loom-Modelle für Commit-Queue/Flusher-Handoff über `contextra-sync`.
    3. `D-09`: `compaction::tests::advanced::test_chain_linkage_tier_grouping` unter Miri mit `#[cfg_attr(miri, ignore = "requires OS fsync")]` **oder** In-Memory-VFS (`contextra-testkit`); alle übrigen Tests laufen unter Miri `sb`+`tb`.
  - **Gate:** `san__asan__store`, `san__tsan__store`, `miri__store__{sb,tb}`, `loom__store` = 0 failed.
  - **Stand 2026-12-04:** Teil aus `PLAN.md` `WP-X1` umgesetzt: Ränge `100..960` mit Debug-Prüfer (`lsm/lock_order.rs`, `OrderedMutex`/`OrderedRwLock`/`ranked`), `last_hmac`/`intent_locks` auf `parking_lot`, `src/sync.rs` durch `contextra_sync` ersetzt, Loom-Schalter `cfg(contextra_loom)` (`loom_gate` 2/2). **Offen:** Spezifikation 1–3 oben (`B-05`, Loom-Modelle für Commit-Queue/Flusher, `D-09`) und die Gates ASan/TSan/Miri. Mit `legacy-wal-key,encryption-at-rest` zwei vorbestehend rote Tests: `hmac_tests::test_hmac_chain_intact_after_append_failure` (erwartet, dass `prepare_batch` die Kette nicht fortschreibt) und `replay_tests::test_split_brain_legacy_fallback_chain_continuity` (Schlüsseldatei 664 statt 600).

- [x] **`WP-P0` (`F1.4`) — Panic-Ratchet (`G-02`)** *(2026-12-03: `.panic-baseline.json` + `verify.sh` Gate 3b, `--fail-on-prod` Exit 0. Grenzen des Analyzers: zählt kein Slice-Indexing und behandelt alles ab dem ersten `#[cfg(test)]` einer Datei als Test; Indexing deckt Clippy ab.)*
  - **Findings:** `G-02` · **Depends on:** `WP-G1`
  - **Spezifikation:** Produktionscode (`#[cfg(not(test))]`) auf 0 `unwrap`/`expect`/`panic!`/`[]`; `.panic-baseline.json`-Ratchet **neu anlegen** (existiert noch nicht; Erzeugung aus `tools/zero_panic_analyzer.py --json`, Vergleich in `verify.sh`/CI) — Zahl darf nur sinken; Test-only-Hilfen über `cfg(test)`/`test-hooks` isolieren.
  - **Gate:** `python3 tools/zero_panic_analyzer.py --crate contextra-store --fail-on-prod` Exit 0.

- [ ] **`WP-R2` (`F3.2`) — Zero-Copy-Scan, `KvPair = (Bytes, Bytes)`, SSI-Prefix**
  - **Findings:** `D-05`, `P-11` · **Depends on:** `WP-M2`, `contextra-ports` `WP-05`
  - **Scope:** `src/lsm/ops/read.rs` (`:347`), `src/kv/**`, `benches/redb_comparative_bench.rs`
  - **Spezifikation:** Lazy k-Way-Merge mit `limit`-Pushdown (kein `Vec::with_capacity(∞)`), `check_accumulator = true` auf ungeboundeten Scans, `ReadSet::record_prefix` in `scan_prefix_tracked`; Werte als `Bytes`-Slices der SSTable-Blöcke (0 Kopien), `to_vec()`-Doppelung (1 000 Blöcke/500er-Scan) entfernt; `BoxFuture`-Allokation (2 232 B/Commit) auf `impl Future` im Hot-Path prüfen.
  - **Gate (DHAT + Criterion, CV < 15 %):** `range_scan` ≤ 1,5× `redb` (Ist 3,83×), `sequential_write` ≤ 1,5×, `mixed_workload` ≤ 2,0× (Ist 1,83×), `random_read` ≤ 1,0× (Ist 0,93×); Allokationsblöcke je 500er-Scan ≤ 100.

- [ ] **`WP-B1` (`F1.4`) — Bench-Validität (`M-02`)**
  - **Scope:** `benches/{wal_bench,lsm_concurrency_bench,lsm_commit_probe_bench}.rs` · **Spezifikation:** `TempDir::new`, `KeyManager::try_new`, `Wal::open` aus `iter()` heraus; `iter_custom`/`iter_batched` mit Setup außerhalb der Messung. `LSM_Concurrent_Commits/commit_tps_writers/{1,4,16,32}` muss ≥ 8× Zeitzunahme bei 32× Arbeit zeigen (Setup nicht mehr dominant).
  - **Gate:** `cargo bench -p contextra-store --no-run` + 3 Läufe CV < 15 %.
  - **Stand 2026-12-03:** Setup liegt in allen drei Benches außerhalb der Messung; `--no-run` Exit 0; ein Lauf: 32 Writer 10,9× Zeit von 1 Writer (≥ 8× erfüllt). **Offen:** 3 Läufe mit CV < 15 % auf ruhiger Maschine.

---

- [ ] **`WP-P1` (`F1.4`/`F3.2`, `D-41`, `E-43`) — XXH3 für MemTable & Bloom, SSTable V5 (`P-14`)**
  - **Befund:** BLAKE3 je Bloom-Probe (`src/sstable/bloom.rs:90-91`); `WP-M2`-Hash offen.
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-P1` (Footer-Byte `bloom_hash_id`, Reader V3/V4/V5, Golden-Fixtures, Crash-Test).
  - **Gate:** `bloom_probe` ≤ 15 ns · `MemTable Concurrent Puts` ≤ 1,8 ms · Shard `max/avg ≤ 1,25`.
- [ ] **`WP-P2` (`F3.2`, `D-42`, `E-43`) — Zero-Copy-Lesepfad `SealedMap` + `multi_get_at` (`P-15`)**
  - **Befund:** `spawn_blocking` je Blockread (`reader.rs:789-799`, `:881-896`): ungecacht 9,4 µs; Random-Read 100k 1,50× `redb`; `range_scan` 3,83×.
  - **Depends on:** `WP-R2`, `sys` `WP-04`, `ports` `WP-06`.
  - **Gate:** ungecachter Punktzugriff ≤ 2 µs · `random_read` ≤ 0,8× · Random-Read 100k ≤ 1,0× · `range_scan` ≤ 1,2× · `mixed_workload` ≤ 1,3× · 1M-Write ≤ 1,0× `redb`.
- [ ] **`WP-P3` (`F3.2`, `D-38`, `M-02`) — Open-/Build-Latenz & Bench-Validität (`P-15`)**
  - **Befund:** `lsm_open_close` 50,5 ms; SST-Build 24,4 MiB/s; `LSM_Concurrent_Commits` ~88 % Setup.
  - **Gate:** `lsm_open_existing` ≤ 5 ms · `lsm_create_new` ≤ 10 ms · `build_only` ≥ 200 MiB/s · 0 `SETUP_DOMINIERT`.

## §3 Handoffs
- **Wartet auf:** `contextra-types` (`WP-03` Fehlertypen, `WP-04` `DurabilityMode`), `contextra-sys` (`WP-02` `DirLock`), `contextra-mvcc` (`WP-02` Loom-Build), `contextra-ports` (`WP-03`, `WP-05`).
- **Liefert an:** `contextra-engine` (typisierte Poison-Fehler, `Bytes`-Scans), `contextra-checkpoint` (nur `.sst`+`MANIFEST`-Kontrakt), `contextra-testkit` (Miri-taugliche In-Memory-VFS).
