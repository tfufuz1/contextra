# API.md — `contextra` (Ring 4, Fassade & Composition Root)

> **Rang 6 (`D-106`, `D-119`):** Beschreibende Übersicht der öffentlichen API am Ist-Stand. Bei Widerspruch gelten `docs/PRODUKTSPEZIFIKATION.md`, `docs/SPEC.md`, `capabilities.toml` und [`PLAN.md`](PLAN.md).

## 1. Verantwortung & Invarianten

- **Composition Root (`D-141`):** Öffnet intern die `Engine` (nicht re-exportiert) und baut optional den HTTP-Embedding-Provider über `contextra-infer-http` (`Feature http-embeddings`).
- **Fassadengrenze (`I-FAS-1`, `I-FAS-2`):** `contextra-cli` und `contextra-mcp` hängen ausschließlich von `contextra` (ohne Kanten zu `engine`, `store`, `infer-http`) ab. `Contextra` trägt höchstens 20 öffentliche Methoden (aktuell 12; Snapshot `tests/api_surface.rs`).
- **Sicherheit:** `#![forbid(unsafe_code)]`, Zero-Panic-Gate im Produktionscode. Passphrasen werden mit `zeroize::Zeroizing<String>` gehalten und im `Debug` maskiert.

## 2. Öffentliche API (`src/lib.rs`)

### 2.1 Einstiegspunkte

| Symbol | Signatur | Verhalten & Fehler |
| --- | --- | --- |
| `builder` | `pub fn builder(path: impl Into<PathBuf>) -> ContextraBuilder` | Erzeugt einen Builder für `path` (unverschlüsselt, `TenantId::SYSTEM`). |
| `open` | `pub async fn open(path: impl Into<PathBuf>) -> Result<Contextra, ContextraError>` | Kurzform für `builder(path).build().await`. |

### 2.2 `ContextraBuilder` (`src/builder.rs`)

| Methode | Signatur | Beschreibung |
| --- | --- | --- |
| `new` | `pub fn new(path: impl Into<PathBuf>) -> Self` | Standardkonfiguration für `path`. |
| `with_encryption_passphrase` | `pub fn with_encryption_passphrase(self, passphrase: impl Into<String>) -> Self` | Aktiviert Ruhezustandsverschlüsselung (leere Passphrase → `InvalidInput` vor Netzwerk-Probe). |
| `with_durability` | `pub fn with_durability(self, mode: DurabilityMode) -> Self` | WAL-Durability-Modus. |
| `with_erasure_config` | `pub fn with_erasure_config(self, config: ErasureConfig) -> Self` | Konfiguration des Löschkerns. |
| `with_tenant` | `pub fn with_tenant(self, tenant: TenantId) -> Self` | Mandant der Instanz. |
| `with_provider` | `pub fn with_provider(self, config: ProviderConfig) -> Self` | *(Feature `http-embeddings`)* Embedding-Provider über `contextra-infer-http`. |
| `build` | `pub async fn build(self) -> Result<Contextra, ContextraError>` | Prüft Pfad/Passphrase, baut Provider (`Unreachable` bei vorübergehendem Fehler, `InvalidInput` bei Konfigurationsfehler) und öffnet die Engine. |

### 2.3 `Contextra` (`src/lib.rs`)

| Methode | Beschreibung |
| --- | --- |
| `tenant(&self) -> TenantId` | Tenant dieser Instanz. |
| `provider(&self) -> &ProviderStatus` | Zustand des Embedding-Providers (`Disabled`, `Ready`, `Unreachable`). |
| `create_collection(&self, name: CollectionName, dim: u32, fingerprint: &[u8]) -> Result<CollectionHandle, ContextraError>` | Legt Collection an oder prüft bestehende Bindung (`dim == 0` für reine Text-Collection). |
| `collection(&self, name: &CollectionName) -> Result<CollectionHandle, ContextraError>` | Öffnet bestehende Collection (`NotFound` bei Fehlen). |
| `collections(&self) -> Result<Vec<CollectionName>, ContextraError>` | Namen aller Collections dieses Tenants. |
| `ingest_path(&self, collection: &CollectionName, root: impl AsRef<Path>) -> Result<IngestReport, ContextraError>` | Liest Datei/Ordner (TXT, Markdown, PDF, DOCX) idempotent per BLAKE3 ein; legt neue Collection bei `ProviderStatus::Unreachable` nicht als `dim == 0` an (`Overloaded`). |
| `search_text(&self, collection: &CollectionName, query: &str, k: usize) -> Result<SearchResponse, ContextraError>` | Textsuche bzw. hybride Suche bei aktivem Provider (`degraded` bei Providerfehler). |
| `delete_source(&self, collection: &CollectionName, source: &str, soft: bool) -> Result<EraseReport, ContextraError>` | Weiches Retire (`soft = true`) oder physisches Löschen bis `Purged` mit Plattenscan (`DiskCheck`). |
| `recall(&self, collection: &CollectionName, query: &str, opts: RecallOptions) -> Result<RecallContext, ContextraError>` | Budgetierter Kontext mit Belegen und `install.key`-Rahmung (`D-123`, `D-177`, Rahmung im Engine-Packer). Fehler: `NotFound`; Providerfehler → `degraded` (BM25-only). |
| `compact(&self, collection: &CollectionName) -> Result<bool, ContextraError>` | Verdichtet bei erreichtem `compact_retired_ratio` (`D-95`); `Ok(false)` ohne Bedarf oder bei Schreibkonflikt. |
| `purge(&self) -> Result<EraseReport, ContextraError>` | Entfernt alle retirten Datensätze physisch und prüft die Platte (`DiskCheck`). |
| `close(self) -> Result<(), ContextraError>` | Schließt die Instanz dauerhaft und gibt die Verzeichnissperre frei. |

