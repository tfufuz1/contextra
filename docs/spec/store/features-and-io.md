---
title: "Feature-Matrix und Crash-Matrix (Store)"
kind: spec
status: normativ
source: MSA v2.0 §6.5, §6.6
---

### 6.5 Feature `encryption-at-rest`

`encryption-at-rest` und `legacy-wal-key` sind in `store/Cargo.toml` deklariert, `default = []`. Helper `load_or_create_wal_uuid` (`wal/hmac.rs`) und `parse_mmap_slice` (`wal/replay.rs`) hängen an derselben `cfg`-Bedingung wie ihre Aufrufer, nie an `cfg(test)` allein. **Store-Feature-Matrix (blockierend, Soll):** `default` · `encryption-at-rest` · `encryption-at-rest,legacy-wal-key` · `fault-injection` (Tests) · `memory-only-storage` (Tests). CHK-01 (`test_wal_rotate_and_seal_readonly_guarantee` als Nicht-Root) bleibt offen.

### 6.6 Crash-Matrix, Referenzmodell, Fuzz (Store)

Mit `CrashVfs` für WAL und Manifest: für jede Operationsnummer N einer festen Sequenz (Puts, Flush, Compaction, Rollover, Rollback) bricht der VFS nach der N-ten Mutation ab, danach Recovery. Prüfung: (a) jeder bestätigte Commit vorhanden (Präfix), (b) kein gelöschter Schlüssel taucht auf, (c) Store öffnet immer, (d) `BootReport.orphans` leer, außer bewusst ungelistet. `proptest_model_based.rs` um `Rollover`, `CompactNow`, `FlushNow`, `Crash+Recover` erweitern (Orakel `BTreeMap`). `cargo-fuzz`: `Manifest::load` und WAL-Frame-Decoder (kein Panic, kein OOM). `mutants-guarantees.toml` um INV-M1…M5, INV-C1, INV-VEC-* ergänzen.

---
