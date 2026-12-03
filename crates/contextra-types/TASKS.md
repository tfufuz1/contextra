# TASKS.md — contextra-types (Ring 0 / `#![forbid(unsafe_code)]`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `D-04`/`D-07`/`R-6` `ContextraError` ≤ 24 B | **OFFEN:** kein Compile-Time-Assert (`rg "size_of::<ContextraError" crates` = 0); Varianten `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable`, typisierter Lock-Fehler fehlen (`Poisoned` existiert nur als `LayerErrorKind`/`ErasureError::JournalPoisoned` in `erasure.rs`) | `src/error.rs:125`, `src/erasure.rs:597-695` |
| `DurabilityMode` | **FEHLT** in `types` (`rg DurabilityMode crates/contextra-types` = 0) | – |
| `D-37` `TenantId::DEFAULT` | **OFFEN:** `DEFAULT = Self(0)` (deprecated, identisch zu `SYSTEM`); Ziel `TenantId(1)` + Legacy-Migration | `src/types/domain/ids.rs:33-38` |
| `R-7` `bincode` | **OFFEN** (`Cargo.toml:25`) | `deny.toml:9` |
| `P-11` `types_bench` | **FAIL:** Stub `let _ = black_box(42);` ohne `bench_function` ⇒ keine `estimates.json` | `benches/types_bench.rs:1-8` |
| Panic-Fläche | 68 (59 `unwrap`, 9 `expect`) | `logs/037` |
| Erasure-Typen | **WEITGEHEND ERLEDIGT:** `DeletionProof`/`StoreLedger`/`ErasureProfile`/`CheckpointTaintPolicy`/`MediaScrub`/`Purger`/`ScanTarget` kommen im Code nicht mehr vor (`rg` = 0 außer 1 Kommentar-Treffer in `store/src/erasure/purge_lsm.rs`) | `src/erasure.rs` (717 Zeilen), `docs/SPEC.md` §5 |

## §2 Offene Arbeitspakete

- [ ] **`WP-03` (`F1.3`) — `ContextraError` ≤ 24 B, neue Varianten, `bincode` raus**
  - **Stand 2026-12-03:** nur Punkt 2 (neue Varianten, `PoisonCauseKind` 1:1 zu den fünf Store-Ursachen statt `IoError`). Offen: 1, 3, 4.
  - **Findings:** `D-04`, `D-07`, `R-6`, `R-7` · **Scope:** `src/error.rs`, `src/erasure.rs` (nur Fehler-Mapping), `Cargo.toml:25`, Konsumenten-Anpassungen **nur** als Folge-PRs je Crate
  - **Spezifikation:**
    1. `ContextraError`-Payloads: `String` → `Box<str>`; Varianten mit mehreren Feldern → `Box<Detail>`-Structs. `const _: () = assert!(core::mem::size_of::<ContextraError>() <= 24);` (und `Result<(), ContextraError>` ≤ 24 B).
    2. Neue Varianten: `Poisoned { cause: PoisonCauseKind }` (`Copy`-Enum: `FsyncFailed`, `TornWrite`, `HmacChainDiverged`, `IoError`), `DurabilityOutcomeUnknown`, `DirSyncUnavailable`, `AlreadyLocked`. `#[non_exhaustive]` beibehalten; Mapping-Tabelle zu `LayerErrorKind`.
    3. `bincode` entfernen: Serialisierung von Fehlern/IDs läuft über `serde_json`/LE-Codecs; kein persistiertes Format ändert sich (Regel 3: Golden-Test, dass bestehende Bytes identisch bleiben, **bevor** `bincode` fällt — sonst Migrationsschritt).
    4. Semver: alle Änderungen additiv; `API.md` synchron.
  - **Gate:** `./scripts/verify.sh --workspace` (Änderung an `types`!); Assert kompiliert; `cargo deny check`.

- [ ] **`WP-04` (`F1.3`/`F1.4`) — kanonisches `DurabilityMode`**
  - **Stand 2026-12-03:** `DurabilityMode` liegt in `src/durability.rs`; `store` nutzt noch sein altes Enum (`store` `WP-W1`).
  - **Spezifikation:** `pub enum DurabilityMode { Synced, Buffered, MemoryOnly }` (`Default = Synced`), `Serialize/Deserialize`, `Display`; Semantik-Doku: nur `Synced` gibt Crash-Garantie; `store` konsumiert dieses Enum (kein Duplikat). **Gate:** `./scripts/verify.sh --workspace`.

- [ ] **`WP-02` (`F1.2`) — Erasure-Typen: Restaudit (`E-34`)**
  - **Spezifikation:** Typen sind bereits schlank. Nur noch: ungenutzte `pub`-Typen in `src/erasure.rs` per `rg` auf Konsumenten prüfen und mit `#![deny(dead_code)]`-Ratchet (`pub(crate)` wo möglich) abbauen; Doku `Guarantee::purged` = „Entfernung aus allen aktiven Contextra-Dateien“ (Regel 8). **Gate:** `cargo check --workspace --all-targets`.

- [ ] **`WP-05` (`F3.1`) — `TenantId::DEFAULT = TenantId(1)` (`D-37`)**
  - **Spezifikation:** `DEFAULT` nicht mehr deprecated, Wert `1`; `SYSTEM = 0` bleibt. **Persistenz (Regel 3):** Alt-Daten unter `t:0:…` (bisheriger Default) werden von `contextra-engine` `WP-06` einmalig nach `t:1:` migriert — in `types` nur die Konstante + Doku + Test, dass `DEFAULT != SYSTEM` und Display/Parse stabil sind. **Gate:** zusammen mit `engine` `WP-06` (gleicher Release-Zyklus; nie allein mergen).

- [ ] **`P-11` (`F3.1`) — echte `types_bench`**
  - **Spezifikation:** `c.bench_function` für `DocId::from_key`, `TenantId`-Key-Encode, `ContextraError`-Konstruktion/`Display`, `FusionWeights`-Konstruktion; `black_box` um Ein-/Ausgaben. **Gate:** `cargo bench -p contextra-types` erzeugt `estimates.json`.

- [ ] **`WP-P0` — Panic-Fläche 68 → 0** · **Gate:** `zero_panic_analyzer.py --crate contextra-types --fail-on-prod` Exit 0.

## §3 Handoffs
- **Liefert an:** `store` (`Poisoned`, `DurabilityMode`), `sys` (`DirSyncUnavailable`, `AlreadyLocked`), `engine`/`contextra` (`TenantId::DEFAULT`). **Änderungen an `types` ⇒ Workspace-Verify.**
