# Backlog: `contextra-types`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-types --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-types`).
- **Änderungen wirken auf:** allen anderen Crates (öffentliche Typen).
- **Neue Kennungen:** `B-100` bis `B-149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-100` | P2 | `DeploymentProfile::Micro`, `RetentionClass`/`LegalHold`/`EraseStage::Restricted`, korrigiertes `StepFloor` (`access_count >= 50`) und Kernkonstanten aus SPEC Anhang A (`MAX_FILE_BYTES_*`, `WAL_SEGMENT_BYTES_*`, `MAX_RECORD_BYTES_*`, `ERASE_RESERVE_MIN_*`, `EXACT_SQ8_SCAN_THRESHOLD`, `DEADLINE_CHECK_STRIDE`, `P0_QUEUE_RATIO`, `AEAD_MAX_MESSAGES_PER_SUBKEY`, `ARGON2_MEM_KIB_*`) ergänzen. | — | `D-192`, `D-201`, `D-202`, `D-203`, `D-204` | Soll |
| `B-101` | P2 | `ObserveRejectReason::P0Overflow` und `ContextraError`-Varianten für `UnsupportedFilesystem` / `Panic` (unter Beibehaltung `size_of::<ContextraError>() <= 24`, `R-6`) prüfen/ergänzen. | — | `D-187`, `D-201`, `D-204` | Soll |
| `B-47a` | P3 | `Observation`, `Origin`, `SourceKind`, `Trust`, `ClockKind` anlegen. `Origin` ist Pflicht im Konstruktor, kein `Default`; `mono_ns <= i64::MAX` geprüft. Konstanten für die `_ctx.`-Felder (inkl. `_ctx.record_kind`) hier und nirgends sonst. `MemoryType` ja, `DecayFunction` nein. Compile-Fail-Test. | — | `D-188`, `D-189` | Soll |
| `B-53a` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt die entfernten Features `docid-128` und `auto-extraction-opt-out`. | — | `D-119` | Statisch geprüft |

## Spezifikationen

### `B-100`: Profile, Compliance-Typen, `StepFloor` & Konstanten (`R-14`)

- **Zieldateien:** `src/profile.rs`, `src/types/importance.rs`, `src/constants.rs` (oder `src/lib.rs`), `src/erasure.rs`.
- **Umsetzung:**
  1. `DeploymentProfile::Micro` in `src/profile.rs` ergänzen (`max_ram_mb = 128`, `use_mmap = false`, `reject_cow_fs = true`).
  2. `RetentionClass` (`StandardPii { max_ttl_days: u32 }`, `StatutoryLog { min_retention_days: u32 }`, `LegalHold { reason_id: Box<str> }`) und `EraseStage::Restricted` definieren.
  3. In `DecayFunction::StepFloor` (`src/types/importance.rs`) den 0,5-Boden zwingend an `access_count >= 50` koppeln (`max(0.5, 0.5^(elapsed / h_proc))` gdw. `access_count >= 50`, sonst `0.5^(elapsed / h_proc)`), nicht an `elapsed < floor`.
  4. Alle Konstanten aus `SPEC.md` Anhang A exakt einmal hier definieren (`R-14`): `MAX_FILE_BYTES_MICRO/EDGE/BASE` (`4/16/64 MiB`), `WAL_SEGMENT_BYTES_MICRO/EDGE/BASE` (`2/8/32 MiB`), `MAX_RECORD_BYTES_MICRO/EDGE/BASE` (`256 KiB / 1 MiB / 4 MiB`), `ERASE_RESERVE_MIN_MICRO/EDGE/BASE` (`16/64/192 MiB`), `EXACT_SQ8_SCAN_THRESHOLD = 5_000`, `DEADLINE_CHECK_STRIDE = 64`, `P0_QUEUE_RATIO = 0.5`, `AEAD_MAX_MESSAGES_PER_SUBKEY = 1 << 30`, `ARGON2_MEM_KIB_MICRO/EDGE` (`19_456 / 65_536`).
- **Tests:** Property-/Unit-Test für `StepFloor` (0 Nutzungen verfällt unter 0,5; ≥ 50 Nutzungen nie unter 0,5); `INV-ENOSPC-1`-Compile-/Unit-Check für `ERASE_RESERVE_MIN >= ceil(1.33 * B_min)`.

### `B-47a`: `Origin`, `Observation` & `_ctx.*`-Konstanten

- **Umsetzung:** `Origin` (`SourceKind`, `source_id`, `clock_id`, `ClockKind`, `boot_epoch`, `boottime_ns`, `wall_ns`, `Trust`, `confidence`) ohne `Default`; `confidence`/`importance` auf Endlichkeit + `[0.0, 1.0]` prüfen (fail-closed, nie still klemmen); `pinned` nur mit `Trust::{HumanProvided, System}`.
- **Tests:** `trybuild` Compile-Fail-Test, dass `Observation` ohne `Origin` nicht konstruierbar ist.

## Wissen für Änderungen

- Neue `ContextraError`-Varianten nur am Ende anhängen, `size_of <= 24` Byte (`R-6`).
- `ProvenanceRecord` beschreibt Suchsignale, nicht die Herkunft einer Beobachtung (`Origin`).
- `MemoryType` und `DecayFunction` existieren bereits in `src/types/importance.rs`.
