# SPEC.md — `contextra-db` (intern, **Rückbau-Spezifikation `D-28`**)

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.1, §3.2, §9 `R2.4`, `D-28`) · Ring 3 / Klasse C · `#![forbid(unsafe_code)]`.
> Extern: `API.md` · Rückbau-Plan: `PLAN.md` · Live: `STATUS.md`.

## 1. Architektur-Entscheidungen (`DEC-xx`)

- **DEC-01 (Auflösung des Crates, `D-28`):** `crates/contextra-db/` (2.089 LOC) ist ein reiner Re-Export-Shim ohne eigene Storage-/Index-Verantwortung. In Phase `R2.4` wird das Crate vollständig aus dem Workspace entfernt (`git rm -r crates/contextra-db/`). `contextra` und `contextra-bench` hängen direkt von `contextra-engine` ab.
- **DEC-02 (Entfernung toter Adaptions- & Vault-Module):** Die Module `homeostat.rs`, `pid_latency_controller.rs`, `multistep.rs` und `volatile_vault.rs` sind nicht Teil der produktiven RAG-Pipeline in `docs/SPEC.md` §7 und entfallen mit der Crate-Löschung (`D-28`, `D-30`). *(Prüfpflicht vor Löschung: `contextra/src/query_rewriter.rs` nutzt `contextra_db::QueryRewriter` — dieser Trait wird vor Löschung in `contextra-ports` oder direkt in `contextra` verortet.)*
- **DEC-03 (Test-Migration & Konsolidierung, `D-28` + `R-9`):** Erhaltenswerte Integrationstests aus `crates/contextra-db/tests/` (insbesondere zu Hybrid-Suche, Collection-Lifecycle, Multi-Tenancy) werden vor dem `git rm` nach `crates/contextra/tests/` verschoben und dort gemäß `R-9` auf maximal 4–8 Test-Binaries konsolidiert. Redundante Tests zu `homeostat`/`pid`/`volatile_vault`/`erasure`/`diskann` entfallen.

## 2. Modul- & Abhängigkeitsgraph (IST bis `R2.4`)

| Modul (`src/…`) | Verantwortung (IST) | Interne Imports | Interne Exporte | Verboten |
|---|---|---|---|---|
| `lib.rs` | `prelude`, `advanced`, Root-Re-Exports | `homeostat`, `multistep`, `pid_latency_controller`, `volatile_vault` | `pub` (`API.md`) | Neue Geschäftslogik |
| `homeostat.rs` | PID-Kandidatenpool-Regulierung | – | `pub` | Erweiterung (entfällt `D-28`) |
| `pid_latency_controller.rs` | Latenzbudget-PID-Regler | – | `pub` | Erweiterung (entfällt `D-28`) |
| `multistep.rs` | Multi-Step-Retrieval-Wrapper + `QueryRewriter` | – | `pub` | Erweiterung (entfällt `D-28`) |
| `volatile_vault.rs` | Ephemerer Vault (`#[cfg(feature = "volatile-vault")]`) | – | `pub` | Erweiterung (entfällt `D-28`, `D-30`) |

**Verbotene Abhängigkeiten:** Keine Rückwärtskanten nach Ring 4 (`contextra`, `contextra-mcp`); keine neuen internen oder externen Abhängigkeiten.

## 3. Daten-Ownership & Zustandsmaschinen
- `contextra-db` besitzt **keine** eigenen persistenten Datenstrukturen, keine WAL/SSTable-Handles und keine Hintergrund-Worker.
- Alle `Contextra`- und `Collection`-Handles werden 1:1 aus `contextra-engine` durchgereicht.

## 4. Concurrency-, Lock- & Durability-Modell
- Keine eigenen Locks oder Atomics im Shim-Pfad (`lib.rs`).
- Alle Concurrency-, Lock- (`DEC-14` in `contextra-engine`) und Durability-Garantien (`MFW4`, `fsync`) stammen unverändert aus `contextra-engine` und `contextra-store`.

## 5. Interne Schnittstellentabelle
| Komponente | Datei | Schnittstelle | Invarianten | Aufrufer |
|---|---|---|---|---|
| Facade-Shim | `src/lib.rs` | `pub mod prelude`, `pub mod advanced` | 1:1 Pass-through an `contextra_engine` | `crates/contextra`, `crates/contextra-bench` |
| QueryRewriter-Port | `src/multistep.rs` | `pub trait QueryRewriter` | Wird vor Löschung nach `contextra`/`contextra-ports` migriert (`DEC-02`) | `crates/contextra/src/query_rewriter.rs` |
