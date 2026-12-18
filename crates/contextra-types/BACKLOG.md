# Backlog: `contextra-types`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-types --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-types`).
- **Änderungen wirken auf:** allen anderen Crates (öffentliche Typen).
- **Neue Kennungen:** `B-100` bis `B-149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-57a` | P1 | `EntityId` (`src/types/domain/ids.rs:258`) von `EntityId(pub u64)` auf `EntityId(NonZeroU64)` mit `new(u64) -> Option<Self>` und `get() -> u64` umstellen (*Illegal State Unrepresentable*). Vertrag: Wurzel, `B-57`. | — | `D-208` | Statisch geprüft |
| `B-100` | P2 | `DeploymentProfile::Micro`, `RetentionClass`/`LegalHold`/`EraseStage::Restricted`, korrigiertes `StepFloor` (`access_count >= 50`) und Kernkonstanten aus SPEC Anhang A (`MAX_FILE_BYTES_*`, `LOG_SEGMENT_BYTES_*`, `MAX_RECORD_BYTES_*`, `ERASE_RESERVE_MIN_*`, `EXACT_SQ8_SCAN_THRESHOLD`, `DEADLINE_CHECK_STRIDE`, `P0_QUEUE_RATIO`, `AEAD_MAX_MESSAGES_PER_SUBKEY`, `ARGON2_MEM_KIB_*`, `RECALL_EF_FLOOR = 128`) ergänzen. | — | `D-192`, `D-201`, `D-202`, `D-203`, `D-204`, `D-208` | Soll |
| `B-101` | P2 | `ObserveRejectReason::P0Overflow` und `ContextraError`-Varianten für `UnsupportedFilesystem` / `Panic` (unter Beibehaltung `size_of::<ContextraError>() <= 24`, `R-6`) prüfen/ergänzen. | — | `D-187`, `D-201`, `D-204` | Soll |
| `B-47a` | P3 | `Observation`, `Origin`, `SourceKind`, `Trust`, `ClockKind` anlegen. `Origin` ist Pflicht im Konstruktor, kein `Default`; `mono_ns <= i64::MAX` geprüft. Konstanten für die `_ctx.`-Felder (inkl. `_ctx.record_kind`) hier und nirgends sonst. `MemoryType` ja, `DecayFunction` nein. Compile-Fail-Test. | — | `D-188`, `D-189` | Soll |
| `B-102` | P2 | Offene Befunde der types-Prüfung (ohne `StepFloor`, das in `B-100` liegt): Fusionsgewichte (E2, erst Recall messen) und ungenutzte öffentliche API entfernen oder begründen (`HybridQuery(Builder)`, `FusionStrategy`, `TlHfdParams`, `MemoryLink`, `CacheDirective`, `HnswDeletionError`, `ManifestSchemaVersion`; Pub-Budget steht bei 150 und darf nicht angehoben werden). | — | `D-202`, `D-179` | Statisch geprüft |
| `B-53a` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. | — | `D-119` | Statisch geprüft |
| `B-103` | P1 | Typen für den Store-Kern: `Lane`, `IdempotencyKey`, `WallTrust`, `SubjectId`, `RegisterId`, Konstanten aus SPEC Anhang A (`IO_ALIGN`, `INLINE_VALUE_MAX`, `IDEMPOTENCY_WINDOW*`, `GROUP_WINDOW_US_MAX`/`GROUP_MAX_ITEMS`, `SNAPSHOT_LEASE_SECS`, `RELOCATE_DEAD_RATIO_BPS`, `PURGE_DEADLINE_HOURS_*`, `OFFLINE_PII_GRACE_DAYS_*`). Pub-Budget 150 einhalten. | `B-539` (Neubau) | `D-207`, `D-209` | Soll |

## Spezifikationen

### `B-100`: Profile, Compliance-Typen, `StepFloor` & Konstanten (`R-14`)

