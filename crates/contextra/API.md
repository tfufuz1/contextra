# API.md — `contextra` (Ring 4, Fassade & Composition Root)

> **Rang 6 (`D-106`, `D-119`):** Beschreibende Übersicht der öffentlichen API am Ist-Stand. Bei Widerspruch gelten `docs/PRODUKTSPEZIFIKATION.md`, `docs/SPEC.md`, `capabilities.toml` und [`PLAN.md`](PLAN.md).

## 1. Verantwortung & Invarianten

- **Composition Root (`D-141`):** Öffnet intern die `Engine` (nicht re-exportiert) und baut optional den HTTP-Embedding-Provider über `contextra-infer-http` (`Feature http-embeddings`).
- **Fassadengrenze (`I-FAS-1`, `I-FAS-2`):** `contextra-cli` und `contextra-mcp` hängen ausschließlich von `contextra` (ohne Kanten zu `engine`, `store`, `infer-http`) ab. `Contextra` trägt höchstens 20 öffentliche Methoden (aktuell 10).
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
