# API.md — `contextra-sync` (externe Crate-Grenze)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, §3.1, HEAD `a4dfa1e79`).

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Ring 0 / Klasse A. Einheitliche Sync-Fassade (`D-02`): Re-Exports aus `parking_lot` und `std::sync` im Normalbau ohne Laufzeitkosten; unter `cfg(contextra_loom)` Loom-kompatible Wrapper mit identischer, nicht-poisonender Schnittstelle.
- **Non-Goals:** Kein `Condvar`, kein `ArcSwap` (ohne eigenen Verbraucher/`arc-swap`-Dep), kein `UnsafeCell`, kein `tokio`, kein `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Exporte (Public Surface)
Konsumenten: `contextra-store` (aktiv, inkl. `txn/`, früher `contextra-mvcc`).
- `StdArc<T>`, `StdRwLock<T>`: auch unter Loom `std::sync::Arc` / `parking_lot::RwLock` (Grenztypen).
- `RwLock::{try_read, try_write}` auch unter Loom.
- `Mutex<T>`, `MutexGuard<'a, T>` (`lock()`, `try_lock()` — kein Poisoning auch unter `cfg(contextra_loom)`)
- `RwLock<T>`, `RwLockReadGuard<'a, T>`, `RwLockWriteGuard<'a, T>` (`read()`, `write()`)
- `atomic` (`std::sync::atomic` bzw. `loom::sync::atomic`)
- `Arc<T>` (`std::sync::Arc` bzw. `loom::sync::Arc`)
- `thread` (`std::thread` bzw. `loom::thread`)

## 3. Importe (Externe Abhängigkeiten)
- Normalbau: `parking_lot` (Workspace).
- `cfg(contextra_loom)`: `loom = "0.7"`.
- Keine internen Workspace-Abhängigkeiten (`may_depend_on = []`).

## 4. Stabilitäts- & Breaking-Change-Regeln
- Jede API-Erweiterung erfordert ein `cfg(contextra_loom)`-Gegenstück mit identischer Signatur und Nicht-Poisoning-Semantik.
