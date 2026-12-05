# AGENTS.md — `contextra-mvcc`

> **Rev. 9 / `D-77`: Dieses Crate wird aufgelöst und geht in `contextra-store` auf.** Verbindlicher Plan: `crates/contextra-store/PLAN.md`. Bis zum Umzug gilt hier nur Fehlerbehebung mit rotem Test.

> Crate-spezifische Governance. Ergänzt `/AGENTS.md`. Bei Widerspruch gilt `docs/SPEC.md` §2: `docs/SPEC.md` → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra-mvcc` |
| Ring / Klasse / Status | Ring 0 / B / **stable** |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Erlaubte interne Abhängigkeiten | `contextra-ports`, `contextra-sync`, `contextra-types` (`capabilities.toml`) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-mvcc --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (aktuelles Board & Blocker)
3. `API.md` (externe Surface & Workspace-Konsumenten)
4. `SPEC.md` (`DEC-01`..`DEC-06`, Lock-Hierarchie `INV-LOCK-ORDER-1`, interne Schnittstellen)
5. `PLAN.md` (`WP-01`..`WP-03` mit exaktem File-Scope)
6. Erst danach gezielt betroffene `src/`-Dateien per `rg`/`read_file` lesen.

## 2. Harte Regeln
- **Kein Tokio / keine Async-Abhängigkeit (`DEC-01`):** `contextra-mvcc` bleibt rein synchron.
- **Zero-Panic & Determinismus:** Keine `unwrap`/`expect`/`panic!`/Slice-Indexierung `[]` im Produktionscode; Zeit ausschließlich über `Clock`, deterministische SSI-Entscheidungen (`tests/ssi_determinism_proptest.rs`).
- **Lock-Hierarchie (`INV-LOCK-ORDER-1`):** Niemals > 1 `TxBuffer`-Shard gleichzeitig sperren; Multi-Shard-Scans strikt `0..N-1`. Jede Änderung an Lock-Reihenfolge oder `SnapshotRegistry` erfordert Loom-Prüfung (`tests/loom_snapshot_registry.rs`).
- **Byte-Budget & Fail-Closed SSI:** `TxBuffer`-Budgets und `INV-MVCC-SSI-1` (0 % False Negatives bei Coarsening) sind Sicherheitsgrenzen.
- **Referenz-Tests:** `tests/history_anomaly_checker.rs`, `tests/ssi_write_skew.rs`, `tests/isolation_tests.rs`.

## 3. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update |
|---|---|
| Änderung an `pub`-API, Features, `Cargo.toml` oder Workspace-Importen | `API.md` (§2, §3) + `SPEC.md` (falls Invarianten betroffen) |
| Änderung an internen Modulen, Locks, `Atomic`-Ordering, `pub(crate)` oder neue `DEC-xx` | `SPEC.md` (§1–§5) |
| Start, Abschluss, Split oder Scope-Änderung eines WP / neue Schwachstelle | `PLAN.md` + `STATUS.md` (§2 Board, §3 Handoff) |

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`, `D-40`)

- **Keine Operation im Validierungs-/Commit-Pfad darf `O(Historie)` sein:** Jede Schleife über eine globale Struktur ist durch `range(snapshot_seq + 1..)` oder `range(prefix..)` begrenzt; Vollscans über `committed_writes`, `seq_index` oder `SequenceLog` sind verboten (Operationszähler-Test Pflicht).
- **Geordnete Strukturen:** `BTreeMap` für Read-/Write-Sets (Determinismus `R-3` **und** Bereichsabfragen); keine Per-Validierung-Allokation/Sortierung.
- **Zero-Copy-Keys:** Keys als `Bytes` übernehmen, nie `to_vec()` je Commit.
- **Atomics:** `Acquire`/`Release` statt `SeqCst`, sofern keine Totalordnung über mehrere Atomics nachgewiesen nötig ist (Begründung im Code-Kommentar).

## 4. Definition of Done (DoD)
Kein Task/PR ist abgeschlossen ohne:
1. `./scripts/verify.sh -p contextra-mvcc` (Exit-Code `0`, inkl. `clippy` & `fmt`)
2. Bei Änderungen an `snapshot.rs`-Synchronisation: `RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-mvcc --test loom_snapshot_registry --locked` grün
3. Synchron aktualisierte `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md`.
