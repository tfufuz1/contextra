# PLAN.md — `contextra-sync` (Implementierungs- & Stabilisierungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `b792f7f32`
> **Normative Basis (`docs/SPEC.md` §2):**
> 1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 Nr. 4, §4 `R-2`/`R-3`/`R-5`, §8.1, §9 `F1.4`/`F4.1`)
> 2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-02`, `D-15`)
> 3. `capabilities.toml:183-195` (Ring 0 / Klasse A, `unsafe_island = false`, `may_depend_on = []`)
> 4. Verifizierter Codebestand in `crates/contextra-sync/` sowie Konsumenten `crates/contextra-mvcc/` und `crates/contextra-store/` am `HEAD b792f7f32` (Basis-Audit `7c4f50b80`)
> 5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`G-06`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`B-05`), `evidence/bench-20261201T030735Z-868a64362/summary.md`
> **Crate-Position:** Ring 0 / Klasse A (`#![forbid(unsafe_code)]`, 0 interne Abhängigkeiten, kein `tokio`)

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-sync` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `M-07` · `SPEC` §3.1, §3.2 Nr. 4, §4 `R-5` | `RwLock::try_{read,write}` unter `cfg(loom)` ergänzen; `store/src/sync.rs` & direktes `parking_lot` in `store`/`mvcc` ablösen (`LeaderCancelGuard::drop` auf `contextra_sync::Mutex`) | `WP-01` | `F1.4` |
| Fehlerinventar `G-06` · Audit `B-05` · `SPEC` §8.1 | Abgebrochenen `loom__sync`-Deep-Check verbindlich in CI/Nightly-Gate (`.github/workflows/ci.yml`) und `F4.1`-Gesamtlauf verankern | `WP-02` | `F1.4`, `F4.1` |

---

## 1. Baseline & Evidenz (`HEAD b792f7f32`, Basis-Analyse `7c4f50b80`)

### 1.1 Verifizierter Build-, Lint- & Test-Stand
- **Formatierung (`cargo fmt -p contextra-sync -- --check`):** **0 Diff-Zeilen** (am `HEAD 7c4f50b80` verifiziert).
- **Clippy (`cargo clippy -p contextra-sync --all-targets -- -D warnings`):** **PASS** (0 Fehler/Warnungen).
- **Normalbau-Tests (`cargo test -p contextra-sync --locked`):**
  - `3/3` Integrationstests (`tests/facade.rs`: `mutex_serialisiert_zwei_schreiber`, `try_lock_scheitert_bei_gehaltenem_guard`, `rwlock_liest_geschriebenen_wert`) = **PASS** (`0` Unit-, `0` Doc-Tests).
- **Loom-Tests (`RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom cargo test -p contextra-sync --locked`):**
  - `1/1` Loom-Modell (`tests/loom_facade.rs`: `loom_mutex_verliert_kein_inkrement`) = **PASS**.
  - Im früheren Gesamtlauf `evidence/bench-20261201T030735Z-868a64362/summary.md:99,337` war `loom__sync` durch Benutzerabbruch (`ABGEBROCHEN`); am `HEAD 7c4f50b80` lokal direkt verifiziert grün, fehlt aber noch als verpflichtender Check in `.github/workflows/ci.yml` (`docs/SPEC.md` §10.1).

### 1.2 Aktueller Exportumfang & Konsolidierungs-Gap (`F1.4`, `§3.1`, `§3.2 Nr. 4`)
- **Exportiert in `crates/contextra-sync/src/lib.rs` (82 LOC, `#![forbid(unsafe_code)]`):**
  - `#[cfg(not(loom))]` (`:14-19`): `parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard}`, `std::sync::{atomic, Arc}`, `std::thread`.
  - `#[cfg(loom)]` (`:21-80`): `loom::sync::{atomic, Arc, MutexGuard, RwLockReadGuard, RwLockWriteGuard}`, `loom::thread`, plus `Mutex<T>` (`new`, `lock`, `try_lock`, `Default`) und `RwLock<T>` (`new`, `read`, `write`, `Default`) mit `unwrap_or_else(PoisonError::into_inner)`.
