---
title: "WP-STO-07 Wartbarkeit (FND-STO-10, FND-STO-12)"
kind: wp
status: offen
id: WP-STO-07
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez.
---

# WP-STO-07 — Wartbarkeit (FND-STO-10, FND-STO-12)

1. `#![allow(unexpected_cfgs)]` aus `lib.rs` entfernen; verbleibende cfgs in `check-cfg` des Workspace eintragen.
2. Jedes `#[allow(dead_code)]`/`#[allow(unused)]` im Produktionscode löschen oder mit Begründung `// allow: <ADR/Issue>` versehen; CI-Grep erzwingt das.
3. **Rang-Prüfung zur Laufzeit** (nur `debug_assertions`): `RankedMutex<T>`/`RankedRwLock<T>` mit `tokio::task_local!`-Stapel der gehaltenen Ränge; `lock()` bricht per `debug_assert!` bei absteigendem Rang. Ersetzt die rein dokumentarische Tabelle.
4. Doku-Korrektur: CRC-Angabe in `lib.rs`/`erasure/mod.rs` an die tatsächliche Wahl (WP-STO-02.1) anpassen; Doc-Gate `doc-truth` prüft den Text.
5. Doppelte `CONTEXTRA_INTERFACE_SPECIFICATION*.md`: `diff` prüfen, auf eine Datei reduzieren.
6. Feature-Unification: CI-Job `cargo tree -e features -p contextra` darf in Release-Konfiguration weder `test-hooks`, `fault-injection` noch `memory-only-storage` enthalten (Ergänzung zum vorhandenen Test `no_test_hooks_in_release_api`).