- **Zieldateien:** `src/profile.rs`, `src/types/importance.rs`, `src/constants.rs` (oder `src/lib.rs`), `src/erasure.rs`.
- **Umsetzung:**
  1. `DeploymentProfile::Micro` in `src/profile.rs` ergänzen (`max_ram_mb = 128`, `reject_cow_fs = true`).
  2. `RetentionClass` (`StandardPii { max_ttl_days: u32 }`, `StatutoryLog { min_retention_days: u32 }`, `LegalHold { reason_id: Box<str> }`) und `EraseStage::Restricted` definieren.
  3. In `DecayFunction::StepFloor` (`src/types/importance.rs`) den 0,5-Boden zwingend an `access_count >= 50` koppeln (`max(0.5, 0.5^(elapsed / h_proc))` gdw. `access_count >= 50`, sonst `0.5^(elapsed / h_proc)`), nicht an `elapsed < floor`.
  4. Alle Konstanten aus `SPEC.md` Anhang A exakt einmal hier definieren (`R-14`): `MAX_FILE_BYTES_MICRO/EDGE/BASE` (`4/16/64 MiB`), `LOG_SEGMENT_BYTES_MICRO/EDGE/BASE` (`2/8/32 MiB`), `MAX_RECORD_BYTES_MICRO/EDGE/BASE` (`256 KiB / 1 MiB / 4 MiB`), `ERASE_RESERVE_MIN_MICRO/EDGE/BASE` (`16/64/192 MiB`), `EXACT_SQ8_SCAN_THRESHOLD = 5_000`, `DEADLINE_CHECK_STRIDE = 64`, `P0_QUEUE_RATIO = 0.5`, `AEAD_MAX_MESSAGES_PER_SUBKEY = 1 << 30`, `ARGON2_MEM_KIB_MICRO/EDGE` (`19_456 / 65_536`).
- **Tests:** Property-/Unit-Test für `StepFloor` (0 Nutzungen verfällt unter 0,5; ≥ 50 Nutzungen nie unter 0,5); `INV-ENOSPC-1`-Compile-/Unit-Check für `ERASE_RESERVE_MIN >= ceil(1.33 * B_min)`.

### `B-47a`: `Origin`, `Observation` & `_ctx.*`-Konstanten

- **Umsetzung:** `Origin` (`SourceKind`, `source_id`, `clock_id`, `ClockKind`, `boot_epoch`, `boottime_ns`, `wall_ns`, `Trust`, `confidence`) ohne `Default`; `confidence`/`importance` auf Endlichkeit + `[0.0, 1.0]` prüfen (fail-closed, nie still klemmen); `pinned` nur mit `Trust::{HumanProvided, System}`.
- **Tests:** `trybuild` Compile-Fail-Test, dass `Observation` ohne `Origin` nicht konstruierbar ist.

### `B-57a`: `EntityId` auf `NonZeroU64` (Sentinel in `contextra-graph` zuerst ablösen)

- **Befund (statisch geprüft).** `src/types/domain/ids.rs:258` definiert `EntityId(pub u64)` mit `new(id) -> Self` (infallibel) und `inner()`. Das öffentliche Tupelfeld erlaubt jedem Crate, `EntityId(0)` zu bauen — und `contextra-graph` **tut das absichtlich**: `csr/inner/mod.rs:45` erzeugt mit `Entity::new(EntityId::new(0), "", "")` einen `sentinel_entity` für leere Plätze im Entitätsvektor, und `csr/graph_index/mutations.rs:94-97` dokumentiert `EntityId(0)` als Belegungsmarke. Gefiltert wird an drei Stellen über `e.id != EntityId::new(0)` (`csr/graph_read/mod.rs:109`, `csr/graph_index/mod.rs:70`, `csr/inner/mod.rs:123`).
- **Folge.** Die Umstellung auf `NonZeroU64` ist **nicht** lokal in `-types` machbar: Sie entzieht `contextra-graph` seine Belegungsmarke. Reihenfolge nach `D-194` (ergänzen → umstellen → entfernen):
  1. In `contextra-graph` den Sentinel durch eine explizite Belegung ersetzen — entweder `Vec<Option<Entity>>` oder ein getrenntes Belegungs-Bitset. Ein Bitset hält die Kompaktheit des Vektors und vermeidet `Option`-Padding je Eintrag; die Wahl entscheidet der Speichervergleich bei 100k Entitäten.
  2. Erst danach in `-types`: `EntityId(NonZeroU64)`, `new(u64) -> Option<Self>`, `get() -> u64`; `inner()` bleibt als Alias bestehen, bis alle Aufrufer umgestellt sind.
  3. `EntityId` kommt in 68 Dateien vor, überwiegend in `contextra-graph` — die Umstellung läuft crate-weise, nicht in einem Commit.
