---
title: "Globale Regeln (RULE-01…RULE-07)"
kind: spec
status: normativ
source: MSA v2.0 §4
---

## Geltung

Diese Regeln gelten in jedem Crate. Die Regeln RULE-05 (Locks) und RULE-08/09 (Durability) stehen in eigenen Dokumenten.

## 4. Globale Regeln (gelten in jedem Crate)


**RULE-01 Lints.** Jeder Crate setzt `[lints] workspace = true`. `unsafe_code`, `unsafe_op_in_unsafe_fn` = deny. Clippy deny: `undocumented_unsafe_blocks`, `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `await_holding_lock`, `await_holding_refcell_ref`, `indexing_slicing`, `exit`, `dbg_macro`. Warn: `cast_possible_truncation`, `cast_sign_loss` (im Store deny, WP-STO-06). Erlaubte `cfg`-Werte im Workspace-`check-cfg`: `loom`, Feature `test-utils`, Feature `encryption-at-rest` (v1.1 nannte zusätzlich `onnx`; steht nicht mehr drin). Tests dürfen `unwrap`/`expect`, Produktionscode nie.


**RULE-02 Unsafe.** Alle Crates außer `sys` und `simd` tragen `#![forbid(unsafe_code)]`. Die Inseln: nur in benannten Modulen, `// SAFETY:` je Block. `#[allow(dead_code)]`/`allow(unexpected_cfgs)` im Produktionscode nur mit `// allow: <ADR/Issue>` (Gate L2, Soll).


**RULE-03 Zeit, Zufall, Umgebung, Collections.** `clippy.toml` verbietet **workspace-weit** `Instant::now`, `SystemTime::now`, `rand::thread_rng`, `std::env::var(_os)` sowie die Typen `std::collections::HashMap`/`HashSet` (P28). Zeit nur über `Clock`, Zufall über `Rng`, IDs über `IdGen`; Ausnahme Schlüsselmaterial über `OsKeyMaterialSource`/`KeyMaterialSource`. `ahash` nur, wo die Iterationsreihenfolge nie beobachtbar ist. Journal-/Ledger-Formate: `BTreeMap`/`BTreeSet`.


**RULE-04 I/O.** Dateizugriff nur über `Vfs` (Port, synchron) bzw. im Store über `StoreIo`. `std::fs`/`tokio::fs` verboten in `store/src` außer `io_seam.rs` und `cfg(test)`, in `vector/src/persistence` außer `durable.rs`, und in Löschpfaden (Gate G-4). `Vfs::rename` hat Default `Unsupported`; produktive Implementierungen müssen `rename` und `sync_dir` liefern.


**RULE-06 Fehler.** `ContextraError` ist `#[non_exhaustive]`; neue Varianten nur am Ende. Neuer Code nutzt typisierte Crate-Fehler (`VecError`, `CryptoError`, `IoFault`, …) mit `From` an der Crate-Grenze. Löschkette: Fehlerklassen `Retryable | Permanent | Poisoned | ScopeViolation | Cancelled`. Teilfehler sind `Err`; in Erase-/Purge-Pfaden sind `let _ =`, `unwrap_or_default()`, `.ok();` verboten (G-2). **Fail-closed:** nach fehlgeschlagenem `fsync` ist der Pfad vergiftet; ein zweiter `fsync` gilt nie als Bestätigung; Wiederholung nur durch Neuschreiben in eine neue Datei.


**RULE-07 Logging.** IDs, Schlüssel, Ziele erscheinen nie im Klartext in Journal, Ledger, Metriken, Spans, nur als gekürzter keyed HMAC. `#[tracing::instrument]` ohne `skip(...)` auf Funktionen mit `id`/`key`/`target` ist verboten (G-3; 22 Altlasten in der Baseline).
