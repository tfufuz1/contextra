# Backlog: `contextra-types`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-types --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-types`).
- **Änderungen wirken auf:** allen anderen Crates (öffentliche Typen).
- **Neue Kennungen:** `B-100` bis `B-149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-102` | P2 | Rest: (1) Fusionsgewichte (E2), erst Recall messen. (2) `MemoryLink` samt Feld `ContextChunk::links` und `LinkRelation` entfernen: Außerhalb von `types` gibt es seit den `text`-Änderungen keinen Nutzer mehr (`rg`, Stand `6402b3589`). Gespeicherte JSON-Formen mit `links` müssen lesbar bleiben. | (1) Recall-Messung; (2) Erlaubnis, eine öffentliche Schnittstelle zu entfernen | `D-202`, `D-179` | Statisch geprüft |
| `B-103` | P2 | Rest der Store-Kern-Typen: `SegmentId`, `SourceId`, `ByteLen`, `Lsn` erst mit benanntem Aufrufer anlegen; `ExpectedVersion`/`EraseStage` in `contextra-engine` durch die Typen hier ersetzen (`B-105`). | `B-105` | `D-207`, `D-209`, `D-211` | Soll |
| `B-105` | P2 | Engine übernimmt `contextra_types::{EraseStage, ExpectedVersion}` und streicht die eigenen: `erasure/mod.rs` (`EraseStage`, JSON bleibt gleich; `match` braucht `CryptoErased`), `commit/mod.rs` (`ExpectedVersion::Exactly(u64)` wird `Exactly(KeyVersion)`, `0` an der Eingabe als `InvalidInput` ablehnen). | — | `D-101`, `D-201` | Statisch geprüft |

## Spezifikationen

### `B-103`: Store-Kern-Typen

- **Konstanten exakt nach `SPEC` §5.9 und Anhang A**, nicht nach älteren Entwürfen: `GROUP_WINDOW_US_MAX = 250` (Mikrosekunden, **nicht** `GROUP_WINDOW_MS = 500`) und `RELOCATE_DEAD_RATIO_BPS: u16 = 5_000` (ganzzahlige Basispunkte, **nicht** `f64 = 0.5`). Beide Formen waren bis `D-209` widersprüchlich im Umlauf; die Begründung steht in `D-209` Abschnitt 8.
- Newtypes mit `NonZeroU64`/`NonZeroU32` wie in `D-207` Abschnitt 3.1 und im Typregister des Entwurfs: `SubjectId`, `SegmentId`, `KeyVersion`, `RegisterId`, `SourceId`, `DekId`, `ByteLen`, `Lsn`. `ExpectedVersion::Exactly` nimmt `KeyVersion`, nicht `u64`.
- `ProfileId` (`From<DeploymentProfile>` / `TryFrom<u32>`) gehört hierher, nicht in den Store (`SPEC` §5.9, Abschnitt „Profilkennung").

## Wissen für Änderungen

- `Debug` ohne Inhalte gilt auch für `FilterExpr`, `Embedding`, `Entity` und `Edge` (`B-110`).
- `SearchBudget::signal_expired` und `cancel()` gibt es seit `B-108`; `contextra-engine` (`search/deadline.rs`, `signals_expired`) rechnet die Signalgrenze noch selbst und kann darauf umgestellt werden. `DegradedSignal::{Graph, IndexCatchingUp}` erzeugt noch niemand.
- Abdeckung: Ein `llvm-cov`-Target, das mehrere Worktrees teilen, mischt fremde Quelldateien (0 %) in Bericht und `TOTAL`. Nur Zeilen des eigenen Worktrees summieren.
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

## Erledigt (Durchsicht 2026-12-26)

`B-108` `a198c2695`, `B-109` `0ab8b5ccf`, `B-110`/`B-113` `66d2df8ed`, `B-111` `2a8a36bde`, `B-112` `9b57122f1`, `B-114` `581e78443`, Tests `6402b3589`. Verhaltensänderung: `TokenBudget::reserve` meldet `LimitExceeded` statt `Internal`; `Layer`-Löschfehler tragen Layer und Klasse.

Geprüft: Crate-Tests (134 + 3 + 144 + 5), `cargo check --workspace --all-targets`, `clippy -D warnings`, Zero-Panic-Lauf, `fmt`, Benches im Testmodus (ohne Messung). Rot-Probe: 8 von 8 Tests in `tests/grenzen_und_redaktion_suite.rs` scheitern ohne die Korrekturen.

Zeilenabdeckung `src/`: 90,48 % auf 97,74 % (90 von 3988 offen, Tests in `src` mitgezählt). Offen sind überwiegend `panic!`-Arme und Meldungstexte der Tests in `src`. In Produktionscode: nicht auslösbare Zweige (`write!` in einen `String` in `types/domain/misc.rs`, `Category::Io` in `json_error_summary`, `ProvenanceSignalKind::EdgeReinforcement.as_str` nur im Sortiergleichstand).
