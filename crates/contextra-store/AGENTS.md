# AGENTS.md — `contextra-store`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`/TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `crates/contextra-store` / Ring 1 / B / beta |
| Unsafe | nein (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (Soll, `docs/SPEC.md` §3.1) | `contextra-crypto`, `contextra-mvcc`, `contextra-ports`, `contextra-sync`, `contextra-sys`, `contextra-types` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `RUSTUP_TOOLCHAIN=stable cargo test -p contextra-store --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (aktuelle Blocker, Locks, WP-Status)
3. `API.md` (nur bei Änderungen an `pub`-Schnittstelle, Features oder Konsumenten)
4. `SPEC.md` (nur relevante `DEC-xx`, Lock-Register §4.1, Schnittstellentabelle §5)
5. `PLAN.md` (nur dein zugewiesenes `WP-xx` + Scope-Grenzen)
6. Erst danach gezielt relevante `src/`-Dateien per Suche/Line-Range lesen (nie blind ganze Dateien > 200 Zeilen laden).

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
| --- | --- |
| `pub`-API, Re-Exports in `lib.rs`, `Cargo.toml` (Features/Deps), Workspace-Importe | `API.md` |
| Interne Module, `pub(crate)`-Signaturen, Locks/Atomics, Invarianten, Persistenzformate | `SPEC.md` |
| WP-Abschluss, Split, Scope-Änderung oder neue Schwachstelle | `PLAN.md` **und** `STATUS.md` |
| Neue Architekturentscheidung | Neue `DEC-xx` (fortlaufend) in `SPEC.md` §1 |

## 3. Harte Regeln
- **Persistenzformate sind heilig:** WAL (`MFW3`/`MFW2`), SSTable V4 (`MFSX`/`MFST`), Manifest v2 (`CMAN`/`MFMN`) und Tenant-Präfix `t:<tenant>:` ändern sich nur mit Migration, Golden-Fixture und Kompatibilitätstest.
- **Durable-Write & Poison (`R-4`):** Temp-Datei `.{ziel}.{pid}.{zähler}.tmp` → `write_all` → `sync_all` → `rename` → `sync_dir`. Nach fehlgeschlagenem `fsync` ist der Handle irreversibel `Poisoned`.
- **Crash-Tests:** Jede Änderung an WAL, Flush, Manifest, Rename oder `fsync` braucht einen Crash-/Fault-Injection-Test (`--features fault-injection,test-hooks`).
- **Lock-Hierarchie (`INV-LOCK-ORDER-1`, `R-5`):** Strikt `SPEC.md` §4.1 einhalten (`flush 190 < commit 200`, `intent 990` als Blatt); keine Sync-Guards über `.await`.
- **Schlanker Löschkern (`D-34` Rev. 6, Erratum `E-34`):** `StoreErasureKernel` (`src/erasure/{mod,journal,gate,filter,pending,purge_lsm}.rs`) bleibt als Kern erhalten (~1 ns Fast-Path); in `WP-E0` (`F1.2`) entfallen nur `erasure/ledger.rs` (`StoreLedger`), `lsm/fence.rs` (`FlushPurgeFence`) und das alte `src/scanner/`-Duplikat, während `KernelStoreScanner` (`K-51`), lazy/≤ 64 KiB Journal-Reserve und dynamische `expected_layers` gefixt werden.
- **Keine Panics / kein `unsafe`:** `#![forbid(unsafe_code)]`, `unwrap_used`/`expect_used`/`panic`/`indexing_slicing = deny`.

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`, `D-41`/`D-42`)

- **Kein kryptographischer Hash im Hot Path:** MemTable-Sharding und Bloom nutzen XXH3 (`twox-hash`); BLAKE3 ausschließlich für Integrität (`R-8`). Persistente Hash-Wahl wird über `bloom_hash_id` im SSTable-Footer (V5) codiert — nie implizit.
- **Kein Thread-Hop im Lesepfad versiegelter SSTables:** Kein `spawn_blocking` für Block-Reads; versiegelte Dateien über `contextra_sys::SealedMap` (zero-copy `Bytes`), Test-VFS über synchrones `read_at`. Schreibpfade bleiben ausnahmslos über `Vfs`.
- **`INV-SEAL-1`:** Eine gemappte SSTable wird nie in-place verändert oder gekürzt; Entfernen nur per `unlink` nach `BlockCache::evict_file` + Drop aller Reader.
- **Performance-PRs** enthalten Criterion-Vorher/Nachher der betroffenen `redb_comparative_bench`/`sstable_bench`/`memtable_bench`-Messungen (Median, CV < 15 %).

## 4. Definition of Done (DoD)
Ein Task/PR gilt erst als abgeschlossen, wenn **alle** Punkte erfüllt sind:
1. Code im zugewiesenen `WP`-Scope sauber implementiert (keine stillen Scope-Überschreitungen).
2. `cargo fmt --all --check`, `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings` und `cargo test -p contextra-store --locked` (inkl. betroffener Feature-Matrix-Zeilen wie `fault-injection,test-hooks`) grün.
3. Bei `pub`/Port-Änderung: `cargo check --workspace --locked` grün.
4. `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` gemäß Trigger-Matrix synchronisiert.
5. Ehrlicher Prüfbericht (ausgeführte vs. nicht ausgeführte Checks).
