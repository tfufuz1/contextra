# SPEC.md — `contextra-sync` (interne Architektur & Entscheidungen)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, §3.1, HEAD `a4dfa1e79`).

## 1. Architekturentscheidungen (`DEC-xx`)
- **DEC-01 Einheitliche Sync-Fassade (`D-02`).** `#[cfg(not(contextra_loom))]` re-exportiert `parking_lot::{Mutex, RwLock, *Guard}` und `std::sync::{atomic, Arc}`, `std::thread`. `#[cfg(contextra_loom)]` wrappt `loom::sync::{Mutex, RwLock}` mit `unwrap_or_else(PoisonError::into_inner)` für identische Nicht-Poisoning-Semantik.
- **DEC-02 Bewusste Auslassungen.** `Condvar` (inkompatible `wait`-Signaturen) und `ArcSwap` (`arc-swap` nicht in `contextra-sync`) werden erst bei konkretem Bedarf und ADR-Eintrag ergänzt.

## 2. Modul- & Abhängigkeitsgraph
- Einzelmodul `src/lib.rs` mit `mod imp` (`#[cfg(not(contextra_loom))]` vs. `#[cfg(contextra_loom)]`). Keine internen Abhängigkeiten; `#![forbid(unsafe_code)]`.

## 3. Concurrency-Modell
- Unter `cfg(contextra_loom)` ist `Mutex::new`/`RwLock::new` nicht `const` (Loom-Einschränkung).
- Poisoning wird unter beiden Profilen ignoriert (`parking_lot`-Semantik).
