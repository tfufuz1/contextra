# AGENTS.md — `contextra-store`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-store` |
| Ring / Klasse | Ring 1 / B |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-crypto`, `contextra-mvcc`, `contextra-ports`, `contextra-sys`, `contextra-types` |
| Features (`Cargo.toml`) | `block-cache-v2`, `default`, `docid-128`, `encryption-at-rest`, `fault-injection`, `inspect`, `legacy-wal-key`, `memory-only-storage`, `test-hooks` |
| Detailspezifikation | `docs/contextra-store_Ist-Soll-Spezifikation.md` (Rev. 5, konsolidiert) |
| Testbefehl | `cargo test -p contextra-store --locked` |

## Zweck und Module
Größtes Crate des Workspace. Module (Auswahl): `wal`, `memtable`, `sstable`, `compaction`, `manifest`, `lsm`, `erasure` (Verzeichnis `src/erasure/`), `fsync`, `io_budget`, `key_source`, `system_pressure`, `tenant_codec`, `scanner`, `io_seam`.
Umfang am HEAD: 143 Testdateien in `tests/` (141 Top-Level, `differential/`, `support/`) und 7 Benchmark-Dateien in `benches/`. Frühere Angaben („138 Tests, 6 Benchmarks“) zählten Dateien bzw. waren ungenau.

## Dokumentations-Synchronisation (Pflicht bei jeder Änderung)
Um Kontextverlust zwischen Sitzungen zu vermeiden, **müssen** folgende Crate-Dokumente bei jeder Code-Änderung synchron gehalten werden:
- **`API.md`**: Bei jeder Änderung an `pub`-Exporten, Foreign-Trait-Implementierungen, Feature-Flags oder externen Crate-Importen (`contextra-*`) aktualisieren.
- **`SPEC.md`**: Bei jeder Änderung an internen Modulgrenzen, Abhängigkeiten, Persistenzformaten, Lock-Reihenfolge (`INV-LOCK-ORDER-1`) oder Kern-Lebenszyklen (`open`, `commit`, `flush`, `close`, `erasure`) aktualisieren.
- **`PLAN.md`**: Bei Abschluss, Split oder Neupriorisierung von Arbeitspaketen (`WP-*`) sowie bei neuen Architekturentscheidungen aktualisieren.
- **`STATUS.md`**: Zu Beginn und Abschluss jedes Arbeitspakets den Task-Status, bekannte Blocker, Test-Ergebnisse und Übergabehinweise aktualisieren.

## Harte Regeln
- **Persistenzformate sind heilig.** SSTable Format V4 und das WAL-Format ändern sich nur mit expliziter Migration und Kompatibilitätstests. Feature `legacy-wal-key` hält die Altkompatibilität.
- **Crash-Konsistenz:** Jede Änderung am Schreibpfad (WAL, Flush, Manifest-Commit) braucht einen Crash- oder Fault-Injection-Test (Feature `fault-injection`, Muster `scrub_*` aus `durable-fs`).
- Das Manifest wird atomar committet. Kein Zustand ohne gültigen Manifest-Stand.
- Die HMAC-Kette im WAL darf nicht gelockert werden.
- Keine Sperren über `.await`. Lock-Scopes minimal halten.
- `#![forbid(unsafe_code)]` gilt in Produktion.

## Verifikation
- `cargo test -p contextra-store --locked`
- `cargo test -p contextra-store --features fault-injection --locked`
- `cargo bench -p contextra-store` (Regressionsbasis)

## Optimierungsfokus
Compaction-Strategie nach Lastprofil; Block-Cache-Treffer (Feature `block-cache-v2`); Bloom-Filter-Größen nach gemessener False-Positive-Rate; I/O-Budget unter Systemdruck.

## Bekannte Befunde
- **E-DOC-02:** `docs/SPEC.md` §0 verweist für Store noch auf die Implementierungsspezifikation; maßgeblich ist Rev. 5.
- **E-DOC-03:** Die Erasure-Quelle `docs/erasure/03-contextra-store.md` fehlt im Repo.
- **WP-S6a (`open` / `PendingDelete`):** `LsmStorage::open` (`src/lsm/recovery.rs`) führt `StoreErasureKernel::open_early` (inkl. `PendingDelete::drain_pending`) vor dem WAL-Verzeichnis-Listing aus, sodass vorgemerkte Alt-WALs nicht zwischen Listing und Replay gelöscht werden (`tests/recovery_pending_delete_ordering.rs`). `test_crash_kill_durability` ist damit 30/30 grün.
- **Offene Befunde aus WP-S6a-Verifikation:** `test_chaos_task_massacre` ist im 10-fach-Stresslauf weiterhin instabil; `--features fault-injection,inspect,legacy-wal-key,test-hooks` kompiliert `tests/failed_commit_seq_gap_restart.rs` wegen fehlendem `contextra_store::wal::FAIL_APPEND_FOR_TX` nicht; `cargo clippy --all-targets -- -D warnings` hat vorbestehende Lint-Fehler in `contextra-crypto`, `contextra-testkit` und `contextra-store` (nicht in WP-S6a).
