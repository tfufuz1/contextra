# `contextra-checkpoint` — Disjunkte Implementierungs- & Optimierungsspezifikation (`PLAN.md`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis:** `HEAD b792f7f32` (Detail-Analyse `7c4f50b80`)
> **Normative Basis:** [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2 inkl. Erratum `E-34`: §3.1, §3.2 #5, §4 `R-1`/`R-3`/`R-4`/`R-8`/`R-9`, §5 `D-34` Rev. 6, §6.5 `S-07`, §9), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) (Rev. 6), [`capabilities.toml`](../../capabilities.toml), [`TASKS.md`](../../TASKS.md).
> **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** [`docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`](../../docs/contextra-fehlerinventar-und-implementierungsspezifikation.md) (`D-08`, `G-04`, `M-07`), [`docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`](../../docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md) (`P-06`, `WP-11/12`).
> **Crate-Spezifikation & Status:** `SPEC.md` (`DEC-01`..`DEC-16`, `EV-01`..`EV-16`, `EXT-01`/`EXT-03`..`EXT-06`) · `API.md` · `STATUS.md` (1:1 synchron).
> **Master-Zuordnung (`TASKS.md`):** `WP-04` (`S-07` Cloner) + Index-Rebuild-Restore-Vertrag (`WP-05`/Engine) = **`F1.5`** · `WP-09` (`autotests = false`, doppeltes `serde_json` raus) = **`F0.5`/`R-9`** · `WP-10` Migration (`contextra-db` → `crates/contextra/tests/`, `D-28`) = **`F3.1/F3.3`**.
> **Standard-Gate:** `cargo fmt --all --check && cargo clippy -p contextra-checkpoint --all-targets -- -D warnings && cargo test -p contextra-checkpoint --locked`

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-checkpoint` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-04`, `M-07` · `SPEC` §3.2 #5, §4 `R-1`/`R-9` | `autotests = false` (`Cargo.toml:8`, `[[test]] = 1` `integration.rs` ab `faa991a9d` umgesetzt); doppeltes `serde_json` & tote `src/{guard,meta,orphan}/tests.rs` (79 Test-Panics in `G-04`, `0` in Produktion) bereinigen | `WP-09` | `F0.5` |
| `SPEC` §3.2 #2, §5, `D-34` Rev. 6 (`E-34`) | Keine `CheckpointErasure`-Schicht / `CheckpointTaintPolicy` (Checkpoints = `OutOfScopeExternalCopies`); optionales `gate` bleibt ohne Erasure-Garantie | `WP-05`, `WP-07` | `F1.2` |
| Fehlerinventar `D-08` · Audit `P-06`, `WP-11/12` · `SPEC` §6.5 `S-07` | `hardlink_cloner.rs`: nur `.sst`+`MANIFEST` (keine `.tmp`), `sync_all`/`sync_dir`, `wal_tail_offset` verdrahten, toter `#[cfg(feature = "mvcc")]`-Block (`:50-55`) raus; `restore_checkpoint` Index-Rebuild-Restore-Vertrag + `CheckpointTxAllocator` + `Orphan`-`Vfs`-Write + `barrier::apply` | `WP-01`–`WP-08` | `F1.5` |
| `SPEC` §3.2 `D-28` | `LsmStorage`-Restore-Integrationstest von `contextra-db` nach `crates/contextra/tests/` umziehen | `WP-10` | `F3.1/F3.3` |

---

## §1 Baseline & Evidenz (`HEAD b792f7f32`, Detail-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: Commit `faa991a9d` hat `Cargo.toml:8` auf `autotests = false` gestellt und `tests/integration.rs` gebündelt; `serde_json`-Deduplizierung, tote `src/*/tests.rs` (`WP-09`) und `WP-01`–`WP-08`/`WP-10` bleiben offen.)*

1. **Test-/Clippy-Baseline (verifiziert aus `SPEC.md` `EV-16`, `STATUS.md`):**
   Crate-Tests, `cargo clippy -p contextra-checkpoint --all-targets --locked --no-deps -- -D warnings` und `cargo bench -p contextra-checkpoint --no-run` sind grün, **decken die P0-Befunde `EV-01`..`EV-14` jedoch nicht ab**, da alle Crate-Tests gegen `InMemoryStorageEngine` / `VersionedMockStorage` statt `LsmStorage` laufen.
2. **Panic-Oberfläche (`G-04`, verifiziert am `HEAD 7c4f50b80`):**
   Das Fehlerinventar (`logs/038_panic_flaeche.log`) weist `checkpoint = 79` Panic-Stellen im „Nicht-Test-Code“ aus. Ein direkter Audit am `HEAD 7c4f50b80` belegt: **0** `.unwrap()`/`.expect()`/`panic!()` liegen im Produktionspfad von `src/*.rs`; alle 79 Treffer stammen aus Inline-`#[cfg(test)]`-Modulen (`meta.rs:118+`, `manifest.rs:103+`, `guard.rs:503+`, `orphan.rs:656+`) sowie den Testdateien `src/{guard,meta,orphan,store}/tests.rs` (die der alte `contextra_bench_all.py`-Scanner fälschlich mitzählte, vgl. `F1.4` / §8.2; `src/{guard,meta,orphan}/tests.rs` werden zudem in `WP-09` nach Fallabgleich gelöscht).
3. **Verifizierte P0/P1-Befunde am `HEAD 7c4f50b80`:**
   - **Destruktiver Restore (`EV-01`..`EV-03`):** `store.rs:791` (`restore_checkpoint`), `store.rs:901` (`recover_orphaned_checkpoints`), `store.rs:1022` (`Checkpoint::restore`, zusätzlich ohne `write_lock` und Barriere) und `guard.rs:397,462` rufen `StorageEngine::rollback_to_tx` auf, was mit `LsmStorage` zu Checkpoint-Verlust und `WalTruncationDetected` beim Reopen führt (`EXT-01` in `contextra-store`).
   - **Cloner (`D-08`, `S-07`, `EV-05`, `EV-06`):** `src/hardlink_cloner.rs:221-228` klont neben `.sst` auch `*.tmp` und alles mit `.sst` im Namen (ohne `MANIFEST`), fehlt `sync_all`/`sync_dir`, löscht bei `source_dir == target_dir` Quelldateien (`:235-237`), prüft `code == 18 || code == 17` plattformblind (`:288`), setzt `wal_tail_offset` immer auf `None` (`:138,271`) und enthält toten `#[cfg(feature = "mvcc")]`-Code (`:50-55, 58-59`), `#![allow(unexpected_cfgs)]` (`:22`) sowie `#[cfg(loom)] mod fs` (`:64-113`).
   - **Index/TxId/Orphan/Manifest (`EV-04`, `EV-07`..`EV-14`):** `CheckpointIndex` (`store.rs:84-132`) überschreibt bei gleicher `seq_no`; `list_checkpoints` (`store.rs:736-741`) & `get_checkpoint_internal` (`:698`) mutieren ohne `write_lock`; `allocate_tx` (`store.rs:414-434`) kollidiert zwischen Namespaces und bei HWM-Writes; `orphan.rs::flush_orphan_registry` ignoriert `Vfs` und nutzt nicht-atomares Schreiben; `store.rs:691-697, 724-730` fällt bei Manifest-Fehlern ungeprüft auf `CheckpointMeta` zurück.
4. **Build-/Manifest-Hygiene (`R-9`):**
   `Cargo.toml:22,27` deklariert `serde_json` doppelt (`[dependencies]` und `[dev-dependencies]`); `tests/` enthält **14 separate Testdateien** ohne `autotests = false`.
5. **Ehrliche Löschgrenze (`D-34` Rev. 6 / `E-34`):**
   `contextra-checkpoint` besitzt **keine** `CheckpointErasure`-Schicht und keine `CheckpointTaintPolicy`; Checkpoints und Hardlink-Klone fallen bei `erase()` unter `ErasureException::OutOfScopeExternalCopies`. `store.rs:257, 770, 799-810` (`gate: Option<Arc<dyn ReadGate>>`) bleibt rein optional ohne Erasure-Vertrag.

---

## §2 Schwachstellen- & Optimierungsmatrix

*(Klassen: C Correctness · S Crash-Safety · N Concurrency · P Performance · K Kopplung/API · T Testlücke)*

| ID | Komponente | IST-Schwachstelle (Beleg) | Kl. | Maßnahme → Trade-off | Prio | MSA-Ref / `TASKS.md` | WP |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **F-01** | Restore (`store.rs:791,901,1022`, `guard.rs:397,462`) | `rollback_to_tx` auf `LsmStorage` löscht Checkpoints, Reopen `WalTruncationDetected` (`EV-01`..`EV-03`) | C,S | `DEC-01` (`barrier::plan`/`apply`) → kein destruktives Time-Travel in `checkpoint`; Index-Rebuild-Vertrag `S-07` in `Contextra::restore_checkpoint` | **P0** | §6.5 `S-07` / `F1.5` | `WP-02`, `WP-05` |
| **F-02** | Port-Restore (`store.rs:1020-1026`) | `Checkpoint::restore` ohne `write_lock` und Barriere (`EV-02`) | C | `DEC-02`: ein Pfad durch `write_lock` + `barrier::plan` | **P0** | `DEC-02` | `WP-05` |
| **F-03** | Cloner (`hardlink_cloner.rs:235-237`) | Gleiches Quell-/Zielverzeichnis löscht Quelldateien (`EV-05`) | S | `DEC-13`: Pfad-Kanonisierung + In-einander-Prüfung vor Mutation | **P0** | §6.5 `S-07` / `F1.5` | `WP-04` |
| **F-04** | TxId (`store.rs:143-219, 414-434`) | Wiederverwendung HWM-ID (`INTERNAL_BASE + new_hwm`) & Namespace-Kollision (`EV-10`..`EV-12`) | C,N | `DEC-03`: `CheckpointTxAllocator` (Block 16, globaler Key) → mehr HWM-Writes | **P0** | `DEC-03` | `WP-06` |
| **F-05** | Index (`store.rs:84-132`) | `by_seq: u64 → Meta` überschreibt bei gleicher `seq_no` (`EV-04`) | C | `DEC-05`: `by_name` Primärschlüssel + `BTreeMap<u64, BTreeSet<String>>` | **P0** | `DEC-05` | `WP-05` |
| **F-06** | Orphan (`orphan.rs`) | `flush` umgeht `Vfs`, nicht atomar; korrupte Datei wird stiller Leerzustand (`EV-07a/b`) | S | `DEC-08`: ein `write_snapshot` über `Vfs::write_atomic` / temp+`sync_all`+`rename`+`sync_dir`, `.corrupt-`Quarantäne | **P0** | `R-4`, `DEC-08` | `WP-03` |
| **F-07** | Recovery (`store.rs:892-918`) | Löscht blockierte Orphans (`EV-08`) und fremde Namespaces | C | `DEC-11`: `retained_checkpoints`, Namespace-Filter, absteigend, `last_tx` je Eintrag | **P0** | `DEC-11` | `WP-05` |
| **F-08** | Guards (`guard.rs`) | `take()` vor `.await` verliert Zustand bei Err/Cancel (`EV-08`) | C | `DEC-09`: `take()` erst nach `Ok`, sonst `Drop` → Orphan | **P1** | `DEC-09` | `WP-02` |
| **F-09** | Guard-/Store-Konstruktoren (`guard.rs`, `store.rs:270,297,335`) | Private Registries verlieren Orphans (`EV-07c`); CWD-Dateipfade | C,K | `DEC-10`: `#[deprecated]` + Error-Log bei privater Registry | **P1** | `DEC-10` | `WP-02`, `WP-07` |
| **F-10** | Pins (`store.rs:305-332, 552-562`) | Nach Reopen kein Schutz; Overwrite bei gleicher `seq_no` leckt | C | `DEC-05`, `DEC-07`: `repin_all` beim Öffnen, Overwrite entpinnt Vorgänger | **P1** | `DEC-07` | `WP-05`, `WP-07` |
| **F-11** | Index-Concurrency (`store.rs:698, 736-741`) | Mutation in `list_checkpoints`/`get_checkpoint_internal` ohne `write_lock` | N | `DEC-06`: `*_locked`-Helfer unter `write_lock` | **P1** | `DEC-06` | `WP-05` |
| **F-12** | Schlüssel (`store.rs:147,176,655,720`) | `__sys_tx_counter__` kollidiert, Namespace mit `:`/`/` bricht Prefix (`EV-13`, `EV-14`) | C | `DEC-04`: `keys.rs`, Präfix `__sys_` verboten, exakter Key-Skip | **P1** | `DEC-04` | `WP-06` |
| **F-13** | Manifest (`store.rs:153-159, 691-697, 724-730`) | Fail-open-Fallback auf ungeprüfte `CheckpointMeta` | C | `DEC-14`: zentrales `manifest::decode_entry` fail-closed | **P1** | `DEC-14` | `WP-08` |
| **F-14** | Orphan-Concurrency (`orphan.rs`) | Lost Update über `is_dirty` bei parallelen Writern/Clear | N | `DEC-08`: `Mutex<State { pins, checkpoints, generation }>` + `io_lock` | **P1** | `DEC-08` | `WP-03` |
| **F-15** | Cloner (`hardlink_cloner.rs:50-59,138,221-228,288`) | Klont `*.tmp` statt `MANIFEST`, kein `sync_all`/`sync_dir`, `wal_tail_offset = None`, `errno 17`, toter `mvcc`/`loom`-Code | S,C | `DEC-13` + `S-07`: nur `.sst` + `MANIFEST`, `sync_all`/`sync_dir`, `wal_tail_offset` verdrahten (`D-08`), `cfg(unix)`/`cfg(windows)` | **P0** | §6.5 `S-07` / `F1.5` | `WP-04` |
| **F-16** | Drop (`store.rs:645-648`) | Unpin-Fehler nach Delete lässt Cache stale | C | `DEC-15`: erst Index entfernen, dann unpinnen; Fehler → Pin-Orphan + `Err` | **P1** | `DEC-15` | `WP-05` |
| **F-17** | Integrationstests | Kein `LsmStorage`-Restore-Test; Mocks verdecken `F-01` (`EV-01`) | T | LSM-Integrationstest (`contextra-db` → wandert in `F3.1/F3.3` nach `crates/contextra/tests/`, `D-28`) | **P0** | `D-28` / `F3.1/F3.3` | `WP-10` |
| **F-18** | Hygiene, `G-04`, `R-9` | Tote `src/{guard,meta,orphan}/tests.rs` (verfälschen `G-04` auf 79 Stellen), doppeltes `serde_json` (`Cargo.toml:22,27`), 14 Test-Binaries | K | `DEC-16`, `R-9`: doppeltes `serde_json` raus, `autotests = false` (≤ 8 Binaries), tote Testdateien abgleichen & löschen | **P1** | §3.2 #5, §4 `R-1`/`R-9` / `F0.5` | `WP-09` |
| **F-19** | List/Load (`store.rs:714, 945`) | `load_checkpoint`-Miss & `restore` scannen Namespace voll | P | Erst messen (`benches/checkpoint_bench.rs`), keine Optimierung ohne Baseline | **P2** | §8.3 / `F4.1` | `WP-09` |
| **F-20** | Blake3 | Paralleles Hashen kleiner Manifeste | P | **Verworfen**, bis Profil Gegenteil zeigt | **P2** | – | – |
| **F-21** | `with_clock` (`store.rs:455`) | Stille Clock-Divergenz bei geteilter Registry | C | `tracing::warn!` bei `Arc::get_mut == None` | **P2** | `R-3` | `WP-07` |

---

## §3 Kapselung & Invarianten

1. **Ring, Klasse & erlaubte Abhängigkeiten (`docs/SPEC.md` §3.1, `capabilities.toml:26-37`):**
   - **Ring 1 / Klasse B**, `unsafe_island = false` (`#![forbid(unsafe_code)]`, `#![deny(dead_code)]` in `src/lib.rs:1,35`).
   - **Erlaubte interne `[dependencies]`:** ausschließlich `contextra-ports` und `contextra-types` (Dev-Only: `contextra-testkit`). Kein `contextra-mvcc`, kein `contextra-store` in `[dependencies]` oder `[dev-dependencies]`.
   - **Ehrliche Löschsemantik (`D-34` Rev. 6 / `E-34`, `DEC-12`):** Keine `CheckpointErasure`-Schicht; Checkpoints/Klone sind `OutOfScopeExternalCopies`. `with_gate` (`store.rs:464`) bleibt rein optional ohne Erasure-Garantie.
2. **Zero-Panic (`R-1`) & Determinismus (`R-3`):**
   - **0** Panics im Produktionscode (auch nach `G-04`-Prüfung bestätigt); kein `[]`-Indexing.
   - Zeit ausschließlich über `Clock`-Port; `orphan.rs:105-108` (`monotonic_timestamp_ms` mit `SystemClock::new()`) und private Store-Defaults werden über `#[deprecated]` bzw. injizierte `Clock` eingedämmt.
3. **Lock-Hierarchie (`SPEC.md` §6, streng absteigend):**
   `1. store.write_lock (tokio::sync::Mutex)` → `2. allocator.hwm_lock (tokio::sync::Mutex)` → `3. StorageEngine-Locks` → `4a. registry.io_lock` / `4b. store.index (parking_lot::RwLock, nie über .await)` → `5. registry.state (parking_lot::Mutex, nie über .await)`.
   - `recover_orphaned_pins` hält in `SOLL` Rang 1 (`write_lock`). `Guard::drop()` erwirbt nur Rang 5 (kein Disk-I/O in `Drop`).
4. **Invarianten (`DEC-01`..`DEC-16`):**
   - `I-1`: `rg "rollback_to_tx\(" crates/contextra-checkpoint/src --glob '!**/tests*'` = 0 Treffer.
   - `I-3`: Jede ausgegebene oder für HWM benutzte interne `TxId` wird je `StorageEngine` nie erneut verwendet.
   - `I-5`: `pins_des_crates(seq) == |by_seq[seq]|` nach jeder abgeschlossenen Operation.
   - `I-13`: Kein Dateisystemschreiben unterhalb von `source_dir` im Cloner; ausschließlich `.sst` und `MANIFEST` (nie `*.tmp`), `sync_all` + `sync_dir` (`R-4`, `S-07`).

---

## §4 DAG & Cross-Crate-Schnittstellen

```text
WP-10 (rot in F3.1/F3.3: contextra-db -> crates/contextra/tests/) ──────────────┐
WP-04 (F1.5 / S-07: HardlinkCloner .sst+MANIFEST, sync, wal_tail_offset) ─┤
WP-01 (Basis-Schnittstellen, verhaltensneutral)                           │
  ├──► WP-02 (Guards, barrier::apply, Take-after-Ok) ─────────────────────┤
  ├──► WP-03 (Orphan-Persistenz: write_snapshot, Vfs, Quarantine) ────────┤
  └──► WP-05 (Index/CRUD/Restore/Recovery-Barriere + S-07 Rebuild-Vertrag)│
         └──► WP-06 (CheckpointTxAllocator + keys.rs + Migration)         │
                └──► WP-07 (Open/Pin-Recovery + repin_all)                │
                       └──► WP-08 (Manifest fail-closed decode_entry) ────┴──► WP-09 (Hygiene: serde_json, autotests=false, tote tests.rs)
```

- **Disjunkte Datei-Ownership:**
  - Parallel zulässig am Start: `{WP-01, WP-04, WP-10}`; nach `WP-01`: `{WP-02, WP-03, WP-05, WP-04, WP-10}`.
  - `src/store.rs` gehört **strikt sequentiell** `WP-01 → WP-05 → WP-06 → WP-07 → WP-08` (nie gleichzeitig).
- **Cross-Crate-Schnittstellen & Externe Punkte (`SPEC.md` §1):**
  - **`contextra-engine` (`S-07`, `F1.5`):** `Contextra::restore_checkpoint(id)` (`engine/src/contextra_impl/lifecycle.rs`) implementiert den verbindlichen Restore-Vertrag: `LsmStorage` auf `meta.tx_id` zurücksetzen + deterministischer Rebuild von HNSW-, Text- und Graph-Indizes vor Freigabe der Lesepfade; `lifecycle.rs` nutzt `InstanceOrphanRegistry`.
  - **`contextra` / `contextra-db` (`D-28`, `F3.1/F3.3`):** `crates/contextra-db/` wird aufgelöst; bestehende Checkpoint-Tests (`instance_orphan_registry_test`, `checkpoint_layer_bounds`, `checkpoint_stress`) sowie `WP-10` (`checkpoint_lsm_restore.rs`) wandern nach `crates/contextra/tests/`.
  - **`EXT-01` (`contextra-store`):** `LsmStorage::rollback_to_tx` + Reopen (`WalTruncationDetected`, `EV-03` F1/F3) bleibt Vorbedingung für echtes Time-Travel.
  - **`EXT-03` (`contextra-engine`, `contextra-ports`):** Eindeutige Pin-Handles/-Klassen im Port (ohne `reap_expired`-Erasure-Teil, da `D-34` Rev. 6).
  - **`EXT-04` (`contextra-ports`):** Doku von `drop_named_checkpoint` an idempotentes `Ok(())` (`DEC-15`) angleichen.
  - **`EXT-05` (`contextra-ports`, `contextra-store`):** Exklusivität von `TxId >= INTERNAL_BASE`.
  - **`EXT-06` (`contextra-db` → `contextra` Tests):** Deprecated Globals aus `instance_orphan_registry_test.rs` entfernen, bevor `WP-09` die Globals in `src/orphan.rs` löscht.
  - *(Hinweis: `EXT-02` — `CheckpointErasure` / `ReadGate` — ist durch `D-34` Rev. 6 / `E-34` vollständig **entfallen**.)*

---

## §5 Detail-Arbeitspakete (`WP-01` .. `WP-10`)

### `WP-01` — Basis-Schnittstellen (verhaltensneutral)
1. **Ziel & DEC:** `DEC-01, 03, 04, 05, 07, 11` (Dateigrenzen & Signaturen schaffen).
2. **Scope:** *Create:* `src/{keys,barrier,index,tx_alloc,recovery}.rs` · *Modify:* `src/lib.rs`, `src/store.rs`, `src/orphan.rs` (`RecoveryReport::retained_checkpoints` mit `#[serde(default)]`) · *Out:* Verhaltensänderung, `guard.rs`, `hardlink_cloner.rs`.
3. **Depends:** – · **Unblocks:** `WP-02`, `WP-03`, `WP-05`.
4. **Schritte:** `CheckpointIndex` (`store.rs:84-132`) nach `index.rs`; TxId-Zähler (`store.rs:134-219, 414-434`) hinter `pub(crate)`-Vorform von `CheckpointTxAllocator`; `recover_orphaned_{pins,checkpoints}` (`store.rs:868-918`) nach `recovery.rs`; Schlüsselformatierung nach `keys.rs`; `barrier::{RollbackPlan, plan, apply}` vollständig anlegen (`#[allow(dead_code)]` bis `WP-09`).
5. **Gate:** Standard-Gate + Unit-Tests für `barrier::plan` (`<`, `==`, `>`) & Schlüssel-Bytes-Golden-Test.

### `WP-02` — Guards (`guard.rs`)
1. **Ziel & DEC:** `DEC-01, 09, 10`.
2. **Scope:** *Modify:* `src/guard.rs` (`:397,462` + `#[cfg(test)]`), `tests/guard_{exit_paths,proptest}.rs` · *Out:* `store.rs`, `orphan.rs`.
3. **Depends:** `WP-01` · **Unblocks:** `WP-09`.
4. **Schritte:** `rollback`/`rollback_blocking` über `barrier::apply` (`I-1`); `take()` erst nach `Ok` (`DEC-09`); `PinGuard::unpin` analog; Metrik genau einmal je Ausgang; 4 private Konstruktoren `#[deprecated]` mit `error!`-Drop-Log (`DEC-10`).
5. **Gate:** Standard-Gate + Proptest über alle Ausgänge (`Ok`, `last_tx_id`-Err, `Refuse`, `rollback`-Err, Future-Drop) mit `rollback_to_tx == 0`.

### `WP-03` — Orphan-Persistenz (`orphan.rs`)
1. **Ziel & DEC:** `DEC-08`, `R-4`.
2. **Scope:** *Modify:* `src/orphan.rs` · *Create:* `tests/orphan_persistence.rs` · *Out:* Globals-Entfernung (`WP-09`).
3. **Depends:** `WP-01` · **Unblocks:** `WP-09`.
4. **Schritte:** Konsolidierter `Mutex<State { pins, checkpoints, generation }>` + `io_lock`; einheitliches `write_snapshot` für `persist_sync`, `flush_orphan_registry`, `drain_*`, `clear_*` (über `Vfs::write_atomic` bzw. temp-Datei + `sync_all` + `rename` + `sync_dir`); `try_open` + `<name>.corrupt-<unix_ns>`-Quarantäne; Edge-Cases (`""`, ohne Parent-Dir, leere Datei = korrupt, Flush-Cancel).
5. **Gate:** Standard-Gate + `EV-07a/b`-Regression + `FaultVfs`-Fehlerinjektion + Concurrency-Stresstest.

### `WP-04` — Hardlink-Cloner (`TASKS.md`: `F1.5` / `docs/SPEC.md` §6.7 `S-07`)
1. **Ziel & DEC:** `DEC-13`, `DEC-16`-Cloner-Anteil, `docs/SPEC.md` §6.7 (`S-07`), `D-08`.
2. **Scope:** *Modify:* `src/hardlink_cloner.rs` (`:22, 50-59, 64-113, 138, 221-271, 282-291`), `tests/hardlink_cloner_tests.rs` · *Out:* `store.rs::create_hardlink_clone`-Signatur.
3. **Depends:** – · **Unblocks:** `F1.5`, `WP-09`.
4. **Schritte:**
   - Ausschließlich `.sst`- und `MANIFEST`-Dateien klonen (niemals `*.tmp` — Fix für `:221-228`), nur reguläre Dateien, Symlinks nicht folgen.
   - Pfade kanonisieren; bei identischen/verschachtelten Verzeichnissen `InvalidInput` vor jeder Mutation (`EV-05`).
   - Vorhandene Zieldateien nicht löschen → `Err(ContextraError::Io(AlreadyExists))`; bei Teilfehler nur in diesem Lauf erzeugte Zieldateien aufräumen.
   - `sync_all` auf kopierten Dateien und `sync_dir` auf dem Zielverzeichnis ausführen (`S-07`, `R-4`).
   - `wal_tail_offset` (`:138,271`) für konsistente WAL-Übergabe verdrahten (`D-08`).
   - `is_cross_device_error` (`:282-291`) sauber mit `#[cfg(unix)]` (18) / `#[cfg(windows)]` (17) trennen (`EV-06`/errno-17-Fix).
   - Toten `#[cfg(feature = "mvcc")]`-Block (`:50-55, 58-59`), `#![allow(unexpected_cfgs)]` (`:22`) und `#[cfg(loom)] mod fs` (`:64-113`) entfernen.
5. **Gate:** Standard-Gate + `EV-05`/`EV-06`-Regression + `cfg(unix)`-Inode-Test + Bytegleichheit von `source_dir` in allen Fehlerpfaden (`I-13`) + `FaultVfs`/Disk-Crash-Test.

### `WP-05` — Index, CRUD, Restore & Recovery-Barriere (`S-07`, `D-34` Rev. 6)
1. **Ziel & DEC:** `DEC-01, 02, 05, 06, 11, 12, 15`, `docs/SPEC.md` §6.7 (`S-07`), `D-34` Rev. 6.
2. **Scope:** *Modify:* `src/store.rs`, `src/index.rs`, `src/recovery.rs`, `src/store/tests.rs`, `tests/{checkpoint_systematic_crash, crash_recovery_and_tenant_isolation, time_travel_correctness, cache_concurrency_pinning, concurrency, error_paths_and_boundaries, txid_monotonicity_and_recovery}.rs` · *Out:* `WP-07` (`repin_all`), `tx_alloc.rs`, `manifest.rs`.
3. **Depends:** `WP-01` · **Unblocks:** `WP-06`.
4. **Schritte:**
   - `CheckpointIndex` auf `by_name: BTreeMap<String, CheckpointMeta>` + `by_seq: BTreeMap<u64, BTreeSet<String>>` (`DEC-05`, `EV-04`); `*_locked`-Helfer unter `write_lock` (`DEC-06`).
   - Beide Restore-Pfade (`restore_checkpoint` & `Checkpoint::restore`) durch `write_lock` → `barrier::plan` (`last == meta.tx_id` → `Ok`, sonst `Err(Transaction)`; 0 `rollback_to_tx`-Aufrufe in `src/`). Dokumentierten `S-07`-Vertrag mit `Contextra::restore_checkpoint` (`contextra-engine`: `LsmStorage`-Reset + HNSW-/Text-/Graph-Rebuild) testen/verankern.
   - Keine `CheckpointErasure`-Schicht (`DEC-12` / `D-34` Rev. 6); `with_gate` bleibt optional ohne Erasure-Garantie.
   - Gemeinsamer Persistpfad für `save_checkpoint` & `create_checkpoint`; Overwrite entpinnt Vorgänger; `drop_checkpoint` entfernt Index vor `unpin` (`DEC-15`); `recover_orphaned_checkpoints` nach `DEC-11`.
5. **Gate:** Standard-Gate + `EV-02`/`EV-04`/`EV-08`/`EV-09`-Tests + `I-5`/`I-6`-Mocks + `rg "rollback_to_tx\(" crates/contextra-checkpoint/src --glob '!**/tests*'` = 0 Treffer.

### `WP-06` — `CheckpointTxAllocator` & Schlüsselregeln (`keys.rs`)
1. **Ziel & DEC:** `DEC-03, 04`.
2. **Scope:** *Modify:* `src/tx_alloc.rs`, `src/keys.rs`, `src/store.rs`, `src/lib.rs`, `tests/txid_monotonicity_and_recovery.rs`, `src/store/tests.rs` · *Create:* `tests/key_format_migration.rs`, `tests/fixtures/legacy_tx_counter.json`.
3. **Depends:** `WP-05` · **Unblocks:** `WP-07`.
4. **Schritte:** `CheckpointTxAllocator` (Blockgröße 16, globaler Key `__contextra_checkpoint:tx_hwm`, `open_with_allocator`), Fehler bei korruptem Zähler; `keys.rs` mit `validate_namespace` (kein `:`, `/`, `\`), `validate_checkpoint_name` (kein `__sys_`-Präfix) und exaktem Key-Skip.
5. **Gate:** Standard-Gate + Proptest TxId-Duplikatfreiheit über 2 Namespaces/Reopen/Faults (`I-3`) + Fixture-Migrationstest (`AGENTS.md` Regel 3) + `EV-13`/`EV-14`-Ablehnungstests.

### `WP-07` — `open*`, Pin-Recovery & `with_clock`
1. **Ziel & DEC:** `DEC-07, 10`, `F-21`.
2. **Scope:** *Modify:* `src/recovery.rs`, `src/store.rs` (`open*`, `with_clock`, Deprecations), `tests/checkpoint_systematic_crash.rs`, `tests/crash_recovery_and_tenant_isolation.rs`, `src/store/tests.rs`.
3. **Depends:** `WP-06` · **Unblocks:** `WP-08`.
4. **Achtung (2026-12-03):** `contextra-store` hält Pins jetzt durabel (`PINS`); `repin_all` würde doppelt zählen und ist **zu streichen**.
5. **Schritte (überholt für `repin_all`):** `open*` mit `repin_all` (`DEC-07`), Teilfehler-Rollback gesetzter Pins, `recover_orphaned_pins` unter `write_lock` mit `I-5`-Schranke, `tracing::warn!` in `with_clock` bei geteilter Registry.
6. **Gate:** Standard-Gate + Crash-Matrix (pin/put/commit/defuse/delete/unpin + Reopen) + `I-1`-`rg`-Check.

### `WP-08` — Manifest fail-closed (`manifest.rs`)
1. **Ziel & DEC:** `DEC-14`.
2. **Scope:** *Modify:* `src/manifest.rs`, `src/store.rs` + `src/recovery.rs` (Aufruf `decode_entry`), `tests/manifest_fault_injection.rs`.
3. **Depends:** `WP-07` · **Unblocks:** `WP-09`.
4. **Schritte:** Zentraler Dekoder `manifest::decode_entry` für alle 3 Lesestellen (`determine_tx_counter_bounds`, `get_checkpoint_internal`, `list_checkpoints`): Top-Level-`checksum` oder `meta` ⇒ zwingend BLAKE3-`verify()`, Schlüsselsuffix == `meta.name`.
5. **Gate:** Standard-Gate + Bit-Flip-/Truncation-Proptest + Golden-Manifest-Fixture.

### `WP-09` — Hygiene, Build-Deduplizierung & Test-Konsolidierung (`TASKS.md`: `F0.5`, `R-9`, `G-04`)
1. **Ziel & DEC:** `DEC-16`, `F-18`, `F-19`, `docs/SPEC.md` §3.2 #5 & §4 (`R-9`).
2. **Scope:**
   - *Delete:* verwaiste `src/{guard,meta,orphan}/tests.rs` (nach vollständigem Fallabgleich gegen Inline-`#[cfg(test)]`).
   - *Modify:* `Cargo.toml` (doppeltes `serde_json` in `[dev-dependencies]:27` entfernen; `autotests = false` + Bündelung der 14 Dateien in `tests/` auf ≤ 4–8 Binaries nach `R-9`), `src/lib.rs` (Moduldoku an MSA v3.2 / `capabilities.toml`, `#[allow(dead_code)]` raus), `README.md` (`CheckpointError`/CWD-Fehlangaben streichen, Grenzen nach `DEC-04`/`D-34`), `examples/checkpoint_memvfs.rs`, `benches/checkpoint_bench.rs`; Globals in `src/orphan.rs` (sofern `EXT-06` erledigt).
3. **Depends:** `WP-02`, `WP-03`, `WP-04`, `WP-08`, `WP-10`.
4. **Gate:** Standard-Gate + `cargo bench -p contextra-checkpoint --locked` Baseline dokumentiert + `cargo deny check` + 0 verwaiste `tests.rs` unter `src/`.

### `WP-10` — LSM-Integrationstest (`TASKS.md`: `F3.1/F3.3`, `D-28`)
1. **Ziel & DEC:** `F-17`, `DEC-01`, `D-28`.
2. **Scope:** *Create/Migrate:* `crates/contextra-db/tests/checkpoint_lsm_restore.rs` (wandert im Zuge der `contextra-db`-Auflösung in **`F3.1/F3.3`** gemäß `D-28` nach `crates/contextra/tests/checkpoint_lsm_restore.rs`!). *Out:* `crates/contextra-checkpoint/src/**`, `crates/contextra-store/**`.
3. **Depends:** – · **Unblocks:** `WP-09`.
4. **Schritte:** Fälle (a) create → restore → `list` → Reopen ok; (b) neuere Tx ⇒ Err, nichts mutiert; (c) Port-Restore bei neuerer Tx ⇒ Err; (d) Guard-Rollback & Orphan-Recovery + Reopen ok; (e) Pins nach Reopen; plus `S-07`-Vertrag mit `Contextra::restore_checkpoint` (Index-Rebuild). Vor Fix mit `#[ignore = "F-xx, WP-yy"]`; Entfernen gehört zum Gate des jeweiligen WP.
5. **Gate:** Vor Fix rot auf `(a, c)`; nach `WP-02`/`WP-05` bzw. `WP-07` grün; in `F3.1/F3.3` unter `crates/contextra/tests/` grün.

---

### `WP-11` — Bench-Validität & Erzeugungslatenz (`D-38`, `D-45`, Erratum `E-43`)
- **Befund:** `checkpoint_creation_latency` erzeugt je Iteration einen **neuen** Namen `cp_{counter}` (`benches/checkpoint_bench.rs:143-165`) ⇒ Index, Pins und Orphan-Registry wachsen über die Messung; gemeldet 7,8 ms (1 KB) / 26,4 ms (10 KB) / 195 ms (100 KB) gegen eine In-Memory-Storage — weder Größenordnung noch Payload-Steigung (~1,9 µs/Byte) sind durch JSON-Serialisierung + BLAKE3 (`src/manifest.rs:56-75`) erklärbar. `checkpoint_rollback/restore_checkpoint` = 2,3 µs ist für einen Restore physikalisch unplausibel.
- **Vorgehen (Messung vor Fix):** (1) Bench korrigieren: Namen im Ring `cp_{counter % 64}` (konstanter Zustand) bzw. `iter_batched` mit frischem Store; Payload-Erzeugung außerhalb der Messung. (2) `tracing`-Spans je Phase von `create_checkpoint` (`src/store.rs:524-564`: Validierung, `write_lock`, `get_checkpoint_internal`, `save_checkpoint_with_pin_guard`, Orphan-Registry, Manifest-Serialisierung + BLAKE3, `put`/`commit`, Index-Insert) und dominante Phase im PR benennen. (3) Metadaten nur **einmal** serialisieren (Manifest-Checksumme über dieselben Bytes, die gespeichert werden). (4) `restore_checkpoint` misst einen echten Restore inkl. Index-Rebuild-Vertrag (`S-07`) und berichtet Docs/s.
- **Gate (R1, konstanter Zustand):** `create_checkpoint` 1 KB ≤ **100 µs**, 100 KB ≤ **1,5 ms** (Steigung ≤ 15 ns/Byte); `restore_checkpoint` als Durchsatz ≥ **50k Docs/s** (10k Docs, In-Memory-LSM); `./scripts/verify.sh -p contextra-checkpoint`.

## §6 Definition of Done (DoD)

1. **Pro WP:** `./scripts/verify.sh -p contextra-checkpoint` (inkl. `cargo fmt --all --check`, `cargo clippy -p contextra-checkpoint --all-targets -- -D warnings`, `cargo test -p contextra-checkpoint --locked`) und bei `WP-04`/`F1.5` bzw. `WP-10`/`F3.1/F3.3` zusätzlich `--workspace --nextest --deny`.
2. **Invarianz-Checks:**
   - `rg "rollback_to_tx\(" crates/contextra-checkpoint/src --glob '!**/tests*'` → **0 Treffer** (`I-1`).
   - 0 Panics im Produktionscode (`R-1`, `G-04` sauber durch `WP-09` + Scanner-Fix in `F1.4`), `#![forbid(unsafe_code)]`, `#![deny(dead_code)]`.
   - `Cargo.toml` ohne doppeltes `serde_json`, `autotests = false` mit ≤ 8 Test-Binaries (`R-9`).
3. **Durability & Vertrag (`S-07`, `D-34` Rev. 6):** Cloner kopiert/linkt ausschließlich `.sst` + `MANIFEST` (nie `*.tmp`) mit `sync_all` + `sync_dir` und verdrahtetem `wal_tail_offset`; `Contextra::restore_checkpoint` baut HNSW/Text/Graph deterministisch neu; Dokumentation nennt Checkpoints/Klone ehrlich als `OutOfScopeExternalCopies`.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `create_checkpoint` 1/10/100 KB: 7,8/26/195 µs; `restore` 2,3 µs. Wegen wachsendem Bench-Zustand (`K-015`) nicht als Nachweis verwendbar.
- Umfang: ≈2 042 Zeilen; `store.rs` 843.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Messwerkzeuge

- Bench mit konstantem Zustand je Iteration (`WP-11`).

### Testabdeckung

- Torn-Write-Test für die Orphan-Datei: `load_sync` liefert heute bei kaputtem JSON einen leeren Zustand (`orphan.rs:266-278`); im bestehenden Plan (Quarantäne) abgedeckt, Test zuerst rot sehen.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 76,4 %.
