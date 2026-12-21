# Backlog: `contextra-types`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-types --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-types`).
- **Änderungen wirken auf:** allen anderen Crates (öffentliche Typen).
- **Neue Kennungen:** `B-100` bis `B-149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-100` | P2 | Rest: Doppeldefinitionen in `contextra-vector`/`contextra-store` auf `contextra_types::constants` umstellen (`Micro`, `RetentionClass`, `StepFloor`, `constants.rs`, `EraseStage::Restricted` und `MAX_RECORD_BYTES` erledigt). | — | `D-192`, `D-201`, `D-202`, `D-203`, `D-204`, `D-208` | Soll |
| `B-101` | P2 | `ObserveRejectReason::P0Overflow` und `ContextraError`-Varianten für `UnsupportedFilesystem` / `Panic` (unter Beibehaltung `size_of::<ContextraError>() <= 24`, `R-6`) prüfen/ergänzen. | — | `D-187`, `D-201`, `D-204` | Soll |
| `B-47a` | P3 | `Observation`, `Origin`, `SourceKind`, `Trust`, `ClockKind` anlegen. `Origin` ist Pflicht im Konstruktor, kein `Default`; `mono_ns <= i64::MAX` geprüft. Konstanten für die `_ctx.`-Felder (inkl. `_ctx.record_kind`) hier und nirgends sonst. `MemoryType` ja, `DecayFunction` nein. Compile-Fail-Test. | — | `D-188`, `D-189` | Soll |
| `B-102` | P2 | Offene Befunde der types-Prüfung (ohne `StepFloor`, das in `B-100` liegt): Fusionsgewichte (E2, erst Recall messen) und ungenutzte öffentliche API entfernen oder begründen (`HybridQuery(Builder)`, `FusionStrategy`, `TlHfdParams`, `MemoryLink`, `CacheDirective`, `HnswDeletionError`, `ManifestSchemaVersion`; Pub-Budget steht bei 150 und darf nicht angehoben werden). | — | `D-202`, `D-179` | Statisch geprüft |
| `B-103` | P1 | Typen für `Single-Truth-8R` (Phase 3 `D-211`): `CommitLane` (`P0`–`P3`), `IdempotencyKey`, `WallTrust`, `SubjectId`, `RegisterId`, `ProfileId`, `FfiStatusCode` (`WS-8`), `FusionMode` (`WS-8`), Konstanten aus SPEC Anhang A (`IO_ALIGN`, `INLINE_VALUE_MAX`, `GROUP_WINDOW_US_MAX`/`GROUP_MAX_ITEMS`, `SNAPSHOT_LEASE_SECS`, `RELOCATE_DEAD_RATIO_BPS`, `PURGE_DEADLINE_HOURS_*`, `OFFLINE_PII_GRACE_DAYS_*`). Pub-Budget 150 einhalten. | — | `D-207`, `D-209`, `D-211` | Soll |
| `B-104` | P2 | `ErrorClass::Deadline` ergänzen und `ContextraError::SandboxTimeout`, `Timeout`, `CommitTimeout`, `TransactionTimeout` darauf abbilden (derzeit alle auf `ErrorClass::Internal`, `src/error.rs:714,722-723,729`; CLI-Exit `9` nach `SPEC §9.3`). Benötigt von `contextra-mcp` (AP-2). | — | `SPEC §4 R-6`, `SPEC §9.3` | Statisch geprüft |

## Spezifikationen

### `B-100`: Rest — `EraseStage::Restricted` & Verdrahtung der Konstanten (`R-14`)

