# AGENTS.md — `contextra-checkpoint`

> **Rev. 9 / `D-77`: Dieses Crate wird aufgelöst und geht in `contextra-store` auf.** Verbindlicher Plan: `crates/contextra-store/PLAN.md`. Bis zum Umzug gilt hier nur Fehlerbehebung mit rotem Test.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`/TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-checkpoint` |
| Ring / Klasse | Ring 1 / B |
| Reife (Manifest) | stable (siehe offene P0 in `STATUS.md`) |
| Unsafe | nein (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | `fault-injection` (leer, nur für das `--fault`-Gate) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Detailspezifikation | `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` in diesem Ordner |
| Testbefehl | `cargo test -p contextra-checkpoint --locked` (vollständiges Gate: `PLAN.md` §3) |

## 1. Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` — Locks, Warnungen
3. `API.md` — nur die Abschnitte zur berührten Oberfläche
4. `SPEC.md` — referenzierte `DEC-xx`, §3, §6, §7
5. `PLAN.md` — nur das eigene `WP-xx` und §3
6. erst dann die im WP genannten `src/`- und Testdateien (gezielt mit `rg`/`sed -n`)

## 2. Harte Regeln
Fortgeltend:
- Rollbacks sind deterministisch. Bei Panic und Drop greift der `CheckpointGuard`. Ein Guard setzt nie stillschweigend nichts zurück. **Präzisierung (`DEC-09`, Änderung):** „greifen“ heißt Orphan-Registrierung, kein Rollback in `Drop`; der IST-Code verletzt die Regel noch (`PLAN.md` F-08, F-09).
- Kein `unwrap` und kein `expect` im Produktionscode.
- **Geändert (`DEC-13`, `S-07`):** Die frühere Aussage „Hardlink-Klone prüfen Inodes“ beschreibt den IST-Code nicht. SOLL (`docs/SPEC.md` §6.7): ausschließlich `.sst`- und `MANIFEST`-Dateien (niemals `.tmp`), `sync_all` + `sync_dir`; Inode-Gleichheit wird per Unix-Test geprüft; Quell-/Zielüberlappung wird im Code abgewiesen; Cross-Device-Verhalten bleibt dokumentiert.
- Txid-Monotonie und Isolation sind getestet (`tests/txid_monotonicity_and_recovery.rs`, `tests/crash_recovery_and_tenant_isolation.rs`). Diese Tests dürfen nicht abgeschwächt werden. Ersetzung destruktiver Erwartungen nur nach `PLAN.md` §3.
- Manifest-Änderungen brauchen Fault-Injection (`tests/manifest_fault_injection.rs`).

Neu:
- Kein Aufruf von `StorageEngine::rollback_to_tx` (`DEC-01`; Aufhebung nur durch neue DEC nach `EXT-01`). IST noch verletzt bis WP-02 und WP-05.
- Neue oder geänderte Storage-Pfade werden zusätzlich gegen `LsmStorage` getestet (WP-10); Mocks allein sind kein Nachweis.
- Kein `parking_lot`-Guard über `.await`; Lock-Hierarchie `SPEC.md` §6.
- `Drop`: kein I/O.
- Persistenzformate (`API.md` §10) nur mit Migration, Fixture, Kompatibilitätstest.
- Keine eigene Lösch-/Erasure-Zusage für externe Checkpoints (`DEC-12`, `D-34` Rev. 6 — Checkpoints fallen unter `OutOfScopeExternalCopies`).
- Test-Konsolidierung nach `docs/SPEC.md` §4 (`R-9`: `autotests = false`, max. 4–8 Test-Binaries).
- Ein WP pro PR; nur Dateien aus dessen Scope. Scope-Erweiterung zuerst in `PLAN.md` + `STATUS.md`.

## 3. Synchronisations-Matrix (im selben PR)
| Auslöser | Pflicht-Update |
|---|---|
| `pub`-Item, Signatur, Fehler- oder Durability-Semantik, `Cargo.toml`, Workspace-Import, neuer/entfallener Konsument | `API.md` |
| Modul, `use crate::`-Kante, `pub(crate)`/`pub(super)`-Schnittstelle, Lock, Atomic, Zustandsmaschine, Invariante, Schlüsselformat | `SPEC.md` (Formate zusätzlich `API.md` §10) |
| WP begonnen, abgeschlossen, geteilt, Scope geändert | `PLAN.md` (bei Split/Scope) + `STATUS.md` |
| Neue Schwachstelle | `PLAN.md` §1 (neue `F-xx`) + `STATUS.md` |
| Neue Architekturentscheidung | neue `DEC-xx` in `SPEC.md` §1 |
| Neuer Beleg / externer Punkt | `SPEC.md` (`EV-xx` / `EXT-xx`) |
| Neue interne Kante | zusätzlich `capabilities.toml`, `docs/SPEC.md` §3.1, Anhang A |

Regeln: IDs werden nie neu vergeben. Überholte `DEC` bleiben stehen mit „ersetzt durch DEC-yy“. Ein Fakt hat einen kanonischen Ort: Signaturen `API.md`, Entscheidungen/Interna `SPEC.md`, Arbeit `PLAN.md`, Status `STATUS.md`. Ist ein `DEC` implementiert, werden in `API.md`/`SPEC.md` die IST-Angaben ersetzt und der Status in `SPEC.md` §1 je DEC nachgeführt.

## 4. Definition of Done
- [ ] Gate aus `PLAN.md` §3 **und** WP-Gate ausgeführt; im PR: was lief, was nicht, HEAD.
- [ ] Zugehörige `EV`-Reproduktion ist ein dauerhafter Test und war vor dem Fix rot.
- [ ] Matrix §3 vollständig bedient; IST/SOLL in `API.md`, `SPEC.md` aktualisiert.
- [ ] `STATUS.md` aktualisiert, Lock freigegeben.
- [ ] ID-Prüfung: jede referenzierte `DEC-/WP-/F-/EV-/EXT-`ID ist definiert.

Ein Task oder PR ist nicht abgeschlossen, solange Code, Tests, Lints und betroffene Dokumente nicht synchron sind.

## 5. Zweck, Module, Verifikation
- Module IST: `store`, `guard`, `manifest`, `meta`, `orphan`, `hardlink_cloner` (SOLL: `SPEC.md` §3).
- `cargo bench -p contextra-checkpoint --locked`
- Systematischer Crash-Test: `tests/checkpoint_systematic_crash.rs`.
- Toolchain: `export RUSTUP_TOOLCHAIN=stable` (`CLAUDE.md` §3); Clippy mit `--no-deps`, solange `contextra-types` unter neuerem Clippy fehlschlägt.

## 6. Optimierungsfokus
Reihenfolge: Datensicherheit (P0) vor Leistung. Hardlinks statt Kopien beibehalten. Blake3-Parallelisierung zurückgestellt (`PLAN.md` F-20). Optimierungen nur mit Benchmark-Baseline.

## 6a. Performance-Regeln (Rev. 7, Erratum `E-43`, `D-38`)

- **Benches mit konstantem Zustand:** Keine über Iterationen wachsenden Namen/Indizes; Setup per `iter_batched`.
- **Einmal serialisieren:** Manifest-Checksumme über genau die gespeicherten Bytes; keine Doppel-Serialisierung großer Metadaten.

## 7. Bekannte Befunde
Offen, inklusive P0: `PLAN.md` §1. (Ersetzt den früheren Eintrag „Keine am HEAD offen“.)