- **Geprüfte Schnittstelle `crates/contextra-store/src/sync.rs` (38 LOC) vs. reale Nutzung:**
  - `crates/contextra-store/Cargo.toml` hat `contextra-sync` **noch nicht** in `[dependencies]` (trotz Eintrag in `capabilities.toml:178` und `docs/SPEC.md` §3.1); stattdessen existiert `crates/contextra-store/src/lib.rs:73` (`pub(crate) mod sync;`).
  - `store/src/sync.rs` exportiert lediglich `atomic` (`std::sync::atomic::*` vs. `loom::sync::atomic::*`) und `RwLock` (`new`, `read`, `write`), und wird aktuell nur von `store/src/erasure/gate.rs:5-6` genutzt (`erasure/gate.rs:12` nutzt dabei noch `std::sync::Arc` statt `contextra_sync::Arc`).
  - Zahlreiche Module in `contextra-store` nutzen noch `parking_lot::{Mutex, RwLock}` direkt (`memtable.rs:43`, `sstable/block_cache.rs:8`, `manifest/{core,rollover}.rs`, `io_budget.rs:11`, `key_source.rs:33`, `wal/fault.rs:12`, `lsm/observer.rs:182-194`, `lsm/engine.rs:55,81,84`, `lsm/recovery.rs:215-219`, `erasure/{mod,journal}.rs`, sowie `LeaderCancelGuard::drop` in `lsm/ops/write.rs:738-789`).
  - `crates/contextra-mvcc/Cargo.toml:18-19` führt sowohl `contextra-sync` (genutzt in `mvcc/src/snapshot.rs:36-39`) als auch direkt `parking_lot` (`mvcc/src/tx_buffer.rs:42,693` nutzt `RwLock::try_write()`, `mvcc/src/ssi.rs:36,512,640,649` nutzt `parking_lot::RwLock`).
- **Fehlende Methoden in `contextra-sync/src/lib.rs` bei Abgleich gegen `store`/`mvcc`:**
  - `RwLock::try_read(&self) -> Option<RwLockReadGuard<'_, T>>` und `RwLock::try_write(&self) -> Option<RwLockWriteGuard<'_, T>>` fehlen unter `cfg(loom)` (`src/lib.rs:58-73`); dadurch kann z. B. `mvcc/src/tx_buffer.rs:693` noch nicht auf `contextra_sync::RwLock` wechseln.
  - `Condvar` hat **0** Aufrufer in `contextra-store` und `contextra-mvcc`; `OnceLock` wird nur in `store/src/erasure/mod.rs:297` (`#[cfg(not(loom))]`) genutzt; statische Zähler wie `store/src/util.rs:124` (`TEMP_FILE_COUNTER`) benötigen `const`-Initialisierung (`std::sync::atomic::AtomicU64`, weil `loom::sync::atomic` nicht `const` ist).

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Prio | MSA-Ref | WP |
|---|---|---|---|---|---|---|
| **SY-01** | `src/lib.rs:58-73`, `tests/{facade,loom_facade}.rs` | `RwLock` unter `cfg(loom)` fehlen `try_read(&self)` und `try_write(&self)` für volle `parking_lot::RwLock`-Parität (`mvcc/src/tx_buffer.rs:693`) | `try_read` / `try_write` (via `loom::sync::RwLock::try_{read,write}().ok()`, analog `Mutex::try_lock`) ergänzen + in `facade.rs` und `loom_facade.rs` testen | **P1** | `D-02`, `R-5`, `F1.4` | `WP-01` |
| **SY-02** | `crates/contextra-store/{Cargo.toml, src/lib.rs:73, src/sync.rs}` (Cross-Crate-Konsument), `crates/contextra-mvcc/{Cargo.toml, src/{tx_buffer,ssi}.rs}` | `contextra-store` nutzt eigene `src/sync.rs` ohne `contextra-sync` in `Cargo.toml`; `store`/`mvcc` importieren zusätzlich direkt `parking_lot` | In `F1.4`: `contextra-sync` in `store/Cargo.toml` aufnehmen, `store/src/sync.rs` entfernen (`erasure/gate.rs`, `memtable.rs`, `lsm/*`, `wal/*`, `mvcc/{tx_buffer,ssi}.rs` auf `contextra_sync` umstellen) | **P0** | §3.1, §3.2 Nr. 4, `D-02`, `F1.4` | `WP-01` |
| **SY-03** | `.github/workflows/ci.yml` (`§8.1`) | `RUSTFLAGS="--cfg loom" cargo test -p contextra-sync --locked` läuft noch nicht verpflichtend in CI/Nightly-Gate | Loom-Gate für `contextra-sync` (und nachlaufend `mvcc`/`store`) in `.github/workflows/ci.yml` verankern | **P1** | §8.1, `F1.4`, `F4.1` | `WP-02` |

---

## 3. Kapselung, Invarianten & Architektur-Hygiene

1. **Reine Ring-0-Fassade (`INV-SYNC-1`, `R-2`, `capabilities.toml:183-195`):**
   - `#![forbid(unsafe_code)]` (`src/lib.rs:12`); 0 interne Workspace-Abhängigkeiten (`may_depend_on = []`); strikt frei von `tokio`.
   - Einzige externe Abhängigkeiten: `parking_lot` (Workspace) im Normalbau, `loom = "0.7"` ausschließlich unter `[target.'cfg(loom)'.dependencies]`.
