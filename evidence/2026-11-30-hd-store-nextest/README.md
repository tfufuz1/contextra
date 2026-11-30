# H-D: vollständiger nextest-Lauf für `contextra-store`

**Datum:** 2026-11-30
**Code-Stand:** `12756df` (Branch `wp-2/commit-order-gate`, PR #6110). Gegenüber `aa2d3fc` (`main`, Merge von #6109) ändert er im Store nur Kommentare, einen umgeschriebenen Lib-Test und zwei neue `#[ignore]`-Tests; keine Produktionslogik. Auf `aa2d3fc` selbst wurde H-D **nicht** ausgeführt.
**Voraussetzung:** WP-1A ist enthalten, WP-1 (Fault-Injection pro Instanz) **nicht**.
**Toolchain:** stable (`RUSTUP_TOOLCHAIN=stable`), nicht der MSRV-Pin 1.89. `CARGO_INCREMENTAL=0`, Debug-Info aus. `cargo-nextest 0.9.152`.
**Host:** 2 Kerne, 7 GiB RAM, kein Swap, Ausführung als **root**.
**Befehl:**

```bash
cargo nextest run -p contextra-store --locked \
  --features fault-injection,inspect,legacy-wal-key,test-hooks \
  --no-fail-fast --config-file <temporär>
```

Die temporäre Konfiguration (nicht im Repo) setzt `slow-timeout = { period = "60s", terminate-after = 5 }`.

## Ergebnis

Exit-Code 100, 492 s inklusive Build, Testlaufzeit 397 s. **141 Binaries, 584 Tests: 555 bestanden (2 langsam), 29 fehlgeschlagen, 13 übersprungen.** Kein Timeout.
**H-D ist damit bestätigt:** Der Lauf ist vollständig und liefert echte Rotfälle.

## Wiederholungen der 29 Rotfälle

Zwei weitere Läufe (`--retries 0`): 27 beziehungsweise 28 von 29 rot. **Instabil** sind `test_chaos_task_massacre` und `test_crash_kill_durability`. Die übrigen 27 waren in allen drei Läufen rot.

## Blocker-Kandidat: Store öffnet nach SIGKILL nicht

`test_crash_kill_durability` (zufälliger Seed, je 25 Iterationen):

`LsmStorage::open failed post SIGKILL: Storage("Failed to open WAL for mmap: Not found: <tmpdir>/wal-00000000000000000000.log")`

In 12 gezielten Wiederholungen schlug der Test 7× so fehl (einmal bei `wal-…001.log`), siehe `logs/crash-kill-12-wiederholungen.log`. In drei stichprobenartig geprüften Datenverzeichnissen fehlte nach dem Fehlschlag `wal-…000.log`; SSTables und `wal-…001.log` waren vorhanden, in zwei Fällen auch die Datei `wal-…000.log.uuid`. Der Test erzwingt parallel laufende Flushes. **Nicht untersucht:** Ursache, Zeitpunkt der Löschung, und ob bestätigte Daten verloren sind. Die Meldung unterscheidet sich von der Seq-Lücke aus PR #6110; ob die Ursachen zusammenhängen, ist nicht untersucht.

## Einordnung der Rotfälle

Die Gruppen beruhen auf der ersten Panic-Meldung (`logs/hd-first-panic.log`). Außer bei den mit „geprüft“ markierten Zeilen ist **keine Ursache untersucht**; eine Meldung ist kein Ursachenbeleg.

| Gruppe | Tests | Stand |
| --- | --- | --- |
| root-Effekt (**geprüft**: als `nobody` grün) | `test_wal_rotate_and_seal_readonly_guarantee`, `test_flush_durability_on_failure` | Umgebung |
| Rot auch als `nobody` | `test_chaos_dropped_write_error_propagation_and_recovery` (Handle nach `WriteFailed` vergiftet) | offen |
| Statische Wächter (**geprüft**: auch ohne Zusatzfeatures rot) | `production_code_does_not_grow_direct_fs_usage`, `test_no_encryption_or_legacy_features`, `test_no_test_hooks_in_release_api` | offen |
| Store öffnet nicht oder Haltbarkeit | `test_crash_kill_durability` (instabil), `test_chaos_task_massacre` (instabil, Schlüssel fehlt in bestätigten Commits), `test_fsync_timeout_triggers_clean_rollback` (Schlüssel einer abgebrochenen Tx nach Neustart vorhanden) | offen, **vorrangig prüfen** |
| Seq-Lücke (**Test gelesen**) | `test_flusher_rollback_after_partial_append_failure`: erwartet nach einem verworfenen Append ein sauberes Replay der Seqs 1 und 3, erhält `Sequence gap detected: expected 2, got 3` | Bestandstest zum Befund aus PR #6110; widerspricht `test_sequence_number_gap_rejected` in `contextra-crypto` (Letzteren hier nicht ausgeführt) |
| Replay lehnt WAL ab | `test_orphan_transaction_isolation_and_no_leak_on_reuse`, `test_recovery_fd_exhaustion_regression` (je `Duplicate or non-monotonic sequence number 1`), `test_wal_recovery_linear_throughput_no_runtime_stall` (`HMAC mismatch for seq 1`) | offen |
| Manifest / SSTable | `scenario3_prevent_sstable_resurrection`, `test_manifest_crash_scenario_b_unmanifested_sstable_skipped_and_preserved`, `test_v1_sst_compatibility_fixture` | offen, **vorrangig prüfen** (Resurrection, Kompatibilität) |
| `Datenverzeichnis bereits in Benutzung` | `differential_lsm_vs_redb`, `differential_redb_under_memory_pressure_large_values`, `prop_model_based_lsm_simulation` | offen |
| Group-Commit-, Fehlerinjektions- und Ketten-Erwartungen | `test_group_commit_fault_injection_all_participants_fail`, `test_group_commit_mid_batch_fsync_failure_atomicity`, `test_follower_timeout_chain_integrity`, `test_group_commit_follower_timeout_and_queue_recovery`, `test_group_commit_follower_timeout_preserves_other_followers`, `test_concurrent_commit_during_wal_rollback_preserves_hmac_chain`, `test_out_of_order_append_hmac_chain_ordering`, `test_observer_fail_open_timeout_and_latency_unaffected` | offen |
| Übrige | `test_system_pressure_wal_queue_backpressure_transition` (schon in der Baseline rot), `test_memtable_shard_for_monotonicity_and_prefix_distribution` | offen |

`test_flusher_rollback_after_partial_append_failure` gibt statt einer Panic `Error: WalCorruption { offset: 105, reason: "Sequence gap detected: expected 2, got 3" }` zurück und fehlt deshalb in `logs/hd-first-panic.log`.

## Grenzen

- Ein Volllauf; instabile Tests, die darin zufällig grün waren, sind nicht erfasst.
- Die 13 übersprungenen Tests wurden nicht ausgeführt.
- Das vollständige Log (rund 1,4 GB) ist nicht abgelegt. `logs/` enthält die letzten 200 Zeilen (auf 600 Zeichen gekürzt), die Liste der Rotfälle, je die erste Panic und die Wiederholungen. Pfade sind bereinigt.
