# AGENTS.md — `contextra-engine`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Governance. Ergänzt `/AGENTS.md`. Bei Widerspruch gilt `docs/SPEC.md` §2: `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra-engine` |
| Ring / Klasse / Reife | Ring 3 / C / beta |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (`docs/SPEC.md` §3.1) | `contextra-checkpoint`, `contextra-graph`, `contextra-mvcc`, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector` |
| Features (SOLL) | `default = []`, `reranking`, `background-maintenance`, `entity-extraction`, `auto-extraction-opt-out`, `graph-connectivity-health`, temporär `commit-v2` |
| Konsumenten | Übergangsweise `contextra-db` (Entfernung `F3.1/F3.3`, `D-28`), danach direkt `contextra`, `contextra-bench` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-engine --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (Board, Blocker, Handoffs)
3. `API.md` (nur wenn `pub`-Fläche, Deps oder Konsumenten betroffen)
4. `SPEC.md` (`DEC-xx`, Modul-/Lock-/Recovery-Modell; nur betroffene Abschnitte)
5. `PLAN.md` (nur das eigene `WP` + Dateibesitz-Tabelle §2)
6. Erst dann gezielt `src/`-Dateien aus dem Scope des `WP` per `rg` / `read_file` mit Zeilenbereichen.

## 2. Harte Regeln
- **Fail-closed & 0 Panics (`R-1`):** Keine `unwrap`/`expect`/`panic!`/`indexing_slicing` im Produktionscode; Recovery (`reconcile_intents`) bricht bei jedem Lese-/Parse-/Schreibfehler mit `Err` ab.
- **Vorwärts-Commit (`DEC-01`/`DEC-04`):** Nach dem Store-Commitpunkt keine Kompensation und keine Index-Löschung im Fehlerpfad; Finalisierung cancel-sicher via `TaskTracker`.
- **Ehrliche Löschung (`D-34` Rev. 6, `docs/SPEC.md` §5):** `src/erasure/*` und `erasure_worker.rs` bleiben als schlanker Löschkern erhalten; `LicenseGate` und `ErasureProfile::Regulated` entfallen. `delete` atomar (Retire), `erase` über `StoreErasureKernel` + `LayerRegistry` (`TextErasure`/`HnswErasure`/`GraphErasure`), `drop_collection` über `drop_collection_with_erasure` (`D-06`), `compact()` explizit.
- **Einheitlicher Mandanten-Keyspace (`D-37`):** `TenantId::DEFAULT = TenantId(1)` (`TenantId(0)` bleibt `TenantId::SYSTEM`); `collection()` delegiert an `collection_for_tenant(..., TenantId::DEFAULT)`; alle Keys unter `t:{tenant_id}:`.
- **Locks (`DEC-14`):** Hierarchie `L0 collections` < `L1 consolidation_guard` < `L2 kv_locks (lock_many_sorted)` < `L3 parking_lot-Blätter` (L3 nie über `.await`).
- **Query-Hot-Path (`docs/SPEC.md` §8.2):** `PinGuard` vor Signalen, `FilterIndex` (`RoaringBitmap`), `Vector ∥ Text`, gewichtetes RRF (`60.0 / 1.0 / 0.65 / 0.35`), exakt 1× Hydration nach RRF, `supersedes` unter `seq` (nie `u64::MAX`).
- **Id-Vergabe:** Nur über `TxAllocator` (`INV-E8`).
- **Persistenzformate:** Änderungen an `CommitIntent`, Intent-Keys, `__meta:dimension`, `__col_idx:` oder Export-Schema `1.0` nur additiv mit Migration + Fixture + Test.

## 3. Synchronisations-Trigger-Matrix (Pflicht im selben PR)
| Änderung | Pflicht-Update |
|---|---|
| `pub`-Symbol, `Cargo.toml` (Deps/Features), Workspace-Importe, Konsumenten | `API.md` (§2, §3, §4) |
| Interne Module, Locks, Atomics, Invarianten, `pub(crate)`-Schnittstellen, Intent-/Recovery-Ablauf | `SPEC.md` (§2–§5) |
| Neue Architekturentscheidung (`DEC-xx`) | `SPEC.md` §1 + Verweise in `PLAN.md`/`API.md` |
| Start, Abschluss, Split oder Scope-Änderung eines `WP`; neue Schwachstelle | `PLAN.md` (§1–§3) **und** `STATUS.md` (§2, §3) |
| Änderung außerhalb des Crates (`capabilities.toml`, `docs/SPEC.md`) | Erratum in `docs/SPEC.md` Anhang A + Handoff in `STATUS.md` |

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`, `D-44`)

- **Ein Snapshot, parallele Signale:** `seq` einmal pinnen; Vektor- und Textsignal per `tokio::join!`; kein `.await` auf Zählerabfragen im Query-Pfad (`AtomicU64`).
- **Kandidaten sind `(DocId, f32)`:** Keine Hydration und keine Metadaten-Auswertung vor RRF; Filter ausschließlich über `FilterIndex`-Bitmaps.
- **Genau 1× Hydration** über `multi_get_at` für die Top-k.
- **Latenzbudget ist Gate:** Änderungen am Query-Pfad zeigen `hybrid_query_bench` p50/p99 + Allokationen vorher/nachher.

## 4. Definition of Done (DoD)
Ein Task/PR gilt erst als abgeschlossen, wenn:
1. `./scripts/verify.sh -p contextra-engine` (inkl. `cargo fmt --all --check`, `cargo clippy -p contextra-engine --all-targets -- -D warnings`, `cargo test -p contextra-engine --all-features --locked`) grün ist (bei Port-/Typ-Änderungen `--workspace`).
2. Das Verifikations-Gate des `WP` (`PLAN.md` §3) erfüllt und belegt ist (inkl. Crash-/Fault-Injection-Test bei Commit-/Recovery-/Drop-Änderungen).
3. `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` synchron aktualisiert sind.
