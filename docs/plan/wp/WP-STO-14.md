---
title: "WP-STO-14 Loom gegen Produktionscode (FND-STO-18, INV-V1)"
kind: wp
status: offen
id: WP-STO-14
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez. Teil 2
---

# WP-STO-14 — Loom gegen Produktionscode (FND-STO-18, INV-V1)

Loom 0.7 modelliert kein `tokio`. Deshalb werden die Protokollkerne **synchron und ohne `tokio`** herausgelöst (Sans-IO); die async-Hülle bleibt dünn. Primitive kommen aus einem store-internen Modul `crate::sync` (Re-Export von `std`/`parking_lot`, unter `cfg(loom)` die Loom-Typen). Das ist kompatibel mit der projektweiten Entscheidung aus dem Plan (Crate `contextra-sync` vs Modul) und vermeidet bis dahin Änderungen an `capabilities.toml`.

| Modell | Kern | Zu prüfende Invariante |
| --- | --- | --- |
| M2 | `ApplySequencer` (WP-STO-11); bis dahin `GroupCommitCore` (Rollenvergabe, Ergebnis) | Jeder Wartende erhält genau ein Ergebnis; kein verlorenes Wecken; Reihenfolge |
| M3 | `ApplySequencer` + Rotationsbarriere | INV-W4: kein Apply in eine eingefrorene Generation |
| M9 | Commit-Guard (Rollback, `forget_from`, Intent-Cleanup) | Genau einmal, auch bei Abbruch an jeder Stelle |
| M4 | Erasure-Gate `set` ∥ `read` | Nach `set` liefert kein Leser Daten |
| M-cat | Katalog-Publish (WP-STO-04) | Manifest-Live-Set == RAM-Katalog nach jedem Interleaving |

1. Die sechs vorhandenen `tests/loom_*.rs` werden **ersetzt**, nicht ergänzt; Attrappen (`struct Mock*`) werden gelöscht.
2. `Cargo.toml`: `[target.'cfg(loom)'.dependencies] loom = "0.7"` (heute nur `dev-dependency`), `check-cfg` für `loom`.
3. **Gate** `tools/loom_gate.py` (Plan §2.5), für den Store: jede `tests/loom_*.rs` enthält `contextra_store::`, keine `struct Mock*`; je Modell ein Test `loom_…_detects_seeded_bug` mit Feature `seed-bug-<name>` (z. B. `Release`→`Relaxed`, Drain-Barriere weggelassen), der **fehlschlagen muss**.
4. Ausführung: `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom LOOM_MAX_PREEMPTIONS=2 cargo test -p contextra-store --release --lib --test 'loom_*' -- loom`, höchstens 3 Threads je Modell; nachts `LOOM_MAX_PREEMPTIONS=3`.
5. **Kein Miri-Scope für den Store (K4).** Stattdessen Gate: `#![forbid(unsafe_code)]` in `lib.rs`, und `allow(unsafe_code)` kommt nur unter `tests/` vor.

**Akzeptanz:** `loom_gate.py` grün, M2/M3/M9 und M4 gegen Produktionstypen, alle Seeded-Bug-Tests rot.