2. **Semantik-Parität (`INV-SYNC-PARITY-1`, `D-02`):**
   - **Kein Poisoning:** Sowohl `parking_lot` (`#[cfg(not(loom))]`) als auch die Wrapper unter `#[cfg(loom)]` ignorieren Poisoning konsequent (`unwrap_or_else(PoisonError::into_inner)`).
   - **Signatur-Identität:** Jedes exportierte Symbol und jede Methode in `cfg(not(loom))` besitzt ein identisches `cfg(loom)`-Gegenstück (`Mutex::{new, lock, try_lock, Default}`, `RwLock::{new, read, write, try_read, try_write, Default}`).
   - **Dokumentierte Loom-Grenzen:** `Mutex::new` und `RwLock::new` sowie `loom::sync::atomic::*::new` sind unter `cfg(loom)` nicht `const`. Statische Prozess-Zähler (`store/src/util.rs:124`) oder Test-Fault-Flags (`sys/src/durability.rs:41-42`) bleiben bei `std::sync::atomic`.
3. **Bewusste Auslassungen (`D-15`, `src/lib.rs:7-11`):**
   - Kein `Condvar` (0 Aufrufer in `store`/`mvcc`, inkompatible `wait`-Signaturen zwischen `parking_lot` und `loom`).
   - Kein `ArcSwap` (`arc-swap` keine Workspace-Abhängigkeit).
   - Keine Async-Synchronisation (`tokio::sync::Mutex` für `.await`-übergreifende Ränge `100..800` bleibt in `contextra-store`; `contextra-sync` deckt ausschließlich synchrone Locks ab, die gemäß `R-5` niemals über `.await` gehalten werden).

---

## 4. Abhängigkeitsgraph (DAG) & Cross-Crate-Schnittstellen

```text
WP-01 (F1.4: RwLock::try_read/try_write + Loom-Tests in contextra-sync;
             Konsolidierung store/src/sync.rs -> contextra-sync im F1.4-PR)
  │
  └──► WP-02 (F1.4 / F4.1: Loom-Gate in .github/workflows/ci.yml &
              Validierter Gesamtnachweis §8.1)
```

- **Cross-Crate-Schnittstellen:**
  - **`contextra-mvcc` (`§3.1`, aktiv + Ausbau `F1.4`):**
    - Nutzt `contextra_sync::{atomic::*, Arc, Mutex}` in `src/snapshot.rs:36-39` (`tests/loom_snapshot_registry.rs`).
    - Nach Ergänzung von `RwLock::{try_read, try_write}` in `WP-01` können auch `mvcc/src/tx_buffer.rs` (`:693`) und `mvcc/src/ssi.rs` über `contextra-sync` statt direktes `parking_lot` vereinheitlicht werden.
  - **`contextra-store` (`§3.1`, `§3.2 Nr. 4`, Ziel in `F1.4`):**
    - Ersetzt `crates/contextra-store/src/sync.rs` (38 LOC) und `pub(crate) mod sync;` (`store/src/lib.rs:73`) durch `contextra-sync = { workspace = true }` in `store/Cargo.toml`.
    - Betrifft im `F1.4`-PR insbesondere `store/src/erasure/gate.rs` (`RwLock`, `atomic`, `Arc`), `store/src/loom_api.rs` (`Arc`), `store/src/lsm/ops/write.rs` (`LeaderCancelGuard::drop` auf `contextra_sync::Mutex`, `S-03`) sowie die synchronen Lock-Ränge `250`, `550`, `700`, `850`, `900`, `950`, `960` (`docs/SPEC.md` §4 `R-5`).
  - **Alle übrigen Crates (`capabilities.toml`):** Keine weiteren Crates dürfen ohne Update in `capabilities.toml` und `docs/SPEC.md` §3.1 von `contextra-sync` abhängen (`contextra-vector` hat 0 Verwendungen und wird dort aus `capabilities.toml` entfernt).

---

## 5. Detail-Arbeitspakete (`WP-01` … `WP-02`)

