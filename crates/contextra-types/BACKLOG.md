# Backlog: `contextra-types`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-types --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-types`).
- **Änderungen wirken auf:** allen anderen Crates (öffentliche Typen).
- **Neue Kennungen:** `B-100` bis `B-149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-102` | P2 | Rest: (1) Fusionsgewichte (E2), erst Recall messen. (2) `MemoryLink` samt Feld `ContextChunk::links` und `LinkRelation` prüfen und entfernen: Kein Crate liest das Feld, aber `contextra-text/src/inverted/tests/search_tests.rs` setzt `links: Vec::new()`; beides muss in einem Commit fallen. Gespeicherte JSON-Formen mit `links` müssen lesbar bleiben. | Recall-Messung; (2) Fenster ohne parallele Arbeit an `text` | `D-202`, `D-179` | Statisch geprüft |
| `B-103` | P2 | Rest der Store-Kern-Typen: `SegmentId`, `SourceId`, `ByteLen`, `Lsn` erst mit benanntem Aufrufer anlegen; `ExpectedVersion`/`EraseStage` in `contextra-engine` durch die Typen hier ersetzen (`B-105`). | `B-105` | `D-207`, `D-209`, `D-211` | Soll |
| `B-105` | P2 | Engine übernimmt `contextra_types::{EraseStage, ExpectedVersion}` und streicht die eigenen: `erasure/mod.rs` (`EraseStage`, JSON bleibt gleich; `match` braucht `CryptoErased`), `commit/mod.rs` (`ExpectedVersion::Exactly(u64)` wird `Exactly(KeyVersion)`, `0` an der Eingabe als `InvalidInput` ablehnen). | — | `D-101`, `D-201` | Statisch geprüft |
| `B-107` | P3 | Rest: `README.md` behauptet, `src/erasure.rs` sei entfernt; die Datei ist die Definition der Löschtypen. Satz berichtigen. | — | — | Statisch geprüft |
| `B-108` | P3 | `src/budget.rs` an `D-186` Nr. 1 angleichen: `DegradedSignal` ist nicht `#[non_exhaustive]`, `Graph` und `IndexCatchingUp` fehlen; `SearchBudget` hat weder `signal_expired` noch `cancel()`. Die Engine rechnet die Signalgrenze deshalb selbst (`search/deadline.rs`). | — | `D-186` | Statisch geprüft |

## Spezifikationen

### `B-103`: Store-Kern-Typen

- **Konstanten exakt nach `SPEC` §5.9 und Anhang A**, nicht nach älteren Entwürfen: `GROUP_WINDOW_US_MAX = 250` (Mikrosekunden, **nicht** `GROUP_WINDOW_MS = 500`) und `RELOCATE_DEAD_RATIO_BPS: u16 = 5_000` (ganzzahlige Basispunkte, **nicht** `f64 = 0.5`). Beide Formen waren bis `D-209` widersprüchlich im Umlauf; die Begründung steht in `D-209` Abschnitt 8.
- Newtypes mit `NonZeroU64`/`NonZeroU32` wie in `D-207` Abschnitt 3.1 und im Typregister des Entwurfs: `SubjectId`, `SegmentId`, `KeyVersion`, `RegisterId`, `SourceId`, `DekId`, `ByteLen`, `Lsn`. `ExpectedVersion::Exactly` nimmt `KeyVersion`, nicht `u64`.
- `ProfileId` (`From<DeploymentProfile>` / `TryFrom<u32>`) gehört hierher, nicht in den Store (`SPEC` §5.9, Abschnitt „Profilkennung").

## Wissen für Änderungen

- `ErrorClass::Deadline` (B-104): `Timeout`, `SandboxTimeout`, `TransactionTimeout`. `CommitTimeout` ist `OutcomeUnknown`, weil der Commit trotz abgelaufener Wartezeit dauerhaft werden kann. `contextra-cli` muss `Deadline` auf Exit `9` abbilden (heute über den Platzhalterarm Exit `1`).
- `ContextChunk`, `QueryRewriteOutput`, `ScoredEntry` (und in `ports` `WalOp`, `StagedOp`, `FrozenCollectionView`) haben handgeschriebene `Debug`-Ausgaben ohne Inhalte; neue Felder dort mit Bedacht ergänzen.
- Konstanten aus `constants.rs` sind die einzige Definition (`RECALL_EF_FLOOR`, `ERASE_RESERVE_MIN_*`); `vector` und `store` verweisen darauf (B-100 erledigt).

- Neue `ContextraError`-Varianten nur am Ende anhängen, `size_of <= 24` Byte (`R-6`). Jede braucht eine Zeile in `src/fehler_tabelle.rs` (sonst übersetzt der Test nicht); Tests unter `tests/` können Vollständigkeit wegen `#[non_exhaustive]` nicht erzwingen.
- `DR1-03`: `Panic` (nur Kategorie, nie Panic-Text), `ReadOnlyFilesystem`, `ColdReloadRequiresDirectIo`; `DegradedCause`, `EraseStage`, `DekId`, `KeyVersion`, `ExpectedVersion`, Scrub-/Platz-Konstanten. `ErrorClass::Internal` bildet `Panic` auf `CTX_ERR_INTERNAL` ab: die FFI-Grenze (`DR2-20`) muss die Variante selbst auf `CTX_ERR_PANIC` abbilden.
- `ProvenanceRecord` beschreibt Suchsignale, nicht die Herkunft einer Beobachtung (`Origin`).
- `B-47a` erledigt: `Origin`/`Observation` entstehen nur über `try_from` aus `OriginParts`/`ObservationParts` (`src/types/observation.rs`), gelesen wird über `Deref`. Alle `_ctx.`-Namen stehen in `src/metadata.rs`. `Observation` hat kein `importance` (`D-188`). Kein Serde auf `Origin`/`Observation`, solange kein Aufrufer sie überträgt.
- `MemoryType` und `DecayFunction` existieren bereits in `src/types/importance.rs`.

## Erledigt (types-Prüfung)

S1 `ErasureError::kind()`, S2 Erasure-Pfad ohne Gate, S3 validierende Deserialisierung, S4 `DetMap`-Reihenfolge ohne `+aes`-Abhängigkeit, S5 exakter Zahlvergleich (types und Engine-`MetadataIndex`), S6 Prüfung von `FusionWeights`/`ImportanceScore`/Feldnamen, S7 `EntityId` ohne `From<&str>`, S8 `Busy` → `Overloaded`, `InsufficientSpace` → `ReadOnlyDegraded`, S9 JSON-Fehler ohne Eingabewerte, S10 f64-Akkumulation in `DistanceMetric::compute` und `Embedding::normalize`, S11 `MAX_FILTER_VALUES`.