- **Erledigt in `-types`:** `DeploymentProfile::Micro`, `RetentionClass` (`LegalHold { reason_id: u64 }`), `StepFloor` an `access_count >= 50` gekoppelt, `src/constants.rs` (alle Konstanten aus `SPEC` Anhang A, `ERASE_RESERVE_MIN` = `20/72/264 MiB`, `MAX_LOCKED_VAULT_BYTES`, `INV-ENOSPC-1` als Const-Assert).
- **Offen (fremde Crates):** Doppeldefinitionen ablösen und auf `contextra_types::constants` verweisen: `contextra-vector/src/index.rs:258` (`RECALL_EF_FLOOR`), `contextra-store/src/segments.rs:13` (`DEFAULT_ERASE_RESERVE_BYTES`). (`EraseStage::Restricted` in `contextra-engine`/`contextra-mcp`/`contextra-cli` und `MAX_RECORD_BYTES` in `contextra-engine` sind erledigt.)
- **Abnahme.** `rg 'ERASE_RESERVE_MIN|RECALL_EF_FLOOR' crates` zeigt je Konstante genau eine Definition.
- **Übergabe `B-202` (`contextra-sys`).** `MAX_LOCKED_VAULT_BYTES` ist hier fertig (`constants.rs:34`). `contextra-sys` darf `contextra-types` laut `capabilities.toml` noch nicht importieren (`may_depend_on = []`); die Kante ergänzt der Agent von `B-202`, in `types` ist nichts zu tun.

### `B-47a`: `Origin`, `Observation` & `_ctx.*`-Konstanten

- **Umsetzung:** `Origin` (`SourceKind`, `source_id`, `clock_id`, `ClockKind`, `boot_epoch`, `boottime_ns`, `wall_ns`, `Trust`, `confidence`) ohne `Default`; `confidence`/`importance` auf Endlichkeit + `[0.0, 1.0]` prüfen (fail-closed, nie still klemmen); `pinned` nur mit `Trust::{HumanProvided, System}`.
- **Tests:** `trybuild` Compile-Fail-Test, dass `Observation` ohne `Origin` nicht konstruierbar ist.

### `B-103`: Store-Kern-Typen (wartet auf `B-539`)

- **Konstanten exakt nach `SPEC` §5.9 und Anhang A**, nicht nach älteren Entwürfen: `GROUP_WINDOW_US_MAX = 250` (Mikrosekunden, **nicht** `GROUP_WINDOW_MS = 500`) und `RELOCATE_DEAD_RATIO_BPS: u16 = 5_000` (ganzzahlige Basispunkte, **nicht** `f64 = 0.5`). Beide Formen waren bis `D-209` widersprüchlich im Umlauf; die Begründung steht in `D-209` Abschnitt 8.
- Newtypes mit `NonZeroU64`/`NonZeroU32` wie in `D-207` Abschnitt 3.1 und im Typregister des Entwurfs: `SubjectId`, `SegmentId`, `KeyVersion`, `RegisterId`, `SourceId`, `DekId`, `ByteLen`, `Lsn`. `ExpectedVersion::Exactly` nimmt `KeyVersion`, nicht `u64`.
- `ProfileId` (`From<DeploymentProfile>` / `TryFrom<u32>`) gehört hierher, nicht in den Store (`SPEC` §5.9, Abschnitt „Profilkennung").

## Wissen für Änderungen

- Neue `ContextraError`-Varianten nur am Ende anhängen, `size_of <= 24` Byte (`R-6`).
- `ProvenanceRecord` beschreibt Suchsignale, nicht die Herkunft einer Beobachtung (`Origin`).
- `MemoryType` und `DecayFunction` existieren bereits in `src/types/importance.rs`.

## Erledigt (types-Prüfung)

S1 `ErasureError::kind()`, S2 Erasure-Pfad ohne Gate, S3 validierende Deserialisierung, S4 `DetMap`-Reihenfolge ohne `+aes`-Abhängigkeit, S5 exakter Zahlvergleich (types und Engine-`MetadataIndex`), S6 Prüfung von `FusionWeights`/`ImportanceScore`/Feldnamen, S7 `EntityId` ohne `From<&str>`, S8 `Busy` → `Overloaded`, `InsufficientSpace` → `ReadOnlyDegraded`, S9 JSON-Fehler ohne Eingabewerte, S10 f64-Akkumulation in `DistanceMetric::compute` und `Embedding::normalize`, S11 `MAX_FILTER_VALUES`.