### `WP-01` — `RwLock::try_{read,write}`-Parität & Store-Konsolidierung (`F1.4` / `D-02` / `R-5`)
- **Workspace-WP:** `F1.4` · **Abhängigkeiten:** `–` · **Unblocks:** `WP-02`, vollständige Store-/MVCC-Loom-Konsolidierung (`F1.4`)
- **Datei-Scope:**
  - In `contextra-sync`:
    - Modify: `crates/contextra-sync/src/lib.rs` (`:58-73`), `crates/contextra-sync/tests/facade.rs`, `crates/contextra-sync/tests/loom_facade.rs`.
  - Cross-Crate-Konsolidierung (im selben `F1.4`-PR, außerhalb des reinen `contextra-sync`-Crate-Scopes):
    - Delete: `crates/contextra-store/src/sync.rs` (38 LOC).
    - Modify: `crates/contextra-store/Cargo.toml` (`contextra-sync = { workspace = true }` ergänzen), `crates/contextra-store/src/lib.rs` (`:73` `pub(crate) mod sync;` entfernen), `crates/contextra-store/src/erasure/gate.rs` (`:5-6,12`), `crates/contextra-store/src/loom_api.rs` (`:10`), `crates/contextra-store/src/lsm/ops/write.rs` (`LeaderCancelGuard`), sowie sukzessive `store`/`mvcc`-Module von direktem `parking_lot` auf `contextra_sync`.
- **Konkrete Implementierung in `contextra-sync`:**
  1. In `crates/contextra-sync/src/lib.rs` (`#[cfg(loom)] impl<T> RwLock<T>`):
     - `pub fn try_read(&self) -> Option<RwLockReadGuard<'_, T>> { self.0.try_read().ok() }`
     - `pub fn try_write(&self) -> Option<RwLockWriteGuard<'_, T>> { self.0.try_write().ok() }`
  2. Tests in `tests/facade.rs` und `tests/loom_facade.rs`:
     - `try_read`/`try_write` bei gehaltenem Read-/Write-Lock unter Normalbau und `cfg(loom)`.
     - `loom_rwlock_liest_geschriebenen_wert` unter `loom::model`.
- **Verifikations-Gate:**
  - `cargo fmt -p contextra-sync -- --check`
  - `cargo clippy -p contextra-sync --all-targets -- -D warnings`
  - `./scripts/verify.sh -p contextra-sync`
  - `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom cargo test -p contextra-sync --locked`
  - Im `F1.4`-Gesamt-PR: `./scripts/verify.sh -p contextra-store -p contextra-mvcc -p contextra-sync --locked` sowie `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom cargo test -p contextra-store --release --test loom_gate --locked` und `cargo test -p contextra-mvcc --test loom_snapshot_registry --locked`.

### `WP-02` — Loom-CI-Gate & Validierter Gesamtnachweis (`F1.4` / `F4.1` / `§8.1`)
- **Workspace-WP:** `F1.4` (CI-Integration) / `F4.1` (Gesamtlauf) · **Abhängigkeiten:** `WP-01` · **Unblocks:** `F4.1`
- **Datei-Scope:**
  - Modify: `.github/workflows/ci.yml` (`docs/SPEC.md` §10.1), ggf. `crates/contextra-sync/tests/loom_facade.rs` (falls weitere Contention-Szenarien für `Mutex`/`RwLock` nötig).
- **Konkrete Maßnahmen:**
  1. `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom cargo test -p contextra-sync --locked` als verbindlichen Schritt in der CI-/Nightly-Loom-Matrix neben `contextra-mvcc` und `contextra-store` verankern.
  2. `tools/contextra_bench_all.py` (`loom__sync`): Status `PASS` im validierten Gesamtlauf (`F4.1`) nachweisen (in `evidence/bench-20261201T030735Z-868a64362/` war `loom__sync` zuvor `ABGEBROCHEN`).
- **Verifikations-Gate:**
  - `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom cargo test -p contextra-sync --locked` = **PASS** (0 Fehler, 0 `ABGEBROCHEN`).
  - `./scripts/verify.sh -p contextra-sync` = `<promise>COMPLETE</promise>`.

---

## 6. Definition of Done (DoD)

Kein Arbeitspaket von `contextra-sync` gilt als abgeschlossen ohne:
1. `./scripts/verify.sh -p contextra-sync` (Exit-Code `0`, Ausgabe `<promise>COMPLETE</promise>`, inkl. `fmt`, `clippy --all-targets -- -D warnings`, `test --locked`).
2. `RUSTFLAGS="--cfg loom" CARGO_TARGET_DIR=target/loom cargo test -p contextra-sync --locked` grün (`0` Fehler).
3. `#![forbid(unsafe_code)]` unverändert aktiv; `capabilities.toml:183-195` mit `may_depend_on = []` und `unsafe_island = false`; `cargo tree -p contextra-sync` zeigt 0 interne Workspace-Kanten.
4. Für `WP-01` (`F1.4`): `crates/contextra-store/src/sync.rs` abgelöst und `contextra-store` + `contextra-mvcc` nutzen gemeinsam `contextra-sync`.
5. Synchron aktualisierte `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` im Crate (sowie Vermerk in `TASKS.md`/`PROGRESS.log` bei Abschluss von `F1.4` / `F4.1`).

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- Kein Bench. Loom-Modell laut `PROGRESS.log` seit `WP-02a` grün.
- Umfang: ≈76 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.
