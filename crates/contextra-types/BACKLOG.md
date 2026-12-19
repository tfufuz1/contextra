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

### `B-100`: Rest — `EraseStage::Restricted` & Verdrahtung der Konstanten (`R-14`)

- **Erledigt in `-types`:** `DeploymentProfile::Micro`, `RetentionClass` (`LegalHold { reason_id: u64 }`), `StepFloor` an `access_count >= 50` gekoppelt, `src/constants.rs` (alle Konstanten aus `SPEC` Anhang A, `ERASE_RESERVE_MIN` = `20/72/264 MiB`, `MAX_LOCKED_VAULT_BYTES`, `INV-ENOSPC-1` als Const-Assert).
- **Offen (fremde Crates, Übergabe an `B-547`):** `EraseStage::Restricted` liegt in `contextra-engine/src/erasure/mod.rs:45` (Folgen: `contextra/src/erase.rs`, `contextra-mcp/src/tools_erase.rs:63-68` exhaustives Match). Doppeldefinitionen ablösen und auf `contextra_types::constants` verweisen: `contextra-vector/src/index.rs:258` (`RECALL_EF_FLOOR`), `contextra-store/src/segments.rs:13` (`DEFAULT_ERASE_RESERVE_BYTES`), `contextra-engine/src/collection/mod.rs:124` (`MAX_RECORD_BYTES`).
- **Abnahme.** `rg 'ERASE_RESERVE_MIN|RECALL_EF_FLOOR' crates` zeigt je Konstante genau eine Definition.
- **Übergabe `B-202` (`contextra-sys`).** `MAX_LOCKED_VAULT_BYTES` ist hier fertig (`constants.rs:34`). `contextra-sys` darf `contextra-types` laut `capabilities.toml` noch nicht importieren (`may_depend_on = []`); die Kante ergänzt der Agent von `B-202`, in `types` ist nichts zu tun.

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
