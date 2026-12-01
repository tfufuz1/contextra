# `contextra-testkit` — Live-Status-Board (`STATUS.md`)

> **Basis:** `HEAD 7c4f50b80` · **Stand:** 2026-12-01 · **Normativ:** [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2 inkl. `E-34`)
> Live-Board (1:1 synchron zu [`PLAN.md`](./PLAN.md)). Details, exakte `Datei:Zeile` und Gates stehen in `PLAN.md`.

## 1. Gesamtstand

- **Phase:** `R0`-Vorbereitung (`R0.2` Clippy-Entblockung, `R0.3a` Erasure-Entschlackung `E-34`, `R2.1` `KvPair`-Migration).
- **Verifiziert am `HEAD 7c4f50b80`:** Statische Code-Inspektion aller betroffenen Dateien (`src/`, `tests/`, `Cargo.toml`, `clippy.toml`).
- **Aktive Blocker:**
  1. **`G-02` (`R0.2`):** 5 Clippy-Fehler in `src/canary.rs:250`, `src/fault_vfs.rs:253` und `src/bench_support.rs:18,48,87` stoppen workspace-weites `cargo clippy`.
  2. **`E-DOC-04` (`R0.3a`):** `tests/invariant_coverage.rs:18` schlägt fehl (referenziert nicht existierende `13-contextra-testkit.md`); `pub mod crash_vfs` (`src/lib.rs:45-46`) hängt noch hinter `erasure-conformance`.
- **Nächster Meilenstein:** `WP-TK-01` (5 Clippy-Fixes in `R0.2`) → danach `WP-TK-02` (`R0.3a`).

---

## 2. Work-Package-Board (1:1 zu `PLAN.md`)

| WP-ID | Titel (Master-Phase) | Status | Owner/Lock | Scope (`Datei:Zeile`) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| **`WP-TK-01`** | 5 Clippy-Fehler beheben (`R0.2` / `G-02`) | `TODO` | – | `src/canary.rs:250`, `src/fault_vfs.rs:253`, `src/bench_support.rs:18,48,87` | – | `manual_contains`, `nonminimal_bool` & gezieltes `#[allow(clippy::disallowed_methods)]` in `bench_support.rs` umsetzen |
| **`WP-TK-02`** | `CrashVfs` entkoppeln, `invariant_coverage.rs` raus & Löschkern-Alignment (`R0.3a` / `E-34`) | `TODO` | – | `Cargo.toml`, `src/lib.rs:45-46`, `src/conformance/erasure_layer.rs:275-284`, `src/erasure_mocks.rs:554,630`, `src/erasure_model.rs:291`, `src/canary.rs:63,110`, −`tests/invariant_coverage.rs` | `WP-TK-01`, `contextra-ports`/`types` (`R0.3a`) | `invariant_coverage.rs` löschen, `crash_vfs` entkoppeln, `ScanTarget`→`ResolvedScope` & `ledger_index` bereinigen |
| **`WP-TK-03`** | `InMemoryStorageEngine` & `conformance::storage` auf `KvPair` (`R2.1` / `S-05`) | `TODO` | – | `src/in_memory_store.rs`, `src/conformance/storage.rs` | `WP-TK-02`, `contextra-ports` (`R2.1`) | Synchron mit `ports`/`store` auf `KvPair = (Bytes, Bytes)` + `(Vec<KvPair>, Option<Bytes>)` umstellen |
| **`WP-TK-04`** | Lock- & Test-Binary-Hygiene (`mocks.rs`, `R-9`) | `TODO` | – | `src/mocks.rs:138-218`, ggf. `Cargo.toml` | `WP-TK-01` | `TestMetricsSink` auf `parking_lot::Mutex` umstellen & `--no-default-features` prüfen |

---

## 3. Offene Übergaben / Handoff-Notizen

- `[2026-12-01] [Spec-Sync] [WP-TK-01]:` `bench_support.rs:18,48,87` verstößt gegen `clippy.toml` (`std::env::var`, `var_os`, `Instant::now`); `clippy.toml` bleibt unverändert, Ausnahme erfolgt ausschließlich lokal in `bench_support.rs` (`DEC-TK-03`, §8.3).
- `[2026-12-01] [Spec-Sync] [WP-TK-02]:` `D-34` Rev. 6 (`E-34`) behält `erasure_model`, `erasure_mocks`, `canary`, `gates`, `conformance::erasure_layer`, `tests/loom_erasure.rs` und `ReferenceModel::erase_key` (`src/reference_model.rs:245`, aktiv genutzt in `src/erasure_model.rs:326`). Nur `tests/invariant_coverage.rs`, das `crash_vfs`-Gate sowie `ScanTarget`/`ledger_index`-Altlasten entfallen.
- `[2026-12-01] [Spec-Sync] [WP-TK-02/04]:` Nach Löschung von `tests/invariant_coverage.rs` verbleiben 7 Dateien unter `tests/` (6 aktive Default-Binaries + 1 `#[cfg(loom)]`), konform mit `R-9` (≤ 8).
- `[2026-12-01] [Spec-Sync] [WP-TK-03]:` `InMemoryStorageEngine` implementiert `scan_bounded` aktuell nicht (erbt `CapabilityUnsupported` aus `ports`); in `WP-TK-03` gemeinsam mit `scan_prefix_bounded` auf `(Vec<KvPair>, Option<Bytes>)` ziehen.

---

## Regel für Kompaktheit
Abgeschlossene Detailnotizen nach `PROGRESS.log` verdichten; `STATUS.md` bleibt unter 80 Zeilen.