- **Roter Test zuerst.** In `-types`: `entity_id_lehnt_null_ab` (`EntityId::new(0).is_none()`). In `-graph`: ein Test, der einen leeren Platz anlegt und liest, ohne `EntityId(0)` zu verwenden — vor Schritt 1 rot.
- **Abnahme.** `rg 'EntityId::new\(0\)|EntityId\(0\)' crates/` liefert außerhalb von Tests 0 Treffer; `cargo test -p contextra-graph --locked` grün; `size_of::<Option<EntityId>>() == 8` als `const`-Zusicherung (der eigentliche Gewinn).
- **Fallstricke.** Das öffentliche Tupelfeld `pub u64` ersatzlos zu schließen, bricht jeden externen Aufrufer — deshalb `get()` **und** `inner()` übergangsweise anbieten. `EntityId` wird serialisiert (`serde_roundtrips_suite.rs`): Die Null muss beim Deserialisieren fail-closed abgelehnt werden, nicht stillschweigend zu `1` werden.

### `B-101`: `ObserveRejectReason::P0Overflow`, `ContextraError`-Lücken

- **Befund (statisch geprüft).** `ContextraError::UnsupportedFilesystem { .. }` **existiert bereits** (`src/error.rs:561`, mit `FsClass`-Varianten ab Z. 246 und Einordnung in Z. 694). Offen sind damit nur: eine `Panic`-Variante (im Crate nicht vorhanden; Z. 7/14/19 beschreiben nur das Zero-Panic-Prinzip) und `ObserveRejectReason::P0Overflow` — der Typ `ObserveRejectReason` existiert workspace-weit noch **gar nicht**.
- **Umsetzung.**
  1. `ObserveRejectReason` neu anlegen (`P0Overflow`, `LaneFull`, `BudgetExhausted`, `Closed`), `#[non_exhaustive]`. Die Kennung `CTX_ERR_P0_OVERFLOW` der C-ABI bildet darauf ab (`D-204`).
  2. `ContextraError::Panic` **nur** anhängen, wenn ein Aufrufer sie wirklich braucht — der Kern ist zero-panic, eine Panic-Variante ist nur für die FFI-Grenze sinnvoll, die einen fremden Panic abfangen muss (`contextra-ffi`, ab 1.1). Solange `contextra-ffi` nicht existiert, ist die Variante unbegründet: in diesem Fall den Punkt streichen statt auf Vorrat zu bauen.
  3. Jede neue Variante **am Ende** anhängen und `size_of::<ContextraError>() <= 24` nicht verletzen (`src/error.rs:617` hält die Zusicherung bereits).
- **Abnahme.** `const _: () = assert!(size_of::<ContextraError>() <= 24)` bleibt grün; `ObserveRejectReason` ist in `-types` definiert und nirgends sonst (`R-14`).

### `B-102`: Ungenutzte öffentliche API entfernen oder begründen

- **Befund.** Sieben Kandidaten benannt (`HybridQuery(Builder)`, `FusionStrategy`, `TlHfdParams`, `MemoryLink`, `CacheDirective`, `HnswDeletionError`, `ManifestSchemaVersion`). Das frühere `pub fn`-Zähl-Gate ist eine String-Match-Heuristik und wird durch `B-952` (`cargo-public-api` + `syn`-AST) ersetzt; bis dahin ist „Budget 150" eine Richtzahl, kein durchgesetztes Gate.
- **Umsetzung.** Je Kandidat entscheiden und **begründen**, nicht pauschal streichen: (a) Produktiv genutzt → bleibt. (b) Nur in Tests genutzt → nach `contextra-testkit` oder hinter `cfg(test)`. (c) Nirgends genutzt und ohne benannte künftige Verwendung → entfernen. `ManifestSchemaVersion` entfällt ohnehin mit dem alten Kern (`B-537`) und ist deshalb hier nicht zu bearbeiten.
- **Fusionsgewichte (E2):** Nicht anfassen. Die Umstellung Text 0,65 / Vektor 0,35 ist erst nach einer Recall-Messung zulässig (`D-206`, `B-102`-Vermerk) — eine Änderung vorher wäre eine Produktwirkung ohne Beleg.
- **Abnahme.** Für jeden der sieben Kandidaten steht im Commit eine Zeile mit Entscheidung und Grund; `cargo test --workspace --locked` grün.

### `B-53a`: `API.md`

- `crates/contextra-types/API.md` ist veraltet. Entfernen und auf Rustdoc verweisen (`D-119`, gleiches Vorgehen wie `B-53h` im Store). Keine zweite Pflegequelle für dieselbe Information.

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