### 2.4 Weitere Module & Typen

- **`provider` (`src/provider.rs`):** `ProviderStatus::{Disabled, Ready, Unreachable}`, sowie unter Feature `http-embeddings` `ProviderConfig`, `ProviderKind`, `FactoryError`.
- **`ingest` (`src/ingest.rs`):** `IngestReport`, `SkippedFile`, `CHUNKER_VERSION`, `chunk_text(&str) -> Vec<Section>`.
- **`erase` (`src/erase.rs`):** `EraseReport`, `VerifyReport`, `DiskCheck::{NotPossible(NotCheckable), Clean { files, marks }, Residue { occurrences }}`, `NotCheckable::{TextTooShort, Encrypted}`, `verify_erased(&Path, &str) -> Result<VerifyReport, ContextraError>`, `source_hash(&str) -> String`, `unix_timestamp_s() -> u64`.
- **Re-Exports:** `CollectionHandle`, `DocumentWrite`, `IngestChunk`, `SearchQuery`, `SearchResponse`, `HydratedHit`, `RecallContext`, `RecallOptions`, `Principal`, `ScopeOpts`, `ExpectedVersion`, `WriteOutcome`, `BulkOutcome`, `EraseOutcome`, `EraseStage`, `EraseTarget`, `ErasureConfig`, `DurabilityMode`, `DegradePolicy`, `Section`, `CollectionName`, `ContextraError`, `DocKey`, `ErrorClass`, `TenantId`.

## 3. Feature-Flags (`Cargo.toml`)

- `default = ["http-embeddings"]`
- `http-embeddings = ["dep:contextra-infer-http"]`

## 5. Skizze offener Fassadenfunktionen (`B-32`, nicht implementiert)

Bewusst **ohne Stubs**: Solange der Unterbau fehlt, existiert die Methode nicht (keine
vorgetäuschte Fähigkeit). Signaturen sind die Übergabe an `contextra-mcp` und `contextra-cli`.

| Funktion | Signatur (Vorschlag) | Fehlerklassen | Blocker |
| --- | --- | --- | --- |
| `reembed` | `async fn reembed(&self, collection: &CollectionName) -> Result<ReembedReport, ContextraError>` | `Input` (Provider fehlt/`Disabled`), `Overloaded` (Provider `Unreachable`), `NotFound`, `Conflict` | `B-26(2)`: Engine lehnt Modellwechsel mit `ModelMismatch` ab; vorhanden ist nur `reembed_bind_fingerprint` (atomares Umschalten), kein Neu-Einbetten der Chunks. |
| `wal_inspect` | `fn wal_inspect(data_dir: &Path) -> Result<WalReport, ContextraError>` (frei, ohne offene Instanz) | `Input`, `NotFound`, `Corruption` | `inspect_wal_dir`/`repair_wal_dir` liegen in `contextra-store` (`wal/mfw5.rs:1461`, `:1546`); die Fassade hat laut `capabilities.toml` keine Kante zu `store`. Benötigt Re-Export über `engine` (Besitzer: Engine/Store). |
| `wal_repair` | `fn wal_repair(data_dir: &Path, policy: WalTailPolicy) -> Result<WalRepairReport, ContextraError>` | wie `wal_inspect`, zusätzlich `AlreadyLocked` | wie oben |
| `doctor` | `async fn doctor(&self) -> Result<DoctorReport, ContextraError>` | `Degraded` bei Teilbefund (Bericht statt Fehler) | Provider-/Collection-/Plattenprüfungen sind aus der Fassade heraus möglich (`provider()`, `collections()`, `verify_erased`); WAL-Teil hängt an `wal_inspect`. |

`I-FAS-2`: Mit allen vier Methoden bliebe `Contextra` bei höchstens 16 öffentlichen Methoden.
