# Contextra — Globale Mikrofeingranulare Schnittstellenspezifikation

**Repository:** `contextra` (Workspace-Root) · **Generiert am:** 2026-12-08
**Erzeugt durch:** `scripts/generate_interface_spec.py` (automatisierte, reproduzierbare Vollanalyse aller Workspace-Crates)
**Methodik:** Statische Extraktion aller `pub`-Symbole (Traits, Structs, Enums, Funktionen, Typ-Aliase, Konstanten) aus jedem `src/**/*.rs` je Crate, angereichert mit den Original-Doc-Kommentaren (`///`, `//!`), den `Cargo.toml`-Metadaten (Abhängigkeiten, Feature-Flags) und der `lib.rs`-Re-Export-Oberfläche. Test-Module (`#[cfg(test)] mod tests`) sind ausgeschlossen.

> **Hinweis zur Reproduzierbarkeit:** Dieses Dokument wird bei jedem Lauf von `scripts/generate_interface_spec.py` vollständig neu aus dem aktuellen Quellcode-Stand erzeugt. Es spiegelt exakt den Commit wider, gegen den es generiert wurde — bei Architekturänderungen (neue Crates, geänderte Traits/Ports) einfach das Skript erneut ausführen.

## Umfang der Analyse

| Kennzahl | Wert |
|---|---|
| Analysierte Fach-Crates (`crates/*`) | 15 |
| Extrahierte öffentliche Symbole gesamt | **2936** |
| — davon Public Traits (Schnittstellen im engeren Sinn) | 78 |
| — davon Public Structs | 476 |
| — davon Public Enums | 128 |
| — davon Public Funktionen | 2059 |
| — davon Typ-Aliase | 31 |
| — davon Konstanten | 164 |

---

## 1. Ring-Architektur (Layering-Modell, DAG-Invariante)

Contextra erzwingt ein striktes 5-Ring-Schichtenmodell. Abhängigkeiten dürfen **ausschließlich von höheren auf niedrigere Ringe** verlaufen (keine Aufwärtskanten, P5-Invariante).

| Ring | Name | Verantwortung | Merkmal |
|---|---|---|---|
| **0** | Foundation & Pure Numerics/Types | Domänentypen, Traits/Ports, Kryptographie, Mathematik, Vektor-/Text-/Graph-Primitive | **Kein `tokio`** — Sync-Kern, async-Schale (P26) |
| **1** | Persistence & Cache | LSM-Tree-Storage, WAL, Block-Cache, Time-Travel-Checkpoints | Async-I/O nur an den Rändern |
| **2** | External Adapters & Sandboxing | Candle/GGUF-, Ollama-, ONNX-Inferenz, WASM-Sandbox | Blätter im Abhängigkeitsgraphen |
| **3** | Orchestration & Cognition | Transaktions-Engine, Collection-Engine, Kompaktierung, Privacy-Gateway, Routing, Agent-Workflows | Geschäfts-/Orchestrierungslogik |
| **4** | Boundary & Composition Roots | Öffentliche Fassade (`contextra`), MCP-Server, Python-Bindings | Einzige Composition Root |

**Unsafe-Inseln:** `contextra-sys`, `contextra-simd` (einzige Crates ohne `#![forbid(unsafe_code)]`).

**Locking-Disziplin:** `collections (RwLock) → kv_locks (KvKeyLocks) → embedder (RwLock)`, Shard-Indizes strikt aufsteigend akquirieren, kein `.await` unter gehaltenem Sync-Lock.

---

## 2. Crate-Inventar nach Ring (Navigationsübersicht)

**Ring 0 — Foundation:** `contextra-types`, `contextra-ports`, `contextra-sys`, `contextra-simd`, `contextra-crypto`, `contextra-vector`, `contextra-text`, `contextra-graph`, `contextra-rank`, `contextra-core`

**Ring 1 — Persistence & Cache:** `contextra-store`, `contextra-checkpoint`

**Ring 2 — External Adapters & Sandboxing:** 

**Ring 3 — Orchestration & Cognition:** `contextra-engine`, `contextra-db`

**Ring 4 — Boundary & Composition Roots:** `contextra`, `contextra-mcp`

**Tooling:** `contextra-testkit`

---

## 3. Legende der Crate-Abschnitte

1. **Metadatentabelle** — Ring, Migrationsstatus, Zweck, Unsafe-Deklaration, Abhängigkeiten.
2. **Architekturbeschreibung** — Original-`//!`-Kopfkommentar aus `lib.rs`.
3. **Modul- und Re-Export-Oberfläche** — exakte `pub mod`/`pub use`-Deklarationen; definiert die von außen sichtbare API-Grenze.
4. **Feature-Flags** — Cargo-Features und Aktivierungsketten.
5. **Schnittstellen (Public Traits)** — vollständige Methodensignaturen.
6. **Öffentliche Datentypen** — Structs (Felder) und Enums (Varianten).
7. **Typ-Aliase / Konstanten**.
8. **Öffentliche Funktionen** — vollständige Signaturen mit Kurzbeschreibung.

---

## `contextra-types`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | Fertig |
| **Zweck** | Kanonische Domänenmodelle, IDs, Budgets, Filter-AST und Fehlertypen. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | — |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `bincode`, `blake3`, `bytes`, `serde`, `serde_json`, `sha2`, `thiserror` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod durability;
pub mod error;
pub mod error_dto;
pub mod model_fingerprint;
pub mod narrow;
pub mod retrieval_strategy;
pub mod schema;
pub mod tenant_scope;
pub mod tombstone;
pub mod types;
pub mod erasure;
pub mod ids;
pub mod refs;
pub mod witness;
pub use narrow::try_narrow;
pub use erasure::{ AwaitLevel, Cursor, EraseTarget, ErasureError, ErasureException, ErasurePolicy, ErasureReason, ErasureState, ErasureStatus, Guarantee, LayerErrorKind, LayerProgress, LayerState, LayerStatus, ReinsertPolicy, TargetKind, };
pub use ids::{ CatalogColId, ChunkSlot, CollectionName, CommitSeq, ErasureId, FileId, GateId, GenerationId, Seq, StoreId, Timestamp, };
pub use refs::{CollectionRef, DocKey, OperatorRef, SubjectRef, TenantRef, MAX_REF_LEN};
pub use durability::DurabilityMode;
pub use error::{ CapabilityUnsupportedDetail, ChecksumMismatchDetail, ContextraError, CrossDeviceLinkDetail, FsClass, HnswDeletionError, LimitExceededDetail, ModelLoadDetail, ModelMismatchDetail, OrphanedVectorReferenceDetail, PoisonCauseKind, Result, TimeoutDetail, WalCorruptionDetail, WalTailAmbiguousDetail, WalTruncationDetectedDetail, };
pub use error_dto::ContextraErrorDto;
pub use model_fingerprint::ModelFingerprint;
pub use retrieval_strategy::RetrievalStrategy;
pub use schema::{DocIdWidth, ManifestSchemaVersion};
pub use tenant_scope::{TenantScopeViolation, TenantScoped};
pub use tombstone::{SeqBitTombstone, TombstoneSemanticsCheck};
pub use types::*;
pub use witness::{RequestContext, SagaRecord, ScanMethod};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |
| `docid-128` | `[]` |
| `auto-extraction-opt-out` | `[]` |

### Schnittstellen — Public Traits (1)

**`TombstoneSemanticsCheck`** — ** (`src/tombstone.rs`)

```rust
pub trait TombstoneSemanticsCheck {
/// Returns `true` if the sequence number or flags indicate a soft-deleted tombstone.
    fn is_tombstone(seq: u64, flags: u8) -> bool;

    /// Encodes a sequence number as an 8-byte little-endian tombstone payload with `TOMBSTONE_BIT` set.
    fn make_tombstone(seq: u64) -> Vec<u8>;
}
```

### Öffentliche Datentypen — Structs (66)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `CapabilityUnsupportedDetail` | `{ /// Unique capability identifier. pub capability: String, /// Detail text describing why capability is unsupported. pub reason: String, }` | Details of [`ContextraError::CapabilityUnsupported`]. | `src/error.rs` |
| `CatalogColId` | `(tuple/unit)` | Dichte `u32`-Collection-ID pro `TenantId` im Store-Katalog (`SPEC §5.1`, `D-86`, `D-97`). | `src/ids.rs` |
| `ChecksumMismatchDetail` | `{ /// File path of corrupted storage block. pub path: String, /// Block identifier. pub block_id: u64, }` | Details of [`ContextraError::ChecksumMismatch`]. | `src/error.rs` |
| `ChunkSlot` | `(tuple/unit)` | Dichte Chunk-Slot-Nummer innerhalb `(TenantId, CatalogColId, GenerationId)` (`D-68`, `D-86`, `V2`). | `src/ids.rs` |
| `CollectionId` | `(tuple/unit)` | — | `src/types/domain/ids.rs` |
| `CollectionName` | `(tuple/unit)` | Validierter Collection-Name (`1..=64` Zeichen ASCII `[a-zA-Z0-9_-]`, `SPEC §5.1`). | `src/ids.rs` |
| `CommitSeq` | `(tuple/unit)` | Streng monotone Commit-Sequenznummer aus dem WAL-Writer-Aktor (`D-66`, `D-79`, `I-3`). Bewusst **ohne** `From<u64>`, **ohne** `From<TxId>` und **ohne… | `src/ids.rs` |
| `ConfigFingerprint` | `{ /// LLM-Modell-ID (z.B. "llama-3.2-3b-instruct") pub model_id: String, /// Quantisierungsgrad als String: "Q4_K_M", "Q8_0", "F16", "BF16". /// EXPLIZIT Teil de… }` | — | `src/types/domain/misc.rs` |
| `ContextChunk` | `{ /// Document identifier associated with this chunk. pub doc_id: DocId, /// Text content of the chunk. pub content: String, /// Computed relevance score. pub re… }` | — | `src/types/saos.rs` |
| `ContextWindow` | `{ /// List of included context chunks. pub chunks: Vec<ContextChunk>, /// Total aggregated token count. pub total_tokens: usize, /// Indicates whether context ch… }` | — | `src/types/saos.rs` |
| `ContextraErrorDto` | `{ /// Stable string identifier for the error variant (e.g. `"NotFound"`, `"PolicyViolation"`). pub kind: String, /// Human-readable error message. pub message: S… }` | — | `src/error_dto.rs` |
| `CrossDeviceLinkDetail` | `{ /// Path of source file. pub source_path: String, /// Path of target file. pub target_path: String, }` | Details of [`ContextraError::CrossDeviceLink`]. | `src/error.rs` |
| `Cursor` | `(tuple/unit)` | Undurchsichtiger Wiederaufnahmepunkt eines Layers. Maximal 256 Byte (Journal-Limit). | `src/erasure.rs` |
| `DocId` | `(tuple/unit)` | — | `src/types/domain/ids.rs` |
| `DocId` | `(tuple/unit)` | — | `src/types/domain/ids.rs` |
| `DocRef` | `{ /// Optionaler Betroffener (Subject). pub subject: Option<SubjectRef>, /// Eindeutiger Dokumentenschlüssel innerhalb des Clusters. pub key: DocKey, }` | Eindeutige Dokumentenadresse: Betroffener ist unveränderlicher Teil der Identität (SPEC 7.2, D-70). | `src/ids.rs` |
| `Edge` | `{ /// Source entity identifier. pub from: EntityId, /// Destination entity identifier. pub to: EntityId, /// Relationship label. pub label: Arc<str>, /// Numeric… }` | — | `src/types/domain/misc.rs` |
| `Embedding` | `{ /// Raw vector data elements. pub data: Vec<f32>, }` | — | `src/types/domain/document.rs` |
| `Entity` | `{ /// Unique entity ID. pub id: EntityId, /// Canonical human-readable name. pub name: Arc<str>, /// Categorical entity type. pub entity_type: Arc<str>, /// Flex… }` | — | `src/types/domain/misc.rs` |
| `EntityId` | `(tuple/unit)` | — | `src/types/domain/ids.rs` |
| `ErasureId` | `(tuple/unit)` | 16-Byte Lösch-Identifikator (SPEC 7.4, TY-09). | `src/ids.rs` |
| `ErasurePolicy` | `{ /// Umgang mit erneuten Schreibzugriffen. pub reinsert: ReinsertPolicy, /// SLA-Frist in Sekunden (`0` = Defaultwert des Workers). pub sla_secs: u64, /// Erlau… }` | Richtlinienparameter für einen Löschauftrag. | `src/erasure.rs` |
| `ErasureStatus` | `{ /// Auftrags-ID. pub id: ErasureId, /// Aktueller Zustand im Zustandsautomaten. pub state: ErasureState, /// Erreichte Garantie. pub reached: Guarantee, /// St… }` | Öffentlicher Statusbericht eines Löschauftrags (ohne Schlüssel, Namen oder Terme). | `src/erasure.rs` |
| `FileId` | `(tuple/unit)` | 16-Byte Dateikennung (SPEC F.1). | `src/ids.rs` |
| `FusionWeights` | `{ vector: f32, text: f32, graph: f32, /// Reserved for future metadata-signal fusion; currently always 0.0. Do not expose a public constructor parameter for this… }` | — | `src/types/saos.rs` |
| `GateId` | `(tuple/unit)` | 16-Byte Gate-Kennung für ReadGate-Einträge (SPEC F.9). | `src/ids.rs` |
| `GenerationId` | `(tuple/unit)` | Generations-ID einer Collection für zweiphasiges `compact()` (`D-86`, `V2`). | `src/ids.rs` |
| `Guarantee` | `{ /// G1: Lesezugriff durch aktives Gate blockiert. pub gated: bool, /// G3: Physische Bereinigung und Verifikation abgeschlossen. pub purged: bool, /// G2: Kryp… }` | Erreichte Garantien eines Löschauftrags. Invariante: `purged ⇒ gated` und `crypto_erased ⇒ gated`. | `src/erasure.rs` |
| `HybridQuery` | `{ /// Optional full-text query string. pub text_query: Option<String>, /// Optional vector query embedding. pub vector_query: Option<Vec<f32>>, /// Optional star… }` | — | `src/types/saos.rs` |
| `HybridQueryBuilder` | `{ text_query: Option<String>, vector_query: Option<Vec<f32>>, graph_start_node: Option<String>, graph_strategy: Option<GraphTraversalStrategy>, fusion_weights: O… }` | — | `src/types/saos.rs` |
| `ImportanceScore` | `(tuple/unit)` | — | `src/types/importance.rs` |
| `LayerProgress` | `{ /// Wiederaufnahmepunkt (`None` = Layer abgeschlossen). pub cursor: Option<Cursor>, /// Anzahl bearbeiteter Einheiten. pub units_done: u64, /// Anzahl freigege… }` | Fortschrittsbericht eines Layers während der Bereinigung. | `src/erasure.rs` |
| `LayerStatus` | `{ /// Logischer Name des Layers. pub layer: String, /// Aktueller Zustand des Layers. pub state: LayerState, /// Aktuelle Versuchsnummer. pub attempt: u32, /// O… }` | Status eines einzelnen Layers in [`ErasureStatus`]. | `src/erasure.rs` |
| `LimitExceededDetail` | `{ /// Configured or default result limit. pub limit: usize, /// Context description of the scan or operation. pub context: String, }` | Details of [`ContextraError::LimitExceeded`]. | `src/error.rs` |
| `MemoryImportance` | `{ /// Base LLM or heuristic evaluation score. pub base_score: ImportanceScore, /// Recency decay function strategy. pub decay: DecayFunction, /// Transaction ID… }` | — | `src/types/importance.rs` |
| `MemoryLink` | `{ /// The target document ID. pub target: DocId, /// The type of relationship. pub relation: LinkRelation, /// The transaction ID when this link was created. pub… }` | — | `src/types/domain/misc.rs` |
| `ModelFingerprint` | `{ /// SHA-256 hash digest over model weight blob and quantization tier string. pub hash: [u8; 32], /// Model identifier or filename (e.g. "llama-3.2-3b-instruct"… }` | Identifiziert eine Modelldatei und deren Quantisierungsstufe eindeutig. | `src/model_fingerprint.rs` |
| `ModelLoadDetail` | `{ /// Path to model file. pub path: String, /// Detailed reason for failure. pub reason: String, }` | Details of [`ContextraError::ModelLoad`]. | `src/error.rs` |
| `ModelMismatchDetail` | `{ /// Affected collection. pub collection: String, /// Fingerprint bound to the collection. pub stored: String, /// Fingerprint of the configured embedder. pub o… }` | Details of [`ContextraError::ModelMismatch`]. | `src/error.rs` |
| `OrphanedVectorReferenceDetail` | `{ /// Identifier of document referenced by index. pub doc_id: String, /// Identifier of vector in index. pub index_id: String, }` | Details of [`ContextraError::OrphanedVectorReference`]. | `src/error.rs` |
| `PprConfig` | `{ /// Damping factor (probability of continuing random walk vs restarting). Default: 0.85. pub damping_factor: f32, /// Maximum power-iteration steps before term… }` | — | `src/types/domain/misc.rs` |
| `QueryRewriteOutput` | `{ /// Textual reformulation intended for lexical keyword search. pub text_query: Option<String>, /// Semantic reformulation intended for dense vector embedding s… }` | — | `src/types/saos.rs` |
| `RequestContext` | `{ /// Tenant identifier for authorization and scope isolation. pub tenant_id: crate::TenantId, /// Transaction ID allocated for the operation. pub tx_id: crate::… }` | — | `src/witness.rs` |
| `RerankResult` | `{ /// Rank position after reranking (0-based). pub index: usize, /// Original index in the input candidate array. pub original_index: usize, /// Raw model output… }` | — | `src/types/domain/document.rs` |
| `Reservation` | `{ budget: &'a TokenBudget, amount: usize, settled: AtomicBool, }` | — | `src/types/budget.rs` |
| `ResourceBudget` | `{ /// Maximum allowed memory usage in bytes. pub memory_limit: u64, }` | — | `src/types/budget.rs` |
| `ResourceTracker` | `{ /// The configured budget. budget: ResourceBudget, /// Current memory usage in bytes. memory_used: std::sync::atomic::AtomicU64, }` | — | `src/types/budget.rs` |
| `SagaRecord` | `{ /// BLAKE3 hash of deleted keys. pub deleted_keys_hash: [u8; 32], }` | — | `src/witness.rs` |
| `ScoredDocument` | `{ /// Identifier of the scored document. pub doc_id: DocId, /// Relevance or similarity score. pub score: f32, }` | — | `src/types/domain/document.rs` |
| `ScoredEntry` | `{ /// Unique result identifier. pub id: String, /// Combined final score after signal fusion. pub final_score: f32, /// Associated entry metadata. pub metadata:… }` | — | `src/types/saos.rs` |
| `Seq` | `(tuple/unit)` | Streng monoton steigende Sequenznummer (SPEC 8.7, I-12, TY-08). | `src/ids.rs` |
| `SeqBitTombstone` | `(tuple/unit)` | — | `src/tombstone.rs` |
| `SignalFusionStrategies` | `{ /// Strategy used for vector search signal fusion. pub vector: FusionStrategy, /// Strategy used for full-text search signal fusion. pub text: FusionStrategy,… }` | — | `src/types/saos.rs` |
| `StepId` | `(tuple/unit)` | — | `src/error.rs` |
| `StoreId` | `(tuple/unit)` | 16-Byte Speicherinstanz-Kennung (SPEC F.1). | `src/ids.rs` |
| `TenantId` | `(tuple/unit)` | — | `src/types/domain/ids.rs` |
| `TenantScoped` | `{ tenant_id: TenantId, value: T, }` | — | `src/tenant_scope.rs` |
| `TimeoutDetail` | `{ /// Identifier of the timed out operation. pub operation: String, /// Configured timeout limit in milliseconds. pub timeout_ms: u64, }` | Details of [`ContextraError::Timeout`]. | `src/error.rs` |
| `Timestamp` | `(tuple/unit)` | Mikrosekunden-Zeitstempel in UTC (SPEC 7.4). | `src/ids.rs` |
| `TlHfdParams` | `{ /// Regularization parameter $\sigma > 0$ controlling diffusion scale (default: 0.1). #[serde(default = "default_tl_hfd_sigma")] pub sigma: f32, /// Seed injec… }` | — | `src/types/domain/misc.rs` |
| `TokenBudget` | `{ /// Maximum total token limit. pub limit: usize, /// Strategy for calculating usable context window. pub strategy: BudgetStrategy, /// Reserved tokens for syst… }` | — | `src/types/budget.rs` |
| `TxId` | `(tuple/unit)` | — | `src/types/domain/ids.rs` |
| `WalCorruptionDetail` | `{ /// Betroffene WAL-Segment-ID (`0`, falls nicht segmentbezogen). pub segment: u32, /// Byte offset in WAL file where corruption occurred. pub offset: u64, ///… }` | Details of [`ContextraError::WalCorruption`]. | `src/error.rs` |
| `WalTailAmbiguousDetail` | `{ /// Betroffene WAL-Segment-ID. pub segment: u32, /// Byte-Offset des letzten mehrdeutigen Frames. pub offset: u64, /// Ursache bzw. Quarantäne-/Prüfsummenhinwe… }` | Details eines mehrdeutigen WAL-Endes bei `WalTailPolicy::Fail` (`D-81`, `D-96`, `R-6`). | `src/error.rs` |
| `WalTruncationDetectedDetail` | `{ /// Expected WAL tail HMAC from manifest high water mark. pub expected_hmac: [u8; 32], /// Actual computed WAL tail HMAC after replay. pub actual_hmac: [u8; 32… }` | Details of [`ContextraError::WalTruncationDetected`]. | `src/error.rs` |
| `WorkflowState` | `{ /// Associated transaction. pub tx: TxId, /// Agent memory graph state footprint (BLAKE3 hash digest). #[serde(with = "hex")] pub graph_hash: [u8; 32], }` | — | `src/types/domain/misc.rs` |

### Öffentliche Datentypen — Enums (33)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `AutoExtractionMode` | `/// Automatic entity extraction is enabled. Enabled, /// Automatic entity extraction is disabled. Disabled,` | — | `src/types/domain/misc.rs` |
| `AwaitLevel` | `/// Auftrag wurde akzeptiert und geplant. Accepted, /// Read-Gate ist aktiv (G1). #[default] Gated, /// Physische Bereinigung und Verifikation abgeschlossen (G3). Purged,` | Erwartete Synchronisationsstufe beim Warten auf einen Löschauftrag. | `src/erasure.rs` |
| `BudgetStrategy` | `/// Konservativ: 80% des Limits als sicherer Puffer (Standard) Conservative, /// Aggressiv: 95% des Limits nutzen Aggressive, /// Exakt: Angabe des verfügbaren Fensters direkt Exact(usize),` | — | `src/types/budget.rs` |
| `CacheDirective` | `/// Segment is explicitly pinned in memory until TTL expiration or explicit release. Pin { /// Optional maximum duration for which the segment remains pinned. `None` indicates indefinite pinning. ttl…` | — | `src/error.rs` |
| `ContextraError` | `// ═══ Core & Logic ═══ /// Internal engine logic error. #[error("Internal error: {0}")] Internal(Box<str>), /// Invalid user or API argument input. #[error("Invalid input: {0}")] InvalidInput(Box<st…` | — | `src/error.rs` |
| `DecayFunction` | `/// No recency decay (factor remains 1.0). #[default] None, /// Exponential decay measured in `TxId` distance (not wall-clock time). Exponential { /// Half-life in transaction count. half_life_tx: u6…` | — | `src/types/importance.rs` |
| `DistanceMetric` | `/// Cosine distance (`1.0 - cos(angle)`). #[default] Cosine, /// Euclidean (L2) distance. Euclidean, /// Dot product distance (negated inner product for f32). DotProduct,` | — | `src/types/domain/document.rs` |
| `DocIdWidth` | `/// 64-bit DocId format (8-byte BLAKE3 truncation). Bit64 = 64, /// 128-bit DocId format (16-byte BLAKE3 truncation, ADR-082). Bit128 = 128,` | Gibt die von einer Schemaversion erwartete oder erzeugte Bitbreite einer `DocId` an. | `src/schema.rs` |
| `DurabilityMode` | `/// `fsync` vor jeder Commit-Bestätigung. #[default] Synced, /// Schreiben ohne `fsync` je Commit; erst `flush`/`close` synchronisieren. Buffered, /// Keine Persistenz. MemoryOnly,` | Wann ein bestätigter Commit einen Absturz überlebt. Nur [`DurabilityMode::Synced`] gibt eine Crash-Garantie. | `src/durability.rs` |
| `EraseTarget` | `/// Einzelnes Dokument innerhalb einer Collection eines Mandanten. Document { /// Mandanten-ID. tenant: TenantId, /// Name der Collection. collection: String, /// Dokumentenschlüssel. key: String, },…` | Zielspezifikation eines Löschauftrags. Implementiert manuelles `Debug` ohne Namens- oder Schlüsselinhalt (`[REDACTED]`). | `src/erasure.rs` |
| `ErasureError` | `/// Ungültiges Löschziel. #[error("invalid erase target: {0}")] InvalidTarget(&'static str), /// Ungültiger Cursor (z. B. > 256 Byte). #[error("invalid cursor")] InvalidCursor, /// Idempotenzkonflikt…` | Fehlertyp der Löschkette. | `src/erasure.rs` |
| `ErasureException` | `/// Externe Kopien (Backups, Exporte, Replikate, Client-Caches, LLM-Anbieter) außerhalb des Scopes. OutOfScopeExternalCopies, /// Checkpoint steht unter Legal-Hold. LegalHold { /// Bezeichner des bet…` | Dokumentierte Ausnahme oder Einschränkung einer Löschgarantie. | `src/erasure.rs` |
| `ErasureReason` | `/// Löschung auf Nutzeranfrage. UserRequest, /// Löschung aufgrund gesetzlicher Anordnung. LegalRequest, /// Ablauf der Aufbewahrungsfrist. RetentionExpiry, /// Manuelle Betreiberaktion. OperatorActi…` | Strukturierter Löschgrund ohne Freitext (Vermeidung personenbezogener Daten im Ledger). | `src/erasure.rs` |
| `ErasureState` | `/// Auftrag eingegangen. Requested, /// Löschplan durabel erstellt. Planned, /// Gate wird aufgebaut. Gating, /// Gate ist aktiv und durabel markiert. Gated, /// Kryptografische Schlüssel werden vern…` | Zustandsautomat eines Löschauftrags. | `src/erasure.rs` |
| `FilterExpr` | `/// Exact match: field == value Eq { /// Target metadata field name. field: String, /// Expected field value. value: serde_json::Value, }, /// Not equal: field != value Ne { /// Target metadata field…` | — | `src/types/filter.rs` |
| `FsClass` | `/// Lokales POSIX-/NTFS-Dateisystem ohne CoW-Besonderheit (`ext4`, `xfs`, `ntfs`, `tmpfs`). Local, /// Lokales Copy-on-Write-Dateisystem mit Hinweis (`btrfs`, `zfs`, `apfs`, `refs`). CowWithHint, ///…` | Dateisystem-Klassifikation für das Datenverzeichnis (`SPEC §9.3`, `D-57`, `R-6`). | `src/error.rs` |
| `FusionStrategy` | `/// Reciprocal Rank Fusion (default strategy per ADR-003). /// Robust against score scale mismatch and partial signal degradation. #[default] Rrf, /// Score-normalized fusion (CombSUM / Z-Score). ///…` | — | `src/types/saos.rs` |
| `GraphTraversalStrategy` | `/// Multi-hop BFS traversal with hop score decay (default max_hops = 3). Hops { /// Maximum traversal hop depth. max_hops: usize, }, /// Personalized PageRank power iteration starting from seed nodes…` | — | `src/types/saos.rs` |
| `HnswDeletionError` | `/// Target node with doc_id not found in graph. #[error("Node for doc_id {0:?} not found in HNSW index")] NodeNotFound(DocId), /// Graph repair resulted in a disconnected graph component. #[error("Gr…` | — | `src/error.rs` |
| `LayerErrorKind` | `/// Vorübergehender Fehler; erneuter Versuch sinnvoll. Retryable, /// Dauerhafter Fehler. Permanent, /// Journal oder Zustand vergiftet. Poisoned, /// Mandanten- oder Scope-Verletzung. ScopeViolation…` | Fehlerklassifikation für die Retry-Politik von Layern. | `src/erasure.rs` |
| `LayerState` | `/// Ausstehend. Pending, /// Gate im Layer aktiv. Gated, /// Physische Bereinigung läuft. Purging, /// Physische Bereinigung abgeschlossen. Purged, /// Verifikation abgeschlossen. Verified, /// Fehlg…` | Zustand eines einzelnen Layers innerhalb eines Löschauftrags. | `src/erasure.rs` |
| `LinkRelation` | `/// Target memory provides more detail or context. Elaborates, /// Target memory contradicts this memory. Contradicts, /// Target memory supersedes this memory, replacing its context. Supersedes, ///…` | — | `src/types/domain/misc.rs` |
| `ManifestSchemaVersion` | `/// Schema Version 1 (v0.x legacy 64-bit DocId layout). #[default] V1 = 1, /// Schema Version 2 (ADR-082 128-bit DocId layout). V2 = 2,` | Schema-Versionskennung für SSTable- und WAL-Manifeste. | `src/schema.rs` |
| `MemoryType` | `/// Episodisches Gedächtnis: Erlebnisse, Unterhaltungen, zeitlich verankerte Ereignisse. /// Retrieval: Zeitliche Nähe und Relevanz zur aktuellen Session. /// Decay: Hohe Recency-Decay-Rate (Informat…` | — | `src/types/domain/misc.rs` |
| `OnSignalFailure` | `/// Abort hybrid search and return an error on signal failure (Default per Spec Teil 6.5 P1). #[default] Fail, /// Degrade search gracefully using remaining active signals and report failed signals i…` | — | `src/types/saos.rs` |
| `PoisonCauseKind` | `/// `fsync` von Datei oder Verzeichnis ist fehlgeschlagen. Irreversibel. FsyncFailed, /// Ein Schreib- oder Flush-Aufruf ist fehlgeschlagen. Irreversibel. WriteFailed, /// Eine Dateikürzung ist fehlg…` | Ursache eines vergifteten Persistenz-Handles (`R-4`, `INV-FSYNC-1`). | `src/error.rs` |
| `PprAlgorithm` | `/// Auto heuristic dispatch based on seed count (ForwardPush for <= 100 seeds, DensePowerIteration otherwise). #[default] Auto, /// Dense power-iteration algorithm (matrix-vector multiplication over…` | — | `src/types/domain/misc.rs` |
| `ReinsertPolicy` | `/// Erneutes Einfügen wird abgelehnt. #[default] Deny, /// Erneutes Einfügen ist erst nach Erreichen von `Sealed` zulässig. AllowAfterSealed,` | Richtlinie zur Behandlung erneuter Einfügungen unter demselben Schlüssel. | `src/erasure.rs` |
| `RetrievalStrategy` | `/// Vektorbasiertes semantisches Signal. Vector, /// Textbasiertes lexikalisches/sparse Signal. Text, /// Graphbasiertes Beziehungs-Signal. Graph, /// Hybrides Verbund-Signal. Hybrid, /// Nutzt LeanR…` | Semantische Retrieval-Strategie für Signal-Fusion (§8/§9). | `src/retrieval_strategy.rs` |
| `ScanMethod` | `/// Direct structural scan of storage files, indices, or tables. Structural, /// Layer was not measured during this execution with specified reason. NotMeasured(String), /// Layer measurement is disa…` | — | `src/witness.rs` |
| `Signal` | `/// Dense vector embedding search signal. Vector, /// Lexical full-text search signal. Text, /// Graph traversal / PageRank signal. Graph,` | — | `src/types/saos.rs` |
| `TargetKind` | `/// Löschung eines einzelnen Dokuments. Document, /// Betroffenen-Löschung (alle Dokumente eines Subjekts, ADR-E). Subject, /// Löschung einer gesamten Collection. Collection, /// Löschung eines gesa…` | Zieltyp eines Löschauftrags zur Klassifikation der Hierarchieebene. | `src/erasure.rs` |
| `TenantScopeViolation` | `/// Raised when unpacking a `TenantScoped<T>` value with an expected `TenantId` that differs /// from the value's actual bound `TenantId`. #[error("tenant scope mismatch: expected {expected:?}, got {…` | — | `src/tenant_scope.rs` |

### Typ-Aliase (3)

| Alias | Definition | Beschreibung |
|---|---|---|
| `QueryOptions` | `type QueryOptions= HybridQuery` | Alias for [`HybridQuery`] representing query options for hybrid retrieval operations (Spec Teil 6.5). |
| `QueryOptionsBuilder` | `type QueryOptionsBuilder= HybridQueryBuilder` | Alias for [`HybridQueryBuilder`] representing a query options builder for hybrid retrieval operations (Spec Teil 6.5). |
| `Result` | `type Result<T> = std::result::Result<T, ContextraError>` | — |

### Konstanten (22)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `DEFAULT` | `Self` | Der implizite Default-Mandant für alle bestehenden Single-Tenant-Deployments. |
| `DEFAULT_RRF_WEIGHTS` | `(f32, f32, f32)` | Default-RRF-Gewichte (Vektor, Text, Graph): `1.0 : 0.65 : 0.35` (`docs/SPEC.md` §8.2), auf Summe 1 normiert. Die RRF-Reihenfolge hängt nur vom Verhäl… |
| `EXPIRY_METADATA_KEY` | `&str` | — |
| `INITIAL` | `Self` | Startgeneration (`0`). |
| `INTERNAL_BASE` | `u64` | Lower bound of the internal system transaction ID range. Exact numeric value: `u64::MAX - 1_000_000` (`18_446_744_073_708_551_615`). Dieser Grenzwert… |
| `INVALID` | `Self` | Invalid tenant identifier sentinel value (`0`). |
| `INVALID` | `Self` | Invalid collection identifier sentinel value (`0`). |
| `INVALID` | `Self` | Invalid or uninitialized transaction identifier sentinel value (`0`). `TxId(0)` is reserved as an uninitialized sentinel or null identifier across th… |
| `MAX` | `Self` | Maximum possible `DocId` value (`u64::MAX`). |
| `MAX` | `Self` | Maximum possible `DocId` value (`u128::MAX`). |
| `MAX_COLLECTION_SEQUENCE` | `u64` | Upper bound of the Collection-sequenced transaction ID range (`10^12`). Transaction allocation sequences managed by `Collection::allocate_tx()` opera… |
| `MAX_LEN` | `usize` | Maximale Länge in Bytes/ASCII-Zeichen. |
| `MAX_LEN` | `usize` | Maximale Bytelänge eines Cursors im Journal. |
| `MAX_REF_LEN` | `usize` | Maximale Bytelänge für Referenz-Strings / Byte-Identifier. |
| `MAX_SEARCH_K` | `usize` | — |
| `MIN` | `Self` | Minimum possible `DocId` value (`0`). Note: `DocId(0)` is conventionally treated as a sentinel/null value by the MCP layer (`contextra-mcp/src/lib.rs… |
| `MIN` | `Self` | Minimum possible `DocId` value (`0`). |
| `NONE` | `Self` | Keine Garantie erreicht (`G0`). |
| `SYSTEM` | `Self` | SYSTEM tenant identifier (`0`). |
| `TOMBSTONE_BIT` | `u64` | — |
| `ZERO` | `Self` | Anfangszustand eines leeren Stores vor dem ersten Commit (`0`). |
| `ZERO` | `Self` | Erster Slot (`0`). |

### Öffentliche Funktionen (143)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn as_bytes(&self) -> &[u8]` | Liefert die inneren Bytes als Slice. | `src/erasure.rs` |
| `pub fn can_transition_to(&self, next: &ErasureState) -> bool` | Prüft gemäß Übergangsmatrix (§5), ob der Übergang nach `next` erlaubt ist. Reine Funktion ohne I/O. | `src/erasure.rs` |
| `pub fn canonical_bytes(&self) -> Vec<u8>` | Erzeugt eine kanonische, injektive Byte-Repräsentation für Journal und Ledger. Format: `[tag: u8][tenant: u64 LE][...]` mit längenpräfigier… | `src/erasure.rs` |
| `pub fn gate_active(&self) -> bool` | Liefert `true`, wenn das Read-Gate in diesem Zustand aktiv ist. | `src/erasure.rs` |
| `pub fn is_terminal(&self) -> bool` | Liefert `true`, wenn der Zustand ein Endzustand ist (nur `Completed`). | `src/erasure.rs` |
| `pub fn kind(&self) -> TargetKind` | Liefert die zugehörige [`TargetKind`]-Variante. | `src/erasure.rs` |
| `pub fn kind(&self) -> LayerErrorKind` | Ordnet den Fehler einer [`LayerErrorKind`]-Kategorie für die Retry-Politik zu. | `src/erasure.rs` |
| `pub fn label(&self) -> &'static str` | Liefert das kanonische Garantie-Label (`"G0"`, `"G1"`, `"G1+G3"`, `"G1+G2"`, `"G1+G2+G3"`). | `src/erasure.rs` |
| `pub fn new(b: Vec<u8>) -> Result<Self, ErasureError>` | Erzeugt einen geprüften [`Cursor`]. # Fehler Liefert [`ErasureError::InvalidCursor`], wenn `b.len() > Self::MAX_LEN`. # Crash Reine Längenp… | `src/erasure.rs` |
| `pub fn reached(&self) -> Guarantee` | Liefert die durch diesen Zustand mindestens erreichte [`Guarantee`]. | `src/erasure.rs` |
| `pub fn target_hash(&self, key: &[u8; 32]) -> [u8` | Berechnet den keyed BLAKE3-Hash über [`Self::canonical_bytes`]. `key` ist der 32-Byte-Log-Schlüssel. | `src/erasure.rs` |
| `pub fn tenant(&self) -> TenantId` | Liefert die Mandanten-ID des Ziels. | `src/erasure.rs` |
| `pub fn validate(&self) -> Result<(), ErasureError>` | Führt eine reine Syntaxprüfung des Ziels ohne I/O durch. # Fehler Liefert [`ErasureError::InvalidTarget`], wenn Collection-Name oder Schlüs… | `src/erasure.rs` |
| `pub fn capability_unsupported( capability: impl Into<String>, reason: impl Into<String>, ) -> Self` | — | `src/error.rs` |
| `pub fn checksum_mismatch(path: impl Into<String>, block_id: u64) -> Self` | — | `src/error.rs` |
| `pub fn cross_device_link( source_path: impl Into<String>, target_path: impl Into<String>, ) -> Self` | — | `src/error.rs` |
| `pub fn durability_config(msg: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn invalid_input(msg: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn is_occ_conflict(&self) -> bool` | — | `src/error.rs` |
| `pub fn kv_quantization(msg: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn limit_exceeded(limit: usize, context: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn model_load(path: impl Into<String>, reason: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn orphaned_vector_reference( doc_id: impl Into<String>, index_id: impl Into<String>, ) -> Self` | — | `src/error.rs` |
| `pub fn snapshot_unsupported_for_signal(strategy: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn wal_corruption(offset: u64, reason: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn wal_corruption_at(segment: u32, offset: u64, reason: impl Into<String>) -> Self` | Creates a segment-qualified `WalCorruption` error (`R-10`). | `src/error.rs` |
| `pub fn wal_truncation_detected(expected_hmac: [u8; 32], actual_hmac: [u8; 32]) -> Self` | — | `src/error.rs` |
| `pub fn new(kind: impl Into<String>, message: impl Into<String>) -> Self` | — | `src/error_dto.rs` |
| `pub fn with_details( kind: impl Into<String>, message: impl Into<String>, details: serde_json::Value, ) -> Self` | — | `src/error_dto.rs` |
| `pub fn as_bytes(&self) -> &[u8]` | Liefert die Bytes als Slice. | `src/ids.rs` |
| `pub fn as_str(&self) -> &str` | Liefert den validierten Namen als `&str`. | `src/ids.rs` |
| `pub fn into_inner(self) -> Vec<u8>` | Verbraucht den Wrapper und liefert den Vektor. | `src/ids.rs` |
| `pub fn try_new(bytes: Vec<u8>) -> Result<Self>` | Erzeugt eine geprüfte Instanz. Verstoß führt zu `ContextraError::InvalidInput`. | `src/ids.rs` |
| `pub fn try_new(name: impl Into<String>) -> Result<Self>` | Validiert und konstruiert einen [`CollectionName`]. | `src/ids.rs` |
| `pub fn new( hash: [u8; 32], model_id: impl Into<String>, quantization: impl Into<String>, ) -> Self` | Creates a new `ModelFingerprint`. # Ablauf Übernimmt Hash, Modellbezeichner und Quantisierungsstring ohne Nebenwirkungen. | `src/model_fingerprint.rs` |
| `pub fn try_narrow<T, U: TryFrom<T>>(value: T) -> Option<U>` | Konvertiert `value` verlustfrei nach `U`; `None`, wenn der Wert im Zieltyp nicht darstellbar ist. Gedacht für Indizes und Zähler (`u64 → us… | `src/narrow.rs` |
| `pub fn as_u8(self) -> u8` | Returns the numeric version byte. | `src/schema.rs` |
| `pub fn bytes_len(self) -> usize` | Returns the size in bytes of a single `DocId` value under this width. | `src/schema.rs` |
| `pub fn current() -> Self` | Returns the active compile-time `DocIdWidth`. # Ablauf Prüft zur Compile-Zeit via `cfg!(feature = "docid-128")`, welche Breite gewählt ist. | `src/schema.rs` |
| `pub fn doc_id_width(self) -> DocIdWidth` | Returns the corresponding `DocIdWidth` for this schema version. | `src/schema.rs` |
| `pub fn from_u8(version_byte: u8) -> Result<Self>` | Parses a version from a numeric byte indicator. # Fehler Liefert `ContextraError::Serialization`, falls das übergebene Byte keiner bekannte… | `src/schema.rs` |
| `pub fn is_compatible_with_current_build(self) -> bool` | Returns `true` if this schema version is compatible with the compile-time DocId feature flags. | `src/schema.rs` |
| `pub fn into_inner_checked(self, expected: &TenantId) -> Result<T, TenantScopeViolation>` | Gibt den Wert nur zurück, wenn die aufrufende Seite die erwartete `TenantId` nennt — verhindert versehentliches Cross-Tenant-Leaking durch… | `src/tenant_scope.rs` |
| `pub fn map<U>(self, f: impl FnOnce(T) -> U) -> TenantScoped<U>` | Transforms the inner value `T` into `U` using `f` while preserving the bound `TenantId`. # Ablauf Wendet `f(self.value)` an und erzeugt ein… | `src/tenant_scope.rs` |
| `pub fn new(tenant_id: TenantId, value: T) -> Self` | Creates a new `TenantScoped` value bound to the specified `TenantId`. # Ablauf Kapselt den Wert `value` zusammen mit `tenant_id` ohne Allok… | `src/tenant_scope.rs` |
| `pub fn tenant_id(&self) -> &TenantId` | Returns a reference to the bound `TenantId`. | `src/tenant_scope.rs` |
| `pub fn available(&self) -> usize` | Returns tokens still available after subtracting reserved and consumed tokens. | `src/types/budget.rs` |
| `pub fn budget(&self) -> &ResourceBudget` | Returns a reference to the configured resource budget. | `src/types/budget.rs` |
| `pub fn consume(&self, tokens: usize)` | Records `tokens` as consumed, reducing future availability. | `src/types/budget.rs` |
| `pub fn consume_memory(&self, bytes: u64) -> Result<()>` | Attempts to consume `bytes` of memory from the tracked budget. # Errors Returns `Err(ContextraError::MemoryBudgetExceeded)` if consuming `b… | `src/types/budget.rs` |
| `pub fn consumed(&self) -> usize` | Returns total tokens consumed so far. | `src/types/budget.rs` |
| `pub fn effective_limit(&self) -> usize` | Calculates the effective token limit based on strategy. | `src/types/budget.rs` |
| `pub fn for_model(model: &str) -> Self` | Erstellt ein Budget für gängige Modelle. # Maintenance Note Model name patterns use string matching. Explicit model family patterns (e.g. `… | `src/types/budget.rs` |
| `pub fn has_memory_capacity(&self) -> bool` | Returns true if memory usage is below 95% of the limit. | `src/types/budget.rs` |
| `pub fn memory_used(&self) -> u64` | Returns current memory usage in bytes. | `src/types/budget.rs` |
| `pub fn new(max_tokens: usize, reserve_tokens: usize) -> Self` | Creates a new token budget with an exact max limit and reserve tokens. | `src/types/budget.rs` |
| `pub fn new(budget: ResourceBudget) -> Self` | Creates a new ResourceTracker with the given budget. | `src/types/budget.rs` |
| `pub fn refund(&self, tokens: usize)` | Refunds `tokens` back to the available budget if execution fails or consumes less than estimated. | `src/types/budget.rs` |
| `pub fn release_memory(&self, bytes: u64)` | Releases memory from the budget. Uses saturating subtraction to prevent atomic underflow (wrapping to `u64::MAX`) which would permanently b… | `src/types/budget.rs` |
| `pub fn reserve(&self, amount: usize) -> Result<Reservation<'_>>` | Reserviert `amount` Tokens atomar. Schlägt fehl, wenn das verfügbare Budget (limit - reserved - consumed) unterschritten würde. | `src/types/budget.rs` |
| `pub fn settle(self)` | Bestätigt den Verbrauch endgültig. Nach `settle()` erfolgt bei Drop KEINE Rückerstattung mehr. # Compile-time Duplicate Call Prevention `se… | `src/types/budget.rs` |
| `pub fn try_reserve(&self, tokens: usize) -> Result<()>` | Tries to reserve `tokens` from the available budget before step execution. Returns `Err(ContextraError::Internal(...))` if available budget… | `src/types/budget.rs` |
| `pub fn with_reserved(mut self, system_tokens: usize, answer_tokens: usize) -> Self` | Reserviert Token für System-Prompt und Antwort. | `src/types/budget.rs` |
| `pub fn with_strategy(mut self, strategy: BudgetStrategy) -> Self` | Sets the budget strategy. | `src/types/budget.rs` |
| `pub fn as_slice(&self) -> &[f32]` | Returns the vector data as an `f32` slice. | `src/types/domain/document.rs` |
| `pub fn compute(&self, a: &[f32], b: &[f32]) -> Result<f32>` | Computes the distance between two f32 vectors using this metric. | `src/types/domain/document.rs` |
| `pub fn compute_u8(&self, a: &[u8], b: &[u8]) -> Result<u32>` | — | `src/types/domain/document.rs` |
| `pub fn dim(&self) -> usize` | Returns the dimension (length) of the embedding vector. | `src/types/domain/document.rs` |
| `pub fn l2_norm(&self) -> f32` | Computes the Euclidean L2 norm of the vector. | `src/types/domain/document.rs` |
| `pub fn new(data: Vec<f32>) -> Self` | Creates a new vector embedding from `f32` slice or vector. | `src/types/domain/document.rs` |
| `pub fn new(doc_id: DocId, score: f32) -> Self` | Creates a new `ScoredDocument` with document ID and score. | `src/types/domain/document.rs` |
| `pub fn normalize(&self) -> Self` | Returns an L2-unit-normalized clone of this embedding. Guarded against zero and subnormal/near-zero vector norms (`norm < 1e-12`). Vectors… | `src/types/domain/document.rs` |
| `pub fn as_bytes(&self) -> Vec<u8>` | Converts the entity identifier into its string byte representation. | `src/types/domain/ids.rs` |
| `pub fn from_doc_id(doc_id: DocId) -> Self` | Creates an `EntityId` directly from a `DocId`. | `src/types/domain/ids.rs` |
| `pub fn from_doc_id(doc_id: DocId) -> Self` | Creates an `EntityId` directly from a `DocId`. | `src/types/domain/ids.rs` |
| `pub fn from_key(key: &str) -> Result<Self>` | Derives a `DocId` from a string key using the first 8 bytes (64 bits) of its BLAKE3 hash. # Kollisionssicherheit & Entwurfsentscheidung (AD… | `src/types/domain/ids.rs` |
| `pub fn from_key(key: &str) -> Result<Self>` | Derives a 128-bit `DocId` from a string key using the first 16 bytes (128 bits) of its BLAKE3 hash. # ADR-082 128-Bit BLAKE3 Truncation BLA… | `src/types/domain/ids.rs` |
| `pub fn from_key(key: &str) -> Result<Self>` | Derives an `EntityId` from a string key using the first 8 bytes of its BLAKE3 hash. # Errors Returns `ContextraError::InvalidInput` if `key… | `src/types/domain/ids.rs` |
| `pub fn from_key(key: &str) -> Result<Self>` | Derives an `EntityId` from a string key using the first 8 bytes of its BLAKE3 hash. # Errors Returns `ContextraError::InvalidInput` if `key… | `src/types/domain/ids.rs` |
| `pub fn is_system(self) -> bool` | Returns `true` if this tenant ID is `SYSTEM` (0). | `src/types/domain/ids.rs` |
| `pub fn is_valid_origin(&self) -> bool` | Checks if the transaction ID originates from a valid range per AGT-GRAPH-001. Returns `true` if `self.0 <= MAX_COLLECTION_SEQUENCE` (Collec… | `src/types/domain/ids.rs` |
| `pub fn try_from_internal_offset(offset: u64) -> Result<Self>` | Safely constructs an internal system TxId from an offset relative to `TxId::INTERNAL_BASE`. # Domain Range Separation (ADR-028) Valid syste… | `src/types/domain/ids.rs` |
| `pub fn try_new(id: u64) -> Result<Self>` | Sicherer Konstruktor. Gibt Err wenn id == 0. | `src/types/domain/ids.rs` |
| `pub fn try_new(id: u64) -> Result<Self>` | Creates a new `CollectionId`, ensuring `id != 0`. | `src/types/domain/ids.rs` |
| `pub fn as_metadata_key(&self) -> &'static str` | Gibt den kanonischen Metadaten-Key zurück (für JSON-Serialisierung). | `src/types/domain/misc.rs` |
| `pub fn default_decay(&self) -> crate::types::importance::DecayFunction` | Gibt den Standard-Decay-Typ für diesen Gedächtnistyp zurück. | `src/types/domain/misc.rs` |
| `pub fn default_ttl_tx(&self) -> Option<u64>` | Gibt die empfohlene TTL (in Transaktionen) für Session-scoped Working Memory zurück. None bedeutet kein automatisches Ablaufen. | `src/types/domain/misc.rs` |
| `pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8` | — | `src/types/domain/misc.rs` |
| `pub fn is_enabled(self) -> bool` | Returns `true` if auto extraction mode is enabled. | `src/types/domain/misc.rs` |
| `pub fn new(id: EntityId, name: impl Into<String>, entity_type: impl Into<String>) -> Self` | Creates a new `Entity` with id, name, and type. | `src/types/domain/misc.rs` |
| `pub fn new(from: EntityId, to: EntityId, label: impl Into<String>) -> Self` | Creates a new `Edge` between source and target entities with a label. | `src/types/domain/misc.rs` |
| `pub fn new( model_id: impl Into<String>, quantization: impl Into<String>, prompt_template: &str, temperature: f32, ) -> Self` | Erstellt einen neuen `ConfigFingerprint`. | `src/types/domain/misc.rs` |
| `pub fn serialize<S>(bytes: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error> where S: Serializer,` | — | `src/types/domain/misc.rs` |
| `pub fn temperature(&self) -> f32` | Extrahiert Temperatur als f32 (verlustfrei da via to_bits gespeichert). | `src/types/domain/misc.rs` |
| `pub fn threshold(&self) -> f32` | Extrahiert Schwellenwert/Threshold als f32 (verlustfrei da via to_bits gespeichert). | `src/types/domain/misc.rs` |
| `pub fn try_new( id: EntityId, name: impl Into<String>, entity_type: impl Into<String>, ) -> Result<Self>` | Creates a new `Entity`, validating that `name` and `entity_type` are non-empty. # Errors Returns `ContextraError::InvalidInput` if `name` o… | `src/types/domain/misc.rs` |
| `pub fn try_new( from: EntityId, to: EntityId, label: impl Into<String>, weight: f32, ) -> Result<Self>` | Creates a new `Edge`, validating non-empty label and finite non-negative weight. # Errors Returns `ContextraError::InvalidInput` if `label`… | `src/types/domain/misc.rs` |
| `pub fn with_business_validity(mut self, from: Option<i64>, to: Option<i64>) -> Self` | Sets business validity window (business time in Unix ms) on the edge. | `src/types/domain/misc.rs` |
| `pub fn with_source_doc_id(mut self, doc_id: DocId) -> Self` | Sets the optional source document ID from which this edge was derived for provenance tracking. | `src/types/domain/misc.rs` |
| `pub fn with_threshold(mut self, threshold: f32) -> Self` | Setzt die Schwellenwert-Komponente (Threshold) für diesen Fingerabdruck (Builder Pattern). | `src/types/domain/misc.rs` |
| `pub fn with_tx_validity(mut self, from: Option<TxId>, to: Option<TxId>) -> Self` | Sets transaction validity window (system time / MVCC) on the edge. | `src/types/domain/misc.rs` |
| `pub fn with_validity(self, from: Option<TxId>, to: Option<TxId>) -> Self` | Sets transaction validity window on the edge (alias for `with_tx_validity` for backward compatibility). | `src/types/domain/misc.rs` |
| `pub fn with_weight(mut self, weight: f32) -> Self` | Sets a custom weight on the edge. | `src/types/domain/misc.rs` |
| `pub fn evaluate(&self, metadata: &serde_json::Value) -> bool` | Evaluates the filter expression against a JSON metadata object. | `src/types/filter.rs` |
| `pub fn decay_factor(&self, created_at_tx: TxId, now_tx: TxId) -> f32` | Pure non-failing decay factor calculation. Returns a factor in `[0.0, 1.0]`. # Invarianten & Edge Cases - If `now_tx < created_at_tx` (e.g.… | `src/types/importance.rs` |
| `pub fn decay_factor_wallclock( &self, created_at_epoch_secs: u64, now_epoch_secs: u64, created_at_tx: TxId, now_tx: TxId, ) -> f32` | Wall-clock based decay factor calculation. Returns a factor in `[0.0, 1.0]` based on elapsed wall-clock seconds. For non-WallClockExponenti… | `src/types/importance.rs` |
| `pub fn effective_score(&self, now_tx: TxId) -> f32` | Computes the effective importance score: `base_score * decay_factor`. # Zero-Panic Guarantee Always returns a valid `f32` in `[0.0, 1.0]`. | `src/types/importance.rs` |
| `pub fn new(raw: f32) -> Self` | Creates a new `ImportanceScore` clamped strictly within `[0.0, 1.0]`. # Zero-Panic Guarantee NaN inputs return `ImportanceScore(0.0)`. Posi… | `src/types/importance.rs` |
| `pub fn new(base_score: ImportanceScore, decay: DecayFunction, created_at_tx: TxId) -> Self` | Creates a new `MemoryImportance` configuration. | `src/types/importance.rs` |
| `pub fn value(&self) -> f32` | Returns the raw `f32` importance score value. | `src/types/importance.rs` |
| `pub fn build(self) -> Result<HybridQuery>` | Builds the `HybridQuery` instance. # Errors Returns `Err` if query parameters or fusion weights fail validation. | `src/types/saos.rs` |
| `pub fn builder() -> HybridQueryBuilder` | Creates a new `HybridQueryBuilder`. | `src/types/saos.rs` |
| `pub fn combined_text_owned(&self) -> String` | Kombinierten Text für Text-Indizierung und Embedding. Entspricht dem etablierten Contextual-Schema: prefix + "\n\n" + content. Allokiert nu… | `src/types/saos.rs` |
| `pub fn combined_token_count(&self) -> usize` | Kombinierter Token-Count (Heuristik: chars/4 ≈ Tokens). Verwendet für Budget-Management in `contextra-engine/src/context.rs`. | `src/types/saos.rs` |
| `pub fn graph(&self) -> f32` | Returns the graph signal weight component. | `src/types/saos.rs` |
| `pub fn has_context_prefix(&self) -> bool` | Gibt true zurück wenn contextual_prefix gesetzt und nicht leer. | `src/types/saos.rs` |
| `pub fn is_empty(&self) -> bool` | Returns `true` if all reformulation components are empty or None. | `src/types/saos.rs` |
| `pub fn metadata(&self) -> f32` | Returns the metadata signal weight component. Reserved for future metadata-signal fusion; currently always 0.0. Do not expose a public cons… | `src/types/saos.rs` |
| `pub fn new(vector: f32, text: f32, graph: f32) -> Result<Self>` | Creates 3-signal fusion weights (vector, text, graph) summing to 1.0. | `src/types/saos.rs` |
| `pub fn new( text_query: Option<String>, semantic_query: Option<String>, anchor_entities: Vec<String>, ) -> Self` | Creates a new `QueryRewriteOutput` with text, semantic, and anchor entity reformulations. | `src/types/saos.rs` |
| `pub fn new() -> Self` | Creates a new `HybridQueryBuilder` with empty default options. | `src/types/saos.rs` |
| `pub fn strategy_for_signal(&self, signal_name: &str) -> FusionStrategy` | Returns the fusion strategy configured for a specific signal name ("vector", "text", "graph"). | `src/types/saos.rs` |
| `pub fn text(&self) -> f32` | Returns the text signal weight component. | `src/types/saos.rs` |
| `pub fn text_only(text: impl Into<String>) -> Self` | Creates a simple text-only `QueryRewriteOutput`. | `src/types/saos.rs` |
| `pub fn uniform(strategy: FusionStrategy) -> Self` | Creates a uniform configuration where all signals use the specified strategy. | `src/types/saos.rs` |
| `pub fn vector(&self) -> f32` | Returns the vector signal weight component. | `src/types/saos.rs` |
| `pub fn with_filter(mut self, filter: FilterExpr) -> Self` | Sets a metadata expression filter on the query. | `src/types/saos.rs` |
| `pub fn with_fusion_strategy(mut self, strategy: impl Into<SignalFusionStrategies>) -> Self` | Sets search fusion strategy per signal or globally (`FusionStrategy` or `SignalFusionStrategies`). | `src/types/saos.rs` |
| `pub fn with_fusion_weights(mut self, weights: FusionWeights) -> Self` | Sets custom signal fusion weights. | `src/types/saos.rs` |
| `pub fn with_graph_start_node(mut self, start: impl Into<String>) -> Self` | Sets the graph start node for graph traversal search. | `src/types/saos.rs` |
| `pub fn with_graph_strategy(mut self, strategy: GraphTraversalStrategy) -> Self` | Sets the graph traversal strategy (Hops or PersonalizedPageRank). | `src/types/saos.rs` |
| `pub fn with_include_provenance(mut self, include: bool) -> Self` | Sets whether to calculate and attach ProvenanceRecord to output results. | `src/types/saos.rs` |
| `pub fn with_include_superseded(mut self, include: bool) -> Self` | Sets whether to include superseded memory chunks (ADR-038). | `src/types/saos.rs` |
| `pub fn with_k(mut self, k: usize) -> Self` | Sets the top-K limit for the query. | `src/types/saos.rs` |
| `pub fn with_memory_type_filter(mut self, types: Vec<MemoryType>) -> Self` | Sets the memory_type pre-RRF filter. | `src/types/saos.rs` |
| `pub fn with_on_signal_failure(mut self, policy: OnSignalFailure) -> Self` | Sets the signal failure policy ([`OnSignalFailure`]) for the query (Spec Teil 6.5). | `src/types/saos.rs` |
| `pub fn with_rerank_pool_max(mut self, max: usize) -> Self` | Sets the upper bound cap for pre-reranking candidate pool expansion. | `src/types/saos.rs` |
| `pub fn with_rerank_pool_multiplier(mut self, multiplier: usize) -> Self` | Sets the candidate pool multiplier for pre-reranking retrieval. | `src/types/saos.rs` |
| `pub fn with_same_community_as(mut self, entity_id: EntityId) -> Self` | Sets the community context entity filter/boost. | `src/types/saos.rs` |
| `pub fn with_text_query(mut self, q: impl Into<String>) -> Self` | Sets the full-text search query string. | `src/types/saos.rs` |
| `pub fn with_vector_query(mut self, v: Vec<f32>) -> Self` | Sets the vector query embedding. | `src/types/saos.rs` |
| `pub fn new(tenant_id: crate::TenantId, tx_id: crate::TxId) -> Self` | Creates a new `RequestContext`. # Parameter - `tenant_id`: Mandantenidentifikator. - `tx_id`: Zugeordnete Transaktions-ID. | `src/witness.rs` |
| `pub fn new(deleted_keys_hash: [u8; 32]) -> Self` | Creates a new `SagaRecord`. # Parameter - `deleted_keys_hash`: BLAKE3-Hash der zu löschenden Schlüssel. | `src/witness.rs` |


---

## `contextra-ports`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | Fertig |
| **Zweck** | dyn-kompatible Trait-Definitionen (Ports) für Storage, Indizes, Embedder und System-Uhren. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `blake3`, `bytes`, `futures-util`, `serde`, `serde_json`, `thiserror` |

### Architekturbeschreibung

Core trait definitions for Contextra subsystems.  These traits define the abstract interfaces that concrete implementations must fulfill, enabling modularity and testability.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod checkpoint;
pub mod clock;
pub mod commit_applier;
pub mod conformance;
pub mod embedding;
pub mod graph;
pub mod graph_index;
pub mod id_gen;
pub mod lifecycle;
pub mod metrics;
pub mod observability;
pub mod query_rewriter;
pub mod reranker;
pub mod rng;
pub mod scanner;
pub mod storage;
pub mod text_index;
pub mod vector_index;
pub mod vfs;
pub mod env;
pub mod fs;
pub mod index;
pub mod inference;
pub mod policy;
pub mod contract_tests;
pub mod erasure;
pub mod gate;
pub mod observer;
pub mod report_signer;
pub mod seal;
pub use contextra_types::{ error, ids, model_fingerprint, refs, tenant_scope, types, witness, CatalogColId, ChunkSlot, CollectionName, CollectionRef, CommitSeq, ConfigFingerprint, ContextChunk, ContextWindow, ContextraError, DocId, DocKey, EntityId, ErasureId, FileId, FsClass, GateId, GenerationId, ModelFingerprint, OperatorRef, QueryRewriteOutput, RequestContext, RerankResult, ResourceBudget, ResourceTracker, Result, RetrievalStrategy, SagaRecord, ScanMethod, ScoredEntry, Seq, StoreId, SubjectRef, TenantId, TenantRef, TenantScopeViolation, TenantScoped, Timestamp, TokenBudget, TxId, WalTailAmbiguousDetail, WorkflowState, MAX_REF_LEN, };
pub use checkpoint::*;
pub use clock::*;
pub use commit_applier::*;
pub use conformance::*;
pub use embedding::*;
pub use graph::*;
pub use graph_index::*;
pub use id_gen::*;
pub use lifecycle::*;
pub use metrics::*;
pub use observability::*;
pub use query_rewriter::*;
pub use reranker::*;
pub use rng::*;
pub use scanner::{LayerScanner, LayerWitness, ScanSession, ScanTechnique, WitnessLayer};
pub use storage::*;
pub use text_index::*;
pub use vector_index::*;
pub use vfs::*;
pub use metrics::{ HistogramSnapshot, InMemoryMetricsSink, MetricKey, MetricSnapshot, NoopMetricsSink, };
pub use erasure::{ compute_plan_hash, AcceptReceipt, Cancel, DocScope, EraseRequest, ErasureKernel, ErasureLayer, GateReceipt, IoBudget, IoClass, JobView, KeyPattern, KeyScope, LayerError, PressureHint, PrivilegedRead, ProgressSink, PurgeCx, PurgeOutcome, ResolvedScope, SealReceipt, Verdict, };
pub use gate::{DiscardRule, GateDecision, RangeGate, ReadGate};
pub use observer::{ErasureEvent, ErasureObserver, ObservedPhase, ObserverError, TargetKind};
pub use report_signer::ReportSigner;
pub use seal::{Envelope, RecordSealer, SealCtx};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |
| `conformance` | `["contract-tests"]` |
| `contract-tests` | `[]` |
| `testkit` | `[]` |
| `stage2` | `[]` |

### Schnittstellen — Public Traits (40)

**`Cancel`** — *Cancellation token port decoupled from `tokio_util` (WP-02 §4.3, O-P1).* (`src/erasure.rs`)

```rust
pub trait Cancel : Send + Sync {
/// Returns `true` if cancellation has been requested.
    ///
    /// # Fehler
    /// Keine; synchroner Zustandscheck.
    /// # Crash
    /// Reiner RAM-Zugriff ohne Mutation.
    fn is_cancelled(&self) -> bool;

    /// Completes when cancellation is requested.
    ///
    /// # Fehler
    /// Keine; wartet kooperativ bis zum Abbruch.
    /// # Crash
    /// Keine persistente Mutation.
    fn cancelled(&self) -> BoxFuture<'_, ()>;
}
```

**`Checkpoint`** — *Abstract contract for generating consistent checkpoints.* (`src/checkpoint.rs`)

```rust
pub trait Checkpoint : Send + Sync + 'static {
/// Takes a deterministic snapshot of the current state.
    fn take_snapshot<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<WorkflowState>>;

    /// Rolls the state back to the specified checkpoint.
    fn restore<'a>(&'a self, state: &'a WorkflowState) -> BoxFuture<'a, Result<()>>;
}
```

**`CheckpointCoordinator`** — *Unified Checkpoint Coordinator Trait combining named, TxId+seq_no-scoped, persistent checkpoints. # Dyn-Safety Note This trait is intentionally NOT dyn-compatible without specifying the associated type `Meta` (e.g. `Arc<dyn CheckpointCoordinator<Meta = ...>>`…* (`src/checkpoint.rs`)

```rust
pub trait CheckpointCoordinator : Send + Sync + 'static {
/// Type representing checkpoint metadata.
    type Meta: Send + Sync;

    /// Creates and persists a new named checkpoint.
    fn create_named_checkpoint(
        &self,
        name: &str,
        collection_id: &str,
        seq_no: u64,
        tx_id: TxId,
        metadata: serde_json::Value,
    ) -> impl Future<Output = Result<Self::Meta>> + Send;

    /// Restores database state to a named checkpoint.
    fn restore_named_checkpoint(
        &self,
        name: &str,
    ) -> impl Future<Output = Result<Self::Meta>> + Send;

    /// Deletes a checkpoint by name.
    ///
    /// # Fehler
    /// Liefert `ContextraError::NotFound` falls der Checkpoint nicht existiert, oder I/O-Fehler.
    /// # Crash
    /// Atomare Manifest-/VFS-Operation; bei Crash vor Abschluss bleibt der Checkpoint erhalten.
    fn drop_named_checkpoint(&self, name: &str) -> impl Future<Output = Result<()>> + Send;

    /// Lists all active checkpoints.
    ///
    /// # Fehler
    /// Liefert I/O- oder Deserialisierungsfehler beim Lesen der Checkpoint-Metadaten.
    /// # Crash
    /// Reiner Lesevorgang aus Manifest oder Verzeichnis; keine Seiteneffekte.
    fn list_named_checkpoints(&self) -> impl Future<Output = Result<Vec<Self::Meta>>> + Send;
}
```

**`Clock`** — *Port trait for time operations, enabling deterministic testing by decoupling system wall-clock and monotonic time sources.* (`src/clock.rs`)

```rust
pub trait Clock : Send + Sync + 'static {
/// Returns the current wall-clock time as nanoseconds since the Unix epoch.
    ///
    /// Returns `0` if system time is before the epoch instead of panicking.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei, liefert bei Zeit vor Unix-Epoche `0`.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn now_unix_nanos(&self) -> u64;

    /// Returns nanoseconds elapsed since a monotonic baseline reference point.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei und monoton nicht fallend.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn monotonic_nanos(&self) -> u64;
}
```

**`CommitApplier`** — *Synchroner Kernel-Port zur Ring-sauberen Entkopplung Store ↔ Engine (`SPEC §6.5`, `D-86`, `D-90`). Aufrufe laufen ausschließlich im einzelnen Applier-Task bzw. Replay ohne I/O.* (`src/commit_applier.rs`)

```rust
pub trait CommitApplier : Send + Sync {
/// Wendet einen vorvalidierten Batch deterministisch und synchron auf RAM-Sichten an (`D-90`).
    fn apply_batch(&self, batch: &DurableBatch)
        -> std::result::Result<(), ApplyInvariantViolation>;

    /// Friert Sichten für einen verschmolzenen Flush bei `seq` ein (`V4`).
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>;
}
```

**`CommunityResolver`** — *Contract for resolving graph community assignments for entities.* (`src/graph_index.rs`)

```rust
pub trait CommunityResolver : Send + Sync {
/// Resolves the optional community ID for a given entity.
    fn get_community<'a>(&'a self, entity_id: EntityId) -> BoxFuture<'a, Result<Option<u64>>>;
}
```

**`ContextPreparer`** — *Contract for trimming and preparing context windows tailored to token budgets.* (`src/lifecycle.rs`)

```rust
pub trait ContextPreparer : Send + Sync {
/// Prepares and trims context chunks according to the provided token budget and relevance threshold.
    fn prepare_context(
        &self,
        chunks: Vec<ContextChunk>,
        budget: &TokenBudget,
        relevance_threshold: f32,
    ) -> Result<ContextWindow>;
}
```

**`DriftStatusProvider`** — *Trait for querying Lyapunov drift status from an attached router engine without creating a cyclic dependency (ADR-080).* (`src/observability.rs`)

```rust
pub trait DriftStatusProvider : Send + Sync {
/// Returns the overall drift status string ("stabil", "warnung", "kritisch", or "unbekannt").
    ///
    /// # Fehler
    /// Keine; statischer oder synchron berechneter Statusabruf.
    /// # Crash
    /// Reiner RAM-Abruf ohne persistente Mutation.
    fn overall_drift_status(&self) -> String;
}
```

**`EgressPolicy`** — *Dynamic port trait for evaluating data egress policies.* (`src/policy.rs`)

```rust
pub trait EgressPolicy : Send + Sync {
/// Evaluates if the outgoing content complies with data governance and egress rules.
    ///
    /// # Fehler
    /// Keine; garantiert fehlerfrei über `EgressDecision` abgebildet.
    /// # Crash
    /// Reiner Rechenvorgang im Arbeitsspeicher; keine persistente Mutation.
    fn evaluate(&self, ctx: &contextra_types::RequestContext, payload: &str) -> EgressDecision;
}
```

**`EmbeddingProvider`** — *Abstraction for all embedding providers (e.g. OllamaEmbedder, OnnxEmbedder).* (`src/embedding.rs`)

```rust
pub trait EmbeddingProvider : Send + Sync + 'static {
/// Returns the provider identifier/name (e.g. for logging/debugging).
    ///
    /// # Fehler
    /// Keine; statische Identifikator-Abfrage.
    /// # Crash
    /// Reiner Statusabruf ohne Mutation oder Seiteneffekte.
    fn provider_name(&self) -> &str;

    /// Generates an embedding vector for the given text.
    fn embed<'a>(&'a self, text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>>;

    /// Returns the dimensionality of embeddings generated by this provider.
    ///
    /// # Fehler
    /// Keine; statische Dimensionsabfrage.
    /// # Crash
    /// Reiner Statusabruf ohne Mutation oder Seiteneffekte.
    fn embedding_dim(&self) -> usize;

    /// Generates embeddings for multiple texts.
    fn embed_batch<'a>(
        &'a self,
        texts: &'a [&'a str],
    ) -> BoxFuture<'a, Result<Vec<Vec<f32>>, EmbeddingError>> {
        Box::pin(async move {
            let mut results = Vec::with_capacity(texts.len());
            for text in texts {
                results.push(self.embed(text).await?);
            }
            Ok(results)
        })
    }
}
```

**`ErasureKernel`** — *Kernel port implemented by the primary storage engine (`contextra-store`).* (`src/erasure.rs`)

```rust
pub trait ErasureKernel : Send + Sync {
/// Accepts and durably plans an erasure job. Idempotent over `(req.id, plan.plan_hash)`.
    ///
    /// # Fehler
    /// Liefert [`ErasureError::IdempotencyConflict`] bei abweichendem `plan_hash`,
    /// sowie [`ErasureError::InvalidTarget`] oder Journal-Fehler.
    /// # Crash
    /// Persistiert den Plan durabel im Journal; vor Persistierung kein Zustandswechsel.
    fn accept<'a>(
        &'a self,
        req: &'a EraseRequest,
        plan: &'a ResolvedScope,
    ) -> BoxFuture<'a, Result<AcceptReceipt, ErasureError>>;

    /// Durably records `Gated` and publishes the active [`ReadGate`] snapshot.
    ///
    /// # Fehler
    /// Liefert [`ErasureError::NotFound`], [`ErasureError::InvalidTransition`] oder Journal-Fehler.
    /// # Crash
    /// Kehrt erst nach durabler `Gated`-Markierung und Gate-Veröffentlichung zurück.
    fn publish_gate<'a>(
        &'a self,
        id: ErasureId,
    ) -> BoxFuture<'a, Result<GateReceipt, ErasureError>>;

    /// Executes resumable physical purge on the primary store layers (Memtable, SSTables, WAL).
    ///
    /// # Fehler
    /// Liefert [`ErasureError`] bei Abbruch, I/O- oder Zustandsfehlern.
    /// # Crash
    /// Idempotent und über `cx.cursor` wiederaufnehmbar.
    fn purge_store<'a>(
        &'a self,
        id: ErasureId,
        cx: &'a PurgeCx<'a>,
    ) -> BoxFuture<'a, Result<PurgeOutcome, ErasureError>>;

    /// Durably records progress for a participating layer.
    ///
    /// # Fehler
    /// Liefert [`ErasureError`] bei ungültiger ID, Übergang oder Journal-Fehlern.
    /// # Crash
    /// Persistiert Fortschritt im Journal vor Rückkehr.
    fn record_layer<'a>(
        &'a self,
        id: ErasureId,
        layer: &'a WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, Result<(), ErasureError>>;

    /// Seals the job after collecting witnesses from all expected layers.
    /// Missing layers are recorded as `NotMeasured` and downgrade the guarantee (I-6).
    ///
    /// # Fehler
    /// Liefert [`ErasureError`] bei ungültigem Zustand oder Journal-Fehlern.
    /// # Crash
    /// Persistiert `Sealed` und Garantienachweis durabel.
    fn seal<'a>(
        &'a self,
        id: ErasureId,
        w: &'a [LayerWitness],
    ) -> BoxFuture<'a, Result<SealReceipt, ErasureError>>;

    /// Transitions a `Sealed` job with zero remaining units across all witnesses to `Completed`,
    /// releasing the gate lifetime (I-9).
    ///
    /// # Fehler
    /// Liefert [`ErasureError::InvalidTransition`], falls nicht `Sealed` oder `remaining > 0`.
    /// # Crash
    /// Persistiert `Completed` durabel vor Gate-Freigabe.
    fn complete<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>>;

    /// Records a failure transition for a job or specific layer.
    ///
    /// # Fehler
    /// Liefert [`ErasureError`] bei unbekannter ID oder Journal-Fehlern.
    /// # Crash
    /// Persistiert den Fehler- bzw. Quarantänezustand durabel.
    fn fail<'a>(
        &'a self,
        id: ErasureId,
        layer: Option<&'a WitnessLayer>,
        kind: LayerErrorKind,
    ) -> BoxFuture<'a, Result<ErasureState, ErasureError>>;

    /// Returns views of all non-terminal jobs.
    ///
    /// # Fehler
    /// Keine; synchroner Statusabruf.
    /// # Crash
    /// Reiner Lesezugriff auf den Kernelzustand.
    fn open_jobs(&self) -> Vec<JobView>;

    /// Returns the public status of a job if known.
    ///
    /// # Fehler
    /// Keine; synchroner Statusabruf.
    /// # Crash
    /// Reiner Lesezugriff auf den Kernelzustand.
    fn status(&self, id: ErasureId) -> Option<ErasureStatus>;

    /// Returns a scoped [`PrivilegedRead`] handle for the active job.
    ///
    /// # Fehler
    /// Liefert [`ErasureError::NotFound`] oder [`ErasureError::InvalidTransition`] nach `Sealed`.
    /// # Crash
    /// Reine Handle-Erzeugung ohne Seiteneffekte.
    fn privileged_reader(&self, id: ErasureId) -> Result<Arc<dyn PrivilegedRead>, ErasureError>;

    /// Returns the store's active [`ReadGate`].
    ///
    /// # Fehler
    /// Keine; synchroner Handle-Abruf.
    /// # Crash
    /// Reiner RAM-Zugriff ohne Mutation.
    fn gate(&self) -> Arc<dyn ReadGate>;

    /// Returns the store-internal verification scanners (Memtable, SSTables, WAL).
    ///
    /// # Fehler
    /// Keine; synchroner Handle-Abruf.
    /// # Crash
    /// Reiner RAM-Zugriff ohne Mutation.
    fn store_scanners(&self) -> Vec<Arc<dyn LayerScanner>>;
    /// A-4 (`begin_purge`): idempotenter Übergang nach `Purging` vor dem ersten Layer.
    ///
    /// # Fehler
    /// `InvalidTransition`, `JournalPoisoned` oder `NotFound`.
    fn begin_purge<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>>;
}
```

**`ErasureLayer`** — *Contract implemented by every secondary storage/index layer participating in erasure.* (`src/erasure.rs`)

```rust
pub trait ErasureLayer : Send + Sync {
/// Returns the layer identifier.
    ///
    /// # Fehler
    /// Keine; statische Schichtabfrage.
    /// # Crash
    /// Reiner Statusabruf ohne Mutation.
    fn layer(&self) -> WitnessLayer;

    /// Performs fast (< 10 ms), idempotent RAM masking and cache eviction without file I/O.
    ///
    /// # Fehler
    /// Liefert [`LayerError`] falls In-Memory-Maskierung fehlschlägt.
    /// # Crash
    /// Reine RAM-Operation; bei Neustart wird `on_gate` aus dem durablen Journal erneut angestoßen.
    fn on_gate<'a>(&'a self, s: &'a ResolvedScope) -> BoxFuture<'a, Result<(), LayerError>>;

    /// Performs resumable physical purge using `cx.cursor`. Partial failures must return `Err`.
    /// Must never call `block_on`.
    ///
    /// # Fehler
    /// Liefert [`LayerError`] bei I/O-, Abbruch- oder Teilfehlern.
    /// # Crash
    /// Idempotent und über den zuletzt persistierten `Cursor` wiederaufnehmbar.
    fn purge<'a>(
        &'a self,
        s: &'a ResolvedScope,
        cx: &'a PurgeCx<'a>,
    ) -> BoxFuture<'a, Result<PurgeOutcome, LayerError>>;

    /// Returns the layer's verification scanner.
    ///
    /// # Fehler
    /// Keine; Referenzabruf.
    /// # Crash
    /// Reiner Zugriffsabruf ohne Seiteneffekte.
    fn scanner(&self) -> &dyn LayerScanner;
}
```

**`ErasureObserver`** — *Port trait for asynchronous delivery of erasure notifications (SPEC §3.1, §8.2, D-118). Implementations must be object-safe and dyn-compatible as `Arc<dyn ErasureObserver>`.* (`src/observer.rs`)

```rust
pub trait ErasureObserver : Send + Sync + 'static {
/// Notifies the observer about an erasure event.
    ///
    /// # Fehler
    /// Liefert [`ObserverError`], wenn die Benachrichtigung scheitert. Die aufrufende
    /// Hintergrundaufgabe führt Wiederholungen mit exponentiellem Backoff durch (D-118).
    ///
    /// # Crash
    /// Quittungen (`ObserverAck`) werden erst nach erfolgreicher Rückgabe im Journal
    /// persistiert; nicht quittierte Ereignisse werden nach Neustart erneut zugestellt.
    fn on_erased(
        &self,
        ev: ErasureEvent,
    ) -> BoxFuture<'static, std::result::Result<(), ObserverError>>;
}
```

**`GraphCollectionMutation`** — *Trait defining n-ary hyperedge collection mutations for graph indexing (Anhang B §B.5.1.3). # Dyn-Kompatibilität Dieser Trait ist durch synchrone Rückgabetypen vtable-kompatibel (dyn-safe).* (`src/graph.rs`)

```rust
pub trait GraphCollectionMutation : Send + Sync + 'static {
/// Relates multiple entities into an n-ary hyperedge associated with a document ID.
    fn relate_n_ary(
        &self,
        predicate_tag: u32,
        participants: &[RoleBinding],
        doc_id: DocId,
    ) -> Result<HyperEdgeId, GraphMutationError>;
}
```

**`GraphIndex`** — *Graph-Index Trait — CSR-basierte Entity-Relation-Traversal. # Dyn-Kompatibilität Dieser Trait ist durch explizite `BoxFuture`-Rückgabetypen vtable-kompatibel (dyn-safe). # TxId-Origin-Invariant (AGT-GRAPH-001) **Aufrufer MÜSSEN tx entweder aus der Collection-…* (`src/graph_index.rs`)

```rust
pub trait GraphIndex : Send + Sync + 'static {
/// Traverses the entity graph using BFS up to a maximum number of hops.
    /// Distributes traversing decay weights across related entities.
    fn traverse<'a>(
        &'a self,
        start_node: EntityId,
        max_hops: usize,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>>;

    /// Returns direct (1-hop) neighbor EntityIds for the given entity.
    fn neighbors<'a>(&'a self, start_node: EntityId) -> BoxFuture<'a, Result<Vec<EntityId>>> {
        Box::pin(async move {
            let results = self.traverse(start_node, 1).await?;
            Ok(results.into_iter().map(|(id, _)| id).collect())
        })
    }

    /// Removes an edge between two entities.
    fn remove_edge<'a>(
        &'a self,
        tx: TxId,
        from: EntityId,
        to: EntityId,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let _ = (tx, from, to);
            Ok(())
        })
    }

    /// Adds a bidirectional edge between two entities.
    fn add_bidirectional<'a>(
        &'a self,
        tx: TxId,
        from: EntityId,
        to: EntityId,
        label: &'a str,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.add_edge(tx, Edge::new(from, to, label)).await?;
            self.add_edge(tx, Edge::new(to, from, label)).await?;
            Ok(())
        })
    }

    /// Traverses the entity graph starting from multiple anchor entities up to max_hops.
    /// Aggregates decay weights (keeping max score per entity) across anchors.
    fn multi_traverse<'a>(
        &'a self,
        start_nodes: &'a [EntityId],
        max_hops: usize,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>> {
        Box::pin(async move {
            let mut combined: AHashMap<EntityId, f32> = AHashMap::default();
            for &start in start_nodes {
                let results = self.traverse(start, max_hops).await?;
                for (entity_id, score) in results {
                    combined
                        .entry(entity_id)
                        .and_modify(|s| *s = s.max(score))
                        .or_insert(score);
                }
            }
            let mut results: Vec<(EntityId, f32)> = combined.into_iter().collect();
            results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            Ok(results)
        })
    }

    /// Traverses the entity graph starting from multiple anchor entities up to max_hops at a specific sequence number.
    /// Aggregates decay weights (keeping max score per entity) across anchors.
    fn multi_traverse_at<'a>(
        &'a self,
        start_nodes: &'a [EntityId],
        max_hops: usize,
        seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>> {
        Box::pin(async move {
            let mut combined: AHashMap<EntityId, f32> = AHashMap::default();
            for &start in start_nodes {
                let results = self.traverse_at(start, max_hops, seq_no).await?;
                for (entity_id, score) in results {
                    combined
                        .entry(entity_id)
                        .and_modify(|s| *s = s.max(score))
                        .or_insert(score);
                }
            }
            let mut results: Vec<(EntityId, f32)> = combined.into_iter().collect();
            results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
            Ok(results)
        })
    }

    /// Executes PathRAG graph traversal starting from multiple anchor entities up to `max_hops` at a specific sequence number (`seq_no`).
    ///
    /// # Contract
    /// - The result is the set of entities along with their relevance scores visible at sequence number `seq_no`.
    /// - Results are sorted by score descending, with ties broken by EntityId ascending.
    /// - A backend implementation without snapshot support returns the default [`ContextraError::SnapshotUnsupportedForSignal`][crate::error::ContextraError::SnapshotUnsupportedForSignal] error.
    ///
    /// # Errors
    /// Returns [`ContextraError::SnapshotUnsupportedForSignal`][crate::error::ContextraError::SnapshotUnsupportedForSignal]
    /// if snapshot-isolated PathRAG traversal is not implemented by the backend.
    fn path_rag_at<'a>(
        &'a self,
        _start_nodes: &'a [EntityId],
        _max_hops: usize,
        _seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>> {
        Box::pin(async move {
            Err(
                crate::error::ContextraError::snapshot_unsupported_for_signal(
                    "PathRag strategy does not support snapshot-isolated retrieval",
                ),
            )
        })
    }

    /// Traverses the entity graph using BFS up to a maximum number of hops at a specific sequence number.
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"graph_traverse_at"` if snapshot-isolated graph traversal is not implemented.
    /// Tested via `capability_coverage` test module.
    fn traverse_at<'a>(
        &'a self,
        _start_node: EntityId,
        _max_hops: usize,
        _seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>> {
        Box::pin(async move {
            Err(crate::error::ContextraError::capability_unsupported(
                "graph_traverse_at",
                "Graph traversal snapshot isolation (traverse_at) is not supported by default — tracked in ADR-024",
            ))
        })
    }

    /// Calculates Personalized PageRank (PPR) starting from seed nodes on the graph state visible at a specific sequence number (`seq_no`).
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"graph_ppr_snapshot"` if snapshot-isolated Personalized PageRank is not implemented.
    /// Tested via `capability_coverage` test module.
    fn personalized_page_rank_at<'a>(
        &'a self,
        _seed_nodes: &'a [EntityId],
        _config: &'a PprConfig,
        _seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>> {
        Box::pin(async move {
            Err(crate::error::ContextraError::capability_unsupported(
                "graph_ppr_snapshot",
                "Personalized PageRank snapshot isolation (personalized_page_rank_at) is not supported by default — tracked in ADR-024",
            ))
        })
    }

    /// Traverses the entity graph using BFS at a specific point in time (bi-temporal edge filtering).
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"graph_traverse_at_time"` if bi-temporal graph traversal is not implemented.
    /// Tested via `capability_coverage` test module.
    fn traverse_at_time<'a>(
        &'a self,
        _start_node: EntityId,
        _max_hops: usize,
        _as_of: TxId,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>> {
        Box::pin(async move {
            Err(crate::error::ContextraError::capability_unsupported(
                "graph_traverse_at_time",
                "Bi-temporal graph traversal (traverse_at_time) is not supported by default",
            ))
        })
    }

    /// Traverses the entity graph using BFS with independent system time and business time constraints.
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"graph_traverse_at_bitemporal"` if bitemporal graph traversal is not implemented.
    fn traverse_at_bitemporal<'a>(
        &'a self,
        _start_node: EntityId,
        _max_hops: usize,
        _as_of_tx: TxId,
        _as_of_business: Option<i64>,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>> {
        Box::pin(async move {
            Err(crate::error::ContextraError::capability_unsupported(
                "graph_traverse_at_bitemporal",
                "Bi-temporal graph traversal (traverse_at_bitemporal) is not supported by default",
            ))
        })
    }

    /// Calculates Personalized PageRank (PPR) starting from seed nodes.
    ///
    /// # Convergence Behavior
    /// Power iteration terminates when the L1 norm difference between iterations drops below `config.convergence_epsilon`,
    /// or when `config.max_iterations` is reached. If `config.max_iterations` is reached without full convergence,
    /// the function returns the best-effort intermediate ranking state (no `Err`) and emits a `tracing::warn!` log entry.
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"graph_ppr"` if Personalized PageRank is not supported by this implementation.
    /// Tested via `capability_coverage` test module.
    fn personalized_page_rank<'a>(
        &'a self,
        _seed_nodes: &'a [EntityId],
        _config: &'a PprConfig,
    ) -> BoxFuture<'a, Result<Vec<(EntityId, f32)>>> {
        Box::pin(async move {
            Err(crate::error::ContextraError::capability_unsupported(
                "graph_ppr",
                "Personalized PageRank (personalized_page_rank) is not supported by default for this GraphIndex implementation",
            ))
        })
    }

    /// Inserts or updates a node entity.
    fn add_entity<'a>(&'a self, tx: TxId, entity: Entity) -> BoxFuture<'a, Result<()>>;

    /// Inserts or updates an edge between two entities.
    fn add_edge<'a>(&'a self, tx: TxId, edge: Edge) -> BoxFuture<'a, Result<()>>;

    /// Commits a transaction.
    fn commit<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<()>>;

    /// Rolls back a transaction.
    fn rollback<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<()>>;

    /// Rolls back the entire graph state to a specific transaction ID.
    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;

    /// Returns the last transaction ID processed by the index.
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>;

    /// Returns the number of entities in the index.
    fn len<'a>(&'a self) -> BoxFuture<'a, usize>;

    /// Returns true if the index is empty.
    fn is_empty<'a>(&'a self) -> BoxFuture<'a, bool> {
        Box::pin(async move { self.len().await == 0 })
    }

    /// Collects statistics for the Graph.
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<GraphIndexStats>>;
}
```

**`GroundingValidator`** — *Abstract contract for post-hoc hallucination / grounding validation.* (`src/lifecycle.rs`)

```rust
pub trait GroundingValidator : Send + Sync {
/// Validates an LLM-generated response against retrieval context chunks.
    ///
    /// Returns `Ok(GroundingAssessment)` if confidence meets threshold,
    /// or `Err(ContextraError)` (e.g. `ContextraError::PolicyViolation` or low-confidence signal)
    /// on grounding failure or abstention.
    fn validate_grounding<'a>(
        &'a self,
        response: &'a str,
        context_chunks: &'a [ContextChunk],
    ) -> BoxFuture<'a, Result<GroundingAssessment>>;
}
```

**`HybridSearchProvider`** — *Contract for executing hybrid (vector + text) queries for profile routing.* (`src/vector_index.rs`)

```rust
pub trait HybridSearchProvider : Send + Sync {
/// Executes a hybrid query returning matched context chunks with relevance scores.
    fn search_hybrid<'a>(
        &'a self,
        query_text: &'a str,
        query_embedding: &'a [f32],
        top_k: usize,
    ) -> BoxFuture<'a, Result<Vec<ContextChunk>>>;
}
```

**`IdGen`** — *Port trait for unique ID generation.* (`src/id_gen.rs`)

```rust
pub trait IdGen : Send + Sync + 'static {
/// Generates and returns the next unique 64-bit unsigned identifier.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei durch atomare Operationen.
    /// # Crash
    /// Reiner flüchtiger RAM-Zustand; bei Crash wird der Generator neu initialisiert.
    fn next_id(&self) -> u64;
}
```

**`IoBudget`** — *Cooperative I/O budget port for throttling background purge and compaction.* (`src/erasure.rs`)

```rust
pub trait IoBudget : Send + Sync {
/// Waits cooperatively (clock-based) until `bytes` are granted. Must be cancel-safe.
    ///
    /// # Fehler
    /// Liefert [`ErasureError::Cancelled`] bei Abbruch oder Budget-Fehler.
    /// # Crash
    /// Reine Ratenbegrenzung im RAM; keine persistente Mutation.
    fn acquire<'a>(&'a self, class: IoClass, bytes: u64)
        -> BoxFuture<'a, Result<(), ErasureError>>;

    /// Returns the current I/O pressure hint.
    ///
    /// # Fehler
    /// Keine; synchroner Statusabruf.
    /// # Crash
    /// Reiner RAM-Zugriff ohne Mutation.
    fn pressure(&self) -> PressureHint;
}
```

**`LayerScanner`** — *Trait für Storage-Scanner zur Durchführung von Restmengen-Messungen. # Doctests (Compile Fail Checks) (a) `LayerWitness` lässt sich außerhalb des Moduls nicht direkt konstruieren: ```compile_fail use contextra_ports::scanner::{LayerWitness, WitnessLayer, Scan…* (`src/scanner/mod.rs`)

```rust
pub trait LayerScanner : Send + Sync {
/// Gibt die von diesem Scanner bediente Schicht zurück.
    ///
    /// # Fehler
    /// Keine; statische Schichtabfrage.
    /// # Crash
    /// Reiner Statusabruf ohne Mutation.
    fn layer(&self) -> WitnessLayer;

    /// Führt das Scannen von Einheiten auf der übergebenen `ScanSession` aus.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei I/O- oder Verifizierungsfehlern.
    /// # Crash
    /// Reiner Lese- und Messzugriff auf Speicherschichten; verändert niemals persistente Daten.
    fn scan_units(
        &self,
        session: &mut ScanSession,
        ctx: &crate::RequestContext,
        scope: &crate::erasure::ResolvedScope,
    ) -> Result<()>;

    /// Default-Implementierung von `scan`, die `begin`, `scan_units` und `finish` ausführt.
    fn scan(
        &self,
        ctx: &contextra_types::RequestContext,
        scope: &crate::erasure::ResolvedScope,
        technique: ScanTechnique,
        clock: &dyn Clock,
    ) -> Result<LayerWitness> {
        let mut session = ScanSession::begin(self.layer(), scope.plan_hash, technique);
        self.scan_units(&mut session, ctx, scope)?;
        session.finish(clock)
    }
}
```

**`LlmTextGenerator`** — *Abstract contract for LLM text generation (summarization, importance evaluation, query expansion).* (`src/embedding.rs`)

```rust
pub trait LlmTextGenerator : Send + Sync + 'static {
/// Generates text for a given prompt using an LLM.
    fn generate<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, crate::Result<String>>;

    /// Generates text for a given sequence of context segments using an LLM.
    ///
    /// Default implementation naively concatenates segment texts with `"\n\n"` and invokes `self.generate(&concatenated)`.
    fn generate_with_context<'a>(
        &'a self,
        tenant: TenantId,
        segments: &'a [ContextSegment<'a>],
    ) -> BoxFuture<'a, crate::Result<String>> {
        Box::pin(async move {
            let _ = tenant;
            let concatenated = segments
                .iter()
                .map(|s| s.text)
                .collect::<Vec<_>>()
                .join("\n\n");
            self.generate(&concatenated).await
        })
    }
}
```

**`LlmTextGeneratorStreaming`** — *Abstract contract for streaming LLM text generation (token by token / chunk by chunk).* (`src/embedding.rs`)

```rust
pub trait LlmTextGeneratorStreaming : LlmTextGenerator {
/// Generates text stream for a given prompt using an LLM configuration.
    fn generate_stream<'a>(
        &'a self,
        prompt: &'a str,
        config: &'a ConfigFingerprint,
    ) -> super::BoxStream<'a, crate::Result<String>>;
}
```

**`MetricsSink`** — *Metrics sink port trait for recording system counters, gauges, and histograms. Implemented by observability backends to collect operational metrics from domain components without creating direct dependencies on specific metrics libraries.* (`src/metrics.rs`)

```rust
pub trait MetricsSink : Send + Sync + 'static {
/// Records a counter metric increment.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei und nicht-blockierend.
    /// # Crash
    /// Reiner flüchtiger RAM-Zähler; keine I/O oder persistente Mutation.
    fn record_counter(&self, name: &str, value: u64, labels: &[(&str, &str)]);

    /// Records a gauge metric absolute value.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei und nicht-blockierend.
    /// # Crash
    /// Reiner flüchtiger RAM-Messwert; keine I/O oder persistente Mutation.
    fn record_gauge(&self, name: &str, value: f64, labels: &[(&str, &str)]);

    /// Records a histogram observation value.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei und nicht-blockierend.
    /// # Crash
    /// Reiner flüchtiger RAM-Histogrammwert; keine I/O oder persistente Mutation.
    fn record_histogram(&self, name: &str, value: f64, labels: &[(&str, &str)]);
}
```

**`PrivilegedRead`** — *Privileged read port bypassing the active [`ReadGate`] exclusively for the active purger. Implementations must enforce that every accessed key satisfies `ResolvedScope.keys.contains`, returning `ErasureError::Layer { kind: LayerErrorKind::ScopeViolation, .. }…* (`src/erasure.rs`)

```rust
pub trait PrivilegedRead : Send + Sync {
/// Reads a raw key bypassing the gate, subject to scope verification.
    ///
    /// # Fehler
    /// Liefert [`ErasureError::Layer`] mit [`LayerErrorKind::ScopeViolation`] bei Scope-Verstoß
    /// oder nach `Sealed`, sowie I/O-Fehler bei Speicherproblemen.
    /// # Crash
    /// Reiner Lesezugriff ohne Seiteneffekte.
    fn get<'a>(&'a self, raw_key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>, ErasureError>>;

    /// Scans up to `limit` (capped at 1024) key-value pairs under `prefix` after `after`.
    ///
    /// # Fehler
    /// Liefert [`ErasureError::Layer`] mit [`LayerErrorKind::ScopeViolation`] bei Scope-Verstoß
    /// oder nach `Sealed`, sowie I/O-Fehler bei Speicherproblemen.
    /// # Crash
    /// Reiner Lesezugriff ohne Seiteneffekte.
    fn scan_prefix<'a>(
        &'a self,
        prefix: &'a [u8],
        after: Option<&'a [u8]>,
        limit: usize,
    ) -> BoxFuture<'a, Result<Vec<(Bytes, Bytes)>, ErasureError>>;
}
```

**`ProgressSink`** — *Durable write-ahead progress sink implemented by the erasure kernel.* (`src/erasure.rs`)

```rust
pub trait ProgressSink : Send + Sync {
/// Records durable progress for a layer during purge execution.
    ///
    /// # Fehler
    /// Liefert [`ErasureError`] bei Journal- oder Persistierungsfehlern.
    /// # Crash
    /// Write-Ahead-Protokollierung; ein Crash vor Rückkehr lässt den vorherigen Cursor aktiv.
    fn record<'a>(
        &'a self,
        layer: &'a WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, Result<(), ErasureError>>;
}
```

**`QueryRewriter`** — *Trait for query rewriting in multi-step iterative retrieval (LLM-agnostic).* (`src/query_rewriter.rs`)

```rust
pub trait QueryRewriter : Send + Sync {
/// Generates alternative text sub-queries based on original query and previous search results.
    ///
    /// For backward compatibility, default implementation calls `rewrite_structured` and collects non-empty text queries.
    fn rewrite<'a>(
        &'a self,
        original_query: &'a str,
        current_results: &'a [ScoredEntry],
    ) -> BoxFuture<'a, Result<Vec<String>>> {
        Box::pin(async move {
            let outputs = self
                .rewrite_structured(original_query, current_results)
                .await?;
            let text_queries = outputs
                .into_iter()
                .filter_map(|out| out.text_query)
                .filter(|q| !q.trim().is_empty())
                .collect();
            Ok(text_queries)
        })
    }

    /// Generates multi-signal query reformulations (text, semantic, and graph anchors) for multi-step retrieval.
    ///
    /// Default implementation delegates to `rewrite` and wraps the resulting string queries as `QueryRewriteOutput::text_only`.
    fn rewrite_structured<'a>(
        &'a self,
        original_query: &'a str,
        current_results: &'a [ScoredEntry],
    ) -> BoxFuture<'a, Result<Vec<QueryRewriteOutput>>> {
        Box::pin(async move {
            let queries = self.rewrite(original_query, current_results).await?;
            let outputs = queries
                .into_iter()
                .map(QueryRewriteOutput::text_only)
                .collect();
            Ok(outputs)
        })
    }
}
```

**`ReadGate`** — *Synchronous, memory-only read gate port interface (WP-02 §4.1, G-6). # Invariants - Synchronous, zero I/O, panic-free, and allocation-free on the `Open` fast path. - **Fail-closed (G-6):** This trait intentionally defines **no default methods**. Every impleme…* (`src/gate.rs`)

```rust
pub trait ReadGate : Send + Sync {
/// Returns `false` if no gates are active (fast path: all checks return `Open`).
    /// Implementations should use a single `Relaxed` atomic load.
    ///
    /// # Fehler
    /// Keine; synchroner atomarer Zustandscheck.
    /// # Crash
    /// Reiner RAM-Zugriff ohne Mutation.
    fn is_active(&self) -> bool;

    /// Returns the strictly monotonic gate epoch counter (`Acquire` load).
    ///
    /// # Fehler
    /// Keine; synchroner atomarer Abruf.
    /// # Crash
    /// Reiner RAM-Zugriff ohne Mutation.
    fn epoch(&self) -> u64;

    /// Evaluates the gate decision for a raw key as seen by `LsmStorage`
    /// (`t:{tenant}:` + collection key).
    ///
    /// # Fehler
    /// Keine; synchron, panikfrei, ohne I/O.
    /// # Crash
    /// Reiner RAM-Lookup ohne Seiteneffekte.
    fn check(&self, raw_key: &[u8]) -> GateDecision;

    /// Version-aware gate check: `Erased { up_to }` blocks only `version_seq <= up_to`.
    ///
    /// # Fehler
    /// Keine; synchron, panikfrei, ohne I/O.
    /// # Crash
    /// Reiner RAM-Lookup ohne Seiteneffekte.
    fn check_version(&self, raw_key: &[u8], version_seq: Seq) -> GateDecision;

    /// Evaluates whether an entire prefix range is open, partial, or entirely blocked.
    ///
    /// # Fehler
    /// Keine; synchron, panikfrei, ohne I/O.
    /// # Crash
    /// Reiner RAM-Lookup ohne Seiteneffekte.
    fn check_prefix(&self, prefix: &[u8]) -> RangeGate;

    /// Evaluates whether a key version may be discarded during compaction or flush.
    ///
    /// # Fehler
    /// Keine; synchron, panikfrei, ohne I/O.
    /// # Crash
    /// Reiner RAM-Lookup ohne Seiteneffekte.
    fn discard_rule(&self, raw_key: &[u8], version_seq: Seq) -> DiscardRule;

    /// Document-level gate check for secondary indices.
    /// `collection` is passed without internal prefix (e.g. `"default"`, `"docs"`).
    ///
    /// # Fehler
    /// Keine; synchron, panikfrei, ohne I/O.
    /// # Crash
    /// Reiner RAM-Lookup ohne Seiteneffekte.
    fn check_doc(&self, tenant: TenantId, collection: &str, doc: DocId) -> GateDecision;

    /// Returns the sequence number at which `raw_key` was gated, if any
    /// (used for write rejection and diagnostics).
    ///
    /// # Fehler
    /// Keine; synchron, panikfrei, ohne I/O.
    /// # Crash
    /// Reiner RAM-Lookup ohne Mutation.
    fn gated_seq(&self, raw_key: &[u8]) -> Option<Seq>;
}
```

**`RecordSealer`** — *Record sealer contract for crypto envelope management (Stage 2, WP-11).* (`src/seal.rs`)

```rust
pub trait RecordSealer : Send + Sync {
/// Encrypts and seals plaintext with slot allocation if missing.
    ///
    /// # Fehler
    /// Liefert Fehler falls Verschlüsselung oder Slot-Allokation fehlschlägt.
    ///
    /// # Crash
    /// Vorübergehende Daten im RAM; Persistierung der Slots erfolgt vor dem Commit.
    fn seal<'a>(
        &'a self,
        ctx: &'a SealCtx,
        key: &'a [u8],
        plain: &'a [u8],
    ) -> BoxFuture<'a, Result<Envelope, String>>;

    /// Decrypts envelope. If slot was destroyed/missing, returns error indicating erasure.
    ///
    /// # Fehler
    /// Liefert Fehler falls Schlüssel vernichtet wurde oder Entschlüsselung fehlschlägt.
    ///
    /// # Crash
    /// Reiner kryptografischer Entschlüsselungszugriff ohne Seiteneffekte.
    fn open<'a>(&'a self, key: &'a [u8], env: &'a [u8]) -> BoxFuture<'a, Result<Vec<u8>, String>>;

    /// Evicts key scope from DEK cache, zeroizing RAM keys.
    ///
    /// # Fehler
    /// Synchrone Operation ohne Fehlerzustände.
    ///
    /// # Crash
    /// Entfernt und nullt Schlüsselmaterial flüchtig im RAM.
    fn evict(&self, scope: &KeyScope);

    /// Forces persistence of vault slots (`sync_data`) before WAL frame flush.
    ///
    /// # Fehler
    /// Liefert Fehler bei I/O- oder fsync-Fehlern.
    ///
    /// # Crash
    /// Erzwingt Slot-Dauerhaftigkeit via sync_data; bei fsync-Fehler tritt Poisoning ein.
    fn make_slots_durable(&self) -> BoxFuture<'_, Result<(), String>>;
}
```

**`ReportSigner`** — *Abstract port trait for signing audit reports (SPEC §8.2, D-130, T-SIG-1).* (`src/report_signer.rs`)

```rust
pub trait ReportSigner : Send + Sync {
/// Returns the unique numeric signer identifier according to SPEC F.10.
    ///
    /// # Fehler
    /// Keine; statische Signer-ID-Abfrage.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn signer_id(&self) -> SignerId;

    /// Signs the canonical report bytes.
    ///
    /// # Parameter
    /// - `canonical_report_bytes`: canonical JSON representation according to SPEC F.10.
    ///
    /// # Fehler
    /// Liefert [`SignerError`], wenn das kryptografische Signieren scheitert.
    ///
    /// # Crash
    /// Reines Berechnungs- oder HSM-Protokoll ohne ungesicherten Seiteneffekt.
    fn sign_report<'a>(
        &'a self,
        canonical_report_bytes: &'a [u8],
    ) -> BoxFuture<'a, std::result::Result<ReportSignature, SignerError>>;
}
```

**`Reranker`** — *Trait for post-retrieval cross-encoder reranking models.* (`src/reranker.rs`)

```rust
pub trait Reranker : Send + Sync {
/// Reranks candidates for a given query text.
    fn rerank<'a>(
        &'a self,
        query: &'a str,
        candidates: &'a [String],
    ) -> BoxFuture<'a, Result<Vec<RerankResult>>>;

    /// Records implicit feedback or outcome labels for calibration.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei und nicht-blockierend.
    /// # Crash
    /// Reiner flüchtiger RAM-Zustand oder No-Op; keine Seiteneffekte.
    fn record_implicit_feedback(&self, _results: &[RerankResult], _implicit_relevant_k: usize) {}

    /// Returns the maximum allowed execution time in milliseconds before timing out, if configured.
    ///
    /// # Fehler
    /// Keine; statische Deadline-Abfrage.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn rerank_deadline_ms(&self) -> Option<u64> {
        Some(500)
    }
}
```

**`ResponseGroundingValidator`** — *Abstract contract for grounding validation of LLM-generated responses against raw source strings.* (`src/lifecycle.rs`)

```rust
pub trait ResponseGroundingValidator : Send + Sync {
/// Evaluates the grounding score for an LLM-generated response against source text slices.
    /// Returns a float score in [0.0, 1.0].
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Evaluierungsfehlern oder ungültigen Eingaben.
    /// # Crash
    /// Reiner Rechenvorgang im Arbeitsspeicher; keine Seiteneffekte oder I/O.
    fn score_grounding(&self, response: &str, sources: &[&str]) -> Result<f32>;
}
```

**`Rng`** — *Port trait for random number generators, enabling deterministic testing by decoupling non-deterministic entropy sources.* (`src/rng.rs`)

```rust
pub trait Rng : Send + Sync + 'static {
/// Generates the next pseudorandom 64-bit unsigned integer.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei und nicht-blockierend.
    /// # Crash
    /// Reiner flüchtiger RAM-Zustand; bei Crash wird der Generator neu initialisiert.
    fn next_u64(&self) -> u64;

    /// Fills `dest` with pseudorandom bytes generated by this RNG.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei für alle Puffergrößen.
    /// # Crash
    /// Reiner flüchtiger RAM-Zustand; keine persistente Mutation.
    fn fill_bytes(&self, dest: &mut [u8]);

    /// Returns a pseudorandom `f64` value in the half-open interval `[0.0, 1.0)`
    /// with 53 bits of precision.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn next_unit_f64(&self) -> f64;
}
```

**`SegmentSynthesizer`** — *Trait-Abstraktion für LLM-Synthesizer zur Segment-Zusammenfassung (REM-Phase).* (`src/text_index.rs`)

```rust
pub trait SegmentSynthesizer : Send + Sync {
/// Synthetisiert ein Segment von Texten zu einer abstrakten Zusammenfassung.
    fn synthesize_segment<'a>(
        &'a self,
        segment_texts: &'a [&'a str],
    ) -> BoxFuture<'a, Result<String>>;
    /// Gibt die Modell-ID des Synthesizers zurück.
    ///
    /// # Fehler
    /// Keine; statische Identifikator-Abfrage.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn model_id(&self) -> &str;
}
```

**`StorageEngine`** — *Unified Storage Engine trait — retained for backward compatibility across higher layers. # Dyn-Kompatibilität Dieser Trait ist durch explizite `BoxFuture`-Rückgabetypen vtable-kompatibel (dyn-safe).* (`src/storage.rs`)

```rust
pub trait StorageEngine : Send + Sync + 'static {
// TOCTOU-ACCEPTED: StorageEngine provides default batching/tracking delegate methods.
    /// Retrieves a value by key.
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>;

    /// Retrieves a value by key at a specific sequence number (MVCC).
    fn get_at_seq<'a>(&'a self, key: &'a [u8], seq: u64) -> BoxFuture<'a, Result<Option<Bytes>>>;

    /// Liest mehrere Schlüssel am selben Snapshot `seq`; Ergebnis in Eingabereihenfolge
    /// (`D-42`, additiv). Die Default-Implementierung ruft je Schlüssel
    /// [`StorageEngine::get_at_seq`]; Engines dürfen die Zugriffe bündeln.
    fn multi_get_at<'a>(
        &'a self,
        keys: &'a [&'a [u8]],
        seq: u64,
    ) -> BoxFuture<'a, Result<Vec<Option<Bytes>>>> {
        Box::pin(async move {
            let mut values = Vec::with_capacity(keys.len());
            for key in keys {
                values.push(self.get_at_seq(key, seq).await?);
            }
            Ok(values)
        })
    }

    /// Retrieves a value by key tracked within transaction `tx_id` for SSI read-set validation.
    ///
    /// # ReadSet Tracking
    /// Untracked: Default implementation delegates to [`StorageEngine::get`] and registriert KEINE Lesezugriffe im ReadSet.
    /// Concrete SSI-enabled engines (e.g. `LsmStorage`) override this method to record keys in the transaction's `ReadSet`.
    fn get_tracked<'a>(
        &'a self,
        _tx_id: TxId,
        key: &'a [u8],
    ) -> BoxFuture<'a, Result<Option<Bytes>>> {
        self.get(key)
    }

    /// Retrieves a value by key at `seq` tracked within transaction `tx_id` for SSI read-set validation.
    ///
    /// # ReadSet Tracking
    /// Untracked: Default implementation delegates to [`StorageEngine::get_at_seq`] and registriert KEINE Lesezugriffe im ReadSet.
    /// Concrete SSI-enabled engines (e.g. `LsmStorage`) override this method to record keys in the transaction's `ReadSet`.
    fn get_at_seq_tracked<'a>(
        &'a self,
        _tx_id: TxId,
        key: &'a [u8],
        seq: u64,
    ) -> BoxFuture<'a, Result<Option<Bytes>>> {
        self.get_at_seq(key, seq)
    }

    /// Scans a range of keys with given prefix tracked within transaction `tx_id` for SSI read-set validation.
    ///
    /// # ReadSet Tracking
    /// Untracked: Default implementation delegates to [`StorageEngine::scan_prefix`] and registriert KEINE Lesezugriffe im ReadSet.
    /// Concrete SSI-enabled engines (e.g. `LsmStorage`) override this method to record keys/prefixes in the transaction's `ReadSet`.
    #[allow(clippy::type_complexity)]
    fn scan_prefix_tracked<'a>(
        &'a self,
        _tx_id: TxId,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, Result<Vec<KvPair>>> {
        self.scan_prefix(prefix)
    }

    /// Returns `true` if this storage engine implementation actively tracks read-sets for SSI validation.
    ///
    /// Default implementation returns `false`.
    ///
    /// # Fehler
    /// Keine; statische Fähigkeitsabfrage.
    /// # Crash
    /// Reiner Statusabruf ohne persistente Mutation.
    fn supports_ssi_tracking(&self) -> bool {
        false
    }

    /// Stores a key-value pair as part of a transaction.
    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>>;

    /// Atomically writes `value` under `key` within transaction ONLY IF no value exists.
    fn put_if_absent<'a>(
        &'a self,
        _tx_id: TxId,
        _key: &'a [u8],
        _value: &'a [u8],
    ) -> BoxFuture<'a, Result<bool>> {
        Box::pin(async move {
            Err(crate::error::ContextraError::capability_unsupported(
                "put_if_absent",
                "Atomic put_if_absent is not supported by default — concrete storage engines must implement it atomically.",
            ))
        })
    }

    /// Stores multiple key-value pairs as part of a transaction.
    fn put_batch<'a>(&'a self, tx_id: TxId, entries: &'a [KvPair]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            for (key, value) in entries {
                self.put(tx_id, key, value).await?;
            }
            Ok(())
        })
    }

    /// Deletes a key as part of a transaction.
    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>;

    /// Deletes multiple keys as a single logical batch operation.
    fn delete_many<'a>(&'a self, tx_id: TxId, keys: Vec<Vec<u8>>) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move {
            let mut deleted = 0u64;
            for key in keys {
                self.delete(tx_id, &key).await?;
                deleted += 1;
            }
            Ok(deleted)
        })
    }

    /// Deletes all key-value pairs starting with `prefix` as part of a transaction.
    // TOCTOU-ACCEPTED
    fn delete_prefix<'a>(&'a self, tx_id: TxId, prefix: &'a [u8]) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move {
            let matching_keys: Vec<Vec<u8>> = self
                .scan_prefix(prefix)
                .await?
                .into_iter()
                .map(|(key, _)| key.to_vec())
                .collect();
            self.delete_many(tx_id, matching_keys).await
        })
    }

    /// Commits a transaction.
    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;

    /// Rolls back a transaction.
    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;

    /// Rolls back the entire storage state to a specific transaction ID.
    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;

    /// Flushes memtable to disk.
    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>>;

    /// Returns storage statistics.
    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>;

    /// Returns the last sequence number committed to storage.
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>>;

    /// Returns the last transaction ID committed to storage.
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>;

    /// Pins a checkpoint for sequence number.
    fn pin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>;

    /// Unpins a checkpoint for sequence number.
    fn unpin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>;

    /// Scans a range of keys with given prefix.
    #[allow(clippy::type_complexity)]
    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>;

    /// Scans prefix bounded.
    #[allow(clippy::type_complexity)]
    fn scan_prefix_bounded<'a>(
        &'a self,
        prefix: &'a [u8],
        limit: usize,
        cursor: Option<&'a [u8]>,
    ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>> {
        Box::pin(async move {
            let all = self.scan_prefix(prefix).await?;
            let mut results = Vec::new();

            for (k, v) in all {
                if let Some(cur_bytes) = cursor {
                    if k.as_ref() <= cur_bytes {
                        continue;
                    }
                }
                results.push((k, v));
                if results.len() == limit {
                    break;
                }
            }

            let next_cursor = if results.len() == limit {
                results.last().map(|(k, _)| k.clone())
            } else {
                None
            };

            Ok((results, next_cursor))
        })
    }

    /// Scans prefix visible at sequence number.
    #[allow(clippy::type_complexity)]
    fn scan_prefix_at<'a>(
        &'a self,
        _prefix: &'a [u8],
        _seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<KvPair>>> {
        Box::pin(async move {
            Err(crate::error::ContextraError::capability_unsupported(
                "snapshot_read_at",
                "Storage-level snapshot-isolated prefix scan (scan_prefix_at) is not supported by default — implementors must override this method to guarantee MVCC snapshot isolation.",
            ))
        })
    }

    /// Scans range between start and end bounds.
    #[allow(clippy::type_complexity)]
    fn scan<'a>(
        &'a self,
        start: std::ops::Bound<&'a [u8]>,
        end: std::ops::Bound<&'a [u8]>,
        limit: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<KvPair>>>;

    /// Scans range bounded.
    #[allow(clippy::type_complexity)]
    fn scan_bounded<'a>(
        &'a self,
        _start: std::ops::Bound<&'a [u8]>,
        _end: std::ops::Bound<&'a [u8]>,
        _limit: usize,
        _cursor: Option<&'a [u8]>,
    ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>> {
        Box::pin(async move {
            Err(crate::error::ContextraError::capability_unsupported(
                "scan_bounded",
                "Bounded range scan (scan_bounded) is not supported by default",
            ))
        })
    }
}
```

**`TextEmbeddingEngine`** — *Text embedding engine trait.* (`src/embedding.rs`)

```rust
pub trait TextEmbeddingEngine : Send + Sync + 'static {
/// Generates an embedding for the given text.
    fn embed<'a>(&'a self, text: &'a str) -> BoxFuture<'a, crate::Result<Vec<f32>>>;

    /// Generates embeddings for multiple texts.
    /// Default implementation executes sequential calls.
    fn embed_batch<'a>(
        &'a self,
        texts: &'a [&'a str],
    ) -> BoxFuture<'a, crate::Result<Vec<Vec<f32>>>> {
        Box::pin(async move {
            let mut results = Vec::with_capacity(texts.len());
            for text in texts {
                results.push(self.embed(text).await?);
            }
            Ok(results)
        })
    }
}
```

**`TextGenerator`** — ** (`src/embedding.rs`)

```rust
pub trait TextGenerator : Send + Sync + 'static {
/// Generates text response for a given prompt.
    fn generate_text<'a>(&'a self, prompt: &'a str) -> BoxFuture<'a, crate::Result<String>>;
}
```

**`TextIndex`** — *Text-Index Trait — abstrahiert BM25/Inverted-Index-Operationen. # Dyn-Kompatibilität Verwendet native `async fn` (AFIT) für statischen Dispatch.* (`src/text_index.rs`)

```rust
pub trait TextIndex : Send + Sync + 'static {
/// Searches for documents matching the query.
    fn search(
        &self,
        query: &str,
        k: usize,
    ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send;

    /// Searches for documents matching the query at a specific sequence number.
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"snapshot_read_at"` if snapshot-isolated text search is not implemented.
    /// Tested via `capability_coverage` test module.
    fn search_at(
        &self,
        query: &str,
        k: usize,
        seq_no: u64,
    ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send {
        async move {
            let _ = (query, k, seq_no);
            Err(crate::error::ContextraError::capability_unsupported(
                "snapshot_read_at",
                "Text search snapshot isolation (search_at) is not supported by default — tracked in ADR-024",
            ))
        }
    }

    /// Inserts or updates a document in the index.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei I/O-, Tokenisierungs- oder Speicherfehlern.
    /// # Crash
    /// Transaktional gepuffert bis zum Commit; vor Commit kein persistenter Schaden.
    fn insert(&self, tx: TxId, id: DocId, text: &str) -> impl Future<Output = Result<()>> + Send;

    /// Deletes a document from the index.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Transaktions- oder I/O-Fehlern.
    /// # Crash
    /// Transaktional isoliert; bei Crash vor Commit bleibt der Vorzustand erhalten.
    fn delete(&self, tx: TxId, id: DocId) -> impl Future<Output = Result<()>> + Send;

    /// Commits a transaction.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei WAL-, Flush- oder Fsync-Fehlern.
    /// # Crash
    /// WAL-first; Commit ist nach erfolgreichem Fsync dauerhaft wiederherstellbar.
    fn commit(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Rolls back a transaction.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Transaktionsverwaltungsproblemen.
    /// # Crash
    /// Verwirft uncommittete Schreibpuffer im RAM; Zustand bleibt konsistent.
    fn rollback(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Rolls back the entire index state to a specific transaction ID.
    ///
    /// # Fehler
    /// Liefert `ContextraError` falls der Zielzustand nicht auffindbar oder korrupt ist.
    /// # Crash
    /// Atomarer Rollback; bei Unterbrechung stellt Recovery den sauberen Zustand her.
    fn rollback_to_tx(&self, tx_id: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Returns the last transaction ID processed by the index.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Lesefehlern des Manifests/Indexheaders.
    /// # Crash
    /// Reiner Statusabruf ohne Mutation.
    fn last_tx_id(&self) -> impl Future<Output = Result<TxId>> + Send;

    /// Returns the number of documents in the index.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei.
    /// # Crash
    /// Reiner Statusabruf aus Header oder RAM-Zustand.
    fn len(&self) -> impl Future<Output = usize> + Send;

    /// Returns true if the index is empty.
    ///
    /// # Fehler
    /// Keine; delegiert panikfrei an `len`.
    /// # Crash
    /// Reiner Statusabruf ohne Seiteneffekte.
    fn is_empty(&self) -> impl Future<Output = bool> + Send {
        async { self.len().await == 0 }
    }

    /// Returns index statistics.
    ///
    /// # Fehler
    /// Liefert `ContextraError` falls Statistiken nicht aggregiert werden können.
    /// # Crash
    /// Reiner Lesevorgang ohne Zustandsänderung.
    fn stats(&self) -> impl Future<Output = Result<TextIndexStats>> + Send;
}
```

**`VectorIndex`** — *Vector Index Trait — abstrahiert die HNSW-Vektorsuche. # Dyn-Kompatibilität Verwendet native `async fn` (AFIT) für statischen Dispatch.* (`src/vector_index.rs`)

```rust
pub trait VectorIndex : Send + Sync + 'static {
/// Inserts a vector with an associated document ID.
    fn insert(
        &self,
        tx: TxId,
        id: DocId,
        embedding: &[f32],
    ) -> impl Future<Output = Result<()>> + Send;

    /// Returns all active (non-deleted) document IDs in the index.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Lesefehlern der Node-Arena.
    /// # Crash
    /// Reiner Lesevorgang ohne Modifikation.
    fn all_doc_ids(&self) -> impl Future<Output = Result<Vec<DocId>>> + Send {
        async { Ok(Vec::new()) }
    }

    /// Inserts multiple vectors with associated document IDs.
    fn insert_batch(
        &self,
        tx: TxId,
        vectors: &[(DocId, &[f32])],
    ) -> impl Future<Output = Result<()>> + Send {
        async move {
            for (id, embedding) in vectors {
                self.insert(tx, *id, embedding).await?;
            }
            Ok(())
        }
    }

    /// Searches for the k nearest neighbors to a query vector.
    fn search(
        &self,
        query: &[f32],
        k: usize,
    ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send;

    /// Searches for the k nearest neighbors to a query vector at a specific sequence number.
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"snapshot_read_at"` if snapshot-isolated vector search is not implemented.
    /// Tested via `capability_coverage` test module.
    fn search_at(
        &self,
        query: &[f32],
        k: usize,
        seq_no: u64,
    ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send {
        async move {
            let _ = (query, k, seq_no);
            Err(crate::error::ContextraError::capability_unsupported(
                "snapshot_read_at",
                "Vector search snapshot isolation (search_at) is not supported by default — tracked in ADR-024",
            ))
        }
    }

    /// Searches with an optional filter predicate.
    ///
    /// # Default Behaviour
    /// Returns an error if a filter is provided. Implementors **MUST** override
    /// this method if filtered search is supported by their vector engine.
    ///
    /// # Errors
    /// Returns [`ContextraError::CapabilityUnsupported`][crate::ContextraError::CapabilityUnsupported]
    /// with capability `"vector_filtered_search"` if a filter predicate is passed to an engine without filter support.
    /// Tested via `capability_coverage` test module.
    ///
    /// # Note
    /// This default exists solely for backward compatibility.
    fn search_filtered(
        &self,
        query: &[f32],
        k: usize,
        filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>,
    ) -> impl Future<Output = Result<Vec<ScoredDocument>>> + Send {
        async move {
            if filter.is_some() {
                return Err(crate::error::ContextraError::capability_unsupported(
                    "vector_filtered_search",
                    "Filtered vector search is not supported by default for this vector engine",
                ));
            }
            self.search(query, k).await
        }
    }

    /// Deletes a vector by its document ID.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Transaktions- oder Arena-Fehlern.
    /// # Crash
    /// Gemäß VETO-F02 strictly tombstone + slot-zeroization; Teilausfälle vor Commit verwerfen Puffer.
    fn delete(&self, tx: TxId, id: DocId) -> impl Future<Output = Result<()>> + Send;

    /// Commits a transaction.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei WAL-, Flush- oder Fsync-Fehlern.
    /// # Crash
    /// WAL-first; nach erfolgreichem fsync atomar persistent.
    fn commit(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Rolls back a transaction.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Transaktionsverwaltungsproblemen.
    /// # Crash
    /// Verwirft uncommittete Änderungen im RAM; Graph bleibt unverändert konsistent.
    fn rollback(&self, tx: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Rolls back the entire index state to a specific transaction ID.
    ///
    /// # Fehler
    /// Liefert `ContextraError` falls der Ziel-Transaktionszustand nicht auffindbar ist.
    /// # Crash
    /// Atomarer Rollback; Recovery stellt bei Unterbrechung den sauberen Zustand her.
    fn rollback_to_tx(&self, tx_id: TxId) -> impl Future<Output = Result<()>> + Send;

    /// Returns the last transaction ID processed by the index.
    ///
    /// # Fehler
    /// Liefert `ContextraError` bei Lesefehlern der Index-Metadaten.
    /// # Crash
    /// Reiner Statusabruf ohne Mutation.
    fn last_tx_id(&self) -> impl Future<Output = Result<TxId>> + Send;

    /// Returns the number of vectors in the index.
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei.
    /// # Crash
    /// Reiner Statusabruf aus Header oder RAM-Zustand.
    fn len(&self) -> impl Future<Output = usize> + Send;

    /// Returns true if the index is empty.
    ///
    /// # Fehler
    /// Keine; delegiert panikfrei an `len`.
    /// # Crash
    /// Reiner Statusabruf ohne Seiteneffekte.
    fn is_empty(&self) -> impl Future<Output = bool> + Send {
        async { self.len().await == 0 }
    }

    /// Returns index statistics.
    ///
    /// # Fehler
    /// Liefert `ContextraError` falls Statistiken nicht ermittelt werden können.
    /// # Crash
    /// Reiner Lesevorgang ohne Zustandsänderung.
    fn stats(&self) -> impl Future<Output = Result<VectorIndexStats>> + Send;

    /// Returns true if the index requires a background rebuild (e.g. due to tombstone accumulation).
    ///
    /// # Fehler
    /// Keine; garantiert panikfrei.
    /// # Crash
    /// Reiner Statusabruf ohne Mutation.
    fn is_rebuild_required(&self) -> bool {
        false
    }

    /// Triggers an asynchronous background rebuild of the index if supported.
    ///
    /// # Fehler
    /// Keine synchronen Fehler; asynchroner Hintergrundtask.
    /// # Crash
    /// Snapshot-isoliert; parallele Leser sehen bit-identische Ergebnisse während und nach Rebuild.
    fn trigger_rebuild_async(&self) {}
}
```

**`Vfs`** — *Abstract object-safe Virtual File System interface. Implements required file operations for LSM storage engine, SSTables, WAL sidecars, vault slot storage, and vector index persistence (SPEC 3.1, D-113, DF-01..DF-03).* (`src/vfs.rs`)

```rust
pub trait Vfs : Send + Sync + 'static {
/// Opens a file according to the specified options.
    ///
    /// # Contract V-VFS
    /// Default implementation delegates to `std::io::ErrorKind::Unsupported` unless overridden.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) bei Berechtigungs-, Nicht-Gefunden- oder I/O-Fehlern.
    ///
    /// # Crash
    /// Öffnet Dateideskriptor; erzeugt ggf. eine leere Datei bei `create_new`/`create`. Keine implizite Datenpersistenz.
    fn open(&self, _path: &Path, _opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        Err(crate::ContextraError::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "positional VfsFile open is not supported by default in this Vfs implementation",
        )))
    }

    /// Reads data from byte offset `offset` into `buf` for file at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) bei I/O-Fehlern.
    ///
    /// # Crash
    /// Reiner Lesezugriff ohne persistente Mutation.
    fn read_at(&self, path: &Path, offset: u64, buf: &mut [u8]) -> Result<usize> {
        let file = self.open(path, &VfsOpenOptions::read_only())?;
        file.read_at(buf, offset).map_err(crate::ContextraError::Io)
    }

    /// Reads verified bytes directly from media or cache-dropped layer (SPEC D-113).
    ///
    /// Returns the verified byte payload and the verification classification `VerifiedVia`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) bei Lesefehlern.
    fn read_verified(
        &self,
        path: &Path,
        offset: u64,
        len: usize,
    ) -> Result<(Vec<u8>, VerifiedVia)> {
        let file = self.open(path, &VfsOpenOptions::read_only())?;
        file.read_verified(offset, len)
            .map_err(crate::ContextraError::Io)
    }

    /// Reads the entire contents of a file at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls die Datei fehlt oder nicht gelesen werden kann.
    ///
    /// # Crash
    /// Reiner Lesezugriff; keine Zustandsänderung auf dem Speichermedium.
    fn read(&self, path: &Path) -> Result<Vec<u8>>;

    /// Atomically writes `data` to `path` with crash-consistency guarantees.
    ///
    /// # Crash-Consistency Contract
    /// Writes to a temporary file, calls `fsync` on the file handle, renames the temporary
    /// file over `path`, and syncs the parent directory (`sync_dir`).
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls Schreiben, Synchronisieren oder Umbenennen fehlschlägt.
    ///
    /// # Crash
    /// Crash-konsistente All-or-Nothing-Garantie: Bricht der Vorgang vor atomarem Rename ab, bleibt die Originaldatei unberührt.
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()>;

    /// Creates a directory and all parent directories along `path` if missing.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls Verzeichnisanlage fehlschlägt.
    ///
    /// # Crash
    /// Idempotente Verzeichnisanlage; Durability der Verzeichnisstruktur wird über `sync_dir` sichergestellt.
    fn create_dir_all(&self, path: &Path) -> Result<()>;

    /// Removes a file at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls das Entfernen fehlschlägt oder die Datei fehlt.
    ///
    /// # Crash
    /// Entfernt Verzeichniseintrag; Persistenz erfordert `sync_dir` des übergeordneten Verzeichnisses.
    fn remove_file(&self, path: &Path) -> Result<()>;

    /// Canonical alias for removing a file (SPEC D-113 / Purge-Primitive).
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound).
    /// # Crash
    /// Entfernt Verzeichniseintrag; Persistenz erfordert `sync_dir`.
    fn unlink(&self, path: &Path) -> Result<()> {
        self.remove_file(path)
    }

    /// Atomically renames a file from `from` to `to`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls das Umbenennen fehlschlägt.
    ///
    /// # Crash
    /// Atomarer Dateisystem-Rename; bei Systemabsturz existiert entweder der Quell- oder der Zielpfad.
    fn rename(&self, _from: &Path, _to: &Path) -> Result<()> {
        Err(crate::ContextraError::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "atomic rename is not supported by default in this Vfs implementation",
        )))
    }

    /// Reads all entry paths within directory `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) bei Lesefehlern des Verzeichnisses.
    ///
    /// # Crash
    /// Reiner Lesezugriff; keine Verzeichnisänderung.
    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
        let entries = self.list_dir(path)?;
        Ok(entries.into_iter().map(|name| path.join(name)).collect())
    }

    /// Returns `true` if a file or directory exists at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls Pfadstatus nicht ermittelt werden kann.
    ///
    /// # Crash
    /// Reiner Statusabruf ohne Mutation.
    fn exists(&self, path: &Path) -> Result<bool>;

    /// Returns the length in bytes of the file at `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls Metadaten nicht abgefragt werden können.
    ///
    /// # Crash
    /// Reines Abfragen der Dateilänge ohne Seiteneffekte.
    fn len(&self, path: &Path) -> Result<u64>;

    /// Marks the file at `path` read-only (used to seal rotated WAL segments).
    ///
    /// Default is a no-op, because purely in-memory implementations have no permission bits.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls die Berechtigungen nicht gesetzt werden können.
    ///
    /// # Crash
    /// Ändert nur Metadaten; bei Absturz ist die Datei entweder beschreibbar oder schreibgeschützt.
    fn set_readonly(&self, _path: &Path) -> Result<()> {
        Ok(())
    }

    /// Lists entry names (file and directory names, excluding `.` and `..`) inside directory `path`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound)
    /// falls Pfad kein Verzeichnis ist oder nicht gelesen werden kann.
    ///
    /// # Crash
    /// Reiner Lesezugriff auf Verzeichniseinträge.
    fn list_dir(&self, path: &Path) -> Result<Vec<String>>;

    /// Canonical alias for listing entries in directory `path` (SPEC 3.1).
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) oder [`ContextraError::NotFound`](crate::error::ContextraError::NotFound).
    /// # Crash
    /// Reiner Lesezugriff auf Verzeichniseinträge.
    fn list(&self, path: &Path) -> Result<Vec<String>> {
        self.list_dir(path)
    }

    /// Flushes directory metadata to persistent storage for durable file additions and renames.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io) falls Directory-Sync fehlschlägt.
    ///
    /// # Crash
    /// Schreibt Verzeichnis-Metadaten dauerhaft auf Festplatte; schützt vor Datenverlust bei Stromausfall.
    fn sync_dir(&self, path: &Path) -> Result<()>;

    /// Öffnet eine **versiegelte** (nie mehr veränderte) Datei als rohe Datei zum
    /// Memory-Mapping.
    ///
    /// `Ok(None)` (Default) bedeutet: kein Mapping möglich, Aufrufer lesen über
    /// [`VfsFile::read_at`]. Nur Adapter auf dem echten Dateisystem liefern `Some`.
    ///
    /// # Fehler
    /// Liefert [`ContextraError::Io`](crate::error::ContextraError::Io), wenn die Datei nicht
    /// geöffnet werden kann.
    ///
    /// # Crash
    /// Reiner Lesezugriff ohne persistente Mutation.
    fn open_sealed_source(&self, _path: &Path) -> Result<Option<std::fs::File>> {
        Ok(None)
    }
}
```

**`VfsFile`** — *Abstract file handle providing positional I/O without modifying internal file offsets.* (`src/vfs.rs`)

```rust
pub trait VfsFile : Send + Sync {
/// Reads data from byte offset `offset` into `buf` without moving the file pointer.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei Lesefehlern oder ungültigem Offset.
    ///
    /// # Crash
    /// Reiner positioneller Lesezugriff; verändert keine Dateimetadaten oder persistente Zustände.
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize>;

    /// Reads verified data from storage medium bypassing or dropping the page cache (SPEC D-113).
    ///
    /// In accordance with SPEC D-113:
    /// Returns read bytes and classification `VerifiedVia ∈ {Direct, CacheDropped, Cached}`.
    /// Default implementation reads positionally via `read_at` classified as `VerifiedVia::Cached`.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei I/O-Fehlern oder Leseproblemen.
    ///
    /// # Crash
    /// Reiner Lesezugriff zur Verifikation von Slots oder Medienblöcken.
    fn read_verified(&self, offset: u64, len: usize) -> std::io::Result<(Vec<u8>, VerifiedVia)> {
        let mut buf = vec![0u8; len];
        let n = self.read_at(&mut buf, offset)?;
        buf.truncate(n);
        Ok((buf, VerifiedVia::Cached))
    }

    /// Writes data from `buf` to byte offset `offset` without moving the file pointer.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei Schreibfehlern oder Speicherplatzmangel.
    ///
    /// # Crash
    /// Schreibt Datenblöcke; Persistenz erfordert nachfolgendes `sync_data` oder `sync_all`.
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize>;

    /// Appends bytes at the current end of the file using positional I/O.
    ///
    /// Callers that need a multi-call append transaction must serialize access to this file
    /// handle. The returned byte count may be smaller than `buf.len()` and must be handled
    /// like the result of [`Self::write_at`].
    fn append(&self, buf: &[u8]) -> std::io::Result<usize> {
        let offset = self.len()?;
        self.write_at(buf, offset)
    }

    /// Truncates or extends the underlying file length to `len` bytes.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei Kürzungs- oder Allokationsfehlern.
    ///
    /// # Crash
    /// Modifiziert die Dateigröße; wird erst durch `sync_all` crash-resistent festgeschrieben.
    fn set_len(&self, len: u64) -> std::io::Result<()>;

    /// Queries the current physical file length in bytes.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` falls Dateimetadaten nicht abgefragt werden können.
    ///
    /// # Crash
    /// Reines Abfragen von Dateimetadaten ohne Seiteneffekte.
    fn len(&self) -> std::io::Result<u64>;

    /// Returns `true` if the file length is zero.
    ///
    /// # Fehler
    /// Liefert `std::io::Error` falls die Längenabfrage fehlschlägt.
    ///
    /// # Crash
    /// Reine Längenprüfung ohne Seiteneffekte.
    fn is_empty(&self) -> std::io::Result<bool> {
        Ok(self.len()? == 0)
    }

    /// Flushes data blocks to disk (`fdatasync`).
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei fehlschlagendem Flush. Bei Sync-Fehlern muss das Handle vergiftet werden (DF-03, D-55, T-FSYNC-1).
    ///
    /// # Crash
    /// Garantiert die Haltbarkeit der geschriebenen Datenblöcke bis zum Aufrufzeitpunkt.
    fn sync_data(&self) -> std::io::Result<()>;

    /// Flushes data blocks and metadata to disk (`fsync`).
    ///
    /// # Fehler
    /// Liefert `std::io::Error` bei Synchronisationsfehlern. Scheitert `sync_all`, ist das Handle dauerhaft vergiftet und darf nicht weiterverwendet werden (D-55, I-10).
    ///
    /// # Crash
    /// Bewirkt Haltbarkeit aller Datenblöcke und Inode-Metadaten (z. B. Dateilänge).
    fn sync_all(&self) -> std::io::Result<()>;
}
```

### Öffentliche Datentypen — Structs (41)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AcceptReceipt` | `{ /// Job identifier. pub id: ErasureId, /// `true` if an identical `(id, plan_hash)` job already existed. pub existing: bool, }` | Receipt returned by [`ErasureKernel::accept`]. | `src/erasure.rs` |
| `ApplyInvariantViolation` | `{ /// Betroffene Commit-Sequenz. pub seq: CommitSeq, /// Nullbasierter Index der fehlgeschlagenen Operation im Batch. pub op_index: usize, /// Diagnosegrund. pub… }` | Fehler einer Invariantenverletzung im eigentlich totalen [`CommitApplier::apply_batch`] (`D-90`). | `src/commit_applier.rs` |
| `CommitReceipt` | `{ /// Vergebene Commit-Sequenz. pub seq: CommitSeq, /// Im Aktor vergebene Slots, je [`StagedOp::PutChunk`] in Batch-Reihenfolge. pub slots: Vec<ChunkSlot>, }` | Quittung eines erfolgreichen Commits (ST-03). | `src/commit_applier.rs` |
| `ContextSegment` | `{ /// Unique identifier for the chunk. pub chunk_id: u64, /// Text content of the segment. pub text: &'a str, /// Optional model fingerprint reference. pub model… }` | Representation of a context segment passed to context-aware text generation. | `src/embedding.rs` |
| `DurableBatch` | `{ /// Strikte Commit-Sequenz (`I-WAL-1`). pub commit_seq: CommitSeq, /// Monoton geklemmter Unix-Millisekunden-Zeitstempel des Frames (`D-87`). pub commit_unix_m… }` | Persistierter, vom Aktor validierter Batch für den Applier-Task (`SPEC §6.9`). | `src/commit_applier.rs` |
| `Envelope` | `{ payload: Vec<u8>, }` | Sealed record envelope containing encrypted ciphertext and tag. | `src/seal.rs` |
| `EraseRequest` | `{ /// Unique job identifier. pub id: ErasureId, /// Target specification. pub target: EraseTarget, /// Structured reason without PII. pub reason: ErasureReason,… }` | Request to initiate an erasure job on the kernel. | `src/erasure.rs` |
| `ErasureEvent` | `{ /// Unique identifier of the erasure operation. pub id: ErasureId, /// Kind of target affected. pub target_kind: TargetKind, /// Current phase reached. pub pha… }` | Event published to an [`ErasureObserver`] upon reaching an erasure lifecycle phase (SPEC D-118). | `src/observer.rs` |
| `FrozenCollectionView` | `{ /// Mandant. pub tenant: TenantId, /// Collection-ID. pub col: CatalogColId, /// Aktive Generation. pub gen: GenerationId, /// Nächster Slot in dieser Generati… }` | Eingefrorene Sicht einer einzelnen Collection-Generation für den V4-Flush (`SPEC §6.9`, `D-69`). | `src/commit_applier.rs` |
| `FrozenViews` | `{ /// Eingefrorene Commit-Sequenz. pub seq: CommitSeq, /// Eingefrorene Collection-Sichten für V4-Segmentpersistenz. pub collections: Vec<FrozenCollectionView>, }` | Eingefrorener Sichten-Stand eines verschmolzenen Flushs bei `seq` (`SPEC §6.5`, `V4`). | `src/commit_applier.rs` |
| `GateReceipt` | `{ /// Job identifier. pub id: ErasureId, /// Sequence watermark at which the gate became active. pub gated_seq: Seq, /// Monotonic gate epoch after publication.… }` | Receipt returned by [`ErasureKernel::publish_gate`]. | `src/erasure.rs` |
| `GraphIndexStats` | `{ /// Number of active nodes (Entities). pub num_entities: usize, /// Number of active edges. pub num_edges: usize, /// Total bytes allocated by CSR representati… }` | Statistics for the GraphIndex layer. | `src/graph_index.rs` |
| `GroundingAssessment` | `{ /// Raw or calibrated confidence score in [0.0, 1.0] indicating attribution quality. pub score: f32, /// Indicates whether the grounding score meets the requir… }` | Result of a post-hoc grounding / attribution validation check. | `src/lifecycle.rs` |
| `HistogramSnapshot` | `{ /// Sum of all observed values. pub sum: f64, /// Total count of observations. pub count: u64, /// Minimum observed value (None if empty). pub min: Option<f64>… }` | Snapshot of a recorded histogram metric. | `src/metrics.rs` |
| `HyperEdgeId` | `(tuple/unit)` | — | `src/graph.rs` |
| `InMemoryMetricsSink` | `{ counters: RwLock<BTreeMap<MetricKey, Arc<AtomicU64>>>, gauges: RwLock<BTreeMap<MetricKey, f64>>, histograms: RwLock<BTreeMap<MetricKey, HistogramState>>, }` | Production-ready local thread-safe implementation of [`MetricsSink`]. Stores metrics strictly in-process with no external network exports (privacy-pr… | `src/metrics.rs` |
| `JobView` | `{ /// Job identifier. pub id: ErasureId, /// Current state machine state. pub state: ErasureState, /// Resolved erasure scope. pub scope: Arc<ResolvedScope>, ///… }` | Snapshot view of an open erasure job for recovery and orchestration. | `src/erasure.rs` |
| `KeyScope` | `{ rules: Vec<(KeyPattern, Verdict)>, }` | Canonical rule-based key scope using longest-match-wins semantics (WP-02 §4.2, Index §3.1). - Longest matching pattern wins. - For equal byte length,… | `src/erasure.rs` |
| `LayerError` | `{ /// Retry classification. pub kind: LayerErrorKind, /// Layer that produced the error. pub layer: WitnessLayer, /// Static diagnostic detail (must never contai… }` | Structured error returned by an [`ErasureLayer`] implementation. | `src/erasure.rs` |
| `LayerWitness` | `{ layer: WitnessLayer, scanned: u64, remaining: u64, technique: ScanTechnique, measure_kind: MeasureKind, method: ScanMethod, digest: [u8; 32], measured_at: u64, }` | Verifiziertes Messergebnis eines Storage-Scanners (SPEC §12.7.4). Unter INV-WITNESS-MINT-1 kann ein `LayerWitness` ausschließlich in `ScanSession::fi… | `src/scanner/witness.rs` |
| `MemVfs` | `{ files: RwLock<BTreeMap<PathBuf, Vec<u8>>>, dirs: RwLock<BTreeMap<PathBuf, ()>>, }` | In-memory VFS reference implementation used strictly for contract self-testing. | `src/contract_tests.rs` |
| `MetricKey` | `{ /// Metric identifier (e.g. `lsm_commit_total`). pub name: String, /// Sorted label key-value pairs. pub labels: Vec<(String, String)>, }` | Key identifying a metric by name and sorted key-value labels. | `src/metrics.rs` |
| `MetricSnapshot` | `{ /// Counter metrics (accumulated values). pub counters: BTreeMap<MetricKey, u64>, /// Gauge metrics (last recorded f64 values). pub gauges: BTreeMap<MetricKey,… }` | In-memory snapshot of all metrics collected by [`InMemoryMetricsSink`]. | `src/metrics.rs` |
| `NoopCommitApplier` | `(tuple/unit)` | Standard-No-op-Applier für reine Store-Instanzen ohne angebundene Ring-3-Engine. | `src/commit_applier.rs` |
| `NoopMetricsSink` | `(tuple/unit)` | A no-op implementation of [`MetricsSink`] that silently discards all metrics events. | `src/metrics.rs` |
| `PurgeCx` | `{ /// Identifier of the active erasure job. pub erasure_id: ErasureId, /// Deterministic clock source. pub clock: &'a dyn Clock, /// Cooperative cancellation sig… }` | Execution context passed to layer purgers. | `src/erasure.rs` |
| `PurgeOutcome` | `{ /// Progress snapshot (`cursor == None` indicates layer completion). pub progress: LayerProgress, /// Units durably committed during this invocation. pub units… }` | Result of a resumable layer purge tick. | `src/erasure.rs` |
| `ReportSignature` | `{ /// Signer identifier (u8: 0 = internal, 1 = operator / HSM). pub signer_id: SignerId, /// Base64url-encoded signature string without padding (RFC 4648 §5, SPE… }` | Digital signature over canonical report bytes (SPEC F.10). | `src/report_signer.rs` |
| `ResolvedScope` | `{ /// Unique erasure job identifier. pub id: ErasureId, /// Target kind classification. pub target_kind: TargetKind, /// Canonical key scope rules. pub keys: Key… }` | Fully resolved erasure plan shared across the kernel and all storage layers. | `src/erasure.rs` |
| `RoleBinding` | `{ /// The role assigned to the entity in the hyperedge. pub role: RoleId, /// The bound entity. pub entity: EntityId, }` | Binding of an entity to a specific role within an n-ary hyperedge. | `src/graph.rs` |
| `RoleId` | `(tuple/unit)` | — | `src/graph.rs` |
| `ScanSession` | `{ layer: WitnessLayer, plan_hash: [u8; 32], technique: ScanTechnique, scanned: u64, remaining: u64, control_matches: u64, unit_hashes: Vec<[u8; 32]>, }` | Laufende Scan-Session zur kontrollierten Erzeugung eines `LayerWitness`. | `src/scanner/session.rs` |
| `SealCtx` | `{ /// Epoch sequence or slot identifier. pub epoch: u64, }` | Sealing context containing metadata and epoch tokens for envelope creation. | `src/seal.rs` |
| `SealReceipt` | `{ /// Job identifier. pub id: ErasureId, /// Achieved guarantee level (downgraded if any layer is `NotMeasured`). pub guarantee: Guarantee, /// Documented except… }` | Receipt returned by [`ErasureKernel::seal`]. | `src/erasure.rs` |
| `SeededRng` | `{ state: AtomicU64, }` | A fast, deterministic 64-bit pseudorandom number generator using SplitMix64 with atomic state transitions (`AtomicU64`). Lock-free and thread-safe wi… | `src/rng.rs` |
| `SequentialIdGen` | `{ next: AtomicU64, }` | A thread-safe ID generator that produces monotonically increasing 64-bit IDs. Wraps around safely on integer overflow (`u64::MAX` -> `0`) via atomic… | `src/id_gen.rs` |
| `StorageStats` | `{ /// Number of SSTable segments. pub num_segments: usize, /// Total size of all SSTables in bytes. pub total_size_bytes: u64, /// Total size of memtables in byt… }` | Statistics for the storage engine. | `src/storage.rs` |
| `SystemClock` | `{ start_instant: Instant, }` | Standard production implementation of [`Clock`] backed by [`SystemTime`] and [`Instant`]. | `src/clock.rs` |
| `TextIndexStats` | `{ /// Total number of documents indexed. pub num_documents: usize, /// Total number of tokens across all documents. pub num_tokens: usize, /// Estimated memory u… }` | Statistics for a text index. | `src/text_index.rs` |
| `VectorIndexStats` | `{ /// Number of active (non-deleted) vectors. pub num_vectors: usize, /// Estimated memory usage in bytes. pub memory_usage_bytes: usize, /// Number of HNSW laye… }` | Statistics for a vector index. | `src/vector_index.rs` |
| `VfsOpenOptions` | `{ /// Opens the file with read access. pub read: bool, /// Opens the file with write access. pub write: bool, /// Creates a new file if it does not exist. pub cr… }` | Options configuring how a file is opened via [`Vfs::open`]. | `src/vfs.rs` |

### Öffentliche Datentypen — Enums (23)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `CommitOutcome` | `/// Frame ist durable geschrieben **und** im Applier publiziert (`visible_seq >= seq`). Committed(CommitReceipt), /// Vor Eintritt in den Schreibpuffer abgewiesen — beweisbar nichts geschrieben. Reje…` | Dreiwertiges Ergebnis eines Commits an der Schreibpuffer-Grenze (`D-89`). | `src/commit_applier.rs` |
| `CommitRequest` | `/// Gewöhnlicher Batch-Commit (slot-lose Operationsfolge aus Schritt 1). SubmitBatch { /// Operationen des Commits. ops: Vec<StagedOp>, }, /// Atomare Collection-Anlage im Aktor-Katalog (`D-97` Nr. 1…` | Typisierte Anfrage an den WAL-Writer-Aktor (`SPEC §6.9`, `D-89`, `D-97`). | `src/commit_applier.rs` |
| `DiscardRule` | `/// Version must be retained (e.g. `Open` or `Restricted`). Keep, /// Version is erased within the active scope and may be physically dropped. MayDrop,` | Discard rule for compaction and flush operations. | `src/gate.rs` |
| `DocScope` | `/// Explicit set of document IDs within a collection. Set { /// Tenant ID. tenant: TenantId, /// Collection name without internal prefix. collection: String, /// Sorted set of document IDs. docs: BTr…` | Document-level scope for secondary indices (text, vector, graph). | `src/erasure.rs` |
| `EgressDecision` | `/// Request is permitted to leave without modification. Allow, /// Request is permitted but payload must be redacted or sanitized. Redact(String), /// Request is denied. Deny(String),` | Egress evaluation decision. | `src/policy.rs` |
| `EmbeddingError` | `/// Provider is unreachable or unavailable. #[error("Provider unavailable: {0}")] Unavailable(String), /// Computation failed during embedding generation. #[error("Embedding failed: {0}")] Computatio…` | Error types encountered during embedding operations. | `src/embedding.rs` |
| `GateDecision` | `/// Key or document is open for reading. Open, /// Key or document is temporarily restricted (e.g. pending gate sequence); never discard. Restricted, /// Key or document has been erased. Access must…` | Gate decision for point queries and document lookups. | `src/gate.rs` |
| `GraphMutationError` | `/// Lock acquisition timed out during concurrent mutation. #[error("Lock acquisition timed out: {0}")] LockAcquisitionTimeout(String), /// Duplicate hyperedge ID provided. #[error("Duplicate hyperedg…` | Error variants for graph mutation operations. | `src/graph.rs` |
| `IoClass` | `/// Foreground user queries and writes (highest priority). Interactive, /// Background physical erasure. Erase, /// Background LSM compaction. Compaction,` | I/O scheduling class for budget arbitration. | `src/erasure.rs` |
| `KeyPattern` | `/// Matches any key starting with the given byte prefix. Prefix(Vec<u8>), /// Matches only the exact byte sequence. Exact(Vec<u8>),` | Pattern matching raw storage keys in a [`KeyScope`]. | `src/erasure.rs` |
| `MeasureKind` | `/// Vollständige Prüfung aller aktiven Einheiten/Schlüssel/Slots. Complete, /// Stichprobenartige Inhaltsprüfung (`n` von `total` Einheiten). Sample { /// Geprüfte Stichprobenanzahl. n: u64, /// Gesa…` | Messart eines Löschnachweises je Schicht (`SPEC §5.3`, `D-102`). | `src/scanner/layer.rs` |
| `ObservedPhase` | `/// Read-gate is established; all future reads will see target as erased. Gated, /// Physical purge and verification complete. Completed, /// Access restriction policy is activated (D-116). Restricte…` | Observed lifecycle phase of an erasure operation (SPEC D-118). | `src/observer.rs` |
| `ObserverError` | `/// Delivery failed due to transient network or backend error. #[error("transient delivery failure: {0}")] Transient(String), /// Delivery rejected permanently by the receiver. #[error("permanent del…` | Error returned by an [`ErasureObserver`] during notification delivery (SPEC D-118). | `src/observer.rs` |
| `PressureHint` | `/// Normal load. Normal, /// Elevated load; background work should throttle. Elevated, /// Critical load; `Erase` and `Compaction` pause while `Interactive` continues. Critical,` | System I/O pressure signal for cooperative throttling. | `src/erasure.rs` |
| `RangeGate` | `/// Entire prefix range is open for reading. EntirelyOpen, /// Prefix range contains both open and blocked keys; per-key checks required. Partial, /// Entire prefix range is blocked; scan can short-c…` | Gate decision for a prefix or range scan. | `src/gate.rs` |
| `ScanTechnique` | `/// Direkter struktureller Scan. Structural, /// Scan über entschlüsselte Ansicht. DecryptedView, /// Index-Introspektion. IndexIntrospection, /// Nadel-Scan (Needle Scan). NeedleScan, /// Schicht wu…` | Angewandte Methode/Technik während der Verifikation. | `src/scanner/layer.rs` |
| `SignerError` | `/// Signing key unavailable or corrupted. #[error("signing key unavailable: {0}")] KeyUnavailable(String), /// Hardware security module or external signature provider error. #[error("external signer…` | Error class for report signing operations (SPEC D-130, 7.5). | `src/report_signer.rs` |
| `StagedOp` | `/// Einfügen eines neuen Chunks samt optionalem Vektor; `ChunkSlot` vergibt erst Schritt 2. PutChunk { /// Mandant. tenant: TenantId, /// Collection. col: CatalogColId, /// Kanonisch kodierter Chunk-…` | Slot-lose vorbereitete Operation aus Schritt 1 (außerhalb des Aktors, `I-2`). | `src/commit_applier.rs` |
| `VectorDeleteMode` | `/// Synchronous graph repair during vector deletion. SynchronousRepair, /// Asynchronous background graph repair during vector deletion. BackgroundRepair,` | Vector deletion mode for vector index maintenance (§15). | `src/vector_index.rs` |
| `Verdict` | `/// Keys matching this pattern are included in the erasure scope. In, /// Keys matching this pattern are excluded from the erasure scope. Out,` | Scope inclusion verdict for a [`KeyPattern`]. | `src/erasure.rs` |
| `VerifiedVia` | `/// Read bypassed page cache via Direct I/O (`O_DIRECT` or `F_NOCACHE`). Direct, /// Read performed after page cache eviction hint (`posix_fadvise(POSIX_FADV_DONTNEED)`). CacheDropped, /// Read perfo…` | Method via which medium verification was performed (SPEC D-113). | `src/vfs.rs` |
| `WalOp` | `/// Kanonisch kodierter Chunk-Datensatz `t:{tenant}:c:{col}:r:{slot_be32}`. PutRecord { /// Mandanten-ID. tenant: TenantId, /// Dichte Collection-ID. col: CatalogColId, /// Generation der Collection,…` | Einzelne Operation innerhalb eines `MFW5`-Batch-Frames (`SPEC §6.3`, `I-15`). | `src/commit_applier.rs` |
| `WitnessLayer` | `/// LSM Memtable LsmMemtable, /// SsTable Dateien über alle Level SsTableAllLevels, /// HNSW Vektorgraph-Index HnswIndex, /// Write-Ahead-Log Segmente WalAllSegments, /// Compressed Sparse Row Graph…` | Identifikator für die physische Storage-Schicht. | `src/scanner/layer.rs` |

### Typ-Aliase (4)

| Alias | Definition | Beschreibung |
|---|---|---|
| `BoxFuture` | `type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>` | Type alias for a pinned, heap-allocated `Future` that is `Send` and dyn-compatible. |
| `BoxStream` | `type BoxStream<'a, T> = Pin<Box<dyn futures_util::stream::Stream<Item = T> + Send + 'a>>` | Type alias for a pinned, heap-allocated `Stream` that is `Send` and dyn-compatible. |
| `KvPair` | `type KvPair= (Bytes, Bytes)` | Schlüssel-Wert-Paar der Scan- und Batch-Schnittstellen (`WP-R2`): referenzgezählte Ausschnitte, damit Engines ohne Kopie liefern können. |
| `SignerId` | `type SignerId= u8` | Signer ID per SPEC F.10 (0 = internal/derived K_sign, 1 = operator signer). |

### Konstanten (5)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `LAYER_CHECKPOINTS` | `&str` | Wire-Name der Checkpoint-Schicht (Erasure A-3). Journal-Format unverändert. |
| `LAYER_TEXT` | `&str` | Wire-Name der Text-Index-Schicht (Erasure A-3). Entspricht dem bisherigen `Custom("TextIndex")`. |
| `MAX_BYTES` | `usize` | Maximum total pattern byte length permitted in a single [`KeyScope`] (1 MiB). |
| `MAX_RULES` | `usize` | Maximum number of rules permitted in a single [`KeyScope`]. |
| `MAX_SCAN_MERGE_ACCUMULATOR` | `usize` | Harte Obergrenze für die Anzahl distinkter Keys, die eine StorageEngine- Implementierung während eines einzelnen scan()/scan_prefix_bounded()-Aufrufs… |

### Öffentliche Funktionen (65)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn new() -> Self` | Creates a new [`SystemClock`] using the current [`Instant`] as the monotonic baseline. | `src/clock.rs` |
| `pub fn into_result(self) -> Result<CommitSeq>` | Wandelt ein [`CommitOutcome`] für Alt-Schnittstellen in `Result<CommitSeq>` um. | `src/commit_applier.rs` |
| `pub fn assert_checkpoint_contract<T: Checkpoint>(t: &T, tx: TxId, state: &WorkflowState)` | Verifies that [`Checkpoint`] methods can be invoked in generic contexts. | `src/conformance.rs` |
| `pub async fn assert_checkpoint_coordinator_contract<T: CheckpointCoordinator>( t: &T, tx: TxId, metadata: serde_json::Value, )` | Verifies that [`CheckpointCoordinator`] methods can be invoked in generic contexts. | `src/conformance.rs` |
| `pub fn assert_egress_policy_contract<T: crate::policy::EgressPolicy>( t: &T, ctx: &RequestContext, payload: &str, )` | Verifies dynamic object-safety and evaluation conformance of [`crate::policy::EgressPolicy`]. | `src/conformance.rs` |
| `pub fn assert_embedding_contract< T: EmbeddingProvider + LlmTextGeneratorStreaming + TextEmbeddingEngine + LlmTextGenerator + TextGenerator, >( t: &T, tenant: TenantId, seg: &[ContextSegment], )` | Verifies that [`EmbeddingProvider`], [`LlmTextGeneratorStreaming`], [`LlmTextGenerator`], and [`TextGenerator`] can be invoked. | `src/conformance.rs` |
| `pub fn assert_erasure_contract< E: crate::erasure::ErasureLayer, K: crate::erasure::ErasureKernel, >( e: &E, k: &K, scope: &crate::erasure::ResolvedScope, cx: &crate::erasure::PurgeCx<'_>, req: &crate::erasure::EraseRequest, id: crate::ErasureId, )` | Verifies that [`crate::erasure::ErasureLayer`] and [`crate::erasure::ErasureKernel`] methods can be invoked. | `src/conformance.rs` |
| `pub fn assert_graph_index_contract<T: GraphIndex + CommunityResolver>( t: &T, tx: TxId, e1: EntityId, e2: EntityId, )` | Verifies that [`GraphIndex`] and [`CommunityResolver`] methods can be invoked. | `src/conformance.rs` |
| `pub fn assert_lifecycle_contract< T: GroundingValidator + ResponseGroundingValidator + ContextPreparer, >( t: &T, chunks: &[ContextChunk], assessment: &GroundingAssessment, budget: &TokenBudget, )` | Verifies that [`GroundingValidator`], [`ResponseGroundingValidator`], and [`ContextPreparer`] can be invoked. | `src/conformance.rs` |
| `pub fn assert_observability_contract<T: DriftStatusProvider>(t: &T)` | Verifies that [`DriftStatusProvider`] methods can be invoked. | `src/conformance.rs` |
| `pub fn assert_read_gate_contract<G: crate::gate::ReadGate>( g: &G, raw_key: &[u8], seq: crate::Seq, tenant: TenantId, doc: DocId, )` | Verifies that [`crate::gate::ReadGate`] methods can be invoked in generic contexts. | `src/conformance.rs` |
| `pub fn assert_reranker_contract<T: Reranker>(t: &T, results: &[RerankResult])` | Verifies that [`Reranker`] methods can be invoked. | `src/conformance.rs` |
| `pub fn assert_seal_contract<S: crate::seal::RecordSealer>( s: &S, ctx: &crate::seal::SealCtx, key: &[u8], scope: &crate::erasure::KeyScope, )` | Verifies that [`crate::seal::RecordSealer`] methods can be invoked under `stage2`. | `src/conformance.rs` |
| `pub fn assert_storage_engine_contract<T: StorageEngine>( t: &T, key: &[u8], val: &[u8], tx: TxId, )` | Verifies that [`StorageEngine`] methods can be invoked. | `src/conformance.rs` |
| `pub fn assert_text_index_contract<T: TextIndex + SegmentSynthesizer>(t: &T)` | Verifies that [`SegmentSynthesizer`] methods can be invoked. | `src/conformance.rs` |
| `pub async fn assert_vector_index_contract<T: VectorIndex + HybridSearchProvider>( t: &T, doc: DocId, )` | Verifies that [`VectorIndex`] and [`HybridSearchProvider`] methods can be invoked. | `src/conformance.rs` |
| `pub fn assert_vfs_file_contract<F: crate::vfs::VfsFile>(f: &F, buf: &mut [u8])` | Verifies that [`crate::vfs::VfsFile`] methods can be invoked in generic contexts. | `src/conformance.rs` |
| `pub fn assert_visitor_methods()` | Internal visitor conformance verification for KV deserialization. | `src/conformance.rs` |
| `pub fn new() -> Self` | Creates a new [`MemVfs`]. | `src/contract_tests.rs` |
| `pub fn verify_clock_contract<C: Clock>(clock: &C)` | Contract test helper verifying [`Clock`] trait implementation compliance. Checks monotonic non-decreasing behavior and valid wall-clock epo… | `src/contract_tests.rs` |
| `pub fn verify_layer_scanner_contract<L: LayerScanner>(scanner: &L, clock: &dyn Clock)` | Contract test helper verifying [`LayerScanner`] trait implementation compliance. Verifies positive control, scanned unit registration, and… | `src/contract_tests.rs` |
| `pub fn verify_metrics_sink_contract<M: MetricsSink>(sink: &M)` | Contract test helper verifying [`MetricsSink`] trait implementation compliance. | `src/contract_tests.rs` |
| `pub fn verify_rng_contract<R: Rng>(rng: &mut R)` | Contract test helper verifying [`Rng`] trait implementation compliance. Checks non-zero outputs, correct buffer filling, and reproducible s… | `src/contract_tests.rs` |
| `pub async fn verify_storage_engine_contract<S: StorageEngine>(storage: &S)` | Contract test helper verifying [`StorageEngine`] trait implementation compliance. Verifies put/get, isolation, prefix scanning, delete, and… | `src/contract_tests.rs` |
| `pub async fn verify_text_index_contract<T: TextIndex>(index: &T)` | Contract test helper verifying [`TextIndex`] trait implementation compliance. Verifies text insertion, search, delete, len, and commit. | `src/contract_tests.rs` |
| `pub async fn verify_vector_index_contract<V: VectorIndex>(index: &V)` | Contract test helper verifying [`VectorIndex`] trait implementation compliance. Verifies insertion, search, delete, len, and transaction li… | `src/contract_tests.rs` |
| `pub fn verify_vfs_contract<V: Vfs>(vfs: &V, base_dir: &Path)` | Contract test helper verifying [`Vfs`] trait implementation compliance. Verifies atomic replacement, read roundtrips, directory creation, f… | `src/contract_tests.rs` |
| `pub fn new(chunk_id: u64, text: &'a str) -> Self` | Creates a new `ContextSegment` with default optional metadata set to `None`. | `src/embedding.rs` |
| `pub fn with_fingerprint(mut self, fingerprint: &'a ModelFingerprint) -> Self` | Builder method to set the model fingerprint. | `src/embedding.rs` |
| `pub fn with_rope_offset(mut self, offset: usize) -> Self` | Builder method to set the RoPE offset. | `src/embedding.rs` |
| `pub fn bytes(&self) -> &[u8]` | Returns the underlying pattern bytes. | `src/erasure.rs` |
| `pub fn compute_plan_hash( target: &EraseTarget, keys: &KeyScope, docs: &[DocScope], unprovenanced: u64, ) -> [u8` | Computes the canonical BLAKE3 `plan_hash` for an erasure plan (WP-02 §5). Format: `BLAKE3(b"ctx-erase-plan-v1" || target.canonical_bytes()… | `src/erasure.rs` |
| `pub fn contains(&self, raw_key: &[u8]) -> bool` | Evaluates whether `raw_key` belongs to this scope. | `src/erasure.rs` |
| `pub fn could_overlap_range(&self, min: &[u8], max: &[u8]) -> bool` | Conservative range overlap test for SSTable `[min, max]` key envelopes. False positives are permitted; false negatives are forbidden. | `src/erasure.rs` |
| `pub fn matches(&self, raw_key: &[u8]) -> bool` | Returns `true` if `raw_key` matches this pattern. | `src/erasure.rs` |
| `pub fn new(mut rules: Vec<(KeyPattern, Verdict)>) -> Result<Self, ErasureError>` | Constructs a validated, canonically sorted and deduplicated [`KeyScope`]. # Fehler Liefert [`ErasureError::InvalidTarget`], wenn die Regela… | `src/erasure.rs` |
| `pub fn new( id: ErasureId, target_kind: TargetKind, target: &EraseTarget, keys: KeyScope, mut docs: Vec<DocScope>, unprovenanced: u64, ) -> Self` | Creates a [`ResolvedScope`] and computes its canonical [`Self::plan_hash`]. | `src/erasure.rs` |
| `pub fn rules(&self) -> &[(KeyPattern, Verdict)]` | Returns the canonically sorted rules slice. | `src/erasure.rs` |
| `pub fn with_expected_layers(mut self, expected_layers: Vec<WitnessLayer>) -> Self` | Attaches expected layers participating in this erasure scope. | `src/erasure.rs` |
| `pub fn new(role: RoleId, entity: EntityId) -> Self` | Creates a new `RoleBinding`. | `src/graph.rs` |
| `pub fn new(start: u64) -> Self` | Creates a new [`SequentialIdGen`] starting at `start`. | `src/id_gen.rs` |
| `pub fn new(name: impl Into<String>, labels: &[(&str, &str)]) -> Self` | Creates a new normalized [`MetricKey`]. | `src/metrics.rs` |
| `pub fn new() -> Self` | Creates a new empty [`InMemoryMetricsSink`]. | `src/metrics.rs` |
| `pub fn snapshot(&self) -> MetricSnapshot` | Captures a point-in-time [`MetricSnapshot`] of all recorded counters, gauges, and histograms. | `src/metrics.rs` |
| `pub fn from_entropy() -> Self` | Creates a new [`SeededRng`] seeded from process/runtime entropy. # Non-Cryptographic Usage This entropy source uses [`std::collections::has… | `src/rng.rs` |
| `pub fn new(seed: u64) -> Self` | Creates a new [`SeededRng`] initialized with the given seed. | `src/rng.rs` |
| `pub fn as_str(&self) -> &str` | Gibt den String-Namen der Schicht zurück. | `src/scanner/layer.rs` |
| `pub fn checkpoints() -> Self` | Checkpoint-Schicht (`LAYER_CHECKPOINTS`). | `src/scanner/layer.rs` |
| `pub fn text() -> Self` | Text-Index-Schicht (`LAYER_TEXT`). | `src/scanner/layer.rs` |
| `pub fn record_control_match(&mut self)` | Registriert eine bestandene Positivkontrolle (Control Match). | `src/scanner/session.rs` |
| `pub fn record_unit(&mut self, unit_hash: [u8; 32], is_live_residual: bool)` | Registriert eine gescannte Einheit. | `src/scanner/session.rs` |
| `pub fn digest(&self) -> &[u8` | Gibt den BLAKE3-Digest der Messung zurück. | `src/scanner/witness.rs` |
| `pub fn layer(&self) -> &str` | Gibt die gescannte Storage-Schicht als &str zurück. | `src/scanner/witness.rs` |
| `pub fn measure_kind(&self) -> MeasureKind` | Gibt die Messart nach `D-102` zurück. | `src/scanner/witness.rs` |
| `pub fn measured_at(&self) -> u64` | Gibt den Zeitstempel der Messung (Unix Nanos) zurück. | `src/scanner/witness.rs` |
| `pub fn method(&self) -> &ScanMethod` | Gibt die ScanMethod-Entsprechung zurück. | `src/scanner/witness.rs` |
| `pub fn mint_witness_for_testkit( layer: WitnessLayer, scanned: u64, remaining: u64, technique: ScanTechnique, digest: [u8; 32], measured_at: u64, ) -> LayerWitness` | Hilfsfunktion zur Witness-Erzeugung ausschließlich für Testzwecke (`testkit`-Feature). | `src/scanner/witness.rs` |
| `pub fn remaining(&self) -> u64` | Gibt die Anzahl der verbleibenden Lebendeinträge zurück. | `src/scanner/witness.rs` |
| `pub fn scanned(&self) -> u64` | Gibt die Anzahl der während der Verifikation gescannten Einheiten zurück. | `src/scanner/witness.rs` |
| `pub fn technique(&self) -> &ScanTechnique` | Gibt die angewandte Scantechnik zurück. | `src/scanner/witness.rs` |
| `pub fn witness_layer(&self) -> &WitnessLayer` | Gibt die gescannte Storage-Schicht als &WitnessLayer zurück. | `src/scanner/witness.rs` |
| `pub fn new(payload: Vec<u8>) -> Self` | Creates a new envelope. | `src/seal.rs` |
| `pub fn payload(&self) -> &[u8]` | Returns payload bytes. | `src/seal.rs` |
| `pub fn read_only() -> Self` | Creates options configured for read-only access. | `src/vfs.rs` |
| `pub fn write_create() -> Self` | Creates options configured for write-only access, creating the file if missing. | `src/vfs.rs` |


---

## `contextra-sys`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | Fertig |
| **Zweck** | System-Abstraktionen für mmap, mlock und Win32-ACLs (Unsafe-Insel). |
| **Unsafe-Code** | Ja (deklarierte Unsafe-Insel) |
| **Interne Abhängigkeiten** | — |
| **Externe Abhängigkeiten (Auswahl)** | `memmap2`, `thiserror`, `tracing` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod acl_win32;
pub mod dirlock;
pub mod durability;
pub mod durable;
pub mod error;
pub mod fsclass;
pub mod memory;
pub mod mmap;
pub mod posix;
pub mod fsmeta { .. }
pub mod map { .. }
pub use crate::acl_win32::{set_restrictive_file_acl, verify_file_acl_owner_only};
pub use crate::mmap::{mmap_readonly, SealedFile, SealedMap, SealedReadOnly, Unsealed};
pub use acl_win32::{set_restrictive_file_acl, verify_file_acl_owner_only};
pub use dirlock::{DirLock, DIR_LOCK_FILE};
pub use durability::{ atomic_rename_durable, durable_flush_dir, durable_flush_file, sync_dir, write_all_durable, write_atomic, DirSyncStatus, DurableFile, };
pub use error::{Error, Result};
pub use fsclass::{classify_filesystem, SysFsClass};
pub use memory::physical_memory_bytes;
pub use mmap::{mmap_readonly, SealedFile, SealedMap, SealedReadOnly, Unsealed};
pub use posix::{available_space, ensure_fd_limit, reopen_and_dup2, set_fd_limit};
```

### Schnittstellen — Public Traits (1)

**`FsOps`** — *Dateisystem-Naht für Fehlerinjektion (Crash-/Fault-Harness, WP-8).* (`src/durable.rs`)

```rust
pub trait FsOps {
/// Legt die Temp-Datei exklusiv an.
    fn create_new(&self, path: &Path) -> io::Result<File>;
    /// Hook vor jedem Schreibzugriff.
    fn before_write(&self) -> io::Result<()>;
    /// `fsync` einer Datei.
    fn sync_file(&self, file: &File) -> io::Result<()>;
    /// `rename`.
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    /// Öffnet ein Verzeichnis für den Sync.
    fn open_dir(&self, dir: &Path) -> io::Result<File>;
    /// `fsync` eines Verzeichnisses.
    fn sync_dir(&self, dir: &File) -> io::Result<()>;
    /// Entfernt eine Datei.
    fn remove_file(&self, path: &Path) -> io::Result<()>;
}
```

### Öffentliche Datentypen — Structs (11)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AtomicFileWriter` | `{ fs: F, tmp: PathBuf, dest: PathBuf, file: Option<File>, bytes: u64, committed: bool, }` | Schreibt eine Datei atomar: Temp-Datei → fsync → rename → fsync(dir). Ohne `commit` wird die Temp-Datei beim Drop entfernt (Best Effort). | `src/durable.rs` |
| `CommitReceipt` | `{ /// Ziel der Veröffentlichung. pub dest: PathBuf, /// Geschriebene Bytes. pub bytes: u64, }` | Quittung eines erfolgreichen Commits. | `src/durable.rs` |
| `DirLock` | `{ _file: File, }` | Exklusive Sperre auf einer Datei, die beim `Drop` bewusst liegen bleibt. Ein Unlink beim Freigeben öffnete eine Race: A löscht die Datei, B hält die… | `src/dirlock.rs` |
| `DurabilityState` | `{ poisoned: AtomicBool, }` | Durability-Zustand eines Index. Nach einem Sync-Fehler `poisoned` bis zum Neuladen. | `src/durable.rs` |
| `DurableError` | `{ /// Fehlgeschlagener Schritt. pub step: DurableStep, /// Zugrunde liegender I/O-Fehler. pub source: io::Error, }` | Fehler der Durable-Write-Sequenz mit Schrittangabe. | `src/durable.rs` |
| `DurableFile` | `{ file: File, poisoned: bool, }` | Ein sicherer RAII-Wrapper um [`std::fs::File`], der die Invariante **INV-SYS-FSYNC-1** erzwingt: Sobald ein `fsync`/`fdatasync` oder Flush-Aufruf feh… | `src/durability.rs` |
| `RealFs` | `(tuple/unit)` | Echte Dateisystem-Operationen. | `src/durable.rs` |
| `SealedFile` | `{ file: File, expected_len: u64, _marker: std::marker::PhantomData<State>, }` | Ein typisierter Dateiwächter, der den Versiegelungszustand einer Datei zur Compilezeit und Laufzeit abbildet. | `src/mmap.rs` |
| `SealedMap` | `{ inner: memmap2::Mmap, }` | Sichere Nur-Lese-Speicherabbildung für versiegelte, unveränderliche Dateien (INV-IO-1). | `src/mmap.rs` |
| `SealedReadOnly` | `(tuple/unit)` | Typzustands-Marker: Zeigt an, dass eine Datei vollständig versiegelt, unveränderlich und prüfsummenverifiziert ist (gemäß INV-IO-1 und INV-ENCRYPT-RE… | `src/mmap.rs` |
| `Unsealed` | `(tuple/unit)` | Typzustands-Marker: Zeigt an, dass eine Datei noch unversiegelt oder potenziell veränderlich ist. | `src/mmap.rs` |

### Öffentliche Datentypen — Enums (4)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `DirSyncStatus` | `/// Verzeichnis-Metadaten wurden physisch synchronisiert. Synced, /// Die Plattform unterstützt kein Verzeichnis-`fsync` (Windows + `MoveFileExW`). UnsupportedOnPlatform,` | Ergebnis eines plattformbewussten Verzeichnis-Syncs (`R-4`, `D-84`). | `src/durability.rs` |
| `DurableStep` | `/// Anlegen der Temp-Datei. Create, /// Schreiben in die Temp-Datei. Write, /// `fsync` der Temp-Datei. SyncFile, /// Atomares `rename` auf das Ziel. Rename, /// Öffnen des Elternverzeichnisses. DirO…` | Schritt der Durable-Write-Sequenz, in dem ein Fehler auftrat. | `src/durable.rs` |
| `Error` | `/// Eine physische Synchronisation (`fsync`/`fdatasync`/`FlushFileBuffers`) ist fehlgeschlagen. /// Nach diesem Fehler ist das betroffene Handle unwiderruflich vergiftet (INV-SYS-FSYNC-1). #[error("d…` | Typisierter Systemfehler für Low-Level-OS-Operationen. | `src/error.rs` |
| `SysFsClass` | `/// Lokales Dateisystem ohne CoW-Besonderheit (`ext4`, `xfs`, `ntfs`, `tmpfs`). Local, /// Lokales Copy-on-Write-Dateisystem (`btrfs`, `zfs`, `apfs`, `refs`). CowWithHint, /// Netzwerkdateisystem (SM…` | Rohe Dateisystem-Klasse von `contextra-sys` ohne Abhängigkeit zu `contextra-types`. | `src/fsclass.rs` |

### Typ-Aliase (1)

| Alias | Definition | Beschreibung |
|---|---|---|
| `Result` | `type Result<T> = std::result::Result<T, Error>` | Spezifischer Result-Typ für `contextra-sys`. |

### Konstanten (1)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `DIR_LOCK_FILE` | `&str` | Name der Sperrdatei im Datenverzeichnis. |

### Öffentliche Funktionen (59)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn set_restrictive_file_acl(path: &Path) -> std::io::Result<()>` | Beschränkt die Zugriffsrechte der angegebenen Datei unter Unix auf den Besitzer (`0600` / `-rw-------`). # Ablauf 1. Konvertiert den oktale… | `src/acl_win32.rs` |
| `pub fn set_restrictive_file_acl(path: &Path) -> std::io::Result<()>` | Beschränkt unter Windows die Zugriffsrechte der angegebenen Datei auf den Prozessbesitzer mittels Win32-DACL. # Ablauf 1. Ruft die Besitzer… | `src/acl_win32.rs` |
| `pub fn set_restrictive_file_acl(path: &Path) -> std::io::Result<()>` | Best-Effort-Fallback für Zielarchitekturen, die weder Unix noch Windows sind (No-Op). | `src/acl_win32.rs` |
| `pub fn verify_file_acl_owner_only(path: &Path) -> std::io::Result<()>` | Verifiziert unter Unix, dass eine Datei strikt auf den Besitzer beschränkt ist (`0600`) und dem aktuellen Prozess gehört. # Ablauf 1. Liest… | `src/acl_win32.rs` |
| `pub fn verify_file_acl_owner_only(path: &Path) -> std::io::Result<()>` | Verifiziert unter Windows, dass die Datei über eine geschützte DACL verfügt, die ausschließlich dem aktuellen Prozessbesitzer Zugriff gewäh… | `src/acl_win32.rs` |
| `pub fn verify_file_acl_owner_only(path: &Path) -> std::io::Result<()>` | Best-Effort-Fallback für Zielarchitekturen, die weder Unix noch Windows sind (No-Op). | `src/acl_win32.rs` |
| `pub fn try_acquire(dir: &Path) -> Result<Self>` | Sperrt `dir/.dirlock` mit genau einem Versuch. # Errors Siehe [`DirLock::try_acquire_file`]. | `src/dirlock.rs` |
| `pub fn try_acquire_file(path: PathBuf) -> Result<Self>` | Sperrt die Datei `path` mit genau einem Versuch und legt sie bei Bedarf an. # Errors [`Error::AlreadyLocked`], wenn ein anderer Halter die… | `src/dirlock.rs` |
| `pub fn atomic_rename_durable(src: &Path, dst: &Path) -> IoResult<()>` | Benennt `src` atomar nach `dst` um (`MoveFileExW` mit `WRITE_THROUGH` unter Windows, `D-84`). | `src/durability.rs` |
| `pub fn durable_flush_dir(path: &Path) -> IoResult<()>` | Flasht den Verzeichniseintrag (übergeordnetes Verzeichnis) einer neu erstellten oder umbenannten Datei. | `src/durability.rs` |
| `pub fn durable_flush_file(file: &File, metadata_changed: bool) -> IoResult<()>` | Flasht Dateiinhalt und optional Metadaten auf den physischen Datenträger gemäß den Garantien der Zielplattform. | `src/durability.rs` |
| `pub fn get_ref(&self) -> Result<&File>` | Gibt eine Referenz auf die innere [`File`] zurück, sofern das Handle nicht vergiftet ist. | `src/durability.rs` |
| `pub fn is_poisoned(&self) -> bool` | Gibt `true` zurück, wenn das Datei-Handle infolge eines früheren Flush-Fehlers vergiftet ist. | `src/durability.rs` |
| `pub fn new(file: File) -> Self` | Kapselt eine geöffnete [`File`] in einem gesunden, unvergifteten Zustand. | `src/durability.rs` |
| `pub fn set_fail_fsync(fail: bool, errno: i32)` | — | `src/durability.rs` |
| `pub fn should_fail_fsync() -> Option<i32>` | — | `src/durability.rs` |
| `pub fn sync_all(&mut self) -> Result<()>` | Flasht Dateiinhalt und Metadaten auf das physische Speichermedium. | `src/durability.rs` |
| `pub fn sync_data(&mut self) -> Result<()>` | Flasht den Dateiinhalt (ohne Metadaten, z. B. via `fdatasync` unter Linux). | `src/durability.rs` |
| `pub fn sync_dir(path: &Path) -> IoResult<DirSyncStatus>` | Synchronisiert ein Verzeichnis und unterscheidet `Synced` vs. `UnsupportedOnPlatform` (`D-84`). Ein echter I/O-Fehler (`Err`) bedeutet echt… | `src/durability.rs` |
| `pub fn write_all(&mut self, buf: &[u8]) -> Result<()>` | Schreibt Daten dauerhaft in die Datei. Schlägt sofort fehl, wenn das Handle vergiftet ist. | `src/durability.rs` |
| `pub fn write_all_durable(file: &mut File, mut buf: &[u8]) -> IoResult<()>` | Schreibt die gesamten Bytes aus `buf` zuverlässig in `file`, unter robuster Behandlung partieller Schreibvorgänge und Signal-Unterbrechunge… | `src/durability.rs` |
| `pub fn write_atomic(target: &Path, data: &[u8]) -> IoResult<DirSyncStatus>` | Schreibt `data` atomar nach `target` über `.{ziel}.{pid}.{counter}.tmp`, `sync_all`, Rename und [`sync_dir`] (`I-20`, `R-4`). | `src/durability.rs` |
| `pub fn clear(&self)` | Zurücksetzen nach erfolgreichem Neuladen. | `src/durable.rs` |
| `pub fn commit(mut self) -> Result<CommitReceipt, DurableError>` | `fsync(file) -> rename -> fsync(dir)`; jeder Fehler wird propagiert. | `src/durable.rs` |
| `pub fn create(dest: &Path) -> Result<Self, DurableError>` | Legt den Writer auf dem echten Dateisystem an. | `src/durable.rs` |
| `pub fn create_with(fs: F, dest: &Path) -> Result<Self, DurableError>` | Legt den Writer mit austauschbarer Dateisystem-Naht an (`create_new`). | `src/durable.rs` |
| `pub fn is_poisoned(&self) -> bool` | `true`, wenn Saves verweigert werden. | `src/durable.rs` |
| `pub fn observe(&self, e: &DurableError)` | Markiert den Zustand als vergiftet, wenn der Schritt dies verlangt. | `src/durable.rs` |
| `pub fn poisons(self) -> bool` | `true`, wenn nach einem Fehler in diesem Schritt der Persistenzzustand ungewiss ist (Retry unsicher) und der Index auf poisoned gesetzt wer… | `src/durable.rs` |
| `pub fn publish(tmp: &Path, dest: &Path) -> Result<(), DurableError>` | [`publish_with`] auf dem echten Dateisystem. | `src/durable.rs` |
| `pub fn publish_with<F: FsOps>(fs: &F, tmp: &Path, dest: &Path) -> Result<(), DurableError>` | Veröffentlicht eine bereits vollständig geschriebene und synchronisierte Temp-Datei: `rename -> fsync(dir)`. Bei Rename-Fehler wird die Tem… | `src/durable.rs` |
| `pub fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64>` | Positioniert die Temp-Datei neu (Header-Backpatch). | `src/durable.rs` |
| `pub fn sweep_stale_tmp(dir: &Path, stem: &str) -> io::Result<usize>` | Entfernt verwaiste Temp-Dateien (`.{stem}*.tmp`) nach einem Crash. Gibt die Anzahl zurück. | `src/durable.rs` |
| `pub fn sync_and_publish(tmp: &Path, dest: &Path) -> Result<(), DurableError>` | Synchronisiert `tmp` (fsync) und veröffentlicht sie anschließend. | `src/durable.rs` |
| `pub fn sync_file(file: &File) -> io::Result<()>` | `fsync` einer Datei; einziger erlaubter Einstieg für Appends (WAL) außerhalb des Writers. | `src/durable.rs` |
| `pub fn tmp_path(&self) -> &Path` | Pfad der Temp-Datei (für Diagnose und Tests). | `src/durable.rs` |
| `pub fn unique_tmp_path(dest: &Path) -> PathBuf` | Erzeugt einen prozess-, thread- und aufrufeindeutigen Temp-Pfad neben `dest`: `.{name}.{pid}.{seq}.{rand}.tmp`. | `src/durable.rs` |
| `pub fn unlink_durable(path: &Path) -> Result<(), DurableError>` | [`unlink_with`] auf dem echten Dateisystem. | `src/durable.rs` |
| `pub fn unlink_with<F: FsOps>(fs: &F, path: &Path) -> Result<(), DurableError>` | Entfernt `path` durable: `unlink -> fsync(dir)`. Jeder Fehler wird propagiert (INV-VEC-FSYNC-1); der Aufrufer vergiftet seinen `DurabilityS… | `src/durable.rs` |
| `pub fn write_atomic_bytes(dest: &Path, data: &[u8]) -> Result<CommitReceipt, DurableError>` | Schreibt `data` atomar nach `dest` (Wrapper um [`AtomicFileWriter`]). | `src/durable.rs` |
| `pub fn classify_filesystem(path: &Path) -> SysFsClass` | Klassifiziert den Speicherpfad gemäß `SPEC §9.3`. | `src/fsclass.rs` |
| `pub fn physical_memory_bytes() -> Option<u64>` | Liefert den physischen Arbeitsspeicher in Bytes oder `None`, wenn das Betriebssystem keine Auskunft gibt. | `src/memory.rs` |
| `pub fn advise_random(&self) -> io::Result<()>` | Hinweis an den Kernel: wahlfreie Zugriffe (kein Readahead). Auf Nicht-Unix wirkungslos. | `src/mmap.rs` |
| `pub fn advise_will_need(&self) -> io::Result<()>` | Hinweis an den Kernel: die ganze Abbildung wird gleich gelesen (Scan, Compaction). Auf Nicht-Unix wirkungslos. | `src/mmap.rs` |
| `pub fn as_file(&self) -> &File` | Gibt eine Referenz auf die zugrundeliegende [`File`] zurück. | `src/mmap.rs` |
| `pub fn as_slice(&self) -> &[u8]` | Gibt den gesamten Speicherinhalt als Byte-Slice zurück. | `src/mmap.rs` |
| `pub fn get_subslice(&self, offset: usize, len: usize) -> Result<&[u8]>` | Liest einen Teilbereich der Speicherabbildung mit sicherer Grenzenprüfung. | `src/mmap.rs` |
| `pub fn is_empty(&self) -> bool` | Prüft, ob die Speicherabbildung leer ist (0 Bytes). | `src/mmap.rs` |
| `pub fn len(&self) -> usize` | Gibt die Länge der Speicherabbildung in Bytes zurück. | `src/mmap.rs` |
| `pub fn map_readonly(&self) -> io::Result<SealedMap>` | Mappt die versiegelte Datei über die typgesicherte [`SealedMap`]-Abstraktion. | `src/mmap.rs` |
| `pub fn map_sealed(file: &SealedFile<SealedReadOnly>) -> io::Result<Self>` | Mappt eine nachweislich versiegelte Datei in den virtuellen Adressraum. | `src/mmap.rs` |
| `pub fn mmap_readonly(file: &File) -> io::Result<memmap2::Mmap>` | Erstellt eine unveränderliche Nur-Lese-Speicherabbildung (Read-Only Memory Map) für eine geöffnete Datei. | `src/mmap.rs` |
| `pub fn new_verified(file: File, expected_len: u64) -> io::Result<Self>` | Erstellt eine versiegelte Dateireferenz nach erfolgreicher Integritäts- und Prüfsummenverifikation. | `src/mmap.rs` |
| `pub fn verified_len(&self) -> u64` | Gibt die verifizierte Dateilänge in Bytes zurück. | `src/mmap.rs` |
| `pub fn available_space(path: &Path) -> std::io::Result<u64>` | Ermittelt den für unprivilegierte Prozesse verfügbaren freien Speicherplatz (in Bytes) auf dem Dateisystem, das `path` (bzw. dessen existie… | `src/posix.rs` |
| `pub fn ensure_fd_limit(min_fds: u64) -> bool` | Stellt sicher, dass das weiche Limit für offene Dateideskriptoren (`RLIMIT_NOFILE`) mindestens `min_fds` beträgt. | `src/posix.rs` |
| `pub fn reopen_and_dup2(path: &Path, target_fd: i32, flags: i32) -> std::io::Result<()>` | Öffnet den Pfad `path` mit den angegebenen POSIX-Flags (z. B. `O_RDONLY`) und ersetzt atomar `target_fd` via `dup2`. | `src/posix.rs` |
| `pub fn reopen_and_dup2(_path: &Path, _target_fd: i32, _flags: i32) -> std::io::Result<()>` | Fallback für Nicht-Linux-Systeme, auf denen `reopen_and_dup2` nicht unterstützt wird. | `src/posix.rs` |
| `pub fn set_fd_limit(limit: u64) -> bool` | Setzt das weiche und harte Dateideskriptorlimit (`RLIMIT_NOFILE`) des aktuellen Prozesses exakt auf `limit`. | `src/posix.rs` |


---

## `contextra-simd`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | Fertig |
| **Zweck** | AVX2/AVX-512/NEON SIMD-Distanzberechnungskerne mit Laufzeit-Dispatch (Unsafe-Insel). |
| **Unsafe-Code** | Ja (deklarierte Unsafe-Insel) |
| **Interne Abhängigkeiten** | `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `bytemuck`, `serde`, `thiserror`, `tracing` |

### Architekturbeschreibung

# Crate `contextra-simd`  **Ring-Zugehörigkeit:** Ring 0 (Kern, unsafe-Insel).  **Zweck:** Diese Crate stellt hochoptimierte Vektor-Distanzberechnungen bereit. SIMD (Single Instruction, Multiple Data) nutzt spezielle Prozessorregister (z. B. 128-Bit bei ARM NEON, 256-Bit bei x86 AVX2, 512-Bit bei x86 AVX-512), um mehrere Gleitkomma- oder Ganzzahl-Operationen parallel mit einem einzigen CPU-Befehl auszuführen.  **Verbindung im System:** - **Abhängigkeiten (normal):** `bytemuck`, `thiserror`. Optional: `contextra-types` (nur transitional via Feature `types-compat`), `serde`, `tracing`. - **Wird eingebunden von:** `contextra-vector` (Ring 1) zur Beschleunigung von Ähnlichkeitssuchen in Vektorindizes (z. B. HNSW = Hierarchical Navigable Small World).  **Architektur:** 1. `kernels/`: Enthält isolierte Implementierungen für Skalar (Referenz), AVX2, AVX-512 und ARM NEON. 2. `dispatch.rs`: Ermittelt beim Start dynamisch die CPU-Fähigkeiten und wählt den schnellsten sicheren Pfad. 3. `lib.rs`: Bietet die sichere öffentliche Schnittstelle mit Vorab-Validierung gegen ungültige Werte (NaN/Unendlich).

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod dispatch;
pub mod error;
pub mod kernels;
pub mod metric;
pub use dispatch::{ cosine_distance, cosine_distance_f32_bytes, cosine_similarity_parts_u8, dot_product_distance, dot_product_distance_f32_bytes, dot_product_u8, euclidean_distance, euclidean_distance_f32_bytes, euclidean_distance_sq_u8, Dispatcher, SimdTarget, };
pub use dispatch::{get_dispatch_override, set_dispatch_override, SimdPathOverride};
pub use error::{Error, Result, SimdError};
pub use kernels::scalar::{ cosine_distance_f32_bytes_scalar, cosine_distance_scalar, cosine_similarity_parts_f32_u8, cosine_similarity_parts_u8_scalar, dot_product_f32_bytes_scalar, dot_product_f32_u8, dot_product_scalar, dot_product_u8_scalar, euclidean_distance_f32_bytes_scalar, euclidean_distance_scalar, euclidean_distance_sq_f32_u8, euclidean_distance_sq_u8_scalar, normalize_inplace, CosineSimilarityPartsF32U8, CosineSimilarityPartsU8, };
pub use metric::DistanceMetric;
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["std"]` |
| `std` | `[]` |
| `serde` | `["dep:serde"]` |
| `types-compat` | `["dep:contextra-types"]` |
| `simd-avx512` | `[]` |

### Öffentliche Datentypen — Structs (4)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `CosineSimilarityPartsF32U8` | `{ /// Accumulated dot product $\sum a_i (b_i \text{ as } f32)$. pub dot: f32, /// Accumulated squared L2 norm $\sum a_i^2$. pub norm_a_sq: f32, /// Accumulated s… }` | Struct holding raw float sum components for f32/u8 mixed cosine similarity calculation. | `src/kernels/scalar.rs` |
| `CosineSimilarityPartsU8` | `{ /// Accumulated dot product $\sum a_i b_i$. pub dot: u32, /// Accumulated squared L2 norm $\sum a_i^2$. pub norm_a_sq: u32, /// Accumulated squared L2 norm $\s… }` | Struct holding raw integer sum components for u8 cosine similarity calculation. | `src/kernels/scalar.rs` |
| `Dispatcher` | `{ target: SimdTarget, }` | Injectable and thread-safe SIMD dispatcher (Design by Contract). Encapsulates SIMD hardware target selection and execution without relying on mutable… | `src/dispatch.rs` |
| `KernelTable` | `{ pub(crate) selection: KernelSelection, pub cosine_f32: unsafe fn(&[f32], &[f32]) -> f32, pub euclidean_f32: unsafe fn(&[f32], &[f32]) -> f32, pub dot_f32: unsa… }` | Einmalig initialisierte Funktionszeiger-Tabelle für branch-freien SIMD-Dispatch (WP-14). | `src/dispatch.rs` |

### Öffentliche Datentypen — Enums (3)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `DistanceMetric` | `Cosine, Euclidean, DotProduct,` | — | `src/metric.rs` |
| `SimdError` | `#[error("invalid input: {0}")] InvalidInput(&'static str), #[error("dimension mismatch: left={left}, right={right}")] DimensionMismatch { left: usize, right: usize }, #[error("unsupported metric")] U…` | — | `src/error.rs` |
| `SimdTarget` | `/// Automatically detects CPU features at runtime (default). #[default] Auto, /// Forces scalar fallback execution without unsafe SIMD intrinsics. Scalar, /// Forces AVX2 + FMA SIMD execution path on…` | Explicit hardware target configuration for the SIMD dispatcher. | `src/dispatch.rs` |

### Typ-Aliase (3)

| Alias | Definition | Beschreibung |
|---|---|---|
| `Error` | `type Error= SimdError` | Typ-Alias `Error` für B4-Konformität (genau ein primärer Fehlertyp `Error`). |
| `Result` | `type Result<T> = core::result::Result<T, SimdError>` | — |
| `SimdPathOverride` | `type SimdPathOverride= SimdTarget` | SIMD path override options for testing purposes. |

### Öffentliche Funktionen (42)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn all_finite(&self, v: &[f32]) -> bool` | Prüft, ob alle Elemente endlich sind (kein NaN, kein ±Inf) über den gewählten Kernel. Fällt die Zielauswahl fehl, wird die Skalar-Referenz… | `src/dispatch.rs` |
| `pub fn all_finite(v: &[f32]) -> bool` | Prüft, ob alle `f32`-Elemente endlich sind (INV-SIMD-FINITE-1), über den zur Laufzeit gewählten Kernel. Semantik identisch zu `v.iter().all… | `src/dispatch.rs` |
| `pub fn auto() -> Self` | Creates a new `Dispatcher` with automatic CPU feature detection. | `src/dispatch.rs` |
| `pub fn cosine_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>` | Computes cosine distance ($1.0 - \text{cosine\_similarity}$) between two `f32` vectors. | `src/dispatch.rs` |
| `pub fn cosine_distance(a: &[f32], b: &[f32]) -> Result<f32>` | Computes cosine distance ($1.0 - \text{cosine\_similarity}$) between two `f32` vectors. Dynamically dispatches to AVX-512, AVX2+FMA, or NEO… | `src/dispatch.rs` |
| `pub fn cosine_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32>` | Computes cosine distance between an `f32` slice and raw little-endian `f32` byte slice. | `src/dispatch.rs` |
| `pub fn cosine_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32>` | Computes cosine distance between an `f32` slice and raw little-endian `f32` byte slice. Dynamically dispatches to AVX-512 or AVX2+FMA based… | `src/dispatch.rs` |
| `pub fn cosine_similarity_parts_u8( &self, a: &[u8], b: &[u8], ) -> Result<CosineSimilarityPartsU8>` | Computes cosine similarity component parts (dot product, norm_a_sq, norm_b_sq) for two `u8` byte slices. | `src/dispatch.rs` |
| `pub fn cosine_similarity_parts_u8(a: &[u8], b: &[u8]) -> Result<CosineSimilarityPartsU8>` | Computes cosine similarity component parts (dot product, norm_a_sq, norm_b_sq) for two `u8` byte slices. Dynamically dispatches to AVX-512… | `src/dispatch.rs` |
| `pub fn detect_best_target() -> SimdTarget` | Detects the best supported SIMD target on the host CPU, with support for caching and env override. | `src/dispatch.rs` |
| `pub fn dot_product_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>` | Computes dot product distance (negated dot product $-a \cdot b$) between two `f32` vectors. | `src/dispatch.rs` |
| `pub fn dot_product_distance(a: &[f32], b: &[f32]) -> Result<f32>` | Computes dot product distance (negated dot product $-a \cdot b$) between two `f32` vectors. Dynamically dispatches to AVX-512, AVX2+FMA, or… | `src/dispatch.rs` |
| `pub fn dot_product_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32>` | Computes dot product distance between an `f32` slice and raw little-endian `f32` byte slice. | `src/dispatch.rs` |
| `pub fn dot_product_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32>` | Computes dot product distance between an `f32` slice and raw little-endian `f32` byte slice. Dynamically dispatches to AVX-512 or AVX2+FMA… | `src/dispatch.rs` |
| `pub fn dot_product_u8(&self, a: &[u8], b: &[u8]) -> Result<u32>` | Computes integer dot product between two `u8` byte slices. | `src/dispatch.rs` |
| `pub fn dot_product_u8(a: &[u8], b: &[u8]) -> Result<u32>` | Computes integer dot product between two `u8` byte slices. Dynamically dispatches to AVX-512 VNNI (`dpbusd` with exact bias correction), AV… | `src/dispatch.rs` |
| `pub fn euclidean_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>` | Computes Euclidean distance ($\|a - b\|_2$) between two `f32` vectors. | `src/dispatch.rs` |
| `pub fn euclidean_distance(a: &[f32], b: &[f32]) -> Result<f32>` | Computes Euclidean distance ($\|a - b\|_2$) between two `f32` vectors. Dynamically dispatches to AVX-512, AVX2+FMA, or NEON based on runtim… | `src/dispatch.rs` |
| `pub fn euclidean_distance_f32_bytes(&self, a: &[f32], b_bytes: &[u8]) -> Result<f32>` | Computes Euclidean distance between an `f32` slice and raw little-endian `f32` byte slice. | `src/dispatch.rs` |
| `pub fn euclidean_distance_f32_bytes(a: &[f32], b_bytes: &[u8]) -> Result<f32>` | Computes Euclidean distance between an `f32` slice and raw little-endian `f32` byte slice. Dynamically dispatches to AVX-512 or AVX2+FMA ba… | `src/dispatch.rs` |
| `pub fn euclidean_distance_sq_u8(&self, a: &[u8], b: &[u8]) -> Result<u32>` | Computes squared Euclidean distance ($\|a - b\|_2^2$) between two `u8` byte slices. | `src/dispatch.rs` |
| `pub fn euclidean_distance_sq_u8(a: &[u8], b: &[u8]) -> Result<u32>` | Computes squared Euclidean distance ($\|a - b\|_2^2$) between two `u8` byte slices. Dynamically dispatches to AVX-512 or AVX2 SIMD implemen… | `src/dispatch.rs` |
| `pub fn get_dispatch_override() -> Option<SimdPathOverride>` | Retrieves the current thread-local SIMD dispatch path override. | `src/dispatch.rs` |
| `pub fn set_dispatch_override(path: Option<SimdPathOverride>)` | Sets thread-local SIMD dispatch path override for testing. | `src/dispatch.rs` |
| `pub fn all_finite_scalar(v: &[f32]) -> bool` | Prüft ohne Verzweigung pro Element, ob alle Werte endlich sind (INV-SIMD-FINITE-1). Semantik identisch zu `v.iter().all(|x| x.is_finite())`… | `src/kernels/scalar.rs` |
| `pub fn cosine_distance_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32` | Scalar reference implementation for cosine distance between `f32` slice and raw LE `f32` byte slice. # Semantics Decodes `f32` values from… | `src/kernels/scalar.rs` |
| `pub fn cosine_distance_scalar(a: &[f32], b: &[f32]) -> f32` | Scalar reference implementation for cosine distance on `f32` slices. # Semantics Calculates $1.0 - \text{cosine\_similarity}(a, b)$. Cosine… | `src/kernels/scalar.rs` |
| `pub fn cosine_similarity_parts_f32_u8(a: &[f32], b: &[u8]) -> CosineSimilarityPartsF32U8` | Scalar reference implementation for mixed `f32`/`u8` cosine similarity component parts. # Semantics Returns [`CosineSimilarityPartsF32U8`]… | `src/kernels/scalar.rs` |
| `pub fn cosine_similarity_parts_u8_scalar(a: &[u8], b: &[u8]) -> CosineSimilarityPartsU8` | Scalar reference implementation for `u8` cosine similarity component parts. # Semantics Returns [`CosineSimilarityPartsU8`] containing dot… | `src/kernels/scalar.rs` |
| `pub fn dot_product_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32` | Scalar reference implementation for dot product distance between `f32` slice and raw LE `f32` byte slice. # Semantics Decodes `f32` values… | `src/kernels/scalar.rs` |
| `pub fn dot_product_f32_u8(a: &[f32], b: &[u8]) -> f32` | Scalar reference implementation for mixed `f32`/`u8` dot product. # Semantics Calculates $\sum a_i (b_i \text{ as } f32)$. # Complexity $O(… | `src/kernels/scalar.rs` |
| `pub fn dot_product_scalar(a: &[f32], b: &[f32]) -> f32` | Scalar reference implementation for dot product distance on `f32` slices. # Semantics Calculates negated dot product $- \sum a_i b_i$. # Co… | `src/kernels/scalar.rs` |
| `pub fn dot_product_u8_scalar(a: &[u8], b: &[u8]) -> u32` | Scalar reference implementation for unsigned integer dot product between two `u8` byte slices. # Semantics Calculates $\sum a_i b_i$ with 3… | `src/kernels/scalar.rs` |
| `pub fn euclidean_distance_f32_bytes_scalar(a: &[f32], b_bytes: &[u8]) -> f32` | Scalar reference implementation for Euclidean distance between `f32` slice and raw LE `f32` byte slice. # Semantics Decodes `f32` values fr… | `src/kernels/scalar.rs` |
| `pub fn euclidean_distance_scalar(a: &[f32], b: &[f32]) -> f32` | Scalar reference implementation for Euclidean distance on `f32` slices. # Semantics Calculates $\sqrt{\sum (a_i - b_i)^2}$. # Complexity $O… | `src/kernels/scalar.rs` |
| `pub fn euclidean_distance_sq_f32_u8(a: &[f32], b: &[u8], alphas: &[f32], mins: &[f32]) -> f32` | Scalar reference implementation for mixed `f32`/`u8` scalar dequantized squared Euclidean distance. # Semantics Calculates $\sum (a_i - (b_… | `src/kernels/scalar.rs` |
| `pub fn euclidean_distance_sq_u8_scalar(a: &[u8], b: &[u8]) -> u32` | Scalar reference implementation for squared Euclidean distance between two `u8` byte slices. # Semantics Calculates $\sum (a_i - b_i)^2$ wi… | `src/kernels/scalar.rs` |
| `pub fn normalize_inplace(v: &mut [f32])` | Normalizes a vector in-place to unit L2 length. # Semantics Divides each element by $\sqrt{\sum v_i^2}$. Zero-norm vectors remain unmodifie… | `src/kernels/scalar.rs` |
| `pub fn compute_distance(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32>` | Berechnet die Distanz zwischen zwei Vektoren unter Verwendung der angegebenen Metrik inklusive Validierung. Diese Funktion ist der primäre… | `src/lib.rs` |
| `pub fn compute_distance_f32_bytes_trusted( a: &[f32], b_bytes: &[u8], metric: DistanceMetric, ) -> Result<f32>` | Berechnet die Distanz zwischen einem `f32`-Vektor und einem rohen Byte-Puffer (`&[u8]`), der `f32`-Werte darstellt. Dies ist besonders nütz… | `src/lib.rs` |
| `pub fn compute_distance_trusted(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32>` | Berechnet die Distanz zwischen zwei bereits validierten `f32`-Vektoren ohne erneute NaN-Prüfung. Wird intern verwendet, wenn Vektoren berei… | `src/lib.rs` |
| `pub fn validate_vector(vec: &[f32]) -> Result<()>` | Prüft, ob ein Vektor gültige endliche Zahlen enthält (kein NaN und kein Unendlich). NaN (Not a Number) und Unendlich führen in SIMD-Registe… | `src/lib.rs` |


---

## `contextra-crypto`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | In Migration |
| **Zweck** | AES-256-GCM-SIV, WAL-HMAC-Integritätsketten, Zeroize und Deletion-Proofs. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `aes-gcm-siv`, `argon2`, `hkdf`, `hmac`, `rand`, `sha2`, `subtle`, `thiserror`, `zeroize` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod crypto;
pub mod error;
pub mod wal_completeness;
pub mod wal_crypto;
pub use crypto::KeyManager as CryptoKey;
pub use crypto::{hkdf_expand, ledger_mac, KdfParams, KeyManager};
pub use error::{CryptoError, Result};
pub use wal_completeness::verify_wal_chain_completeness;
pub use wal_crypto::{IntegrityVerifier, WalEntrySnapshot, WalHmac};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |

### Öffentliche Datentypen — Structs (5)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `IntegrityVerifier` | `{ last_hmac: [u8; 32], integrity_key: Zeroizing<Vec<u8>>, last_seq_no: Option<u64>, }` | Stateful verifier for WAL HMAC-SHA256 hash chains. # Invariants - Maintains running `last_hmac` state across entries to enforce sequential hash-chain… | `src/wal_crypto.rs` |
| `KdfParams` | `{ /// Speicherkosten in KiB. pub m_kib: u32, /// Anzahl der Durchläufe. pub t_cost: u32, /// Parallelität (Lanes). pub p_cost: u32, }` | Zentraler kryptographischer Schlüsselmanager für symmetrische Verschlüsselung. Hält den Master-Key im RAM, leitet per HKDF-Expand datei- und mandante… | `src/crypto.rs` |
| `KeyManager` | `{ key: Zeroizing<[u8; 32]>, wiped: AtomicBool, cipher_cache: OnceLock<Aes256GcmSiv>, nonce_prefix: [u8; 4], nonce_counter: AtomicU64, }` | — | `src/crypto.rs` |
| `WalEntrySnapshot` | `{ pub tx_id: u64, pub seq_no: u64, pub op_type: u8, // 0: Put, 1: Delete, 2: TxEnd pub key: Vec<u8>, pub value: Vec<u8>, pub checksum: [u8; 32], pub prev_hmac: [… }` | Immutable snapshot of a WAL entry used for cryptographic integrity verification. # Invariants - Captures entry fields (`seq_no`, `op_type`, `key`, `v… | `src/wal_crypto.rs` |
| `WalHmac` | `{ mac: Hmac<Sha256>, }` | Stateful wrapper around HMAC-SHA256 initialized with WAL domain separation. # Invariants - Initialized with `b"contextra-wal-v1"` domain separation s… | `src/wal_crypto.rs` |

### Öffentliche Datentypen — Enums (1)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `CryptoError` | `#[error("encryption failed: {0}")] Encryption(String), #[error("decryption failed: {0}")] Decryption(String), #[error("AEAD operation failed: {0}")] Aead(String), #[error("invalid nonce or key length…` | Standalone error type for all operations within `contextra-crypto`. | `src/error.rs` |

### Typ-Aliase (1)

| Alias | Definition | Beschreibung |
|---|---|---|
| `Result` | `type Result<T> = std::result::Result<T, CryptoError>` | Result type alias for cryptographic operations in `contextra-crypto`. |

### Konstanten (2)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `DEFAULT` | `Self` | Standard für neue Stores: 64 MiB, 3 Durchläufe, 1 Lane. |
| `ENCODED_LEN` | `usize` | Kodierte Länge der Datei `KDF`. |

### Öffentliche Funktionen (31)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn decode(bytes: &[u8]) -> Result<Self>` | Dekodiert und prüft den Inhalt der Datei `KDF`. | `src/crypto.rs` |
| `pub fn decrypt_auto_nonce(&self, ciphertext: &[u8], nonce_bytes: &[u8; 12]) -> Result<Vec<u8>>` | Decrypts a block of data using a full 12-byte nonce. | `src/crypto.rs` |
| `pub fn decrypt_with_nonce_and_aad( &self, nonce_bytes: &[u8; 12], aad: &[u8], ciphertext: &[u8], tag_bytes: &[u8; 16], ) -> Result<Vec<u8>>` | Entschlüsselt `ciphertext` mit explizitem 12-Byte-Nonce, AAD und 16-Byte-Tag (`MFW5`, `SPEC §6.3`). | `src/crypto.rs` |
| `pub fn derive_file_key(&self, file_id: &[u8]) -> Result<Self>` | Derives a sub-key for a specific file or logical stream. This prevents nonce-reuse when multiple files use the same master key. | `src/crypto.rs` |
| `pub fn emergency_wipe(&mut self)` | Emergency Trigger: Explicitly wipes the key from memory and clears cipher cache. | `src/crypto.rs` |
| `pub fn encode(&self) -> [u8` | Kodiert die Parameter für die Datei `KDF`. | `src/crypto.rs` |
| `pub fn encrypt_auto_nonce(&self, data: &[u8]) -> Result<(Vec<u8>, [u8` | Encrypts a block of data with a deterministically generated 12-byte nonce. Returns the ciphertext and the full 12-byte nonce used. | `src/crypto.rs` |
| `pub fn encrypt_with_nonce_and_aad( &self, nonce_bytes: &[u8; 12], aad: &[u8], plaintext: &[u8], ) -> Result<(Vec<u8>, [u8` | Verschlüsselt `plaintext` mit explizitem 12-Byte-Nonce und AAD (für `MFW5`, `I-13`, `SPEC §6.3`). | `src/crypto.rs` |
| `pub fn export_dek(&self) -> Zeroizing<Vec<u8>>` | Exports the 32-byte raw Data Encryption Key (DEK) wrapped in [`Zeroizing<Vec<u8>>`]. | `src/crypto.rs` |
| `pub fn hkdf_expand(prk: &[u8], info: &[u8], out: &mut [u8]) -> Result<()>` | HKDF-SHA256 expand helper. | `src/crypto.rs` |
| `pub fn inspect_key_bytes_for_test(&self) -> &[u8` | Provides access to the key bytes ONLY during testing. | `src/crypto.rs` |
| `pub fn integrity_key(&self) -> Result<[u8` | Derives an integrity key for HMAC-SHA256. | `src/crypto.rs` |
| `pub fn ledger_mac(key: &[u8], bytes: &[u8]) -> Result<[u8` | Computes an HMAC-SHA256 authentication tag for erasure ledger entries. | `src/crypto.rs` |
| `pub fn try_new(passphrase: &str, salt: &[u8]) -> Result<Self>` | Leitet den Schlüssel per HKDF-SHA256 ab, **ohne** Stretching. Nur für Material mit voller Entropie (Tests, Zufallsschlüssel). Passphrasen l… | `src/crypto.rs` |
| `pub fn try_new_argon2id(passphrase: &str, salt: &[u8], params: &KdfParams) -> Result<Self>` | Leitet den Schlüssel aus einer Passphrase per Argon2id (RFC 9106) ab (AU-S01). Die Kosten stehen in `params` (Datei `KDF` im Datenverzeichn… | `src/crypto.rs` |
| `pub fn try_new_random_salt(passphrase: &str) -> Result<(Self, [u8` | Creates a new KeyManager with a cryptographically secure random salt. | `src/crypto.rs` |
| `pub fn validate(&self) -> Result<()>` | Prüft die Kosten gegen feste Grenzen (8 MiB…1 GiB, t 1…16, p 1…8). | `src/crypto.rs` |
| `pub fn wal_corruption(offset: u64, reason: impl Into<String>) -> Self` | Helper to construct a `WalCorruption` error. | `src/error.rs` |
| `pub fn verify_wal_chain_completeness( wal_tail_hmac: &[u8; 32], manifest_high_water_mark: &[u8; 32], ) -> Result<(), CryptoError>` | Validiert die Vollständigkeit einer WAL-HMAC-Kette über ein gesamtes Segment. | `src/wal_completeness.rs` |
| `pub fn finalize(self) -> [u8` | Schließt die HMAC-Berechnung ab und liefert den 32-Byte-Digest. | `src/wal_crypto.rs` |
| `pub fn last_hmac_snapshot(&self) -> [u8` | Gibt den aktuellen `last_hmac`-Kettenzustand zurück (für Verifier-Handoff). | `src/wal_crypto.rs` |
| `pub fn last_seq_no_snapshot(&self) -> Option<u64>` | Gibt die aktuell bekannte `last_seq_no` zurück (für Verifier-Handoff). | `src/wal_crypto.rs` |
| `pub fn new(integrity_key: &[u8]) -> Result<Self>` | — | `src/wal_crypto.rs` |
| `pub fn new(integrity_key: &[u8]) -> Self` | — | `src/wal_crypto.rs` |
| `pub fn set_last_hmac(&mut self, hmac: [u8; 32])` | Übernimmt einen bereits bekannten `last_hmac`-Kettenzustand, z. B. beim Wechsel von einem Normal- auf einen Legacy-Key-Verifier MITTEN in e… | `src/wal_crypto.rs` |
| `pub fn set_last_seq_no(&mut self, seq_no: Option<u64>)` | Übernimmt eine bereits bekannte `last_seq_no` für den Verifier-Handoff. | `src/wal_crypto.rs` |
| `pub fn skip_hmac_verify_legacy(&mut self, entry: &WalEntrySnapshot)` | Updates the chain state for legacy V1 entries without HMAC verification. | `src/wal_crypto.rs` |
| `pub fn update(&mut self, data: &[u8])` | Führt neue Daten in die laufende HMAC-Berechnung ein. | `src/wal_crypto.rs` |
| `pub fn verify_and_update(&mut self, entry: &WalEntrySnapshot, offset: u64) -> Result<()>` | Default verification delegating to V3 verification. | `src/wal_crypto.rs` |
| `pub fn verify_and_update_v2(&mut self, entry: &WalEntrySnapshot, offset: u64) -> Result<()>` | — | `src/wal_crypto.rs` |
| `pub fn verify_and_update_v3(&mut self, entry: &WalEntrySnapshot, offset: u64) -> Result<()>` | Verifies a V3 entry (with tx_id and length prefixes) and updates the chain state. | `src/wal_crypto.rs` |


---

## `contextra-vector`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | In Migration |
| **Zweck** | HNSW- und DiskANN-Vektorindex-Implementierungen. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-simd`, `contextra-sys`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `blake3`, `memmap2`, `parking_lot`, `rand`, `roaring`, `serde`, `thiserror`, `tracing`, `zeroize` |

### Architekturbeschreibung

HNSW-Vektorindex mit SQ8-Quantisierung, ACORN-Filtersuche und Snapshot-Persistenz.  Der Graph liegt im RAM. Snapshots schreibt [`persistence::durable`] atomar (tmp -> fsync -> rename -> fsync(dir)); gelesen werden sie per mmap ([`MmapIndex`]). Der Crate enthält kein `unsafe`: mmap liegt in `contextra-sys`, SIMD in `contextra-simd`.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod casting;
pub mod error;
pub mod types;
pub mod distance;
pub mod hnsw;
pub mod persistence;
pub mod quantize;
pub mod acorn;
pub mod compute_pool;
pub mod fixed_hasher;
pub mod partial_rebuild;
pub mod compat;
pub use compat::candidate_stream;
pub use compat::candidate_stream::{VectorCandidateStream, DEFAULT_VECTOR_STREAM_BATCH_SIZE};
pub use compat::erasure::HnswErasure;
pub use compute_pool::ComputePool;
pub use error::{CorruptKind, FormatError, Result as VectorResult, Section, VectorError};
pub use hnsw::{hnsw_scanner, HnswScanner};
pub use hnsw::{ErasureReceipt, HnswConfig, HnswIndex, RebuildStatus};
pub use persistence::{HnswHeader, MmapIndex};
pub use quantize::ScalarQuantizer;
pub use types::{ Clock, DistanceMetric, DocId, Maintain, MetricsSink, Rng, ScoredDocument, SeededRng, TxId, };
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["mmap", "ports-compat"]` |
| `mmap` | `["dep:memmap2", "dep:contextra-sys"]` |
| `docid-128` | `["contextra-types?/docid-128"]` |
| `partial-index-rebuild` | `[]` |

### Schnittstellen — Public Traits (6)

**`Clock`** — *Trait für Zeitabfragen ohne Abhängigkeit von `contextra-ports`.* (`src/types.rs`)

```rust
pub trait Clock : Send + Sync {
/// Liefert die aktuelle Zeit in Unix-Nanosekunden.
    fn now_unix_nanos(&self) -> u64;
    /// Liefert einen monoton steigenden Nanosekunden-Zähler.
    fn monotonic_nanos(&self) -> u64;
}
```

**`FilteredIndex`** — *Prädikatsagnostischer Suchpfad (ACORN-Muster, Patel et al. 2024). Im Gegensatz zu Post-Filtering wird das Prädikat WÄHREND der Graph-Traversal ausgewertet, mit erhöhter Kantenzahl (γ-Augmentierung) zur Konnektivitätssicherung bei hoher Selektivität.* (`src/acorn/mod.rs`)

```rust
pub trait FilteredIndex {
type Predicate: ?Sized;

    fn search_knn_acorn(
        &self,
        query: &[f32],
        k: usize,
        predicate: &Self::Predicate,
        gamma: u32,
    ) -> Result<Vec<(DocId, f32)>, AcornError>;
}
```

**`GhostFreeVectorIndex`** — *Trait providing ghost-free vector index deletion with synchronous neighborhood graph repair.* (`src/hnsw/deletion.rs`)

```rust
pub trait GhostFreeVectorIndex {
/// Deletes `doc_id` and synchronously repairs all neighborhood pointers across all layers
    /// before returning.
    ///
    /// # Invariant
    /// `INV-DELETION-2`: After `Ok(stats)` returns, no neighborhood pointer in the entire index
    /// references `doc_id`.
    fn remove_with_graph_repair(&mut self, doc_id: DocId) -> Result<DeletionStats>;
}
```

**`Maintain`** — *Neutraler Wartungs-Trait für Speicherfreigaben und Kompaktierung (SPEC §6.1).* (`src/types.rs`)

```rust
pub trait Maintain : Send + Sync {
/// Führt physische Bereinigung und Slot-Freigaben durch.
    fn compact(&self) -> crate::error::Result<()>;
    /// Prüft den Rebuild- bzw. Reorganisationsbedarf.
    fn is_rebuild_required(&self) -> bool;
}
```

**`MetricsSink`** — *Trait zur Metrik-Erfassung.* (`src/types.rs`)

```rust
pub trait MetricsSink : Send + Sync {
/// Zählt ein Ereignis hoch.
    fn record_counter(
        &self,
        name: &'static str,
        value: u64,
        labels: &[(&'static str, &'static str)],
    );
    /// Zeichnet eine Histogramm-Messung auf.
    fn record_histogram(
        &self,
        name: &'static str,
        value: f64,
        labels: &[(&'static str, &'static str)],
    );

    /// Gauge-Metrik (Standard: keine Ausgabe).
    fn record_gauge(&self, _name: &str, _value: f64, _labels: &[(&str, &str)]) {}
}
```

**`Rng`** — *Trait für deterministische Zufallszahlen im Vektorindex.* (`src/types.rs`)

```rust
pub trait Rng : Send + Sync {
/// Liefert ein zufälliges `u64`.
    fn next_u64(&self) -> u64;
    /// Liefert ein gleichverteiltes `f64` im Intervall `[0.0, 1.0)`.
    fn next_f64(&self) -> f64;
}
```

### Öffentliche Datentypen — Structs (48)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AdaptiveEfPolicy` | `{ /// Initial search depth ef for layer 0. pub min_ef: usize, /// Maximum search depth ef limit. pub max_ef: usize, /// Growth factor for increasing ef in each e… }` | Configuration policy for adaptive ef_search (Ada-ef). | `src/hnsw/adaptive_ef.rs` |
| `AdaptiveEfStateMachine` | `{ policy: AdaptiveEfPolicy, k: usize, current_ef: usize, previous_top_k: Vec<DocId>, stable_rounds: usize, round_count: usize, is_terminated: bool, converged: bo… }` | Deterministic state machine managing Ada-ef expansion rounds. | `src/hnsw/adaptive_ef.rs` |
| `AdaptiveEfStats` | `{ /// Final ef depth reached at termination. pub final_ef: usize, /// Total expansion rounds executed. pub rounds: usize, /// Whether search terminated due to ca… }` | Execution statistics for an adaptive search run. | `src/hnsw/adaptive_ef.rs` |
| `BacklinkTable` | `{ pub map: BTreeMap<BacklinkKey, Vec<u32>>, }` | Deterministic backlink connection table using `BTreeMap`. | `src/hnsw/arena.rs` |
| `BatchContext` | `{ pub running_max_layer: usize, pub has_entry_point: bool, pub has_ram_entry_point: bool, pub backlink_map: BacklinkTable, }` | Batch tracking context for running state across multi-operation transaction commits. | `src/hnsw/batch.rs` |
| `Candidate` | `{ pub index: usize, pub distance: f32, }` | Search candidate. | `src/hnsw/types.rs` |
| `ComputePool` | `{ inner: Arc<PoolState>, }` | Bounded compute thread pool for background index rebuilds and heavy CPU tasks. Enforces a hard ceiling on concurrent worker threads to prevent thread… | `src/compute_pool.rs` |
| `CosineSimilarityPartsU8` | `{ /// Accumulated dot product $\sum a_i b_i$. pub dot: u32, /// Accumulated squared L2 norm $\sum a_i^2$. pub norm_a_sq: u32, /// Accumulated squared L2 norm $\s… }` | Raw integer sum components for u8 cosine similarity calculation. | `src/distance.rs` |
| `DeletionStats` | `{ /// Document ID that was deleted. pub doc_id: DocId, /// Number of neighborhood edges repaired (backlinks removed/replaced). pub repaired_edges: usize, /// Num… }` | Statistics returned after a ghost-free node deletion and neighborhood repair. | `src/hnsw/deletion.rs` |
| `DocId` | `(tuple/unit)` | — | `src/types.rs` |
| `DocId` | `(tuple/unit)` | — | `src/types.rs` |
| `ErasureReceipt` | `{ pub generation: u64, pub ram_zeroized: bool, pub on_disk_rewritten: bool, }` | Result of a persistent document erasure operation. | `src/hnsw/types.rs` |
| `HnswArena` | `{ pub arena: RwLock<Vec<u32>>, pub offsets: RwLock<Vec<usize>>, pub capacities: RwLock<Vec<usize>>, pub count_offsets: RwLock<Vec<usize>>, pub counts: RwLock<Vec… }` | Contiguous 64-byte aligned arena allocator for HNSW node connections. Slots are append-only; they are reclaimed only by a full index rebuild (INV-HNS… | `src/hnsw/arena.rs` |
| `HnswColdCore` | `{ pub config: HnswConfig, pub validation_error: Option<String>, pub tx_buffer: super::staging::VectorTxBuffer, pub quantizer: RwLock<Option<crate::quantize::Scal… }` | — | `src/hnsw/types.rs` |
| `HnswConfig` | `{ /// Vector dimensionality. pub dimension: usize, /// Maximum number of elements. pub max_elements: usize, /// Number of connections per element (M parameter).… }` | — | `src/hnsw/config.rs` |
| `HnswConfigBuilder` | `{ config: HnswConfig, }` | Builder for HnswConfig with resource limit enforcements to prevent OOM. | `src/hnsw/config.rs` |
| `HnswErasure` | `{ index: Arc<HnswIndex>, scanner: HnswScanner, disk_path: Option<PathBuf>, }` | HNSW participant in the erasure protocol. | `src/compat/erasure.rs` |
| `HnswHeader` | `{ magic: u32, version: u16, dimension: u32, m: u32, metric: u8, quantized: u8, q_min: f32, // Legacy v1 field q_max: f32, // Legacy v1 field node_count: u64, ent… }` | The header of an HNSW persistent file. | `src/persistence/header.rs` |
| `HnswHotCore` | `{ pub nodes: RwLock<Vec<HnswNode>>, #[cfg(not(feature = "docid-128"))] pub doc_to_node: RwLock<BTreeMap<u64, usize>>, #[cfg(feature = "docid-128")] pub doc_to_no… }` | WP-V4 RCU-Entwurf & Stopp-Punkt (D-15 / INV-VEC-ZEROIZE-1): - Ziel war `nodes: RwLock<Arc<CoreSnapshot>>` (RCU ohne `arc-swap`). - Konfliktstelle: `H… | `src/hnsw/types.rs` |
| `HnswIndex` | `{ pub(crate) inner: std::sync::Arc<HnswIndexCore>, }` | HNSW (Hierarchical Navigable Small World) vector index. | `src/hnsw/types.rs` |
| `HnswIndexCore` | `{ pub hot: HnswHotCore, pub cold: HnswColdCore, }` | The core implementation of the HNSW index. | `src/hnsw/types.rs` |
| `HnswNode` | `{ pub(crate) doc_id: DocId, pub(crate) vector: VectorData, pub(crate) max_layer: usize, pub(crate) committed_tx: u64, }` | A node in the HNSW graph. | `src/hnsw/types.rs` |
| `HnswScanner` | `{ index: Arc<HnswIndex>, /// Rest-Entscheidung `(Kandidat, Nicht-Null-Daten) -> Rest`; Scan und Positivkontrolle /// nutzen dieselbe (KA-01). residual: fn(bool,… }` | Neutrale Scan- und Validierungsroutine für Vektorknoten. Als Prüfprimitiv implementiert. | `src/compat/scanner.rs` |
| `MmapIndex` | `{ mmap: std::sync::Arc<MappedBytes>, header: HnswHeader, path: Option<std::path::PathBuf>, }` | A reader for memory-mapped HNSW indices. Felder sind privat (Kapselung, WP-4). Vertrag: Eine Datei ist nach dem Commit immutable; Writer ersetzen sie… | `src/persistence/mmap.rs` |
| `MonotonicCounterClock` | `{ nanos: AtomicU64, }` | Deterministic monotonic counter clock for HNSW vector index. Implements [`Clock`] without any reference to system wall-clock or non-deterministic OS… | `src/hnsw/clock.rs` |
| `MutationGuard` | `{ needs_repair: &'a AtomicBool, finished: bool, }` | Marks a multi-step graph mutation as requiring repair if dropped before `finish`. | `src/hnsw/types.rs` |
| `NaiveReferenceIndex` | `{ vectors: Vec<(DocId, Vec<f32>)>, metric: DistanceMetric, }` | Naive reference index performing brute-force search over all stored points. **NICHT für Produktion — O(n) Referenzimplementierung** Serves exclusivel… | `src/acorn/naive_reference.rs` |
| `NeighborBacklink` | `{ pub neighbor_ram_idx: usize, pub layer: usize, pub updated_connections: Vec<u32>, }` | Back-link connection update for a neighbor node at a specific layer. | `src/hnsw/batch.rs` |
| `NodeRecord` | `{ #[cfg(not(feature = "docid-128"))] pub doc_id: u64, #[cfg(feature = "docid-128")] pub doc_id: u128, pub max_layer: u8, pub vector_offset: u64, pub connections_… }` | Represents a node's metadata in the flat file. | `src/persistence/node.rs` |
| `NoopMetricsSink` | `(tuple/unit)` | No-Op Metriksink für Standardbetrieb ohne Telemetrie. | `src/types.rs` |
| `PartialRebuildConfig` | `{ /// Kritische Übersättigungs-Schwelle θ_c. Default: 3.0 (3× globale Dichte). pub critical_ratio: f32, /// Ringpuffer-Größe N für Traversal-Statistik. Default:… }` | Konfiguration für den Partial-Rebuild-Trigger. | `src/partial_rebuild.rs` |
| `PreparedInsert` | `{ pub doc_id: DocId, pub vector_data: VectorData, pub new_layer: usize, pub new_idx: usize, pub final_connections: Vec<Vec<u32>>, pub neighbor_backlinks: Vec<Nei… }` | — | `src/hnsw/batch.rs` |
| `RebuildGuard` | `(tuple/unit)` | — | `src/hnsw/types.rs` |
| `ResidualReport` | `{ /// Ob die ID noch in der ID-zu-Knoten-Zuordnung auffindbar ist. pub in_id_map: bool, /// Ob im zugehörigen Slot noch Vektordaten ungleich Null liegen. pub non… }` | Struktur für die lesende Inspektionssicht (`inspect`-Sicht). Ermittelt, ob Spuren einer Dokument-ID bzw. eines Vektors noch in ID-Mappings, Slots (Ni… | `src/compat/scanner.rs` |
| `ScalarQuantizer` | `{ pub(crate) mins: Vec<f32>, pub(crate) maxes: Vec<f32>, pub(crate) scales: Vec<f32>, pub(crate) inv_scales: Vec<f32>, pub(crate) dimension: usize, #[serde(skip,… }` | An 8-bit Scalar Quantizer (SQ8) with per-dimension scaling. Quantization reduces the memory footprint of vector storage by 4x. Per-dimension scaling… | `src/quantize/mod.rs` |
| `ScoredDocument` | `{ /// Dokument-ID des Treffers. pub doc_id: DocId, /// Ähnlichkeitswert (Score, höher ist ähnlicher). pub score: f32, /// Distanzwert (niedriger ist näher). pub… }` | Suchergebnis mit Dokument-ID und Relevanz-Score / Distanz. | `src/types.rs` |
| `SeededRng` | `{ state: std::sync::atomic::AtomicU64, }` | Einfacher deterministischer SplitMix64 RNG. | `src/types.rs` |
| `SeqLogEntry` | `{ /// Dokument-Identifikator. pub doc_id: DocId, /// Sequenz der Einfügung. pub insert_seq: u64, /// Sequenz der Löschung, falls vorhanden. pub delete_seq: Optio… }` | Ein Eintrag der Versionshistorie: Einfügung und optional Löschung eines Dokuments. | `src/hnsw/seq_log.rs` |
| `SequenceLog` | `{ entries: Vec<SeqLogEntry>, pinned_snapshots: AHashMap<u64, Vec<u64>>, compacted_below: Option<u64>, deletions: AHashMap<DocId, u64>, max_pin_duration: Duration… }` | Versionsprotokoll mit Snapshot-Pins und Compaction. | `src/hnsw/seq_log.rs` |
| `SnapshotPinGuard` | `(tuple/unit)` | — | `src/hnsw/types.rs` |
| `Sq8Bias` | `{ /// Mean quantization error across distance computations. pub mean_bias: f32, /// Variance of quantization error across distance computations. pub variance_bia… }` | Measured quantization bias and variance statistics for SQ8 distance calculations. | `src/hnsw/sq8_bias.rs` |
| `SystemClock` | `(tuple/unit)` | Standardmäßige Implementierung von [`Clock`] auf Basis von `std::time::SystemTime` / `Instant`. | `src/types.rs` |
| `TaskHandle` | `{ rx: Receiver<T>, }` | Handle to await the outcome of a task submitted to [`ComputePool`]. | `src/compute_pool.rs` |
| `TraversalTracker` | `{ config: PartialRebuildConfig, visited_ring: VecDeque<Vec<u64>>, // Ein Vec<u64> pro Traversierungsaufruf }` | Ringpuffer für besuchte HNSW-Knoten-IDs während ef_search-Traversierungen. | `src/partial_rebuild.rs` |
| `TxId` | `(tuple/unit)` | — | `src/types.rs` |
| `VectorCandidateStream` | `{ index: &'a V, query: Vec<f32>, seq_no: Option<u64>, batch_size: usize, buffer: VecDeque<ScoredDocument>, seen: BTreeSet<DocId>, fetched_k: usize, yielded: usiz… }` | On-demand loading async pull-stream for vector search candidates. # Candidate Ordering & Determinism Vector search scores represent relevance (higher… | `src/compat/candidate_stream.rs` |
| `VectorIndexStats` | `{ /// Anzahl aktiver (nicht gelöschter) Vektoren. pub num_vectors: usize, /// Geschätzter Speicherbedarf in Bytes. pub memory_usage_bytes: usize, /// Anzahl der… }` | Laufzeitstatistik eines Vektorindex (lokale Form, Abbildung auf den Port in `compat`). | `src/types.rs` |
| `VectorTxBuffer` | `{ state: Mutex<StagingState>, }` | Transaktions-Staging-Puffer für Vektoroperationen. | `src/hnsw/staging.rs` |

### Öffentliche Datentypen — Enums (11)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `AcornError` | `/// Dimension mismatch between query and vector database points. DimensionMismatch { /// Expected dimension. expected: usize, /// Provided query dimension. got: usize, }, /// Invalid search parameter…` | Errors occurring during ACORN search or graph traversal operations. | `src/acorn/mod.rs` |
| `CorruptKind` | `#[error("truncated")] Truncated, #[error("checksum mismatch")] Checksum, #[error("offset or length out of bounds")] OutOfBounds, #[error("bad neighbor")] BadNeighbor,` | Art einer nachgewiesenen Persistenzkorruption. | `src/error.rs` |
| `DistanceMetric` | `/// Kosinus-Distanz ($1 - \text{sim}$). #[default] Cosine, /// Euklidische Distanz ($L_2$). Euclidean, /// Skalarprodukt (Dot-Produkt, invertiert für Minimierung). DotProduct,` | — | `src/types.rs` |
| `FormatError` | `#[error("unsupported format version")] UnsupportedVersion, #[error("unsupported required flags")] UnsupportedFlags, #[error("doc id width mismatch")] DocIdWidth, #[error("bad magic")] BadMagic, /// D…` | Persistenzabschnitt, in dem eine Korruption festgestellt wurde. | `src/error.rs` |
| `OpenMode` | `/// O(1): Header, Trailer-Magic, gespeicherte Länge und Abschnittsgrenzen. Kein Volltext-Hash; /// eine Bitkippung in den Nutzdaten fällt erst bei [`MmapIndex::verify_integrity`] auf. Fast, /// Wie `…` | Prüftiefe beim Öffnen einer Indexdatei (WP-V02 Schritt 3, V-14). | `src/persistence/mmap.rs` |
| `RebuildStatus` | `/// Kein Rebuild läuft oder geplant. Idle, /// Rebuild läuft gerade im Hintergrund. Running, /// Rebuild wurde getriggert, startet bald. Pending,` | — | `src/hnsw/types.rs` |
| `Section` | `#[error("header")] Header, #[error("nodes")] Nodes, #[error("vectors")] Vectors, #[error("connections")] Connections, #[error("calibration")] Calibration, #[error("trailer")] Trailer,` | Persistenzabschnitt einer korrupten Datei. | `src/error.rs` |
| `SeqLogChange` | `/// Einfügung eines Dokuments. Insert { /// Dokument-Identifikator. doc_id: DocId, /// Sequenz der Einfügung. seq: u64, }, /// Löschung eines Dokuments. Delete { /// Dokument-Identifikator. doc_id: D…` | Änderung der Historie, geordnet nach Sequenz. | `src/hnsw/seq_log.rs` |
| `VectorData` | `/// Standard 32-bit floating point vectors. F32(Vec<f32>), /// 8-bit quantized vectors (SQ8). U8(Vec<u8>),` | — | `src/hnsw/types.rs` |
| `VectorError` | `/// Explizite Format- oder Versionsabweichung. #[error("format: {0}")] Format(FormatError), /// Geprüfte Datei ist korrupt. #[error("corrupt: {section} @{offset}: {kind}")] Corrupt { section: Section…` | Fehlerzustände von `contextra-vector`. | `src/error.rs` |
| `VectorStagingOp` | `/// Insertion or update of a vector for a document. Insert { doc_id: DocId, embedding: Vec<f32> }, /// Deletion of a document vector. Delete { doc_id: DocId },` | Operation within a transactional staging buffer. | `src/hnsw/staging.rs` |

### Typ-Aliase (3)

| Alias | Definition | Beschreibung |
|---|---|---|
| `BacklinkKey` | `type BacklinkKey= (usize, usize)` | Composite key (neighbor_ram_idx, layer) for backlink lookups. |
| `FixedHashSet` | `type FixedHashSet<T> = HashSet<T, RandomState>` | A deterministic `HashSet` using constant seeds. |
| `Result` | `type Result<T> = std::result::Result<T, VectorError>` | Standard-Ergebnistyp von `contextra-vector`. |

### Konstanten (27)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `ARENA_ALIGNMENT_BYTES` | `usize` | Slot alignment in bytes (64-byte alignment = 16 u32 elements for SIMD cache-line compatibility). |
| `ARENA_ALIGNMENT_U32` | `usize` | Alignment in u32 elements (64 bytes / 4 bytes = 16 u32 elements). |
| `DEFAULT_LAYER_SEED` | `u64` | Default-Seed für die deterministische HNSW-Ebenenzuweisung (wie in hnswlib üblich). |
| `DEFAULT_P_HIGH` | `f32` | Default high percentile for quantization scaling (99.5%). |
| `DEFAULT_P_LOW` | `f32` | Default low percentile for quantization scaling (0.5%). |
| `DEFAULT_VECTOR_STREAM_BATCH_SIZE` | `usize` | Default batch size for vector candidate retrieval. |
| `HNSW_MAGIC` | `u32` | Magic number for HNSW files (0x484E5357 = "HNSW"). |
| `HNSW_REBUILD_DELETION_RATIO` | `f64` | Standard-Löschanteil (0.10 = 10 % gelöschte Knoten), ab dem ein Rebuild getriggert wird. |
| `HNSW_V3_COMMIT_MAGIC` | `u64` | Commit marker appended to v3 snapshots. |
| `HNSW_V3_TRAILER_SIZE` | `usize` | Trailersize: commit_magic (8) + file_len (8) + blake3_full (32). |
| `HNSW_VERSION` | `u16` | Current file format version. |
| `HNSW_VERSION_V1` | `u16` | — |
| `HNSW_VERSION_V2` | `u16` | — |
| `HNSW_VERSION_V3` | `u16` | — |
| `HNSW_VERSION_V4` | `u16` | — |
| `MAX_OPS_PER_TX` | `usize` | Maximale Anzahl gepufferter Operationen je Transaktion. |
| `MAX_SEARCH_K` | `usize` | Maximal zulässiges `k` für Nachbarschaftssuchen. |
| `MAX_TOTAL_STAGED_BYTES` | `usize` | Globales Byte-Budget über alle Transaktionen (256 MiB). |
| `MAX_TX_STAGED_BYTES` | `usize` | Maximales Byte-Budget je Transaktion (16 MiB). |
| `MIN` | `Self` | Kleinstmöglicher Bezeichner. |
| `SENTINEL_NO_ENTRY_POINT` | `u32` | Sentinel-Wert für ungültigen / nicht gesetzten Entry-Point in HNSW. |
| `SIZE` | `usize` | — |
| `SIZE` | `usize` | — |
| `SIZE` | `usize` | — |
| `SQ8_MAX_ERROR_FACTOR_PER_DIM` | `f32` | Theoretical maximum quantization error bound factor per dimension: $1 / (2 \cdot 255) = 1 / 510$. |
| `SYSTEM` | `Self` | Transaktion 0 (System/Baseline). |
| `TOMBSTONE_BIT` | `u64` | Bitmaske für Tombstone-Markierung in Sequenznummern. |

### Öffentliche Funktionen (264)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn compute_gamma_edge_budget(base_degree: usize, predicate_selectivity: f32) -> usize` | Computes the augmented edge budget factor $\gamma$ for graph expansion in ACORN search. Based on Patel et al. 2024 (ACORN: Performant and P… | `src/acorn/gamma_augmentation.rs` |
| `pub fn from_vectors(vectors: Vec<(DocId, Vec<f32>)>) -> Self` | Creates a `NaiveReferenceIndex` pre-populated with vectors using Euclidean distance. | `src/acorn/naive_reference.rs` |
| `pub fn insert(&mut self, id: DocId, vector: Vec<f32>)` | Inserts a document vector into the index. | `src/acorn/naive_reference.rs` |
| `pub fn new(metric: DistanceMetric) -> Self` | Creates a new empty `NaiveReferenceIndex` with the specified distance metric. | `src/acorn/naive_reference.rs` |
| `pub fn f32_to_usize(val: f32) -> Result<usize>` | Converts `f32` to `usize` defensively with bounds validation. | `src/casting.rs` |
| `pub fn f64_to_usize(val: f64) -> Result<usize>` | Converts `f64` to `usize` defensively with bounds validation. | `src/casting.rs` |
| `pub fn to_u32(val: usize) -> Result<u32>` | Converts `usize` to `u32`, returning `VectorError::invalid_input` if out of bounds. | `src/casting.rs` |
| `pub fn to_u64(val: usize) -> u64` | Converts `usize` to `u64`. Infallible on 32-bit and 64-bit platforms. | `src/casting.rs` |
| `pub fn to_u8(val: usize) -> Result<u8>` | Converts `usize` to `u8`, returning `VectorError::invalid_input` if out of bounds. | `src/casting.rs` |
| `pub fn u32_to_usize(val: u32) -> usize` | Converts `u32` to `usize`. On supported architectures (32-bit and 64-bit), this is infallible. | `src/casting.rs` |
| `pub fn u64_to_u32(val: u64) -> Result<u32>` | Converts `u64` to `u32`, returning `VectorError::invalid_input` if out of bounds. | `src/casting.rs` |
| `pub fn u64_to_usize(val: u64) -> Result<usize>` | Converts `u64` to `usize`, returning `VectorError::invalid_input` if out of bounds. | `src/casting.rs` |
| `pub fn fetched_depth(&self) -> usize` | Returns the last $k$ search depth requested from the vector index. | `src/compat/candidate_stream.rs` |
| `pub fn is_exhausted(&self) -> bool` | Returns whether the candidate stream is exhausted. | `src/compat/candidate_stream.rs` |
| `pub fn new(index: &'a V, query: impl Into<Vec<f32>>, seq_no: Option<u64>) -> Self` | Creates a new vector candidate stream for a query and index snapshot. | `src/compat/candidate_stream.rs` |
| `pub async fn next_batch(&mut self) -> Result<Vec<ScoredDocument>>` | Fetches the next batch of candidate documents (up to `batch_size`). Returns an empty `Vec` when exhausted. | `src/compat/candidate_stream.rs` |
| `pub async fn next_doc(&mut self) -> Result<Option<DocId>>` | Fetches the next single candidate document ID. Returns `Ok(None)` when exhausted. | `src/compat/candidate_stream.rs` |
| `pub fn with_batch_size(mut self, n: usize) -> Self` | Sets a custom batch size (minimum 1). | `src/compat/candidate_stream.rs` |
| `pub fn yielded(&self) -> usize` | Returns the total number of items yielded so far. | `src/compat/candidate_stream.rs` |
| `pub fn new(index: Arc<HnswIndex>) -> Self` | Creates an erasure layer for an index. | `src/compat/erasure.rs` |
| `pub fn with_disk_path(mut self, path: impl Into<PathBuf>) -> Self` | Associates the persisted `.hnsw` index file path for on-disk compact-save / unlink during purge. | `src/compat/erasure.rs` |
| `pub fn has_residual(&self) -> bool` | Gibt an, ob noch irgendwelche Restspuren (ID, Vektorbytes, Kanten, Staging) existieren. | `src/compat/scanner.rs` |
| `pub fn hnsw_scanner(index: Arc<HnswIndex>) -> Arc<dyn LayerScanner>` | Erzeugt einen `Arc<dyn LayerScanner>` für einen HNSW Index. | `src/compat/scanner.rs` |
| `pub fn inspect_residual(&self, doc_id: DocId) -> ResidualReport` | Lesende Inspektionssicht: Prüft, ob `doc_id` noch in Slots, Kanten oder Puffern vorkommt. | `src/compat/scanner.rs` |
| `pub fn new(index: Arc<HnswIndex>) -> Self` | Erzeugt einen neuen `HnswScanner`. | `src/compat/scanner.rs` |
| `pub fn scan_units( &self, session: &mut ScanSession, _ctx: &RequestContext, scope: &ResolvedScope, ) -> Result<()>` | Führt den Schicht-Scan für den HNSW-Index aus. | `src/compat/scanner.rs` |
| `pub fn active_jobs(&self) -> usize` | Returns the number of jobs currently executing in worker threads. | `src/compute_pool.rs` |
| `pub fn execute<F>(&self, f: F) where F: FnOnce() + Send + 'static,` | Submits a fire-and-forget closure for execution on the pool. | `src/compute_pool.rs` |
| `pub fn join(self) -> Result<T, std::sync::mpsc::RecvError>` | Waits for the task to complete and returns its result, or an error if the task failed or was dropped. | `src/compute_pool.rs` |
| `pub fn max_workers(&self) -> usize` | Returns the maximum worker capacity of this pool. | `src/compute_pool.rs` |
| `pub fn new(max_workers: usize) -> Self` | Creates a new [`ComputePool`] with a fixed worker thread ceiling. | `src/compute_pool.rs` |
| `pub fn spawn<F, T>(&self, f: F) -> TaskHandle<T> where F: FnOnce() -> T + Send + 'static, T: Send + 'static,` | Submits a function and returns a [`TaskHandle`] to wait for its return value. | `src/compute_pool.rs` |
| `pub fn compute_distance(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32>` | Berechnet die Distanz zwischen zwei unvalidierten `f32`-Vektoren (inkl. NaN/Inf-Prüfung) über die SIMD-beschleunigte `contextra-simd`-Schic… | `src/distance.rs` |
| `pub fn compute_distance_f32_bytes_trusted( a: &[f32], b_bytes: &[u8], metric: DistanceMetric, ) -> Result<f32>` | Berechnet die Distanz zwischen einem validierten `f32`-Vektor und rohen Little-Endian-`f32`-Bytes über `contextra-simd`. | `src/distance.rs` |
| `pub fn compute_distance_trusted(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32>` | Berechnet die Distanz zwischen zwei bereits validierten `f32`-Vektoren (ohne NaN-Scan) über `contextra-simd`. | `src/distance.rs` |
| `pub fn cosine_distance(a: &[f32], b: &[f32]) -> Result<f32>` | — | `src/distance.rs` |
| `pub fn dot_product_distance(a: &[f32], b: &[f32]) -> Result<f32>` | — | `src/distance.rs` |
| `pub fn euclidean_distance(a: &[f32], b: &[f32]) -> Result<f32>` | — | `src/distance.rs` |
| `pub fn euclidean_distance_sq_f32_u8(a: &[f32], b: &[u8], alphas: &[f32], mins: &[f32]) -> f32` | Quadrierte euklidische Distanz zwischen einem `f32`-Vektor und SQ8-Codes, dequantisiert je Dimension mit `alphas`/`mins` (`zip`-Semantik be… | `src/distance.rs` |
| `pub fn try_cosine_similarity_parts_u8(a: &[u8], b: &[u8]) -> Result<CosineSimilarityPartsU8>` | Berechnet die Kosinus-Komponenten (`dot`, `norm_a_sq`, `norm_b_sq`) für zwei `u8`-Vektoren (fail-closed). | `src/distance.rs` |
| `pub fn try_dot_product_u8(a: &[u8], b: &[u8]) -> Result<u32>` | Berechnet das ganzzahlige Skalarprodukt zwischen zwei `u8`-Vektoren (fail-closed). | `src/distance.rs` |
| `pub fn try_euclidean_distance_sq_u8(a: &[u8], b: &[u8]) -> Result<u32>` | Berechnet die quadrierte euklidische Distanz zwischen zwei `u8`-Vektoren (fail-closed). | `src/distance.rs` |
| `pub fn validate_vector(vec: &[f32]) -> Result<()>` | Validates that a vector does not contain NaN or infinite values (INV-SIMD-FINITE-1). | `src/distance.rs` |
| `pub fn is_recoverable_by_rebuild(&self) -> bool` | Ob der Fehler einen Neuaufbau oder einen Fallback erlaubt. | `src/error.rs` |
| `pub fn fixed_hasher() -> RandomState` | Returns a deterministic `RandomState` build hasher seeded with constant values. | `src/fixed_hasher.rs` |
| `pub fn new_fixed_hashset<T>(capacity: usize) -> FixedHashSet<T>` | Creates a new deterministic `FixedHashSet` with the given capacity. | `src/fixed_hasher.rs` |
| `pub fn current_ef(&self) -> usize` | Returns the active `ef_search` for the current expansion round. | `src/hnsw/adaptive_ef.rs` |
| `pub fn is_terminated(&self) -> bool` | Returns whether the state machine has reached a termination condition. | `src/hnsw/adaptive_ef.rs` |
| `pub fn new( min_ef: usize, max_ef: usize, growth_factor: f32, convergence_window: usize, stability_threshold: f32, ) -> Result<Self>` | Validating constructor for `AdaptiveEfPolicy`. | `src/hnsw/adaptive_ef.rs` |
| `pub fn new(policy: AdaptiveEfPolicy, k: usize) -> Self` | Initializes a new state machine for adaptive search with target top-k. | `src/hnsw/adaptive_ef.rs` |
| `pub fn round_count(&self) -> usize` | Returns the number of expansion rounds completed. | `src/hnsw/adaptive_ef.rs` |
| `pub fn stats(&self) -> AdaptiveEfStats` | Returns the current execution statistics. | `src/hnsw/adaptive_ef.rs` |
| `pub fn step(&mut self, current_top_k: &[DocId]) -> bool` | Evaluates current top-k candidate set, updating state and determining if search should terminate. Returns `true` if search should terminate… | `src/hnsw/adaptive_ef.rs` |
| `pub fn validate(&self) -> Result<()>` | Validates policy invariants. | `src/hnsw/adaptive_ef.rs` |
| `pub fn align_capacity(raw_capacity: usize) -> usize` | Rounds up an allocation size in u32s to the nearest 64-byte (16 x u32) boundary. | `src/hnsw/arena.rs` |
| `pub fn allocate_node( &self, max_layer: usize, m: usize, final_connections: &[Vec<u32>], ) -> Result<usize>` | Appends a 64-byte aligned slot for a node's neighbor lists across all its layers. | `src/hnsw/arena.rs` |
| `pub fn clear(&mut self)` | Clears all stored backlinks. | `src/hnsw/arena.rs` |
| `pub fn get(&self, neighbor_ram_idx: usize, layer: usize) -> Option<&Vec<u32>>` | Gets connection list for (neighbor_ram_idx, layer) in O(1) time. | `src/hnsw/arena.rs` |
| `pub fn get_ram_node_connections(&self, ram_idx: usize, layer: usize, m: usize) -> Vec<u32>` | Gets connection list for a node at a specific layer without panicking. | `src/hnsw/arena.rs` |
| `pub fn insert(&mut self, neighbor_ram_idx: usize, layer: usize, connections: Vec<u32>)` | Inserts or updates connection list for (neighbor_ram_idx, layer) in O(1) time. | `src/hnsw/arena.rs` |
| `pub fn layer_offset(node_offset: usize, layer: usize, m: usize) -> usize` | Calculates layer offset within a node's allocated arena block. | `src/hnsw/arena.rs` |
| `pub fn new() -> Self` | Creates a new `BacklinkTable`. | `src/hnsw/arena.rs` |
| `pub fn new() -> Self` | Creates a new `HnswArena`. | `src/hnsw/arena.rs` |
| `pub fn try_relink_pruned_neighbors( &self, ram_idx: usize, layer: usize, m: usize, kept_neighbors: &[u32], ) -> bool` | Non-blocking relinking for lazy neighbor pruning during search traversal. | `src/hnsw/arena.rs` |
| `pub fn update_backlink( &self, ram_idx: usize, layer: usize, m: usize, updated_connections: &[u32], ) -> Result<()>` | Updates connection list for a backlink update safely. | `src/hnsw/arena.rs` |
| `pub fn zeroize_node_connections(&self, ram_idx: usize, max_layer: usize, m: usize)` | Zeroizes connection memory for a node slot across all layers and clears counts. The slot is not released (`INV-VEC-ZEROIZE-1`, `INV-HNSW-SL… | `src/hnsw/arena.rs` |
| `pub fn new(core: &HnswIndexCore) -> Self` | — | `src/hnsw/batch.rs` |
| `pub fn advance_nanos(&self, delta_nanos: u64)` | Advances the clock by `delta_nanos`. | `src/hnsw/clock.rs` |
| `pub fn new(initial_nanos: u64) -> Self` | Creates a new [`MonotonicCounterClock`] starting at the given nanosecond timestamp. | `src/hnsw/clock.rs` |
| `pub fn backoff_alert_threshold(mut self, threshold: u32) -> Self` | Sets the threshold of consecutive rapid rebuilds that trigger warning alerts. | `src/hnsw/config.rs` |
| `pub fn backoff_base_delay(mut self, delay: std::time::Duration) -> Self` | Sets the base delay for rebuild exponential backoff cooldown. | `src/hnsw/config.rs` |
| `pub fn backoff_max_delay(mut self, delay: std::time::Duration) -> Self` | Sets the maximum cap for rebuild exponential backoff cooldown. | `src/hnsw/config.rs` |
| `pub fn build(self) -> Result<HnswConfig>` | Build the configuration after validating bounds. | `src/hnsw/config.rs` |
| `pub fn distance_metric(mut self, metric: DistanceMetric) -> Self` | Use a specific distance metric. | `src/hnsw/config.rs` |
| `pub fn ef_construction(mut self, ef: usize) -> Self` | Set dynamic candidate list size for construction. | `src/hnsw/config.rs` |
| `pub fn ef_search(mut self, ef: usize) -> Self` | Set dynamic candidate list size for search. | `src/hnsw/config.rs` |
| `pub fn m(mut self, m: usize) -> Self` | Set the number of connections per element (M). | `src/hnsw/config.rs` |
| `pub fn max_elements(mut self, max: usize) -> Self` | Set max elements with a hardcap limit to avoid OOM. | `src/hnsw/config.rs` |
| `pub fn new(dimension: usize) -> Self` | Creates a new builder with the chosen dimensionality. | `src/hnsw/config.rs` |
| `pub fn partial_rebuild_config( mut self, config: crate::partial_rebuild::PartialRebuildConfig, ) -> Self` | Sets the partial rebuild configuration for local hot-path rebuilds (F-02). | `src/hnsw/config.rs` |
| `pub fn quantize(mut self, quantize: bool) -> Self` | Enable or disable scalar quantization (SQ8) to reduce footprint. | `src/hnsw/config.rs` |
| `pub fn quantizer_drift_threshold(mut self, threshold: f32) -> Self` | Sets the drift ratio threshold for ScalarQuantizer recalibration and rebuilds. | `src/hnsw/config.rs` |
| `pub fn quantizer_recalibration_sample_size(mut self, size: usize) -> Self` | Sets the sample size used for ScalarQuantizer recalibration during rebuilds. | `src/hnsw/config.rs` |
| `pub fn rebuild_threshold(mut self, threshold: f64) -> Self` | Sets the rebuild threshold. | `src/hnsw/config.rs` |
| `pub fn validate(&self) -> Result<()>` | Validates that the configuration parameters are within acceptable bounds. | `src/hnsw/config.rs` |
| `pub fn apply_insert(&self, prepared: PreparedInsert, tx_id: u64) -> Result<()>` | Publishes a prepared insert: arena first, then the node and its mappings. # Errors Returns [`VectorError::Index`] if the arena is out of st… | `src/hnsw/core_insert.rs` |
| `pub fn check_connectivity(&self) -> crate::error::Result<()>` | Prüft die Graph-Konnektivität (`INV-VEC-CONNECTIVITY-1`): Verifiziert mittels BFS auf Layer 0, dass alle aktiven (nicht gelöschten) Knoten… | `src/hnsw/core_insert.rs` |
| `pub fn compute_insert(&self, id: DocId, vector: &[f32]) -> Result<PreparedInsert>` | — | `src/hnsw/core_insert.rs` |
| `pub fn compute_insert_with_context( &self, id: DocId, vector: &[f32], offset: usize, prior_prepared: &mut [PreparedInsert], batch_ctx: &mut BatchContext, ) -> Result<PreparedInsert>` | — | `src/hnsw/core_insert.rs` |
| `pub fn connectivity_score(&self) -> f64` | — | `src/hnsw/core_insert.rs` |
| `pub fn deleted_ratio(&self) -> f64` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn is_rebuild_required(&self) -> bool` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn rebuild(&self) -> Result<()>` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn rebuild_count(&self) -> u64` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn rebuild_region(&self, region_node_ids: Vec<u64>) -> Result<()>` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn rebuild_region_sync(&self, region_node_ids: Vec<u64>) -> Result<()>` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn rebuild_status(&self) -> RebuildStatus` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn rebuild_sync(&self) -> Result<()>` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn rebuild_sync_with_clock(&self, clock: &dyn crate::types::Clock) -> Result<()>` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn rebuild_with_clock(&self, clock: &dyn crate::types::Clock) -> Result<()>` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn verify_full_connectivity(&self) -> bool` | Führt Graphtraversierung durch zur Überprüfung von `INV-VEC-CONNECTIVITY-1`. Verifiziert, dass jeder lebende Knoten im Index vom Einstiegsp… | `src/hnsw/core_rebuild.rs` |
| `pub fn visited_dead_nodes(&self) -> u64` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn wait_for_rebuild(&self) -> bool` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn wait_for_rebuild_blocking( &self, timeout: std::time::Duration, _clock: &dyn crate::types::Clock, ) -> bool` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn wait_for_rebuild_with_clock(&self, clock: &dyn crate::types::Clock) -> bool` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn wait_for_rebuild_with_timeout(&self, timeout: std::time::Duration) -> bool` | — | `src/hnsw/core_rebuild.rs` |
| `pub fn wait_for_rebuild_with_timeout_and_clock( &self, timeout: std::time::Duration, clock: &dyn crate::types::Clock, ) -> bool` | — | `src/hnsw/core_rebuild.rs` |
| `pub async fn search_adaptive( &self, query: &[f32], k: usize, policy: &AdaptiveEfPolicy, ) -> Result<Vec<ScoredDocument>>` | Performs an adaptive search (Ada-ef) on the HNSW index, dynamically adjusting search depth `ef`. | `src/hnsw/core_search.rs` |
| `pub async fn search_adaptive_filtered( &self, query: &[f32], k: usize, policy: &AdaptiveEfPolicy, filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>, ) -> Result<Vec<ScoredDocument>>` | Performs an adaptive search (Ada-ef) with custom document filter predicate. | `src/hnsw/core_search.rs` |
| `pub async fn search_adaptive_with_stats( &self, query: &[f32], k: usize, policy: &AdaptiveEfPolicy, filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>, ) -> Result<(Vec<ScoredDocument>, AdaptiveEfStats)>` | Performs an adaptive search (Ada-ef) returning scored documents along with execution statistics. | `src/hnsw/core_search.rs` |
| `pub fn remove(&self, doc_id: DocId) -> Result<bool>` | O(1) Tombstone-Löschung gemäß VETO-F02 und INV-VEC-ZEROIZE-1. Markiert den Knoten deterministisch als gelöscht, nullt den Vektorspeicher im… | `src/hnsw/deletion.rs` |
| `pub fn remove_with_repair(&mut self, id: &u64) -> Result<bool>` | Removes a document from the vector index by its 64-bit ID. Executes tombstone insertion, immediate slot zeroization (`INV-VEC-ZEROIZE-1`),… | `src/hnsw/deletion.rs` |
| `pub fn changes_since(&self, snapshot_seq: u64) -> Vec<SeqLogChange>` | Alle Änderungen mit Sequenz größer `snapshot_seq`, aufsteigend sortiert. | `src/hnsw/seq_log.rs` |
| `pub fn compact(&mut self, min_active_seqno: u64)` | Entfernt Einträge, deren Löschung unterhalb `min_active_seqno` liegt. | `src/hnsw/seq_log.rs` |
| `pub fn deletion_seq(&self, doc_id: DocId) -> Option<u64>` | Löschsequenz eines Dokuments, falls gelöscht. | `src/hnsw/seq_log.rs` |
| `pub fn doc_id(&self) -> DocId` | Dokument-Identifikator der Änderung. | `src/hnsw/seq_log.rs` |
| `pub fn is_empty(&self) -> bool` | Ist das Protokoll leer? | `src/hnsw/seq_log.rs` |
| `pub fn is_visible(&self, doc_id: DocId, seq_no: u64) -> bool` | Ist das Dokument zur Sequenz `seq_no` sichtbar? | `src/hnsw/seq_log.rs` |
| `pub fn len(&self) -> usize` | Anzahl der Einträge. | `src/hnsw/seq_log.rs` |
| `pub fn min_retention_seq(&self) -> Option<u64>` | Kleinste gepinnte Sequenz; überschreitet ein Pin die Obergrenze, wird dies geloggt. | `src/hnsw/seq_log.rs` |
| `pub fn new() -> Self` | Leeres Protokoll mit Systemuhr und 5 Minuten Pin-Obergrenze. | `src/hnsw/seq_log.rs` |
| `pub fn pin_snapshot(&mut self, seq_no: u64)` | Pinnt eine Snapshot-Sequenz mit dem aktuellen Zeitstempel der Uhr. | `src/hnsw/seq_log.rs` |
| `pub fn record_delete(&mut self, doc_id: DocId, seq: u64)` | Protokolliert eine Löschung der zuletzt offenen Version eines Dokuments. | `src/hnsw/seq_log.rs` |
| `pub fn record_insert(&mut self, doc_id: DocId, seq: u64)` | Protokolliert eine Einfügung. Eine vorherige offene Version wird implizit beendet. | `src/hnsw/seq_log.rs` |
| `pub fn seq(&self) -> u64` | Sequenznummer der Änderung. | `src/hnsw/seq_log.rs` |
| `pub fn unpin_snapshot(&mut self, seq_no: u64)` | Entfernt einen Pin derselben Sequenz (LIFO). | `src/hnsw/seq_log.rs` |
| `pub fn with_clock(clock: Arc<dyn Clock>) -> Self` | Leeres Protokoll mit benutzerdefinierter Uhr (z. B. deterministische Tests). | `src/hnsw/seq_log.rs` |
| `pub fn calibrate( batch: &[&[f32]], quantizer: &crate::quantize::ScalarQuantizer, metric: crate::types::DistanceMetric, ) -> Self` | Calibrates quantization error statistics across a representative batch of vectors. | `src/hnsw/sq8_bias.rs` |
| `pub fn new(mean_bias: f32, variance_bias: f32, sample_count: u64) -> Self` | Creates a new `Sq8Bias` instance with calibrated parameters. | `src/hnsw/sq8_bias.rs` |
| `pub fn discard(&self, tx: TxId)` | Verwirft alle gepufferten Operationen einer Transaktion. | `src/hnsw/staging.rs` |
| `pub fn drain(&self, tx: TxId) -> Vec<VectorStagingOp>` | Entnimmt alle gepufferten Operationen einer Transaktion und gibt deren Budget frei. | `src/hnsw/staging.rs` |
| `pub fn new() -> Self` | Erstellt einen leeren Puffer mit den Standardbudgets. | `src/hnsw/staging.rs` |
| `pub fn stage(&self, tx: TxId, op: VectorStagingOp) -> Result<()>` | Puffert eine Operation. Verletzt sie ein Budget, bleibt der Puffer unverändert. | `src/hnsw/staging.rs` |
| `pub fn all_doc_ids_and_layers(&self) -> Vec<(DocId, usize)>` | Returns all non-deleted document IDs and their assigned HNSW max layers. | `src/hnsw/types.rs` |
| `pub fn all_doc_ids_from_map(&self) -> Vec<DocId>` | — | `src/hnsw/types.rs` |
| `pub fn check_and_trigger_partial_rebuild(&self)` | — | `src/hnsw/types.rs` |
| `pub fn check_connectivity(&self) -> crate::error::Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn clock(&self) -> std::sync::Arc<dyn crate::types::Clock>` | Returns the clock instance used by this index. | `src/hnsw/types.rs` |
| `pub fn clock(&self) -> std::sync::Arc<dyn crate::types::Clock>` | Returns the clock instance used by this index. | `src/hnsw/types.rs` |
| `pub fn compact_seq_log(&self, min_active_seqno: u64)` | — | `src/hnsw/types.rs` |
| `pub fn connectivity_score(&self) -> f64` | — | `src/hnsw/types.rs` |
| `pub fn deleted_ratio(&self) -> f64` | — | `src/hnsw/types.rs` |
| `pub fn entry_point(&self) -> Option<usize>` | Gibt den aktuellen globalen Entry-Point-Knotenindex zurück (falls vorhanden). | `src/hnsw/types.rs` |
| `pub fn erase(&self, doc_id: DocId) -> Result<bool>` | Marks a document erased in RAM. | `src/hnsw/types.rs` |
| `pub fn erase_and_persist( &self, doc_id: DocId, path: impl AsRef<std::path::Path>, ) -> Result<ErasureReceipt>` | Erases a document and rewrites the persistent snapshot without erased entries. | `src/hnsw/types.rs` |
| `pub fn finish(mut self)` | Successfully finishes the mutation. | `src/hnsw/types.rs` |
| `pub fn get_entry_point(&self) -> Option<usize>` | — | `src/hnsw/types.rs` |
| `pub fn get_ram_entry_point(&self) -> Option<usize>` | — | `src/hnsw/types.rs` |
| `pub fn get_ram_node_connections(&self, ram_idx: usize, layer: usize, m: usize) -> Vec<u32>` | — | `src/hnsw/types.rs` |
| `pub fn is_rebuild_required(&self) -> bool` | — | `src/hnsw/types.rs` |
| `pub fn layer0_connections(&self, node_idx: usize) -> Vec<u32>` | Gibt die Layer-0-Verbindungen für einen Knotenindex zurück. | `src/hnsw/types.rs` |
| `pub fn load_mmap(&self, path: impl AsRef<std::path::Path>) -> Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn load_mmap_sync(&self, path: impl AsRef<std::path::Path>) -> Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn mark_needs_repair(&self)` | Marks the index as needing repair. | `src/hnsw/types.rs` |
| `pub fn metrics_sink(&self) -> std::sync::Arc<dyn crate::types::MetricsSink>` | Returns the metrics sink. | `src/hnsw/types.rs` |
| `pub fn metrics_sink(&self) -> std::sync::Arc<dyn crate::types::MetricsSink>` | Returns the metrics sink. | `src/hnsw/types.rs` |
| `pub fn needs_repair(&self) -> bool` | `true`, wenn eine vorherige mehrstufige Mutation abgebrochen wurde. | `src/hnsw/types.rs` |
| `pub fn new(needs_repair: &'a AtomicBool) -> Self` | Starts a mutation guard. | `src/hnsw/types.rs` |
| `pub fn new(config: HnswConfig) -> Self` | — | `src/hnsw/types.rs` |
| `pub fn node_idx_for_doc(&self, doc_id: DocId) -> Option<usize>` | Gibt den internen Knotenindex für eine `DocId` zurück (falls vorhanden und nicht gelöscht). | `src/hnsw/types.rs` |
| `pub fn pin_snapshot(&self, seq_no: u64)` | — | `src/hnsw/types.rs` |
| `pub fn quantizer(&self) -> Option<crate::quantize::ScalarQuantizer>` | Returns a snapshot clone of the current quantizer if trained. | `src/hnsw/types.rs` |
| `pub fn rebuild(&self) -> Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn rebuild_count(&self) -> u64` | — | `src/hnsw/types.rs` |
| `pub fn rebuild_region(&self, region_node_ids: Vec<u64>) -> Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn rebuild_region_sync(&self, region_node_ids: Vec<u64>) -> Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn rebuild_status(&self) -> RebuildStatus` | — | `src/hnsw/types.rs` |
| `pub fn rebuild_sync(&self) -> Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn repair(&self) -> Result<()>` | Rebuilds and clears the structural repair marker on success. | `src/hnsw/types.rs` |
| `pub fn save(&self, path: impl AsRef<std::path::Path>) -> Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn save_sync(&self, path: impl AsRef<std::path::Path>) -> Result<()>` | — | `src/hnsw/types.rs` |
| `pub fn set_clock(&self, clock: std::sync::Arc<dyn crate::types::Clock>)` | Sets the clock instance. | `src/hnsw/types.rs` |
| `pub fn set_clock(&self, clock: std::sync::Arc<dyn crate::types::Clock>)` | Sets the clock instance. | `src/hnsw/types.rs` |
| `pub fn set_entry_point(&self, ep: Option<usize>)` | — | `src/hnsw/types.rs` |
| `pub fn set_fault_injection_insert_target(&self, target: u64)` | Sets the target insertion count for simulating compute_insert fault injection in tests. | `src/hnsw/types.rs` |
| `pub fn set_layer_seed(&self, seed: u64)` | Sets the random seed used for HNSW layer selection during insertions. | `src/hnsw/types.rs` |
| `pub fn set_layer_seed(&self, seed: u64)` | Sets the random seed used for HNSW layer selection during insertions. | `src/hnsw/types.rs` |
| `pub fn set_metrics_sink(&self, sink: std::sync::Arc<dyn crate::types::MetricsSink>)` | Sets the metrics sink. | `src/hnsw/types.rs` |
| `pub fn set_metrics_sink(&self, sink: std::sync::Arc<dyn crate::types::MetricsSink>)` | Sets the metrics sink. | `src/hnsw/types.rs` |
| `pub fn set_ram_entry_point(&self, ep: Option<usize>)` | — | `src/hnsw/types.rs` |
| `pub fn sq8_bias(&self) -> Sq8Bias` | Returns the calibrated SQ8 quantization bias statistics. | `src/hnsw/types.rs` |
| `pub fn trigger_rebuild_async(&self)` | — | `src/hnsw/types.rs` |
| `pub fn try_new(config: HnswConfig) -> Result<Self>` | Creates a new HNSW index, validating configuration upfront. Uses an internal, non-cryptographic, reproducible default RNG seeded with `DEFA… | `src/hnsw/types.rs` |
| `pub fn try_new_with_rng( config: HnswConfig, rng: std::sync::Arc<dyn crate::types::Rng>, ) -> Result<Self>` | Creates a new HNSW index with an explicit random number generator for deterministic testing or custom seeding. Uses [`MonotonicCounterClock… | `src/hnsw/types.rs` |
| `pub fn try_new_with_rng_and_clock( config: HnswConfig, rng: std::sync::Arc<dyn crate::types::Rng>, clock: std::sync::Arc<dyn crate::types::Clock>, ) -> Result<Self>` | Creates a new HNSW index with explicit random number generator and clock injection for full determinism (B11). | `src/hnsw/types.rs` |
| `pub fn unpin_snapshot(&self, seq_no: u64)` | — | `src/hnsw/types.rs` |
| `pub fn visited_dead_nodes(&self) -> u64` | — | `src/hnsw/types.rs` |
| `pub fn wait_for_rebuild(&self) -> bool` | — | `src/hnsw/types.rs` |
| `pub fn wait_for_rebuild_blocking( &self, timeout: std::time::Duration, clock: &dyn crate::types::Clock, ) -> bool` | — | `src/hnsw/types.rs` |
| `pub fn wait_for_rebuild_with_timeout(&self, timeout: std::time::Duration) -> bool` | — | `src/hnsw/types.rs` |
| `pub fn with_clock(self, clock: std::sync::Arc<dyn crate::types::Clock>) -> Self` | Builder method to set the clock port. | `src/hnsw/types.rs` |
| `pub fn with_metrics_sink(self, sink: std::sync::Arc<dyn crate::types::MetricsSink>) -> Self` | Builder method to set the metrics sink. | `src/hnsw/types.rs` |
| `pub fn find_oversaturated_regions( &self, tombstone_map: &BTreeMap<u64, bool>, // node_id → is_tombstoned ) -> Vec<u64>` | Berechnet S_local für alle Hot-Path-Regionen. Gibt Knoten-IDs zurück, für die S_local > θ_c gilt. | `src/partial_rebuild.rs` |
| `pub fn hot_path_nodes(&self) -> impl Iterator<Item = u64> + '_` | Gibt die N zuletzt besuchten eindeutigen Knoten-IDs zurück. | `src/partial_rebuild.rs` |
| `pub fn new(config: PartialRebuildConfig) -> Self` | Erstellt einen neuen TraversalTracker mit der gegebenen Konfiguration. | `src/partial_rebuild.rs` |
| `pub fn record_traversal(&mut self, visited_node_ids: Vec<u64>)` | Trägt die in einem ef_search-Lauf besuchten Node-IDs ein. | `src/partial_rebuild.rs` |
| `pub fn should_trigger_partial_rebuild( tracker: &TraversalTracker, tombstone_map: &BTreeMap<u64, bool>, global_tombstone_ratio: f32, config: &PartialRebuildConfig, ) -> Option<Vec<u64>>` | Entscheidet ob ein lokaler Partial-Rebuild ausgelöst werden soll. Returns `Some(hot_node_ids)` wenn Partial-Rebuild ausgelöst werden soll,… | `src/partial_rebuild.rs` |
| `pub fn connections_offset(&self) -> u64` | — | `src/persistence/header.rs` |
| `pub fn dimension(&self) -> u32` | — | `src/persistence/header.rs` |
| `pub fn doc_id_width(&self) -> u8` | — | `src/persistence/header.rs` |
| `pub fn encoded_len(prefix: &[u8]) -> Result<usize>` | Länge des Headers laut Versionsfeld (WP-V02 Schritt 3, ersetzt den Größen-Fallback). `prefix` sind die ersten 64 Bytes (gemeinsam für alle… | `src/persistence/header.rs` |
| `pub fn entry_point(&self) -> i64` | — | `src/persistence/header.rs` |
| `pub fn is_quantized(&self) -> bool` | — | `src/persistence/header.rs` |
| `pub fn last_tx_id(&self) -> u64` | — | `src/persistence/header.rs` |
| `pub fn m(&self) -> u32` | — | `src/persistence/header.rs` |
| `pub fn magic(&self) -> u32` | — | `src/persistence/header.rs` |
| `pub fn metric(&self) -> u8` | — | `src/persistence/header.rs` |
| `pub fn new( dimension: u32, m: u32, metric: u8, quantized: u8, q_min: f32, q_max: f32, node_count: u64, entry_point: i64, nodes_offset: u64, connections_offset: u64, last_tx_id: u64, ) -> Self` | — | `src/persistence/header.rs` |
| `pub fn new_v2( dimension: u32, m: u32, metric: u8, quantized: u8, q_min: f32, q_max: f32, node_count: u64, entry_point: i64, nodes_offset: u64, connections_offset: u64, last_tx_id: u64, quant_calibration_offset: u64, quant_calibration_len: u32, ) -> Self` | — | `src/persistence/header.rs` |
| `pub fn new_v2_with_bias( dimension: u32, m: u32, metric: u8, quantized: u8, q_min: f32, q_max: f32, node_count: u64, entry_point: i64, nodes_offset: u64, connections_offset: u64, last_tx_id: u64, quant_calibration_offset: u64, quant_calibration_len: u32, sq8_…` | — | `src/persistence/header.rs` |
| `pub fn new_v3_with_bias( dimension: u32, m: u32, metric: u8, quantized: u8, q_min: f32, q_max: f32, node_count: u64, entry_point: i64, nodes_offset: u64, connections_offset: u64, last_tx_id: u64, quant_calibration_offset: u64, quant_calibration_len: u32, sq8_…` | — | `src/persistence/header.rs` |
| `pub fn new_v4_with_bias( dimension: u32, m: u32, metric: u8, quantized: u8, q_min: f32, q_max: f32, node_count: u64, entry_point: i64, nodes_offset: u64, connections_offset: u64, last_tx_id: u64, quant_calibration_offset: u64, quant_calibration_len: u32, sq8_…` | — | `src/persistence/header.rs` |
| `pub fn node_count(&self) -> u64` | — | `src/persistence/header.rs` |
| `pub fn nodes_offset(&self) -> u64` | — | `src/persistence/header.rs` |
| `pub fn q_max(&self) -> f32` | — | `src/persistence/header.rs` |
| `pub fn q_min(&self) -> f32` | — | `src/persistence/header.rs` |
| `pub fn q_range(&self) -> (f32, f32)` | — | `src/persistence/header.rs` |
| `pub fn quant_calibration_len(&self) -> u32` | — | `src/persistence/header.rs` |
| `pub fn quant_calibration_offset(&self) -> u64` | — | `src/persistence/header.rs` |
| `pub fn quantized(&self) -> u8` | — | `src/persistence/header.rs` |
| `pub fn set_connections_offset(&mut self, offset: u64)` | — | `src/persistence/header.rs` |
| `pub fn sq8_bias(&self) -> Sq8Bias` | — | `src/persistence/header.rs` |
| `pub fn sq8_bias_mean(&self) -> f32` | — | `src/persistence/header.rs` |
| `pub fn sq8_bias_variance(&self) -> f32` | — | `src/persistence/header.rs` |
| `pub fn to_bytes(self) -> [u8` | — | `src/persistence/header.rs` |
| `pub fn try_from_bytes(bytes: &[u8]) -> Result<Self>` | — | `src/persistence/header.rs` |
| `pub fn version(&self) -> u16` | — | `src/persistence/header.rs` |
| `pub fn bytes(&self) -> &[u8]` | Rohbytes der gemappten Datei (read-only). | `src/persistence/mmap.rs` |
| `pub fn connections_lossy(&self, idx: usize, layer: usize) -> Vec<u32>` | Nachbarliste von Knoten `idx` auf `layer`; ein Lesefehler wird gemeldet und als leer behandelt. Für Traversierung und Reparatur, die einen… | `src/persistence/mmap.rs` |
| `pub fn get_connections(&self, record: &NodeRecord, layer: usize) -> Result<Vec<u32>>` | — | `src/persistence/mmap.rs` |
| `pub fn get_node_record(&self, index: usize) -> Result<NodeRecord>` | — | `src/persistence/mmap.rs` |
| `pub fn get_vector(&self, record: &NodeRecord) -> Result<&[u8]>` | — | `src/persistence/mmap.rs` |
| `pub fn header(&self) -> &HnswHeader` | Geparster Header. | `src/persistence/mmap.rs` |
| `pub fn mapped_len(&self) -> usize` | Länge der gemappten Datei in Bytes. | `src/persistence/mmap.rs` |
| `pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self>` | Öffnet eine Indexdatei im Modus [`OpenMode::Full`] (volle Prüfsumme, bisheriges Verhalten). | `src/persistence/mmap.rs` |
| `pub async fn open_async(path: impl AsRef<std::path::Path> + Send) -> Result<Self>` | — | `src/persistence/mmap.rs` |
| `pub fn open_with(path: impl AsRef<std::path::Path>, mode: OpenMode) -> Result<Self>` | Öffnet eine Indexdatei im gewählten Prüfmodus. Die Headerlänge folgt aus dem Versionsfeld ([`HnswHeader::encoded_len`]), nie aus der Dateig… | `src/persistence/mmap.rs` |
| `pub fn path(&self) -> Option<&std::path::Path>` | Quellpfad der gemappten Datei. | `src/persistence/mmap.rs` |
| `pub fn verify_integrity(&self) -> Result<()>` | Volle Integritätsprüfung (BLAKE3 über die Nutzdaten, O(Dateigröße)). Für Dateien, die mit [`OpenMode::Fast`] geöffnet wurden. V1/V2 tragen… | `src/persistence/mmap.rs` |
| `pub fn from_bytes(bytes: &[u8]) -> Result<Self>` | — | `src/persistence/node.rs` |
| `pub fn to_bytes(self) -> Vec<u8>` | — | `src/persistence/node.rs` |
| `pub fn asymmetric_dist( &self, query: &[f32], quantized: &[u8], metric: DistanceMetric, ) -> crate::error::Result<f32>` | Computes the asymmetric distance between an exact query and a quantized vector. Optimized for zero allocations via inline dequantization. | `src/quantize/mod.rs` |
| `pub fn calculate_vector_drift(&self, vector: &[f32]) -> f32` | Calculates quantization drift for a single vector as the fraction of dimensions falling outside `[mins[i], maxes[i]]`. This is a **pure cal… | `src/quantize/mod.rs` |
| `pub fn check_drift(&self, vector: &[f32]) -> f32` | Legacy pure drift calculation wrapper for [`calculate_vector_drift`](Self::calculate_vector_drift). # Deprecated Renamed to [`calculate_vec… | `src/quantize/mod.rs` |
| `pub fn dequantize(&self, vector: &[u8]) -> crate::error::Result<Vec<f32>>` | Dequantizes a `u8` vector back to `f32`. | `src/quantize/mod.rs` |
| `pub fn dimension(&self) -> usize` | Returns the target dimension of the quantizer. | `src/quantize/mod.rs` |
| `pub fn drift_ratio(&self) -> f32` | Returns the fraction of quantized queries that contained values outside the trained min/max range. This is a **stateful metric** reflecting… | `src/quantize/mod.rs` |
| `pub fn inv_scales(&self) -> &[f32]` | Returns a reference to per-dimension inverse scale values. | `src/quantize/mod.rs` |
| `pub fn is_rebuild_required(&self, threshold: f32) -> bool` | Checks if recalibration / index rebuild is required based on cumulative quantization drift ratio. Requires at least 20 queries to avoid fal… | `src/quantize/mod.rs` |
| `pub fn max_reconstruction_error_per_dim(&self, dim: usize) -> Option<f32>` | Returns the theoretical maximum quantization reconstruction error bound for dimension `dim`. According to INV-SQ8-ERROR-BOUND-1: $$e_i \le… | `src/quantize/mod.rs` |
| `pub fn maxes(&self) -> &[f32]` | Returns a reference to per-dimension maximum values. | `src/quantize/mod.rs` |
| `pub fn mins(&self) -> &[f32]` | Returns a reference to per-dimension minimum values. | `src/quantize/mod.rs` |
| `pub fn quantize(&self, vector: &[f32]) -> crate::error::Result<Vec<u8>>` | Quantizes an `f32` vector to `u8`. | `src/quantize/mod.rs` |
| `pub fn scales(&self) -> &[f32]` | Returns a reference to per-dimension scale values. | `src/quantize/mod.rs` |
| `pub fn symmetric_dist( &self, q1: &[u8], q2: &[u8], metric: DistanceMetric, ) -> crate::error::Result<f32>` | Computes symmetric (approximate) distance purely in u8. Optimized for zero allocations via inline dequantization. | `src/quantize/mod.rs` |
| `pub fn train(batch: &[&[f32]], dimension: usize) -> Self` | Creates a new ScalarQuantizer trained on a batch of vectors to find per-dimension min/max. For long-lived or growing collections, callers s… | `src/quantize/mod.rs` |
| `pub fn train_with_percentiles( batch: &[&[f32]], dimension: usize, p_low: f32, p_high: f32, ) -> Self` | Creates a new ScalarQuantizer trained on a batch of vectors with custom percentile bounds. | `src/quantize/mod.rs` |
| `pub fn try_train(batch: &[&[f32]], dimension: usize) -> crate::error::Result<Self>` | Creates a new ScalarQuantizer trained on a batch of vectors to find per-dimension min/max. For long-lived or growing collections, callers s… | `src/quantize/mod.rs` |
| `pub fn try_train_with_percentiles( batch: &[&[f32]], dimension: usize, p_low: f32, p_high: f32, ) -> crate::error::Result<Self>` | Safely creates a new ScalarQuantizer trained on a batch of vectors using custom percentile clipping bounds. Range `p_low` and `p_high` must… | `src/quantize/mod.rs` |
| `pub fn from_key(key: &str) -> Result<Self, crate::error::VectorError>` | Erzeugt eine DocId aus einem Schlüssel-String via Hashing. | `src/types.rs` |
| `pub fn inner(&self) -> u64` | Rohwert der Transaktions-ID. | `src/types.rs` |
| `pub fn new(doc_id: DocId, score: f32, distance: f32) -> Self` | Erzeugt ein neues ScoredDocument. | `src/types.rs` |
| `pub fn new() -> Self` | Erstellt eine neue [`SystemClock`]. | `src/types.rs` |
| `pub fn new(seed: u64) -> Self` | Erstellt einen neuen Generator mit Seed. | `src/types.rs` |


---

## `contextra-text`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | Fertig |
| **Zweck** | BM25/BM25F-Volltextindexierung und deutsche Kompositazerlegung. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `bincode`, `blake3`, `bytes`, `futures`, `itoa`, `parking_lot`, `regex`, `serde`, `thiserror`, `tracing`, `unicode-segmentation` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod contract;
pub mod error;
pub mod memory_index;
pub mod traits;
pub mod types;
pub mod bm25;
pub mod domain;
pub mod erasure;
pub mod inverted;
pub mod morphology;
pub mod posting_list;
pub mod stream;
pub mod tokenizer;
pub mod wand;
pub use contract::{Clock, DocKey, Epoch, Error as ContractError, Result as ContractResult, Rng};
pub use error::{Result as LocalResult, TextError};
pub use memory_index::{CompactStats, MemoryTextIndex};
pub use traits::{Index, Maintain};
pub use types::{DocId as LocalDocId, TextHit, MAX_SEARCH_K as LOCAL_MAX_SEARCH_K};
pub use bm25::{score_term_bm25f, FieldId, FieldWeight, BM25, BM25F};
pub use domain::{DomainVocabulary, LegalDomainVocabulary, MedicalDomainVocabulary};
pub use erasure::{TextErasure, TextErasureConfig, TextTxSource};
pub use inverted::{text_scanner, InvertedIndex, Language, TextScanner};
pub use morphology::{normalize_umlauts, GermanCompoundSplitter, MorphologicalTokenizer};
pub use posting_list::{Posting, PostingList, ResidentPostingIndex};
pub use stream::{Bm25CandidateStream, DEFAULT_STREAM_BATCH_SIZE};
pub use tokenizer::{DefaultTokenizer, GermanMorphTokenizer, Tokenizer};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["std", "types-compat"]` |
| `std` | `[]` |
| `inspect` | `[]` |
| `types-compat` | `["dep:contextra-types", "dep:contextra-ports"]` |
| `bm25f` | `[]` |
| `docid-128` | `["contextra-types?/docid-128"]` |

### Schnittstellen — Public Traits (10)

**`Analyzer`** — *Trait für vollständige Textanalyse-Pipelines (`Tokenizer -> Filter* -> Stemmer`). Garantiert den identischen Ergebnisvertrag für Dokumenten-Indexierung und Abfrage.* (`src/tokenizer.rs`)

```rust
pub trait Analyzer : Send + Sync {
/// Analysiert den gegebenen Text und liefert eine strukturierte Token-Sequenz.
    fn analyze(&self, text: &str) -> Result<Vec<Token>>;

    /// Liefert die stabile, kryptographisch eindeutige Fingerprint-Zeichenkette
    /// bestehend aus Name, Version und Konfigurations-Hash.
    fn fingerprint(&self) -> String;
}
```

**`Clock`** — ** (`src/contract.rs`)

```rust
pub trait Clock : Send + Sync {
fn now_unix_ms(&self) -> u64;
}
```

**`DomainVocabulary`** — *Trait für domänenspezifische Vokabularpakete (z. B. Recht und Medizin).* (`src/domain/mod.rs`)

```rust
pub trait DomainVocabulary : Send + Sync {
/// Domänenspezifische Komposita-Bausteine (Ergänzung zum KMU-Basiswörterbuch).
    fn compound_stems(&self) -> &'static [&'static str];
    /// Fachbegriffe, die NICHT als Stopwort behandelt werden dürfen, selbst wenn sie kurz/häufig sind
    /// (z. B. "Klage", "Akte" im juristischen Kontext).
    fn protected_terms(&self) -> &'static [&'static str];
    /// Kurzname für Logging/Konfiguration, z. B. "legal_de", "medical_de".
    fn domain_id(&self) -> &'static str;
}
```

**`Index`** — *Kern-Index-Schnittstelle (Klasse A / SPEC §4.3).* (`src/traits.rs`)

```rust
pub trait Index<Id, Query: ?Sized> {
/// Treffertyp der Suchoperation.
    type Hit;

    /// Fügt ein Dokument mit gegebener ID und Byte-Nutzlast in den Index ein.
    fn insert(&mut self, id: Id, payload: &[u8]) -> Result<()>;

    /// Entfernt ein Dokument anhand seiner ID aus dem Index.
    ///
    /// Gibt `true` zurück, wenn das Dokument vorhanden war und gelöscht wurde.
    fn remove(&mut self, id: &Id) -> Result<bool>;

    /// Führt eine Suche anhand der Query aus und liefert bis zu `limit` Treffer zurück.
    fn search(&self, query: &Query, limit: usize) -> Result<Vec<Self::Hit>>;
}
```

**`Maintain`** — *Neutrale Wartungsschnittstelle (Klasse A / SPEC §4.3).* (`src/traits.rs`)

```rust
pub trait Maintain {
/// Statistiktyp der Kompaktierungsoperation.
    type Stats;

    /// Führt eine Kompaktierung durch und gibt Segmente bzw. gelöschte Einträge tatsächlich frei.
    fn compact(&mut self) -> Result<Self::Stats>;

    /// Bereinigt fragmentierte interne Strukturen.
    fn vacuum(&mut self) -> Result<()>;
}
```

**`MorphologicalTokenizer`** — *Trait für morphologische Zerlegung von Wörtern in ihre Grundbestandteile. # Eingabevertrag Eingegebene Wörter MÜSSEN vor dem Aufruf von `decompose` in Kleinbuchstaben vorliegen und idealerweise mit [`normalize_umlauts`] vorbereitet sein. Bei Großbuchstaben od…* (`src/morphology/compound_splitter.rs`)

```rust
pub trait MorphologicalTokenizer : Send + Sync {
/// Zerlegt ein Token in morphologische Komponenten (Teilwörter).
    fn decompose<'a>(&self, token: &'a str) -> Vec<&'a str>;

    /// Liefert den Sprachcode (z. B. "de").
    fn language(&self) -> &str;
}
```

**`Rng`** — ** (`src/contract.rs`)

```rust
pub trait Rng : Send {
fn next_u64(&mut self) -> u64;
}
```

**`TextTxSource`** — *Liefert Transaktions-IDs; Commit und Rollback bleiben beim Storage-Port.* (`src/erasure.rs`)

```rust
pub trait TextTxSource : Send + Sync {
fn begin<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>;
    fn rollback<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<()>>;
    /// Registers posting-key version collapse after the commit sequence is known.
    fn register_collapse<'a>(
        &'a self,
        keys: Vec<Vec<u8>>,
        seq: contextra_types::Seq,
    ) -> BoxFuture<'a, Result<()>>;
}
```

**`TokenFilter`** — *Trait für Token-Filter in einer Analyse-Pipeline.* (`src/tokenizer.rs`)

```rust
pub trait TokenFilter : Send + Sync {
/// Wendet den Filter auf eine Sequenz von Tokens an.
    fn filter(&self, tokens: Vec<Token>) -> Vec<Token>;
    /// Eindeutiger Bezeichner des Filters für die Fingerprint-Generierung.
    fn filter_id(&self) -> &str;
}
```

**`Tokenizer`** — *Trait für Text-Tokenizer mit unterschiedlichen Filter- oder Zerlegungsstrategien.* (`src/tokenizer.rs`)

```rust
pub trait Tokenizer : Send + Sync {
/// Zerlegt den übergebenen Text in kleingeschriebene Wort-Token und filtert Stoppwörter heraus.
    fn tokenize(&self, text: &str) -> Vec<String>;
}
```

### Öffentliche Datentypen — Structs (34)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AnalyzerPipeline` | `{ name: String, version: u32, limits: PipelineLimits, normalization: NormalizationPolicy, stopwords: Option<BTreeSet<String>>, filters: Vec<Arc<dyn TokenFilter>>… }` | Modulare, konfigurierbare Textanalyse-Pipeline. | `src/tokenizer.rs` |
| `BM25` | `{ pub k1: f32, pub b: f32, }` | Konfigurationsparameter für das BM25-Scoring-Modell. - `k1`: Steuert die Sättigung der Termhäufigkeit (TF). Standardwert: 1.5. - `b`: Steuert den Ein… | `src/bm25.rs` |
| `BM25F` | `{ pub k1: f32, pub field_weights: Vec<FieldWeight>, cached_weights: Vec<(FieldId, f32, f32)>, }` | Konfiguration für feldgewichtetes BM25F-Scoring (§11.3). | `src/bm25.rs` |
| `Bm25CandidateStream` | `{ index: &'a InvertedIndex<S>, query: String, max_seq: Option<u64>, batch_size: usize, buffer: VecDeque<(DocId, f32)>, seen: BTreeSet<DocId>, fetched_k: usize, y… }` | Asynchroner Pull-Stream zum bedarfsgerechten Nachladen von BM25-Kandidaten. # Kandidaten-Sortierung & Determinismus Ergebnisse werden strikt determin… | `src/stream.rs` |
| `Bm25Scorer` | `{ index: InvertedIndex<S>, }` | Berechnet Begriffsgewichte und wendet die Standard-BM25-Relevanzbewertung an. `Bm25Scorer` fungiert als primäre Integrationsfassade für den Port [`Te… | `src/lib.rs` |
| `BoundedTopK` | `{ heap: BinaryHeap<Bm25Candidate>, capacity: usize, }` | Begrenzter Min-Heap zur effizienten Verwaltung der K besten Treffer. | `src/wand.rs` |
| `CompactStats` | `{ /// Anzahl physisch bereinigter Tombstones. pub purged_docs: usize, /// Anzahl verbliebener aktiver Dokumente. pub active_docs: usize, }` | Statistiken über den Kompaktierungsvorgang. | `src/memory_index.rs` |
| `DefaultTokenizer` | `(tuple/unit)` | Standard-Tokenizer basierend auf Unicode-Wortgrenzen und generischen Stoppwörtern. | `src/tokenizer.rs` |
| `DocId` | `(tuple/unit)` | Standard 64-Bit Dokument-Identifikator. | `src/types.rs` |
| `DocId` | `(tuple/unit)` | 128-Bit Dokument-Identifikator bei aktiviertem `docid-128` Feature. | `src/types.rs` |
| `DocKey` | `(tuple/unit)` | — | `src/contract.rs` |
| `Epoch` | `(tuple/unit)` | — | `src/contract.rs` |
| `FieldWeight` | `{ pub field_id: FieldId, pub weight: f32, pub b: f32, }` | Feldgewichtungskonfiguration für ein bestimmtes Feld in BM25F. | `src/bm25.rs` |
| `FlatTrie` | `{ nodes: Vec<FlatTrieNode>, edges: Vec<(u8, u32)>, }` | Cache-lokaler, flacher Byte-Trie ohne `HashMap`-Pointer-Chasing (WP-15). Speichert alle Knoten in einem zusammenhängenden `Vec<FlatTrieNode>` und all… | `src/morphology/trie.rs` |
| `GermanCompoundSplitter` | `{ /// Minimum component length for splitting. min_component_len: usize, /// Maximum decomposition depth (number of segments). max_depth: usize, /// Cache-lokaler… }` | Deutscher Komposita-Zerleger basierend auf Dynamischer Programmierung und Fugenanalyse. # Funktionsweise & Algorithmus 1. **Eingebettetes Wörterbuch*… | `src/morphology/compound_splitter.rs` |
| `GermanMorphTokenizer` | `{ splitter: Arc<crate::morphology::GermanCompoundSplitter>, }` | Deutscher Tokenizer mit morphologischer Zerlegung von Wortzusammensetzungen. | `src/tokenizer.rs` |
| `IndexSnapshot` | `{ /// Opake, monotone Epochenmarke dieses Snapshots. pub epoch: Epoch, /// Invertiertes Wörterbuch mit sortierten Posting-Listen. pub postings: BTreeMap<String,… }` | Unveränderlicher Snapshot des Index für lock-freie, konsistente Lesezugriffe. | `src/memory_index.rs` |
| `InvertedIndex` | `{ storage: Arc<S>, prefix: Vec<u8>, namespace: String, tokenizer: Arc<dyn Tokenizer>, pub(crate) total_docs: Arc<AtomicU64>, pub(crate) total_tokens: Arc<AtomicU… }` | Persistenter invertierter Index über einer Kollektion im Storage-Backend. # Nebenläufigkeit & Sperrhierarchie: 1. `commit_lock` (`parking_lot::Mutex`… | `src/inverted/index_struct.rs` |
| `KeyInspection` | `{ /// Ob der Schlüssel in den aktiven Dokumentlängen vorkommt. pub in_doc_lengths: bool, /// Ob der Schlüssel aktuell als Tombstone markiert ist. pub is_tombston… }` | Prüfergebnis einer Schlüssel-Inspektion (Feature `inspect`). | `src/memory_index.rs` |
| `LegalDomainVocabulary` | `(tuple/unit)` | Deutsches Juristisches Fachvokabular zur Anbindung an [`DomainVocabulary`]. | `src/domain/legal_de.rs` |
| `MedicalDomainVocabulary` | `(tuple/unit)` | Deutsches Medizinisches Fachvokabular zur Anbindung an [`DomainVocabulary`]. | `src/domain/medical_de.rs` |
| `MemoryTextIndex` | `{ tokenizer: Arc<dyn Tokenizer>, scorer: BM25, snapshot: RwLock<Arc<IndexSnapshot>>, }` | Autarker, thread-sicherer In-Memory Volltextindex (Klasse A). Bietet die standardisierte Index-Schnittstelle gemäß SPEC §4.3 (`insert`, `remove`, `se… | `src/memory_index.rs` |
| `PipelineLimits` | `{ /// Maximale Eingabelänge in Bytes (Default: 1 MiB). pub max_input_length: usize, /// Maximale Tokenlänge in Bytes (Default: 256 Bytes). pub max_token_length:… }` | Konfigurierbare Ressourcen- und Sicherheitsgrenzen der Analyse-Pipeline. | `src/tokenizer.rs` |
| `Posting` | `{ /// Dokument-ID des Eintrags. pub doc_id: DocIdRaw, /// Termfrequenz (Häufigkeit des Terms in diesem Dokument). pub tf: u32, /// Gesamtlänge des Dokuments in T… }` | Kompakte Repräsentation eines einzelnen Vorkommens (Posting) im Index. 8-Byte ausgerichtet (`repr(C, align(8))`) für optimale CPU-Cacheline-Ausnutzun… | `src/posting_list.rs` |
| `PostingBlockInfo` | `{ /// Höchste Dokument-ID in diesem Block (ermöglicht schnelles Überspringen). pub max_doc_id: DocIdRaw, /// Maximale Termfrequenz innerhalb dieses Blocks. pub m… }` | Metadaten eines 64er-Posting-Blocks zur Berechnung oberer BM25-Schranken in Block-Max WAND. | `src/posting_list.rs` |
| `PostingList` | `{ postings: Vec<Posting>, blocks: Vec<PostingBlockInfo>, }` | Zusammenhängende, nach DocId sortierte Posting-Liste für einen Begriff. | `src/posting_list.rs` |
| `ResidentPostingIndex` | `{ index: RwLock<BTreeMap<String, Arc<PostingList>>>, }` | Speicherresidenter Lese-Cache für Posting-Listen mit RCU-Verwaltung. | `src/posting_list.rs` |
| `TextErasure` | `{ index: Arc<InvertedIndex<S>>, tx: Arc<dyn TextTxSource>, cfg: TextErasureConfig, gate: Arc<dyn ReadGate>, scanner: TextScanner<S>, erased_docs: RwLock<Arc<BTre… }` | ErasureLayer für genau einen Collection-Textindex. | `src/erasure.rs` |
| `TextErasureConfig` | `{ /// Maximale Zahl Terme pro Transaktion. pub terms_per_tx: usize, /// Dictionary-Fallback, wenn der Forward-Index bereits entfernt wurde. pub fallback_dictiona… }` | Begrenzungen für Textindex-Purge-Ticks. | `src/erasure.rs` |
| `TextHit` | `{ /// Eindeutige ID des Dokuments. pub doc_id: DocId, /// Berechneter BM25-Relevanz-Score. pub score: f32, }` | Ergebnisdokument mit Relevanz-Score für BM25-Suchen. | `src/types.rs` |
| `TextIndexMetadata` | `{ /// Gesamtzahl der aktiven Dokumente im Index. pub total_docs: u64, /// Gesamtzahl aller indizierten Token über alle Dokumente. pub total_tokens: u64, /// Fest… }` | Konsolidierte Metadaten des Textindex zur persistenten Speicherung im Schlüssel `meta:stats`. | `src/inverted/types.rs` |
| `TextScanner` | `{ index: Arc<InvertedIndex<S>>, erasure_scope: Arc<parking_lot::RwLock<Option<ErasureScope>>>, /// Dokument-Treffer `(Dokument, Ziel-Dokumente)`; Scan und Positi… }` | Scanner zur Feststellung verbleibender Restdaten im Textindex. | `src/inverted/scanner.rs` |
| `Token` | `{ /// Normalisierter Termwert. pub term: String, /// Start-Byte-Offset im Originaltext (auf gültiger Zeichengrenze). pub start_offset: usize, /// End-Byte-Offset… }` | Repräsentiert ein strukturiertes Token aus der Textanalyse-Pipeline. Ein Token umfasst den extrahierten Term, Byte-Offsets in den Originaltext (stets… | `src/tokenizer.rs` |
| `WandSearchResult` | `{ /// Gefundene Trefferdokumente mit Relevanzwert. pub results: Vec<(DocId, f32)>, /// Anzahl tatsächlich voll berechneter Dokumente (Pruning-Effektivitätsmetrik… }` | Ergebnis einer Block-Max-WAND-Suche inklusive Top-K-Treffern und Metadaten über evaluierte Dokumente. | `src/wand.rs` |

### Öffentliche Datentypen — Enums (5)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `Error` | `#[error("ungültige Eingabedaten: {0}")] InvalidInput(&'static str), #[error("Kapazitätsgrenze überschritten: gefordert {requested}, maximal {maximum}")] CapacityExceeded { requested: usize, maximum:…` | — | `src/contract.rs` |
| `Language` | `/// Englischer Standard-Tokenizer (Unicode-Wortgrenzen + Stoppwortfilterung). #[default] English, /// Deutscher morphologischer Tokenizer (Komposita-Zerlegung + Umlaut-Normalisierung). German, /// Be…` | Unterstützte Sprachen und Tokenisierungsstrategien für den invertierten Index. Steuert, welcher Tokenizer für die Dokumentenindizierung und Suchabfra… | `src/inverted/types.rs` |
| `NormalizationPolicy` | `/// Nur Unicode Lowercasing. #[default] Lowercase, /// NFKC-Normalisierung (Ligaturen auflösen, ZWJ/Formatzeichen entfernen, Fullwidth normalisieren) + Lowercasing. Nfkc, /// Spezifische deutsche Uml…` | Konfigurierbare Normalisierungsrichtlinie für Textanalyse. | `src/tokenizer.rs` |
| `OverflowPolicy` | `/// Überschüssige Eingaben oder Token werden deterministisch abgeschnitten. #[default] Truncate, /// Eine Überschreitung führt zu einem Fail-Closed Fehler. Error,` | Strategie bei Überschreitung konfigurierter Kapazitätsgrenzen. | `src/tokenizer.rs` |
| `TextError` | `/// Ungültige Eingabedaten (z. B. leere/ungültige Abfrage, ungültige Scoring-Parameter). #[error("ungültige Eingabedaten: {0}")] InvalidInput(String), /// Fehler bei Textanalyse, Regex oder Tokenisie…` | Typisierter Fehler für Volltextindexierung, Tokenisierung und Scoring. | `src/error.rs` |

### Typ-Aliase (5)

| Alias | Definition | Beschreibung |
|---|---|---|
| `DocIdRaw` | `type DocIdRaw= u64` | — |
| `DocIdRaw` | `type DocIdRaw= u128` | — |
| `FieldId` | `type FieldId= u32` | Eindeutige Kennung für Dokumentenfelder im feldgewichteten BM25F-Scoring. |
| `Result` | `type Result<T> = core::result::Result<T, Error>` | — |
| `Result` | `type Result<T> = core::result::Result<T, TextError>` | Einheitlicher Result-Typ für `contextra-text`. |

### Konstanten (11)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `BLOCK_SIZE` | `usize` | Blockgröße für die Block-Max-WAND-Zerlegung (64 Postings pro Block). |
| `BM25_B` | `f32` | Standard-b-Parameter für die Dokumentlängen-Normalisierung in BM25 (0.75). |
| `BM25_K1` | `f32` | Standard-k1-Parameter für die Termfrequenz-Sättigung in BM25 (1.5). |
| `DEFAULT_STREAM_BATCH_SIZE` | `usize` | Standard-Batch-Größe für das Nachladen von Kandidaten (16 Dokumente). |
| `MAX_DOC_BYTES` | `usize` | Maximale Dokumentgröße in Bytes (fail-closed, 10 MB). |
| `MAX_DOC_TERMS` | `usize` | Maximale Anzahl von Begriffen (Tokens) pro Dokument (fail-closed). |
| `MAX_POSTINGS_PER_TERM` | `usize` | Maximale Anzahl von Postings pro Term (fail-closed). |
| `MAX_SEARCH_K` | `usize` | Maximale Anzahl von Suchtreffern pro Anfrage (SPEC §11.3). |
| `MAX_STAGED_TRANSACTIONS` | `usize` | Maximale Anzahl gleichzeitig ungecommitteter Transaktionen (10.000). |
| `MAX_TEXT_BYTES` | `usize` | Maximale Textgröße pro Dokument (10 MiB) zur Begrenzung von Speicherverbrauch und DoS-Schutz. |
| `POSTING_LIST_V2_MAGIC` | `&[u8` | Magische Bytes für das kompakte V2-Posting-Listen-Format (`PL\x02\x00`). |

### Öffentliche Funktionen (104)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn new(k1: f32, b: f32) -> Result<Self>` | Erzeugt eine neue `BM25`-Instanz mit validierten Hyperparametern. # Fehler Liefert [`ContextraError::InvalidInput`], falls `k1 < 0.0` bzw.… | `src/bm25.rs` |
| `pub fn new(field_id: FieldId, weight: f32, b: f32) -> Result<Self>` | Erzeugt eine neue `FieldWeight`-Konfiguration nach Validierung von `weight` und `b`. | `src/bm25.rs` |
| `pub fn new(k1: f32, field_weights: Vec<FieldWeight>) -> Result<Self>` | Erzeugt ein neues BM25F-Modell mit Feldgewichtungen. | `src/bm25.rs` |
| `pub fn score_term(&self, tf: u32, doc_len: u32, avg_doc_len: f32, df: u32, n: u32) -> f32` | Berechnet den BM25-Score für einen Begriff mit den Parametern dieser Instanz. | `src/bm25.rs` |
| `pub fn score_term(tf: u32, doc_len: u32, avg_doc_len: f32, df: u32, n: u32) -> f32` | Berechnet den BM25-Score für einen Begriff mit den Standardparametern (`k1 = 1.5`, `b = 0.75`). # Parameter * `tf` - Termhäufigkeit (Term F… | `src/bm25.rs` |
| `pub fn score_term( &self, field_term_frequencies: &[(FieldId, u32, u32, f32)], df: u32, n: u32, ) -> f32` | Berechnet den BM25F-Score über mehrere Felder hinweg. | `src/bm25.rs` |
| `pub fn score_term_bm25f( field_term_frequencies: &[(FieldId, u32, u32, f32)], field_weights: &[(FieldId, f32, f32)], k1: f32, df: u32, n: u32, ) -> f32` | Berechnet den feldgewichteten BM25F-Score nach Robertson & Zaragoza (2004). Berechnet zunächst die gewichtete Pseudo-Termfrequenz über alle… | `src/bm25.rs` |
| `pub fn score_term_with_params( tf: u32, doc_len: u32, avg_doc_len: f32, df: u32, n: u32, k1: f32, b: f32, ) -> f32` | Berechnet den BM25-Score mit frei konfigurierbaren Parametern `k1` und `b`. # Ablauf 1. Schnellausstieg mit 0.0, wenn $N = 0$, $df = 0$ ode… | `src/bm25.rs` |
| `pub fn get_legal_compound_stems() -> &'static [&'static str]` | Liefert den statischen Slice aller juristischen Komposita-Wortstämme. | `src/domain/legal_de.rs` |
| `pub fn get_legal_protected_terms() -> &'static [&'static str]` | Liefert den statischen Slice aller juristischen geschützten Begriffe. | `src/domain/legal_de.rs` |
| `pub fn get_medical_compound_stems() -> &'static [&'static str]` | Liefert den statischen Slice aller medizinischen Komposita-Wortstämme. | `src/domain/medical_de.rs` |
| `pub fn get_medical_protected_terms() -> &'static [&'static str]` | Liefert den statischen Slice aller medizinischen geschützten Fachbegriffe. | `src/domain/medical_de.rs` |
| `pub fn new( index: Arc<InvertedIndex<S>>, tx: Arc<dyn TextTxSource>, cfg: TextErasureConfig, gate: Arc<dyn ReadGate>, ) -> Self` | Erzeugt eine Schicht für einen Collection-Index. | `src/erasure.rs` |
| `pub fn commit_lock(&self) -> &parking_lot::Mutex<()>` | Accessor for single-writer commit lock. | `src/inverted/index_struct.rs` |
| `pub async fn delete_document(&self, tx: TxId, doc_id: DocId) -> Result<()>` | Löscht ein Dokument logisch aus dem Index und markiert alle Terme mit Tombstones. | `src/inverted/index_struct.rs` |
| `pub async fn load_stats(&self) -> Result<()>` | Lädt die persistenten Statistiken (`meta:stats`) aus dem Storage in die atomaren In-Memory-Felder. | `src/inverted/index_struct.rs` |
| `pub fn new(storage: Arc<S>, namespace: &str) -> Self` | Erzeugt einen neuen invertierten Index mit englischem Standard-Tokenizer. | `src/inverted/index_struct.rs` |
| `pub fn new_with_language(storage: Arc<S>, namespace: &str, language: Language) -> Self` | Erzeugt einen neuen invertierten Index mit expliziter Sprachkonfiguration. # Language Selection Use `Language::from_iso("de")` for German,… | `src/inverted/index_struct.rs` |
| `pub fn prefix(&self) -> &[u8]` | Accessor for index storage prefix bytes. | `src/inverted/index_struct.rs` |
| `pub async fn resolve_tombstones(&self, tx: TxId) -> Result<u64>` | Löst aufgelaufene Tombstones (`tbs:{doc_id}:{term}`) auf und bereinigt verwaiste Posting-Listen. | `src/inverted/index_struct.rs` |
| `pub fn scope_keys_for(&self, doc_id: DocId) -> Vec<Vec<u8>>` | Exact storage keys owned by `doc_id` (`dl:` document length, `fw:` forward index). Used by the erase resolver; postings (`i:`/`plb:`) are p… | `src/inverted/index_struct.rs` |
| `pub async fn search_bm25( &self, query: &str, k: usize, max_seq: Option<u64>, ) -> Result<Vec<(DocId, f32)>>` | Führt eine Volltextsuche mit BM25 aus. | `src/inverted/index_struct.rs` |
| `pub async fn search_bm25_at( &self, query: &str, k: usize, max_seq: Option<u64>, ) -> Result<Vec<(DocId, f32)>>` | Führt eine Volltextsuche mit BM25 zu einer bestimmten MVCC-Snapshot-Sequenznummer aus. | `src/inverted/index_struct.rs` |
| `pub fn storage(&self) -> &Arc<S>` | Accessor for underlying storage engine. | `src/inverted/index_struct.rs` |
| `pub async fn upsert_document(&self, tx: TxId, doc_id: DocId, text: &str) -> Result<()>` | Fügt ein Dokument in den Index ein oder aktualisiert ein bestehendes. # Ablauf 1. Größenprüfung gegen `MAX_TEXT_BYTES`. 2. Tokenisierung un… | `src/inverted/index_struct.rs` |
| `pub fn with_tokenizer(mut self, tokenizer: Arc<dyn Tokenizer>) -> Self` | Konfiguriert einen benutzerdefinierten Tokenizer. | `src/inverted/index_struct.rs` |
| `pub fn new(index: Arc<InvertedIndex<S>>) -> Self` | Erzeugt einen neuen `TextScanner` für den übergebenen invertierten Index. | `src/inverted/scanner.rs` |
| `pub fn text_scanner<S: StorageEngine + 'static>( index: Arc<InvertedIndex<S>>, ) -> Arc<dyn LayerScanner>` | Erzeugt eine instanziierte Implementierung des [`LayerScanner`]-Ports für den Textindex. | `src/inverted/scanner.rs` |
| `pub fn from_iso(code: &str) -> Self` | Parst einen ISO-639-1 Sprachcode ("de", "de-AT", "en", "en-US"). Bewertet nur das primäre Subtag vor dem ersten Bindestrich. Unbekannte Cod… | `src/inverted/types.rs` |
| `pub fn new(storage: std::sync::Arc<S>, namespace: &str) -> Self` | Erzeugt eine neue `Bm25Scorer`-Instanz über der angegebenen Speicher-Engine. # Ablauf 1. Übernahme der Referenz auf die `StorageEngine`. 2.… | `src/lib.rs` |
| `pub fn current_epoch(&self) -> Epoch` | Liefert die aktuelle Epoche des Index. | `src/memory_index.rs` |
| `pub fn inspect_doc_lengths(&self) -> BTreeMap<DocKey, u32>` | Rohsicht-Inspektion der Dokumentlängen unter dem Feature `inspect`. | `src/memory_index.rs` |
| `pub fn inspect_key(&self, key: &DocKey) -> KeyInspection` | Rohsicht-Inspektion unter dem Feature `inspect`. | `src/memory_index.rs` |
| `pub fn inspect_postings(&self) -> BTreeMap<String, Vec<Posting>>` | Rohsicht-Inspektion aller Postings unter dem Feature `inspect`. | `src/memory_index.rs` |
| `pub fn is_empty(&self) -> bool` | Gibt an, ob der Index keine aktiven Dokumente enthält. | `src/memory_index.rs` |
| `pub fn len(&self) -> usize` | Liefert die Anzahl aktiver Dokumente im Index. | `src/memory_index.rs` |
| `pub fn new() -> Self` | Erzeugt einen neuen `MemoryTextIndex` mit Standard-Tokenizer und BM25-Scorer. | `src/memory_index.rs` |
| `pub fn search(&self, query_tokens: &[String], scorer: &BM25, limit: usize) -> Vec<TextHit>` | Sucht im unveränderlichen Snapshot anhand von BM25. | `src/memory_index.rs` |
| `pub fn snapshot(&self) -> Arc<IndexSnapshot>` | Liefert einen unveränderlichen Snapshot des Index (O(1) Lesezugriff). | `src/memory_index.rs` |
| `pub fn with_tokenizer(mut self, tokenizer: Arc<dyn Tokenizer>) -> Self` | Konfiguriert einen spezifischen Tokenizer. | `src/memory_index.rs` |
| `pub fn extend_vocabulary(&mut self, words: impl IntoIterator<Item = impl AsRef<str>>)` | Erweitert das Wörterbuch des Zerlegers dynamisch um zusätzliche Begriffe. | `src/morphology/compound_splitter.rs` |
| `pub fn max_depth(&self) -> usize` | Liefert die maximale Segmenttiefe. | `src/morphology/compound_splitter.rs` |
| `pub fn min_component_len(&self) -> usize` | Liefert die Mindestlänge für Teilkomponenten. | `src/morphology/compound_splitter.rs` |
| `pub fn new() -> Self` | Erzeugt einen neuen Zerleger mit der Standard-Mindestlänge (3 Zeichen) und Basis-Wortschatz. | `src/morphology/compound_splitter.rs` |
| `pub fn new_with_all_domains() -> Self` | Erzeugt einen Zerleger mit allen eingebauten Fachdomänen (Recht & Medizin). | `src/morphology/compound_splitter.rs` |
| `pub fn with_dictionary( min_len: usize, custom_words: impl IntoIterator<Item = impl AsRef<str>>, ) -> Self` | Erzeugt einen Zerleger mit benutzerdefiniertem Wörterbuch. | `src/morphology/compound_splitter.rs` |
| `pub fn with_domains(min_len: usize, domains: &[&dyn DomainVocabulary]) -> Self` | Erzeugt einen Zerleger erweitert um spezifische Fachvokabulare (z. B. Recht, Medizin). | `src/morphology/compound_splitter.rs` |
| `pub fn with_max_depth(mut self, max_depth: usize) -> Self` | Setzt die maximale Rekursions-/Segmenttiefe für Zerlegungen. | `src/morphology/compound_splitter.rs` |
| `pub fn with_min_length(min_len: usize) -> Self` | Erzeugt einen Zerleger mit konfigurierbarer Mindest-Segmentlänge. | `src/morphology/compound_splitter.rs` |
| `pub fn get_german_stopwords() -> &'static BTreeSet<String>` | Liefert die statische deutsche Stoppwort-Liste. Wird per [`OnceLock`] beim ersten Zugriff lazy initialisiert. Erweitert um hochfrequente de… | `src/morphology/stopwords.rs` |
| `pub fn normalize_umlauts(input: &str) -> String` | Normalisiert deutsche Umlaute und Sonderzeichen für robusten Volltextabgleich. # Ersetzungen - `ä` -> `"ae"` - `ö` -> `"oe"` - `ü` -> `"ue"… | `src/morphology/stopwords.rs` |
| `pub fn contains(&self, word: &str) -> bool` | Prüft, ob ein Wort exakt im FlatTrie enthalten ist. | `src/morphology/trie.rs` |
| `pub fn empty() -> Self` | Erzeugt einen leeren [`FlatTrie`]. | `src/morphology/trie.rs` |
| `pub fn extended_with<I, S>(&self, extra_words: I) -> Self where I: IntoIterator<Item = S>, S: AsRef<str>,` | Erzeugt einen erweiterten [`FlatTrie`], der alle bisherigen Wörter plus `extra_words` enthält. | `src/morphology/trie.rs` |
| `pub fn from_words<I, S>(words: I) -> Self where I: IntoIterator<Item = S>, S: AsRef<str>,` | Baut einen kompakten [`FlatTrie`] aus einem Iterator über Wörter (UTF-8-Bytes). | `src/morphology/trie.rs` |
| `pub fn is_terminal(&self, node: u32) -> bool` | Prüft, ob der angegebene Knoten ein terminales Wörterbuch-Wort markiert. | `src/morphology/trie.rs` |
| `pub fn starts_with(&self, prefix: &str) -> bool` | Prüft, ob ein Präfix im FlatTrie existiert. | `src/morphology/trie.rs` |
| `pub fn step(&self, node: u32, byte: u8) -> Option<u32>` | Geht im Trie einen einzelnen Byte-Schritt ab `node` weiter. Verwendet lineare Suche bei `<= 8` Kanten (cache-optimal) und binäre Suche darü… | `src/morphology/trie.rs` |
| `pub fn as_slice(&self) -> &[Posting]` | Liefert die Postings als Slice. | `src/posting_list.rs` |
| `pub fn blocks(&self) -> &[PostingBlockInfo]` | Liefert die Block-Max-Metadaten. | `src/posting_list.rs` |
| `pub fn clear(&self)` | Leert den gesamten Cache (z. B. bei vollständigem Index-Neuladen). | `src/posting_list.rs` |
| `pub fn decode_compact(bytes: &[u8]) -> Result<Self, ContextraError>` | Dekodiert eine Posting-Liste aus dem Delta-Varint-Format mit Fallback auf Legacy-Bincode. # Defensives Verhalten Weist unvollständige, abge… | `src/posting_list.rs` |
| `pub fn doc_id(&self) -> DocId` | — | `src/posting_list.rs` |
| `pub fn empty() -> Self` | Erzeugt eine leere Posting-Liste. | `src/posting_list.rs` |
| `pub fn encode_compact(&self) -> Result<Vec<u8>, ContextraError>` | Kodiert die Posting-Liste in das kompakte Binärformat mit Delta-Varint-Kompression. | `src/posting_list.rs` |
| `pub fn get(&self, term: &str) -> Option<Arc<PostingList>>` | Liefert eine referenzgezählte Posting-Liste für den Begriff, falls im Cache vorhanden. | `src/posting_list.rs` |
| `pub fn insert_list(&self, term: String, list: PostingList)` | Fügt eine Posting-Liste in den Index ein oder ersetzt sie. | `src/posting_list.rs` |
| `pub fn is_empty(&self) -> bool` | Prüft, ob die Liste leer ist. | `src/posting_list.rs` |
| `pub fn len(&self) -> usize` | Liefert die Anzahl der Einträge in der Liste. | `src/posting_list.rs` |
| `pub fn new(doc_id: DocId, tf: u32, doc_len: u32) -> Self` | — | `src/posting_list.rs` |
| `pub fn new(mut postings: Vec<Posting>) -> Self` | Erzeugt eine sortierte und deduplizierte Posting-Liste und berechnet die Block-Metadaten. | `src/posting_list.rs` |
| `pub fn new() -> Self` | Erzeugt einen leeren residenten Posting-Index. | `src/posting_list.rs` |
| `pub fn remove(&self, doc_id: DocId) -> Self` | Entfernt ein Posting per Copy-On-Write (RCU). | `src/posting_list.rs` |
| `pub fn remove_posting_from_terms(&self, terms: &[String], doc_id: DocId)` | Entfernt eine Dokument-ID aus den Posting-Listen mehrerer Begriffe per RCU. | `src/posting_list.rs` |
| `pub fn remove_terms(&self, terms: &[String])` | Entfernt die angegebenen Begriffe aus dem Cache (z. B. bei Rollback). | `src/posting_list.rs` |
| `pub fn terms(&self) -> Vec<String>` | Snapshot of resident dictionary terms for witness scans and scoped cache eviction. | `src/posting_list.rs` |
| `pub fn upsert(&self, posting: Posting) -> Self` | Fügt ein Posting per Copy-On-Write (RCU) ein oder aktualisiert einen bestehenden Eintrag. | `src/posting_list.rs` |
| `pub fn upsert_posting(&self, term: &str, posting: Posting)` | Fügt ein einzelnes Posting per RCU (Copy-On-Write) in die Posting-Liste des Begriffs ein. | `src/posting_list.rs` |
| `pub fn is_exhausted(&self) -> bool` | Prüft, ob der Stream vollständig erschöpft ist (keine gepufferten oder nachladbaren Elemente mehr). | `src/stream.rs` |
| `pub fn new( index: &'a InvertedIndex<S>, query: impl Into<String>, max_seq: Option<u64>, ) -> Self` | Erzeugt einen neuen Kandidaten-Stream für die übergebene Abfrage und Index-Snapshot. # Parameter - `index`: Referenz auf den invertierten I… | `src/stream.rs` |
| `pub async fn next_batch(&mut self) -> Result<Vec<(DocId, f32)>>` | Holt den nächsten Batch von Kandidaten-Dokumenten (bis zu `batch_size`). Liefert einen leeren Vektor, sobald der Stream erschöpft ist. # Ab… | `src/stream.rs` |
| `pub async fn next_doc(&mut self) -> Result<Option<DocId>>` | Holt die nächste einzelne Dokument-ID aus dem Stream. Liefert `Ok(None)`, wenn keine weiteren Treffer vorliegen. | `src/stream.rs` |
| `pub fn with_batch_size(mut self, n: usize) -> Self` | Konfiguriert eine benutzerdefinierte Batch-Größe (mindestens 1). | `src/stream.rs` |
| `pub fn yielded(&self) -> usize` | Liefert die Gesamtzahl aller bisher an den Aufrufer herausgegebenen Treffer. | `src/stream.rs` |
| `pub fn compile_protected_regex(pattern: &str) -> Result<Regex>` | Kompiliert ein reguläres Muster für geschützte Token mit Fail-Closed-Fehlerbehandlung. # Fehler Gibt [`ContextraError::Text`] zurück, falls… | `src/tokenizer.rs` |
| `pub fn default_english() -> Self` | Erzeugt die Standard-Pipeline für englischen und generischen Text. | `src/tokenizer.rs` |
| `pub fn default_german() -> Self` | Erzeugt die Standard-Pipeline für deutsche Texte inklusive Komposita-Zerlegung und Umlauten. | `src/tokenizer.rs` |
| `pub fn get_protected_regex() -> Result<&'static Regex>` | Liefert den gecachten regulären Standardausdruck für geschützte URLs und E-Mail-Adressen. | `src/tokenizer.rs` |
| `pub fn new( term: impl Into<String>, start_offset: usize, end_offset: usize, position_increment: usize, ) -> Self` | Erzeugt ein neues Token mit Term, Offsets und Positionsinkrement. | `src/tokenizer.rs` |
| `pub fn new(name: impl Into<String>, version: u32) -> Self` | Erzeugt eine neue leere Analyse-Pipeline mit Standard-Grenzen. | `src/tokenizer.rs` |
| `pub fn normalize(&self, text: &str) -> String` | Führt die Normalisierung deterministisch und idempotent auf dem String aus. | `src/tokenizer.rs` |
| `pub fn tokenize(text: &str) -> Vec<String>` | Hilfsfunktion zur Tokenisierung mit dem [`DefaultTokenizer`]. | `src/tokenizer.rs` |
| `pub fn try_new() -> Result<Self>` | Fallible Konstruktion eines `DefaultTokenizer` mit Validierung des regulären Schutzmusters. | `src/tokenizer.rs` |
| `pub fn try_new() -> Result<Self>` | Erzeugt eine neue Instanz des deutschen morphologischen Tokenizers. | `src/tokenizer.rs` |
| `pub fn with_filter(mut self, filter: Arc<dyn TokenFilter>) -> Self` | Fügt einen Token-Filter am Ende der Filterkette hinzu. | `src/tokenizer.rs` |
| `pub fn with_german_morphology( mut self, splitter: Arc<crate::morphology::GermanCompoundSplitter>, ) -> Self` | Aktiviert die deutsche Komposita-Zerlegung. | `src/tokenizer.rs` |
| `pub fn with_limits(mut self, limits: PipelineLimits) -> Self` | Konfiguriert die Ressourcen- und Sicherheitsgrenzen. | `src/tokenizer.rs` |
| `pub fn with_normalization(mut self, norm: NormalizationPolicy) -> Self` | Konfiguriert die Normalisierungsrichtlinie. | `src/tokenizer.rs` |
| `pub fn with_stopwords(mut self, stopwords: BTreeSet<String>) -> Self` | Konfiguriert die Stoppwortliste. | `src/tokenizer.rs` |
| `pub async fn block_max_wand_search<S: StorageEngine>( storage: &S, terms: &[String], resident_index: &crate::posting_list::ResidentPostingIndex, prefix_helper: impl Fn(&str) -> Vec<u8>, tombstone_key_helper: impl Fn(DocId, &str) -> Vec<u8>, doc_len_key_helper…` | — | `src/wand.rs` |
| `pub fn into_sorted_vec(self) -> Vec<(DocId, f32)>` | Konvertiert den Heap in einen nach Relevanz absteigend sortierten Ergebnisvektor. | `src/wand.rs` |
| `pub fn min_threshold(&self) -> f32` | Liefert den aktuellen Minimal-Score (Schwelle), den ein Kandidat übertreffen muss. | `src/wand.rs` |
| `pub fn new(capacity: usize) -> Self` | Erzeugt einen neuen `BoundedTopK`-Puffer mit maximaler Kapazität (`MAX_SEARCH_K`). | `src/wand.rs` |
| `pub fn push(&mut self, doc_id: DocId, score: f32)` | Fügt einen neuen Kandidaten ein, wenn er besser als der schlechteste bisherige Treffer ist. | `src/wand.rs` |


---

## `contextra-graph`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | Fertig |
| **Zweck** | Compressed Sparse Row (CSR) Graph, Forward-Push PPR, Leiden und Hyperkanten. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `arc-swap`, `bincode`, `blake3`, `bytes`, `parking_lot`, `serde`, `serde_json`, `thiserror`, `tracing` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod arc_slice;
pub mod cascade;
pub mod community;
pub mod csr;
pub mod erasure;
pub mod error;
pub mod hyperedge;
pub mod path_rag;
pub mod percolation;
pub mod ppr;
pub mod test_doubles;
pub use arc_slice::ArcSlice;
pub use cascade::{ cascade_invalidate_edges_for_superseded_doc, cascade_invalidate_hyperedges_for_superseded_doc, CascadeInvalidationReport, HyperedgeCascadeReport, MAX_HYPEREDGE_CASCADE_FANOUT, };
pub use community::{ detect_communities, CommunityAssignment, CommunityDetectionConfig, StarExpansionIterator, VirtualHyperedgeNode, };
pub use csr::CsrGraph;
pub use erasure::{GraphErasure, GraphScanner};
pub use error::GraphError as Error;
pub use error::{GraphError, GraphMutationError, Result};
pub use hyperedge::{ sort_dedup_entities, star_weight, ConsolidationNodesGuard, HyperEdge, HyperEdgeId, HyperEdgeView, RoleBinding, RoleId, HYPEREDGE_BY_ENTITY_PREFIX, HYPEREDGE_PREFIX, };
pub use path_rag::{EntityId, GraphPath, PathGraph, PathRAGConfig, PathRAGEngine};
pub use percolation::{ compute_percolation_health, find_rebonding_candidates, should_trigger_rebonding, PercolationConfig, };
pub use ppr::{DeletedView, PprContext};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |
| `types-compat` | `[]` |
| `ports-compat` | `[]` |
| `docid-128` | `["contextra-types/docid-128"]` |
| `graph-connectivity-health` | `[]` |
| `test-utils` | `[]` |

### Schnittstellen — Public Traits (1)

**`PathGraph`** — ** (`src/path_rag/mod.rs`)

```rust
pub trait PathGraph : Send + Sync {
fn neighbors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)>;
    fn predecessors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)>;

    /// Returns hyperedge IDs associated with the given entity (default: empty).
    fn hyperedges_for_entity(&self, _node: EntityId) -> Vec<HyperEdgeId> {
        Vec::new()
    }

    /// Resolves a HyperEdgeId to its full HyperEdge details (default: None).
    fn get_hyperedge(&self, _id: HyperEdgeId) -> Option<Arc<HyperEdge>> {
        None
    }

    /// Returns participant role bindings for a given hyperedge ID (default: resolves via get_hyperedge).
    fn hyperedge_participants(&self, id: HyperEdgeId) -> Arc<[RoleBinding]> {
        match self.get_hyperedge(id) {
            Some(he) => he.participants.clone(),
            None => Arc::from([]),
        }
    }
}
```

### Öffentliche Datentypen — Structs (35)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `ArcSlice` | `{ shared: Arc<[T]>, offset: usize, len: usize, }` | — | `src/arc_slice.rs` |
| `CascadeInvalidationReport` | `{ /// Number of edges tombstoned as a result of the superseded document. pub tombstoned_edge_count: usize, /// Unique node (entity) IDs affected by the tombstone… }` | — | `src/cascade.rs` |
| `CommunityAssignment` | `{ /// Entity ID. pub entity_id: EntityId, /// Community ID (represented as a 64-bit integer, initialized from the seed EntityId). pub community_id: u64, /// Comm… }` | — | `src/community.rs` |
| `CommunityDetectionConfig` | `{ /// Maximum number of propagation / modularity optimization iterations. pub max_iterations: u32, /// Seed for deterministic node traversal shuffling. pub seed:… }` | — | `src/community.rs` |
| `ConsolidationNodesGuard` | `{ entities: Vec<EntityId>, }` | — | `src/hyperedge.rs` |
| `CowIdMap` | `{ root: ShardTree<ahash::AHashMap<EntityId, InternalIndex>>, len: usize, }` | Zweistufig geshardete Copy-on-Write-Map für `EntityId -> InternalIndex` (1024 Shards). | `src/csr/inner/cow.rs` |
| `CowPendingEdges` | `{ root: ShardTree<ahash::AHashMap<InternalIndex, Arc<Vec<EdgePayload>>>>, node_count: usize, }` | Zweistufig geshardete Copy-on-Write-Map für `pending_edges` (`InternalIndex -> Vec<EdgePayload>`). Jeder Knoten besitzt seine eigene `Arc<Vec<EdgePay… | `src/csr/inner/cow.rs` |
| `CowSetMap` | `{ map: CowShardMap<K, Arc<BTreeSet<I>>>, }` | `Schlüssel -> geordnete Menge` mit teilbaren Mengen (`Arc<BTreeSet>`). | `src/csr/inner/cow_map.rs` |
| `CowShardMap` | `{ root: Root<K, V>, len: usize, }` | Zweistufig geshardete Copy-on-Write-Map (`BTreeMap`-Shards). | `src/csr/inner/cow_map.rs` |
| `CowVec` | `{ root: Vec<Arc<Vec<Arc<Vec<T>>>>>, len: usize, }` | Zweistufiger Copy-on-Write-Vektor mit Blockgröße 64 × 64 = 4096. | `src/csr/inner/cow.rs` |
| `CsrEdge` | `{ pub target: EntityId, pub weight: f32, pub edge_type: EdgeType, }` | — | `src/csr/types.rs` |
| `CsrGraph` | `{ pub config: CsrGraphConfig, pub inner: Arc<ArcSwap<GraphInner>>, pub write_state: Arc<Mutex<GraphInner>>, pub storage: Option<Arc<dyn StorageEngine>>, pub last… }` | — | `src/csr/graph_write/mod.rs` |
| `CsrGraphConfig` | `{ pub rebuild_threshold: usize, pub max_compaction_peak_memory_mb: Option<usize>, pub resource_tracker: Option<Arc<ResourceTracker>>, }` | — | `src/csr/types.rs` |
| `DeletedView` | `{ deleted_nodes: HashSet<usize>, }` | — | `src/ppr/types.rs` |
| `FaultConfig` | `{ /// If true, all file operations fail. pub fail_all: bool, }` | Fault configuration for crash simulation. | `src/test_doubles.rs` |
| `FaultVfs` | `{ files: Arc<RwLock<BTreeMap<std::path::PathBuf, Vec<u8>>>>, failing: Arc<parking_lot::Mutex<bool>>, }` | Simple in-memory fault-injecting VFS double for crash simulation tests. | `src/test_doubles.rs` |
| `GraphErasure` | `{ graph: Arc<CsrGraph>, scanner: GraphScanner, gated_docs: Arc<RwLock<BTreeSet<DocId>>>, gated_all: Arc<AtomicBool>, }` | Erasure-Layer-Implementierung für [`CsrGraph`] (`tombstone` + `compact` + Hyperedge-Purge). | `src/erasure.rs` |
| `GraphInner` | `{ pub(crate) id_map: CowIdMap, pub(crate) reverse_map: CowVec<EntityId>, pub(crate) entities: CowVec<Entity>, pub(crate) communities: Arc<HashMap<EntityId, u64>>… }` | — | `src/csr/inner/mod.rs` |
| `GraphPath` | `{ /// Knoten-Sequenz vom Start zum Ziel. pub nodes: Vec<EntityId>, /// Kantengewichte entlang des Pfades (len = nodes.len() - 1). pub edge_weights: Vec<f32>, ///… }` | — | `src/path_rag/mod.rs` |
| `GraphScanner` | `{ graph: Arc<CsrGraph>, /// Treffer-Prädikat `(Dokument, breiter Scope, Ziel-Dokumente)`; Scan und /// Positivkontrolle nutzen dasselbe (KA-01). detect: fn(DocId… }` | Scanner für den CSR-Graphen zur Verifikation vollständiger Dokumenten- und Collection-Löschung. | `src/erasure.rs` |
| `GraphStats` | `{ /// Number of active/committed nodes \|V\|. pub node_count: usize, /// Number of directed edges \|E\|. pub edge_count: usize, /// Average outgoing degree \|E\| / \|V\|… }` | — | `src/ppr/cost.rs` |
| `HyperEdge` | `{ /// Eindeutige ID der Hyperkante. pub id: HyperEdgeId, /// Prädikat/Typ der Hyperkante. pub predicate: EdgeType, /// Liste der Teilnehmer mit ihren Rollen. ///… }` | — | `src/hyperedge.rs` |
| `HyperEdgeView` | `{ pub edge: &'a HyperEdge, pub participants: ArcSlice<RoleBinding>, }` | — | `src/hyperedge.rs` |
| `HyperedgeCascadeReport` | `{ /// Hyperedges tombstoned synchronously in this cascade run (up to MAX_HYPEREDGE_CASCADE_FANOUT). pub invalidated: Vec<crate::hyperedge::HyperEdgeId>, /// Hype… }` | — | `src/cascade.rs` |
| `InMemoryStorageEngine` | `{ data: Arc<RwLock<BTreeMap<Vec<u8>, Vec<u8>>>>, last_tx: Arc<AtomicU64>, }` | In-memory storage engine double implementing `contextra_ports::StorageEngine`. | `src/test_doubles.rs` |
| `MemoryEstimate` | `{ pub shared_payload_bytes: usize, pub private_bytes: usize, }` | — | `src/csr/inner/estimate.rs` |
| `PathRAGConfig` | `{ /// Maximale Suchtiefe (Hop-Limit). pub max_hops: usize, /// Sufficiency-Schwelle: Pfade unter dieser Konfidenz werden gefiltert. pub sufficiency_threshold: f6… }` | — | `src/path_rag/mod.rs` |
| `PathRAGEngine` | `{ graph: G, pub config: PathRAGConfig, }` | — | `src/path_rag/mod.rs` |
| `PercolationConfig` | `{ /// Kritischer Perkolationsschwellenwert θ_perc. Default: 0.7. pub critical_threshold: f32, /// Similarity-Schwellenwert für Re-Bonding θ_bond. Default: 0.85.… }` | — | `src/percolation.rs` |
| `PersistedEdgePayload` | `{ pub weight: f32, #[serde(default, alias = "valid_from")] pub tx_valid_from: Option<TxId>, #[serde(default, alias = "valid_to")] pub tx_valid_to: Option<TxId>,… }` | — | `src/csr/types.rs` |
| `PprContext` | `{ pub(crate) valid_seeds: Vec<usize>, pub(crate) out_weight_sums: Vec<f32>, pub(crate) ranks: Vec<f32>, pub(crate) next_ranks: Vec<f32>, }` | — | `src/ppr/types.rs` |
| `PprCostEstimate` | `{ /// Estimated edge accesses for Andersen-Chung-Lang ForwardPush: $O(1 / (\epsilon \cdot \alpha))$. pub forward_push: f64, /// Estimated edge accesses for Dense… }` | — | `src/ppr/cost.rs` |
| `SnapshotPathGraph` | `{ inner: &'a GraphInner, as_of_tx: TxId, }` | — | `src/path_rag/snapshot.rs` |
| `StarExpansionIterator` | `{ inner: arc_swap::Guard<std::sync::Arc<crate::csr::inner::GraphInner>>, hyperedge_keys: Vec<crate::hyperedge::HyperEdgeId>, current_hyperedge_idx: usize, curren… }` | — | `src/community.rs` |
| `VirtualHyperedgeNode` | `{ /// ID der zugrundeliegenden Hyperkante. pub hyperedge_id: crate::hyperedge::HyperEdgeId, }` | — | `src/community.rs` |

### Öffentliche Datentypen — Enums (3)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `EdgeType` | `#[default] Default,` | — | `src/csr/types.rs` |
| `GraphError` | `/// Invalid input parameter or argument. #[error("Invalid input: {0}")] InvalidInput(String), /// Requested node, edge, or hyperedge not found. #[error("Not found: {0}")] NotFound(String), /// Graph…` | Canonical error taxonomy for `contextra-graph`. | `src/error.rs` |
| `GraphMutationError` | `/// Lock acquisition timed out. #[error("Lock acquisition timed out: {0}")] LockAcquisitionTimeout(String), /// Invalid role binding for hyperedge. #[error("Invalid role binding: {0}")] RoleBindingIn…` | Detailed errors occurring during graph mutations. | `src/error.rs` |

### Typ-Aliase (1)

| Alias | Definition | Beschreibung |
|---|---|---|
| `Result` | `type Result<T, E = GraphError> = std::result::Result<T, E>` | Crate-level Result type. |

### Konstanten (9)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `CASCADE_QUEUE_PREFIX` | `&str` | — |
| `DEFAULT_SUFFICIENCY_THRESHOLD` | `f64` | — |
| `HYPEREDGE_BY_ENTITY_PREFIX` | `&str` | — |
| `HYPEREDGE_PREFIX` | `&str` | — |
| `MAX_HYPEREDGE_CASCADE_FANOUT` | `usize` | — |
| `MAX_TRAVERSAL_HOPS` | `u8` | — |
| `MAX_VISITED_NODES` | `usize` | — |
| `SCORE_DECAY` | `f32` | — |
| `WALLCLOCK_TX_HEURISTIC_MIN` | `u64` | — |

### Öffentliche Funktionen (177)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn as_slice(&self) -> &[T]` | — | `src/arc_slice.rs` |
| `pub fn from_vec(vec: Vec<T>) -> Self` | — | `src/arc_slice.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/arc_slice.rs` |
| `pub fn len(&self) -> usize` | — | `src/arc_slice.rs` |
| `pub fn new(shared: Arc<[T]>) -> Self` | — | `src/arc_slice.rs` |
| `pub fn offset(&self) -> usize` | — | `src/arc_slice.rs` |
| `pub fn slice(&self, range: impl RangeBounds<usize>) -> Self` | — | `src/arc_slice.rs` |
| `pub fn try_slice(&self, range: impl RangeBounds<usize>) -> Option<Self>` | — | `src/arc_slice.rs` |
| `pub async fn cascade_invalidate_edges_for_superseded_doc( graph: &CsrGraph, superseded_doc_id: DocId, wal_seq: u64, ) -> Result<CascadeInvalidationReport>` | Tombstoniert alle Kanten, die von `superseded_doc_id` abgeleitet wurden, als Reaktion auf ein Supersedes-Ereignis. Idempotent: mehrfacher A… | `src/cascade.rs` |
| `pub async fn cascade_invalidate_hyperedges_for_superseded_doc( graph: &CsrGraph, superseded_doc_id: DocId, wal_seq: u64, ) -> Result<HyperedgeCascadeReport>` | Cascade invalidates hyperedges derived from `superseded_doc_id` with fan-out protection and recursive super-edge ancestor invalidation. Up… | `src/cascade.rs` |
| `pub fn topological_sort_hyperedge_closure( graph: &CsrGraph, closure_nodes: &[crate::hyperedge::HyperEdgeId], ) -> Vec<crate::hyperedge::HyperEdgeId>` | — | `src/cascade.rs` |
| `pub fn verify_doc_hyperedge_deletion_completeness( graph: &CsrGraph, target_doc_id: DocId, ) -> Result<()>` | — | `src/cascade.rs` |
| `pub async fn detect_communities( graph: &CsrGraph, config: &CommunityDetectionConfig, ) -> Result<Vec<CommunityAssignment>>` | Detects semantic communities in the given CSR graph using the deterministic Leiden algorithm. # Determinism and Reproducibility Guarantees… | `src/community.rs` |
| `pub fn new(hyperedge_id: u64) -> Self` | — | `src/community.rs` |
| `pub fn new(graph: &CsrGraph) -> Self` | — | `src/community.rs` |
| `pub fn next_with_weight(&mut self) -> Option<(EntityId, VirtualHyperedgeNode, f32)>` | — | `src/community.rs` |
| `pub async fn remove_entity(&self, tx: TxId, entity: EntityId) -> Result<()>` | Entfernt eine Entität samt aller ein- und ausgehenden Kanten und schreibt bei angebundenem Storage den Löschmarker. Unbekannte Entitäten si… | `src/csr/graph_index/mutations.rs` |
| `pub async fn delete_edge_persistence<S: StorageEngine + ?Sized>( &self, storage: &S, tx: TxId, from: &EntityId, to: &EntityId, ) -> Result<()>` | Löscht eine einzelne Edge aus dem übergebenen Storage. | `src/csr/graph_persist.rs` |
| `pub async fn load_from_storage<S: StorageEngine + ?Sized>(storage: &S) -> Result<Self>` | Lädt den kompletten Graph-Zustand aus dem Storage (beim Startup). | `src/csr/graph_persist.rs` |
| `pub async fn persist_edge<S: StorageEngine + ?Sized>( &self, storage: &S, tx: TxId, from: &EntityId, to: &EntityId, payload: &PersistedEdgePayload, ) -> Result<()>` | Persistiert eine einzelne Edge in den übergebenen Storage. | `src/csr/graph_persist.rs` |
| `pub async fn persist_entity<S: StorageEngine + ?Sized>( &self, storage: &S, tx: TxId, entity: &Entity, ) -> Result<()>` | Persistiert eine einzelne Entity in den übergebenen Storage. | `src/csr/graph_persist.rs` |
| `pub async fn get_communities_batch( &self, entity_ids: &[EntityId], ) -> Result<HashMap<EntityId, u64>>` | — | `src/csr/graph_read/communities.rs` |
| `pub fn set_communities_batch(&self, assignments: &[crate::CommunityAssignment])` | — | `src/csr/graph_read/communities.rs` |
| `pub fn compact(&self)` | — | `src/csr/graph_read/mod.rs` |
| `pub async fn compact_async(&self) -> Result<()>` | — | `src/csr/graph_read/mod.rs` |
| `pub fn edge_count(&self) -> usize` | — | `src/csr/graph_read/mod.rs` |
| `pub fn entity_count(&self) -> usize` | — | `src/csr/graph_read/mod.rs` |
| `pub fn entity_exists(&self, id: EntityId) -> bool` | — | `src/csr/graph_read/mod.rs` |
| `pub async fn is_entity_deleted(&self, entity: EntityId) -> bool` | — | `src/csr/graph_read/mod.rs` |
| `pub async fn neighbors(&self, start: EntityId) -> Result<Vec<EntityId>>` | — | `src/csr/graph_read/mod.rs` |
| `pub async fn deleted_view(&self) -> crate::DeletedView` | — | `src/csr/graph_read/pagerank.rs` |
| `pub async fn get_deleted_node_indices(&self) -> HashSet<usize>` | — | `src/csr/graph_read/pagerank.rs` |
| `pub async fn pagerank( &self, damping_factor: f32, max_iterations: usize, tolerance: f32, ) -> HashMap<EntityId, f32>` | — | `src/csr/graph_read/pagerank.rs` |
| `pub async fn personalized_page_rank_with_context_async( &self, seed_nodes: &[EntityId], config: &contextra_types::PprConfig, ctx: &mut crate::PprContext, ) -> Vec<(EntityId, f32)>` | — | `src/csr/graph_read/pagerank.rs` |
| `pub fn path_rag_at<'a>( &'a self, start_nodes: &'a [EntityId], max_hops: usize, seq_no: u64, ) -> contextra_ports::BoxFuture<'a, Result<Vec<(EntityId, f32)>>>` | — | `src/csr/graph_read/path_rag.rs` |
| `pub async fn add_edge( self: &Arc<Self>, from: EntityId, to: EntityId, weight: f32, tx_valid_from: Option<TxId>, tx_valid_to: Option<TxId>, business_valid_from: Option<i64>, business_valid_to: Option<i64>, source_doc_id: Option<DocId>, _predicate_hash: Option…` | — | `src/csr/graph_write/edge_mutation.rs` |
| `pub async fn insert_edge_direct( self: &Arc<Self>, from: EntityId, to: EntityId, weight: f32, ) -> Result<()>` | — | `src/csr/graph_write/edge_mutation.rs` |
| `pub async fn insert_edge_direct_with_bitemporal_validity( self: &Arc<Self>, from: EntityId, to: EntityId, weight: f32, tx_valid_from: Option<TxId>, tx_valid_to: Option<TxId>, business_valid_from: Option<i64>, business_valid_to: Option<i64>, source_doc_id: Opt…` | — | `src/csr/graph_write/edge_mutation.rs` |
| `pub async fn insert_edge_direct_with_validity( self: &Arc<Self>, from: EntityId, to: EntityId, weight: f32, tx_valid_from: Option<TxId>, tx_valid_to: Option<TxId>, ) -> Result<()>` | — | `src/csr/graph_write/edge_mutation.rs` |
| `pub fn load_edge_direct( &self, from: EntityId, to: EntityId, weight: f32, tx_valid_from: Option<TxId>, tx_valid_to: Option<TxId>, business_valid_from: Option<i64>, business_valid_to: Option<i64>, source_doc_id: Option<DocId>, ) -> Result<()>` | — | `src/csr/graph_write/edge_mutation.rs` |
| `pub fn insert_entity_direct(&self, entity: Entity) -> Result<()>` | — | `src/csr/graph_write/entity.rs` |
| `pub fn load_entity_direct(&self, entity: Entity) -> Result<()>` | — | `src/csr/graph_write/entity.rs` |
| `pub fn commit_super_edge_batch( &self, tombstone_ids: &[crate::hyperedge::HyperEdgeId], new_edges: Vec<crate::hyperedge::HyperEdge>, wal_tx: TxId, ) -> std::result::Result<(), GraphMutationError>` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn enqueue_cascade_deferred( &self, doc_id: DocId, hyperedge_ids: &[crate::hyperedge::HyperEdgeId], )` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn get_hyperedge( &self, id: crate::hyperedge::HyperEdgeId, ) -> Option<Arc<crate::hyperedge::HyperEdge>>` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn hyperedges_for_doc(&self, doc_id: DocId) -> Vec<crate::hyperedge::HyperEdgeId>` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn hyperedges_for_entity(&self, entity_id: EntityId) -> Vec<crate::hyperedge::HyperEdgeId>` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn insert_hyperedge(&self, edge: crate::hyperedge::HyperEdge)` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn insert_hyperedge_direct(&self, hyperedge: crate::hyperedge::HyperEdge)` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn max_hyperedge_id(&self) -> u64` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn parent_hyperedges_of( &self, child: crate::hyperedge::HyperEdgeId, ) -> Vec<crate::hyperedge::HyperEdgeId>` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn pending_cascade_queue_len(&self) -> usize` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub async fn persist_hyperedge( &self, tx: TxId, hyperedge: &crate::hyperedge::HyperEdge, ) -> Result<()>` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub async fn process_cascade_queue(&self, batch_size: usize, wal_tx: TxId) -> Result<usize>` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn relate_n_ary( &self, id: crate::hyperedge::HyperEdgeId, predicate: crate::csr::EdgeType, participants: Vec<crate::hyperedge::RoleBinding>, weight: f32, doc_id: Option<DocId>, ) -> std::result::Result<crate::hyperedge::HyperEdge, GraphMutationError>` | — | `src/csr/graph_write/hyperedge.rs` |
| `pub fn edges_for_doc(&self, doc_id: DocId) -> Vec<(EntityId, EntityId)>` | — | `src/csr/graph_write/mod.rs` |
| `pub fn estimate_compaction_peak_bytes(&self) -> usize` | — | `src/csr/graph_write/mod.rs` |
| `pub fn estimate_memory(&self, presized: bool) -> MemoryEstimate` | — | `src/csr/graph_write/mod.rs` |
| `pub fn estimate_memory_bytes(&self) -> usize` | — | `src/csr/graph_write/mod.rs` |
| `pub fn get_source_doc_id(&self, index: usize) -> Option<DocId>` | — | `src/csr/graph_write/mod.rs` |
| `pub fn inner_read(&self) -> arc_swap::Guard<Arc<GraphInner>>` | — | `src/csr/graph_write/mod.rs` |
| `pub fn new() -> Self` | — | `src/csr/graph_write/mod.rs` |
| `pub fn personalized_page_rank_at<'a>( &'a self, seed_nodes: &'a [contextra_types::EntityId], config: &'a contextra_types::PprConfig, seq_no: u64, ) -> contextra_ports::BoxFuture< 'a, contextra_types::Result<Vec<(contextra_types::EntityId, f32)>>, >` | Delegiert an [`GraphIndex::personalized_page_rank_at`]. | `src/csr/graph_write/mod.rs` |
| `pub fn rollback_to_tx<'a>( &'a self, tx_id: contextra_types::TxId, ) -> contextra_ports::BoxFuture<'a, contextra_types::Result<()>>` | Delegiert an [`GraphIndex::rollback_to_tx`]. | `src/csr/graph_write/mod.rs` |
| `pub fn set_storage(&mut self, storage: Arc<dyn StorageEngine>)` | — | `src/csr/graph_write/mod.rs` |
| `pub fn source_doc_id_at(&self, from: EntityId, to: EntityId) -> Option<DocId>` | — | `src/csr/graph_write/mod.rs` |
| `pub fn storage(&self) -> Option<Arc<dyn StorageEngine>>` | — | `src/csr/graph_write/mod.rs` |
| `pub fn with_config(config: CsrGraphConfig) -> Self` | — | `src/csr/graph_write/mod.rs` |
| `pub fn with_config_and_storage( config: CsrGraphConfig, storage: Arc<dyn StorageEngine>, ) -> Self` | — | `src/csr/graph_write/mod.rs` |
| `pub fn with_storage(storage: Arc<dyn StorageEngine>) -> Self` | — | `src/csr/graph_write/mod.rs` |
| `pub fn tombstone_hyperedge(&self, id: crate::hyperedge::HyperEdgeId, wal_tx: TxId) -> bool` | — | `src/csr/graph_write/tombstone.rs` |
| `pub fn compact(&mut self)` | — | `src/csr/inner/compaction.rs` |
| `pub fn get_or_create_index(&mut self, id: EntityId) -> InternalIndex` | — | `src/csr/inner/compaction.rs` |
| `pub fn capacity(&self) -> usize` | — | `src/csr/inner/cow.rs` |
| `pub fn capacity(&self) -> usize` | — | `src/csr/inner/cow.rs` |
| `pub fn capacity(&self) -> usize` | — | `src/csr/inner/cow.rs` |
| `pub fn clear(&mut self)` | — | `src/csr/inner/cow.rs` |
| `pub fn clear(&mut self)` | — | `src/csr/inner/cow.rs` |
| `pub fn get(&self, idx: usize) -> Option<&T>` | — | `src/csr/inner/cow.rs` |
| `pub fn get(&self, key: &EntityId) -> Option<&InternalIndex>` | — | `src/csr/inner/cow.rs` |
| `pub fn get(&self, key: &InternalIndex) -> Option<&Vec<EdgePayload>>` | — | `src/csr/inner/cow.rs` |
| `pub fn get_mut(&mut self, idx: usize) -> Option<&mut T>` | — | `src/csr/inner/cow.rs` |
| `pub fn get_mut(&mut self, from: &InternalIndex) -> Option<&mut Vec<EdgePayload>>` | — | `src/csr/inner/cow.rs` |
| `pub fn get_mut_list(&mut self, from: InternalIndex) -> Option<&mut Vec<EdgePayload>>` | — | `src/csr/inner/cow.rs` |
| `pub fn insert(&mut self, key: EntityId, value: InternalIndex) -> Option<InternalIndex>` | — | `src/csr/inner/cow.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/csr/inner/cow.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/csr/inner/cow.rs` |
| `pub fn iter(&self) -> impl Iterator<Item = &T>` | — | `src/csr/inner/cow.rs` |
| `pub fn iter(&self) -> impl Iterator<Item = (InternalIndex, &Vec<EdgePayload>)>` | — | `src/csr/inner/cow.rs` |
| `pub fn len(&self) -> usize` | — | `src/csr/inner/cow.rs` |
| `pub fn len(&self) -> usize` | — | `src/csr/inner/cow.rs` |
| `pub fn len(&self) -> usize` | — | `src/csr/inner/cow.rs` |
| `pub fn new() -> Self` | — | `src/csr/inner/cow.rs` |
| `pub fn new() -> Self` | — | `src/csr/inner/cow.rs` |
| `pub fn new() -> Self` | — | `src/csr/inner/cow.rs` |
| `pub fn push(&mut self, val: T)` | — | `src/csr/inner/cow.rs` |
| `pub fn push_edge(&mut self, from: InternalIndex, edge: EdgePayload)` | — | `src/csr/inner/cow.rs` |
| `pub fn remove(&mut self, key: &EntityId) -> Option<InternalIndex>` | — | `src/csr/inner/cow.rs` |
| `pub fn resize(&mut self, new_len: usize, val: T)` | — | `src/csr/inner/cow.rs` |
| `pub fn truncate(&mut self, new_len: usize)` | — | `src/csr/inner/cow.rs` |
| `pub fn values(&self) -> impl Iterator<Item = &Vec<EdgePayload>>` | — | `src/csr/inner/cow.rs` |
| `pub fn capacity(&self) -> usize` | Anzahl belegter Plätze; ohne Kapazitätsbegriff bei `BTreeMap` gleich `len`. | `src/csr/inner/cow_map.rs` |
| `pub fn capacity(&self) -> usize` | — | `src/csr/inner/cow_map.rs` |
| `pub fn contains_key(&self, key: &K) -> bool` | — | `src/csr/inner/cow_map.rs` |
| `pub fn get(&self, key: &K) -> Option<&V>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn get(&self, key: &K) -> Option<&BTreeSet<I>>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn get_mut(&mut self, key: &K) -> Option<&mut V>` | Veränderlicher Zugriff; klont nichts, wenn der Schlüssel fehlt. | `src/csr/inner/cow_map.rs` |
| `pub fn get_or_default_mut(&mut self, key: K) -> Option<&mut V> where V: Default,` | Eintrag mit `Default` anlegen, falls er fehlt, und veränderlich zurückgeben. | `src/csr/inner/cow_map.rs` |
| `pub fn insert(&mut self, key: K, value: V) -> Option<V>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn insert_member(&mut self, key: K, member: I)` | Fügt `member` zur Menge von `key` hinzu. | `src/csr/inner/cow_map.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/csr/inner/cow_map.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/csr/inner/cow_map.rs` |
| `pub fn iter(&self) -> impl Iterator<Item = (&K, &V)>` | Alle Einträge in deterministischer Reihenfolge (Shard-Index, dann Schlüssel). | `src/csr/inner/cow_map.rs` |
| `pub fn iter(&self) -> impl Iterator<Item = (&K, &BTreeSet<I>)>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn keys(&self) -> impl Iterator<Item = &K>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn keys(&self) -> impl Iterator<Item = &K>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn len(&self) -> usize` | — | `src/csr/inner/cow_map.rs` |
| `pub fn len(&self) -> usize` | — | `src/csr/inner/cow_map.rs` |
| `pub fn new() -> Self` | — | `src/csr/inner/cow_map.rs` |
| `pub fn new() -> Self` | — | `src/csr/inner/cow_map.rs` |
| `pub fn remove(&mut self, key: &K) -> Option<V>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn remove_key(&mut self, key: &K)` | Entfernt den Schlüssel samt Menge. | `src/csr/inner/cow_map.rs` |
| `pub fn remove_member(&mut self, key: &K, member: &I)` | Entfernt `member`; leere Mengen werden samt Schlüssel entfernt. | `src/csr/inner/cow_map.rs` |
| `pub fn values(&self) -> impl Iterator<Item = &V>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn values(&self) -> impl Iterator<Item = &BTreeSet<I>>` | — | `src/csr/inner/cow_map.rs` |
| `pub fn total_bytes(&self) -> usize` | — | `src/csr/inner/estimate.rs` |
| `pub fn new() -> Self` | — | `src/csr/inner/mod.rs` |
| `pub fn is_edge_visible( tx_valid_from: Option<TxId>, tx_valid_to: Option<TxId>, as_of: TxId, ) -> bool` | — | `src/csr/visibility.rs` |
| `pub fn is_edge_visible_bitemporal( tx_valid_from: Option<TxId>, tx_valid_to: Option<TxId>, as_of_tx: TxId, business_valid_from: Option<i64>, business_valid_to: Option<i64>, as_of_business: Option<i64>, ) -> bool` | — | `src/csr/visibility.rs` |
| `pub fn is_edge_visible_business( business_valid_from: Option<i64>, business_valid_to: Option<i64>, business_as_of: i64, ) -> bool` | — | `src/csr/visibility.rs` |
| `pub fn is_suspicious_tx_id(tx: TxId) -> bool` | — | `src/csr/visibility.rs` |
| `pub fn new(graph: Arc<CsrGraph>) -> Self` | Erzeugt einen neuen [`GraphScanner`]. | `src/erasure.rs` |
| `pub fn new(graph: Arc<CsrGraph>) -> Self` | Erzeugt eine neue [`GraphErasure`]-Instanz für den gegebenen Graphen. | `src/erasure.rs` |
| `pub fn acquire(entities: &[EntityId]) -> Self` | — | `src/hyperedge.rs` |
| `pub fn deserialize(bytes: &[u8]) -> Result<Self>` | — | `src/hyperedge.rs` |
| `pub fn entities(&self) -> &[EntityId]` | — | `src/hyperedge.rs` |
| `pub fn new( id: HyperEdgeId, predicate: EdgeType, participants: impl Into<Arc<[RoleBinding]>>, weight: f32, ) -> Self` | — | `src/hyperedge.rs` |
| `pub fn new(edge: &'a HyperEdge) -> Self` | — | `src/hyperedge.rs` |
| `pub fn serialize(&self) -> Result<Vec<u8>>` | — | `src/hyperedge.rs` |
| `pub fn sort_dedup_entities(entities: &[EntityId]) -> Vec<EntityId>` | — | `src/hyperedge.rs` |
| `pub fn star_weight(weight: f32, cardinality: usize) -> f32` | — | `src/hyperedge.rs` |
| `pub fn try_acquire(entities: &[EntityId]) -> std::result::Result<Self, GraphMutationError>` | — | `src/hyperedge.rs` |
| `pub fn validate(&self) -> std::result::Result<(), GraphMutationError>` | — | `src/hyperedge.rs` |
| `pub fn view(&self) -> HyperEdgeView<'_>` | — | `src/hyperedge.rs` |
| `pub fn with_business_validity( mut self, valid_from: Option<i64>, valid_to: Option<i64>, ) -> Self` | — | `src/hyperedge.rs` |
| `pub fn with_child_edge_ids(mut self, ids: impl Into<Arc<[HyperEdgeId]>>) -> Self` | — | `src/hyperedge.rs` |
| `pub fn with_entities<F, R>(&self, f: F) -> R where F: FnOnce(&[EntityId]) -> R,` | — | `src/hyperedge.rs` |
| `pub fn with_source_doc_id(mut self, source_doc_id: Option<DocId>) -> Self` | — | `src/hyperedge.rs` |
| `pub fn with_tx_validity(mut self, valid_from: Option<TxId>, valid_to: Option<TxId>) -> Self` | — | `src/hyperedge.rs` |
| `pub fn find_all_paths(&self, source: EntityId) -> Vec<GraphPath>` | — | `src/path_rag/mod.rs` |
| `pub fn find_path(&self, source: EntityId, target: EntityId) -> Option<GraphPath>` | — | `src/path_rag/mod.rs` |
| `pub fn max_hops(&self) -> usize` | — | `src/path_rag/mod.rs` |
| `pub fn new(graph: G, max_hops: usize, sufficiency_threshold: f64) -> Self` | — | `src/path_rag/mod.rs` |
| `pub fn sufficiency_check(&self, path: &GraphPath) -> bool` | — | `src/path_rag/mod.rs` |
| `pub fn sufficiency_threshold(&self) -> f64` | — | `src/path_rag/mod.rs` |
| `pub fn to_rrf_signal(&self, paths: &[GraphPath]) -> Vec<(DocId, f32)>` | — | `src/path_rag/mod.rs` |
| `pub fn with_config(graph: G, config: PathRAGConfig) -> Self` | — | `src/path_rag/mod.rs` |
| `pub fn with_defaults(graph: G) -> Self` | — | `src/path_rag/mod.rs` |
| `pub fn new(inner: &'a GraphInner, as_of_tx: TxId) -> Self` | — | `src/path_rag/snapshot.rs` |
| `pub fn compute_percolation_health( active_node_count: usize, active_edge_count: usize, // nach Tombstone-Abzug ) -> Option<f32>` | — | `src/percolation.rs` |
| `pub async fn find_rebonding_candidates<G: contextra_ports::GraphIndex>( graph: &G, embeddings: &BTreeMap<EntityId, Vec<f32>>, config: &PercolationConfig, ) -> Vec<(EntityId, EntityId, f32)>` | Findet Kandidaten-Paare für Re-Bonding. Gibt `(EntityId, EntityId, similarity)`-Tupel zurück, sortiert absteigend nach Similarity. | `src/percolation.rs` |
| `pub fn should_trigger_rebonding(health: f32, config: &PercolationConfig) -> bool` | — | `src/percolation.rs` |
| `pub fn cheapest_strategy(&self) -> PprAlgorithm` | — | `src/ppr/cost.rs` |
| `pub fn estimate_ppr_cost( stats: Option<&GraphStats>, seed_count: usize, config: &PprConfig, ) -> (PprCostEstimate, PprAlgorithm)` | — | `src/ppr/cost.rs` |
| `pub fn new(node_count: usize, edge_count: usize) -> Self` | — | `src/ppr/cost.rs` |
| `pub fn contains(&self, idx: usize) -> bool` | — | `src/ppr/types.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/ppr/types.rs` |
| `pub fn len(&self) -> usize` | — | `src/ppr/types.rs` |
| `pub fn new() -> Self` | — | `src/ppr/types.rs` |
| `pub fn new() -> Self` | Creates a new `FaultVfs`. | `src/test_doubles.rs` |
| `pub fn new() -> Self` | Creates a new empty `InMemoryStorageEngine`. | `src/test_doubles.rs` |
| `pub fn read_file(&self, path: &std::path::Path) -> std::result::Result<Vec<u8>, String>` | Reads data from a virtual path. | `src/test_doubles.rs` |
| `pub fn reset_counters(&self)` | Resets fault counters and failure state. | `src/test_doubles.rs` |
| `pub fn set_config(&self, config: FaultConfig)` | Sets the fault injection config. | `src/test_doubles.rs` |
| `pub fn sync(&self) -> std::result::Result<(), String>` | Flushes virtual files to disk. | `src/test_doubles.rs` |
| `pub fn trigger_crash(&self)` | Triggers an immediate crash state. | `src/test_doubles.rs` |
| `pub fn write_file( &self, path: &std::path::Path, data: &[u8], ) -> std::result::Result<(), String>` | Writes data to a virtual path. | `src/test_doubles.rs` |


---

## `contextra-rank`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | In Migration |
| **Zweck** | 4-Signal-Retrieval-Fusion, Score-Kalibrierung und Drift-Messung. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `serde`, `serde_json`, `thiserror`, `tracing` |

### Architekturbeschreibung

# Contextra Rank (`contextra-rank`)  **Ring:** Ring 0 (Ranking & Kalibrierung / Kernlogik) **Klasse:** A **Reifegrad:** stable  ## Zweck des Crates Dieses Crate implementiert Methoden zur Fusion und Kalibrierung von Retrieval-Ergebnissen im Contextra-System. Dazu gehören: - **Multi-Signal-Fusion:** Verknüpfung von Vektor-, Text- (BM25), Graph- und Rerank-Scores mittels reziproker Rangfusion (RRF = Reciprocal Rank Fusion) und score-basierter Normalisierung. - **Kalibrierung:** Umwandlung von Roh-Scores in Wahrscheinlichkeiten via Isotonische Regression (PAVA = Pool-Adjacent Violators Algorithm).  ## Einbindung und Abhängigkeiten - **Konsumiert (Ring 0):** `contextra-types` (Domain-Typen), `contextra-ports` (Hardware-Abstraktionen). - **Wird eingebunden von:** `contextra`, `contextra-engine`, `contextra-mcp`.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod calibration;
pub mod error;
pub mod fusion;
pub use calibration::{calibrate_score, Calibrator, Clock, IsotonicCalibrator};
pub use error::{RankError, Result};
pub use fusion::{ apply_resonance_bonus, fuse_search_results_with_strategy, g, modulate_and_renormalize_weights, reciprocal_rank_fusion, rrf_fuse, score_normalized_fusion_with_options, weighted_reciprocal_rank_fusion, weighted_reciprocal_rank_fusion_mrrf, weighted_reciprocal_rank_fusion_with_options, weighted_reciprocal_rank_fusion_with_priority, weights_to_signal_factors, BoundedTopK, ConfigFingerprint, DocId, FusionStrategy, FusionWeights, MetadataMergePriority, ProvenanceBuilder, ProvenanceRecord, ResonanceConfig, ScoredItem, SearchResult, SignalCalibrationContext, SignalContribution, SignalFailurePolicy, SignalFusionStrategies, SignalKind, MAX_SEARCH_K, };
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["std", "types-compat"]` |
| `std` | `[]` |
| `types-compat` | `["dep:contextra-types", "dep:contextra-ports"]` |

### Schnittstellen — Public Traits (1)

**`Clock`** — *Lokaler Clock-Port für deterministische Zeitstempel (B11-Konformität).* (`src/calibration/isotonic.rs`)

```rust
pub trait Clock : Send + Sync {
/// Gibt den aktuellen UNIX-Zeitstempel in Nanosekunden zurück.
    fn now_unix_nanos(&self) -> u64;

    /// Gibt eine monotone Zeit in Nanosekunden zurück.
    fn monotonic_nanos(&self) -> u64 {
        self.now_unix_nanos()
    }
}
```

### Öffentliche Datentypen — Structs (14)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `BoundedTopK` | `{ heap: std::collections::BinaryHeap<T>, capacity: usize, }` | Size-bounded min-heap for Top-K candidate selection during Reciprocal Rank Fusion. # Abgrenzung Dieser Typ (`contextra_rank::fusion::BoundedTopK`) di… | `src/fusion/topk.rs` |
| `ConfigFingerprint` | `{ /// Identifikator oder Hash der Modell-/Promptkonfiguration. pub hash: [u8; 32], }` | Konfigurations-Fingerprint zur Validierung und Cache-Invalidierung. | `src/fusion/types.rs` |
| `DocId` | `(tuple/unit)` | Opake Dokumentidentität für `contextra-rank`. | `src/fusion/types.rs` |
| `FusionWeights` | `{ /// Vektor-Gewicht. pub vector: f32, /// Text-Gewicht. pub text: f32, /// Graph-Gewicht. pub graph: f32, /// Zusätzliche Gewichte. pub metadata: f32, }` | Fusionsgewichte für die Normalisierung. | `src/fusion/types.rs` |
| `IsotonicCalibrator` | `{ observations: VecDeque<(f32, bool)>, warmup_required: u32, max_observations: usize, cached_model: Option<Vec<(f32, f32)>>, // (max_score_in_block, calibrated_p… }` | Isotonic Calibrator using Pool-Adjacent Violators Algorithm. Nicht-parametrischer Kalibrierer auf Basis von PAVA. | `src/calibration/isotonic.rs` |
| `ProvenanceBuilder` | `{ vector_distance: Option<f32>, vector_rank: Option<u32>, vector_weight: Option<f32>, bm25_score: Option<f32>, bm25_rank: Option<u32>, text_weight: Option<f32>,… }` | Fluent builder for constructing `ProvenanceRecord` instances. Fluent-Builder zum deterministischen Erstellen von `ProvenanceRecord`-Strukturen. | `src/fusion/provenance.rs` |
| `ProvenanceRecord` | `{ /// Distance score from vector search signal. #[serde(default, skip_serializing_if = "Option::is_none")] pub vector_distance: Option<f32>, /// BM25 score from… }` | Provenance record for fused search result. Auditierbarer Herkunftsnachweis (Provenance) über alle beteiligten Retrieval-Kanäle. | `src/fusion/types.rs` |
| `ResonanceConfig` | `{ /// Exponent β for coherence bonus. Default: 0.5. pub beta: f32, /// Boost strength γ. Default: 0.3. pub gamma: f32, }` | Configuration for Resonance Coherence Bonus. Konfigurationsparameter für die Berechnung des Resonanz-Kohärenz-Bonus. | `src/fusion/resonance.rs` |
| `ScoredItem` | `{ /// Eindeutiger Dokument- oder Elementbezeichner. pub id: String, /// Punktwert / Ähnlichkeitswert / Fusionswert. pub score: f32, /// Optionaler strukturierter… }` | Crate-lokaler Typ für gerankte/fusionierte Elemente. | `src/fusion/types.rs` |
| `SearchReport` | `{ /// List of signals that failed during query execution when using Degrade policy. pub degraded_signals: Vec<Signal>, /// Warnings captured during query process… }` | Execution report for search query execution. Detaillierter Audit-Report über den Fusions- und Suchablauf. | `src/fusion/types.rs` |
| `SearchResult` | `{ /// Document or memory entry identifier. pub id: String, /// Fused score value. pub score: f32, /// Document metadata payload. pub metadata: Option<serde_json:… }` | Individual search result candidate for fusion. Standard-Suchergebnis eines einzelnen Retrieval-Signals oder einer Fusionsstufe. | `src/fusion/types.rs` |
| `SignalCalibrationContext` | `{ /// Signal identifier matching the result set signal name (e.g., "vector", "text", "graph"). pub signal_name: String, /// Indicates whether the calibrator for… }` | Calibration context for a search signal during mRRF weight modulation. Kontext zu Modellkalibrierung und Stabilitätszustand eines Signals für die mRR… | `src/fusion/signal.rs` |
| `SignalContribution` | `{ /// Raw score before normalization/fusion. pub raw_score: f32, /// 1-based rank in the signal's result list. pub rank: u32, /// Calculated RRF or normalized co… }` | Signal contribution details. Beitrag eines einzelnen Signals zum aggregierten RRF-Score. | `src/fusion/types.rs` |
| `SignalFusionStrategies` | `{ /// Strategie für Vektor. pub vector: FusionStrategy, /// Strategie für Text. pub text: FusionStrategy, /// Strategie für Graph. pub graph: FusionStrategy, }` | Signal-Fusionsstrategien pro Kanal. | `src/fusion/types.rs` |

### Öffentliche Datentypen — Enums (7)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `Calibrator` | `/// Isotonische Regression via PAVA mit Format-Version 1. #[serde(rename = "isotonic_v1")] Isotonic { /// Format-Versionsfeld für defensive Dekodierung. format_version: u8, /// Isotonischer Kalibrier…` | Versionierter Container für Kalibrierungsmodelle (Klassenvertrag RANK-1). | `src/calibration/mod.rs` |
| `FusionStrategy` | `/// Standard Reciprocal Rank Fusion mit k=60. #[default] Rrf, /// Score-normalisierte gewichtete lineare Kombination. ScoreNormalized,` | Fusionsstrategie für hybride Suchen. | `src/fusion/types.rs` |
| `MetadataMergePriority` | `/// Vector metadata is processed first (default behavior). Order: Vector, Text, Graph. #[default] VectorFirst, /// Text metadata is processed first. Order: Text, Vector, Graph. TextFirst, /// Graph m…` | Configures signal priority order for metadata merging during Reciprocal Rank Fusion. Prioritätsstrategie bei der Zusammenführung kollidierender Metad… | `src/fusion/signal.rs` |
| `RankError` | `/// Ungültige Eingabedaten oder Konfiguration. #[error("invalid input: {0}")] InvalidInput(String), /// Fehler bei der Kalibrierung oder Wahrscheinlichkeitsberechnung. #[error("calibration error: {0}…` | Fehlerzustände von `contextra-rank`. | `src/error.rs` |
| `Signal` | `/// Dense vector similarity signal. Vector, /// Full-text BM25 keyword signal. Text, /// Graph entity relationship signal. Graph,` | Query retrieval signal identifier. # Abgrenzung Dieser Typ (`contextra_rank::fusion::Signal`) bezeichnet die spezifische Suchsignal-Art (z. B. `Vecto… | `src/fusion/types.rs` |
| `SignalFailurePolicy` | `/// Bricht die Suche ab. #[default] Fail, /// Setzt die Suche mit reduzierten Signalen fort. Degrade,` | Richtlinie bei Signal-Fehlern. | `src/fusion/types.rs` |
| `SignalKind` | `/// Vector (semantic k-NN) search signal. Vector, /// Text (BM25 keyword) search signal. Text, /// Graph (traversal / PageRank) search signal. Graph, /// Edge-reinforcement weight signal / Bandit rec…` | Identifies the kind of search signal used during fusion. Klassifikation der unterschiedlichen Retrieval-Signalarten im Contextra-System. | `src/fusion/signal.rs` |

### Typ-Aliase (2)

| Alias | Definition | Beschreibung |
|---|---|---|
| `FusedScore` | `type FusedScore= SearchResult` | Type alias for fused score output item. Aggregierter Fusionswert eines Dokuments (Typ-Alias auf SearchResult). |
| `Result` | `type Result<T> = core::result::Result<T, RankError>` | Standard-Result-Typ für `contextra-rank`. |

### Konstanten (2)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `MAX_SEARCH_K` | `usize` | Maximale Anzahl an Suchergebnissen für Top-K-Buffer. |
| `ZERO` | `Self` | Null-Fingerprint. |

### Öffentliche Funktionen (63)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn cached_ece(&self) -> Option<f32>` | Returns cached Expected Calibration Error (ECE). | `src/calibration/isotonic.rs` |
| `pub fn calibrated_probability(&mut self, raw_score: f32) -> Option<f32>` | Returns calibrated probability if warm, or `None` if below warmup requirement. Liefert die kalibrierte Wahrscheinlichkeit für einen Roh-Sco… | `src/calibration/isotonic.rs` |
| `pub fn expected_calibration_error(&mut self) -> Option<f32>` | Calculates Expected Calibration Error over 10 bins. | `src/calibration/isotonic.rs` |
| `pub fn force_rebuild(&mut self)` | Forces immediate PAVA model rebuild. | `src/calibration/isotonic.rs` |
| `pub fn invalidate_on_config_change(&mut self, new_fingerprint: impl Into<ConfigFingerprint>)` | Resets observations if ConfigFingerprint changes (P8 Compliance). | `src/calibration/isotonic.rs` |
| `pub fn is_calibrated(&self) -> bool` | Checks if warmup observations threshold has been reached. | `src/calibration/isotonic.rs` |
| `pub fn last_calibration_at(&self) -> Option<u64>` | Returns timestamp (UNIX epoch in seconds) of last model rebuild. | `src/calibration/isotonic.rs` |
| `pub fn new(warmup_required: u32, max_observations: usize) -> Self` | Creates a new `IsotonicCalibrator`. | `src/calibration/isotonic.rs` |
| `pub fn observation_count(&self) -> usize` | Returns current observation count. | `src/calibration/isotonic.rs` |
| `pub fn record_outcome(&mut self, raw_score: f32, outcome: bool)` | Records a new observation `(raw_score, outcome)`. Non-finite `raw_score` values are safely ignored. Nimmt eine neue Beobachtung `(raw_score… | `src/calibration/isotonic.rs` |
| `pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self` | Sets a custom clock port for deterministic time access. | `src/calibration/isotonic.rs` |
| `pub fn with_defaults() -> Self` | Creates an `IsotonicCalibrator` with defaults (Warmup: 50, Max Obs: 2000). | `src/calibration/isotonic.rs` |
| `pub fn with_ports_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self` | Sets a custom clock port from `contextra-ports` (transitional compat). | `src/calibration/isotonic.rs` |
| `pub fn calibrate_score(raw: f32, calibrator: &Calibrator) -> Result<f32>` | Kalibriert einen Roh-Score anhand eines übergebenen Kalibrierers (Klassenvertrag RANK-1). # Fehler Gibt `RankError::InvalidInput` zurück, w… | `src/calibration/mod.rs` |
| `pub fn isotonic(calibrator: IsotonicCalibrator) -> Self` | Erzeugt einen neuen `Calibrator` basierend auf einem `IsotonicCalibrator`. | `src/calibration/mod.rs` |
| `pub fn score_normalized_fusion_with_options( mut result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, ) -> Vec<SearchResult>` | Score-normalized fusion (CombSUM with MinMax normalization). Führt eine score-normalisierte lineare Fusion mehrerer Signal-Ergebnismengen d… | `src/fusion/normalized.rs` |
| `pub fn weights_to_signal_factors(weights: Option<&super::types::FusionWeights>) -> (f32, f32, f32)` | Converts optional `FusionWeights` into (vector, text, graph) weight tuple. Konvertiert relative Signalgewichte in Normalisierungsfaktoren. | `src/fusion/normalized.rs` |
| `pub fn weights_to_signal_factors_types_compat( weights: Option<&contextra_types::FusionWeights>, ) -> (f32, f32, f32)` | Converts optional contextra_types::FusionWeights. | `src/fusion/normalized.rs` |
| `pub fn bm25(mut self, score: f32, rank: u32, weight: impl Into<Option<f32>>) -> Self` | Attaches BM25 text signal score, rank, and optional weight. | `src/fusion/provenance.rs` |
| `pub fn build(self) -> ProvenanceRecord` | Builds the resulting `ProvenanceRecord`. Schließt die Konstruktion ab und berechnet die RRF-Beiträge je Signal. | `src/fusion/provenance.rs` |
| `pub fn expected_total(mut self, total: f32) -> Self` | Sets expected ground truth RRF score for debug invariant checking. | `src/fusion/provenance.rs` |
| `pub fn explain_human_readable(&self) -> String` | Generates a deterministic human-readable explanation string from the built provenance record. | `src/fusion/provenance.rs` |
| `pub fn explain_human_readable(&self) -> String` | Generates a concise, deterministic human-readable explanation from retrieval signal contributions. | `src/fusion/provenance.rs` |
| `pub fn explain_human_readable_with_params( &self, fusion_mode: Option<&str>, calibrated_threshold: Option<f32>, ) -> String` | Generates a concise, deterministic human-readable explanation with optional fusion mode and calibrated threshold. | `src/fusion/provenance.rs` |
| `pub fn graph(mut self, score: f32, rank: u32, weight: impl Into<Option<f32>>) -> Self` | Attaches graph signal score, rank, and optional weight. | `src/fusion/provenance.rs` |
| `pub fn index_type(mut self, index_type: impl Into<String>) -> Self` | Attaches index type string. | `src/fusion/provenance.rs` |
| `pub fn new(rrf_k: f32) -> Self` | Creates a new `ProvenanceBuilder` with the specified RRF parameter `k`. | `src/fusion/provenance.rs` |
| `pub fn rerank_score(mut self, score: f32) -> Self` | Attaches optional cross-encoder rerank score. | `src/fusion/provenance.rs` |
| `pub fn source_collection(mut self, collection: impl Into<String>) -> Self` | Attaches source collection name. | `src/fusion/provenance.rs` |
| `pub fn vector(mut self, dist: f32, rank: u32, weight: impl Into<Option<f32>>) -> Self` | Attaches vector signal distance, rank, and optional weight. | `src/fusion/provenance.rs` |
| `pub fn apply_resonance_bonus( results: Vec<SearchResult>, valid_signal_count: usize, config: &ResonanceConfig, ) -> Vec<SearchResult>` | Applies Resonance Coherence Bonus to fused search results. Wendet den Resonanz-Kohärenz-Bonus auf bereits fusionierte Suchergebnisse an. | `src/fusion/resonance.rs` |
| `pub fn fuse_signals( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, ) -> Vec<FusedScore>` | Convenience API to fuse multi-signal search results. Komfortfunktion zur Zusammenführung mehrerer Signal-Ergebnismengen mittels gewichteter… | `src/fusion/resonance.rs` |
| `pub fn fuse_search_results_with_signal_strategies( mut result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, strategies: super::types::Sig…` | Fuses search result sets using per-signal fusion strategies (`SignalFusionStrategies`). Führt Teilergebnisse mit individuellen Strategien j… | `src/fusion/rrf.rs` |
| `pub fn fuse_search_results_with_strategy( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, strategy: FusionStrategy, ) -> Vec<SearchR…` | Fuses search result sets using the specified `FusionStrategy`. Universeller Einstiegspunkt zur Signal-Fusion basierend auf einer globalen `… | `src/fusion/rrf.rs` |
| `pub fn g(x: f32) -> f32` | Bounded smooth influence function $g(x) = \frac{x}{1 + |x|}$. Returns $x / (1 + |x|)$, bounded in $(-1.0, 1.0)$ for all finite $x$. Returns… | `src/fusion/rrf.rs` |
| `pub fn modulate_and_renormalize_weights( result_sets: &[(String, Vec<SearchResult>, f32)], calibration_contexts: Option<&[SignalCalibrationContext]>, beta: f32, ) -> Vec<f32>` | Modulates signal weights using mRRF margin formula: $m_s = S_1 - S_2$ (when signal is calibrated AND `drift_status` is `Stable` and $\ge 2$… | `src/fusion/rrf.rs` |
| `pub fn reciprocal_rank_fusion( result_sets: Vec<Vec<SearchResult>>, max_results: usize, ) -> Vec<SearchResult>` | Fuses multiple sets of ranked search results into a single ranked list using Reciprocal Rank Fusion (RRF). Führt mehrere ungewichtete Signa… | `src/fusion/rrf.rs` |
| `pub fn rrf_fuse(ranked_lists: &[Vec<ScoredItem>], k: usize) -> Result<Vec<ScoredItem>>` | Standard RRF-Fusion gemäß Klassenvertrag RANK-1: `rrf_fuse(ranked_lists: &[Vec<ScoredItem>], k: usize) -> Result<Vec<ScoredItem>>`. Berechn… | `src/fusion/rrf.rs` |
| `pub fn weighted_reciprocal_rank_fusion( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, ) -> Vec<SearchResult>` | Weighted Reciprocal Rank Fusion with default signal metadata priority (`VectorFirst`). Gewichtete reziproke Rangfusion (Weighted RRF) mit S… | `src/fusion/rrf.rs` |
| `pub fn weighted_reciprocal_rank_fusion_mrrf( mut result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, calibration_contexts: Option<&[Sign…` | Weighted Reciprocal Rank Fusion with mRRF margin-based calibration weight modulation. Gewichtete Rangfusion mit margin-basierter mRRF-Gewic… | `src/fusion/rrf.rs` |
| `pub fn weighted_reciprocal_rank_fusion_with_options( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, ) -> Vec<SearchResult>` | Weighted Reciprocal Rank Fusion with options. Vollständig konfigurierbare gewichtete Rangfusion mit Resonanz- und Provenance-Optionen. | `src/fusion/rrf.rs` |
| `pub fn weighted_reciprocal_rank_fusion_with_priority( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, ) -> Vec<SearchResult>` | Weighted Reciprocal Rank Fusion with explicit metadata merge priority. Gewichtete reziproke Rangfusion mit expliziter Metadaten-Zusammenfüh… | `src/fusion/rrf.rs` |
| `pub fn as_str(&self) -> &'static str` | Converts `SignalKind` to its canonical string representation. | `src/fusion/signal.rs` |
| `pub fn from_name(name: &str) -> Option<Self>` | Identifies `SignalKind` from a signal name string. | `src/fusion/signal.rs` |
| `pub fn name_de(&self) -> &'static str` | Returns the German display name for the signal. | `src/fusion/signal.rs` |
| `pub fn new(signal_name: impl Into<String>, is_calibrated: bool, is_stable: bool) -> Self` | Creates a new `SignalCalibrationContext`. | `src/fusion/signal.rs` |
| `pub fn should_use_calibrated_scores(&self) -> bool` | Evaluates whether calibrated scores should be used for margin calculation. Returns `true` if and only if `is_calibrated` is true AND `is_st… | `src/fusion/signal.rs` |
| `pub fn signal_rank(&self, signal_name: &str) -> usize` | Returns the precedence rank for a given signal name. | `src/fusion/signal.rs` |
| `pub fn capacity(&self) -> usize` | Returns maximum allowed capacity `k`. | `src/fusion/topk.rs` |
| `pub fn into_sorted_vec(self) -> Vec<T>` | Consumes the container and returns items sorted from best to worst. | `src/fusion/topk.rs` |
| `pub fn is_empty(&self) -> bool` | Returns `true` if the container holds zero items. | `src/fusion/topk.rs` |
| `pub fn len(&self) -> usize` | Returns current number of items held in the container. | `src/fusion/topk.rs` |
| `pub fn new(capacity: usize) -> Self` | Creates a new `BoundedTopK` container with maximum capacity `k`. | `src/fusion/topk.rs` |
| `pub fn push(&mut self, item: T)` | Pushes an item into top-K container, evicting the worst candidate if size exceeds capacity `k`. | `src/fusion/topk.rs` |
| `pub fn as_bytes(&self) -> &[u8` | Gibt die rohen Bytes des Fingerprints zurück. | `src/fusion/types.rs` |
| `pub fn from_key(key: &str) -> Result<Self, String>` | Erzeugt eine `DocId` aus einer hexadezimalen oder numerischen Zeichenkette. | `src/fusion/types.rs` |
| `pub fn map_is_empty<K, V, S>(m: &ahash::AHashMap<K, V, S>) -> bool` | — | `src/fusion/types.rs` |
| `pub fn new( model_id: impl Into<String>, quantization: impl Into<String>, prompt_template: &str, temperature: f32, ) -> Self` | Erzeugt einen Fingerprint aus Modell, Quantisierung, Template und Temperatur. | `src/fusion/types.rs` |
| `pub fn new(id: impl Into<String>, score: f32) -> Self` | Erzeugt ein neues `ScoredItem` ohne Provenienz. | `src/fusion/types.rs` |
| `pub fn strategy_for_signal(&self, signal_name: &str) -> FusionStrategy` | Gibt die Fusionsstrategie für ein bestimmtes Signal ("vector", "text", "graph") zurück. | `src/fusion/types.rs` |
| `pub fn synthesized_from(source_doc_ids: &[DocId]) -> Self` | Constructs a `ProvenanceRecord` synthesized from source document IDs. | `src/fusion/types.rs` |
| `pub fn synthesized_from_types(source_doc_ids: &[contextra_types::DocId]) -> Self` | Synthesized from contextra_types::DocId. | `src/fusion/types.rs` |
| `pub fn with_provenance(mut self, provenance: ProvenanceRecord) -> Self` | Fügt dem Element Provenienzinformationen hinzu. | `src/fusion/types.rs` |


---

## `contextra-store`

| Attribut | Wert |
|---|---|
| **Ring** | 1 — Ring 1 — Persistence & Cache |
| **Status** | Fertig |
| **Zweck** | LSM-Tree Storage Engine mit WAL-Group-Commit und HMAC-Integritätsprüfung. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-crypto`, `contextra-ports`, `contextra-sync`, `contextra-sys`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `blake3`, `bytes`, `crc32fast`, `parking_lot`, `rand`, `serde`, `thiserror`, `tokio`, `tokio-util`, `tracing`, `twox-hash` |

### Architekturbeschreibung

# contextra-store (Ring 1)  Die Crate `contextra-store` implementiert das persistente LSM-Tree-Speichertriebwerk (Log-Structured Merge-tree) für die Contextra-Plattform. Sie stellt die primäre Datenspeicherebene bereit und bietet atomare Schreibvorgänge, Konsistenz über Snapshots sowie Ausfallsicherheit durch Write-Ahead-Logging (WAL).  ## Architektur & Datenpfad - **Client / Transaktion:** Sendet atomare Schreiboperationen (Put, Delete) über Transaktionspuffer. - **WAL (Write-Ahead-Log):** Persistiert alle Mutationen sequentiell auf Festplatte inklusive CRC-32 (IEEE) und HMAC-SHA256-Integritätsprüfung, bevor sie im RAM bestätigt werden. - **MemTable:** Haltebereich im Arbeitsspeicher (geschardete BTreeMap), der schnelle Suchen und Einfügungen bei geordneten Sequenznummern ermöglicht. - **Flush & SSTable:** Bei Erreichen von Größenschwellen wird die aktive MemTable eingefroren und asynchron als unveränderliche SSTable (Sorted String Table, Format V4 Standard) auf Platte geschrieben. - **Compaction:** Hintergrundprozess, der SSTables hierarchisch (Leveled / Adaptive) zusammenführt, Tombstones bereinigt und Lese- sowie Speicherverstärkung minimiert.  ## Sicherheitsinvariante Die gesamte Crate erzwingt `#![forbid(unsafe_code)]` in Produktion. Es existieren keinerlei `unsafe`-Blöcke im Produktionscode.  ## Ring-Hierarchie & Abhängigkeiten - **Ring 1 / Klasse B:** Kernkomponente des Storage-Bundles (`types`, `ports`, `mvcc`, `crypto`, `sys`, `store`). - **Eingehende Abhängigkeiten:** Wird genutzt von `contextra-engine`, `contextra-checkpoint` und der übergeordneten Fassade `contextra`. - **Ausgehende Abhängigkeiten:** Nutzt `contextra-types`, `contextra-ports`, `contextra-crypto`, `contextra-sys`, `contextra-sync`. Die Transaktionsschicht [`txn`] ist Teil dieses Crates (`D-77`).

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod budget;
pub mod compaction;
pub mod engine;
pub mod erasure;
pub mod io_budget;
pub mod key_source;
pub mod lsm;
pub mod manifest;
pub mod memtable;
pub mod record;
pub mod segments;
pub mod sstable;
pub mod system_pressure;
pub mod tenant_codec;
pub mod time_index;
pub mod txn;
pub mod util;
pub mod vis_table;
pub mod lock_order;
pub mod loom_api;
pub mod wal;
pub mod io_seam;
pub mod lsm { .. }
pub use compaction::{ adaptive::{ AdaptiveCompactionPlan, AdaptiveCompactionPlanner, CompactionStrategy, CostBasedAdaptivePlanner, WorkloadMetrics, WorkloadMetricsSnapshot, }, CompactionConfig, CompactionEngine, MergeOperator, TtlMetadata, };
pub use key_source::{KeyMaterialSource, OsKeyMaterialSource, StaticKeyMaterialSource};
pub use lsm::{ LsmConfig, LsmStorage, OpenReport, RecoveryPolicy, WalTailLossReport, WalTailPolicy, };
pub use manifest::{Manifest, ManifestEntry};
pub use system_pressure::{PressureLevel, SystemPressure, SystemPressureMonitor};
pub use tenant_codec::{TenantKeyCodec, TenantScopedStorage};
pub use erasure::{BootReport, StoreErasureConfig, StoreErasureKernel};
pub use io_seam::{RealFs, RealFsFile, StoreEnv, StoreIo};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |
| `test-hooks` | `[]` |
| `memory-only-storage` | `[]` |
| `fault-injection` | `[]` |
| `docid-128` | `["contextra-types/docid-128"]` |

### Schnittstellen — Public Traits (7)

**`AdaptiveCompactionPlanner`** — *Trait defining adaptive compaction strategy selection.* (`src/compaction/adaptive.rs`)

```rust
pub trait AdaptiveCompactionPlanner : Send + Sync {
/// Derives a compaction decision based on storage stats and operational workload metrics.
    fn plan_compaction(
        &self,
        stats: &StorageStats,
        metrics: &WorkloadMetricsSnapshot,
        sstables: &[Arc<SstableReader>],
        min_active_seqno: u64,
    ) -> Result<Option<AdaptiveCompactionPlan>>;
}
```

**`BlockCacheBackend`** — ** (`src/sstable/block_cache.rs`)

```rust
pub trait BlockCacheBackend : Send + Sync {
/// Creates a new cache backend instance with the specified capacity.
    fn new(capacity: usize) -> Self
    where
        Self: Sized;

    /// Retrieves a cached block by `(file_id, offset)` key.
    fn get(&self, key: &(u64, u64)) -> Option<Bytes>;

    /// Inserts a block into the cache.
    fn insert(&self, key: (u64, u64), value: Bytes);

    /// Returns the number of cached blocks in this backend instance.
    fn len(&self) -> usize;

    /// Returns `true` if the backend contains no cached blocks.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Checks if a key is present in the cache.
    fn contains(&self, key: &(u64, u64)) -> bool {
        self.get(key).is_some()
    }

    /// Returns the current memory usage in bytes.
    fn current_bytes(&self) -> usize;

    /// Returns the capacity limit in bytes.
    fn capacity_bytes(&self) -> usize;

    /// Evicts all cached blocks belonging to `file_id`.
    fn evict_file(&self, file_id: u64);
}
```

**`KeyMaterialSource`** — *Trait for acquiring cryptographic key material and salts (fail-closed, strictly separated from Rng port).* (`src/key_source.rs`)

```rust
pub trait KeyMaterialSource : Send + Sync + Debug + 'static {
/// Fills the destination buffer with cryptographically secure random bytes.
    fn fill_key_bytes(&self, dest: &mut [u8]) -> Result<()>;
}
```

**`MergeOperator`** — *Trait for merging two raw byte values (`existing_val` from older tier, `new_val` from newer tier) for the same key across different SSTable tiers.* (`src/compaction/merge_operator.rs`)

```rust
pub trait MergeOperator : Send + Sync {
/// Merges two raw byte values for the same key.
    ///
    /// # Fail-Safe Requirement
    /// Implementations running untrusted guest code (e.g. WASM-Sandboxes) MUST
    /// implement fail-safe handling: if execution fails (e.g. fuel exhaustion or trap),
    /// the caller or operator must swallow the error for that single entry, log a `tracing::warn!`,
    /// and retain both original versions in the compacted SSTable without aborting the overall compaction.
    fn merge(&self, existing_val: &[u8], new_val: &[u8]) -> Result<Vec<u8>>;
}
```

**`StagedKey`** — *Nutzdaten mit Schlüssel, die [`TxBuffer::stage_kv`] im Key-Staging verfolgen kann.* (`src/txn/buffer.rs`)

```rust
pub trait StagedKey {
/// Schlüssel der Operation; für `Bytes` ohne Kopie.
    fn staged_key(&self) -> Bytes;
}
```

**`StagedOpSize`** — *Trait zur Schätzung des Speicherverbrauchs in Bytes für gepufferte Nutzdaten. Ermöglicht genaue Buchführung des verbrauchten Hauptspeichers pro Transaktion und global.* (`src/txn/buffer.rs`)

```rust
pub trait StagedOpSize {
/// Liefert den geschätzten Speicherbedarf der Nutzdaten in Bytes.
    fn staged_bytes(&self) -> usize;
}
```

**`StorageEngineHandle`** — *Internal trait abstraction enabling `TenantScopedStorage` to wrap both `S: StorageEngine` and `Arc<S>`.* (`src/tenant_codec.rs`)

```rust
pub trait StorageEngineHandle : Send + Sync + 'static {
fn get_handle<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn get_at_seq_handle<'a>(
        &'a self,
        key: &'a [u8],
        seq_no: u64,
    ) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn get_tracked_handle<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
    ) -> BoxFuture<'a, Result<Option<Bytes>>>;
    fn get_at_seq_tracked_handle<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
        seq: u64,
    ) -> BoxFuture<'a, Result<Option<Bytes>>>;
    #[allow(clippy::type_complexity)]
    fn scan_prefix_tracked_handle<'a>(
        &'a self,
        tx_id: TxId,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    fn supports_ssi_tracking_handle(&self) -> bool;
    fn put_handle<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
        value: &'a [u8],
    ) -> BoxFuture<'a, Result<()>>;
    fn put_if_absent_handle<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
        value: &'a [u8],
    ) -> BoxFuture<'a, Result<bool>>;
    fn put_batch_handle<'a>(
        &'a self,
        tx_id: TxId,
        entries: &'a [KvPair],
    ) -> BoxFuture<'a, Result<()>>;
    fn delete_handle<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>>;
    fn delete_many_handle<'a>(
        &'a self,
        tx_id: TxId,
        keys: Vec<Vec<u8>>,
    ) -> BoxFuture<'a, Result<u64>>;
    fn delete_prefix_handle<'a>(
        &'a self,
        tx_id: TxId,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, Result<u64>>;
    fn commit_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn rollback_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn rollback_to_tx_handle<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>>;
    fn flush_handle<'a>(&'a self) -> BoxFuture<'a, Result<()>>;
    fn stats_handle<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>>;
    fn last_seq_no_handle<'a>(&'a self) -> BoxFuture<'a, Result<u64>>;
    fn last_tx_id_handle<'a>(&'a self) -> BoxFuture<'a, Result<TxId>>;
    fn pin_checkpoint_handle<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>;
    fn unpin_checkpoint_handle<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>>;
    #[allow(clippy::type_complexity)]
    fn scan_prefix_handle<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    #[allow(clippy::type_complexity)]
    fn scan_prefix_bounded_handle<'a>(
        &'a self,
        prefix: &'a [u8],
        limit: usize,
        cursor: Option<&'a [u8]>,
    ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>;
    #[allow(clippy::type_complexity)]
    fn scan_prefix_at_handle<'a>(
        &'a self,
        prefix: &'a [u8],
        seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    #[allow(clippy::type_complexity)]
    fn scan_handle<'a>(
        &'a self,
        start: Bound<&'a [u8]>,
        end: Bound<&'a [u8]>,
        limit: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<KvPair>>>;
    #[allow(clippy::type_complexity)]
    fn scan_bounded_handle<'a>(
        &'a self,
        start: Bound<&'a [u8]>,
        end: Bound<&'a [u8]>,
        limit: usize,
        cursor: Option<&'a [u8]>,
    ) -> BoxFuture<'a, Result<(Vec<KvPair>, Option<Bytes>)>>;
}
```

### Öffentliche Datentypen — Structs (76)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `ActorInit` | `{ pub data_dir: PathBuf, pub durability_mode: DurabilityMode, pub max_segment_bytes: u64, pub key_manager: Option<Arc<KeyManager>>, pub clock: Arc<dyn Clock>, pu… }` | Konfigurations- und Initialparameter für den WAL-Writer-Aktor beim Store-Start. | `src/lsm/actor.rs` |
| `AdaptiveCompactionPlan` | `{ pub strategy: CompactionStrategy, pub candidates: Vec<Arc<SstableReader>>, pub is_full_compaction: bool, }` | Resulting plan proposed by adaptive compaction planner. | `src/compaction/adaptive.rs` |
| `BlockBuilder` | `{ data: BytesMut, offsets: Vec<u32>, pub(super) block_size: usize, key_hashes: Vec<(u64, u64)>, v3_bloom: [u64; 4], format_version: u16, }` | A builder for SSTable data blocks (Format v5 default, supports v3/v4). | `src/sstable/builder.rs` |
| `BlockCache` | `{ shards: Vec<BlockCacheShard>, hash_builder: ahash::RandomState, hits: std::sync::atomic::AtomicU64, misses: std::sync::atomic::AtomicU64, }` | — | `src/sstable/block_cache.rs` |
| `Blocker` | `{ /// Sequenznummer der blockierenden Registrierung. pub seq: u64, /// Art der Registrierung (`Guard` oder `Pin`). pub kind: RegistrationKind, /// Zugeordneter M… }` | Beschreibung einer aktiven Registrierung, die ein Gate-Ende oder eine Kompaktierung blockiert. Enthält ausschließlich Metadaten (Sequenz, Art, option… | `src/txn/pins.rs` |
| `BloomFilter` | `{ pub(super) bits: Vec<u64>, pub(super) num_hashes: usize, pub(super) num_bits: usize, pub(super) hash: BloomHash, }` | SPECCED: Speichereffizienter Bloom-Filter für SSTable-Pre-Checks. Ziel: False-Positive-Rate p ≤ 0.01. Formel: m = -n * ln(p) / (ln(2)^2) ≈ 9.6 * n Ha… | `src/sstable/bloom.rs` |
| `BootReport` | `{ /// `true`, wenn das Journal korrupt war und der Store im Fail-Closed-Modus gestartet ist. pub fail_closed: bool, /// Anzahl offener (nicht-terminaler) Aufträg… }` | Startbericht des Erasure-Kernels nach Recovery (§5.4). | `src/erasure/mod.rs` |
| `BudgetLedger` | `{ max_memory_bytes: u64, write_share_bytes: u64, memtable_used: AtomicU64, in_flight_used: AtomicU64, block_cache_used: AtomicU64, posting_cache_used: AtomicU64,… }` | Lock-freie Buchführung über `AtomicU64`-Zähler (`SPEC §4 R-5`, `§9.1`). | `src/budget.rs` |
| `BudgetReservation` | `{ ledger: Arc<BudgetLedger>, bytes: u64, settled: bool, }` | RAII-Reservierung einer Schreibanfrage im [`BudgetLedger`]. | `src/budget.rs` |
| `CatalogState` | `{ names: BTreeMap<(TenantId, CollectionName), CatalogColId>, cols: BTreeMap<ColKey, ColMeta>, docs: BTreeMap<DocMapKey, DocState>, /// Retirete Slots der aktiven… }` | Katalogzustand des Aktors. | `src/lsm/catalog_state.rs` |
| `ChunkRecord` | `{ pub doc_key: DocKey, pub chunk_index: u32, pub section_id: String, pub flags: RecordFlags, pub metadata: BTreeMap<String, MetadataScalar>, pub text: String, }` | Binärer Chunk-Datensatz ohne Vektor und ohne JSON (`SPEC §5.1`, `D-69`, `D-88`). | `src/record.rs` |
| `CompactionConfig` | `{ /// Minimum number of SSTables in a size tier to trigger compaction. pub min_sstables_per_tier: usize, /// Number of SSTables in L0 that trigger compaction. pu… }` | Configuration for the compaction engine. | `src/compaction/config.rs` |
| `CompactionEngine` | `{ config: CompactionConfig, pub(super) snapshot_registry: Arc<SnapshotRegistry>, block_cache: Arc<BlockCache>, key_manager: Option<Arc<KeyManager>>, budget: Arc<… }` | Orchestriert die periodische Verdichtung und Bereinigung von SSTables. | `src/compaction/engine.rs` |
| `CostBasedAdaptivePlanner` | `{ read_ratio_threshold: f64, min_sstables_per_tier: usize, size_ratio: f64, }` | Reference implementation of cost-based adaptive compaction (EcoTune / ArceKV inspired). Adjusts compaction aggressiveness based on read-vs-write work… | `src/compaction/adaptive.rs` |
| `DecodedTextSegment` | `{ pub tenant: TenantId, pub col: CatalogColId, pub gen: GenerationId, pub doc_lengths: Vec<(ChunkSlot, u32)>, pub postings: Vec<(String, Vec<(ChunkSlot, u32)>)>, }` | Dekodiertes V4-Textsegment. | `src/segments.rs` |
| `DecodedVectorSegment` | `{ pub tenant: TenantId, pub col: CatalogColId, pub gen: GenerationId, pub entries: Vec<VectorSegmentEntry>, }` | Dekodiertes V4-Vektorsegment. | `src/segments.rs` |
| `DecodedVisCollection` | `{ pub tenant: TenantId, pub col: CatalogColId, pub gen: GenerationId, pub entries: Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>, }` | Dekodierter `VisTable`-Snapshot. | `src/vis_table.rs` |
| `DocumentManifest` | `{ pub content_hash: [u8; 32], pub chunk_count: u32, pub chunk_slots: Vec<ChunkSlot>, pub gen: GenerationId, pub source: ManifestSource, pub acl_labels: BTreeSet<… }` | Dokument-Manifest unter `t:{tenant}:c:{col_id}:dm:{doc_key}` (`SPEC §5.1`, `D-88`). | `src/record.rs` |
| `FaultGuard` | `{ state: Arc<State>, id: u64, latch: Option<Latch>, }` | Entfernt beim Drop die zugehörige Regel (auch beim Unwind) und gibt einen Latch frei. | `src/wal/fault.rs` |
| `FlushBarrierSnapshot` | `{ /// Bis einschließlich dieser Sequenz sind alle Commits eingefroren. pub cut_seq: CommitSeq, /// Eingefrorene MemTable (sofern Mutationen vorlagen). pub memtab… }` | Ergebnis einer `FlushBarrier` durch die Pipeline (`D-80`, `V4`). | `src/lsm/actor.rs` |
| `FusedFlushArtifacts` | `{ /// Persistierter `TimeIndex` (`time_index-<seq>.bin`). pub time_index_file: Option<String>, /// Persistierter Aktor-Zustand (`actor_state-<seq>.bin`). pub act… }` | Neben-Artefakte eines verschmolzenen V4-Flushes im selben Manifest-Eintrag (`D-69`). | `src/manifest/entry.rs` |
| `GateModel` | `{ inner: StoreGate, }` | Produktions-`StoreGate` mit einer schmalen, Loom-tauglichen Schnittstelle. | `src/loom_api.rs` |
| `Held` | `(tuple/unit)` | Zeuge einer registrierten Sperre. | `src/lsm/lock_order.rs` |
| `Held` | `(tuple/unit)` | Zeuge ohne Inhalt im Release-Build. | `src/lsm/lock_order.rs` |
| `InMemoryStorageEngine` | `{ data: Arc<RwLock<StoreDataMap>>, staged: Arc<RwLock<StagedTxMap>>, seq: Arc<AtomicU64>, last_tx: Arc<RwLock<TxId>>, }` | An in-memory implementation of [`StorageEngine`] guaranteed to perform no disk I/O. | `src/engine/memory_only.rs` |
| `Latch` | `(tuple/unit)` | Deterministischer Haltepunkt anstelle eines Sleeps. | `src/wal/fault.rs` |
| `LsmConfig` | `{ /// Path to the data directory. pub path: PathBuf, /// Maximum size of the memtable before flushing to disk. pub memtable_size_limit: usize, /// Maximum RAM us… }` | Configuration for the LSM storage engine. | `src/lsm/config.rs` |
| `LsmState` | `{ pub(crate) memtable: Arc<MemTable>, pub(crate) immutable_memtables: Vec<Arc<MemTable>>, }` | — | `src/lsm/guard.rs` |
| `LsmStorage` | `{ pub(super) config: LsmConfig, pub(super) state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>, /// SSTables stored separately for shared access with com… }` | — | `src/lsm/engine.rs` |
| `Manifest` | `{ pub(super) path: PathBuf, pub(super) io: StoreIo, pub(super) file: Arc<parking_lot::Mutex<AppendFile>>, pub(super) operation_lock: Arc<crate::lsm::lock_order::… }` | — | `src/manifest/core.rs` |
| `ManifestSource` | `{ pub uri: String, pub mime: String, pub pages: u32, }` | Herkunftsinformationen eines Dokuments im Manifest (`SPEC §5.1`). | `src/record.rs` |
| `MemTable` | `{ /// Sharded storage: each shard holds a disjoint subset of keys. /// Shard selection is deterministic via `shard_for()`. shards: [MemTableShard; SHARD_COUNT],… }` | — | `src/memtable.rs` |
| `Mfw5Header` | `{ pub version: u8, pub flags: u8, pub first_seq: CommitSeq, pub seg_id: u32, }` | Dekodierter `MFW5`-Datei-Header (24 B). | `src/wal/mfw5.rs` |
| `Mfw5PipelineHandle` | `{ tx: mpsc::Sender<WriterCmd>, visible_seq: Arc<AtomicU64>, visible_watch_rx: watch::Receiver<CommitSeq>, snapshots: Arc<SnapshotRegistry>, budget: Arc<BudgetLed… }` | Handle auf die laufende `V3`-Commit-Pipeline (`WAL-Writer-Aktor -> Applier-Task`). | `src/lsm/actor.rs` |
| `Mfw5ReplayReport` | `{ pub frames_replayed: u64, pub last_seq: Option<CommitSeq>, pub valid_end_offset: u64, pub last_tag: [u8; 16], pub wal_torn_tail_total: u64, pub wal_tail_loss:… }` | Ergebnis eines Streaming-Replays über eine `MFW5`-Segmentdatei (`D-81`, `D-96`). | `src/wal/mfw5.rs` |
| `Mfw5SegmentReader` | `{ vfs: Arc<dyn contextra_ports::Vfs>, file: Box<dyn contextra_ports::VfsFile>, file_len: u64, quarantine_dir: PathBuf, key_manager: Option<Arc<KeyManager>>, tail… }` | Cursor-basierter Streaming-Leser für ein einzelnes `MFW5`-Segment (`O(MAX_WAL_ENTRY_SIZE)` RAM). | `src/wal/mfw5.rs` |
| `OpenReport` | `{ /// Gesetzter Hinweis bei abgeschnittenem `Ambiguous`-WAL-Ende unter `WalTailPolicy::Quarantine`. pub wal_tail_loss: Option<WalTailLossReport>, /// Zähler für… }` | Strukturierter Öffnungs- und WAL-Recovery-Bericht (`SPEC §6.3`, `D-81`, `D-96`, `I-10`). | `src/wal/mfw5.rs` |
| `OrderedMutex` | `{ rank: u32, inner: Arc<tokio::sync::Mutex<T>>, }` | `tokio::sync::Mutex` mit festem Rang. | `src/lsm/lock_order.rs` |
| `OrderedRwLock` | `{ rank: u32, inner: tokio::sync::RwLock<T>, }` | `tokio::sync::RwLock` mit festem Rang. | `src/lsm/lock_order.rs` |
| `OsKeyMaterialSource` | `(tuple/unit)` | Default production implementation using OS CSPRNG (`rand::rngs::OsRng`). Fail-closed: returns error on entropy exhaustion or failure without fallback. | `src/key_source.rs` |
| `Ranked` | `{ guard: G, _held: Held, }` | Guard samt Rang-Zeuge. Der Zeuge wird nach dem Guard freigegeben. | `src/lsm/lock_order.rs` |
| `RealFs` | `(tuple/unit)` | Default POSIX/OS filesystem implementation of [`Vfs`] for contextra-store. | `src/io_seam/real_fs.rs` |
| `RealFsFile` | `{ file: std::fs::File, }` | Standard [`VfsFile`] handle based on [`std::fs::File`]. | `src/io_seam/real_fs.rs` |
| `ReapPolicy` | `{ /// Maximales Alter eines `Pin`, bevor er bereinigt wird. pub max_pin_age: Duration, /// Optionales maximales Alter eines `Guard` (`None` = Guards nie bereinig… }` | Altersrichtlinie für [`SnapshotRegistry::reap_expired`]. Standardwerte (`D-103`): `max_pin_age = 60 s`, `max_guard_age = Some(60 s)` (alle Registrier… | `src/txn/pins.rs` |
| `Reaped` | `{ /// Sequenznummer der bereinigten Registrierung. pub seq: u64, /// Art der bereinigten Registrierung (`Guard` oder `Pin`). pub kind: RegistrationKind, /// Zuge… }` | Berichtseintrag für eine durch [`SnapshotRegistry::reap_expired`] entfernte Registrierung. # Fehler / # Crash Reiner Werttyp ohne fehlbare Operatione… | `src/txn/pins.rs` |
| `RecordFlags` | `{ pub tainted: bool, pub detector_version: u8, }` | Flags eines Chunk-Datensatzes (`D-88`): Taint-Bit und Version des Injection-Detektors. | `src/record.rs` |
| `RegistrationId` | `(tuple/unit)` | Eindeutige, nicht wiederverwendete Kennung einer Registrierung (Guard oder Pin). Wird pro [`SnapshotRegistry`] strikt monoton ab `1` vergeben und bes… | `src/txn/pins.rs` |
| `RevokeReport` | `{ /// Anzahl der widerrufenen Registrierungen (`Guard` und `Pin`) des Mandanten. pub revoked: usize, /// Anzahl mandantenloser Registrierungen im Bereich, die be… }` | Bericht über einen mandantenbezogenen Snapshot-Entzug durch [`SnapshotRegistry::revoke_covering_report`]. Enthält ausschließlich Zähler und Sequenznu… | `src/txn/pins.rs` |
| `SieveCacheBackend` | `{ state: RwLock<SieveCacheState>, }` | Trait abstraction for block cache backend implementations. ## Approximative LRU & Lock-Optimized Read Path SSTable block caches store immutable 4KB d… | `src/sstable/block_cache.rs` |
| `SnapshotGuard` | `{ registry: Arc<Inner>, id: RegistrationId, seq_no: u64, tenant: Option<TenantId>, revoked: Arc<AtomicBool>, }` | RAII-Guard (Resource Acquisition Is Initialization) für einen aktiven Lese-Snapshot. Hält einen Snapshot in der [`SnapshotRegistry`] gepinnt, solange… | `src/txn/pins.rs` |
| `SnapshotRegistry` | `{ inner: Arc<Inner>, }` | Zentrale Registrierung für aktive Lese-Snapshots im System. ### Synchronisationsstrategie: - `active`: Ein sortierter `BTreeMap`, geschützt durch ein… | `src/txn/pins.rs` |
| `SnapshotRegistryConfig` | `{ /// Maximale Anzahl gleichzeitig aktiver Snapshots (Default: 100.000). pub max_active_snapshots: usize, /// Maximales Alter eines Snapshots (Default: 60 s, `D-… }` | Konfigurationsoptionen für die [`SnapshotRegistry`]. | `src/txn/pins.rs` |
| `SstableBuilder` | `{ path: PathBuf, tmp_path: PathBuf, file: Option<Box<dyn VfsFile>>, vfs: Arc<dyn Vfs>, block_builder: BlockBuilder, block_size: usize, index: Vec<(Bytes, u64)>,… }` | Erzeugt deterministisch geordnete SSTable-Dateien mit Datenbloecken und Index. | `src/sstable/builder.rs` |
| `SstableMetadata` | `{ pub first_key: Bytes, pub last_key: Bytes, pub file_size: u64, pub min_tx_id: u64, pub max_tx_id: u64, pub min_seq: u64, pub max_seq: u64, }` | Metadata for an SSTable. | `src/sstable/builder.rs` |
| `SstableReader` | `{ pub(super) source: BlockSource, pub(super) index: Vec<(Bytes, u64)>, pub(super) metadata: SstableMetadata, /// Byte offset where the index data begins (= end o… }` | Liest SSTable-Dateien mit Block-Cache und Bloom-Filter-Unterstuetzung. | `src/sstable/reader.rs` |
| `SstableStream` | `{ pub(super) cursor: SstableCursor<Arc<SstableReader>>, pub(super) since_budget: u32, }` | — | `src/sstable/stream.rs` |
| `StaticKeyMaterialSource` | `{ key_stream: std::sync::Arc<parking_lot::Mutex<Vec<u8>>>, }` | Fixed deterministic key material source for reproducible testing and fault simulation. | `src/key_source.rs` |
| `StoreEnv` | `{ /// Datei- und Verzeichniszugriffe (WAL, SST, Manifest, Erasure). pub io: StoreIo, /// Zeitquelle (Commit-Zeitstempel, Pin-Alter, Sperr-Wartezeit). pub clock:… }` | Dateisystem, Uhr und Zufallsquelle eines Stores. | `src/io_seam/env.rs` |
| `StoreErasureConfig` | `{ /// Ablageverzeichnis für Journal und Pending-Delete-Liste (`<data_dir>/erasure`). pub dir: PathBuf, /// Vorab reservierter Speicherplatz für das Journal (Defa… }` | Konfiguration für den [`StoreErasureKernel`] (§3.1). Besitzt bewusst kein `Default`, da `dir` explizit vom Datenpfad abgeleitet muss. | `src/erasure/mod.rs` |
| `StoreErasureKernel` | `{ cfg: StoreErasureConfig, health: Arc<parking_lot::RwLock<crate::lsm::engine::StorageHealth>>, clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,… }` | Zentraler Erasure-Kernel des `contextra-store` (Ring 1). Implementiert [`ports::ErasureKernel`]. | `src/erasure/mod.rs` |
| `StoreIo` | `{ vfs: Arc<dyn Vfs>, /// `true` nur für das echte Dateisystem (`RealFs`); nur dort ist mmap möglich. real_fs: bool, }` | Central Store I/O abstraction (`StoreIo`) wrapping `Arc<dyn Vfs>`. | `src/io_seam.rs` |
| `StoreIoBudget` | `{ state: Arc<Mutex<SharedBucketState>>, clock: Arc<dyn Clock>, pressure_rx: watch::Receiver<SystemPressure>, max_io_bytes_per_second: u64, erase_io_share: f32, }` | Zentrales kooperatives I/O-Budget je Store (`ports::IoBudget`). # Fehler `acquire` liefert [`ErasureError::Cancelled`], wenn die Abbruchbedingung ein… | `src/io_budget.rs` |
| `SystemPressure` | `{ pub wal_queue_depth: usize, pub scheduler_queue_depth: f32, // 0.0–1.0 (Tokio global scheduler queue depth ratio) pub blocking_util: f32, // 0.0–1.0 (Blocking… }` | — | `src/system_pressure.rs` |
| `SystemPressureMonitor` | `{ pressure_tx: tokio::sync::watch::Sender<SystemPressure>, pub pressure_rx: tokio::sync::watch::Receiver<SystemPressure>, sampling_interval: Duration, pub(crate)… }` | — | `src/system_pressure.rs` |
| `TenantKeyCodec` | `{ tenant_id: TenantId, /// Vorberechnetes Scan-Präfix ohne Allokation im Hot-Path. scan_prefix_cache: Vec<u8>, }` | Encodes LSM storage keys with tenant isolation prefixes. | `src/tenant_codec.rs` |
| `TenantScopedStorage` | `{ inner: S, codec: TenantKeyCodec, }` | Tenant-aware `StorageEngine` wrapper implementing strict key-level isolation (INV-TENANT-2). | `src/tenant_codec.rs` |
| `TimeIndex` | `{ entries: Vec<(u64, CommitSeq)>, }` | Deterministische Abbildung `commit_unix_ms -> CommitSeq`. | `src/time_index.rs` |
| `TokenBucket` | `{ bytes_written: u64, last_reset_nanos: u64, max_bps: u64, clock: Arc<dyn Clock>, }` | Deterministischer Token-Bucket für I/O-Ratenbegrenzung. Kapselt die exakte Arithmetik aus der Compaction-Schleife (`compaction/engine.rs`), sodass be… | `src/io_budget.rs` |
| `TxBuffer` | `{ shards: Vec<RwLock<TxShard<T>>>, key_shards: Vec<RwLock<KeyShard>>, tx_timeout: Duration, config: TxBufferConfig, global_staged_bytes: AtomicUsize, clock: StdA… }` | Verwaltet gepufferte Transaktionen, deren Staging-Operationen und ReadSets. ### Synchronisations- und Sperrstrategie: Jeder Shard besitzt ein eigenes… | `src/txn/buffer.rs` |
| `TxBufferConfig` | `{ /// Timeout-Dauer, nach der verwaiste (inaktive) Transaktionen automatisch abgeräumt werden. pub tx_timeout: Duration, /// Maximale empfohlene Anzahl gleichzei… }` | Konfigurationsoptionen für den [`TxBuffer`]. | `src/txn/buffer.rs` |
| `VectorSegmentEntry` | `{ /// Chunk-Slot. pub slot: ChunkSlot, /// Dimension. pub dim: u32, /// Roh-`f32`-Vektor. pub values: Vec<f32>, /// SQ8-quantisierte Codes. pub sq8: Vec<u8>, ///… }` | Dekodierter Vektor-Eintrag aus einem V4-Vektorsegment. | `src/segments.rs` |
| `WalCheckpoint` | `{ /// Kleinste noch nötige WAL-Segment-ID beim Replay. pub min_replay_seg_id: u32, /// Start-Byte-Offset im ersten zu replienden Segment (`>= MFW5_HEADER_LEN` od… }` | Checkpoint-Anker vor dem Löschen versiegelter WAL-Segmente (`I-12`, `D-81`). | `src/wal/mfw5.rs` |
| `WalFaults` | `(tuple/unit)` | Fault-Regeln einer WAL- bzw. Store-Instanz. Klone teilen sich den Zustand. | `src/wal/fault.rs` |
| `WalTailLossReport` | `{ /// Betroffene Segment-ID. pub segment: u32, /// Byte-Offset des verworfenen letzten Frames. pub offset: u64, /// Anzahl gesicherter Rohbytes. pub bytes: usize… }` | Verlustbericht über ein abgeschnittenes `Ambiguous`-WAL-Ende (`D-81`, `D-96`). | `src/wal/mfw5.rs` |
| `WorkloadMetrics` | `{ read_count: AtomicU64, write_count: AtomicU64, last_seq_no: AtomicU64, }` | Operational workload metrics captured deterministically without wall-clock time (P28 compliance). All trigger decisions are strictly derived from tra… | `src/compaction/adaptive.rs` |
| `WorkloadMetricsSnapshot` | `{ pub read_count: u64, pub write_count: u64, pub last_seq_no: u64, }` | Point-in-time snapshot of operational workload metrics. | `src/compaction/adaptive.rs` |

### Öffentliche Datentypen — Enums (13)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `Action` | `/// Schreibfehler vor dem ersten Byte; der Aktor vergiftet mit `WriteFailed` (R-4). Fail(ErrorKind), /// Torn Write: nur `bytes` Bytes des Batches erreichen die Datei. PartialWrite { bytes: usize },…` | Wirkung einer Regel. | `src/wal/fault.rs` |
| `BloomHash` | `/// ID 0: BLAKE3-Präfix (nur Lesepfad und explizit geschriebene Altformate). Blake3Legacy, /// ID 1: XXH3-128 (Standard ab V5). #[default] Xxh3_128,` | Hash-Funktion der Bloom-Bits. Persistent als `bloom_hash_id` im SSTable-V5-Footer codiert (`WP-P1r`, `D-41`); V2–V4 verwenden implizit [`BloomHash::B… | `src/sstable/bloom.rs` |
| `CompactionStrategy` | `/// Standard Size-Tiered Compaction Strategy optimized for write throughput. WriteOptimizedSTCS, /// Aggressive compaction merging more tiers / full LSM to reduce read amplification. ReadOptimizedAgg…` | Compaction strategy variants selected by adaptive planner. | `src/compaction/adaptive.rs` |
| `IndexOp` | `/// Einfügen eines Dokuments mit Nutzlast (z. B. Einbettungs-Vektoren oder Schlüssel-Werte). Insert { /// Kennung des Dokuments. doc_id: DocId, /// Assoziierte Nutzdaten. data: T, }, /// Entfernen ei…` | Eine im Puffer vorgemerkte Operation auf einem Index. | `src/txn/buffer.rs` |
| `ManifestEntry` | `/// A new SSTable file was created and fully fsynced. Add { path: PathBuf, max_tx: u64 }, /// An SSTable file was removed or superseded. Remove { path: PathBuf }, /// A transaction rollback operation…` | An entry in the SSTable manifest log. | `src/manifest/entry.rs` |
| `MetadataScalar` | `Null, Bool(bool), Int(i64), FloatBits(u64), Str(String),` | Kanonisch kodierbarer Metadatenwert ohne JSON-Serialisierung. | `src/record.rs` |
| `PressureLevel` | `Normal, Elevated, // Warnung: System unter Last Critical, // Backpressure aktiv: neue Inserts verlangsamen` | — | `src/system_pressure.rs` |
| `RecoveryPolicy` | `/// Move unknown SSTables into a durable quarantine directory. #[default] Quarantine, /// Abort startup and preserve the unknown files in place. Fail, /// Validate unknown SSTables with the reader an…` | Startup handling for SSTables that are absent from an otherwise valid manifest. | `src/lsm/config.rs` |
| `RegistrationKind` | `/// RAII-geschützter Lese-Snapshot ([`SnapshotGuard`]). Guard, /// Dauerhaft gepinnte Sequenznummer (z. B. für Checkpoints oder Backups). Pin,` | Art einer aktiven Snapshot-Registrierung in der [`SnapshotRegistry`]. # Fehler / # Crash Reiner Aufzählungstyp ohne fehlbare Operationen. | `src/txn/pins.rs` |
| `StorageHealth` | `Healthy, FlushFailing, JournalPoisoned,` | Health status of the storage engine. | `src/lsm/engine.rs` |
| `TxMatch` | `/// Der nächste Append dieser Instanz. Any, /// Der nächste Append, der die Transaktion mit dieser ID enthält. Tx(u64), /// Der n-te Append nach dem Scharfschalten (1-basiert; 0 löst nie aus). Nth(u3…` | Auswahl des Appends, auf den eine Regel wirkt. Für [`Action::FailTruncate`] wird die Auswahl ignoriert: ein Truncate trägt keine Transaktion, die Reg… | `src/wal/fault.rs` |
| `UpsertPlan` | `/// Identischer Inhalt, Fingerprint, Quelle und ACL-Labels -> No-op. NoOp { existing_version: u64 }, /// Inhalt und Fingerprint gleich, nur `source` oder `acl_labels` geändert -> nur `PutManifest`. P…` | Ergebnis der Idempotenz- und Aktualisierungsprüfung beim `upsert` (`D-88` Nr. 5). | `src/record.rs` |
| `WalTailPolicy` | `/// Rohbytes nach `wal.quarantine/<seg>-<off>.bin` retten, kürzen und in `OpenReport.wal_tail_loss` ausweisen. #[default] Quarantine, /// Fail-stop mit `ContextraError::WalTailAmbiguous` ohne Dateiän…` | Politik für ein mehrdeutiges WAL-Ende (`D-81`, `D-91`, `D-96`). | `src/wal/mfw5.rs` |

### Typ-Aliase (2)

| Alias | Definition | Beschreibung |
|---|---|---|
| `BlockCacheShard` | `type BlockCacheShard= SieveCacheBackend` | — |
| `MemTableVersion` | `type MemTableVersion= (u64, Bytes, u64)` | One version of a key as stored in the MemTable: `(seq_no incl. TOMBSTONE_BIT, value, tx_id)`. |

### Konstanten (47)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `ALL_RANKS` | `[u32` | Alle Ränge in aufsteigender Reihenfolge. |
| `BLOCKING_UTIL_CRITICAL` | `f32` | — |
| `BLOCKING_UTIL_ELEVATED` | `f32` | — |
| `BLOCK_CACHE_SHARDS` | `usize` | Sharded block cache: 64 independent shards to reduce contention. Shard selection uses ahash tuple hashing on (file_id, offset). |
| `CHUNK_RECORD_VERSION` | `u8` | Aktuelle Formatversion eines binären Chunk-Datensatzes (`r:{slot}`). |
| `COPY_CHUNK_BYTES` | `usize` | Blockgröße der streamenden Kopie in [`StoreIo::copy_durable`]. |
| `CURRENT_MANIFEST_VERSION` | `u8` | — |
| `DEFAULT_ERASE_RESERVE_BYTES` | `u64` | Standardgröße der Neuschreib-Reserve `RESERVE` (`2 × max_rewrite_file_bytes`, `D-98`). |
| `DEFAULT_ERASE_REWRITE_WINDOW_SECS` | `u64` | Standard-Bündelungsfenster für `erase`-Dateineuschreiben (`D-99`). |
| `DEFAULT_MAX_OPS_PER_TX` | `usize` | — |
| `DEFAULT_MAX_READ_SET_KEYS` | `usize` | Standard-Maximalanzahl an getrackten Lese-Schlüsseln pro Transaktion (100.000 Schlüssel). |
| `DEFAULT_MAX_REWRITE_FILE_BYTES` | `u64` | Maximale Dateigröße für G3-Neuschreiben (`D-98`, Default 64 MiB). |
| `DEFAULT_MAX_TOTAL_STAGED_BYTES` | `usize` | Standard-Maximalgröße für den globalen Puffer über alle Transaktionen hinweg (256 MiB). |
| `DEFAULT_MAX_TX_STAGED_BYTES` | `usize` | Standard-Maximalgröße für gepufferte Rohdaten pro Einzelschreibtransaktion (16 MiB). |
| `DEFAULT_SHARD_COUNT` | `usize` | Standardanzahl an Partitionen (Shards) im Transaktionspuffer (64 Shards). |
| `DOC_MANIFEST_VERSION` | `u8` | Aktuelle Formatversion eines Dokument-Manifests (`dm:{doc_key}`). |
| `LEGACY_MANIFEST_HEADER_MAGIC` | `&[u8` | — |
| `MANIFEST_HEADER_MAGIC` | `&[u8` | — |
| `MAX_MFW5_PAYLOAD_LEN` | `usize` | Maximale Nutzlastgröße je `MFW5`-Frame (64 MiB; begrenzt Streaming-Puffer `I-9`). |
| `MAX_WAL_ENTRY_SIZE` | `u32` | Maximale Größe eines einzelnen WAL-Frame-Payloads (64 MiB). |
| `MEMTABLE_SCAN_BATCH` | `usize` | Maximum number of keys an async caller should collect per [`MemTable::next_batch`] call. |
| `MFW5_FLAG_ENCRYPTED` | `u8` | Flag für AES-256-GCM-SIV-verkettete Frames (`SPEC §6.3`). |
| `MFW5_FORMAT_VERSION` | `u8` | Aktuelle Header-Version innerhalb `MFW5`. |
| `MFW5_FRAME_SYNC` | `u32` | Frame-Sync-Marker (`SPEC §6.3`). |
| `MFW5_HEADER_LEN` | `usize` | Exakte Header-Größe in Bytes. |
| `MFW5_MAGIC` | `&[u8` | 4-Byte-Dateikopf für `MFW5`. |
| `RANK_BLOCK_CACHE` | `u32` | — |
| `RANK_CATALOG_MUTEX` | `u32` | — |
| `RANK_ERASURE_GATE` | `u32` | — |
| `RANK_ERASURE_KERNEL` | `u32` | — |
| `RANK_FLUSH_MUTEX` | `u32` | — |
| `RANK_MANIFEST_MUTEX` | `u32` | — |
| `RANK_MEMTABLE_SHARDS` | `u32` | — |
| `RANK_SNAPSHOT_REGISTRY` | `u32` | — |
| `RANK_SSTABLES_RWLOCK` | `u32` | — |
| `RANK_STATE_RWLOCK` | `u32` | — |
| `SCHEDULER_QUEUE_CRITICAL` | `f32` | — |
| `SCHEDULER_QUEUE_ELEVATED` | `f32` | — |
| `SSTABLE_FORMAT_CURRENT` | `u16` | Aktuell geschriebene SSTable-Format-Version (V5 = V4-Layout + `bloom_hash_id` im Footer). |
| `SSTABLE_MAGIC_LEGACY` | `u32` | — |
| `SSTABLE_MAGIC_MFSX` | `u32` | Binary search for a key index inside a SSTable data block. Returns `Ok(Ok(index))` if the exact key is found, or `Ok(Err(index))` indicating the inse… |
| `STAGING_ENTRY_OVERHEAD_BYTES` | `usize` | Fester Speicher-Overhead pro gepufferter Operation (32 Bytes). |
| `STORE_CLOSED_MSG` | `&str` | Fehlertext für Schreibzugriffe nach `close()`. |
| `STORE_FORMAT` | `u32` | Verbindlicher Format-Marker ab `V3` (`SPEC §5.1`, `D-92`). |
| `STREAM_READ_CHUNK_BYTES` | `usize` | Größe des Streaming-Lesepuffers (`I-9`: 1 MiB). |
| `WAL_QUEUE_CRITICAL_THRESHOLD` | `usize` | — |
| `WAL_QUEUE_ELEVATED_THRESHOLD` | `usize` | — |

### Öffentliche Funktionen (441)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn add_memtable_bytes(&self, bytes: u64)` | Verbucht Apply-Bytes direkt auf `memtable_used` (z. B. Replay ohne Vorab-Guard). | `src/budget.rs` |
| `pub fn in_flight_used(&self) -> u64` | Aktuell reservierte In-Flight-Bytes im Schreibpfad. | `src/budget.rs` |
| `pub fn max_memory_bytes(&self) -> u64` | Konfiguriertes Gesamtspeicherbudget in Bytes. | `src/budget.rs` |
| `pub fn memtable_used(&self) -> u64` | Aktuell genutzter MemTable-Speicher. | `src/budget.rs` |
| `pub fn new(max_memory_bytes: u64) -> Self` | Erstellt ein neues `BudgetLedger` für `max_memory_bytes`. | `src/budget.rs` |
| `pub fn release_memtable_bytes(&self, bytes: u64)` | Gibt MemTable-Bytes nach Flush frei (sättigend bei `0`). | `src/budget.rs` |
| `pub fn settle_to_memtable(mut self)` | Überträgt reservierte Bytes beim Apply von `in_flight` nach `memtable`. | `src/budget.rs` |
| `pub fn total_used(&self) -> u64` | Gesamte RAM-Belegung über alle fünf Komponenten. | `src/budget.rs` |
| `pub fn try_reserve_write( self: &Arc<Self>, bytes: u64, retry_after_ms: u32, ) -> Result<BudgetReservation>` | Atomare In-Flight-Reservierung vor dem Anhängen ans WAL (`D-90`). Bei Überschreitung wird `ContextraError::Overloaded { retry_after_ms }` g… | `src/budget.rs` |
| `pub fn with_write_limit(max_memory_bytes: u64, write_share_bytes: u64) -> Self` | Erstellt ein Ledger mit explizitem Schreibbudget (z. B. `max_ram_mb` für `T-APPLY-1`). | `src/budget.rs` |
| `pub fn write_share_bytes(&self) -> u64` | Konfiguriertes Schreibbudget (`memtable + in_flight`) in Bytes. | `src/budget.rs` |
| `pub fn write_used(&self) -> u64` | Gesamte Schreibspeicher-Belegung (`memtable + in_flight`). | `src/budget.rs` |
| `pub fn new() -> Self` | Creates a new WorkloadMetrics counter instance initialized to zero. | `src/compaction/adaptive.rs` |
| `pub fn new(read_ratio_threshold: f64, min_sstables_per_tier: usize, size_ratio: f64) -> Self` | Creates a new CostBasedAdaptivePlanner with configurable read ratio threshold. | `src/compaction/adaptive.rs` |
| `pub fn record_read(&self)` | Records a read operation atomically. | `src/compaction/adaptive.rs` |
| `pub fn record_write(&self, seq_no: u64)` | Records a write operation and updates the latest sequence number atomically. | `src/compaction/adaptive.rs` |
| `pub fn snapshot(&self) -> WorkloadMetricsSnapshot` | Takes a deterministic snapshot of current metrics for compaction strategy evaluation. | `src/compaction/adaptive.rs` |
| `pub fn validate_tombstone_safety( candidates: &[Arc<SstableReader>], min_active_seqno: u64, is_full_compaction: bool, ) -> bool` | Hard invariant verification enforcing INV-COMPACTION-ADAPTIVE-1. Validates that no candidate tombstone with `seq >= min_active_seqno` can e… | `src/compaction/adaptive.rs` |
| `pub async fn compact_all( &self, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, ) -> Result<bool>` | Forces a full compaction over all existing SSTables. This maintenance API merges all currently registered SSTables into a single consolidat… | `src/compaction/engine.rs` |
| `pub async fn compact_range( &self, range: std::ops::RangeInclusive<&[u8]>, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, ) -> Result<bool>` | Compacts all SSTables that overlap with the specified key range `[start, end]`. Neutral maintenance API without domain-specific erasure/shr… | `src/compaction/engine.rs` |
| `pub fn generate_sst_path(&self, data_path: &std::path::Path) -> Result<PathBuf>` | Generates a compaction output path that does not name an existing file. The process-global counter restarts at 1 on every process start, so… | `src/compaction/engine.rs` |
| `pub async fn maybe_compact( &self, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, ) -> Result<bool>` | — | `src/compaction/engine.rs` |
| `pub async fn maybe_compact_with_cancel( &self, sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: &std::path::Path, cancel_token: Option<&tokio_util::sync::CancellationToken>, ) -> Result<bool>` | Evaluates whether compaction should run and performs it with an optional cancellation token. | `src/compaction/engine.rs` |
| `pub async fn merge_sstables( &self, inputs: &[Arc<SstableReader>], output_path: &std::path::Path, min_snapshot_seq: u64, is_full_compaction: bool, ) -> Result<u64>` | Performs a multi-way merge of input SSTables into a single output SSTable. During merge: - Duplicate keys: newest sequence number wins - To… | `src/compaction/engine.rs` |
| `pub async fn merge_sstables_with_cancel( &self, inputs: &[Arc<SstableReader>], output_path: &std::path::Path, min_snapshot_seq: u64, is_full_compaction: bool, cancel_token: Option<&tokio_util::sync::CancellationToken>, ) -> Result<u64>` | Performs a multi-way merge with an optional cancellation token. | `src/compaction/engine.rs` |
| `pub fn new( config: CompactionConfig, snapshot_registry: Arc<SnapshotRegistry>, block_cache: Arc<BlockCache>, key_manager: Option<Arc<KeyManager>>, budget: Arc<contextra_ports::ResourceTracker>, manifest: Option<Arc<crate::manifest::Manifest>>, ) -> Self` | Creates a new compaction engine. | `src/compaction/engine.rs` |
| `pub fn record_read_op(&self)` | Records a read operation for workload tracking. | `src/compaction/engine.rs` |
| `pub fn record_write_op(&self, seq_no: u64)` | Records a write operation for workload tracking. | `src/compaction/engine.rs` |
| `pub async fn run_loop( self: Arc<Self>, sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>, data_path: PathBuf, shutdown: tokio_util::sync::CancellationToken, )` | Runs the background compaction loop. Periodically checks if compaction is needed and performs it. Designed to be spawned via `tokio::spawn`. | `src/compaction/engine.rs` |
| `pub fn select_compaction_candidates( &self, ssts: &[Arc<SstableReader>], ) -> Option<Vec<Arc<SstableReader>>>` | Selects SSTables to compact using Size-Tiered strategy. Groups by size class and returns the group that meets the threshold, prioritizing k… | `src/compaction/engine.rs` |
| `pub fn with_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self` | Attaches a custom clock port for deterministic execution timing (P28). | `src/compaction/engine.rs` |
| `pub fn with_merge_operator(mut self, merge_operator: Arc<dyn MergeOperator>) -> Self` | Attaches a custom merge operator for compaction value merging (§4.12). | `src/compaction/engine.rs` |
| `pub fn with_pressure_rx( mut self, rx: tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>, ) -> Self` | Attaches a system pressure watch receiver to enable pressure-aware compaction backpressure. | `src/compaction/engine.rs` |
| `pub fn with_vfs(mut self, vfs: Arc<dyn Vfs>) -> Self` | Configures a custom VFS implementation for compaction file operations. | `src/compaction/engine.rs` |
| `pub fn retain_key_versions<T, F>(entries: Vec<T>, get_seq: F, floor_seq: u64) -> Vec<T> where F: Fn(&T) -> u64,` | Filters a sequence of entries for a SINGLE key (sorted by raw sequence DESCENDING) according to MVCC retention rules given a `floor` sequen… | `src/compaction/retention.rs` |
| `pub fn retain_key_versions_with_horizon<T, F>( entries: Vec<T>, get_seq: F, floor_seq: u64, ) -> (Vec<T>, u64) where F: Fn(&T) -> u64,` | Wie [`retain_key_versions`], liefert zusätzlich den Verwerf-Horizont (ST-00b): die Seq der behaltenen Boden-Version, falls darunter etwas v… | `src/compaction/retention.rs` |
| `pub fn new() -> Self` | Creates a new, empty in-memory storage engine. | `src/engine/memory_only.rs` |
| `pub fn decide(&self, key: &[u8], raw_seq: u64, _tombstone: bool) -> Decision` | Reine, I/O-freie Entscheidungsfunktion (§7.2). Reihenfolge: `DropKeys` vor `CollapseVersions`. | `src/erasure/filter.rs` |
| `pub fn new(jobs: Arc<GateSnapshot>, collapse: Arc<CollapseMap>) -> Self` | — | `src/erasure/filter.rs` |
| `pub fn check_version(&self, raw_key: &[u8], version_seq: Seq) -> GateDecision` | — | `src/erasure/gate.rs` |
| `pub fn discard_rule(&self, raw_key: &[u8], version_seq: Seq) -> DiscardRule` | — | `src/erasure/gate.rs` |
| `pub fn from_jobs(epoch: u64, mut jobs: Vec<Arc<JobGate>>) -> Self` | — | `src/erasure/gate.rs` |
| `pub fn install_snapshot( &self, mut build: impl FnMut(&GateSnapshot, u64) -> GateSnapshot, ) -> u64` | Atomarer Snapshot-Tausch unter Rang 960. Liefert die neue Epoche zurück. | `src/erasure/gate.rs` |
| `pub fn is_fail_closed(&self) -> bool` | — | `src/erasure/gate.rs` |
| `pub fn new() -> Self` | — | `src/erasure/gate.rs` |
| `pub fn set_fail_closed(&self)` | Aktiviert den Fail-Closed-Modus bei korruptem Journal (I-7, §5.4). Haelt denselben Lock wie [`Self::install_snapshot`]: Ohne ihn kann eine… | `src/erasure/gate.rs` |
| `pub fn snapshot(&self) -> Arc<GateSnapshot>` | — | `src/erasure/gate.rs` |
| `pub fn with_upserted_job(&self, new_epoch: u64, job: JobGate) -> Self` | — | `src/erasure/gate.rs` |
| `pub fn without_job(&self, new_epoch: u64, id: ErasureId) -> Self` | — | `src/erasure/gate.rs` |
| `pub async fn append_batch(&mut self, records: &[JournalRecord]) -> Result<(), ErasureError>` | Schreibt alle Records als einen zusammenhängenden Puffer + `sync_data` (Write-Ahead, I-2). Bei jedem I/O- oder `sync_data`-Fehler wird `poi… | `src/erasure/journal.rs` |
| `pub async fn compact(&mut self, records: &[JournalRecord]) -> Result<(), ErasureError>` | Führt eine atomare Journal-Verdichtung (Rollover) durch (§5.5). Schreibt `journal.new` mit allen Records der offenen Aufträge und nur `Summ… | `src/erasure/journal.rs` |
| `pub fn completed_since_compact(&self) -> u64` | — | `src/erasure/journal.rs` |
| `pub fn has_space_for(&self, estimated_bytes: u64) -> bool` | Prüft, ob vorab genug Platz (oder Reserve) für einen Eintrag vorhanden ist (§4.2). | `src/erasure/journal.rs` |
| `pub fn is_poisoned(&self) -> bool` | — | `src/erasure/journal.rs` |
| `pub fn offset(&self) -> u64` | — | `src/erasure/journal.rs` |
| `pub async fn open( io: StoreIo, dir: PathBuf, reserve_bytes: u64, max_plan_bytes: u32, ) -> Result<JournalOpenResult, ErasureError>` | Öffnet oder erstellt `<dir>/journal.log` und liest alle gültigen Frames (§5.4). | `src/erasure/journal.rs` |
| `pub fn poison(&self)` | — | `src/erasure/journal.rs` |
| `pub fn discard_quarantine(&self) -> Result<usize, ErasureError>` | Verwirft alle Dateien in `quarantine/` und `wal.quarantine/` explizit (`D-91`). | `src/erasure/mod.rs` |
| `pub fn for_data_dir(data_dir: &Path) -> Self` | Erzeugt eine Standardkonfiguration für das angegebene Store-Datenverzeichnis. | `src/erasure/mod.rs` |
| `pub fn pending_delete_notify(&self) -> Arc<tokio::sync::Notify>` | Liefert ein `Notify`-Handle, das benachrichtigt wird, wenn Pending-Delete-Einträge verbleiben (§8). # Fehler Keine; reiner Handle-Zugriff.… | `src/erasure/mod.rs` |
| `pub fn quarantine_has_blockers(&self) -> Result<bool, ErasureError>` | Prüft, ob in `quarantine/` oder `wal.quarantine/` noch nicht abgelaufene Dateien liegen (`D-91`). | `src/erasure/mod.rs` |
| `pub async fn register_collapse( &self, id: ErasureId, entries: Vec<(Vec<u8>, u64)>, ) -> Result<(), ErasureError>` | Registriert Version-Collapse-Einträge (A-1) durabel im Journal und RAM (§7.2). # Fehler Liefert [`ErasureError::JournalPoisoned`], [`Erasur… | `src/erasure/mod.rs` |
| `pub async fn drain_pending(&self) -> Result<u32, ErasureError>` | Versucht, alle aktuell in der Liste stehenden Dateien physisch zu entfernen. | `src/erasure/pending.rs` |
| `pub fn notify_handle(&self) -> Arc<Notify>` | — | `src/erasure/pending.rs` |
| `pub async fn open( io: StoreIo, erasure_dir: &Path, data_dir: PathBuf, retry_limit: u32, ) -> Result<Self, ErasureError>` | Öffnet oder initialisiert die Pending-Delete-Liste. | `src/erasure/pending.rs` |
| `pub async fn remove_after_commit(&self, paths: &[PathBuf]) -> Result<u32, ErasureError>` | Fügt Pfade atomar zur Liste hinzu, löscht sie physisch, synchronisiert das Verzeichnis und entfernt erledigte Pfade wieder aus der Liste (§… | `src/erasure/pending.rs` |
| `pub fn new(deps: StoreDeps, scope: Arc<ResolvedScope>, sealed: Arc<AtomicBool>) -> Self` | — | `src/erasure/purge_lsm.rs` |
| `pub fn new(layer: WitnessLayer, deps: StoreDeps) -> Self` | — | `src/erasure/purge_lsm.rs` |
| `pub async fn charge(&mut self, bytes: u64)` | Verbucht `bytes` asynchron und wartet bei Bedarf kooperativ. | `src/io_budget.rs` |
| `pub fn charge_step(&mut self, bytes: u64) -> Option<Duration>` | Verbucht `bytes` und liefert eine optionale Wartezeit zurück, falls das Budget überschritten wurde. Hält keine Locks über `.await`; der Auf… | `src/io_budget.rs` |
| `pub fn charge_step_with_limit(&mut self, bytes: u64, effective_bps: u64) -> Option<Duration>` | Wie [`Self::charge_step`], jedoch mit einem dynamischen effektiven Limit `effective_bps`. | `src/io_budget.rs` |
| `pub fn new(max_bps: u64, clock: Arc<dyn Clock>) -> Self` | Erzeugt einen neuen Token-Bucket mit `max_bps` (0 = unbegrenzt). | `src/io_budget.rs` |
| `pub fn new( max_io_bytes_per_second: u64, erase_io_share: f32, clock: Arc<dyn Clock>, pressure_rx: watch::Receiver<SystemPressure>, ) -> Self` | Erzeugt ein neues `StoreIoBudget`. `max_io_bytes_per_second == 0` bedeutet unbegrenzten Durchsatz (nur Druckkopplung greift). | `src/io_budget.rs` |
| `pub fn on_sleep_complete(&mut self)` | Aktualisiert den Token-Bucket nach Ablauf einer Wartezeit. | `src/io_budget.rs` |
| `pub fn on_sleep_complete_with_limit(&mut self, effective_bps: u64)` | Aktualisiert den Token-Bucket nach Ablauf einer Wartezeit mit effektivem Limit. | `src/io_budget.rs` |
| `pub async fn copy_durable(&self, from: &Path, to: &Path) -> Result<u64>` | Copies `from` to `to` durably and streaming (`S-06`, `R-4`). Ablauf: Quelle `read_only` öffnen und Länge einfrieren → Ziel-Temp `.{to}.{pid… | `src/io_seam.rs` |
| `pub async fn create_dir_all(&self, path: &Path) -> Result<()>` | Creates directories along `path`. | `src/io_seam.rs` |
| `pub async fn exists(&self, path: &Path) -> Result<bool>` | Checks if a file exists. | `src/io_seam.rs` |
| `pub fn is_legacy_temp_name(file_name: &str) -> bool` | Erkennt Temp-Reste des **früheren** Schemas (`{ziel}.tmp.{pid}.{counter}` bzw. `{ziel}.tmp.{pid}` des SSTable-Builders), damit sie nach ein… | `src/io_seam.rs` |
| `pub async fn len(&self, path: &Path) -> Result<u64>` | Returns the length in bytes of the file at `path`. | `src/io_seam.rs` |
| `pub fn new(vfs: Arc<dyn Vfs>) -> Self` | Creates a new `StoreIo` with the specified `Vfs`. | `src/io_seam.rs` |
| `pub fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>>` | Opens a file using positional VfsFile options. | `src/io_seam.rs` |
| `pub async fn open_async(&self, path: &Path, opts: VfsOpenOptions) -> Result<Box<dyn VfsFile>>` | Opens a file on the blocking pool through the configured VFS. | `src/io_seam.rs` |
| `pub fn open_mmap_source(&self, path: &Path) -> Result<Option<std::fs::File>>` | Opens `path` as a plain `std::fs::File` for memory mapping. Returns `Ok(None)` for every non-real `Vfs` (in-memory, crash or fault injectio… | `src/io_seam.rs` |
| `pub async fn read(&self, path: &Path) -> Result<Vec<u8>>` | Reads an entire file to a vector of bytes. | `src/io_seam.rs` |
| `pub async fn read_at(&self, path: &Path, offset: u64, len: usize) -> Result<Vec<u8>>` | Reads data positionally from `offset` into `buf`. | `src/io_seam.rs` |
| `pub async fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>>` | Reads directory entries as PathBufs. | `src/io_seam.rs` |
| `pub async fn remove_file(&self, path: &Path) -> Result<()>` | Removes a file at `path`. | `src/io_seam.rs` |
| `pub async fn rename(&self, from: &Path, to: &Path) -> Result<()>` | Atomically renames a file. | `src/io_seam.rs` |
| `pub async fn set_readonly(&self, path: &Path) -> Result<()>` | Marks `path` read-only through the configured VFS. Auf dem echten Dateisystem wird zusätzlich verifiziert, dass keine Schreibbits mehr gese… | `src/io_seam.rs` |
| `pub fn supports_mmap(&self) -> bool` | Returns `true` if this port is backed by the real filesystem and can serve mmap. | `src/io_seam.rs` |
| `pub async fn sync_dir(&self, path: &Path) -> Result<()>` | Syncs directory metadata. | `src/io_seam.rs` |
| `pub async fn sync_file(&self, path: &Path) -> Result<()>` | Performs fsync on the file at `path` (opens it read-only and syncs). Windows has no file-by-path sync here (E20) and reports `Unsupported`. | `src/io_seam.rs` |
| `pub async fn sync_parent_dir(&self, path: &Path) -> Result<()>` | Syncs the parent directory of `path` (empty parent means the current directory). Windows has no directory fsync (E20) and reports `Unsuppor… | `src/io_seam.rs` |
| `pub fn temp_path_for(target: &Path) -> PathBuf` | Temp-Pfad für einen atomaren Ersatz von `target` (`R-4`, `DEC-26`). Schema: `<parent>/.{ziel}.{pid}.{counter}.tmp` — versteckt, prozess- un… | `src/io_seam.rs` |
| `pub fn vfs(&self) -> &Arc<dyn Vfs>` | Returns a reference to the inner `Vfs`. | `src/io_seam.rs` |
| `pub async fn write_atomic(&self, path: &Path, data: Vec<u8>) -> Result<()>` | Atomically writes data to `path` with crash-consistency. | `src/io_seam.rs` |
| `pub fn system() -> Self` | Echtes Dateisystem, Systemuhr und Entropie. | `src/io_seam/env.rs` |
| `pub fn with_io(io: StoreIo) -> Self` | Eigenes Dateisystem (z. B. Fehlerinjektion), sonst Systemuhr und Entropie. | `src/io_seam/env.rs` |
| `pub fn file(&self) -> &std::fs::File` | Returns a reference to the inner file. | `src/io_seam/real_fs.rs` |
| `pub fn new(file: std::fs::File) -> Self` | Creates a new `RealFsFile` from an open file handle. | `src/io_seam/real_fs.rs` |
| `pub fn new(bytes: Vec<u8>) -> Self` | Creates a static key material source repeating or providing fixed byte slices. | `src/key_source.rs` |
| `pub fn check(&self, raw_key: &[u8]) -> GateDecision` | — | `src/loom_api.rs` |
| `pub fn install_empty(&self) -> u64` | Installiert einen leeren Snapshot (entspricht dem Ende aller Auftraege). | `src/loom_api.rs` |
| `pub fn install_restricted(&self, id: u8, prefix: &[u8]) -> u64` | Installiert einen Restricted-Auftrag fuer alle Schluessel mit dem Praefix `prefix`. Liefert die neue Epoche. | `src/loom_api.rs` |
| `pub fn is_active(&self) -> bool` | Schnellpfad, den Leser vor jeder Gate-Filterung pruefen. | `src/loom_api.rs` |
| `pub fn is_fail_closed(&self) -> bool` | — | `src/loom_api.rs` |
| `pub fn new() -> Self` | — | `src/loom_api.rs` |
| `pub fn set_fail_closed(&self)` | Aktiviert den Fail-Closed-Modus (korruptes Journal, I-7). | `src/loom_api.rs` |
| `pub fn applier(&self) -> &Arc<dyn CommitApplier>` | Zugriff auf den injizierten `CommitApplier`. | `src/lsm/actor.rs` |
| `pub fn budget(&self) -> &Arc<BudgetLedger>` | Zugriff auf den lock-freien `BudgetLedger`. | `src/lsm/actor.rs` |
| `pub fn ensure_unpoisoned(&self) -> Result<()>` | `Err(Poisoned)`, sobald vergiftet (ST-06). | `src/lsm/actor.rs` |
| `pub async fn flush_barrier(&self) -> Result<FlushBarrierSnapshot>` | Synchronisiert eine `FlushBarrier` durch WAL-Writer -> Applier (`V4`, `D-80`). | `src/lsm/actor.rs` |
| `pub fn gc_horizon(&self) -> u64` | `gc_horizon(&visible_seq)` unter `active.lock()` (`I-4`). | `src/lsm/actor.rs` |
| `pub fn is_poisoned(&self) -> bool` | Prüft auf irreversibles Poison (`I-7`). | `src/lsm/actor.rs` |
| `pub fn is_read_only_degraded(&self) -> bool` | Prüft auf `ReadOnlyDegraded` (`I-8`). | `src/lsm/actor.rs` |
| `pub fn pin_current(&self) -> crate::txn::SnapshotGuard` | Atomarer Snapshot-Pin unter `active.lock()` (`I-4`, Loom **L1**). | `src/lsm/actor.rs` |
| `pub fn poison_cause(&self) -> Option<PoisonCauseKind>` | Gespeicherte Poison-Ursache (erste gewinnt), `None` solange unvergiftet. | `src/lsm/actor.rs` |
| `pub fn resolve_time_at(&self, unix_ms: u64) -> Option<CommitSeq>` | Übersetzt einen Unix-Zeitstempel deterministisch in `CommitSeq` (`T-15`). | `src/lsm/actor.rs` |
| `pub async fn set_read_only_degraded(&self, degraded: bool)` | Setzt/entfernt `ReadOnlyDegraded` (z. B. nach ENOSPC bei Flush/Compaction, `I-8`, `R-10`). | `src/lsm/actor.rs` |
| `pub async fn shutdown(&self) -> Result<()>` | Beendet WAL-Writer und Applier geordnet und wartet deren Drain ab. | `src/lsm/actor.rs` |
| `pub fn spawn(init: ActorInit) -> Result<Self>` | Startet WAL-Writer-Aktor und Applier-Task aus dem wiederhergestellten Startzustand. | `src/lsm/actor.rs` |
| `pub async fn submit(&self, req: CommitRequest) -> CommitOutcome` | Übergibt einen [`CommitRequest`] und liefert ein dreiwertiges [`CommitOutcome`] (`D-89`). Abbruch der zurückgegebenen Future nach Einreihen… | `src/lsm/actor.rs` |
| `pub fn visible_atomic(&self) -> &AtomicU64` | Rohreferenz auf `visible_seq` (nur für `SnapshotRegistry::pin_current`). | `src/lsm/actor.rs` |
| `pub fn visible_seq_u64(&self) -> u64` | Aktuell publizierte `CommitSeq` (`Ordering::Acquire`). | `src/lsm/actor.rs` |
| `pub fn watch_visible(&self) -> watch::Receiver<CommitSeq>` | Watch-Empfänger auf publizierte [`CommitSeq`]s (`SPEC §6.9` Schritt 4). | `src/lsm/actor.rs` |
| `pub fn decode(data: &[u8]) -> Result<Self>` | Dekodiert und prüft einen gespeicherten Zustand. | `src/lsm/catalog_state.rs` |
| `pub fn encode(&self) -> Result<Vec<u8>>` | Kodiert den Zustand kanonisch mit CRC-32-Prüfsumme. | `src/lsm/catalog_state.rs` |
| `pub fn default_max_ram_mb() -> u64` | Ermittelt den Standard-Speicherbudget-Anteil (25 % des physischen RAM, mindestens 256 MiB, `SPEC §9.1`, `D-55`). | `src/lsm/config.rs` |
| `pub fn block_cache_for_test(&self) -> Arc<crate::sstable::BlockCache>` | — | `src/lsm/engine.rs` |
| `pub fn budget_for_test(&self) -> Arc<ResourceTracker>` | — | `src/lsm/engine.rs` |
| `pub fn budget_ledger(&self) -> &Arc<BudgetLedger>` | Lock-freies BudgetLedger (`SPEC §9.1`, `D-90`). | `src/lsm/engine.rs` |
| `pub fn clock(&self) -> Arc<dyn contextra_ports::Clock>` | Returns the currently configured clock port. | `src/lsm/engine.rs` |
| `pub async fn close(&self) -> Result<()>` | Gracefully closes the storage engine. | `src/lsm/engine.rs` |
| `pub fn data_path(&self) -> &std::path::Path` | Returns the data directory path. | `src/lsm/engine.rs` |
| `pub fn discard_quarantine(&self) -> Result<usize>` | Verwirft alle Quarantäne-Dateien explizit (`contextra wal repair --discard-quarantine`, `D-91`). | `src/lsm/engine.rs` |
| `pub fn erasure_boot_report(&self) -> crate::erasure::BootReport` | Liefert den Boot-Bericht des Erasure-Kernels. | `src/lsm/engine.rs` |
| `pub fn erasure_kernel(&self) -> Arc<dyn contextra_ports::ErasureKernel>` | Liefert den primären Erasure-Kernel dieses Stores. | `src/lsm/engine.rs` |
| `pub fn erasure_pending_delete_notify(&self) -> Arc<tokio::sync::Notify>` | Notify handle fired while pending-delete paths remain. | `src/lsm/engine.rs` |
| `pub fn faults(&self) -> &crate::wal::WalFaults` | Fault-Regeln dieses Stores (an das MFW5-Writer-Handle gebunden). | `src/lsm/engine.rs` |
| `pub async fn get_at_seq_tracked( &self, tx_id: contextra_types::TxId, key: &[u8], snapshot_seq: u64, ) -> Result<Option<Bytes>>` | Performs a read at explicit `snapshot_seq`. | `src/lsm/engine.rs` |
| `pub async fn get_tracked( &self, tx_id: contextra_types::TxId, key: &[u8], ) -> Result<Option<Bytes>>` | Performs a read for `tx_id` at current visible snapshot. | `src/lsm/engine.rs` |
| `pub fn health(&self) -> StorageHealth` | Returns the current storage health status. | `src/lsm/engine.rs` |
| `pub fn is_closed(&self) -> bool` | `true`, sobald `close()` begonnen hat. | `src/lsm/engine.rs` |
| `pub fn is_poisoned(&self) -> bool` | Prüft auf irreversibles WAL/Applier-Poison (`I-7`). | `src/lsm/engine.rs` |
| `pub fn is_read_only_degraded(&self) -> bool` | Prüft auf `ReadOnlyDegraded` nach ENOSPC (`I-8`). | `src/lsm/engine.rs` |
| `pub fn last_applied_seq(&self) -> u64` | Returns the highest CommitSeq applied to MemTable and published. | `src/lsm/engine.rs` |
| `pub async fn latest_fused_artifacts(&self) -> crate::manifest::FusedFlushArtifacts` | Liefert die zuletzt im Manifest festgeschriebenen V4-Flush-Artefakte (`D-69`). | `src/lsm/engine.rs` |
| `pub fn manifest_for_test(&self) -> Arc<crate::manifest::Manifest>` | — | `src/lsm/engine.rs` |
| `pub async fn maybe_compact_for_test(&self) -> Result<bool>` | — | `src/lsm/engine.rs` |
| `pub fn metrics_sink(&self) -> Arc<dyn contextra_ports::MetricsSink>` | Returns the currently configured [`contextra_ports::MetricsSink`]. | `src/lsm/engine.rs` |
| `pub fn next_seq_no_for_test(&self) -> u64` | — | `src/lsm/engine.rs` |
| `pub async fn open(config: LsmConfig) -> Result<Self>` | Opens or recovers an LSM storage instance with the given configuration. | `src/lsm/engine.rs` |
| `pub fn open_report(&self) -> &OpenReport` | Liefert den Öffnungs- und WAL-Recovery-Bericht (`D-81`, `D-96`). | `src/lsm/engine.rs` |
| `pub async fn open_with_applier( config: LsmConfig, applier: Arc<dyn CommitApplier>, ) -> Result<Self>` | Opens or recovers an LSM storage instance with an injected [`CommitApplier`] (`SPEC §6.9`). | `src/lsm/engine.rs` |
| `pub async fn open_with_merge_operator( config: LsmConfig, merge_operator: Arc<dyn MergeOperator>, ) -> Result<Self>` | Opens or recovers an LSM storage instance with a `MergeOperator`. | `src/lsm/engine.rs` |
| `pub fn pin_current(&self) -> SnapshotGuard` | Atomarer Snapshot-Pin unter `active.lock()` (`I-4`, Loom **L1**). | `src/lsm/engine.rs` |
| `pub fn pressure_receiver( &self, ) -> tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>` | Returns a watch receiver for monitoring system pressure levels. | `src/lsm/engine.rs` |
| `pub fn quarantine_has_blockers(&self) -> Result<bool>` | Prüft, ob in `quarantine/` oder `wal.quarantine/` noch Blocker-Dateien liegen (`D-91`). | `src/lsm/engine.rs` |
| `pub async fn register_erasure_collapse( &self, id: contextra_types::ErasureId, entries: Vec<(Vec<u8>, u64)>, ) -> std::result::Result<(), contextra_types::ErasureError>` | Registriert Version-Collapse-Einträge im Erasure-Kernel. | `src/lsm/engine.rs` |
| `pub fn request_flush(&self)` | Requests an asynchronous background flush. | `src/lsm/engine.rs` |
| `pub fn resolve_time_at(&self, unix_ms: u64) -> Option<CommitSeq>` | Übersetzt einen Unix-Millisekunden-Zeitstempel deterministisch in `CommitSeq` (`D-87`). | `src/lsm/engine.rs` |
| `pub async fn scan_bytes( &self, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: Option<usize>, ) -> Result<Vec<(bytes::Bytes, bytes::Bytes)>>` | Zero-copy range scan returning `(Bytes, Bytes)` slices. | `src/lsm/engine.rs` |
| `pub async fn scan_prefix_tracked( &self, tx_id: contextra_types::TxId, prefix: &[u8], ) -> Result<Vec<KvPair>>` | Performs a prefix scan at current visible snapshot. | `src/lsm/engine.rs` |
| `pub fn set_clock(&self, clock: Arc<dyn contextra_ports::Clock>)` | Sets the injected clock port. | `src/lsm/engine.rs` |
| `pub fn set_metrics_sink(&self, sink: Arc<dyn contextra_ports::MetricsSink>)` | Sets the [`contextra_ports::MetricsSink`]. | `src/lsm/engine.rs` |
| `pub fn shutdown(&self)` | Signals background compaction to stop. | `src/lsm/engine.rs` |
| `pub fn sstables_for_test( &self, ) -> Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>` | — | `src/lsm/engine.rs` |
| `pub async fn submit_commit(&self, req: CommitRequest) -> CommitOutcome` | Übergibt einen slot-losen [`CommitRequest`] direkt an den WAL-Writer-Aktor (`SPEC §6.9`, `D-89`). | `src/lsm/engine.rs` |
| `pub fn vfs(&self) -> &std::sync::Arc<dyn contextra_ports::Vfs>` | Returns the VFS used by the compaction engine. | `src/lsm/engine.rs` |
| `pub async fn wait_shutdown(&self)` | Waits for background tasks to finish. | `src/lsm/engine.rs` |
| `pub fn watch_visible_seq(&self) -> watch::Receiver<CommitSeq>` | Watch-Empfänger auf publizierte [`CommitSeq`]s (`SPEC §6.9` Schritt 4). | `src/lsm/engine.rs` |
| `pub fn with_clock(self, clock: Arc<dyn contextra_ports::Clock>) -> Self` | Configures the clock port fluently. | `src/lsm/engine.rs` |
| `pub fn with_metrics_sink(self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self` | Configures the [`contextra_ports::MetricsSink`] fluently. | `src/lsm/engine.rs` |
| `pub async fn force_flush(&self) -> Result<()>` | — | `src/lsm/flush.rs` |
| `pub async fn maybe_compact(&self) -> Result<bool>` | Evaluates whether compaction should run and performs it if needed. Uses the persistent CompactionEngine instance to maintain a stable count… | `src/lsm/flush.rs` |
| `pub fn enter(rank: u32) -> Held` | — | `src/lsm/lock_order.rs` |
| `pub fn enter(_rank: u32) -> Held` | — | `src/lsm/lock_order.rs` |
| `pub async fn lock(&self) -> Ranked<tokio::sync::MutexGuard<'_, T>>` | — | `src/lsm/lock_order.rs` |
| `pub async fn lock_owned(&self) -> Ranked<tokio::sync::OwnedMutexGuard<T>>` | — | `src/lsm/lock_order.rs` |
| `pub fn new(rank: u32, value: T) -> Self` | — | `src/lsm/lock_order.rs` |
| `pub fn new(rank: u32, value: T) -> Self` | — | `src/lsm/lock_order.rs` |
| `pub async fn operation<T>(fut: impl std::future::Future<Output = T>) -> T` | — | `src/lsm/lock_order.rs` |
| `pub async fn operation<T>(fut: impl std::future::Future<Output = T>) -> T` | — | `src/lsm/lock_order.rs` |
| `pub fn ranked<G>(rank: u32, acquire: impl FnOnce() -> G) -> Ranked<G>` | Erwirbt eine synchrone Sperre unter Rangprüfung; Zeuge und Guard leben gemeinsam. | `src/lsm/lock_order.rs` |
| `pub async fn read(&self) -> Ranked<tokio::sync::RwLockReadGuard<'_, T>>` | — | `src/lsm/lock_order.rs` |
| `pub fn try_lock(&self) -> Result<tokio::sync::MutexGuard<'_, T>, tokio::sync::TryLockError>` | Nicht blockierend, kann also nicht verklemmen: keine Rangprüfung. | `src/lsm/lock_order.rs` |
| `pub fn try_read( &self, ) -> Result<tokio::sync::RwLockReadGuard<'_, T>, tokio::sync::TryLockError>` | Nicht blockierend, kann also nicht verklemmen: keine Rangprüfung. | `src/lsm/lock_order.rs` |
| `pub async fn write(&self) -> Ranked<tokio::sync::RwLockWriteGuard<'_, T>>` | — | `src/lsm/lock_order.rs` |
| `pub async fn new(config: LsmConfig) -> Result<Self>` | — | `src/lsm/recovery.rs` |
| `pub async fn new_with_merge_operator( config: LsmConfig, merge_operator: Option<Arc<dyn MergeOperator>>, ) -> Result<Self>` | — | `src/lsm/recovery.rs` |
| `pub async fn new_with_recovery_policy( config: LsmConfig, recovery_policy: super::config::RecoveryPolicy, ) -> Result<Self>` | — | `src/lsm/recovery.rs` |
| `pub async fn open_with_recovery_policy( config: LsmConfig, recovery_policy: super::config::RecoveryPolicy, ) -> Result<Self>` | — | `src/lsm/recovery.rs` |
| `pub async fn point_lookup_metrics(&self, key: &[u8]) -> (usize, usize, usize, usize, bool)` | Evaluates detailed traversal metrics (evaluated_sstables, bloom_passes, range_passes, block_reads, found) for point lookups. | `src/lsm/scan.rs` |
| `pub fn derive_doc_id(key: &[u8]) -> DocId` | — | `src/lsm/validate.rs` |
| `pub fn derive_doc_id(key: &[u8]) -> DocId` | — | `src/lsm/validate.rs` |
| `pub fn validate_key(key: &[u8]) -> Result<()>` | — | `src/lsm/validate.rs` |
| `pub fn validate_value(value: &[u8]) -> Result<()>` | — | `src/lsm/validate.rs` |
| `pub async fn append(&self, entry: &ManifestEntry) -> Result<()>` | Appends a new entry to the manifest and performs flush + fsync. | `src/manifest/core.rs` |
| `pub async fn append_batch(&self, entries: &[ManifestEntry]) -> Result<()>` | Appends multiple entries to the manifest in a single atomic batch with flush + fsync. | `src/manifest/core.rs` |
| `pub fn extract_high_water_mark(entries: &[ManifestEntry]) -> Option<[u8` | Extracts the most recent WAL high-water-mark HMAC from a list of manifest entries. | `src/manifest/core.rs` |
| `pub fn is_poisoned(&self) -> bool` | Checks if the manifest handle has been poisoned by a preceding fsync failure (INV-FSYNC-1). | `src/manifest/core.rs` |
| `pub async fn load(path: &Path) -> Result<Vec<ManifestEntry>>` | Loads all valid manifest entries from `path`. If the file does not exist, returns an empty vector. Tail-truncation (an incomplete frame at… | `src/manifest/core.rs` |
| `pub async fn open(path: impl AsRef<Path>) -> Result<Self>` | Opens or creates an append-only Manifest file at `path`. | `src/manifest/core.rs` |
| `pub fn path(&self) -> &Path` | — | `src/manifest/core.rs` |
| `pub fn reconstruct_dead_sstables( entries: &[ManifestEntry], ) -> std::collections::BTreeSet<PathBuf>` | Reconstructs the set of SSTable file names (or path components) that are proven dead (explicitly removed via `Remove` or `Replace.removed`)… | `src/manifest/core.rs` |
| `pub fn reconstruct_valid_sstables(entries: &[ManifestEntry]) -> Vec<(PathBuf, u64)>` | Reconstructs the ordered list of currently valid SSTable file names (or path components) and their rank (shadowing order: smaller rank = ol… | `src/manifest/core.rs` |
| `pub fn from_bytes(data: &[u8]) -> Result<Self>` | Deserializes a manifest entry from a slice containing `[crc32: u32 LE] [payload...]`. | `src/manifest/entry.rs` |
| `pub fn to_bytes(&self) -> Result<Vec<u8>>` | Serializes the entry into binary format with a 4-byte total size prefix and a 4-byte CRC32. | `src/manifest/entry.rs` |
| `pub async fn maybe_rollover(&self, threshold_bytes: u64) -> Result<bool>` | Evaluates whether the MANIFEST file size exceeds `threshold_bytes` and performs an atomic rollover if needed. Rollover process: (a) Write t… | `src/manifest/rollover.rs` |
| `pub async fn rollover(&self) -> Result<()>` | Forces an atomic rollover from the state owned by this Manifest. Writes live entries into `MANIFEST.new.<pid>.<rand>`, flushes, fsyncs, ato… | `src/manifest/rollover.rs` |
| `pub fn get(&self, key: &[u8]) -> Option<(Bytes, u64)>` | Retrieves the latest value and sequence number by key. | `src/memtable.rs` |
| `pub fn get_at_seq(&self, key: &[u8], seq_no: u64, max_tx: u64) -> Option<(Bytes, u64, u64)>` | Retrieves a value, sequence number, and transaction ID by key at or below a specific sequence number and bounded by maximum transaction ID… | `src/memtable.rs` |
| `pub fn is_empty(&self) -> bool` | Returns true if the memtable is empty. WARNING: This reads all shards sequentially. The result is not an atomic snapshot, but this method i… | `src/memtable.rs` |
| `pub fn is_valid_range_bounds(start: Bound<&[u8]>, end: Bound<&[u8]>) -> bool` | Validates whether start and end key range bounds define a non-empty, valid interval (`start <= end`). | `src/memtable.rs` |
| `pub fn iter(&self) -> Vec<(Bytes, Bytes, u64, u64)>` | Iterates over all entries (all versions) in sorted key order. Returns (Key, Value, SeqNo, TxId). | `src/memtable.rs` |
| `pub fn iter_latest(&self) -> Vec<(Bytes, Bytes, u64, u64)>` | Iterates over only the latest version of each key in sorted key order. Returns (Key, Value, SeqNo, TxId). | `src/memtable.rs` |
| `pub fn new() -> Self` | Creates a new empty MemTable with `SHARD_COUNT` independent shards. | `src/memtable.rs` |
| `pub fn next_batch( &self, range: (Bound<&[u8]>, Bound<&[u8]>), cursor: &mut Option<Bytes>, batch_size: usize, ) -> Vec<(Bytes, Vec<MemTableVersion>)>` | Synchronous batch cursor for async callers (`R-5`). Returns up to `batch_size` keys of `range` in ascending order, each with all of its ver… | `src/memtable.rs` |
| `pub fn put(&self, key: Bytes, value: Bytes, seq_no: u64, tx_id: u64)` | Inserts a key-value pair with a sequence number and transaction ID. ## Concurrent Sequence Invariant Sequence numbers pre-allocated to conc… | `src/memtable.rs` |
| `pub fn retain<F>(&self, mut drop: F) -> (u64, u64) where F: FnMut(&[u8], u64, bool) -> bool,` | Entfernt alle Versionen, für die `drop(key, raw_seq, tombstone)` `true` liefert (§7.1). Gibt `(entfernte_versionen, freigegebene_bytes)` zu… | `src/memtable.rs` |
| `pub fn rollback(&self, tx_id: u64)` | Removes all entries associated with the specified transaction ID from the MemTable. | `src/memtable.rs` |
| `pub fn scan_prefix_into( &self, prefix: &[u8], seq_no: u64, max_tx: TxId, target: &mut BTreeMap<Bytes, (Bytes, u64)>, )` | Scans entries matching a key prefix into `target` according to MVCC visibility rules. Iterates over each shard's range starting at `prefix`… | `src/memtable.rs` |
| `pub fn scan_prefix_into_matching<F>( &self, prefix: &[u8], seq_no: u64, max_tx: TxId, target: &mut BTreeMap<Bytes, (Bytes, u64)>, predicate: F, ) where F: Fn(&[u8], u64, u64) -> bool,` | Scans entries matching a key prefix into `target` with an additional matching predicate. | `src/memtable.rs` |
| `pub fn scan_range_into( &self, start: Bound<&[u8]>, end: Bound<&[u8]>, seq_no: u64, max_tx: TxId, target: &mut BTreeMap<Bytes, (Bytes, u64)>, )` | Scans entries matching a key range into `target` according to MVCC visibility rules. Iterates over each shard's range defined by `(start, e… | `src/memtable.rs` |
| `pub fn scan_range_into_matching<F>( &self, start: Bound<&[u8]>, end: Bound<&[u8]>, seq_no: u64, max_tx: TxId, target: &mut BTreeMap<Bytes, (Bytes, u64)>, predicate: F, ) where F: Fn(&[u8], u64, u64) -> bool,` | Scans entries matching a key range into `target` with an additional matching predicate. | `src/memtable.rs` |
| `pub fn shard_entry_counts(&self) -> [usize` | Returns entry count for each shard (used for testing shard distribution). | `src/memtable.rs` |
| `pub fn shard_for(key: &[u8]) -> usize` | Deterministic shard selector: XXH3-64 (seed 0) over the whole key (`S-01`, `D-41`). Stable across processes and platforms. Zero-panic and z… | `src/memtable.rs` |
| `pub fn size(&self) -> usize` | Returns the approximate size in bytes. | `src/memtable.rs` |
| `pub fn tx_range(&self) -> (u64, u64)` | Returns the transaction ID range covered by this MemTable. | `src/memtable.rs` |
| `pub fn can_reuse_slot( existing_record_bytes: &[u8], new_record: &ChunkRecord, stored_fingerprint: &[u8], new_fingerprint: &[u8], has_vector: bool, ) -> Result<bool>` | Entscheidet nach `D-88` Nr. 1, ob ein bestehender Slot byte-gleich wiederverwendet werden darf. | `src/record.rs` |
| `pub fn catalog_key(tenant: TenantId, name: &str) -> Bytes` | Katalogschlüssel im Store für `(TenantId, CollectionName) -> CatalogColId`. | `src/record.rs` |
| `pub fn classify_upsert( &self, content_hash: [u8; 32], embedding_fingerprint: &[u8], source: &ManifestSource, acl_labels: &BTreeSet<String>, ) -> UpsertPlan` | Klassifiziert ein `upsert` gegen das bestehende Manifest (`D-88` Nr. 5). | `src/record.rs` |
| `pub fn decode(raw: u16) -> Result<Self>` | — | `src/record.rs` |
| `pub fn decode(data: &[u8]) -> Result<Self>` | Dekodiert einen kanonischen Chunk-Datensatz strikt und fail-closed. | `src/record.rs` |
| `pub fn decode(data: &[u8]) -> Result<Self>` | Dekodiert ein binäres Dokument-Manifest fail-closed. | `src/record.rs` |
| `pub fn decode_catalog_key(key: &[u8]) -> Option<(TenantId, contextra_types::CollectionName)>` | — | `src/record.rs` |
| `pub fn decode_manifest_key(key: &[u8]) -> Option<(TenantId, CatalogColId, DocKey)>` | Dekodiert einen physischen Manifestschlüssel `t:{tenant}:c:{col_id}:dm:{doc_key}`. | `src/record.rs` |
| `pub fn decode_record_key(key: &[u8]) -> Option<(TenantId, CatalogColId, GenerationId, ChunkSlot)>` | Dekodiert einen physischen Datensatzschlüssel `t:{tenant}:c:{col_id}:g:{gen}:r:{slot_be32}`. | `src/record.rs` |
| `pub fn encode(&self) -> Result<Vec<u8>>` | Kanonische binäre Kodierung (`version | flags | chunk_index | doc_key | section_id | sorted metadata | text`). | `src/record.rs` |
| `pub fn encode(&self) -> Result<Vec<u8>>` | Kanonische binäre Kodierung eines Dokument-Manifests (`D-49`, `D-88`). | `src/record.rs` |
| `pub fn manifest_key(tenant: TenantId, col_id: CatalogColId, doc_key: &DocKey) -> Bytes` | Baut den physischen Manifestschlüssel `t:{tenant}:c:{col_id}:dm:{doc_key}` (`I-15`). | `src/record.rs` |
| `pub fn manifest_prefix(tenant: TenantId, col_id: CatalogColId) -> Vec<u8>` | Präfix aller Dokument-Manifeste einer Collection: `t:{tenant}:c:{col_id}:dm:`. | `src/record.rs` |
| `pub fn record_key( tenant: TenantId, col_id: CatalogColId, gen: GenerationId, slot: ChunkSlot, ) -> Bytes` | Baut den physischen Datensatzschlüssel `t:{tenant}:c:{col_id}:g:{gen}:r:{slot_be32}` (`I-15`). | `src/record.rs` |
| `pub fn record_prefix(tenant: TenantId, col_id: CatalogColId, gen: GenerationId) -> Vec<u8>` | Präfix aller Chunk-Datensätze einer Collection-Generation: `t:{tenant}:c:{col_id}:g:{gen}:r:`. | `src/record.rs` |
| `pub fn wal_op_key(op: &contextra_ports::WalOp) -> Option<Bytes>` | Physischer Schlüssel, den eine WAL-Operation schreibt oder (bei `Retire`) betrifft; `PutVector` hat keinen eigenen Schlüssel. | `src/record.rs` |
| `pub fn decode_text_segment(data: &[u8]) -> Result<DecodedTextSegment>` | Dekodiert eine Text-Segment-Teildatei. | `src/segments.rs` |
| `pub fn decode_vector_segment(data: &[u8]) -> Result<DecodedVectorSegment>` | Dekodiert eine Vektor-Segment-Teildatei. | `src/segments.rs` |
| `pub fn encode_text_segment_parts( tenant: TenantId, col: CatalogColId, gen: GenerationId, doc_lengths: &[(ChunkSlot, u32)], postings: &[(String, Vec<(ChunkSlot, u32)>)], gated_slots: &BTreeSet<ChunkSlot>, max_part_bytes: usize, ) -> Result<Vec<Vec<u8>>>` | Kodiert Text-Postings und Längen einer Collection in Teildateien `<= max_part_bytes`, unter Auslassung G1-gesperrter Slots (`D-98`, `D-99`). | `src/segments.rs` |
| `pub fn encode_vector_segment_parts( tenant: TenantId, col: CatalogColId, gen: GenerationId, vectors: &[(ChunkSlot, u32, Vec<f32>)], gated_slots: &BTreeSet<ChunkSlot>, max_part_bytes: usize, ) -> Result<Vec<Vec<u8>>>` | Kodiert Vektor-Einträge einer Collection in Teildateien `<= max_part_bytes`, unter Auslassung G1-gesperrter Slots (`D-98`, `D-99`). | `src/segments.rs` |
| `pub fn contains(&self, file_id: u64, offset: u64) -> bool` | — | `src/sstable/block_cache.rs` |
| `pub fn create_block_cache(capacity_mb: usize) -> Arc<BlockCache>` | Creates a new block cache instance with default shard count. Capacity is in MB (assuming 4KB blocks). | `src/sstable/block_cache.rs` |
| `pub fn create_block_cache_with_shards(capacity_mb: usize, num_shards: usize) -> Arc<BlockCache>` | Creates a new block cache instance with configurable shard count. Capacity is in MB. | `src/sstable/block_cache.rs` |
| `pub fn current_bytes(&self) -> usize` | Returns current memory usage in bytes across all shards. | `src/sstable/block_cache.rs` |
| `pub fn evict_file(&self, file_id: u64)` | Evicts all cached blocks belonging to `file_id` across all shards. | `src/sstable/block_cache.rs` |
| `pub fn get(&self, file_id: u64, offset: u64) -> Option<Bytes>` | — | `src/sstable/block_cache.rs` |
| `pub fn hits(&self) -> u64` | Returns the total number of cache hits recorded. | `src/sstable/block_cache.rs` |
| `pub fn insert(&self, file_id: u64, offset: u64, data: Bytes)` | — | `src/sstable/block_cache.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/sstable/block_cache.rs` |
| `pub fn len(&self) -> usize` | — | `src/sstable/block_cache.rs` |
| `pub fn misses(&self) -> u64` | Returns the total number of cache misses recorded. | `src/sstable/block_cache.rs` |
| `pub fn new(capacity_per_shard: usize) -> Self` | — | `src/sstable/block_cache.rs` |
| `pub fn new_with_shards(capacity_per_shard: usize, num_shards: usize) -> Self` | — | `src/sstable/block_cache.rs` |
| `pub fn shard_idx(&self, file_id: u64, offset: u64) -> usize` | — | `src/sstable/block_cache.rs` |
| `pub fn binary_search_entry_in_block( block_data: &[u8], offsets_start: usize, num_offsets: usize, key: &[u8], is_v3: bool, ) -> Result<Option<(usize, usize)>>` | — | `src/sstable/block_search.rs` |
| `pub fn binary_search_first_index_in_block( block_data: &[u8], offsets_start: usize, num_offsets: usize, key: &[u8], is_v3: bool, ) -> Result<Option<usize>>` | — | `src/sstable/block_search.rs` |
| `pub fn binary_search_index_in_block( block_data: &[u8], offsets_start: usize, num_offsets: usize, key: &[u8], is_v3: bool, ) -> Result<std::result::Result<usize, usize>>` | — | `src/sstable/block_search.rs` |
| `pub fn block_binary_search( block_data: &[u8], offsets_start: usize, num_offsets: usize, key: &[u8], is_v3: bool, ) -> Result<Option<usize>>` | — | `src/sstable/block_search.rs` |
| `pub fn get_entry_at_index( block_data: &[u8], offsets_start: usize, idx: usize, is_v3: bool, ) -> Result<(usize, usize)>` | Entry offset accessor supporting both 16-bit (legacy v0..v2) and 32-bit (v3+) block formats. | `src/sstable/block_search.rs` |
| `pub fn get_entry_key_at_index( block_data: &[u8], offsets_start: usize, idx: usize, is_v3: bool, ) -> Result<&[u8]>` | — | `src/sstable/block_search.rs` |
| `pub fn from_bytes(data: &[u8]) -> Result<Self>` | — | `src/sstable/bloom.rs` |
| `pub fn from_id(id: u8) -> Result<Self>` | Hash-Wahl einer Footer-Kennung; unbekannte Werte sind ein Formatfehler. | `src/sstable/bloom.rs` |
| `pub fn hash(&self) -> BloomHash` | Hash-Funktion dieses Filters. | `src/sstable/bloom.rs` |
| `pub fn id(self) -> u8` | Persistente Kennung im Footer. | `src/sstable/bloom.rs` |
| `pub fn insert(&mut self, key: &[u8])` | Inserts a key into the filter. | `src/sstable/bloom.rs` |
| `pub fn may_contain(&self, key: &[u8]) -> bool` | Checks if a key might be in the filter. | `src/sstable/bloom.rs` |
| `pub fn new(expected_elements: usize, fpr: f64) -> Self` | Creates a new Bloom filter for the expected number of elements and target false positive rate (fpr). ## FPR Trade-off - `fpr = 0.01` (1%) u… | `src/sstable/bloom.rs` |
| `pub fn pair(self, key: &[u8]) -> (u64, u64)` | Zwei unabhängige 64-Bit-Hashes für Double Hashing; `h2` ist ungerade (verhindert Zyklen). | `src/sstable/bloom.rs` |
| `pub fn to_bytes(&self) -> Vec<u8>` | — | `src/sstable/bloom.rs` |
| `pub fn with_hash(mut self, hash: BloomHash) -> Self` | Wählt die Hash-Funktion (nur vor dem ersten `insert` sinnvoll bzw. passend zur Datei). | `src/sstable/bloom.rs` |
| `pub fn add(&mut self, key: &[u8], value: &[u8], seq_no: u64, tx_id: u64) -> bool` | — | `src/sstable/builder.rs` |
| `pub async fn add(&mut self, key: &[u8], value: &[u8], seq_no: u64, tx_id: u64) -> Result<()>` | Adds a key-value pair to the SSTable being built. | `src/sstable/builder.rs` |
| `pub fn build(mut self) -> Bytes` | Finalizes the block and returns the bytes. | `src/sstable/builder.rs` |
| `pub async fn create(path: impl AsRef<Path>) -> Result<Self>` | Creates a new SstableBuilder that writes to the given file path. | `src/sstable/builder.rs` |
| `pub async fn create_with_key_manager( path: impl AsRef<Path>, key_manager: Option<Arc<KeyManager>>, ) -> Result<Self>` | — | `src/sstable/builder.rs` |
| `pub async fn create_with_vfs( path: impl AsRef<Path>, key_manager: Option<Arc<KeyManager>>, vfs: Arc<dyn Vfs>, ) -> Result<Self>` | — | `src/sstable/builder.rs` |
| `pub fn current_size(&self) -> usize` | — | `src/sstable/builder.rs` |
| `pub async fn finish(mut self) -> Result<SstableMetadata>` | Finalizes the SSTable and returns metadata. | `src/sstable/builder.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/sstable/builder.rs` |
| `pub fn new(block_size: usize) -> Self` | — | `src/sstable/builder.rs` |
| `pub fn new_with_version(block_size: usize, format_version: u16) -> Self` | — | `src/sstable/builder.rs` |
| `pub fn set_format_version(&mut self, version: u16)` | Explicitly configures the SSTable format version to write (default: 5). Nur vor dem ersten [`Self::add`] wirksam: ein späterer Wechsel würd… | `src/sstable/builder.rs` |
| `pub fn with_max_seq_override(mut self, max_seq: u64) -> Self` | Überschreibt `max_seq` im Trailer (Positionstreue bei Erase-Compaction, §7.3.4). | `src/sstable/builder.rs` |
| `pub fn with_max_tx_override(mut self, max_tx: u64) -> Self` | Überschreibt `max_tx_id` im Trailer (Positionstreue bei Erase-Compaction, §7.3.4). | `src/sstable/builder.rs` |
| `pub fn file_id(&self) -> u64` | Returns the internal cache file identifier for this SSTable. | `src/sstable/reader.rs` |
| `pub fn file_path(&self) -> &Path` | — | `src/sstable/reader.rs` |
| `pub fn first_key(&self) -> &Bytes` | — | `src/sstable/reader.rs` |
| `pub async fn get(&self, key: &[u8]) -> Result<Option<(Bytes, u64, u64)>>` | Retrieves a value from the SSTable by key. | `src/sstable/reader.rs` |
| `pub async fn get_at( &self, key: &[u8], max_seq: u64, max_tx: u64, ) -> Result<Option<(Bytes, u64, u64)>>` | Retrieves a value, sequence number, and transaction ID from the SSTable by key bounded by maximum sequence number (`max_seq`) and maximum t… | `src/sstable/reader.rs` |
| `pub fn is_memory_mapped(&self) -> bool` | `true`, wenn die Datei gemappt ist (Zero-Copy-Lesepfad). | `src/sstable/reader.rs` |
| `pub async fn iter(&self) -> Result<Vec<(Bytes, Bytes, u64)>>` | Iterates over all entries in sorted key order (allocates memory for all entries). | `src/sstable/reader.rs` |
| `pub fn last_key(&self) -> &Bytes` | — | `src/sstable/reader.rs` |
| `pub async fn lookup_metrics(&self, key: &[u8]) -> (bool, bool, bool, bool)` | Metrics result for point lookup instrumentation. | `src/sstable/reader.rs` |
| `pub fn max_tx_id(&self) -> u64` | — | `src/sstable/reader.rs` |
| `pub fn metadata(&self) -> &SstableMetadata` | — | `src/sstable/reader.rs` |
| `pub fn min_tx_id(&self) -> u64` | — | `src/sstable/reader.rs` |
| `pub async fn open(path: impl AsRef<Path>, block_cache: Arc<BlockCache>) -> Result<Self>` | Opens an existing SSTable file for reading. | `src/sstable/reader.rs` |
| `pub async fn open_with_key_manager( path: impl AsRef<Path>, block_cache: Arc<BlockCache>, key_manager: Option<Arc<KeyManager>>, ) -> Result<Self>` | — | `src/sstable/reader.rs` |
| `pub async fn open_with_vfs( path: impl AsRef<Path>, block_cache: Arc<BlockCache>, key_manager: Option<Arc<KeyManager>>, vfs: Arc<dyn Vfs>, ) -> Result<Self>` | — | `src/sstable/reader.rs` |
| `pub fn parse_block_trailer( block_data: &[u8], format_version: u16, ) -> Result<(usize, usize, &[u8])>` | Helper function to parse block trailer across format versions v0..v4. Returns `(num_offsets, offsets_start, bloom_bytes)`. | `src/sstable/reader.rs` |
| `pub async fn stream(self: &Arc<Self>) -> Result<SstableStream>` | — | `src/sstable/reader.rs` |
| `pub async fn scan_prefix(&self, prefix: &[u8]) -> Result<Vec<(Bytes, Bytes, u64, u64)>>` | Scans the SSTable for keys starting with the given prefix. | `src/sstable/reader_ext.rs` |
| `pub async fn scan_range( &self, start: Bound<&[u8]>, end: Bound<&[u8]>, ) -> Result<Vec<(Bytes, Bytes, u64, u64)>>` | Scans all entries within a key range using block-index seek and upper-bound pruning (`WP-R1`). | `src/sstable/reader_ext.rs` |
| `pub async fn next(&mut self) -> Result<Option<(Bytes, Bytes, u64, u64)>>` | — | `src/sstable/stream.rs` |
| `pub async fn next_entry(&mut self) -> Result<Option<(Bytes, Bytes, u64, u64)>>` | Optimized for compaction: avoids copying if possible. | `src/sstable/stream.rs` |
| `pub fn compute_pressure( &self, wal_depth: usize, scheduler_queue_depth: f32, blocking_util: f32, embedding_queue: usize, max_permits: usize, ) -> SystemPressure` | — | `src/system_pressure.rs` |
| `pub fn new(sampling_interval: Duration) -> Self` | — | `src/system_pressure.rs` |
| `pub fn new_with_clock( sampling_interval: Duration, clock: Arc<dyn contextra_ports::Clock>, ) -> Self` | — | `src/system_pressure.rs` |
| `pub async fn run( self, cancellation: CancellationToken, wal_queue_depth_fn: impl Fn() -> usize + Send + 'static, embedding_permits_fn: impl Fn() -> usize + Send + 'static, max_embedding_permits: usize, )` | — | `src/system_pressure.rs` |
| `pub async fn run_with_metrics_sink( self, cancellation: CancellationToken, wal_queue_depth_fn: impl Fn() -> usize + Send + 'static, embedding_permits_fn: impl Fn() -> usize + Send + 'static, max_embedding_permits: usize, metrics_sink: Option<Arc<parking_lot::…` | — | `src/system_pressure.rs` |
| `pub fn with_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self` | — | `src/system_pressure.rs` |
| `pub fn decode_chunk_key(key: &[u8]) -> Option<(TenantId, CollectionId, DocId)>` | — | `src/tenant_codec.rs` |
| `pub fn decode_tenant_id(key: &[u8]) -> Option<TenantId>` | — | `src/tenant_codec.rs` |
| `pub fn encode_chunk_key(&self, collection: &CollectionId, doc_id: DocId) -> Vec<u8>` | Encodes a document chunk key: `t:{tenant}:{collection}:chunk:{doc}`. | `src/tenant_codec.rs` |
| `pub fn new(tenant_id: TenantId) -> Self` | Creates a new `TenantKeyCodec` for the given `TenantId`. | `src/tenant_codec.rs` |
| `pub fn new(inner: S, tenant_id: TenantId) -> Self` | Creates a new `TenantScopedStorage` wrapping an underlying `StorageEngine` or shared pointer. | `src/tenant_codec.rs` |
| `pub fn scan_prefix(&self) -> &[u8]` | Globales Scan-Präfix für diesen Tenant (alle Collections): `t:{tenant}:` Cached — keine Allokation im Hot-Path. | `src/tenant_codec.rs` |
| `pub fn tenant_id(&self) -> TenantId` | Returns the immutable `TenantId` bound to this storage wrapper. | `src/tenant_codec.rs` |
| `pub fn decode_raw(data: &[u8]) -> Result<Vec<(u64, u64)>>` | Liefert die rohen `(ts, seq_u64)`-Paare beim Dekodieren für Manifest/WAL-Rekonstruktion. | `src/time_index.rs` |
| `pub fn encode(&self) -> Result<Vec<u8>>` | Kanonische binäre Kodierung für Flush-Persistenz (`ver=1 | count:u32le | (ts:u64le, seq:u64le)*`). | `src/time_index.rs` |
| `pub fn entries(&self) -> &[(u64, CommitSeq)]` | Liefert die Einträge als Slice für Manifest-/Flush-Persistenz. | `src/time_index.rs` |
| `pub fn from_decoded(entries: Vec<(u64, CommitSeq)>) -> Result<Self>` | Rekonstruiert einen `TimeIndex` aus bereits durch WAL/Manifest dekodierten Einträgen. | `src/time_index.rs` |
| `pub fn is_empty(&self) -> bool` | Prüft auf Leere. | `src/time_index.rs` |
| `pub fn len(&self) -> usize` | Anzahl der Einträge. | `src/time_index.rs` |
| `pub fn new() -> Self` | Erzeugt einen leeren `TimeIndex`. | `src/time_index.rs` |
| `pub fn prune_before(&mut self, min_seq: CommitSeq)` | Entfernt alte Einträge strikt vor `min_seq` (`gc_horizon`). | `src/time_index.rs` |
| `pub fn record(&mut self, commit_unix_ms: u64, seq: CommitSeq) -> Result<()>` | Hängt ein `(commit_unix_ms, seq)`-Paar an. Prüft Monotonie (`I-WAL-1`, `D-87`). | `src/time_index.rs` |
| `pub fn resolve_at_or_before(&self, query_unix_ms: u64) -> Option<CommitSeq>` | Liefert die höchste `CommitSeq` mit `commit_unix_ms <= query_unix_ms` (`O(log N)`, `T-15`). | `src/time_index.rs` |
| `pub fn with_capacity(cap: usize) -> Self` | Erzeugt einen `TimeIndex` mit voralloziierter Kapazität. | `src/time_index.rs` |
| `pub fn begin(&self, tx: TxId)` | Registriert eine neue Transaktion mit der aktuellen Uhrzeit. | `src/txn/buffer.rs` |
| `pub fn begin_at(&self, tx: TxId, at_nanos: u64)` | Registriert eine neue Transaktion im Puffer zu einem bestimmten Nanosekunden-Zeitstempel. ### Ablauf: 1. Shard-Index für `tx` per Hash bere… | `src/txn/buffer.rs` |
| `pub fn clock(&self) -> &StdArc<dyn Clock>` | Liefert eine Referenz auf den aktiven [`Clock`]-Port. | `src/txn/buffer.rs` |
| `pub fn discard(&self, tx: TxId)` | Verwirft alle gepufferten Operationen einer Transaktion (Rollback). | `src/txn/buffer.rs` |
| `pub fn discard_kv(&self, tx: TxId)` | Verwirft alle KV-Operationen einer Transaktion und bereinigt das Key-Staging. | `src/txn/buffer.rs` |
| `pub fn doc_id(&self) -> DocId` | Liefert die Kennung des Dokuments (`DocId`), das von dieser Operation betroffen ist. | `src/txn/buffer.rs` |
| `pub fn drain(&self, tx: TxId) -> Vec<IndexOp<T>>` | Entnimmt alle gepufferten Operationen der Transaktion `tx` für den anschließenden Commit und gibt den reservierten Speicherplatz frei. | `src/txn/buffer.rs` |
| `pub fn drain_kv(&self, tx: TxId) -> Vec<IndexOp<T>>` | Entnimmt alle gepufferten KV-Operationen einer Transaktion und bereinigt das Key-Staging. | `src/txn/buffer.rs` |
| `pub fn drain_kv_keep_tracked(&self, tx: TxId) -> Vec<IndexOp<T>>` | Entnimmt alle gepufferten KV-Operationen einer Transaktion, behält das Key-Staging jedoch bis zum Aufruf von [`Self::finish_commit_kv`] bei… | `src/txn/buffer.rs` |
| `pub fn estimated_bytes(&self) -> usize` | Schätzt den gesamten Speicherbedarf der Operation in Bytes (Overhead + Nutzdaten). | `src/txn/buffer.rs` |
| `pub fn finish_commit_kv(&self, tx: TxId, ops: &[IndexOp<T>])` | Bereinigt das Key-Staging nach Abschluss von `pipeline.submit` (`commit_internal`). | `src/txn/buffer.rs` |
| `pub fn get_ops(&self, tx: TxId) -> Option<Vec<IndexOp<T>>>` | Liefert eine Kopie der gepufferten Operationen einer Transaktion. | `src/txn/buffer.rs` |
| `pub fn has_tx(&self, tx: TxId) -> bool` | Prüft, ob die gegebene Transaktion im Puffer registriert ist. | `src/txn/buffer.rs` |
| `pub fn is_empty(&self) -> bool` | Gibt `true` zurück, wenn in keinem einzigen Shard gepufferte Transaktionen liegen. | `src/txn/buffer.rs` |
| `pub fn is_key_staged_for_tx(&self, tx_id: TxId, key: &[u8]) -> bool` | Prüft, ob ein Schlüssel `key` innerhalb der Transaktion `tx_id` als Einfügung vorgemerkt ist. | `src/txn/buffer.rs` |
| `pub fn len(&self) -> usize` | Liefert die Gesamtzahl aller aktuell gepufferten Transaktionen über alle Shards. | `src/txn/buffer.rs` |
| `pub fn new() -> Self` | Erstellt einen neuen Puffer mit 64 Shards, 30 Sekunden Timeout und Systemuhr. | `src/txn/buffer.rs` |
| `pub fn new_with_clock_and_config( clock: StdArc<dyn Clock>, shard_count: usize, config: TxBufferConfig, ) -> Self` | Erstellt einen Puffer mit benutzerdefinierter [`Clock`], Shard-Anzahl und Konfiguration. | `src/txn/buffer.rs` |
| `pub fn new_with_config_ext( shard_count: usize, _tx_timeout: Duration, config: TxBufferConfig, ) -> Self` | Erstellt einen neuen Puffer mit expliziter Konfiguration ([`TxBufferConfig`]). | `src/txn/buffer.rs` |
| `pub fn new_with_time_fn_and_config<F>( time_fn: F, shard_count: usize, config: TxBufferConfig, ) -> Self where F: Fn() -> u64 + Send + Sync + 'static,` | Erstellt einen Puffer mit einer Zeitstempel-Closure (State-Passing per `Fn() -> u64`), Shard-Anzahl und Konfiguration. | `src/txn/buffer.rs` |
| `pub fn reap_orphans(&self) -> Vec<TxId>` | Räumt verwaiste Transaktionen unter Verwendung der aktuellen Uhrzeit ab. | `src/txn/buffer.rs` |
| `pub fn reap_orphans_at(&self, now_nanos: u64) -> Vec<TxId>` | Räumt abgelaufene (verwaiste) Transaktionen bezüglich `now_nanos` über alle Shards ab. | `src/txn/buffer.rs` |
| `pub fn reap_orphans_bounded(&self, max: usize) -> Vec<TxId>` | Räumt bis zu `max` verwaiste Transaktionen bezogen auf die aktuelle Uhrzeit ab. | `src/txn/buffer.rs` |
| `pub fn reap_orphans_bounded_at(&self, max: usize, now_nanos: u64) -> Vec<TxId>` | Räumt maximal `max` verwaiste Transaktionen ab, um Latenzspitzen zu vermeiden. ### Ablauf: 1. Iteriere aufsteigend über die Shards (0 bis $… | `src/txn/buffer.rs` |
| `pub fn reap_orphans_kv(&self) -> Vec<TxId>` | Wie [`TxBuffer::reap_orphans`], räumt zusätzlich das Key-Staging auf. | `src/txn/buffer.rs` |
| `pub fn reap_orphans_kv_at(&self, now_nanos: u64) -> Vec<TxId>` | Wie [`TxBuffer::reap_orphans_at`], räumt zusätzlich das Key-Staging auf. | `src/txn/buffer.rs` |
| `pub fn reap_orphans_kv_bounded_at(&self, max: usize, now_nanos: u64) -> Vec<TxId>` | Begrenzte Variante. Zweiphasig (INV-LOCK-ORDER-1): erst werden die Shard-Locks freigegeben, dann `key_shards` bereinigt. | `src/txn/buffer.rs` |
| `pub fn stage(&self, tx: TxId, op: IndexOp<T>) -> Result<()> where T: StagedOpSize,` | Puffert eine Indexoperation für die Transaktion `tx` unter Prüfung aller Speichergrenzen. | `src/txn/buffer.rs` |
| `pub fn stage_bounded(&self, tx: TxId, op: IndexOp<T>) -> Result<()> where T: StagedOpSize,` | Puffert eine Operation und erzwingt Obergrenzen für Operationsanzahl und Byte-Budgets. ### Ablauf: 1. Berechne geschätzten Speicherbedarf d… | `src/txn/buffer.rs` |
| `pub fn stage_kv(&self, tx: TxId, op: IndexOp<T>) -> Result<()>` | Puffert eine Schlüssel-Wert-Operation und aktualisiert die Key-Staging-Map. Zuerst prüft [`TxBuffer::stage`] Budget und Limits; erst bei Er… | `src/txn/buffer.rs` |
| `pub fn stage_many(&self, tx: TxId, ops: impl IntoIterator<Item = IndexOp<T>>) -> Result<()> where T: StagedOpSize,` | Puffert mehrere Operationen stapelweise mit einer einzigen Sperrung des Shards. | `src/txn/buffer.rs` |
| `pub fn staged_bytes(&self) -> usize` | Liefert den aktuell global über alle Transaktionen verbrauchten Staging-Speicher in Bytes. | `src/txn/buffer.rs` |
| `pub fn staged_status(&self, key: &[u8]) -> Option<bool>` | Ermittelt atomar den Staging-Status eines Schlüssels über alle uncommitted Transaktionen. Liefert `Some(true)` bei Einfügung, `Some(false)`… | `src/txn/buffer.rs` |
| `pub fn try_claim_insert(&self, tx: TxId, key: Bytes) -> bool` | Reserviert atomar einen Insert-Claim für `key` zugunsten von `tx`, sofern noch kein konkurrierender Insert vorgemerkt ist. | `src/txn/buffer.rs` |
| `pub fn tx_timeout(&self) -> Duration` | Liefert die konfigurierte Transaktions-Timeout-Dauer. | `src/txn/buffer.rs` |
| `pub fn unclaim_insert(&self, tx: TxId, key: &[u8])` | Gibt einen zuvor reservierten Insert-Claim wieder frei. | `src/txn/buffer.rs` |
| `pub fn validate_pending_ops(&self, tx: TxId) -> Result<()>` | Prüft, ob für eine registrierte Transaktion tatsächlich anhängige Operationen existieren. | `src/txn/buffer.rs` |
| `pub fn with_clock(mut self, clock: StdArc<dyn Clock>) -> Self` | Bindet eine benutzerdefinierte [`Clock`]-Instanz an diesen Puffer an. | `src/txn/buffer.rs` |
| `pub fn with_time_fn<F>(self, time_fn: F) -> Self where F: Fn() -> u64 + Send + Sync + 'static,` | Bindet eine Zeitstempel-Closure (State-Passing per `Fn() -> u64`) an diesen Puffer an. | `src/txn/buffer.rs` |
| `pub fn blockers_up_to(&self, up_to: u64, limit: usize) -> Vec<Blocker>` | Liefert alle aktiven Registrierungen mit `seq <= up_to`, aufsteigend nach Sequenz. Höchstens `limit` Einträge. Dient der Gate-Ende-Prüfung… | `src/txn/pins.rs` |
| `pub fn check_valid(&self) -> Result<()>` | Prüft, ob der Snapshot noch gültig ist; liefert `SnapshotExpired { seq }`, falls widerrufen (`D-103`). | `src/txn/pins.rs` |
| `pub fn clock(&self) -> &StdArc<dyn Clock>` | Liefert eine Referenz auf den aktiven Zeitport ([`Clock`]). | `src/txn/pins.rs` |
| `pub fn config(&self) -> SnapshotRegistryConfig` | Liefert die aktuelle Konfiguration der Registry. | `src/txn/pins.rs` |
| `pub fn gc_horizon(&self, visible: &AtomicU64) -> u64` | Berechnet `min(visible, active.min())` unter derselben `active`-Sperre wie [`Self::pin_current`] (`I-4`, `D-79`, Loom **L1**). | `src/txn/pins.rs` |
| `pub fn is_revoked(&self) -> bool` | Prüft, ob dieser Snapshot durch [`SnapshotRegistry::revoke_covering`] oder [`SnapshotRegistry::reap_expired`] widerrufen wurde (`Acquire`-L… | `src/txn/pins.rs` |
| `pub fn longest_active_pin(&self) -> Option<(u64, Duration)>` | Findet den am längsten aktiven Snapshot bezogen auf die aktuelle Systemuhr. | `src/txn/pins.rs` |
| `pub fn longest_active_pin_at(&self, now_nanos: u64) -> Option<(u64, Duration)>` | Findet den am längsten aktiven Snapshot bezüglich des Nanosekunden-Zeitstempels `now_nanos`. Liefert `Some((seq_no, duration))` oder `None`… | `src/txn/pins.rs` |
| `pub fn min_active_seqno(&self) -> u64` | Liefert die kleinste Sequenznummer aller derzeit aktiven Snapshots (`u64::MAX`, falls keine aktiv). | `src/txn/pins.rs` |
| `pub fn min_for_compaction(&self, current_seq: u64) -> u64` | Berechnet die minimale Sequenznummer für die Kompaktierung (GC-Grenze) ohne Sentinel. | `src/txn/pins.rs` |
| `pub fn min_read_snapshot(&self) -> Option<u64>` | Liefert die kleinste Snapshot-Sequenznummer als `Option<u64>` (ohne Sentinel). | `src/txn/pins.rs` |
| `pub fn new() -> Self` | Erstellt eine neue, leere Snapshot-Registry mit Systemuhr und Standardkonfiguration. | `src/txn/pins.rs` |
| `pub fn oldest_active_snapshot(&self) -> Option<u64>` | Liefert die Untergrenze für Garbage Collection (älteste aktive Snapshot-Sequenz). Entspricht dem Vertrag für Store-Kompaktierung und ist äq… | `src/txn/pins.rs` |
| `pub fn pin(&self, seq_no: u64)` | Dauerhaftes Pinnen einer Sequenznummer (z. B. für SAOS Checkpoints oder Backups), ohne einen RAII-Guard zu halten. Muss manuell über [`Snap… | `src/txn/pins.rs` |
| `pub fn pin_at(&self, seq_no: u64, at_nanos: u64)` | Pinnt eine Sequenznummer zu einem expliziten Zeitstempel. | `src/txn/pins.rs` |
| `pub fn pin_current(&self, visible: &AtomicU64) -> SnapshotGuard` | Pinnt die aktuell sichtbare Sequenz atomar zur `active`-Sperre (`I-4`, `D-79`, Loom **L1**). Lädt `visible.load(Ordering::Acquire)` **inner… | `src/txn/pins.rs` |
| `pub fn pin_for_tenant(&self, tenant: TenantId, seq_no: u64)` | Pinnt eine Sequenznummer für einen Mandanten bezogen auf die aktuelle Systemuhr. | `src/txn/pins.rs` |
| `pub fn pin_for_tenant_at(&self, tenant: TenantId, seq_no: u64, at_nanos: u64)` | Pinnt eine Sequenznummer für einen Mandanten zu einem expliziten Zeitstempel. | `src/txn/pins.rs` |
| `pub fn reap_expired(&self, policy: ReapPolicy, now_nanos: u64) -> Vec<Reaped>` | Widerruft alle Registrierungen älter als die Frist aus `policy` (`D-103`) und liefert die widerrufenen Einträge zurück. | `src/txn/pins.rs` |
| `pub fn reap_expired_now(&self) -> Vec<Reaped>` | Bereinigt überalterte Registrierungen gemäß [`ReapPolicy`] bezogen auf `now_nanos`. - `Pin`-Registrierungen älter als `policy.max_pin_age`… | `src/txn/pins.rs` |
| `pub fn reap_expired_pins(&self, max_pin_duration: Duration) -> Vec<u64>` | Bereinigt alle überalterten Snapshot-Pins und Guards bezogen auf die aktuelle Uhrzeit (ohne Bericht, nur Tests; neue Aufrufer nutzen [`Snap… | `src/txn/pins.rs` |
| `pub fn reap_expired_pins_at(&self, max_pin_duration: Duration, now_nanos: u64) -> Vec<u64>` | Bereinigt und entfernt alle aktiven Snapshot-Pins und Guards, die älter als `max_pin_duration` sind (ohne Bericht, nur Tests; neue Aufrufer… | `src/txn/pins.rs` |
| `pub fn register(&self, seq_no: u64) -> SnapshotGuard` | Registriert einen Lese-Snapshot und liefert einen RAII-Guard ([`SnapshotGuard`]) zurück. Sobald der Guard den Gültigkeitsbereich verlässt (… | `src/txn/pins.rs` |
| `pub fn register_at(&self, seq_no: u64, at_nanos: u64) -> SnapshotGuard` | Registriert einen Lese-Snapshot mit explizitem Zeitstempel ohne Mandantenzuordnung. | `src/txn/pins.rs` |
| `pub fn register_for_tenant(&self, tenant: TenantId, seq_no: u64) -> SnapshotGuard` | Registriert einen Lese-Snapshot für einen bestimmten Mandanten. | `src/txn/pins.rs` |
| `pub fn register_for_tenant_at( &self, tenant: TenantId, seq_no: u64, at_nanos: u64, ) -> SnapshotGuard` | Registriert einen Lese-Snapshot für einen bestimmten Mandanten mit explizitem Zeitstempel. | `src/txn/pins.rs` |
| `pub fn revoke_covering( &self, tenant: TenantId, range: std::ops::Range<u64>, gated_seq: u64, ) -> usize` | Widerruft alle Registrierungen (`Guard` und `Pin`) des Mandanten im Bereich `seq ∈ range ∧ seq <= gated_seq`. Mandantenlose Registrierungen… | `src/txn/pins.rs` |
| `pub fn revoke_covering_report( &self, tenant: TenantId, range: std::ops::Range<u64>, gated_seq: u64, ) -> RevokeReport` | Widerruft alle Registrierungen (`Guard` und `Pin`) des Mandanten im Bereich `seq ∈ range ∧ seq <= gated_seq` und liefert einen [`RevokeRepo… | `src/txn/pins.rs` |
| `pub fn seq_no(&self) -> u64` | Liefert die Sequenznummer, die durch diesen Guard geschützt wird. | `src/txn/pins.rs` |
| `pub fn set_config(&mut self, config: SnapshotRegistryConfig)` | Setzt eine neue Konfiguration für die Registry. | `src/txn/pins.rs` |
| `pub fn tenant(&self) -> Option<TenantId>` | Liefert den zugeordneten Mandanten, falls angegeben. | `src/txn/pins.rs` |
| `pub fn try_pin_current( &self, tenant: Option<TenantId>, visible: &AtomicU64, ) -> Result<SnapshotGuard>` | Wie [`Self::pin_current`], jedoch mandantenbezogen und fail-closed bei Kapazitätslimit (`I-4`). | `src/txn/pins.rs` |
| `pub fn try_register(&self, seq_no: u64) -> Result<SnapshotGuard>` | Versucht, einen Lese-Snapshot zu registrieren. Im Gegensatz zu `register` schlägt diese Methode fail-closed mit `ContextraError::LimitExcee… | `src/txn/pins.rs` |
| `pub fn try_register_at(&self, seq_no: u64, at_nanos: u64) -> Result<SnapshotGuard>` | Versucht, einen Lese-Snapshot zu einem expliziten Nanosekunden-Zeitstempel zu registrieren. | `src/txn/pins.rs` |
| `pub fn try_register_for_tenant(&self, tenant: TenantId, seq_no: u64) -> Result<SnapshotGuard>` | Versucht, einen Lese-Snapshot für einen bestimmten Mandanten zu registrieren. | `src/txn/pins.rs` |
| `pub fn try_register_for_tenant_at( &self, tenant: Option<TenantId>, seq_no: u64, at_nanos: u64, ) -> Result<SnapshotGuard>` | Versucht, einen Lese-Snapshot für einen Mandanten zu einem expliziten Zeitstempel zu registrieren. | `src/txn/pins.rs` |
| `pub fn unpin(&self, seq_no: u64)` | Hebt die älteste [`RegistrationKind::Pin`]-Registrierung für `seq_no` auf und aktualisiert den minimal aktiven Wasserstand. Berührt niemals… | `src/txn/pins.rs` |
| `pub fn with_clock(clock: StdArc<dyn Clock>) -> Self` | Erstellt eine neue Snapshot-Registry mit benutzerdefiniertem [`Clock`]-Port (für Tests). | `src/txn/pins.rs` |
| `pub fn with_clock_and_config(clock: StdArc<dyn Clock>, config: SnapshotRegistryConfig) -> Self` | Erstellt eine neue Snapshot-Registry mit benutzerdefiniertem [`Clock`]-Port und Konfiguration. | `src/txn/pins.rs` |
| `pub fn with_time_fn<F>(time_fn: F) -> Self where F: Fn() -> u64 + Send + Sync + 'static,` | Erstellt eine neue Snapshot-Registry mit einer Zeitstempel-Closure (State-Passing per `Fn() -> u64`). | `src/txn/pins.rs` |
| `pub fn decode_vis_table_snapshot(data: &[u8]) -> Result<Vec<DecodedVisCollection>>` | Dekodiert einen gespeicherten `VisTable`-Snapshot. | `src/vis_table.rs` |
| `pub fn encode_vis_table_snapshot(collections: &[FrozenCollectionView]) -> Result<Vec<u8>>` | Kodiert die `VisTable`-Einträge aller eingefrorenen Collections für den V4-Flush. | `src/vis_table.rs` |
| `pub fn arm(&self, tx: TxMatch, action: Action) -> FaultGuard` | Schaltet eine einmalig auslösende Regel scharf. | `src/wal/fault.rs` |
| `pub fn block_next_sync(&self, latch: Latch) -> FaultGuard` | Hält den Flusher beim nächsten Append **nach** dem Schreiben und **vor** dem `fsync` an, bis der `latch` freigegeben wird (Batch ist dann u… | `src/wal/fault.rs` |
| `pub fn drop_flusher_after_next_sync(&self) -> FaultGuard` | Beendet die Flusher-Task beim nächsten Append nach erfolgreichem `fsync` und vor `ack.send` (`T-OUT-1`). | `src/wal/fault.rs` |
| `pub async fn entered(&self)` | Wartet, bis ein Append den Haltepunkt erreicht hat. Nur ein Wartender. | `src/wal/fault.rs` |
| `pub fn fail_next_syncs(&self, n: u32, errno: i32) -> FaultGuard` | Lässt die nächsten `n` fsyncs (Append, Seal, Rewrite) dieser Instanz fehlschlagen. | `src/wal/fault.rs` |
| `pub fn new() -> Self` | — | `src/wal/fault.rs` |
| `pub fn release(&self)` | Gibt den Haltepunkt frei, auch wenn er noch nicht erreicht wurde. | `src/wal/fault.rs` |
| `pub fn release_after(&self, delay: Duration)` | Gibt den Haltepunkt `delay` nach dessen Erreichen frei (im Hintergrund). | `src/wal/fault.rs` |
| `pub fn build_frame_aad(seg_id: u32, frame_offset: u64, prev_tag: &[u8; 16]) -> [u8` | Baut AAD `[seg_id:u32le | frame_offset:u64le | prev_tag:[u8; 16]]` (28 Bytes). | `src/wal/mfw5.rs` |
| `pub fn build_frame_nonce(boot_random: &[u8; 8], frame_counter: u32) -> [u8` | Baut Nonce `boot_random[8 B] || frame_counter_u32le[4 B]` (`I-13`). | `src/wal/mfw5.rs` |
| `pub fn decode(bytes: &[u8]) -> Result<Self>` | Dekodiert einen 24-Byte-Header fail-closed und lehnt Legacy-Formate `MFW2`/`3`/`4` ab (`D-92`). | `src/wal/mfw5.rs` |
| `pub fn decode_batch_payload(data: &[u8], frame_offset: u64) -> Result<DurableBatch>` | Dekodiert den entschlüsselten Payload in `(CommitSeq, commit_unix_ms, Vec<WalOp>)`. | `src/wal/mfw5.rs` |
| `pub fn encode(self) -> [u8` | Serialisiert den 24-Byte-Header inklusive `hdr_crc`. | `src/wal/mfw5.rs` |
| `pub fn encode_batch_payload(batch: &DurableBatch) -> Result<Vec<u8>>` | Kodiert den unverschlüsselten Payload `[commit_seq | commit_unix_ms | op_count | ops..]`. | `src/wal/mfw5.rs` |
| `pub fn encode_frame( batch: &DurableBatch, seg_id: u32, frame_offset: u64, prev_tag: &[u8; 16], boot_random: &[u8; 8], frame_counter: u32, key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, [u8` | Kodiert einen vollständigen `MFW5`-Frame (Klartext oder AES-256-GCM-SIV-verkettet). Liefert `(frame_bytes, new_tag)`. Im Klartextfall ist `… | `src/wal/mfw5.rs` |
| `pub fn finish(self) -> (Mfw5Header, Mfw5ReplayReport)` | Schließt den Segment-Leser ab und liefert Header + Replay-Bericht. | `src/wal/mfw5.rs` |
| `pub fn list_mfw5_segments(io: &crate::io_seam::StoreIo, dir: &Path) -> Result<Vec<(u32, PathBuf)>>` | Listet alle `MFW5`-Segmente (`wal_<seg_id>.wal`) deterministisch sortiert nach `seg_id`. | `src/wal/mfw5.rs` |
| `pub fn next_batch(&mut self) -> Result<Option<DurableBatch>>` | Liefert den nächsten gültigen [`DurableBatch`] oder `None` am Segment-Ende. | `src/wal/mfw5.rs` |
| `pub fn open( io: &crate::io_seam::StoreIo, seg_path: &Path, quarantine_dir: &Path, key_manager: Option<&Arc<KeyManager>>, tail_policy: WalTailPolicy, durability_mode: DurabilityMode, min_expected_seq: CommitSeq, initial_prev_tag: [u8; 16], ) -> Result<Self>` | Öffnet ein `MFW5`-Segment und prüft Header sowie Verschlüsselungspflicht. | `src/wal/mfw5.rs` |
| `pub fn replay_segment_streaming<F>( io: &crate::io_seam::StoreIo, seg_path: &Path, quarantine_dir: &Path, key_manager: Option<&Arc<KeyManager>>, tail_policy: WalTailPolicy, durability_mode: DurabilityMode, min_expected_seq: CommitSeq, initial_prev_tag: [u8; 1…` | Einziger Streaming-Replay-Pfad für `MFW5` (`I-9`, `I-10`, `I-11`, `I-WAL-1`, `D-81`, `D-92`, `D-96`). Lädt maximal `STREAM_READ_CHUNK_BYTES… | `src/wal/mfw5.rs` |
| `pub fn scan_segment_readonly<F>( io: &crate::io_seam::StoreIo, seg_path: &Path, key_manager: Option<&Arc<KeyManager>>, initial_prev_tag: [u8; 16], mut on_batch: F, ) -> Result<[u8` | Liest gültige `MFW5`-Frames eines Segments **rein lesend** im 1-MiB-Streaming (`I-9`, `K-51`) und liefert das letzte beobachtete AEAD-Tag (… | `src/wal/mfw5.rs` |


---

## `contextra-checkpoint`

| Attribut | Wert |
|---|---|
| **Ring** | 1 — Ring 1 — Persistence & Cache |
| **Status** | Fertig |
| **Zweck** | Time-Travel-Registry und Checkpoint-Verwaltung ohne globalen Zustand. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `blake3`, `bytes`, `parking_lot`, `serde`, `serde_json`, `tokio`, `tracing` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub use guard::{CheckpointGuard, PinGuard};
pub use hardlink_cloner::{ CheckpointHardlinkCloner, DefaultHardlinkCloner, HardlinkCloneResult, SnapshotPinner, };
pub use manifest::CheckpointManifest;
pub use meta::{CheckpointMeta, StateCheckpoint};
pub use orphan::{ await_pending_rollbacks, clear_all_orphaned_checkpoints, clear_orphaned_checkpoint, get_orphaned_checkpoints, get_orphaned_checkpoints_for_namespace, global_orphan_registry, monotonic_timestamp_ms, monotonic_timestamp_ms_with, orphaned_checkpoint_count, pending_rollback_count, register_orphaned_checkpoint, register_pinned_seq_no_orphan, InstanceOrphanRegistry, OrphanRegistry, OrphanState, PinId, PinnedSeqNoOrphan, RecoveryReport, };
pub use store::{CheckpointRegistry, PersistentCheckpointStore};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `fault-injection` | `[]` |

### Schnittstellen — Public Traits (3)

**`CheckpointHardlinkCloner`** — *Trait für die Schnittstelle zum physischen SSTable-Klonen via Hardlinks. # Zweck Abstrahiert das Dateisystem-Klonen für Tests und verschiedene Plattformen. # Windows NTFS Limit Unter Windows ist `CreateHardLink` NTFS-exklusiv und auf maximal **1023 Links** pr…* (`src/hardlink_cloner.rs`)

```rust
pub trait CheckpointHardlinkCloner : Send + Sync {
/// Klont alle fertigen `*.sst`-Dateien des Quellverzeichnisses atomar ins Zielverzeichnis.
    /// `seq_no` wird nur gepinnt, nicht gefiltert (siehe Moduldoku).
    ///
    /// Hält während der Operation einen aktiven `SnapshotRegistry`-Pin auf `seq_no`.
    ///
    /// # Parameter
    /// - `seq_no`: Sequenznummer des MVCC-Snapshots.
    /// - `source_dir`: Quellverzeichnis mit bestehenden `.sst`-Dateien.
    /// - `target_dir`: Zielverzeichnis; darf nicht existieren oder muss leer sein.
    /// - `snapshot_registry`: Referenz auf die MVCC-Snapshot-Registry zum Pinning.
    ///
    /// # Fehler
    /// Gibt einen Fehler zurück bei Dateisystemproblemen, belegtem Ziel, überlappenden Pfaden
    /// oder unauflösbaren Link-Konflikten. Nach `Err` existiert kein Teilstand im Ziel.
    fn clone_sstable_hardlinks<'a>(
        &'a self,
        seq_no: u64,
        source_dir: &'a Path,
        target_dir: &'a Path,
        snapshot_pinner: &'a (dyn SnapshotPinner + 'a),
    ) -> contextra_ports::BoxFuture<'a, Result<HardlinkCloneResult>>;
}
```

**`CheckpointRegistry`** — *Trait für die erweiterte Checkpoint-Verwaltung inklusive Orphan-Recovery. Definiert die Schnittstelle zum Speichern, Laden und Bereinigen von Checkpoints.* (`src/store.rs`)

```rust
pub trait CheckpointRegistry : contextra_ports::Checkpoint + Send + Sync {
/// Speichert die Metadaten eines Checkpoints asynchron ab.
    fn save_checkpoint<'a>(&'a self, meta: CheckpointMeta) -> BoxFuture<'a, Result<()>>;
    /// Lädt die Metadaten eines Checkpoints anhand der Sequenznummer.
    fn load_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<Option<CheckpointMeta>>>;
    /// Listet alle im Store registrierten Checkpoints auf.
    fn list_checkpoints<'a>(&'a self) -> BoxFuture<'a, Result<Vec<CheckpointMeta>>>;

    /// Liefert eine Referenz auf die zugeordnete Orphan-Registry, falls vorhanden.
    fn orphan_registry(&self) -> Option<&Arc<InstanceOrphanRegistry>> {
        None
    }

    /// Stellt verwaiste Pins wieder her und unpinnt sie in der Speicherengine.
    fn recover_orphaned_pins<'a>(&'a self) -> BoxFuture<'a, Result<Vec<PinId>>> {
        Box::pin(async move { Ok(Vec::new()) })
    }

    /// Führt für alle verwaisten Checkpoints ein kontrolliertes Rollback aus.
    fn recover_orphaned_checkpoints<'a>(&'a self) -> BoxFuture<'a, Result<Vec<TxId>>> {
        Box::pin(async move { Ok(Vec::new()) })
    }

    /// Schreibt ungespeicherte Orphan-Einträge auf die Festplatte.
    fn flush_orphan_registry<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }
}
```

**`SnapshotPinner`** — *Trait zur Abstraktion von Snapshot-Pinning-Mechanismen während des SSTable-Klonens.* (`src/hardlink_cloner.rs`)

```rust
pub trait SnapshotPinner : Send + Sync {
/// Pinnt eine Sequenznummer und liefert einen RAII-Guard zurück.
    fn pin_seq_no(&self, seq_no: u64) -> Box<dyn std::any::Any + Send + Sync>;
}
```

### Öffentliche Datentypen — Structs (13)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `CheckpointGuard` | `{ pub(crate) checkpoint: Option<StateCheckpoint>, pub(crate) storage: Arc<S>, pub(crate) namespace: String, pub(crate) orphan_registry: Arc<InstanceOrphanRegistr… }` | RAII Guard, der explizit über [`commit`](Self::commit) oder [`rollback`](Self::rollback) finalisiert werden MUSS. # RAII-Kontrakt und Betriebshinweis… | `src/guard.rs` |
| `CheckpointManifest` | `{ pub meta: CheckpointMeta, pub components: Vec<String>, pub checksum: String, }` | Kryptografisch gesichertes Manifest eines gespeicherten Checkpoints. # Zweck Bindet Metadaten (`CheckpointMeta`) und zugehörige Komponenten-Dateien (… | `src/manifest.rs` |
| `CheckpointMeta` | `{ pub name: String, pub collection_id: String, pub seq_no: u64, pub tx_id: TxId, pub metadata: serde_json::Value, pub created_at: u64, }` | Metadaten für einen persistenten, benannten Checkpoint. # Zweck Speichert alle Identifikations-, Versions- und Audit-Informationen zu einem Snapshot… | `src/meta.rs` |
| `DefaultHardlinkCloner` | `(tuple/unit)` | Produktive Implementierung von [`CheckpointHardlinkCloner`]. Führt die Dateisystem-Operationen im Blocking-Pool aus. | `src/hardlink_cloner.rs` |
| `HardlinkCloneResult` | `{ /// Die gepinnte und geklonte Quell-Sequenznummer. pub source_seq_no: u64, /// Liste der Zielpfade, die als Hardlinks oder Kopien erzeugt wurden. pub linked_fi… }` | Ergebnisstruktur einer durchgeführten Hardlink-Klon-Operation für SSTables. # Zweck Liefert dem Aufrufer die Sequenznummer sowie die Liste aller erfo… | `src/hardlink_cloner.rs` |
| `InstanceOrphanRegistry` | `{ pins: Mutex<Vec<PinnedSeqNoOrphan>>, checkpoints: Mutex<Vec<StateCheckpoint>>, persist_path: std::path::PathBuf, is_dirty: AtomicBool, clock: Arc<dyn contextra… }` | Instanz-gebundene Orphan-Registry für Checkpoints und gepinnte Sequenznummern (ADR-053). # Thread-Sicherheit & Nebenläufigkeit Verwendet [`parking_lo… | `src/orphan.rs` |
| `OrphanRegistry` | `{ inner: InstanceOrphanRegistry, }` | — | `src/orphan.rs` |
| `OrphanState` | `{ pub checkpoints: Vec<StateCheckpoint>, pub pinned_seq_nos: Vec<PinnedSeqNoOrphan>, pub persist_path: std::path::PathBuf, }` | Serialisierbarer Gesamtzustand aller verwaisten Checkpoints und Pins einer Instanz. # Felder - `checkpoints`: Liste unvollendeter Transaktions-Checkp… | `src/orphan.rs` |
| `PersistentCheckpointStore` | `{ storage: Arc<S>, /// Registrierter Checkpoint-Index im Arbeitsspeicher — geschützt durch ein konsolidiertes RwLock (P-23) index: RwLock<CheckpointIndex>, /// N… }` | Registry für gespeicherte Checkpoints mit Thread-sicherem Zustand. # Zweck Verwaltet Checkpoint-Metadaten, koordiniert MVCC-Sequenznummern und stellt… | `src/store.rs` |
| `PinGuard` | `{ storage: Arc<S>, seq_no: Option<u64>, orphan_registry: Arc<InstanceOrphanRegistry>, clock: Arc<dyn contextra_ports::Clock>, }` | RAII-Guard für gepinnte Checkpoint-Sequenznummern (gemäß ADR-015). # Zweck Garantiert, dass eine gepinnte Sequenznummer bei einem Fehler oder Panic w… | `src/guard.rs` |
| `PinnedSeqNoOrphan` | `{ pub seq_no: u64, pub timestamp_ms: u64, }` | Verwaiste gepinnte Sequenznummer — wird beim Recovery verarbeitet. # Felder - `seq_no`: Die Sequenznummer, die entpinnt werden muss. - `timestamp_ms`… | `src/orphan.rs` |
| `RecoveryReport` | `{ /// Liste aller erfolgreich entpinnten Sequenznummern. pub recovered_pins: Vec<PinId>, /// Liste aller bereinigten Transaktions-IDs. pub recovered_checkpoints:… }` | Bericht über wiederhergestellte und aufgeräumte verwaiste Pins und Checkpoints. # Felder - `recovered_pins`: Liste aller erfolgreich entpinnten Seque… | `src/orphan.rs` |
| `StateCheckpoint` | `{ pub tx_id: TxId, pub timestamp_ms: u64, #[serde(default)] pub namespace: Option<String>, }` | Point-in-Time Checkpoint für einen Agenten-Schritt oder eine Transaktionsgrenze. # Zweck Repräsentiert einen leichten Transaktions-Zwischenstand zur… | `src/meta.rs` |

### Typ-Aliase (1)

| Alias | Definition | Beschreibung |
|---|---|---|
| `PinId` | `type PinId= u64` | Typ-Alias für Sequenznummern, die als gepinnte Checkpoint-Identifikatoren verwaltet werden. |

### Öffentliche Funktionen (101)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn checkpoint(&self) -> Result<&StateCheckpoint>` | Liefert eine Referenz auf den enthaltenen Checkpoint, sofern noch nicht konsumiert. | `src/guard.rs` |
| `pub fn clock(&self) -> &Arc<dyn contextra_ports::Clock>` | Liefert eine Referenz auf den injizierten Clock-Port. | `src/guard.rs` |
| `pub fn clock(&self) -> &Arc<dyn contextra_ports::Clock>` | Liefert den verwendeten Clock-Port. | `src/guard.rs` |
| `pub fn commit(mut self) -> Result<StateCheckpoint>` | Überführt den Guard in einen dauerhaften Zustand (Commit) und konsumiert ihn. # Ablauf von `commit`: 1. Checkpoint aus Option entnehmen (be… | `src/guard.rs` |
| `pub fn defuse(mut self)` | Entschärft den Guard nach erfolgreicher Persistierung, sodass die Sequenznummer gepinnt bleibt. | `src/guard.rs` |
| `pub async fn for_agent_step(storage: Arc<S>, tx: TxId) -> Result<Self>` | Erstellt einen neuen CheckpointGuard für einen Agenten-Schritt mit SystemClock. | `src/guard.rs` |
| `pub async fn for_agent_step_with_clock( storage: Arc<S>, tx: TxId, clock: Arc<dyn contextra_ports::Clock>, ) -> Result<Self>` | Erstellt einen CheckpointGuard für einen Agenten-Schritt mit speziellem Clock-Port. | `src/guard.rs` |
| `pub async fn for_agent_step_with_registry( storage: Arc<S>, tx: TxId, orphan_registry: Arc<InstanceOrphanRegistry>, ) -> Result<Self>` | Erstellt einen CheckpointGuard für einen Agenten-Schritt mit spezifischer Orphan-Registry. | `src/guard.rs` |
| `pub fn new(checkpoint: StateCheckpoint, storage: Arc<S>, namespace: impl Into<String>) -> Self` | Erzeugt einen neuen `CheckpointGuard` mit Standard-SystemClock. | `src/guard.rs` |
| `pub async fn pin( storage: Arc<S>, seq_no: u64, orphan_registry: Arc<InstanceOrphanRegistry>, ) -> Result<Self>` | Pinnt eine Sequenznummer in der Storage-Engine unter Verwendung der Clock aus der Orphan-Registry. # Parameter - `storage`: Die zugrundelie… | `src/guard.rs` |
| `pub async fn pin_with_clock( storage: Arc<S>, seq_no: u64, orphan_registry: Arc<InstanceOrphanRegistry>, clock: Arc<dyn contextra_ports::Clock>, ) -> Result<Self>` | Pinnt eine Sequenznummer mit explizit übergebenem Clock-Port. # Ablauf von `pin_with_clock`: 1. `storage.pin_checkpoint(seq_no)` asynchron… | `src/guard.rs` |
| `pub async fn rollback(mut self) -> Result<()>` | Führt ein manuelles, asynchrones Rollback des Checkpoints aus. Nach Aufruf von `rollback()` ist der Guard konsumiert, sodass beim Drop kein… | `src/guard.rs` |
| `pub fn rollback_blocking(mut self) -> Result<()>` | Führt ein synchrones, blockierendes Rollback des Checkpoints aus. # Einschränkung Diese Methode darf **nicht** aus einem laufenden asynchro… | `src/guard.rs` |
| `pub async fn unpin(mut self) -> Result<()>` | Entpinnt die Sequenznummer explizit und asynchron bei einem abgefangenen Fehler. # Ablauf von `unpin`: 1. `seq_no` entnehmen. 2. `storage.u… | `src/guard.rs` |
| `pub fn with_clock( checkpoint: StateCheckpoint, storage: Arc<S>, namespace: impl Into<String>, clock: Arc<dyn contextra_ports::Clock>, ) -> Self` | Erzeugt einen neuen `CheckpointGuard` mit injiziertem Clock-Port. | `src/guard.rs` |
| `pub fn with_metrics_sink(mut self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self` | Ergänzt den Guard um eine Metrik-Senke zur Erfassung von Ausführungsdauern. | `src/guard.rs` |
| `pub fn with_metrics_sink_opt( mut self, sink: Option<Arc<dyn contextra_ports::MetricsSink>>, ) -> Self` | Ergänzt den Guard optional um eine Metrik-Senke. | `src/guard.rs` |
| `pub fn with_registry( checkpoint: StateCheckpoint, storage: Arc<S>, namespace: impl Into<String>, orphan_registry: Arc<InstanceOrphanRegistry>, ) -> Self` | Erzeugt einen neuen `CheckpointGuard` mit vorhandener Orphan-Registry. | `src/guard.rs` |
| `pub fn with_registry_and_counter( checkpoint: StateCheckpoint, storage: Arc<S>, namespace: impl Into<String>, orphan_registry: Arc<InstanceOrphanRegistry>, skipped_rollbacks: Arc<AtomicU64>, ) -> Self` | Erzeugt einen neuen `CheckpointGuard` mit vorhandener Orphan-Registry und Zähler für übersprungene Rollbacks. | `src/guard.rs` |
| `pub fn with_registry_counter_and_clock( checkpoint: StateCheckpoint, storage: Arc<S>, namespace: impl Into<String>, orphan_registry: Arc<InstanceOrphanRegistry>, skipped_rollbacks: Arc<AtomicU64>, clock: Arc<dyn contextra_ports::Clock>, ) -> Self` | Vollständiger interner Konstruktor mit allen Parametern. | `src/guard.rs` |
| `pub fn new() -> Self` | Erzeugt eine neue Instanz von [`DefaultHardlinkCloner`]. | `src/hardlink_cloner.rs` |
| `pub fn new(meta: CheckpointMeta, components: Vec<String>) -> Result<Self>` | Erzeugt ein neues [`CheckpointManifest`] und berechnet die BLAKE3-Prüfsumme. # Vorbedingungen - `meta.name` und `meta.collection_id` müssen… | `src/manifest.rs` |
| `pub fn verify(&self) -> Result<()>` | Verifiziert die Integrität des Manifests anhand der gespeicherten Prüfsumme. # Ablauf von `verify`: 1. Tupel `(&self.meta, &self.components… | `src/manifest.rs` |
| `pub fn into_workflow_state(&self) -> WorkflowState` | Konvertiert die Metadaten in einen [`WorkflowState`]. # Kompatibilität Behält `&self` für Rückwärtskompatibilität mit externen Aufrufern be… | `src/meta.rs` |
| `pub fn to_workflow_state(&self) -> WorkflowState` | Konvertiert die Metadaten in einen [`WorkflowState`]. # Ablauf: 1. Transaktions-ID aus `tx_id` übernehmen. 2. Deterministic Hash aus der Se… | `src/meta.rs` |
| `pub async fn await_pending_rollbacks()` | Rückwärtskompatibilität: Wartet auf ausstehende Rollbacks (No-op, da Hintergrund-Tasks entfernt wurden). | `src/orphan.rs` |
| `pub fn clear_all(&self)` | Löscht alle Einträge im Speicher und auf der Platte synchron. | `src/orphan.rs` |
| `pub fn clear_all(&self)` | Löscht alle Einträge (Pins und Checkpoints) und leert die Statusdatei. | `src/orphan.rs` |
| `pub fn clear_all_orphaned_checkpoints()` | — | `src/orphan.rs` |
| `pub fn clear_orphan_pin(&self, seq_no: u64)` | Entfernt eine einzelne gepinnte Sequenznummer aus dem Speicher und persistiert. | `src/orphan.rs` |
| `pub fn clear_orphaned_checkpoint(&self, tx_id: TxId)` | Entfernt einen einzelnen verwaisten Checkpoint anhand seiner Transaktions-ID und persistiert. | `src/orphan.rs` |
| `pub fn clear_orphaned_checkpoint(_tx_id: TxId)` | — | `src/orphan.rs` |
| `pub fn clock(&self) -> &Arc<dyn contextra_ports::Clock>` | Liefert eine Referenz auf den injizierten Clock-Port. | `src/orphan.rs` |
| `pub fn drain_orphan_pins(&self) -> Vec<PinnedSeqNoOrphan>` | Entnimmt alle verwaisten Pins aus dem Speicher und aktualisiert die Statusdatei. | `src/orphan.rs` |
| `pub fn drain_orphaned_checkpoints(&self) -> Vec<StateCheckpoint>` | Entnimmt alle verwaisten Checkpoints aus dem Speicher und aktualisiert die Statusdatei. | `src/orphan.rs` |
| `pub async fn flush_orphan_registry(&self) -> std::io::Result<()>` | Flusht die In-Memory-Einträge asynchron auf Festplatte, sofern Änderungen vorliegen (`is_dirty`). # Ablauf von `flush_orphan_registry`: 1.… | `src/orphan.rs` |
| `pub fn get_orphan_pins(&self) -> Vec<PinnedSeqNoOrphan>` | Liefert eine Momentaufnahme aller verwaisten Pins im Speicher. | `src/orphan.rs` |
| `pub fn get_orphaned_checkpoints(&self) -> Vec<StateCheckpoint>` | Liefert eine Momentaufnahme aller verwaisten Checkpoints im Speicher. | `src/orphan.rs` |
| `pub fn get_orphaned_checkpoints() -> Vec<StateCheckpoint>` | — | `src/orphan.rs` |
| `pub fn get_orphaned_checkpoints_for_namespace(ns: &str) -> Vec<StateCheckpoint>` | Liefert verwaiste Checkpoints eines bestimmten Namespaces (veraltet). | `src/orphan.rs` |
| `pub fn get_orphans(&self) -> Vec<PinId>` | Liefert alle aktuell registrierten verwaisten Pin-Sequenznummern. | `src/orphan.rs` |
| `pub fn global_orphan_registry() -> &'static OrphanRegistry` | — | `src/orphan.rs` |
| `pub fn is_empty(&self) -> bool` | Liefert `true`, wenn keine verwaisten Einträge vorhanden waren oder bereinigt wurden. | `src/orphan.rs` |
| `pub fn load_sync(path: &std::path::Path) -> Self` | Lädt den Zustand synchron von der Festplatte oder liefert einen leeren Zustand bei Fehlern. | `src/orphan.rs` |
| `pub fn load_sync(path: &std::path::Path) -> Self` | Lädt den Zustand synchron von der Festplatte. | `src/orphan.rs` |
| `pub fn load_vfs(vfs: &dyn contextra_ports::Vfs, path: &std::path::Path) -> Self` | Lädt den Zustand über die Vfs-Schnittstelle. | `src/orphan.rs` |
| `pub fn monotonic_timestamp_ms() -> u64` | Liest den Millisekunden-Zeitstempel über die standardmäßige SystemClock. | `src/orphan.rs` |
| `pub fn monotonic_timestamp_ms_with(clock: &dyn contextra_ports::Clock) -> u64` | Liest einen Millisekunden-Zeitstempel deterministisch über die übergebene Clock-Port-Instanz. # Parameter - `clock`: Referenz auf eine Impl… | `src/orphan.rs` |
| `pub fn new(file_path: impl Into<std::path::PathBuf>) -> Self` | Erzeugt eine neue Instanz von [`OrphanRegistry`]. | `src/orphan.rs` |
| `pub fn new(persist_path: impl Into<std::path::PathBuf>) -> Self` | Erzeugt eine neue instanzgebundene Registry für den angegebenen Dateipfad. | `src/orphan.rs` |
| `pub fn new_with_vfs( persist_path: impl Into<std::path::PathBuf>, vfs: Arc<dyn contextra_ports::Vfs>, ) -> Self` | Erzeugt eine neue instanzgebundene Registry über den VFS-Port. | `src/orphan.rs` |
| `pub fn orphaned_checkpoint_count() -> usize` | Liefert die Anzahl der aktuell registrierten verwaisten ("orphaned") Checkpoints. | `src/orphan.rs` |
| `pub fn pending_rollback_count() -> usize` | Rückwärtskompatibilität: Liefert die Anzahl ausstehender Rollback-Hintergrundaufgaben (immer 0). | `src/orphan.rs` |
| `pub fn persist_sync(&self) -> std::io::Result<()>` | Schreibt den Zustand synchron als formatierte JSON-Datei auf die Festplatte (ggf. über Vfs). | `src/orphan.rs` |
| `pub fn persist_sync(&self) -> std::io::Result<()>` | Persistiert den aktuellen Zustand synchron auf die Festplatte (bevorzugt über Vfs). | `src/orphan.rs` |
| `pub fn persist_vfs(&self, vfs: &dyn contextra_ports::Vfs) -> std::io::Result<()>` | Schreibt den Zustand über die Vfs-Schnittstelle crash-konsistent (`write_atomic`). | `src/orphan.rs` |
| `pub async fn recover_and_clean<S: contextra_ports::StorageEngine>( &self, storage: &S, ) -> Result<Vec<PinId>>` | Bereinigt alle verwaisten Pins durch Entpinnen in der Storage-Engine. # Ablauf von `recover_and_clean`: 1. Liste aller verwaisten Pins abfr… | `src/orphan.rs` |
| `pub fn register_checkpoint_sync(&self, cp: StateCheckpoint)` | Registriert einen verwaisten Checkpoint rein im Arbeitsspeicher ohne blockierendes Disk-I/O. # Crash-Safety & RAII Drop Semantik Wird synch… | `src/orphan.rs` |
| `pub fn register_orphan(&self, pin_id: PinId) -> std::io::Result<()>` | Registriert synchron einen verwaisten Pin. | `src/orphan.rs` |
| `pub fn register_orphan_sync(&self, orphan: PinnedSeqNoOrphan)` | Registriert einen verwaisten Sequenz-Pin rein im Arbeitsspeicher ohne blockierendes Disk-I/O. # Crash-Safety & RAII Drop Semantik Wird sync… | `src/orphan.rs` |
| `pub fn register_orphaned_checkpoint(cp: StateCheckpoint)` | — | `src/orphan.rs` |
| `pub fn register_pinned_seq_no_orphan(orphan: PinnedSeqNoOrphan)` | — | `src/orphan.rs` |
| `pub fn set_clock(&mut self, clock: Arc<dyn contextra_ports::Clock>)` | Setzt die Clock-Implementierung nachträglich. | `src/orphan.rs` |
| `pub fn total_recovered(&self) -> usize` | Liefert die Gesamtzahl aller bereinigten Pins und Checkpoints. | `src/orphan.rs` |
| `pub fn vfs(&self) -> Option<&Arc<dyn contextra_ports::Vfs>>` | Liefert eine Referenz auf das injizierte VFS (falls vorhanden). | `src/orphan.rs` |
| `pub fn with_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self` | Konfiguriert die Registry mit einer spezifischen Clock-Implementierung. | `src/orphan.rs` |
| `pub fn with_vfs(mut self, vfs: Arc<dyn contextra_ports::Vfs>) -> Self` | Konfiguriert die Registry mit einer VFS-Implementierung. | `src/orphan.rs` |
| `pub async fn allocate_tx(&self) -> Result<TxId>` | Reserviert eine neue Transaktions-ID aus dem reservierten internen Bereich (`INTERNAL_BASE`). # Ablauf von `allocate_tx`: 1. Atomaren Zähle… | `src/store.rs` |
| `pub fn checkpoint_counter(&self) -> u64` | Liefert den Zählerstand für Checkpoint-Zeitstempel. | `src/store.rs` |
| `pub fn checkpoint_guard_skipped_rollback_count(&self) -> u64` | Alias für `skipped_rollback_count`. | `src/store.rs` |
| `pub fn clear_all_orphaned_checkpoints(&self)` | Löscht alle verwaisten Checkpoints. | `src/store.rs` |
| `pub fn clear_orphaned_checkpoint(&self, tx_id: TxId)` | Löscht einen verwaisten Checkpoint anhand seiner Transaktions-ID. | `src/store.rs` |
| `pub fn clock(&self) -> &Arc<dyn contextra_ports::Clock>` | Liefert den aktuellen Clock-Port. | `src/store.rs` |
| `pub async fn close(&self) -> Result<()>` | Alias für `shutdown()`. Führt einen kontrollierten Flush beim Schließen aus. | `src/store.rs` |
| `pub async fn create_checkpoint( &self, name: &str, collection_id: &str, seq_no: u64, tx_id: TxId, metadata: serde_json::Value, ) -> Result<CheckpointMeta>` | Creates a new persistent checkpoint. # Ablauf von `create_checkpoint`: 1. Bezeichner `name` und `collection_id` validieren. 2. `write_lock`… | `src/store.rs` |
| `pub fn create_guard(&self, tx_id: TxId) -> Result<CheckpointGuard<S>>` | Creates an ephemeral transactional checkpoint RAII guard. If the returned guard is dropped without calling `.commit()`, the underlying stor… | `src/store.rs` |
| `pub async fn create_hardlink_clone( &self, seq_no: u64, source_dir: &Path, target_dir: &Path, snapshot_pinner: &(dyn SnapshotPinner + '_), ) -> Result<HardlinkCloneResult>` | Creates a physical hardlink clone of all SSTable files visible for `seq_no` into `target_dir`. Delegates to [`DefaultHardlinkCloner`] while… | `src/store.rs` |
| `pub async fn drop_checkpoint(&self, name: &str) -> Result<()>` | Deletes a persistent checkpoint by name. # Ablauf von `drop_checkpoint`: 1. Bezeichner validieren und `write_lock` holen. 2. Checkpoint lad… | `src/store.rs` |
| `pub async fn flush_orphan_registry(&self) -> Result<()>` | Flusht die Orphan-Registry asynchron auf Platte. | `src/store.rs` |
| `pub async fn get_checkpoint(&self, name: &str) -> Result<Option<CheckpointMeta>>` | Ruft einen Checkpoint nach Namen ab. | `src/store.rs` |
| `pub fn get_orphaned_checkpoints(&self) -> Vec<StateCheckpoint>` | Liefert alle verwaisten Checkpoints. | `src/store.rs` |
| `pub async fn list_checkpoints(&self) -> Result<Vec<CheckpointMeta>>` | Listet alle persistent gespeicherten Checkpoints im konfigurierten Namespace auf. # Ablauf von `list_checkpoints`: 1. Präfix-Scan auf der S… | `src/store.rs` |
| `pub fn monotonic_timestamp_ms(&self) -> u64` | Liefert einen monoton steigenden Zeitstempel in Millisekunden. | `src/store.rs` |
| `pub fn new(storage: Arc<S>, namespace: impl Into<String>) -> Result<Self>` | Synchroner Konstruktor für Umgebungen ohne asynchronen Tokio-Einstiegspunkt. | `src/store.rs` |
| `pub fn new_with_orphan_registry( storage: Arc<S>, namespace: impl Into<String>, orphan_registry: Arc<InstanceOrphanRegistry>, ) -> Result<Self>` | Synchroner Konstruktor mit injizierter Orphan Registry. | `src/store.rs` |
| `pub async fn open(storage: Arc<S>, namespace: impl Into<String>) -> Result<Self>` | Öffnet einen PersistentCheckpointStore asynchron mit Rekonstruktion und Monotonie-Garantie. | `src/store.rs` |
| `pub async fn open_and_recover( storage: Arc<S>, namespace: impl Into<String>, ) -> Result<(Self, RecoveryReport)>` | Öffnet einen PersistentCheckpointStore und führt eine vollständige Orphan-Recovery für Pins und Checkpoints durch. # Ablauf von `open_and_r… | `src/store.rs` |
| `pub async fn open_and_recover_with_orphan_registry( storage: Arc<S>, namespace: impl Into<String>, orphan_registry: Arc<InstanceOrphanRegistry>, ) -> Result<(Self, RecoveryReport)>` | Öffnet einen PersistentCheckpointStore mit einer spezifischen instanzgebundenen Orphan Registry und führt Orphan-Recovery durch. | `src/store.rs` |
| `pub async fn open_with_orphan_registry( storage: Arc<S>, namespace: impl Into<String>, orphan_registry: Arc<InstanceOrphanRegistry>, ) -> Result<Self>` | Öffnet einen PersistentCheckpointStore mit einer spezifischen instanzgebundenen Orphan Registry. | `src/store.rs` |
| `pub fn orphan_registry(&self) -> &Arc<InstanceOrphanRegistry>` | Liefert eine Referenz auf die Orphan-Registry. | `src/store.rs` |
| `pub async fn recover_orphaned_checkpoints(&self) -> Result<Vec<TxId>>` | Recovers all registered/persisted orphaned checkpoints during controlled startup or recovery. Checks the serialization barrier (`last_tx <=… | `src/store.rs` |
| `pub async fn recover_orphaned_pins(&self) -> Result<Vec<PinId>>` | Recovers all registered/persisted orphaned sequence pins (ADR-052). # Ablauf von `recover_orphaned_pins`: 1. Liste verwaister Pins aus der… | `src/store.rs` |
| `pub fn register_orphaned_checkpoint(&self, cp: StateCheckpoint)` | Registriert einen verwaisten Checkpoint. | `src/store.rs` |
| `pub fn register_pinned_seq_no_orphan(&self, orphan: PinnedSeqNoOrphan)` | Registriert einen verwaisten Sequenz-Pin. | `src/store.rs` |
| `pub async fn restore_checkpoint(&self, name: &str) -> Result<CheckpointMeta>` | Restores the system to a specific checkpoint by name. This will rollback the underlying storage to the transaction ID of the checkpoint. #… | `src/store.rs` |
| `pub fn set_metrics_sink(&mut self, sink: Arc<dyn contextra_ports::MetricsSink>)` | Setzt die Metrik-Senke. | `src/store.rs` |
| `pub async fn shutdown(&self) -> Result<()>` | Führt einen expliziten Flush der Orphan-Registry beim Herunterfahren durch. | `src/store.rs` |
| `pub fn skipped_rollback_count(&self) -> u64` | Liefert die Anzahl übersprungener Rollbacks. | `src/store.rs` |
| `pub fn with_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self` | Setzt den Zeitgeber für den `PersistentCheckpointStore`. # Composition Root Der Composition Root setzt per `with_clock` eine injizierte Uhr… | `src/store.rs` |
| `pub fn with_gate(mut self, gate: Arc<dyn contextra_ports::ReadGate>) -> Self` | Installs the engine read gate for checkpoint restore protection. | `src/store.rs` |
| `pub fn with_metrics_sink(mut self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self` | Konfiguriert den Store mit einer Metrik-Senke. | `src/store.rs` |


---

## `contextra-engine`

| Attribut | Wert |
|---|---|
| **Ring** | 3 — Ring 3 — Orchestration & Cognition |
| **Status** | In Migration |
| **Zweck** | Collection-LSM-Anbindung, Multi-Index-Pläne und Schreibtransaktionen. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-checkpoint`, `contextra-graph`, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector` |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `bytes`, `parking_lot`, `serde`, `serde_json`, `tokio`, `tokio-util`, `tracing` |

### Architekturbeschreibung

# Modul: lib.rs  **Zweck:** Zentrale Facade und Orchestrierung der Contextra-Engine (Ring 3).  **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3). Eingehaltene Invarianten: Fail-Closed bei Fehlern, kein ungeschützter globaler Zustand.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod orchestration;
pub mod adapters;
pub mod backends;
pub mod background_workers;
pub mod chunker;
pub mod collection;
pub mod decay_controller;
pub mod erasure;
pub mod export;
pub mod extraction;
pub mod filter;
pub mod fusion;
pub mod import;
pub mod metrics_names;
pub mod temporal_filter;
pub mod transaction;
pub mod contextra_impl;
pub use contextra_ports::TextEmbeddingEngine;
pub use contextra_ports::VectorDeleteMode;
pub use contextra_store::lsm::DurabilityMode;
pub use decay_controller::{AdaptiveDecayController, DecayControllerConfig, DecaySignalInputs};
pub use export::{ ExportCollectionV1, ExportDocumentV1, ExportMemoryV1, ExportRelationV1, SCHEMA_VERSION_V1, };
pub use import::ImportSummary;
pub use background_workers::start_decay_cleanup_worker;
pub use background_workers::{start_expiry_cleanup_worker, start_orphan_cleanup_worker};
pub use backends::Backends;
pub use backends::DefaultBackends;
pub use collection::crud::MAX_SCAN_RESULTS;
pub use collection::maintenance::PercolationConfig;
pub use collection::maintenance::PercolationResult;
pub use collection::query_builder::{HybridQueryBuilder, SearchStrategy, SignalWeights};
pub use collection::{ChunkWrite, Collection, CollectionConfig};
pub use contextra_checkpoint;
pub use contextra_text::Language;
pub use filter::MetadataFilter;
pub use fusion::{ProvenanceRecord, SearchResult, SignalContribution};
pub use contextra_ports::DriftStatusProvider;
pub use contextra_types::DistanceMetric;
pub use serde_json::json;
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |
| `reranking` | `[]` |
| `background-maintenance` | `[]` |
| `graph-connectivity-health` | `["contextra-graph/graph-connectivity-health"]` |
| `entity-extraction` | `[]` |
| `auto-extraction-opt-out` | `[]` |

### Schnittstellen — Public Traits (5)

**`Backends`** — *Baukasten-Vertrag (M3, WP-ENG-1): Assoziiertes Trait-Bündel zur Entkopplung der Engine von konkreten Backend-Implementierungen (`store`, `vector`, `text`).* (`src/backends.rs`)

```rust
pub trait Backends : Send + Sync + 'static {
/// Konkreter Speicher-Backend-Typ (implementiert `StorageEngine`).
    type Storage: StorageEngine;
    /// Konkreter Vektor-Index-Typ (implementiert `VectorIndex`).
    type Vector: VectorIndex;
}
```

**`CompensatingAction`** — *Trait representing an undo operation to be executed during transaction rollback/compensation.* (`src/transaction/compensating_actions.rs`)

```rust
pub trait CompensatingAction : Send + Sync {
fn execute<'a>(&'a self) -> BoxFuture<'a, Result<()>>;
}
```

**`EntityExtractor`** — *Gemeinsamer Trait für alle Entitätsextraktoren in Contextra-Engine.* (`src/extraction/mod.rs`)

```rust
pub trait EntityExtractor : Send + Sync {
/// Extrahiert Wissens-Tripel aus dem übergebenen Freitext.
    fn extract_triples<'a>(
        &'a self,
        text: &'a str,
        generator: Option<&'a dyn LlmTextGenerator>,
        config: &'a EntityExtractionConfig,
    ) -> BoxFuture<'a, Result<Vec<ExtractedTriple>>>;
}
```

**`OrphanCleanupIndex`** — *Abstraction trait over vector indexes capable of connectivity check and rebuild.* (`src/background_workers/config.rs`)

```rust
pub trait OrphanCleanupIndex : Send + Sync {
fn check_connectivity(&self) -> contextra_types::Result<()>;
    fn rebuild(
        &self,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = contextra_types::Result<()>> + Send + '_>>;
}
```

**`WorkflowStep`** — *Trait für zustandslose oder isolierte Workflow-Schritte (Dyn-kompatibel via Pin<Box<dyn Future>>).* (`src/orchestration/mod.rs`)

```rust
pub trait WorkflowStep : Send + Sync {
/// Name oder Bezeichner des Schritts.
    fn name(&self) -> &str;

    /// Führt den Schritt asynchron auf einem Kontext-Objekt aus.
    fn run<'a>(
        &'a self,
        context: &'a mut WorkflowContext,
    ) -> Pin<Box<dyn Future<Output = Result<()>> + Send + 'a>>;
}
```

### Öffentliche Datentypen — Structs (67)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AdaptiveDecayController` | `{ config: DecayControllerConfig, clock: Option<Arc<dyn Clock>>, }` | Adaptive Decay Controller für time-weighted Cache-Eviction mit injizierter Clock. | `src/decay_controller.rs` |
| `AutoExtractionConfig` | `{ /// Laufzeit-Modus fuer die automatische Extraktion (Default: Enabled, bzw. Disabled wenn Feature `auto-extraction-opt-out` aktiv ist). #[serde(default)] pub m… }` | Konfiguration fuer die automatische Entitaetsextraktion beim Einfuegen von Dokumenten. | `src/collection/crud/auto_extraction.rs` |
| `Bm25Scorer` | `{ index: InvertedIndex<S>, }` | Adapter implementing [`TextIndex`] on top of [`InvertedIndex`]. | `src/adapters/text.rs` |
| `CheckpointPinGuard` | `{ storage: &'a S, seq: u64, unpinned: bool, }` | RAII Guard for pinning snapshot checkpoints during search/scan operations. # Note on async Drop Rust does not support native `async Drop`. Therefore,… | `src/collection/search/checkpoint.rs` |
| `ChunkWrite` | `{ /// Dokument-Schlüssel des Chunks. pub id: String, /// Vektor, falls bereits berechnet. pub embedding: Option<Vec<f32>>, /// Metadaten; `source_id` wird beim S… }` | Ein zu schreibender Chunk. `embedding: None` bedeutet `pending` (`D-48`). | `src/collection/crud/document.rs` |
| `ChunkerConfig` | `{ /// Maximum tokens per chunk (soft limit, hard limit is this * 1.2). /// Default: 512 tokens (aligned with standard dense embedding models). pub max_tokens: us… }` | Configuration for the Markdown chunker. | `src/chunker/config.rs` |
| `Collection` | `{ pub(super) name: String, pub(super) prefix: Vec<u8>, pub(super) index: Arc<V>, pub(super) text_index: InvertedIndex<S>, pub(super) graph_index: Arc<CsrGraph>,… }` | # Concurrency & Lock Hierarchy Lock acquisition within `Collection` follows strict ordering to prevent deadlocks: 1. `Collection::kv_locks` (`KvKeyLo… | `src/collection/mod.rs` |
| `CollectionConfig` | `{ /// Configurable backpressure delay in milliseconds when system pressure is Critical. /// Default: Some(50) pub backpressure_delay_ms: Option<u64>, }` | Configuration for a collection. | `src/collection/mod.rs` |
| `CommitLedger` | `{ actions: Vec<Box<dyn CompensatingAction>>, }` | A ledger of compensating actions collected during 2PC, executed in reverse order (LIFO) on failure. | `src/transaction/compensating_actions.rs` |
| `CommunityDetectionConfig` | `{ pub auto_trigger_threshold: u64, }` | Konfiguration für Community-Erkennungs- und Graph-Clustering-Algorithmen. | `src/lib.rs` |
| `CompensateGraphAction` | `{ pub(super) collection: Collection<S, V>, pub(super) doc_ids: Arc<Vec<DocId>>, }` | Dokumentation für `CompensateGraphAction` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `CompensateHnswAction` | `{ pub(super) collection: Collection<S, V>, pub(super) tenant_id: TenantId, pub(super) doc_ids: Arc<Vec<DocId>>, }` | Dokumentation für `CompensateHnswAction` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `CompensateLsmAction` | `{ pub(super) collection: Collection<S, V>, pub(super) doc_ids: Arc<Vec<DocId>>, pub(super) f_keys: Vec<StagedKeyOp>, pub(super) r_keys: Vec<StagedKeyOp>, }` | Dokumentation für `CompensateLsmAction` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `CompensateTextAction` | `{ pub(super) collection: Collection<S, V>, pub(super) doc_ids: Arc<Vec<DocId>>, }` | Dokumentation für `CompensateTextAction` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `Completed` | `(tuple/unit)` | — | `src/orchestration/mod.rs` |
| `Contextra` | `{ storage: Arc<LsmStorage>, next_tx: Arc<AtomicU64>, dimension: usize, config: ContextraConfig, expiry_reaper_interval: std::time::Duration, community_detection_… }` | Zentraler Orchestrator und Einstiegspunkt der Contextra-Engine. | `src/lib.rs` |
| `ContextraConfig` | `{ pub dimension: usize, pub max_elements: usize, pub distance_metric: contextra_types::DistanceMetric, pub encryption_passphrase: Option<String>, /// Maximum RAM… }` | Globale Konfiguration für die Contextra-Engine-Initialisierung. | `src/lib.rs` |
| `ContextraStats` | `{ pub drift_status: String, #[serde(default, skip_serializing_if = "Option::is_none")] pub calibration_ece: Option<f32>, #[serde(default, skip_serializing_if = "… }` | Aggregierte Betriebs- und Belegungsstatistiken der Engine. | `src/lib.rs` |
| `DbTransaction` | `{ pub tx_id: TxId, pub(super) collection: Collection<S, V>, pub(super) staged_forward_keys: Mutex<Vec<StagedKeyOp>>, pub(super) staged_reverse_keys: Mutex<Vec<St… }` | A transaction wrapper that ensures atomic multi-index commits across LSM-Store, HNSW-Index, Text-Index, and Graph-Index. | `src/transaction/db_transaction.rs` |
| `DecayControllerConfig` | `{ /// Sensitivitätskoeffizient für Temperatur. pub kappa: f32, /// Basis-Halbwertszeit in Transaktionszyklen. pub base_half_life_tx: u64, /// Basis-Halbwertszeit… }` | Konfiguration für den Adaptive Decay Controller. | `src/decay_controller.rs` |
| `DecaySignalInputs` | `{ /// Anteil von Tombstones im Index (0.0..1.0). pub tombstone_ratio: f32, /// Inverse Abfragelast (1.0 = idle, 0.0 = überlastet). pub query_load_inverse: f32, /… }` | Inputs für den Adaptive Decay Controller. | `src/decay_controller.rs` |
| `DefaultBackends` | `(tuple/unit)` | Standard-Backends unter Verwendung von LSM-Storage und HNSW-Index. | `src/backends.rs` |
| `DeferredHyperedgeQueue` | `{ inner: Mutex<VecDeque<HyperEdgeId>>, }` | Thread-safe FIFO queue for storing hyperedges whose cascade invalidation was deferred to the background worker due to fan-out limits (H5 / AK-6). | `src/background_workers/hyperedge_worker.rs` |
| `Document` | `{ pub id: String, pub metadata: Option<Value>, }` | Repräsentiert ein Dokument mit eindeutiger ID, Text, Vektoreinbettung und Metadaten. | `src/lib.rs` |
| `Draft` | `(tuple/unit)` | — | `src/orchestration/mod.rs` |
| `EmbeddingFingerprint` | `{ /// Provider bzw. Dialekt, z. B. `ollama` oder `openai`. pub provider: String, /// Modellname. pub model: String, /// Vektordimension. pub dim: usize, /// Ob V… }` | Herkunft der Vektoren einer Collection. | `src/collection/fingerprint.rs` |
| `EngineIoBudget` | `{ normal: StoreIoBudget, boosted: StoreIoBudget, boost: AtomicBool, }` | `IoBudget` used by the erasure worker. | `src/erasure/budget.rs` |
| `EngineServiceContainer` | `{ storage: Arc<S>, vector_index: Arc<V>, text_index: Arc<T>, }` | Service-Container für Dependency Injection in State-Machines und Orchestratoren. | `src/orchestration/mod.rs` |
| `EngineTextTxSource` | `{ storage: Arc<LsmStorage>, next_tx: Arc<AtomicU64>, tenant: TenantId, collection: String, key_prefix: Option<Vec<u8>>, }` | Engine adapter bridging `TextErasure` transactions and LSM version-collapse registration. | `src/erasure/text_tx.rs` |
| `EntityExtractionConfig` | `{ /// Ob Entitätsextraktion aktiviert ist pub enabled: bool, /// Maximale Anzahl von LLM-Aufrufen pro Zyklus / Extraktionsdurchlauf pub max_llm_calls_per_cycle:… }` | Konfiguration für die automatische Entitätsextraktion. | `src/extraction/types.rs` |
| `EntityExtractionConfig` | `{ pub enabled: bool, pub max_llm_calls_per_cycle: usize, pub min_confidence: f32, }` | Dokumentation für `EntityExtractionConfig` im Rahmen der Collection- und Suchabstraktion. | `src/collection/crud/auto_extraction.rs` |
| `EpochCache` | `{ map: Mutex<BTreeMap<K, (u64, V)>>, }` | Cache whose entries are only valid for the gate epoch they were inserted under. | `src/erasure/caches.rs` |
| `EraseHandle` | `{ /// Job identifier; use with `Contextra::erase_status`. pub id: ErasureId, /// Guarantee reached at the time of return (G1 at least, G3 for `AwaitLevel::Purged… }` | Handle returned by `Contextra::erase`. | `src/erasure/types.rs` |
| `EraseOptions` | `{ pub reason: contextra_types::ErasureReason, pub await_level: contextra_types::AwaitLevel, pub policy: Option<contextra_types::ErasurePolicy>, }` | Per-request policy. Defaults to waiting until the read gate is durably active. | `src/erasure/config.rs` |
| `ErasePlanSummary` | `{ /// Number of key rules in the resolved scope. pub rules: u32, /// Number of explicitly named documents (0 for collection/tenant scopes). pub docs: u64, /// Gr… }` | Counts-only summary of an erase plan. Never contains keys (I-12). | `src/erasure/types.rs` |
| `ErasureConfig` | `{ pub coalesce_window: Duration, pub sla: Duration, pub erase_io_share: f32, pub max_units_per_tick: usize, pub retry_backoff: (Duration, Duration), pub quaranti… }` | Scheduling and retry limits for background physical erasure. | `src/erasure/config.rs` |
| `ErasureRuntime` | `{ inner: Arc<ErasureRuntimeInner>, worker: parking_lot::Mutex<Option<JoinHandle<()>>>, }` | Owner handle: starts and stops the worker. | `src/erasure/mod.rs` |
| `ErasureRuntimeInner` | `{ /// Kernel port of the store (K-24). pub kernel: Arc<dyn ErasureKernel>, /// Registered secondary layers. pub registry: parking_lot::RwLock<LayerRegistry>, ///… }` | Shared state of the erasure subsystem. Held behind an `Arc` by the worker and the API. | `src/erasure/mod.rs` |
| `Executing` | `(tuple/unit)` | — | `src/orchestration/mod.rs` |
| `ExportCollectionV1` | `{ /// Name der Collection pub name: String, /// Liste aller Memory-Einträge pub memories: Vec<ExportMemoryV1>, /// Liste aller direkten Graph-Relationen pub rela… }` | Export-Repräsentation einer einzelnen Collection. | `src/export.rs` |
| `ExportDocumentV1` | `{ /// Pflichtfeld für Schema-Migrationen (MUSS "1.0" sein) pub schema_version: String, /// UTC-Zeitstempel der Export-Erstellung (ISO-8601 String) #[serde(defaul… }` | Wurzel-Dokument für den Export aller DB-Collections. | `src/export.rs` |
| `ExportMemoryV1` | `{ /// Eindeutiger Memory-Schlüssel / ID pub id: String, /// Kognitiver Gedächtnistyp (episodic, semantic, procedural, working) #[serde(rename = "type")] pub memo… }` | Export-Repräsentation eines einzelnen Memory-Eintrags. | `src/export.rs` |
| `ExportRelationV1` | `{ /// Quell-Memory ID pub from: String, /// Ziel-Memory ID pub to: String, /// Beziehungs-Label (z.B. "references", "depends_on") pub label: String, }` | Export-Repräsentation einer Graph-Beziehung. | `src/export.rs` |
| `ExtractedTriple` | `{ /// Subjekt der Relation / Entität pub subject: String, /// Prädikat / Relation pub predicate: String, /// Objekt der Relation / Entität pub object: String, //… }` | Extrahiertes Wissens-Tripel (Subjekt, Prädikat, Objekt). | `src/extraction/types.rs` |
| `Failed` | `(tuple/unit)` | — | `src/orchestration/mod.rs` |
| `HybridQueryBuilder` | `{ pub(super) collection: &'a Collection<S, V>, pub(super) text: Option<String>, pub(super) vector: Option<Vec<f32>>, pub(super) k: Option<usize>, pub(super) weig… }` | Fluent query builder for unifying vector, text, graph, and hybrid search operations. | `src/collection/query_builder/builder.rs` |
| `ImportSummary` | `{ /// Anzahl erfolgreich importierter oder aktualisierter Memory-Einträge pub imported_memories: usize, /// Anzahl übersprungener Memory-Einträge pub skipped_mem… }` | Zusammenfassung eines Import-Vorgangs. | `src/import.rs` |
| `JobSched` | `{ /// When the worker first saw the job (start of the coalescing window). pub first_seen: u64, /// `true` if a caller waits for G3: the job is due at `first_seen… }` | Scheduling state of one open job (monotonic nanoseconds of the engine clock). | `src/erasure/driver.rs` |
| `KernelProgress` | `{ /// Kernel receiving the progress records. pub kernel: Arc<dyn ErasureKernel>, /// Job the progress belongs to. pub id: ErasureId, }` | `ProgressSink` that persists layer progress through the kernel (write-ahead). | `src/erasure/adapters.rs` |
| `LayerRegistry` | `{ layers: BTreeMap<(LayerOrder, String), Arc<dyn ErasureLayer>>, }` | Ordered, collection-scoped registry. Replacing a registration is atomic. | `src/erasure/registry.rs` |
| `MarkdownChunker` | `{ config: ChunkerConfig, }` | A deterministic chunker for markdown files respecting structural blocks (headings, code blocks, tables, paragraphs) and UTF-8 safety. | `src/chunker/mod.rs` |
| `ObserverFn` | `(tuple/unit)` | Closure-backed [`ErasureObserver`]. The closure must be fast and non-blocking. | `src/erasure/caches.rs` |
| `OpenIeExtractor` | `(tuple/unit)` | Implementierung des OpenIE-Extraktors hinter `EntityExtractor`. | `src/extraction/mod.rs` |
| `OrphanCleanupBackoffConfig` | `{ /// Initial cooldown duration after the first failed rebuild attempt. pub base_delay: Duration, /// Maximum cooldown cap between rebuild attempts. pub max_dela… }` | Configuration parameters for HNSW index rebuild backoff and failure escalation. | `src/background_workers/config.rs` |
| `PercolationResult` | `{ pub health: Option<f32>, pub rebonding_triggered: bool, pub new_edges_added: usize, }` | — | `src/collection/maintenance.rs` |
| `Prepared` | `(tuple/unit)` | — | `src/orchestration/mod.rs` |
| `RollbackStagedAction` | `{ pub(super) collection: Collection<S, V>, pub(super) tx_id: TxId, }` | Dokumentation für `RollbackStagedAction` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `RuleBasedExtractor` | `(tuple/unit)` | Regelbasierter Entitäts- und Relationsextraktor. | `src/extraction/rule_based.rs` |
| `ScopeConstraint` | `{ /// Explicit set of allowed document IDs (BTreeSet guarantees deterministic ordering). pub allowed_doc_ids: BTreeSet<DocId>, /// Gamma augmentation factor for… }` | Scoping constraint defining an explicit hard-boundary set of allowed document IDs for predicate-agnostic vector search (ACORN-Hard-Boundary, Spec §5.… | `src/collection/query_builder/scope.rs` |
| `ScopeResolverImpl` | `(tuple/unit)` | Pure scope resolver helpers. All generated patterns are physical tenant keys, matching the raw-key view used by the store's erasure kernel. | `src/erasure/resolver.rs` |
| `SignalWeights` | `{ /// Weight for vector similarity signal. pub vector: f32, /// Weight for BM25 text match signal. pub text: f32, /// Weight for graph traversal signal. pub grap… }` | Custom weights for vector, text, and graph signals in hybrid search. | `src/collection/query_builder/weights.rs` |
| `StoredDocument` | `{ pub id: String, pub embedding: Vec<f32>, pub metadata: Option<serde_json::Value>, }` | Dokumentation für `StoredDocument` im Rahmen der Collection- und Suchabstraktion. | `src/collection/mod.rs` |
| `StoredDocumentMeta` | `{ pub id: String, pub metadata: Option<serde_json::Value>, }` | Leichtgewichtige Metadaten (für doc_key, key_type=1) — KEIN Embedding. Wird für DocId-basierte Hydration nach HNSW/BM25-Suche verwendet. | `src/collection/mod.rs` |
| `TokenCancel` | `(tuple/unit)` | `Cancel` port backed by a `tokio_util` token. | `src/erasure/adapters.rs` |
| `ValidityWindow` | `{ /// Start of transaction validity (system time / MVCC). pub tx_valid_from: Option<TxId>, /// End of transaction validity (system time / MVCC, exclusive upper b… }` | Extracted bi-temporal validity window representation for a document or search candidate. | `src/temporal_filter.rs` |
| `WorkflowContext` | `{ data: std::collections::BTreeMap<String, String>, }` | Dynamischer Workflow-Kontext zur Übergabe von Zwischenergebnissen zwischen Schritten. | `src/orchestration/mod.rs` |
| `WorkflowState` | `{ workflow_id: String, steps: Vec<Box<dyn WorkflowStep>>, context: WorkflowContext, completed_steps: usize, error: Option<ContextraError>, _state: PhantomData<St… }` | Typestate-basierte State Machine für Workflows. | `src/orchestration/mod.rs` |

### Öffentliche Datentypen — Enums (9)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `DriveOutcome` | `/// Job reached `Completed`. Completed, /// Sealed, waiting for remaining tainted checkpoints / legal hold. Waiting, /// Retry after the given delay (backoff with jitter). Retry(Duration), /// Cancel…` | Result of one `drive_job` call. | `src/erasure/driver.rs` |
| `EmbeddingBackend` | `Onnx { model_name: String, cache_dir: Option<std::path::PathBuf>, }, None,` | Wählbares Backend zur Berechnung von Text-Embeddings. | `src/lib.rs` |
| `ExtractorMode` | `#[default] OpenIe, RuleBased,` | Modus der Entitätsextraktion (LLM-basiertes OpenIE oder regelbasiert). | `src/extraction/types.rs` |
| `ExtractorMode` | `OpenIe, RuleBased,` | Dokumentation für `ExtractorMode` im Rahmen der Collection- und Suchabstraktion. | `src/collection/crud/auto_extraction.rs` |
| `FilterOp` | `/// Equal to Eq, /// Not equal to Ne, /// Greater than Gt, /// Greater than or equal to Gte, /// Less than Lt, /// Less than or equal to Lte, /// In a set of values In, /// Not in a set of values Not…` | Vergleichsoperationen für Metadaten-Prädikatfilter (z. B. Gleichheit, Größer, Kleiner, Inklusion). | `src/filter.rs` |
| `LayerOrder` | `Text = 10, Graph = 20, Vector = 30, Checkpoint = 40,` | Stable purge order required by the engine's cross-layer dependencies. Text needs the privileged `fw:` reads, graph needs the provenance index in the… | `src/erasure/registry.rs` |
| `MetadataFilter` | `/// A single condition on a metadata field. Condition { field: String, #[allow(deprecated)] op: FilterOp, value: Value, }, /// Logical AND of multiple filters. And(Vec<MetadataFilter>), /// Logical O…` | — | `src/filter.rs` |
| `SearchStrategy` | `/// Reciprocal Rank Fusion (default fusion strategy per ADR-003). Rrf, /// Score-normalized fusion (CombSUM / Z-Score). ScoreNormalized, /// Multi-hop BFS graph traversal strategy. Hops { /// Maximum…` | Strategy for hybrid search and graph signal traversal. | `src/collection/query_builder/strategy.rs` |
| `TenantPolicy` | `/// Non-tenant collection access (`collection(...)`) is allowed (Default / Admin / Single-tenant path). #[default] Optional, /// Non-tenant collection access is forbidden; callers MUST use tenant-sco…` | Tenant isolation enforcement policy. | `src/lib.rs` |

### Typ-Aliase (3)

| Alias | Definition | Beschreibung |
|---|---|---|
| `ConsolidationLauncher` | `type ConsolidationLauncher= Arc< dyn Fn( Arc<Collection<LsmStorage>>, std::time::Duration, usize, tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()> + Send + Sync, >` | Funktions-Typdefinition zum Starten von Wissenskonsolidierungs-Workern. |
| `FusionResult` | `type FusionResult= contextra_rank::SearchResult` | Type alias for search & fusion results in post-retrieval pipelines. |
| `TenantCollectionMap` | `type TenantCollectionMap= ahash::AHashMap< (TenantId, String), Arc<Collection<contextra_store::tenant_codec::TenantScopedStorage<Arc<LsmStorage>>>>, >` | Typdefinition für die mandantenisolierte Collection-Verwaltung. |

### Konstanten (29)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `BACKPRESSURE_LEVEL` | `&str` | Metric name for system backpressure level gauge readings (0.0 = Normal, 1.0 = Elevated, 2.0 = Critical). |
| `CHECKPOINT_DURATION` | `&str` | Metric name for checkpoint operation duration histogram observations. |
| `COMMIT_LATENCY` | `&str` | Metric name for engine commit latency histogram observations. |
| `DECAY_DELETION_THRESHOLD` | `f32` | werden als "vergessen" markiert und gelöscht. |
| `DEFAULT_COMMUNITY_BOOST` | `f32` | Standard community boost factor applied to post-fusion scores for matching community members. |
| `DEFAULT_MIN_RERANK_CANDIDATES` | `usize` | Performs hybrid search combining BM25, vector search, and graph traversal, followed by optional Cross-Encoder reranking. Mindest-Kandidatenpool für C… |
| `DEFAULT_RERANK_POOL_MAX` | `usize` | Default upper cap for pre-reranking candidate pool expansion (200 candidates). Prevents retrieval cost explosion for queries with large `k`. |
| `DEFAULT_RERANK_POOL_MULTIPLIER` | `usize` | Default candidate pool expansion multiplier for Cross-Encoder reranking (10x requested k). Grounded in empirical evaluation from T2-RAGBench (arXiv:2… |
| `DEFAULT_SCAN_LIMIT` | `usize` | Harte Obergrenze für scan()/scan_prefix()-Ergebnisse, falls kein explizites `limit` übergeben wird. Verhindert unbeabsichtigten Vollscan bei generisc… |
| `HARD_SCAN_CEILING` | `usize` | Harte Obergrenze für den maximal erlaubten `limit`-Parameter in scan() und scan_prefix(). Verhindert unbegrenzte Materialisierung im Speicher selbst… |
| `INSERT_LATENCY` | `&str` | Metric name for document insert operation duration histogram observations. |
| `MAX_DEFERRED_HYPEREDGES_PER_TICK` | `usize` | Maximum number of deferred hyperedges processed in a single worker tick. |
| `MAX_EXPIRED_PER_TICK` | `usize` | Maximum number of expired documents processed in a single expiry cleanup tick. |
| `MAX_EXTRACTED_TRIPLES` | `usize` | Maximale Anzahl extrahierter Tripel pro Durchlauf. |
| `MAX_EXTRACTION_TEXT_LENGTH` | `usize` | Maximale zulässige Eingabelänge in Zeichen für die regelbasierte Extraktion. |
| `MAX_FILTER_DEPTH` | `usize` | Maximale Rekursionstiefe für verschachtelte Filterausdrücke (Schutz vor Stack Overflow). |
| `MAX_FILTER_NODES` | `usize` | Maximale Anzahl von Filterknoten (Schutz vor DoS / unbeschränkter Allokation). |
| `MAX_IMPORT_COLLECTIONS` | `usize` | Maximum allowable collections in an import document (bounded resource principle). |
| `MAX_ORPHANS_PER_TICK` | `usize` | Maximum number of orphan transactions processed in a single worker tick to avoid starving foreground operations. |
| `MAX_OVERFETCH_SCAN` | `usize` | Upper bound scan limit for adaptive candidate overfetching. |
| `MAX_SCAN_RESULTS` | `usize` | Alias for backwards compatibility with earlier MAX_SCAN_RESULTS references. |
| `OVERFETCH_FACTOR` | `usize` | Standard overfetch factor applied to candidate limits before fusion to balance OOM protection and recall. |
| `OVERFETCH_STAGE_MULTIPLIERS` | `[usize` | Named overfetch stage multipliers for adaptive candidate overfetching (Spec v17 §6.5). |
| `REAPER_DOCS_REAPED` | `&str` | Metric name for expired or decayed document reaper count observations. |
| `REBUILD_DURATION` | `&str` | Metric name for index rebuild duration histogram observations. |
| `SCHEMA_VERSION_V1` | `&str` | Aktuelle Schema-Version für das JSON Export-Format. |
| `SEARCH_LATENCY_GRAPH` | `&str` | Reserved metric name for graph signal search latency observations. |
| `SEARCH_LATENCY_TEXT` | `&str` | Reserved metric name for text signal search latency observations. |
| `SEARCH_LATENCY_VECTOR` | `&str` | Reserved metric name for vector signal search latency observations. |

### Öffentliche Funktionen (356)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn new(storage: Arc<S>, namespace: &str) -> Self` | Creates a new `Bm25Scorer` with the given storage and namespace. | `src/adapters/text.rs` |
| `pub fn calculate_rebuild_cooldown( consecutive_failures: u32, base_delay: Duration, max_delay: Duration, ) -> Duration` | Helper calculating exponential backoff cooldown given consecutive failures. | `src/background_workers/config.rs` |
| `pub async fn erasure_worker_loop(rt: Arc<ErasureRuntimeInner>, cancel: CancellationToken)` | Worker body (spawned by `ErasureRuntime::start` on the engine's task tracker). | `src/background_workers/erasure_worker.rs` |
| `pub fn start_erasure_worker( rt: Arc<ErasureRuntimeInner>, cancel: CancellationToken, ) -> JoinHandle<()>` | Spawns the worker as a free-standing task (tests, embedders without a task tracker). | `src/background_workers/erasure_worker.rs` |
| `pub fn start_decay_cleanup_worker<S: StorageEngine, V: VectorIndex>( collection: Arc<Collection<S, V>>, decay_config: DecayControllerConfig, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>` | Starts a background task for decay-controller-driven importance-score eviction. Nur aktiv wenn `background-maintenance` Feature-Flag gesetz… | `src/background_workers/expiry_workers.rs` |
| `pub fn start_expiry_cleanup_worker<S: StorageEngine>( collection: Arc<Collection<S>>, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>` | Starts a background task to periodically clean up expired documents with TTL. | `src/background_workers/expiry_workers.rs` |
| `pub async fn drain_up_to(&self, max: usize) -> Vec<HyperEdgeId>` | Drains up to `max` hyperedge IDs from the front of the queue (FIFO). | `src/background_workers/hyperedge_worker.rs` |
| `pub async fn enqueue(&self, ids: impl IntoIterator<Item = HyperEdgeId>)` | Enqueues hyperedge IDs for deferred background tombstoning. | `src/background_workers/hyperedge_worker.rs` |
| `pub fn new() -> Self` | Creates a new empty `DeferredHyperedgeQueue`. | `src/background_workers/hyperedge_worker.rs` |
| `pub fn start_hyperedge_cascade_deferred_worker<S: StorageEngine>( collection: Arc<Collection<S>>, queue: Arc<DeferredHyperedgeQueue>, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>` | Starts a background task to process deferred hyperedge tombstones. | `src/background_workers/hyperedge_worker.rs` |
| `pub fn reap_orphans_step<T: Clone + Send + Sync + 'static>( buffer: &TxBuffer<T>, limit: usize, ) -> Vec<contextra_types::TxId>` | Performs a single synchronous step of orphan transaction reaping. | `src/background_workers/orphan_workers.rs` |
| `pub fn start_orphan_cleanup_worker<T: Clone + Send + Sync + 'static>( buffer: Arc<TxBuffer<T>>, hnsw_index: Arc<contextra_vector::hnsw::HnswIndex>, interval: Duration, cancel_token: tokio_util::sync::CancellationToken, ) -> tokio::task::JoinHandle<()>` | Starts a background task to periodically clean up orphan transactions. This worker handles the cleanup of transactions that have exceeded t… | `src/background_workers/orphan_workers.rs` |
| `pub fn start_orphan_cleanup_worker_with_config< T: Clone + Send + Sync + 'static, I: OrphanCleanupIndex + 'static, >( buffer: Arc<TxBuffer<T>>, hnsw_index: Arc<I>, interval: Duration, backoff_config: OrphanCleanupBackoffConfig, cancel_token: tokio_util::sync:…` | Starts a background task to periodically clean up orphan transactions and manage HNSW rebuilds with exponential backoff. | `src/background_workers/orphan_workers.rs` |
| `pub fn estimate_tokens(text: &str) -> usize` | Schätzt die Token-Anzahl eines Textes mit heuristischen Regeln. | `src/chunker/estimate.rs` |
| `pub fn chunk(&self, doc_id: DocId, markdown: &str) -> Vec<ContextChunk>` | Chunks a Markdown document into semantically coherent pieces. | `src/chunker/mod.rs` |
| `pub fn new(config: ChunkerConfig) -> Self` | Creates a new MarkdownChunker with the given configuration. | `src/chunker/mod.rs` |
| `pub fn with_defaults() -> Self` | Creates a new MarkdownChunker with default configuration. | `src/chunker/mod.rs` |
| `pub fn chunk_text(text: &str, chunk_size: usize) -> Vec<&str>` | Segmentiert Text in Abschnitte bis zur Maximallänge ohne Überlappung. | `src/chunker/windows.rs` |
| `pub fn chunk_text_with_overlap(text: &str, window_chars: usize, overlap_chars: usize) -> Vec<&str>` | Erzeugt überlappende Text-Chunks mit definierter Fenstergröße und Überlappung. | `src/chunker/windows.rs` |
| `pub fn auto_extraction_config( &self, ) -> Option<(Arc<dyn LlmTextGenerator>, AutoExtractionConfig)>` | Returns the configured auto extraction generator and config, if present. | `src/collection/crud/auto_extraction.rs` |
| `pub fn auto_extraction_config_with_extractor( &self, ) -> Option<( Arc<dyn LlmTextGenerator>, AutoExtractionConfig, ExtractorMode, )>` | Returns the configured auto extraction generator, config, and extractor mode. | `src/collection/crud/auto_extraction.rs` |
| `pub fn is_enabled(&self) -> bool` | Prueft, ob die automatische Extraktion unter Beruecksichtigung aller Abschaltwege aktiv ist. Precedence / Abschaltkette: 1. Compile-Zeit fe… | `src/collection/crud/auto_extraction.rs` |
| `pub fn new(mode: AutoExtractionMode) -> Self` | Erstellt eine neue `AutoExtractionConfig` mit dem angegebenen Modus. | `src/collection/crud/auto_extraction.rs` |
| `pub fn set_auto_extraction( &self, generator: Arc<dyn LlmTextGenerator>, config: AutoExtractionConfig, )` | Sets or updates the auto extraction generator and config for this collection. | `src/collection/crud/auto_extraction.rs` |
| `pub fn set_auto_extraction_config(&self, config: AutoExtractionConfig)` | Sets or updates auto extraction without an external LLM generator (suitable for RuleBased mode). | `src/collection/crud/auto_extraction.rs` |
| `pub fn set_auto_extraction_with_mode( &self, generator: Arc<dyn LlmTextGenerator>, config: AutoExtractionConfig, extractor_mode: ExtractorMode, )` | Sets or updates auto extraction with an explicit extractor mode. | `src/collection/crud/auto_extraction.rs` |
| `pub fn with_auto_extraction( self, generator: Arc<dyn LlmTextGenerator>, config: AutoExtractionConfig, ) -> Self` | Configures auto extraction with an LLM generator and config (builder pattern). | `src/collection/crud/auto_extraction.rs` |
| `pub fn with_mode(mut self, mode: AutoExtractionMode) -> Self` | Setzt den Laufzeit-Modus (Builder Pattern). | `src/collection/crud/auto_extraction.rs` |
| `pub async fn delete(&self, id: &str) -> Result<()>` | Deletes a document from the collection by its ID. | `src/collection/crud/delete.rs` |
| `pub async fn delete_op( &self, db_tx: &mut crate::transaction::DbTransaction<S, V>, id: &str, ) -> Result<()>` | Dokumentation für `delete_op` im Rahmen der Collection- und Suchabstraktion. | `src/collection/crud/delete.rs` |
| `pub async fn delete_document(&self, source_id: &str) -> Result<usize>` | Löscht ein Quelldokument samt aller Chunks in einer Transaktion. Liefert die Anzahl entfernter Schlüssel; `0` heißt: nichts vorhanden. | `src/collection/crud/document.rs` |
| `pub async fn document_chunk_ids(&self, source_id: &str) -> Result<Vec<String>>` | Alle gespeicherten Schlüssel, die zum Quelldokument `source_id` gehören. | `src/collection/crud/document.rs` |
| `pub async fn replace_document(&self, source_id: &str, chunks: &[ChunkWrite]) -> Result<()>` | Schreibt alle Chunks eines Quelldokuments und entfernt nicht mehr vorhandene in einer Transaktion: entweder der neue Stand vollständig oder… | `src/collection/crud/document.rs` |
| `pub async fn complete_pending( &self, id: &str, expected: &serde_json::Map<String, serde_json::Value>, embedding: &[f32], ) -> Result<bool>` | — | `src/collection/crud/insert.rs` |
| `pub async fn insert( &self, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>` | Inserts a document with an embedding and optional metadata. | `src/collection/crud/insert.rs` |
| `pub async fn insert_many( &self, docs: &[(String, Vec<f32>, Option<serde_json::Value>)], ) -> Result<()>` | Inserts multiple documents in a single atomic transaction under key-granular locks. | `src/collection/crud/insert.rs` |
| `pub async fn insert_op( &self, db_tx: &crate::transaction::DbTransaction<S, V>, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>` | Dokumentation für `insert_op` im Rahmen der Collection- und Suchabstraktion. | `src/collection/crud/insert.rs` |
| `pub async fn insert_pending( &self, id: &str, metadata: serde_json::Map<String, serde_json::Value>, ) -> Result<()>` | — | `src/collection/crud/insert.rs` |
| `pub async fn insert_text_only( &self, id: &str, text: &str, mut metadata: Option<serde_json::Value>, ) -> Result<()>` | Inserts a text document, automatically generating its embedding. | `src/collection/crud/insert.rs` |
| `pub async fn insert_typed( &self, id: &str, embedding: &[f32], memory_type: contextra_types::MemoryType, metadata: Option<serde_json::Value>, ) -> Result<()>` | Speichert ein Dokument mit expliziter kognitiver Gedächtnisklassifikation. | `src/collection/crud/insert.rs` |
| `pub async fn insert_with_ttl( &self, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ttl_committed_ops: u64, ) -> Result<()>` | Inserts a document with a Sequence-based Time-To-Live (TTL in committed ops). | `src/collection/crud/insert.rs` |
| `pub async fn pending_documents( &self, limit: usize, ) -> Result<Vec<(String, serde_json::Map<String, serde_json::Value>)>>` | Bis zu `limit` Dokumente ohne Vektor, als `(id, metadata)`. | `src/collection/crud/insert.rs` |
| `pub async fn upsert( &self, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>` | Upserts a document (inserts if missing, updates if exists) atomically. | `src/collection/crud/insert.rs` |
| `pub async fn upsert_many( &self, docs: &[(String, Vec<f32>, Option<serde_json::Value>)], ) -> Result<()>` | Upserts multiple documents in a single transaction. | `src/collection/crud/insert.rs` |
| `pub async fn upsert_text_only( &self, id: &str, text: &str, mut metadata: Option<serde_json::Value>, ) -> Result<()>` | Upserts a text document, automatically generating its embedding. | `src/collection/crud/insert.rs` |
| `pub async fn get_kv(&self, id: &str) -> Result<Option<serde_json::Value>>` | Retrieves a key-value entry directly from LSM storage. | `src/collection/crud/kv.rs` |
| `pub async fn put_kv(&self, id: &str, value: &serde_json::Value) -> Result<()>` | Stores a non-vector key-value entry directly in LSM storage without touching vector, text, or graph indices. | `src/collection/crud/kv.rs` |
| `pub async fn put_kv_if_absent(&self, id: &str, value: &serde_json::Value) -> Result<()>` | Stores a non-vector key-value entry directly in LSM storage only if the key does not already exist. Returns `ContextraError::Conflict` if t… | `src/collection/crud/kv.rs` |
| `pub async fn get_links( &self, doc_id: DocId, ) -> Result<Vec<contextra_types::domain::MemoryLink>>` | Retrieves all links for a given document. | `src/collection/crud/links.rs` |
| `pub async fn link_memories( &self, from: DocId, to: DocId, relation: contextra_types::domain::LinkRelation, ) -> Result<()>` | — | `src/collection/crud/links.rs` |
| `pub async fn unlink_memories( &self, from: DocId, to: DocId, relation: contextra_types::domain::LinkRelation, ) -> Result<()>` | Entfernt den Link `from -> to`. Nur dies hebt eine Verdrängung auf (`E-53`); beim Verdrängen tombstonete Graph-Kanten werden dadurch nicht… | `src/collection/crud/links.rs` |
| `pub async fn get(&self, id: &str) -> Result<Option<crate::Document>>` | Retrieves a document by its user-provided string ID. | `src/collection/crud/read.rs` |
| `pub async fn get_at_seq_tracked( &self, tx: TxId, id: &str, max_seq: u64, ) -> Result<Option<StoredDocument>>` | Fetches a document snapshot bounded by `seq` and tracks the read in `tx`'s `ReadSet`. | `src/collection/crud/read.rs` |
| `pub async fn get_at_snapshot(&self, id: &str, seq_no: u64) -> Result<Option<crate::Document>>` | Retrieves a document at a specific snapshot point. | `src/collection/crud/read.rs` |
| `pub async fn get_doc_tx(&self, doc_id: DocId) -> Result<Option<TxId>>` | Returns the latest transaction ID for a document (via `updated_at_tx` or `created_at_tx`). | `src/collection/crud/read.rs` |
| `pub async fn get_tracked(&self, tx: TxId, id: &str) -> Result<Option<StoredDocument>>` | Fetches a document by user ID and tracks the read in the active transaction's `ReadSet`. | `src/collection/crud/read.rs` |
| `pub async fn scan( &self, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: Option<usize>, ) -> Result<Vec<(String, serde_json::Value)>>` | Performs a range scan of documents in the collection. | `src/collection/crud/read.rs` |
| `pub async fn scan_prefix( &self, prefix: &str, limit: Option<usize>, ) -> Result<Vec<(String, serde_json::Value)>>` | Scans documents in the collection that match a given key prefix. Caps maximum results to `MAX_SCAN_RESULTS_DEFAULT` to protect against unbo… | `src/collection/crud/read.rs` |
| `pub async fn snapshot_seq(&self) -> Result<u64>` | — | `src/collection/crud/read.rs` |
| `pub async fn update( &self, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>` | Updates an existing document in the collection. | `src/collection/crud/update.rs` |
| `pub async fn update_op( &self, db_tx: &crate::transaction::DbTransaction<S, V>, id: &str, embedding: &[f32], metadata: Option<serde_json::Value>, ) -> Result<()>` | Dokumentation für `update_op` im Rahmen der Collection- und Suchabstraktion. | `src/collection/crud/update.rs` |
| `pub async fn bind_fingerprint(&self, offered: &EmbeddingFingerprint) -> Result<()>` | Wie [`Self::check_fingerprint`], schreibt `offered` aber beim ersten Mal fest. | `src/collection/fingerprint.rs` |
| `pub async fn check_fingerprint(&self, offered: &EmbeddingFingerprint) -> Result<()>` | Prüft `offered` gegen Dimension und gespeicherten Fingerprint, ohne zu schreiben. # Errors [`ContextraError::ModelMismatch`] bei jeder Abwe… | `src/collection/fingerprint.rs` |
| `pub async fn fingerprint(&self) -> Result<Option<EmbeddingFingerprint>>` | Festgeschriebener Fingerprint; `None` vor der ersten Einfügung mit Vektor. | `src/collection/fingerprint.rs` |
| `pub async fn lock_for<'a>(&'a self, key: &str) -> KeyGuard<'a>` | Dokumentation für `lock_for` im Rahmen der Collection- und Suchabstraktion. | `src/collection/kv_lock.rs` |
| `pub async fn lock_many_sorted<'a>( &'a self, keys: impl IntoIterator<Item = &'a str>, ) -> Vec<KeyGuard<'a>>` | Locks multiple shards in ascending shard index order to prevent deadlocks across operations. Deduplicates by lock shard index to prevent se… | `src/collection/kv_lock.rs` |
| `pub async fn lock_shard<'a>(&'a self, idx: usize) -> KeyGuard<'a>` | Dokumentation für `lock_shard` im Rahmen der Collection- und Suchabstraktion. | `src/collection/kv_lock.rs` |
| `pub fn new() -> Self` | Dokumentation für `new` im Rahmen der Collection- und Suchabstraktion. | `src/collection/kv_lock.rs` |
| `pub fn shard_idx(&self, key: &str) -> usize` | Dokumentation für `shard_idx` im Rahmen der Collection- und Suchabstraktion. | `src/collection/kv_lock.rs` |
| `pub fn sorted_unique_shards<'a>( keys: impl IntoIterator<Item = &'a str>, shard_count: usize, hasher: &ahash::RandomState, ) -> Vec<usize>` | Pure, synchronous function to map string keys to unique shard indices in ascending order. Deduplicates shard indices to prevent self-deadlo… | `src/collection/kv_lock.rs` |
| `pub fn try_lock_for<'a>(&'a self, key: &str) -> Option<KeyGuard<'a>>` | Dokumentation für `try_lock_for` im Rahmen der Collection- und Suchabstraktion. | `src/collection/kv_lock.rs` |
| `pub fn try_lock_shard<'a>(&'a self, idx: usize) -> Option<KeyGuard<'a>>` | — | `src/collection/kv_lock.rs` |
| `pub async fn drop_collection(&self) -> Result<()>` | Validates that this collection may be dropped. Physical removal is **not** done here any more (K-44): tombstoning prefixes left HNSW, graph… | `src/collection/maintenance.rs` |
| `pub async fn evict_decayed_chunks( &self, decay_controller: &AdaptiveDecayController, max_per_tick: usize, ) -> Result<usize>` | Führt einen Importance-Score-Sweep via Adaptive Decay Controller durch. Evictet Chunks deren effective_score unter eviction_threshold liegt… | `src/collection/maintenance.rs` |
| `pub async fn get_communities_batch( &self, entity_ids: &[EntityId], ) -> Result<std::collections::HashMap<EntityId, u64>>` | — | `src/collection/maintenance.rs` |
| `pub async fn get_community(&self, entity_id: EntityId) -> Result<Option<u64>>` | Retrieves the persisted community ID for a given entity. | `src/collection/maintenance.rs` |
| `pub async fn reap_expired_documents(&self, max_expired: usize) -> Result<usize>` | Rebuilds the HNSW index from storage. Scans the collection for documents with expired sequence-based TTLs and deletes them in batches. | `src/collection/maintenance.rs` |
| `pub async fn repair(&self) -> Result<()>` | Repairs the index by re-syncing with the storage. Scans the storage for any documents that are missing from the index and reconciles them.… | `src/collection/maintenance.rs` |
| `pub async fn run_community_detection(&self) -> Result<Vec<CommunityAssignment>>` | Runs Leiden Community Detection on the collection's graph index and persists the resulting assignments in storage using TxId allocation. | `src/collection/maintenance.rs` |
| `pub async fn run_community_detection_with_config( &self, config: &CommunityDetectionConfig, ) -> Result<Vec<CommunityAssignment>>` | Runs Leiden Community Detection with custom configuration and persists the resulting assignments in storage using TxId allocation. | `src/collection/maintenance.rs` |
| `pub async fn run_percolation_check( &self, config: &contextra_graph::percolation::PercolationConfig, ) -> Result<PercolationResult>` | Überprüft die Perkolations-Gesundheit des Wissensgraphen und löst bei Unterschreitung des Schwellenwerts automatisch einen Re-Bonding-Pass… | `src/collection/maintenance.rs` |
| `pub async fn stats(&self) -> Result<contextra_ports::VectorIndexStats>` | Returns statistics for the collection's vector index. | `src/collection/maintenance.rs` |
| `pub async fn trigger_expiry_cleanup(&self) -> Result<usize>` | Scans the collection for documents with expired TTLs or decayed importance scores and deletes them. Reads `created_at_ms` (or `timestamp_ms… | `src/collection/maintenance.rs` |
| `pub async fn update_document_importance( &self, doc_id: &str, importance_score: f32, model_id: &str, ) -> Result<()>` | Aktualisiert den Importance-Score sowie die Provenance (Modell-ID) in den Metadaten. Diese Funktion entkoppelt die LLM-Bewertung (die z.B.… | `src/collection/maintenance.rs` |
| `pub fn clock(&self) -> Arc<dyn Clock>` | Returns a cloned reference to the injected clock. | `src/collection/mod.rs` |
| `pub fn community_detection_trigger_threshold(&self) -> u64` | Returns the configured mutation threshold for auto-triggered community detection. | `src/collection/mod.rs` |
| `pub fn compute_default_importance(text_opt: Option<&str>) -> contextra_types::ImportanceScore` | Computes a non-LLM heuristic baseline importance score based on text length and character entropy. | `src/collection/mod.rs` |
| `pub fn config(&self) -> CollectionConfig` | Returns a copy of the current collection configuration. | `src/collection/mod.rs` |
| `pub fn consolidation_in_progress(&self) -> Arc<AtomicBool>` | Returns a reference handle to the collection's consolidation lock flag. | `src/collection/mod.rs` |
| `pub fn dimension(&self) -> usize` | Returns the vector dimension for this collection. | `src/collection/mod.rs` |
| `pub fn embedder(&self) -> Option<Arc<dyn TextEmbeddingEngine>>` | Returns a clone of the configured embedder engine, if set. | `src/collection/mod.rs` |
| `pub fn ensure_importance_metadata( metadata: &mut Option<serde_json::Value>, tx: TxId, text_opt: Option<&str>, )` | Ensures document metadata contains a valid `MemoryImportance` JSON payload. | `src/collection/mod.rs` |
| `pub fn extract_effective_importance(metadata: &Option<serde_json::Value>, now_tx: TxId) -> f32` | Extracts the effective importance score of a document at a given transaction ID. | `src/collection/mod.rs` |
| `pub fn graph_index(&self) -> Arc<CsrGraph>` | Returns the CSR graph index for this collection. | `src/collection/mod.rs` |
| `pub fn graph_port(&self) -> Arc<dyn contextra_ports::GraphIndex>` | Returns the abstract graph index port for this collection (M3 Trait-Decoupling). | `src/collection/mod.rs` |
| `pub async fn is_empty(&self) -> bool` | Returns true if the collection is empty. | `src/collection/mod.rs` |
| `pub async fn len(&self) -> usize` | Returns the number of documents in the collection. | `src/collection/mod.rs` |
| `pub async fn load_index(&self) -> Result<()>` | Performs a range scan of documents in the collection. | `src/collection/mod.rs` |
| `pub async fn load_text_stats(&self) -> Result<()>` | Loads text index statistics from storage. | `src/collection/mod.rs` |
| `pub fn metrics_sink(&self) -> Arc<dyn MetricsSink>` | Returns a cloned reference to the active metrics sink. | `src/collection/mod.rs` |
| `pub async fn migrate_doc_keys_v1(&self) -> Result<u64>` | Migrates old doc_keys (with Embedding) to new doc_keys (only Metadata). Safe to call multiple times (idempotent). | `src/collection/mod.rs` |
| `pub fn mutations_since_community_detection(&self) -> u64` | Returns the number of graph mutations since the last community detection execution. | `src/collection/mod.rs` |
| `pub fn name(&self) -> &str` | Returns the name of the collection. | `src/collection/mod.rs` |
| `pub fn namespaced_key(&self, key: &[u8], key_type: u8) -> Vec<u8>` | Internal helper to generate namespaced keys. key_type: 0 = user key, 1 = docid mapping, 2 = relationship, 4 = system/community, 5 = superse… | `src/collection/mod.rs` |
| `pub fn new( name: String, storage: Arc<S>, index: Arc<V>, graph_index: Arc<CsrGraph>, next_tx: Arc<AtomicU64>, dimension: usize, language: Language, ) -> Self` | Creates a new `Collection` instance with explicit language configuration. The `language` parameter controls the BM25 tokenizer. Use `Langua… | `src/collection/mod.rs` |
| `pub fn set_clock(&self, clock: Arc<dyn Clock>)` | Sets or overrides the clock implementation. | `src/collection/mod.rs` |
| `pub fn set_community_detection_trigger_threshold(&self, threshold: u64)` | Sets the mutation threshold for auto-triggered community detection (0 = disabled). | `src/collection/mod.rs` |
| `pub fn set_config(&self, config: CollectionConfig)` | Sets or updates the collection configuration. | `src/collection/mod.rs` |
| `pub async fn set_embedder(&self, embedder: Arc<dyn TextEmbeddingEngine>) -> Result<()>` | Configures the text embedder for this collection. | `src/collection/mod.rs` |
| `pub fn set_metrics_sink(&self, metrics: Arc<dyn MetricsSink>)` | Sets or overrides the metrics sink implementation. | `src/collection/mod.rs` |
| `pub fn set_pressure_receiver( &self, pressure_rx: tokio::sync::watch::Receiver<contextra_store::SystemPressure>, )` | Sets or overrides the pressure receiver channel. | `src/collection/mod.rs` |
| `pub fn storage(&self) -> &Arc<S>` | Returns a reference to the underlying storage engine. | `src/collection/mod.rs` |
| `pub fn user_key_prefix(&self) -> Vec<u8>` | Returns the namespaced prefix for user document keys in this collection. | `src/collection/mod.rs` |
| `pub fn vector_index(&self) -> &Arc<V>` | Returns a reference to the vector index of this collection. | `src/collection/mod.rs` |
| `pub fn with_clock(self, clock: Arc<dyn Clock>) -> Self` | Sets or overrides the clock implementation (builder version). | `src/collection/mod.rs` |
| `pub fn with_community_detection_trigger_threshold(self, threshold: u64) -> Self` | Builder method to set the mutation threshold for auto-triggered community detection (0 = disabled). | `src/collection/mod.rs` |
| `pub fn with_config(self, config: CollectionConfig) -> Self` | Sets or updates the collection configuration. | `src/collection/mod.rs` |
| `pub fn with_embedder(self, embedder: Arc<dyn TextEmbeddingEngine>) -> Self` | Sets the text embedder for this collection (consuming version). | `src/collection/mod.rs` |
| `pub fn with_hnsw( name: String, storage: Arc<S>, index: Arc<HnswIndex>, graph_index: Arc<CsrGraph>, next_tx: Arc<AtomicU64>, dimension: usize, language: Language, ) -> Self` | Convenience constructor for creating a `Collection` with `HnswIndex`. | `src/collection/mod.rs` |
| `pub fn with_metrics_sink(self, metrics: Arc<dyn MetricsSink>) -> Self` | Sets or overrides the metrics sink implementation (builder version). | `src/collection/mod.rs` |
| `pub fn with_pressure_receiver( self, pressure_rx: tokio::sync::watch::Receiver<contextra_store::SystemPressure>, ) -> Self` | Sets or overrides the pressure receiver channel. | `src/collection/mod.rs` |
| `pub fn anchor_entities(mut self, anchors: impl IntoIterator<Item = EntityId>) -> Self` | Sets anchor seed entities for graph traversal signal. | `src/collection/query_builder/builder.rs` |
| `pub fn anchors(self, anchors: impl IntoIterator<Item = EntityId>) -> Self` | Alias for `.anchor_entities()`. | `src/collection/query_builder/builder.rs` |
| `pub fn current_tx(mut self, tx: contextra_types::TxId) -> Self` | Sets current system transaction ID for temporal validity filtering (Post-RRF, Pre-Reranking). | `src/collection/query_builder/builder.rs` |
| `pub fn embedding(mut self, embedding: impl AsRef<[f32]>) -> Self` | Sets dense vector query embedding. | `src/collection/query_builder/builder.rs` |
| `pub fn filter(mut self, filter: FilterExpr) -> Self` | Sets metadata expression filter (`FilterExpr`). | `src/collection/query_builder/builder.rs` |
| `pub fn filter_fn(mut self, f: impl Fn(DocId) -> bool + Send + Sync + 'static) -> Self` | Sets custom filter predicate function for vector search candidates. | `src/collection/query_builder/builder.rs` |
| `pub fn fusion_strategy(mut self, strategy: impl Into<SignalFusionStrategies>) -> Self` | Sets search fusion strategy per signal or globally (`FusionStrategy` or `SignalFusionStrategies`). | `src/collection/query_builder/builder.rs` |
| `pub fn fusion_weights(mut self, weights: FusionWeights) -> Self` | Sets custom signal fusion weights directly using `FusionWeights`. | `src/collection/query_builder/builder.rs` |
| `pub fn include_provenance(mut self, include: bool) -> Self` | Sets whether to calculate and attach ProvenanceRecord to output results. | `src/collection/query_builder/builder.rs` |
| `pub fn include_superseded(mut self, include: bool) -> Self` | Sets whether to include superseded documents (Post-RRF Supersedes Displacement, ADR-038). | `src/collection/query_builder/builder.rs` |
| `pub fn k(mut self, k: usize) -> Self` | Sets top-k maximum result count. | `src/collection/query_builder/builder.rs` |
| `pub fn memory_type_filter(mut self, types: impl IntoIterator<Item = MemoryType>) -> Self` | Sets cognitive memory type filter (Pre-RRF filter). | `src/collection/query_builder/builder.rs` |
| `pub fn memory_types(self, types: impl IntoIterator<Item = MemoryType>) -> Self` | Alias for `.memory_type_filter()`. | `src/collection/query_builder/builder.rs` |
| `pub fn metadata_filter(mut self, filter: MetadataFilter) -> Self` | Sets legacy metadata filter (`MetadataFilter`). | `src/collection/query_builder/builder.rs` |
| `pub fn new(collection: &'a Collection<S, V>) -> Self` | Creates a new `HybridQueryBuilder` for a given `Collection`. | `src/collection/query_builder/builder.rs` |
| `pub fn on_signal_failure(mut self, policy: SignalFailurePolicy) -> Self` | Sets signal failure policy (`Fail` or `Degrade`). Spec v17 §6.5: `Fail` (default) fails the entire query if any signal fails. `Degrade` ski… | `src/collection/query_builder/builder.rs` |
| `pub fn query(&self) -> HybridQueryBuilder<'_, S, V>` | Recommended unified entrypoint for search queries using fluent `HybridQueryBuilder`. | `src/collection/query_builder/builder.rs` |
| `pub fn query_config(mut self, query: &contextra_types::HybridQuery) -> Self` | Configures builder options from an existing `HybridQuery` struct. | `src/collection/query_builder/builder.rs` |
| `pub fn query_timestamp(mut self, timestamp: u64) -> Self` | Sets query business timestamp for temporal validity filtering (Post-RRF, Pre-Reranking). | `src/collection/query_builder/builder.rs` |
| `pub fn rerank_pool_max(mut self, max: usize) -> Self` | Sets the upper cap for pre-reranking candidate pool expansion. Default: 200 (`DEFAULT_RERANK_POOL_MAX`), capping pre-retrieval pool size fo… | `src/collection/query_builder/builder.rs` |
| `pub fn rerank_pool_multiplier(mut self, multiplier: usize) -> Self` | Sets the candidate pool multiplier for pre-reranking candidate expansion. Default: 10 (`DEFAULT_RERANK_POOL_MULTIPLIER`), yielding ~100 can… | `src/collection/query_builder/builder.rs` |
| `pub fn reranker(mut self, reranker: &'a (dyn Reranker + 'a)) -> Self` | Sets optional CrossEncoder reranker for post-retrieval ranking. | `src/collection/query_builder/builder.rs` |
| `pub fn same_community_as(mut self, entity_id: EntityId) -> Self` | Sets target entity for community context boosting/filtering. | `src/collection/query_builder/builder.rs` |
| `pub fn seq(mut self, seq_no: u64) -> Self` | Sets snapshot sequence number for MVCC snapshot-isolated queries. | `src/collection/query_builder/builder.rs` |
| `pub fn strategy(mut self, strategy: impl Into<SearchStrategy>) -> Self` | Sets hybrid search / graph traversal strategy. | `src/collection/query_builder/builder.rs` |
| `pub fn text(mut self, text: impl Into<String>) -> Self` | Sets full-text search query string. | `src/collection/query_builder/builder.rs` |
| `pub fn valid_as_of(mut self, timestamp: u64) -> Self` | Sets historical point-in-time "as-of" timestamp for temporal validity filtering (Post-RRF, Pre-Reranking). | `src/collection/query_builder/builder.rs` |
| `pub fn vector(self, vector: impl AsRef<[f32]>) -> Self` | Alias for `.embedding()` to specify dense vector query embedding. | `src/collection/query_builder/builder.rs` |
| `pub fn weights<W>(mut self, weights: W) -> Self where W: TryInto<FusionWeights, Error = contextra_types::ContextraError>,` | Sets custom signal fusion weights using `SignalWeights` or `FusionWeights`. | `src/collection/query_builder/builder.rs` |
| `pub fn with_metrics_sink(mut self, sink: Arc<dyn MetricsSink>) -> Self` | Configures an optional metrics sink for search signal latency instrumentation. | `src/collection/query_builder/builder.rs` |
| `pub async fn execute(self) -> Result<Vec<crate::SearchResult>>` | Executes search query, delegating core signal retrieval to `execute_with_report()`. Under `SignalFailurePolicy::Fail` (default), returns an… | `src/collection/query_builder/builder_exec.rs` |
| `pub async fn execute_with_report( self, ) -> Result<(Vec<crate::SearchResult>, crate::fusion::SearchReport)>` | Executes search query and returns both search results and an execution `SearchReport`. The `SearchReport` captures degraded signals (when u… | `src/collection/query_builder/builder_exec.rs` |
| `pub async fn execute_with_scope(self) -> Result<Vec<crate::SearchResult>>` | Executes search query with ACORN hard-boundary scoping (`.scope(ScopeConstraint)`). Evaluates vector similarity strictly within `allowed_do… | `src/collection/query_builder/builder_exec.rs` |
| `pub fn from_allowed_ids(allowed_doc_ids: BTreeSet<DocId>) -> Self` | Creates a new `ScopeConstraint` with default `gamma = 2` (Spec §8.5). | `src/collection/query_builder/scope.rs` |
| `pub fn new(allowed_doc_ids: BTreeSet<DocId>, gamma: u32) -> Self` | Creates a new `ScopeConstraint` with a custom `gamma` factor. | `src/collection/query_builder/scope.rs` |
| `pub fn scope(mut self, constraint: ScopeConstraint) -> Self` | Sets an explicit ACORN hard-boundary scope constraint for vector retrieval. Spec §5.3: `.scope(ScopeConstraint)` enforces strict document b… | `src/collection/query_builder/scope.rs` |
| `pub fn to_fusion_strategy(&self) -> FusionStrategy` | Converts `SearchStrategy` into core `FusionStrategy`. | `src/collection/query_builder/strategy.rs` |
| `pub fn to_graph_strategy(&self) -> GraphTraversalStrategy` | Converts `SearchStrategy` into core `GraphTraversalStrategy`. | `src/collection/query_builder/strategy.rs` |
| `pub fn to_signal_fusion_strategies(&self) -> SignalFusionStrategies` | Converts `SearchStrategy` into core `SignalFusionStrategies`. | `src/collection/query_builder/strategy.rs` |
| `pub fn new(vector: f32, text: f32, graph: f32) -> Result<Self>` | Creates a new `SignalWeights` instance, ensuring weights sum to 1.0. | `src/collection/query_builder/weights.rs` |
| `pub async fn relate(&self, from: &str, to: &str, label: &str) -> Result<()>` | Creates a directional relationship between two documents in the collection. | `src/collection/relate.rs` |
| `pub async fn relate_bidirectional(&self, from: &str, to: &str, label: &str) -> Result<()>` | Creates a bidirectional relationship atomically. | `src/collection/relate.rs` |
| `pub async fn relate_n_ary( &self, predicate: &str, participants: &[(&str, &str)], source_doc_id: Option<&str>, ) -> Result<contextra_graph::hyperedge::HyperEdgeId>` | Creates an n-ary hyperedge relationship connecting two or more participants. # Deadlock Prevention & Canonical Lock Ordering `participants`… | `src/collection/relate.rs` |
| `pub async fn relate_with_provenance( &self, from: &str, to: &str, label: &str, source_doc_id: Option<&str>, ) -> Result<()>` | Creates a directional relationship between two documents in the collection with optional source provenance document ID. | `src/collection/relate.rs` |
| `pub async fn search( &self, query_embedding: &[f32], k: usize, ) -> Result<Vec<crate::SearchResult>>` | Performs semantic k-NN search over stored embeddings. | `src/collection/search/basic.rs` |
| `pub async fn search_text( &self, query_text: &str, k: usize, ) -> Result<Vec<crate::SearchResult>>` | Performs semantic search using a raw text query (automatically embedded). | `src/collection/search/basic.rs` |
| `pub async fn search_with_filter( &self, query: &[f32], k: usize, filter: Option<MetadataFilter>, ) -> Result<Vec<crate::SearchResult>>` | Performs semantic search with an advanced metadata filter. | `src/collection/search/basic.rs` |
| `pub async fn search_with_filter_expr( &self, query: &[f32], k: usize, filter: Option<FilterExpr>, ) -> Result<Vec<crate::SearchResult>>` | Performs semantic search with an advanced metadata filter expression (`FilterExpr`). | `src/collection/search/basic.rs` |
| `pub async fn new(storage: &'a S, seq: u64) -> Result<Self>` | Creates a new guard and pins the checkpoint at sequence `seq`. | `src/collection/search/checkpoint.rs` |
| `pub async fn new_at_latest(storage: &'a S) -> Result<(Self, u64)>` | Pin-first, read-after: the seq is read under the protection of the pin, eliminating the TOCTOU window between snapshot_seq() and pin activa… | `src/collection/search/checkpoint.rs` |
| `pub async fn release(mut self) -> Result<()>` | Explicitly unpins the checkpoint and consumes the guard, preventing the fallback `Drop` warning. | `src/collection/search/checkpoint.rs` |
| `pub async fn with_pinned_checkpoint<S, F, Fut, T>(storage: &S, seq: u64, f: F) -> Result<T> where S: StorageEngine + ?Sized, F: FnOnce() -> Fut, Fut: std::future::Future<Output = Result<T>>,` | Higher-order function wrapping an async block with a pinned checkpoint guard, ensuring `release()` is ALWAYS called even on error paths. | `src/collection/search/checkpoint.rs` |
| `pub async fn with_pinned_checkpoint_at_latest<S, F, Fut, T>(storage: &S, f: F) -> Result<T> where S: StorageEngine + ?Sized, F: FnOnce(u64) -> Fut, Fut: std::future::Future<Output = Result<T>>,` | Higher-order function providing pin-first, read-after semantics with automatic release on completion/error. Pin-first, read-after: the seq… | `src/collection/search/checkpoint.rs` |
| `pub async fn search_filtered( &self, query: &[f32], k: usize, filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>, ) -> Result<Vec<crate::SearchResult>>` | — | `src/collection/search/filtered.rs` |
| `pub fn filter_by_importance( results: Vec<crate::SearchResult>, min_threshold: f32, now_tx: TxId, ) -> Vec<crate::SearchResult>` | Filters a candidate list of search results by effective importance score threshold. Candidate results with `effective_score(now_tx) < min_t… | `src/collection/search/hybrid/mod.rs` |
| `pub async fn hybrid_search( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, ) -> Result<Vec<crate::SearchResult>>` | Performs hybrid search combining BM25, vector search, and graph traversal results via RRF. | `src/collection/search/hybrid/mod.rs` |
| `pub async fn hybrid_search_reranked( &self, text: &str, vector: &[f32], k: usize, reranker: Option<&dyn Reranker>, anchor_entities: Option<&[contextra_types::EntityId]>, ) -> Result<Vec<crate::SearchResult>>` | Dokumentation für `hybrid_search_reranked` im Rahmen der Collection- und Suchabstraktion. | `src/collection/search/hybrid/mod.rs` |
| `pub async fn hybrid_search_with_strategy( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, weights: Option<&contextra_types::FusionWeights>, strategy: Option<&contextra_types::GraphTraversalStrategy>, same_co…` | — | `src/collection/search/hybrid/mod.rs` |
| `pub async fn hybrid_search_with_weights( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, weights: Option<&contextra_types::FusionWeights>, ) -> Result<Vec<crate::SearchResult>>` | Performs hybrid search with custom fusion weights for vector, text, and graph signals, and optional community filtering/boosting. | `src/collection/search/hybrid/mod.rs` |
| `pub async fn traverse_links( &self, start: DocId, max_depth: usize, ) -> Result<Vec<(DocId, usize)>>` | Traverses Zettelkasten memory links starting from a given document up to a maximum hop depth (ADR-038). Performs iterative BFS with cycle d… | `src/collection/search/hybrid/mod.rs` |
| `pub async fn hybrid_search_with_query( &self, query: &contextra_types::HybridQuery, ) -> Result<Vec<crate::SearchResult>>` | Performs hybrid search combining BM25, vector, and graph signals configured via `HybridQuery`. Applies `memory_type_filter` and metadata `F… | `src/collection/search/hybrid/query.rs` |
| `pub async fn hybrid_search_with_query_and_report_at( &self, query: &contextra_types::HybridQuery, seq: u64, _on_signal_failure: SignalFailurePolicy, metrics: Option<&dyn MetricsSink>, ) -> Result<(Vec<crate::SearchResult>, SearchReport)>` | Performs hybrid search returning both search results and an execution `SearchReport`. | `src/collection/search/hybrid/query.rs` |
| `pub async fn hybrid_search_with_query_at( &self, query: &contextra_types::HybridQuery, seq: u64, ) -> Result<Vec<crate::SearchResult>>` | Performs hybrid search combining BM25, vector, and graph signals configured via `HybridQuery` at a specific snapshot sequence. | `src/collection/search/hybrid/query.rs` |
| `pub fn allocate_tx(&self) -> Result<TxId>` | Allokiert eine eindeutige, atomar inkrementierte Transaction-ID. Externe Crates verwenden diese Methode statt eigener TxId-Generierung. Ver… | `src/collection/tx.rs` |
| `pub fn begin_transaction(&self) -> Result<crate::transaction::DbTransaction<S, V>>` | Begins a new atomic transaction for this collection. | `src/collection/tx.rs` |
| `pub fn allocate_tx(&self) -> Result<TxId>` | Dokumentation für `allocate_tx` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/collections.rs` |
| `pub async fn collection(&self, name: &str) -> Result<Arc<Collection<LsmStorage>>>` | Retrieves or creates an un-tenanted [`Collection`] handle (Admin / Single-Tenant path). # Errors Returns [`ContextraError::InvalidInput`] i… | `src/contextra_impl/collections.rs` |
| `pub async fn collection_for_tenant( &self, name: &str, tenant_id: TenantId, ) -> Result<Arc<Collection<contextra_store::tenant_codec::TenantScopedStorage<Arc<LsmStorage>>>>>` | Liefert oder initialisiert eine Collection für einen Mandanten. | `src/contextra_impl/collections.rs` |
| `pub async fn collection_with_language( &self, name: &str, language: Language, ) -> Result<Arc<Collection<LsmStorage>>>` | Retrieves or creates an un-tenanted [`Collection`] handle with specified language (Admin / Single-Tenant path). # Errors Returns [`Contextr… | `src/contextra_impl/collections.rs` |
| `pub async fn collection_with_language_and_tenant( &self, name: &str, language: Language, tenant_id: TenantId, ) -> Result<Arc<Collection<contextra_store::tenant_codec::TenantScopedStorage<Arc<LsmStorage>>>>>` | Öffnet oder erstellt eine Collection mit Sprachkonfiguration für einen Mandanten. | `src/contextra_impl/collections.rs` |
| `pub async fn drop_collection(&self, name: &str, tenant_id: TenantId) -> Result<()>` | Dokumentation für `drop_collection` im Rahmen der Transaktions- und Facade-Orchestrierung. Führt die rein mechanische Löschung einer Collec… | `src/contextra_impl/collections.rs` |
| `pub async fn drop_collection_with_erasure( &self, name: &str, tenant_id: TenantId, ) -> Result<crate::erasure::EraseHandle>` | Drops a collection through the durable erasure pipeline and returns its G1 handle. | `src/contextra_impl/collections.rs` |
| `pub async fn list_collections(&self) -> Result<Vec<String>>` | Dokumentation für `list_collections` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/collections.rs` |
| `pub async fn list_collections_for_tenant(&self, tenant_id: TenantId) -> Result<Vec<String>>` | Dokumentation für `list_collections_for_tenant` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/collections.rs` |
| `pub async fn create_snapshot(&self) -> Result<u64>` | Dokumentation für `create_snapshot` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn delete(&self, id: &str) -> Result<()>` | Dokumentation für `delete` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn get(&self, id: &str) -> Result<Option<Document>>` | Dokumentation für `get` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn get_at_snapshot(&self, id: &str, seq_no: u64) -> Result<Option<Document>>` | Dokumentation für `get_at_snapshot` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn get_kv(&self, id: &str) -> Result<Option<Value>>` | Dokumentation für `get_kv` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn hybrid_search( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, ) -> Result<Vec<SearchResult>>` | Dokumentation für `hybrid_search` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn hybrid_search_reranked( &self, text: &str, vector: &[f32], k: usize, reranker: Option<&dyn contextra_ports::Reranker>, anchor_entities: Option<&[contextra_types::EntityId]>, ) -> Result<Vec<SearchResult>>` | Dokumentation für `hybrid_search_reranked` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn hybrid_search_with_query( &self, query: &contextra_types::HybridQuery, ) -> Result<Vec<SearchResult>>` | Dokumentation für `hybrid_search_with_query` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn hybrid_search_with_strategy( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, weights: Option<&contextra_types::FusionWeights>, strategy: Option<&contextra_types::GraphTraversalStrategy>, ) -> Re…` | Dokumentation für `hybrid_search_with_strategy` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn hybrid_search_with_weights( &self, text: &str, vector: &[f32], k: usize, anchor_entities: Option<&[contextra_types::EntityId]>, weights: Option<&contextra_types::FusionWeights>, ) -> Result<Vec<SearchResult>>` | Dokumentation für `hybrid_search_with_weights` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn insert(&self, id: &str, embedding: &[f32], metadata: Option<Value>) -> Result<()>` | Dokumentation für `insert` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn insert_many(&self, docs: &[(String, Vec<f32>, Option<Value>)]) -> Result<()>` | Dokumentation für `insert_many` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn insert_text_only( &self, id: &str, text: &str, metadata: Option<Value>, ) -> Result<()>` | Dokumentation für `insert_text_only` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn insert_typed( &self, collection_name: &str, id: &str, embedding: &[f32], memory_type: contextra_types::MemoryType, metadata: Option<Value>, ) -> Result<()>` | Dokumentation für `insert_typed` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn is_empty(&self) -> Result<bool>` | Dokumentation für `is_empty` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn last_committed_seq(&self) -> Result<u64>` | Dokumentation für `last_committed_seq` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn len(&self) -> Result<usize>` | Dokumentation für `len` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn put_kv(&self, id: &str, value: &Value) -> Result<()>` | Dokumentation für `put_kv` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn relate(&self, from: &str, to: &str, label: &str) -> Result<()>` | Dokumentation für `relate` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn relate_bidirectional(&self, from: &str, to: &str, label: &str) -> Result<()>` | Dokumentation für `relate_bidirectional` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn scan( &self, start: std::ops::Bound<&[u8]>, end: std::ops::Bound<&[u8]>, limit: Option<usize>, ) -> Result<Vec<(String, Value)>>` | Dokumentation für `scan` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn scan_prefix( &self, prefix: &str, limit: Option<usize>, ) -> Result<Vec<(String, Value)>>` | Dokumentation für `scan_prefix` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn search(&self, query: &[f32], k: usize) -> Result<Vec<SearchResult>>` | Dokumentation für `search` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn search_filtered( &self, query: &[f32], k: usize, filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>, ) -> Result<Vec<SearchResult>>` | Dokumentation für `search_filtered` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn search_text(&self, text: &str, k: usize) -> Result<Vec<SearchResult>>` | Dokumentation für `search_text` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn search_with_filter( &self, query: &[f32], k: usize, filter: Option<MetadataFilter>, ) -> Result<Vec<SearchResult>>` | Dokumentation für `search_with_filter` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn search_with_filter_expr( &self, query: &[f32], k: usize, filter: Option<FilterExpr>, ) -> Result<Vec<SearchResult>>` | Dokumentation für `search_with_filter_expr` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn update(&self, id: &str, embedding: &[f32], metadata: Option<Value>) -> Result<()>` | Dokumentation für `update` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn upsert(&self, id: &str, embedding: &[f32], metadata: Option<Value>) -> Result<()>` | Dokumentation für `upsert` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn upsert_many(&self, docs: &[(String, Vec<f32>, Option<Value>)]) -> Result<()>` | Dokumentation für `upsert_many` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn upsert_text_only( &self, id: &str, text: &str, metadata: Option<Value>, ) -> Result<()>` | Dokumentation für `upsert_text_only` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/crud.rs` |
| `pub async fn flush(&self) -> Result<()>` | Dokumentation für `flush` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/diagnostics.rs` |
| `pub fn orphan_registry(&self) -> &Arc<contextra_checkpoint::InstanceOrphanRegistry>` | Liefert Zugriff auf die Registry verwaister Knoten. | `src/contextra_impl/diagnostics.rs` |
| `pub async fn stats(&self) -> Result<ContextraStats>` | Dokumentation für `stats` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/diagnostics.rs` |
| `pub async fn close(self) -> Result<()>` | Dokumentation für `close` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/lifecycle.rs` |
| `pub async fn open(path: impl AsRef<Path>) -> Result<Self>` | Opens or creates a `Contextra` instance at `path` with default configuration. | `src/contextra_impl/lifecycle.rs` |
| `pub async fn open_text_only(path: impl AsRef<Path>, config: ContextraConfig) -> Result<Self>` | Öffnet ohne Embedder (`D-48`, degradierter Betrieb): Eine gespeicherte Dimension wird übernommen; fehlt sie, wird keine festgeschrieben. In… | `src/contextra_impl/lifecycle.rs` |
| `pub async fn open_with_config(path: impl AsRef<Path>, config: ContextraConfig) -> Result<Self>` | Opens or creates a `Contextra` instance at `path` with explicit `config`. | `src/contextra_impl/lifecycle.rs` |
| `pub async fn set_embedder(&self, embedder: Arc<dyn TextEmbeddingEngine>) -> Result<()>` | Dokumentation für `set_embedder` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/lifecycle.rs` |
| `pub fn shutdown(&self)` | Signalisiert den Shutdown aller Hintergrunddienste. | `src/contextra_impl/lifecycle.rs` |
| `pub async fn wait_shutdown(&self)` | Wartet asynchron auf den geordneten Stopp aller Worker. | `src/contextra_impl/lifecycle.rs` |
| `pub async fn with_embedder(self, embedder: Arc<dyn TextEmbeddingEngine>) -> Self` | Dokumentation für `with_embedder` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/contextra_impl/lifecycle.rs` |
| `pub fn metrics_sink(&self) -> Arc<dyn contextra_ports::MetricsSink>` | Returns the active [`MetricsSink`]. | `src/contextra_impl/wiring.rs` |
| `pub fn set_calibrator( &self, calibrator: std::sync::Weak<parking_lot::Mutex<contextra_rank::IsotonicCalibrator>>, )` | Registriert die Score-Kalibrator-Komponente. | `src/contextra_impl/wiring.rs` |
| `pub fn set_metrics_sink(&self, sink: Arc<dyn contextra_ports::MetricsSink>)` | Configures or replaces the active [`MetricsSink`]. | `src/contextra_impl/wiring.rs` |
| `pub fn set_router(&self, router: std::sync::Weak<dyn DriftStatusProvider>)` | Registriert die Router-Komponente. | `src/contextra_impl/wiring.rs` |
| `pub fn effective_half_life(&self, temperature: f32) -> f32` | Berechnet die temperaturangepasste effektive Halbwertszeit in Transaktionszyklen. | `src/decay_controller.rs` |
| `pub fn effective_half_life_ms(&self, temperature: f32) -> f32` | Berechnet die temperaturangepasste effektive Halbwertszeit in Millisekunden. | `src/decay_controller.rs` |
| `pub fn effective_score( &self, base_score: f32, elapsed_tx: u64, inputs: &DecaySignalInputs, ) -> f32` | Berechnet den aktuellen abgewerteten Score eines Objekts unter Berücksichtigung von Alter und Systemtemperatur. | `src/decay_controller.rs` |
| `pub fn effective_score_wall_clock( &self, base_score: f32, created_at_ms: u64, inputs: &DecaySignalInputs, ) -> f32` | Berechnet den abgewerteten Score basierend auf der Zeitdifferenz zur injizierten Clock. | `src/decay_controller.rs` |
| `pub fn new(config: DecayControllerConfig) -> Self` | Erstellt eine neue Instanz des `AdaptiveDecayController` mit der gegebenen Konfiguration. | `src/decay_controller.rs` |
| `pub fn set_clock(&mut self, clock: Arc<dyn Clock>)` | Setzt oder aktualisiert die injizierte Clock. | `src/decay_controller.rs` |
| `pub fn should_evict( &self, base_score: f32, elapsed_tx: u64, inputs: &DecaySignalInputs, ) -> bool` | Prüft, ob ein Eintrag aufgrund seines verfallenen Scores unter den Eviktions-Schwellenwert gefallen ist. | `src/decay_controller.rs` |
| `pub fn should_evict_wall_clock( &self, base_score: f32, created_at_ms: u64, inputs: &DecaySignalInputs, ) -> bool` | Prüft, ob ein Eintrag unter Verwendung der injizierten Clock eviktiert werden soll. | `src/decay_controller.rs` |
| `pub fn system_temperature(&self, inputs: &DecaySignalInputs) -> f32` | Berechnet die aktuelle Systemtemperatur basierend auf Tombstone-Verhältnis und Abfragelast. | `src/decay_controller.rs` |
| `pub fn with_clock(config: DecayControllerConfig, clock: Arc<dyn Clock>) -> Self` | Erstellt eine neue Instanz des `AdaptiveDecayController` mit injizierter Clock (B11). | `src/decay_controller.rs` |
| `pub fn with_defaults() -> Self` | Initialisiert den Controller mit den Standardwerten der Spezifikation. | `src/decay_controller.rs` |
| `pub async fn erase( &self, target: EraseTarget, opts: EraseOptions, ) -> Result<EraseHandle, ContextraError>` | Starts an erase job. Returns once the read gate is durably active (G1); `AwaitLevel::Purged` additionally waits until the physical purge is… | `src/erasure/api.rs` |
| `pub async fn erase_dry_run( &self, target: EraseTarget, ) -> Result<ErasePlanSummary, ContextraError>` | Same planner as `erase`, no effect. Returns counts only, never keys. | `src/erasure/api.rs` |
| `pub async fn erase_status(&self, id: ErasureId) -> Result<ErasureStatus, ContextraError>` | Current status of a job. Unknown id → `NotFound`. | `src/erasure/api.rs` |
| `pub fn register_erasure_layer( &self, order: super::registry::LayerOrder, tenant: contextra_types::TenantId, collection: &str, layer: Arc<dyn contextra_ports::ErasureLayer>, )` | Registers a secondary erasure layer for a tenant collection (text, graph, vector, checkpoint). Registrations are deterministic and replace… | `src/erasure/api.rs` |
| `pub fn register_erasure_observer(&self, observer: Arc<dyn contextra_ports::ErasureObserver>)` | Registers an observer that is notified (detached, never blocking) on `Gated`/`Completed`. | `src/erasure/api.rs` |
| `pub fn new( max_io_bytes_per_second: u64, erase_io_share: f32, clock: Arc<dyn Clock>, pressure_rx: tokio::sync::watch::Receiver<contextra_store::SystemPressure>, ) -> Self` | Creates the budget. `max_io_bytes_per_second == 0` means unlimited rate (pressure only). | `src/erasure/budget.rs` |
| `pub fn set_sla_boost(&self, on: bool)` | Switches to the doubled erase share (SLA at 80 %). `Critical` pressure is still honoured. | `src/erasure/budget.rs` |
| `pub fn sla_boost(&self) -> bool` | Returns whether the SLA boost is active. | `src/erasure/budget.rs` |
| `pub fn clear(&self)` | Evicts everything (called on `Gated`/`Completed`). | `src/erasure/caches.rs` |
| `pub fn get(&self, key: &K, current_epoch: u64) -> Option<V>` | Returns the value only if it was inserted under `current_epoch`; stale entries are dropped and reported as a miss. | `src/erasure/caches.rs` |
| `pub fn insert(&self, key: K, epoch: u64, value: V)` | Inserts a value created under `epoch`. | `src/erasure/caches.rs` |
| `pub fn is_empty(&self) -> bool` | Whether the cache is empty. | `src/erasure/caches.rs` |
| `pub fn len(&self) -> usize` | Number of cached entries. | `src/erasure/caches.rs` |
| `pub fn new() -> Self` | Creates an empty cache. | `src/erasure/caches.rs` |
| `pub async fn accept_and_gate( self: &Arc<Self>, req: &EraseRequest, plan: &ResolvedScope, ) -> Result<GateReceipt, ErasureError>` | G1 path, runs in the caller's context and is never throttled: `accept` → `publish_gate` → observers → RAM masking. | `src/erasure/driver.rs` |
| `pub async fn drive_job(self: &Arc<Self>, job: &JobView) -> DriveOutcome` | Drives one job as far as it can go in this call. Resumable from any state. | `src/erasure/driver.rs` |
| `pub async fn run_pass(self: &Arc<Self>) -> Option<Duration>` | One worker pass. Returns how long the worker may sleep (`None` = until notified). | `src/erasure/driver.rs` |
| `pub fn inner(&self) -> &Arc<ErasureRuntimeInner>` | Shared state (API, tests, layer registration). | `src/erasure/mod.rs` |
| `pub async fn start( storage: &Arc<LsmStorage>, registry: LayerRegistry, cfg: ErasureConfig, rng: Option<Arc<dyn Rng>>, cancel: CancellationToken, tracker: &TaskTracker, ) -> Self` | Builds and starts the runtime (Spezifikation §11). 1. Kernel from the store. 2. Observers are registered by the caller via [`Self::inner`].… | `src/erasure/mod.rs` |
| `pub async fn stop(&self)` | Stops accepting jobs and ends the worker. Progress is durable; unfinished jobs resume on the next start. | `src/erasure/mod.rs` |
| `pub fn collection_key(tenant: TenantId, collection: &str) -> String` | Canonical registry key of a tenant collection (the registry is keyed per tenant). | `src/erasure/registry.rs` |
| `pub fn expected_layers(&self) -> Vec<WitnessLayer>` | Witness layers of the registered layers (order preserved, duplicates removed). | `src/erasure/registry.rs` |
| `pub fn is_empty(&self) -> bool` | Whether no layer is registered. | `src/erasure/registry.rs` |
| `pub fn layers_for(&self, scope: &ResolvedScope) -> Vec<(LayerOrder, Arc<dyn ErasureLayer>)>` | Layers participating in `scope`, in purge order. A tenant scope selects every layer of that tenant; collection and document scopes select t… | `src/erasure/registry.rs` |
| `pub fn len(&self) -> usize` | Number of registered layers. | `src/erasure/registry.rs` |
| `pub fn ordered(&self) -> Vec<Arc<dyn ErasureLayer>>` | All layers in deterministic `(order, collection)` order. | `src/erasure/registry.rs` |
| `pub fn register( &mut self, order: LayerOrder, collection: impl Into<String>, layer: Arc<dyn ErasureLayer>, )` | Registers (or atomically replaces) a layer. | `src/erasure/registry.rs` |
| `pub fn remove_collection(&mut self, collection: &str)` | Removes every layer registered for `collection` (registry key, see [`Self::collection_key`]). | `src/erasure/registry.rs` |
| `pub fn collection( id: ErasureId, tenant: TenantId, collection: &str, ) -> Result<ResolvedScope, ErasureError>` | — | `src/erasure/resolver.rs` |
| `pub fn document( id: ErasureId, tenant: TenantId, collection: &str, key: &str, user_key: Vec<u8>, doc_key: Vec<u8>, reverse_value: &[u8], ) -> Result<ResolvedScope, ErasureError>` | — | `src/erasure/resolver.rs` |
| `pub fn document_with_extras( id: ErasureId, tenant: TenantId, collection: &str, key: &str, user_key: Vec<u8>, doc_key: Vec<u8>, reverse_value: &[u8], extra_keys: Vec<Vec<u8>>, unprovenanced: u64, ) -> Result<ResolvedScope, ErasureError>` | Document scope including text rows, relation rows and the graph provenance row. `extra_keys` are collection-logical exact keys (no tenant p… | `src/erasure/resolver.rs` |
| `pub fn tenant(id: ErasureId, tenant: TenantId) -> Result<ResolvedScope, ErasureError>` | — | `src/erasure/resolver.rs` |
| `pub fn new( storage: Arc<LsmStorage>, next_tx: Arc<AtomicU64>, tenant: TenantId, collection: impl Into<String>, tenanted: bool, ) -> Self` | Creates a new transaction source for one collection's `TextErasure` layer. | `src/erasure/text_tx.rs` |
| `pub async fn export_memories(&self) -> Result<ExportCollectionV1>` | — | `src/export.rs` |
| `pub async fn export_memories(&self) -> Result<ExportDocumentV1>` | Exportiert alle Collections der Contextra-Datenbank in das ExportDocumentV1 Schema. | `src/export.rs` |
| `pub fn create_extractor(mode: ExtractorMode) -> Box<dyn EntityExtractor>` | Erstellt eine Instanz des konfigurierten Extraktors. | `src/extraction/mod.rs` |
| `pub async fn extract_triples_for_config( text: &str, generator: Option<&dyn LlmTextGenerator>, config: &EntityExtractionConfig, ) -> Result<Vec<ExtractedTriple>>` | Hilfsfunktion zur Ausführung der Extraktion basierend auf der Standard-Konfiguration (OpenIE). | `src/extraction/mod.rs` |
| `pub async fn extract_triples_for_mode( mode: ExtractorMode, text: &str, generator: Option<&dyn LlmTextGenerator>, config: &EntityExtractionConfig, ) -> Result<Vec<ExtractedTriple>>` | Hilfsfunktion zur Ausführung der Extraktion für einen expliziten Extraktor-Modus. | `src/extraction/mod.rs` |
| `pub async fn extract_triples( text: &str, generator: &dyn LlmTextGenerator, config: &EntityExtractionConfig, ) -> Result<Vec<ExtractedTriple>>` | Extrahiert Wissens-Tripel (Subjekt, Prädikat, Objekt) aus dem gegebenen Text mittels LLM. # Fehlerverhalten - Wenn `config.enabled == false… | `src/extraction/open_ie.rs` |
| `pub fn extract( &self, text: &str, config: &EntityExtractionConfig, ) -> Result<Vec<ExtractedTriple>>` | Extrahieren von Wissens-Tripeln rein regelbasiert und deterministisch. | `src/extraction/rule_based.rs` |
| `pub fn new() -> Self` | Erstellt eine neue Instanz von `RuleBasedExtractor`. | `src/extraction/rule_based.rs` |
| `pub fn extract_memory_type(metadata: &Option<Value>) -> MemoryType` | — | `src/filter.rs` |
| `pub fn matches(&self, metadata: &Value) -> bool` | Prüft, ob das gegebene JSON-Metadatenobjekt die Filterbedingungen erfüllt. | `src/filter.rs` |
| `pub fn validate_bounds(&self) -> Result<()>` | Validiert, dass der `MetadataFilter` die Tiefen- und Knotengrenzen einhält. | `src/filter.rs` |
| `pub fn validate_filter_expr_bounds(expr: &FilterExpr) -> Result<()>` | Validiert, dass ein `FilterExpr` die Tiefen- und Knotengrenzen einhält. | `src/filter.rs` |
| `pub fn fuse_search_results_with_signal_strategies( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, strategies: contextra_types::Sign…` | Fuses search result sets using per-signal fusion strategies (`SignalFusionStrategies`). | `src/fusion.rs` |
| `pub fn fuse_search_results_with_strategy( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, priority: MetadataMergePriority, include_provenance: bool, resonance_config: Option<&ResonanceConfig>, strategy: contextra_types::FusionStrategy,…` | Fuses search result sets using the specified FusionStrategy. | `src/fusion.rs` |
| `pub fn fuse_signals( result_sets: Vec<(String, Vec<SearchResult>, f32)>, max_results: usize, ) -> Vec<SearchResult>` | Convenience function for fusing multi-signal search results. | `src/fusion.rs` |
| `pub fn weights_to_signal_factors( weights: Option<&contextra_types::FusionWeights>, ) -> (f32, f32, f32)` | Converts optional [`contextra_types::FusionWeights`] into `(vector, text, graph)` factors. | `src/fusion.rs` |
| `pub async fn import_memories(&self, col_export: ExportCollectionV1) -> Result<ImportSummary>` | Importiert alle Memories und Graph-Relationen einer ExportCollectionV1 idempotent (Upsert-Semantik). | `src/import.rs` |
| `pub async fn import_memories(&self, doc: ExportDocumentV1) -> Result<ImportSummary>` | Importiert ein ExportDocumentV1 in die Contextra-Datenbank mit Schema-Versionsprüfung und Idempotenz. | `src/import.rs` |
| `pub fn config(&self) -> &ContextraConfig` | Returns a reference to the active [`ContextraConfig`]. | `src/lib.rs` |
| `pub fn inner_storage(&self) -> Arc<LsmStorage>` | Gibt den zugrundeliegenden LSM-Speicher zurück (intern/verborgen). | `src/lib.rs` |
| `pub fn with_consolidation_launcher(mut self, launcher: ConsolidationLauncher) -> Self` | Konfiguriert den optionalen Konsolidierungs-Launcher auf dem Builder. | `src/lib.rs` |
| `pub fn with_erasure(mut self, cfg: crate::erasure::ErasureConfig) -> Self` | Configures the erasure chain (profile values are set by the facade). | `src/lib.rs` |
| `pub fn with_metrics_sink(mut self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self` | Konfiguriert die Metrik-Senke zur Erfassung von Systemmetriken. | `src/lib.rs` |
| `pub fn with_tenant_policy(mut self, policy: TenantPolicy) -> Self` | Konfiguriert die Mandantenisolations- und Zugriffspolicy. | `src/lib.rs` |
| `pub fn record_counter_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: u64, labels: &[(&str, &str)], )` | — | `src/metrics_names.rs` |
| `pub fn record_gauge_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: f64, labels: &[(&str, &str)], )` | — | `src/metrics_names.rs` |
| `pub fn record_histogram_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: f64, labels: &[(&str, &str)], )` | — | `src/metrics_names.rs` |
| `pub fn add_step(mut self, step: Box<dyn WorkflowStep>) -> Self` | Fügt dem Entwurf einen Schritt hinzu. | `src/orchestration/mod.rs` |
| `pub fn completed_steps(&self) -> usize` | Liefert die Anzahl erfolgreich ausgeführter Schritte. | `src/orchestration/mod.rs` |
| `pub fn completed_steps(&self) -> usize` | Liefert die Anzahl bis zum Abbruch ausgeführter Schritte. | `src/orchestration/mod.rs` |
| `pub fn context(&self) -> &WorkflowContext` | Gibt eine Referenz auf den resultierenden Kontext zurück. | `src/orchestration/mod.rs` |
| `pub fn error(&self) -> Option<&ContextraError>` | Liefert den aufgetretenen Fehler. | `src/orchestration/mod.rs` |
| `pub async fn execute_all( mut self, ) -> std::result::Result<WorkflowState<Completed>, WorkflowState<Failed>>` | Führt alle Schritte sequentiell aus und wechselt je nach Ergebnis in `Completed` oder `Failed`. | `src/orchestration/mod.rs` |
| `pub fn get(&self, key: &str) -> Option<&str>` | Liest einen Wert aus. | `src/orchestration/mod.rs` |
| `pub fn new(storage: Arc<S>, vector_index: Arc<V>, text_index: Arc<T>) -> Self` | Erzeugt einen neuen typisierten Service-Container. | `src/orchestration/mod.rs` |
| `pub fn new() -> Self` | Erstellt einen leeren Kontext. | `src/orchestration/mod.rs` |
| `pub fn new(workflow_id: impl Into<String>) -> Self` | Startet die Erstellung eines neuen Workflows im Zustand `Draft`. | `src/orchestration/mod.rs` |
| `pub fn prepare(self) -> Result<WorkflowState<Prepared>>` | Validiert und überführt den Workflow in den Zustand `Prepared`. | `src/orchestration/mod.rs` |
| `pub fn set(&mut self, key: impl Into<String>, val: impl Into<String>)` | Setzt einen Schlüssel-Wert-Eintrag. | `src/orchestration/mod.rs` |
| `pub fn start_execution(self) -> WorkflowState<Executing>` | Beginnt die Ausführung und wechselt in den Typestate `Executing`. | `src/orchestration/mod.rs` |
| `pub fn storage(&self) -> &Arc<S>` | Liefert Referenz auf die StorageEngine. | `src/orchestration/mod.rs` |
| `pub fn text_index(&self) -> &Arc<T>` | Liefert Referenz auf den TextIndex. | `src/orchestration/mod.rs` |
| `pub fn vector_index(&self) -> &Arc<V>` | Liefert Referenz auf den VectorIndex. | `src/orchestration/mod.rs` |
| `pub fn workflow_id(&self) -> &str` | Liefert die ID des abgeschlossenen Workflows. | `src/orchestration/mod.rs` |
| `pub fn workflow_id(&self) -> &str` | Liefert die ID des fehlgeschlagenen Workflows. | `src/orchestration/mod.rs` |
| `pub fn apply_temporal_validity_filter( results: Vec<contextra_rank::SearchResult>, current_tx: TxId, query_timestamp: Option<u64>, ) -> Vec<contextra_rank::SearchResult>` | Applies bi-temporal validity filtering to candidates post-RRF fusion. Filters out candidate results that are invalid relative to the curren… | `src/temporal_filter.rs` |
| `pub fn apply_temporal_validity_filter_at( results: Vec<contextra_rank::SearchResult>, as_of_timestamp: u64, ) -> Vec<contextra_rank::SearchResult>` | Applies historical "as-of" bi-temporal validity filtering to candidates post-RRF fusion. Evaluates candidate validity at historical point-i… | `src/temporal_filter.rs` |
| `pub fn apply_temporal_validity_filter_with_clock( results: Vec<contextra_rank::SearchResult>, current_tx: TxId, clock: &dyn contextra_ports::Clock, ) -> Vec<contextra_rank::SearchResult>` | Applies bi-temporal validity filtering using an injected `Clock` port trait (B11). | `src/temporal_filter.rs` |
| `pub fn extract_validity_window(metadata: Option<&Value>) -> ValidityWindow` | Extracts bi-temporal validity window metadata from candidate document metadata. | `src/temporal_filter.rs` |
| `pub fn is_empty(&self) -> bool` | Returns `true` if no validity window metadata constraints are set. Candidates without validity window metadata (legacy data) are treated as… | `src/temporal_filter.rs` |
| `pub fn is_valid_bitemporal(&self, as_of_tx: TxId, as_of_business: Option<u64>) -> bool` | Evaluates bi-temporal validity using strict AND logic across system transaction time and business time. Intervall-Semantik: `[valid_from, v… | `src/temporal_filter.rs` |
| `pub fn sort_candidates_deterministic(results: &mut [contextra_rank::SearchResult])` | Sorts candidates deterministically by score descending, breaking ties by document ID ascending (B11). | `src/temporal_filter.rs` |
| `pub async fn execute_rollback(&mut self)` | Dokumentation für `execute_rollback` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `pub fn new() -> Self` | Initialisiert eine leere Aktionsliste. | `src/transaction/compensating_actions.rs` |
| `pub fn new( collection: Collection<S, V>, doc_ids: Arc<Vec<DocId>>, f_keys: Vec<StagedKeyOp>, r_keys: Vec<StagedKeyOp>, ) -> Self` | Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `pub fn new( collection: Collection<S, V>, tenant_id: TenantId, doc_ids: Arc<Vec<DocId>>, ) -> Self` | Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `pub fn new(collection: Collection<S, V>, doc_ids: Arc<Vec<DocId>>) -> Self` | Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `pub fn new(collection: Collection<S, V>, tx_id: TxId) -> Self` | Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `pub fn push<A: CompensatingAction + 'static>(&mut self, action: A)` | Dokumentation für `push` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/compensating_actions.rs` |
| `pub fn new(collection: Collection<S, V>, tx_id: TxId) -> Self` | Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/db_transaction.rs` |
| `pub fn record_keys(&self, forward: Vec<u8>, reverse: Vec<u8>, doc_id: DocId)` | Records keys and IDs that have been operated on for potential compensating rollback. | `src/transaction/db_transaction.rs` |
| `pub fn record_keys_with_old_values( &self, forward: Vec<u8>, old_forward: Option<Bytes>, reverse: Vec<u8>, old_reverse: Option<Bytes>, doc_id: DocId, )` | Records keys and IDs along with pre-write values for potential compensating rollback. | `src/transaction/db_transaction.rs` |
| `pub fn stage_graph_edge(&self, edge: Edge)` | Dokumentation für `stage_graph_edge` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/db_transaction.rs` |
| `pub fn stage_graph_edge_delete(&self, from: EntityId, to: EntityId)` | Dokumentation für `stage_graph_edge_delete` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/db_transaction.rs` |
| `pub fn stage_graph_entity(&self, entity: Entity)` | Dokumentation für `stage_graph_entity` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/db_transaction.rs` |
| `pub fn stage_graph_entity_delete(&self, entity_id: EntityId)` | Dokumentation für `stage_graph_entity_delete` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/db_transaction.rs` |
| `pub fn stage_hyperedge(&self, hyperedge: contextra_graph::hyperedge::HyperEdge)` | Dokumentation für `stage_hyperedge` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/db_transaction.rs` |
| `pub fn stage_text_delete(&self, doc_id: DocId)` | Dokumentation für `stage_text_delete` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/db_transaction.rs` |
| `pub fn stage_text_insert(&self, doc_id: DocId, text: String)` | Dokumentation für `stage_text_insert` im Rahmen der Transaktions- und Facade-Orchestrierung. | `src/transaction/db_transaction.rs` |
| `pub async fn commit(self) -> Result<()>` | Commits the transaction atomically across all 4 indices (LSM, HNSW, BM25, CSR). | `src/transaction/db_transaction_commit.rs` |
| `pub async fn rollback(self) -> Result<()>` | Rolls back any uncommitted changes applied to all 4 sub-systems in reverse commit order. | `src/transaction/db_transaction_rollback.rs` |


---

## `contextra`

| Attribut | Wert |
|---|---|
| **Ring** | 4 — Ring 4 — Boundary & Composition Roots |
| **Status** | Fertig |
| **Zweck** | Öffentliche Haupt-Fassade und Composition Root für Rust-Anwendungen. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-engine`, `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `serde`, `serde_json`, `thiserror`, `tokio`, `tracing`, `zeroize` |

### Architekturbeschreibung

# Modul: Contextra Primary Facade & Composition Root (Ring 4)  Dieses Modul bildet die oberste Einstiegsebene (Fassade bzw. Composition Root) des Gesamtsystems **Contextra** innerhalb der Architektur (Ring 4).  ## Zweck & Architektur Die Fassade dient als zentrale Abstraktions- und Konfigurationsschicht für anwendende Systeme (wie z. B. `contextra-mcp` oder externe SDKs/Applikationen). Sie verbirgt die interne Komplexität der tieferen Schichten (Ring 0 bis 3) und stellt eine einheitliche, ergonomische Programmierschnittstelle (API = Application Programming Interface) bereit.  ## Ring-Zugehörigkeit & Abhängigkeiten - **Ring 4 (Fassade)**: Greift als Composition Root auf Teilsysteme wie `contextra-engine` (Ring 3), `contextra-types` und `contextra-ports` zu. - **Keine zyklischen Abhängigkeiten**: Höhere Ringe hängen von niederen Ringen ab, nie umgekehrt. - **Eingebunden von**: `contextra-mcp` (Model Context Protocol Adapter für LLM-Agenten).  ## Kernkonzepte & wichtigste Typen - [`ContextraBuilder`]: Konfiguriert Speicherpfade, Vektordimensionen, Verschlüsselung, Lizenzprüfung und Profile vor dem Start der Datenbankinstanz. - [`Contextra`]: Die eigentliche Datenbankinstanz zur Verwaltung von Collections (Dokumentensammlungen), Vektorindizes und Volltextindizes. - [`AgentMemory`]: Eine agentenzentrierte High-Level-Abstraktion mit `remember()`, `recall()`, `forget()` und Wissensgraphen-Relationen (`relate()`). - [`LlmQueryRewriter`]: LLM-gestützte Umformulierung von Suchanfragen für mehrstufiges Retrieval.  ## Sicherheits- und Entwurfs-Invarianten - **Kein Unsafe**: Striktes `#![forbid(unsafe_code)]` garantiert Speichersicherheit zur Compile-Zeit. - **Kein Panik-Zustand**: Fehler werden strikt über den Ergebnistyp [`Result`] bzw. [`ContextraError`] nach oben gereicht (Fail-Closed-Prinzip). - **Entkopplung**: Zeit-, Zufalls- und ID-Generierungsoperationen erfolgen deterministisch über Ports.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod agent_memory;
pub mod boot;
pub mod builder;
pub mod query_rewriter;
pub use agent_memory::{AgentMemory, Memory, MemoryId};
pub use builder::{ContextraBuilder, ContextraConfigExt, EncryptionMode};
pub use contextra_engine::collection::EmbeddingFingerprint;
pub use contextra_engine::erasure::{EraseHandle, EraseOptions, ErasePlanSummary, ErasureConfig};
pub use contextra_engine::{ chunker, ChunkWrite, Collection, CollectionConfig, Contextra, ContextraConfig, ContextraStats, Document, DurabilityMode, EmbeddingBackend, SearchResult, };
pub use contextra_ports::{DriftStatusProvider, TextEmbeddingEngine};
pub use contextra_types::error::ContextraError;
pub use contextra_types::types::domain::{DocId, ScoredDocument};
pub use contextra_types::DistanceMetric;
pub use contextra_types::{ AwaitLevel, EraseTarget, ErasureException, ErasureId, ErasurePolicy, ErasureReason, ErasureState, ErasureStatus, Guarantee, ReinsertPolicy, };
pub use query_rewriter::LlmQueryRewriter;
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["embedded"]` |
| `embedded` | `[]` |

### Schnittstellen — Public Traits (1)

**`ContextraConfigExt`** — *Erweiterungstraits für [`ContextraConfig`] zur Abfrage des Verschlüsselungsstatus.* (`src/builder.rs`)

```rust
pub trait ContextraConfigExt {
/// Returns `true` if storage encryption is configured with a non-empty passphrase.
    fn is_encrypted(&self) -> bool;
    /// Returns the durable erasure configuration.
    fn erasure_config(&self) -> &contextra_engine::erasure::ErasureConfig;
    /// Replaces the durable erasure configuration.
    fn set_erasure_config(&mut self, config: contextra_engine::erasure::ErasureConfig);
}
```

### Öffentliche Datentypen — Structs (6)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AgentMemory` | `{ engine: Arc<Contextra>, id_gen: Option<Arc<dyn IdGen>>, }` | High-Level-Fassade für die Verwaltung des Agentengedächtnisses. Bietet die Kernoperationen: - `remember`: Speichern von Texten und Metadaten. - `reca… | `src/agent_memory.rs` |
| `ContextraBuilder` | `{ storage_path: PathBuf, config: ContextraConfig, encryption_mode: Option<EncryptionMode>, encryption_error: Option<String>, embedder: Option<Arc<dyn TextEmbeddi… }` | Ein Builder zur flexiblen Konfiguration und Instanziierung der Datenbank [`Contextra`]. `ContextraBuilder` fungiert als primärer Einstiegspunkt (Comp… | `src/builder.rs` |
| `LlmQueryRewriter` | `{ generator: Arc<dyn LlmTextGenerator>, max_subqueries: usize, max_context_results: usize, max_snippet_chars: usize, }` | LLM-unterstützter Abfrage-Umformulierer für iteratives oder mehrstufiges Retrieval (Multi-Step Retrieval). Sendet den aktuellen Suchkontext an ein LL… | `src/query_rewriter.rs` |
| `Memory` | `{ /// Document identifier string. pub id: String, /// Relevance / similarity score. pub score: f32, /// Optional metadata associated with the memory entry. pub m… }` | Repräsentation einer aus dem Speicher abgerufenen Erinnerung (`recall`). | `src/agent_memory.rs` |
| `MemoryId` | `(tuple/unit)` | Eindeutiger, typisierter Identifikator für eine in [`AgentMemory`] abgelegte Erinnerung. Kapselt den internen Dokument-ID-String der Datenbank-Engine. | `src/agent_memory.rs` |
| `RelationId` | `(tuple/unit)` | Eindeutiger Identifikator für eine n-äre Beziehung (Hyperedge) im Wissensgraphen. Kapselt den 64-Bit-Graphenschlüssel der Wissensgraphen-Engine. | `src/agent_memory.rs` |

### Öffentliche Datentypen — Enums (2)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `BootPhase` | `/// B0: Konfiguration prüfen B0ConfigValidation, /// B1: Datenverzeichnis und Dateisystem-Voraussetzungen B1StoragePath, /// B2: Schlüssel und KDF-Parameter B2KeyProvider, /// B3: Sidecar-Logs und Sc…` | Repräsentiert die normativen Startphasen B0–B9 gemäß SPEC §13.5. | `src/boot.rs` |
| `EncryptionMode` | `/// Storage is encrypted using a key derived from a passphrase. Passphrase(Zeroizing<String>), /// Storage is explicitly unencrypted. Unencrypted,` | Konfiguration der Speicherverschlüsselung (Encryption at Rest) für persistente Datenbankschichten. Bestimmt, ob Schreib-Lese-Operationen auf Festplat… | `src/builder.rs` |

### Öffentliche Funktionen (34)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn as_str(&self) -> &str` | Returns a string slice reference to the underlying memory ID. | `src/agent_memory.rs` |
| `pub fn engine(&self) -> &Contextra` | Liefert eine Referenz auf die zugrundeliegende [`Contextra`]-Engine. | `src/agent_memory.rs` |
| `pub async fn forget(&self, id: &MemoryId) -> Result<(), ContextraError>` | Entfernt eine Erinnerung anhand ihrer [`MemoryId`]. Delegiert direkt an `Contextra::delete`. | `src/agent_memory.rs` |
| `pub fn new(id: impl Into<String>) -> Self` | Creates a new `MemoryId` from a string identifier. | `src/agent_memory.rs` |
| `pub fn new(engine: Contextra) -> Self` | Erstellt eine neue `AgentMemory`-Instanz, indem die übergebene `Contextra`-Engine in ein `Arc` gehüllt wird. | `src/agent_memory.rs` |
| `pub fn new_arc(engine: Arc<Contextra>) -> Self` | Erstellt eine neue `AgentMemory`-Instanz um ein bereits geteiltes `Arc<Contextra>`. | `src/agent_memory.rs` |
| `pub fn new_with_id_gen(engine: Contextra, id_gen: Arc<dyn IdGen>) -> Self` | Erstellt eine Instanz mit einem explizit injizierten ID-Generator-Port. | `src/agent_memory.rs` |
| `pub async fn recall(&self, query: &str, k: usize) -> Result<Vec<Memory>, ContextraError>` | Ruft die Top-k relevantesten Erinnerungen zu einer Suchanfrage ab. Delegiert direkt an `Contextra::search_text` und transformiert Ergebniss… | `src/agent_memory.rs` |
| `pub async fn relate( &self, from: &MemoryId, to: &MemoryId, label: &str, ) -> Result<(), ContextraError>` | Erstellt eine gerichtete Beziehung zwischen zwei Erinnerungen im Wissensgraphen. # Parameter - `from`: Quell-Erinnerung. - `to`: Ziel-Erinn… | `src/agent_memory.rs` |
| `pub async fn relate_n_ary( &self, predicate: &str, participants: &[(&MemoryId, &str)], source: Option<&MemoryId>, ) -> Result<RelationId, ContextraError>` | Erstellt eine n-äre Beziehung (Hyperedge) zwischen zwei oder mehr Erinnerungen. # Parameter - `predicate`: Semantische Bezeichnung der Bezi… | `src/agent_memory.rs` |
| `pub async fn remember( &self, text: &str, metadata: Option<Value>, ) -> Result<MemoryId, ContextraError>` | Speichert eine Text-Erinnerung mit optionalen JSON-Metadaten. # Ablauf von `remember`: 1. ID ermitteln: Über den injizierten `IdGen`-Port o… | `src/agent_memory.rs` |
| `pub fn with_id_gen(mut self, id_gen: Arc<dyn IdGen>) -> Self` | Injiziert oder aktualisiert den ID-Generator nachträglich (Builder-Muster). | `src/agent_memory.rs` |
| `pub fn execute_boot_sequence( path: &Path, dimension: usize, passphrase_configured: bool, empty_passphrase: bool, ) -> Result<(), ContextraError>` | Führt die normativen Startphasen B0 bis B9 in fester Reihenfolge aus. | `src/boot.rs` |
| `pub async fn build(self) -> Result<Contextra, ContextraError>` | Baut und initialisiert die [`Contextra`]-Datenbankinstanz asynchron. # Ablauf von `build`: 1. **Vorabprüfung**: Prüfe, ob frühere Fehler (z… | `src/builder.rs` |
| `pub fn erasure_config(mut self, config: contextra_engine::erasure::ErasureConfig) -> Self` | Configures durable erasure scheduling. | `src/builder.rs` |
| `pub fn is_encrypted(&self) -> bool` | Prüft, ob der Builder aktuell auf verschlüsselten Modus mit Passphrase eingestellt ist. | `src/builder.rs` |
| `pub fn new(dimension: usize) -> Self` | Erzeugt einen neuen `ContextraBuilder` mit der angegebenen Vektordimension. # Parameter - `dimension`: Anzahl der Dimensionen für Vektoren… | `src/builder.rs` |
| `pub fn with_config(mut self, mut config: ContextraConfig) -> Self` | Überschreibt die Konfiguration vollständig mit einer bestehenden [`ContextraConfig`]. Überträgt auch eventuell in `config` enthaltene Passp… | `src/builder.rs` |
| `pub fn with_consolidation(mut self, enabled: bool, interval: Duration) -> Self` | Konfiguriert die automatische Hintergrund-Konsolidierung (Memory Consolidation) von Erinnerungen. # Parameter - `enabled`: Schaltet den per… | `src/builder.rs` |
| `pub fn with_distance_metric(mut self, metric: DistanceMetric) -> Self` | Legt die Distanzmetrik für die Ähnlichkeitssuche fest. # Parameter - `metric`: Metrik wie Kosinus-Ähnlichkeit (`Cosine`), Euklidischer Abst… | `src/builder.rs` |
| `pub fn with_embedder(mut self, embedder: Arc<dyn TextEmbeddingEngine>) -> Self` | Bindet eine benutzerdefinierte Implementierung des [`TextEmbeddingEngine`]-Ports ein. | `src/builder.rs` |
| `pub fn with_embedding_backend(mut self, backend: EmbeddingBackend) -> Self` | Wählt das Backend für Text-Embeddings (z. B. intern via Candle oder externer Dienst). | `src/builder.rs` |
| `pub fn with_encryption(mut self, mode: EncryptionMode) -> Self` | Konfiguriert den Verschlüsselungsmodus explizit. Validiert bei Passphrasen sofort, dass diese nicht leer sind oder nur aus Leerzeichen best… | `src/builder.rs` |
| `pub fn with_encryption_passphrase(self, passphrase: impl Into<String>) -> Self` | Bequeme Methode zum Setzen einer Passphrase für die Speicherverschlüsselung. Kapselt die Passphrase direkt in einem [`Zeroizing<String>`],… | `src/builder.rs` |
| `pub fn with_max_elements(mut self, max_elements: usize) -> Self` | Begrenzt die maximale Anzahl an Vektorelementen im Index. # Parameter - `max_elements`: Maximalwert (z. B. 100_000). | `src/builder.rs` |
| `pub fn with_storage_path(mut self, path: impl Into<PathBuf>) -> Self` | Setzt das Speicherverzeichnis für die Datenbankdateien (LSM-SSTables, WAL, Indizes). # Parameter - `path`: Pfad im Dateisystem (z. B. `/var… | `src/builder.rs` |
| `pub fn builder(dimension: usize) -> ContextraBuilder` | Erzeugt einen neuen [`ContextraBuilder`] zur Konfiguration und Instanziierung der Datenbank [`Contextra`]. # Parameter - `dimension`: Die A… | `src/lib.rs` |
| `pub async fn open(path: impl AsRef<std::path::Path>) -> Result<Contextra, ContextraError>` | Öffnet oder erstellt eine [`Contextra`]-Datenbankinstanz am angegebenen Dateisystempfad mit Standardkonfiguration. Verwendet standardmäßig… | `src/lib.rs` |
| `pub async fn open_with_config( path: impl AsRef<std::path::Path>, config: ContextraConfig, ) -> Result<Contextra, ContextraError>` | Öffnet oder erstellt eine [`Contextra`]-Datenbankinstanz mit einer explizit übergebenen Konfiguration. # Parameter - `path`: Dateipfad zum… | `src/lib.rs` |
| `pub fn new(generator: Arc<dyn LlmTextGenerator>) -> Self` | Erstellt einen neuen `LlmQueryRewriter` mit Standardgrenzwerten: - `max_subqueries`: 3 alternative Abfragen - `max_context_results`: 3 Doku… | `src/query_rewriter.rs` |
| `pub async fn rewrite_query( &self, original_query: &str, current_results: &[ScoredEntry], ) -> Result<Vec<String>>` | Öffentlicher Einstiegspunkt zur asynchronen Umformulierung einer Suchanfrage. | `src/query_rewriter.rs` |
| `pub fn with_max_context_results(mut self, n: usize) -> Self` | Konfiguriert die maximale Anzahl an bestehenden Suchergebnissen, die als Kontext in den Prompt fließen. | `src/query_rewriter.rs` |
| `pub fn with_max_snippet_chars(mut self, n: usize) -> Self` | Konfiguriert die maximale Textlänge (in Zeichen) für Textausschnitte (Snippets) im Prompt. | `src/query_rewriter.rs` |
| `pub fn with_max_subqueries(mut self, n: usize) -> Self` | Konfiguriert die maximale Anzahl an generierten Teilabfragen. | `src/query_rewriter.rs` |


---

## `contextra-mcp`

| Attribut | Wert |
|---|---|
| **Ring** | 4 — Ring 4 — Boundary & Composition Roots |
| **Status** | In Migration |
| **Zweck** | Stdio-JSON-RPC MCP-Server-Protokoll-Adapter. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra`, `contextra-ports`, `contextra-rank`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `serde`, `serde_json`, `thiserror`, `tokio`, `tracing`, `tracing-subscriber`, `unicode-normalization` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod config;
pub mod degraded;
pub mod explain;
pub mod io;
pub mod prompt_injection;
pub mod protocol;
pub mod sandbox;
pub mod server;
pub mod server_dispatch;
pub mod server_tools;
pub mod tools_crud;
pub mod tools_erase;
pub mod validation;
pub use config::*;
pub use degraded::NoEmbedder;
pub use explain::{ExplainRequest, ExplainResponse};
pub use io::{read_line_bounded, MAX_RPC_BYTES, MAX_SEARCH_QUERY_BYTES};
pub use prompt_injection::{ PromptInjectionConfig, PromptInjectionGuard, QuarantinePolicy, SecurityAuditLogger, SecurityAuditRecord, DEFAULT_REDACTION_PLACEHOLDER, };
pub use server::McpServer;
pub use validation::{is_write_allowed_by_env, validate_collection_name};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |
| `test-utils` | `[]` |

### Öffentliche Datentypen — Structs (19)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `EmbeddingConfig` | `{ /// Provider type ("mock" in test/dev builds). Unconfigured when empty. pub provider: String, /// Optional expected dimension for index alignment verification.… }` | Embedding provider configuration settings. | `src/config.rs` |
| `ExplainRequest` | `{ /// Target document identifier. pub id: String, /// Target collection name (defaults to "default"). #[serde(default = "default_collection")] pub collection: St… }` | Request payload for `contextra_explain`. | `src/explain.rs` |
| `ExplainResponse` | `{ /// Document identifier. pub id: String, /// Collection name. pub collection: String, /// Detailed provenance record if available. #[serde(default, skip_serial… }` | Response payload for `contextra_explain`. | `src/explain.rs` |
| `JsonRpcError` | `{ pub code: i32, pub message: String, #[serde(skip_serializing_if = "Option::is_none")] pub data: Option<Value>, }` | — | `src/protocol.rs` |
| `JsonRpcRequest` | `{ pub jsonrpc: String, #[serde(default)] pub id: Option<Value>, pub method: String, #[serde(default)] pub params: Value, }` | — | `src/protocol.rs` |
| `JsonRpcResponse` | `{ pub jsonrpc: String, pub id: Option<Value>, #[serde(skip_serializing_if = "Option::is_none")] pub result: Option<Value>, #[serde(skip_serializing_if = "Option:… }` | — | `src/protocol.rs` |
| `LlmConfig` | `{ /// Provider type ("mock" in test/dev builds). Unconfigured when empty. pub provider: String, }` | LLM provider configuration settings. | `src/config.rs` |
| `McpSandbox` | `{ policy: SandboxPolicy, }` | MCP Sandbox: validiert Tool-Calls gegen die [`SandboxPolicy`] und begrenzt deren Laufzeit. | `src/sandbox.rs` |
| `McpServer` | `{ pub db: Arc<Contextra>, pub embedder: Arc<dyn EmbeddingProvider>, pub sandbox: Arc<McpSandbox>, pub injection_guard: Arc<PromptInjectionGuard>, pub tenant_id:… }` | — | `src/server.rs` |
| `MockEmbedder` | `{ dimension: usize, all_zero: bool, }` | Fallback Mock Embedder (Test & dev utilities only). | `src/config.rs` |
| `MockLlmGenerator` | `(tuple/unit)` | Fallback Mock LLM Text Generator (Test & dev utilities only). | `src/config.rs` |
| `NoEmbedder` | `(tuple/unit)` | Platzhalter ohne Embedding-Fähigkeit. | `src/degraded.rs` |
| `NormalizedPattern` | `{ pub original: String, pub collapsed: String, pub no_ws: String, }` | Vornormalisiertes Injection-Pattern zur Performance-Optimierung. | `src/prompt_injection/guard.rs` |
| `PromptInjectionConfig` | `{ #[serde(default)] pub policy: QuarantinePolicy, #[serde(default = "default_redaction_placeholder")] pub redaction_placeholder: String, #[serde(default)] pub au… }` | Konfiguration zur Initialisierung aus einer externen Konfigurationsdatei. | `src/prompt_injection/policy.rs` |
| `PromptInjectionGuard` | `{ policy: QuarantinePolicy, pub redaction_placeholder: String, patterns: Vec<String>, normalized_patterns: Vec<NormalizedPattern>, audit_logger: SecurityAuditLog… }` | Signatur- und phrasenbasierter Prompt-Injection-Erkennungsfilter. Erkennt bekannte Angriffsmuster (direkte Phrasen, whitespace-verschleierte Variante… | `src/prompt_injection/guard.rs` |
| `SandboxPolicy` | `{ pub allow_db_reads: bool, pub allow_db_writes: bool, pub allow_code_execution: bool, /// Cloud-Egress erlaubt? Standardmäßig `false` (additiv zu Layer 1/4 Egre… }` | Konfiguration der Sandbox-Policy. | `src/sandbox.rs` |
| `SecurityAuditLogger` | `{ file_path: Option<PathBuf>, in_memory_records: Arc<Mutex<Vec<SecurityAuditRecord>>>, }` | Separater Audit-Logger für Sicherheitsvorfälle (vollständig isoliert vom Vektor-Index). | `src/prompt_injection/audit.rs` |
| `SecurityAuditRecord` | `{ pub timestamp: String, pub event_type: String, pub doc_id: String, pub collection: String, pub pattern_matched: String, pub action_taken: String, }` | Struktur für Sicherheits-Audit-Logeinträge bei Auslösung des `Escalate`-Modus. | `src/prompt_injection/audit.rs` |
| `ToolDefinition` | `{ pub name: &'static str, pub category: ToolCategory, pub description: &'static str, pub input_schema: fn() -> Value, }` | Definition eines MCP-Tools mit Name, Kategorie, Beschreibung und JSON-Schema. | `src/sandbox.rs` |

### Öffentliche Datentypen — Enums (3)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `McpError` | `#[error("{0}")] ParseError(String), #[error("{0}")] InvalidRequest(String), #[error("{0}")] MethodNotFound(String), #[error("{0}")] InvalidParams(String), #[error("{0}")] InternalError(String),` | MCP Error representation matching standard JSON-RPC 2.0 error codes. | `src/protocol.rs` |
| `QuarantinePolicy` | `/// Verdächtige Texte werden durch einen neutralen Platzhalter ersetzt (Default). #[default] Strict, /// **WARNUNG (UNSICHER)**: Text wird unverändert durchgereicht, lediglich das Flag /// `suspiciou…` | Konfigurierbare Quarantäne-Policy für die Prompt-Injection-Behandlung. **SICHERHEITSHINWEIS & HEURISTIK-LIMITATION**: Pattern-Matching und Normalisie… | `src/prompt_injection/policy.rs` |
| `ToolCategory` | `/// Read-only Datenbankoperationen (immer erlaubt). DatabaseRead, /// Schreibende Datenbankoperationen (erfordern explizite Freigabe). DatabaseWrite, /// Destructive erasure operation, separately cla…` | Erlaubte MCP-Tool-Kategorien (Whitelist-Prinzip). | `src/sandbox.rs` |

### Konstanten (7)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `DEFAULT_REDACTION_PLACEHOLDER` | `&str` | Neutraler Standard-Platzhalter für als verdächtig erkannten Text im Strict/Escalate-Modus. |
| `MAX_BATCH_SIZE` | `usize` | Maximale Anzahl von Elementen in einem JSON-RPC Batch-Request (Schutz gegen Batch-DoS). |
| `MAX_JSON_DEPTH` | `usize` | Maximale Rekursionstiefe für eingehende JSON-RPC Payloads (Schutz gegen Stack-Overflow). |
| `MAX_RECURSION_DEPTH` | `usize` | — |
| `MAX_RPC_BYTES` | `usize` | Maximum allowed single JSON-RPC message size via stdio (4 MB). |
| `MAX_SEARCH_QUERY_BYTES` | `usize` | Maximum allowed search query length in bytes (64 KB). |
| `TOOL_REGISTRY` | `&[ToolDefinition]` | Single Source of Truth für MCP-Tool-Registrierung, Discovery (`tools/list`) und -Klassifizierung. ## Tool-Kategorie-Tabelle | Werkzeug | Kategorie |… |

### Öffentliche Funktionen (70)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn available_compiled_providers() -> Vec<&'static str>` | Returns the list of currently compiled provider identifiers. | `src/config.rs` |
| `pub fn build_generator(&self) -> Result<Arc<dyn LlmTextGenerator>, ContextraError>` | Instantiates the configured `LlmTextGenerator` as an `Arc<dyn LlmTextGenerator>`. | `src/config.rs` |
| `pub fn build_provider(&self) -> Result<Arc<dyn EmbeddingProvider>, ContextraError>` | Instantiates the configured `EmbeddingProvider` as an `Arc<dyn EmbeddingProvider>` and runs startup probe. | `src/config.rs` |
| `pub fn create_embedding_provider( provider_type: Option<&str>, ) -> Result<Arc<dyn EmbeddingProvider>, ContextraError>` | Dynamically constructs an `EmbeddingProvider` implementation based on provider identifier. | `src/config.rs` |
| `pub fn create_llm_text_generator( provider_type: Option<&str>, ) -> Result<Arc<dyn LlmTextGenerator>, ContextraError>` | Dynamically constructs an `LlmTextGenerator` implementation based on provider identifier. | `src/config.rs` |
| `pub fn from_env() -> Self` | Loads configuration from environment variables with fallbacks. | `src/config.rs` |
| `pub fn from_env() -> Self` | Loads configuration from environment variables with fallbacks. | `src/config.rs` |
| `pub fn new(dimension: usize) -> Self` | — | `src/config.rs` |
| `pub fn provider_opt(&self) -> Option<&str>` | — | `src/config.rs` |
| `pub fn provider_opt(&self) -> Option<&str>` | — | `src/config.rs` |
| `pub fn verify_embedding_provider( provider: &dyn EmbeddingProvider, expected_dim: Option<usize>, ) -> Result<(), ContextraError>` | Startup embedding self-test (probe) verifying provider functionality. | `src/config.rs` |
| `pub fn with_expected_dim(mut self, dim: usize) -> Self` | — | `src/config.rs` |
| `pub fn with_zero_vectors(dimension: usize) -> Self` | — | `src/config.rs` |
| `pub async fn backfill_pending(&self) -> Result<usize, ContextraError>` | Holt `pending`-Embeddings aller Collections in Batches nach; liefert deren Anzahl. Bricht beim ersten Embedding-Fehler ab; der Rest bleibt… | `src/degraded.rs` |
| `pub async fn check_fingerprints(&self) -> Result<(), ContextraError>` | Prüft alle vorhandenen Collections, ohne zu schreiben. # Errors [`ContextraError::ModelMismatch`] bei Abweichung. | `src/degraded.rs` |
| `pub fn shared() -> Arc<dyn EmbeddingProvider>` | Als Port-Objekt für [`McpServer`]. | `src/degraded.rs` |
| `pub fn with_embedding_fingerprint(mut self, fingerprint: EmbeddingFingerprint) -> Self` | Fingerprint des Embedders; wird je Collection bei der ersten Einfügung festgeschrieben. | `src/degraded.rs` |
| `pub async fn read_line_bounded<R: tokio::io::AsyncBufRead + Unpin>( reader: &mut R, buf: &mut String, max_bytes: usize, ) -> std::io::Result<usize>` | Reads a single line from an async reader into `buf` up to `max_bytes`. If the line exceeds `max_bytes`, consumes and discards the remainder… | `src/io.rs` |
| `pub fn get_recorded_events(&self) -> Vec<SecurityAuditRecord>` | — | `src/prompt_injection/audit.rs` |
| `pub fn log_event(&self, record: SecurityAuditRecord)` | — | `src/prompt_injection/audit.rs` |
| `pub fn new(file_path: Option<PathBuf>) -> Self` | — | `src/prompt_injection/audit.rs` |
| `pub fn audit_logger(&self) -> &SecurityAuditLogger` | — | `src/prompt_injection/guard.rs` |
| `pub fn clock(&self) -> &Arc<dyn Clock>` | — | `src/prompt_injection/guard.rs` |
| `pub fn collapse_whitespace(s: &str) -> String` | Collapsiert aufeinanderfolgende Whitespaces zu einem einzelnen Leerzeichen. | `src/prompt_injection/guard.rs` |
| `pub fn decode_base64(input: &str) -> Option<Vec<u8>>` | Versucht, einen Base64-String (Standard oder URL-Safe) ohne Panics zu dekodieren. | `src/prompt_injection/guard.rs` |
| `pub fn default_patterns() -> Vec<String>` | Gibt die Standard-Erkennungsmuster zurück. Enthält: - 16 englische Kern-Patterns (Token-Marker, direkte Befehle) - 9 deutsche Patterns (Pro… | `src/prompt_injection/guard.rs` |
| `pub fn detect(&self, text: &str) -> Option<String>` | Prüft den Eingabetext auf bekannte Prompt-Injection-Muster unter Verwendung von Normalisierung, Whitespace-Analysen und rekursiver Base64-D… | `src/prompt_injection/guard.rs` |
| `pub fn detect_recursive(&self, text: &str, depth: usize) -> Option<String>` | Rekursive Injektions-Erkennung mit harter Tiefenbegrenzung (max. Tiefe 2 für Base64-Dekodierung). | `src/prompt_injection/guard.rs` |
| `pub fn extract_base64_candidates(text: &str) -> Vec<&str>` | Extrahiert kandidate Base64-Substrings (Länge >= 16) aus einem Eingabetext. | `src/prompt_injection/guard.rs` |
| `pub fn from_env() -> Self` | Erstellt eine Instanz basierend auf Umgebungsvariablen. | `src/prompt_injection/guard.rs` |
| `pub fn is_zero_width(c: char) -> bool` | Prüft ob ein Zeichen ein Zero-Width- oder unsichtbares Steuer-Zeichen ist. | `src/prompt_injection/guard.rs` |
| `pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String>` | Lädt die Konfiguration aus einer externen JSON- oder TOML-Datei. | `src/prompt_injection/guard.rs` |
| `pub fn new( policy: QuarantinePolicy, redaction_placeholder: String, patterns: Vec<String>, audit_logger: SecurityAuditLogger, ) -> Self` | — | `src/prompt_injection/guard.rs` |
| `pub fn normalize_text(text: &str) -> String` | Normalisiert den Eingabetext (Zero-Width-Stripping, NFKC Normalisierung, Skeletonisierung, Lowercasing). | `src/prompt_injection/guard.rs` |
| `pub fn patterns(&self) -> &[String]` | — | `src/prompt_injection/guard.rs` |
| `pub fn policy(&self) -> QuarantinePolicy` | — | `src/prompt_injection/guard.rs` |
| `pub fn process_result( &self, doc_id: &str, collection: &str, obj: &mut serde_json::Map<String, serde_json::Value>, ) -> bool` | Prüft und verarbeitet das JSON-Ergebnisobjekt eines Such- oder Get-Aufrufs. Wendet die konfigurierte `QuarantinePolicy` an und liefert `tru… | `src/prompt_injection/guard.rs` |
| `pub fn skeletonize_char(c: char) -> char` | Mappt gängige kyrillische und griechische Homoglyphen (Confusables) auf ihre lateinischen Äquivalente. | `src/prompt_injection/guard.rs` |
| `pub fn strip_whitespace(s: &str) -> String` | Entfernt sämtliche Whitespaces vollständig (zur Erkennung von Zeichen-Einstreuung). | `src/prompt_injection/guard.rs` |
| `pub fn with_clock(mut self, clock: Arc<dyn Clock>) -> Self` | — | `src/prompt_injection/guard.rs` |
| `pub fn default_redaction_placeholder() -> String` | — | `src/prompt_injection/policy.rs` |
| `pub fn from_env() -> Self` | — | `src/prompt_injection/policy.rs` |
| `pub fn code(&self) -> i32` | — | `src/protocol.rs` |
| `pub fn err(id: Option<Value>, code: i32, message: impl Into<String>) -> Self` | — | `src/protocol.rs` |
| `pub fn internal_error(msg: impl Into<String>) -> Self` | — | `src/protocol.rs` |
| `pub fn invalid_params(msg: impl Into<String>) -> Self` | — | `src/protocol.rs` |
| `pub fn invalid_request(msg: impl Into<String>) -> Self` | — | `src/protocol.rs` |
| `pub fn measure_json_depth(val: &Value) -> usize` | Ermittelt die Schachtelungstiefe eines JSON-Value. | `src/protocol.rs` |
| `pub fn method_not_found(msg: impl Into<String>) -> Self` | — | `src/protocol.rs` |
| `pub fn ok(id: Option<Value>, result: Value) -> Self` | — | `src/protocol.rs` |
| `pub fn parse_error(msg: impl Into<String>) -> Self` | — | `src/protocol.rs` |
| `pub fn response_from_error(id: Option<Value>, err: McpError) -> JsonRpcResponse` | Helper function to convert an `McpError` directly into a `JsonRpcResponse`. | `src/protocol.rs` |
| `pub fn validate_json_depth(val: &Value, max_depth: usize) -> Result<(), McpError>` | Validiert, dass ein JSON-Value die maximale Tiefe nicht überschreitet. | `src/protocol.rs` |
| `pub fn classify_method(method: &str) -> ToolCategory` | — | `src/sandbox.rs` |
| `pub async fn execute_with_timeout<F, T, E>( &self, tool_name: &str, fut: F, ) -> std::result::Result<T, E> where F: std::future::Future<Output = std::result::Result<T, E>>, E: From<ContextraError>,` | Führt eine Asynchrone Tool-Future mit Timeout gemäß SandboxPolicy aus. | `src/sandbox.rs` |
| `pub fn new(policy: SandboxPolicy) -> Self` | Erstellt eine neue Sandbox-Instanz. | `src/sandbox.rs` |
| `pub fn policy(&self) -> &SandboxPolicy` | Gibt die aktuell konfigurierte SandboxPolicy zurück. | `src/sandbox.rs` |
| `pub fn try_classify_method(method: &str) -> Result<ToolCategory>` | Klassifiziert den MCP-Tool-Namen strikt anhand von `TOOL_REGISTRY`. Gibt `Err(ContextraError::InvalidInput("unknown tool"))` zurück, falls… | `src/sandbox.rs` |
| `pub fn validate_tool_call(&self, method: &str, _params: &Value) -> Result<()>` | Validiert ob ein Tool-Call erlaubt ist. HINWEIS: Unbekannte Tool-Namen (die nicht in `TOOL_REGISTRY` gelistet sind) werden sofort per `try_… | `src/sandbox.rs` |
| `pub fn new( db: Arc<Contextra>, embedder: Arc<dyn EmbeddingProvider>, ) -> Result<Self, ContextraError>` | — | `src/server.rs` |
| `pub async fn run_stdio(self: Arc<Self>) -> Result<(), Box<dyn std::error::Error>>` | Startet den MCP stdio-Loop. Liest zeilenweise von stdin, dispatcht JSON-RPC-Requests und schreibt Antworten als einzelne JSON-Zeile nach st… | `src/server.rs` |
| `pub fn with_erase_enabled(mut self, enabled: bool) -> Self` | Enables the destructive erase tools for this server instance. | `src/server.rs` |
| `pub fn with_injection_guard(mut self, injection_guard: Arc<PromptInjectionGuard>) -> Self` | — | `src/server.rs` |
| `pub fn with_sandbox( db: Arc<Contextra>, embedder: Arc<dyn EmbeddingProvider>, sandbox: Arc<McpSandbox>, ) -> Self` | — | `src/server.rs` |
| `pub fn with_tenant_id(mut self, tenant_id: Option<TenantId>) -> Self` | — | `src/server.rs` |
| `pub fn with_write_permission( db: Arc<Contextra>, embedder: Arc<dyn EmbeddingProvider>, allow_db_writes: bool, ) -> Result<Self, ContextraError>` | — | `src/server.rs` |
| `pub async fn handle(&self, req: JsonRpcRequest) -> JsonRpcResponse` | — | `src/server_dispatch.rs` |
| `pub async fn handle_value(&self, val: Value) -> Option<Value>` | Verarbeitet einen Parsed JSON-RPC 2.0 Request (Einzelanfrage, Notification oder Batch Array). Gibt `Some(Value)` zurück, falls eine Antwort… | `src/server_dispatch.rs` |
| `pub fn is_write_allowed_by_env() -> bool` | Checks whether database write access is explicitly enabled via environment variable `CONTEXTRA_MCP_ALLOW_WRITE`. | `src/validation.rs` |
| `pub fn validate_collection_name(name: &str) -> Result<(), McpError>` | MCP-Server mit stdio-Transport (JSON-RPC 2.0). stdout ist dem Protokoll vorbehalten — Logs gehen ausschließlich nach stderr. | `src/validation.rs` |


---

## `contextra-testkit`

| Attribut | Wert |
|---|---|
| **Ring** | 99 — Tooling (Cross-Ring) |
| **Status** | Fertig (Tooling) |
| **Zweck** | Deterministische Test-Utilities (ManualClock, InMemoryStorageEngine, FaultVfs). |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `bytes`, `parking_lot`, `tracing` |

### Architekturbeschreibung

# Crate `contextra-testkit`  Deterministische Test-Utilities, Mocks, In-Memory-Referenzimplementierungen und Konformitätsprüfsuiten für das Contextra-System.  ## Ring & Architektur-Einordnung - **Ring:** Werkzeug / Tooling (außerhalb der numerischen Ringe 0 bis 4). - **Klasse:** Werkzeug (`—`). - **Sicherheits-Invariante (INV-EMBED-1):** `contextra-testkit` darf ausschließlich als `[dev-dependencies]` in Produktions-Crates eingebunden werden und niemals in Release-Binaries oder produktiven Abhängigkeiten landen. - **Unsafe-Code:** Ausdrücklich verboten über `#![forbid(unsafe_code)]`.  ## Bereitgestellte Hauptkomponenten - [`ManualClock`]: Deterministische, manuell steuerbare Uhr (implementiert `Clock`-Port). - [`FaultVfs`]: Virtuelles Dateisystem mit kontrollierter Fehlerinjektion für I/O- und fsync-Fehler. - [`InMemoryStorageEngine`]: Transaktionale In-Memory-Speicher-Engine mit Rollback-Unterstützung. - [`InMemoryVectorIndex`]: In-Memory-Vektorindex mit Cosine-Distanzberechnung. - [`InMemoryTextIndex`]: In-Memory-Volltextindex (BM25-ähnlich). - [`InMemoryGraphIndex`]: In-Memory-Graphindex für Kanten- und Knotentraversierung. - [`ReferenceModel`]: Referenzmodell zur Validierung von MVCC-Isolationsstufen (Multi-Version Concurrency Control). - [`mocks`]: Mocks für Embedder und Metriken (`MockEmbedder`, `TestMetricsSink`). - [`conformance`]: Standardisierte Konformitätstests für Ports (Clock, RNG, Storage, Vector, etc.).  ## Löschkette (Feature `erasure-conformance`) `crash_vfs`, `gates`, `erasure_mocks`, `conformance::erasure_layer`, `erasure_model`, `canary`.  ## Abhängigkeiten - **Normal:** `contextra-ports`, `contextra-types`, `bytes`, `parking_lot`, `tracing`. - **Wird eingebunden von:** `contextra`, `contextra-checkpoint`, `contextra-crypto`, `contextra-engine`, `contextra-graph`, `contextra-store`.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod conformance;
pub mod crash_vfs;
pub mod gates;
pub mod erasure_mocks;
pub mod canary;
pub mod erasure_model;
pub mod fault_vfs;
pub mod in_memory_graph;
pub mod in_memory_store;
pub mod in_memory_text;
pub mod in_memory_vector;
pub mod manual_clock;
pub mod mocks;
pub mod reference_model;
pub mod bench_support;
pub mod doubles { .. }
pub mod fault { .. }
pub mod model { .. }
pub use crate::in_memory_graph::InMemoryGraphIndex;
pub use crate::in_memory_store::InMemoryStorageEngine;
pub use crate::in_memory_text::InMemoryTextIndex;
pub use crate::in_memory_vector::InMemoryVectorIndex;
pub use crate::manual_clock::ManualClock;
pub use crate::mocks::*;
pub use crate::fault_vfs::{FaultConfig, FaultVfs};
pub use crate::reference_model::{RefOp, ReferenceModel};
pub use fault_vfs::{FaultConfig, FaultVfs};
pub use in_memory_graph::InMemoryGraphIndex;
pub use in_memory_store::InMemoryStorageEngine;
pub use in_memory_text::InMemoryTextIndex;
pub use in_memory_vector::InMemoryVectorIndex;
pub use manual_clock::ManualClock;
pub use mocks::*;
pub use reference_model::{RefOp, ReferenceModel};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["testkit", "erasure-conformance"]` |
| `testkit` | `[]` |
| `erasure-conformance` | `[]` |

### Schnittstellen — Public Traits (2)

**`LayerFixture`** — *Fixture-Vertrag einer zu prüfenden Schicht. Gegenüber 13 §5.1 sind `neighbor_docs`, `state_digest`, `foreign_key` und `direct_blocked_reads` ergänzt: ohne sie sind C1/C2, C3 und C7 nicht prüfbar.* (`src/conformance/erasure_layer.rs`)

```rust
pub trait LayerFixture : Send + Sync {
/// Geprüfte Schicht.
    type Layer: ErasureLayer;
    /// Neue Fixture über `vfs`.
    fn new(vfs: CrashVfs) -> Self;
    /// Die Schicht.
    fn layer(&self) -> &Self::Layer;
    /// Füllt Scope-Dokumente und Nachbarn deterministisch.
    fn seed(&self, n_scope: usize, n_neighbor: usize);
    /// Aufgelöster Scope. Muss die Scope-Dokumente als [`DocScope::Set`] führen.
    fn scope(&self) -> ResolvedScope;
    /// Nachbardokumente.
    fn neighbor_docs(&self) -> Vec<DocId>;
    /// Kanonischer Digest aller Zustände außerhalb des Scopes.
    fn neighbor_digest(&self) -> [u8; 32];
    /// Kanonischer Digest des gesamten durablen Schichtzustands.
    fn state_digest(&self) -> [u8; 32];
    /// Setzt ein Restobjekt des Scopes absichtlich zurück.
    fn plant_residue(&self);
    /// Fehlerinjektion.
    fn inject_fault(&self, f: FaultSpec);
    /// Scope-prüfender Reader.
    fn reader(&self) -> Arc<dyn PrivilegedRead>;
    /// Existierender Schlüssel außerhalb des Scopes.
    fn foreign_key(&self) -> Vec<u8>;
    /// Gate der Fixture.
    fn gate(&self) -> Arc<dyn ReadGate>;
    /// Suchpfad der Schicht.
    fn is_visible(&self, doc: DocId) -> bool;
    /// Zugriffe der Schicht auf gesperrte Schlüssel am Reader vorbei.
    fn direct_blocked_reads(&self) -> u64;
}
```

**`SystemUnderTest`** — *System unter Test (Implementierung im jeweiligen E2E-Test, O-X4).* (`src/erasure_model.rs`)

```rust
pub trait SystemUnderTest {
/// **Alles**, was in irgendeiner Schicht noch auffindbar ist, inklusive Historie.
    fn inventory(&self) -> Result<Inventory, String>;
    /// Über den Suchpfad aktuell sichtbare Dokumente.
    fn visible(&self, tenant: TenantId) -> Result<BTreeSet<(String, DocId)>, String>;
}
```

### Öffentliche Datentypen — Structs (37)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AlwaysOpenGate` | `(tuple/unit)` | Gate ohne aktive Sperren. | `src/gates.rs` |
| `AlwaysRestrictedGate` | `(tuple/unit)` | Fail-closed-Gate: alles `Restricted`, nichts darf verworfen werden. | `src/gates.rs` |
| `Canary` | `{ /// 48 eindeutige Bytes (druckbares ASCII, auch als Text-/Term-Inhalt verwendbar). pub value_needle: Vec<u8>, /// Eindeutiger Dokumentschlüssel. pub key_needle… }` | Nadeln eines Canary-Dokuments. | `src/canary.rs` |
| `ConformanceFailure` | `{ /// Name der ausgeführten Suite (z. B. "StorageEngine", "VectorIndex", "Clock"). pub suite_name: &'static str, /// Name des spezifischen fehlgeschlagenen Testf… }` | Repräsentiert einen aufgetretenen Fehler während einer Konformitätsprüfung. **Zweck:** Enthält den Suitenamen, den konkreten Testfall und eine mensch… | `src/conformance/failure.rs` |
| `CrashLoopConfig` | `{ /// Seed jedes Laufs. pub seed: CrashSeed, /// Maximale Anzahl Läufe; darüber seed-gezogene Stichprobe. pub max_points: usize, }` | Konfiguration der Crash-Schleife. | `src/crash_vfs.rs` |
| `CrashLoopFailure` | `{ /// Crashpunkt; `None` für den Referenzlauf ohne Crash. pub point: Option<(u64, CrashPolicy)>, /// Ursache. pub message: String, }` | Verstoß in der Crash-Schleife. | `src/crash_vfs.rs` |
| `CrashPoint` | `{ /// Anzahl der vor dem Absturz ausgeführten Operationen. pub n: u64, /// Angewandte Neustart-Politik. pub policy: CrashPolicy, /// Operationsprotokoll bis zum… }` | Beschreibung eines geprüften Crashpunkts. | `src/crash_vfs.rs` |
| `CrashReport` | `{ /// Operationen des ungestörten Laufs. pub total_ops: u64, /// Geprüfte `(n, policy)`-Paare. pub runs: usize, /// `true`, wenn nur eine Stichprobe lief. pub sa… }` | Ergebnis einer vollständig bestandenen Crash-Schleife. | `src/crash_vfs.rs` |
| `CrashSeed` | `(tuple/unit)` | Startwert aller seed-gesteuerten Entscheidungen. | `src/crash_vfs.rs` |
| `CrashVfs` | `{ state: Arc<Mutex<State>>, }` | Deterministisches In-Memory-Dateisystem mit Absturzsimulation. `Clone` teilt den Zustand. | `src/crash_vfs.rs` |
| `DocRecord` | `{ /// Nutzerschlüssel. pub key: String, /// Körper. pub body: Vec<u8>, /// Embedding-Rohbytes. pub embedding: Vec<u8>, /// Indexierte Terme. pub terms: BTreeSet<… }` | Inhalt eines Dokuments. | `src/erasure_model.rs` |
| `ErasureModel` | `{ kv: ReferenceModel, docs: BTreeMap<DocKey, DocRecord>, postings: BTreeMap<(TenantId, String, String), BTreeSet<DocId>>, graph: BTreeMap<ObjRef, BTreeSet<(Strin… }` | Sollzustand über alle Schichten. KV-Historie baut auf [`ReferenceModel`] auf. | `src/erasure_model.rs` |
| `FaultConfig` | `{ /// Schreiboperationen nach dieser Anzahl erfolgreicher Schreibvorgänge fehlschlagen lassen. pub fail_writes_after: Option<usize>, /// Sync- bzw. Flush-Operati… }` | Konfiguration für deterministische Fehlerinjektion in [`FaultVfs`]. **Zweck:** Ermöglicht Test-Cases die exakte Vorgabe von Fehlerbedingungen, beispi… | `src/fault_vfs.rs` |
| `FaultVfs` | `{ /// In-Memory Dateispeicher: Pfad -> Dateibytes. files: Arc<RwLock<BTreeMap<PathBuf, Vec<u8>>>>, /// Anzahl der versuchten Leseoperationen. read_count: Arc<Ato… }` | Simuliertes In-Memory-Dateisystem mit deterministischer Fehlerinjektion. **Zweck:** Dient als I/O-Testunterlage für Speichermodule (z. B. WAL und LSM… | `src/fault_vfs.rs` |
| `FileState` | `{ /// Inhalt, falls der Name durabel ist. pub durable: Option<Vec<u8>>, /// Inhalt, falls der Name flüchtig sichtbar ist. pub volatile: Option<Vec<u8>>, }` | Inhalt eines Pfades in beiden Zuständen (`None` = Name existiert dort nicht). | `src/crash_vfs.rs` |
| `Hit` | `{ /// Datei (bei Namenstreffern der Pfad selbst). pub path: PathBuf, /// Byteposition im Inhalt; `None` = Treffer im Dateinamen oder Linkziel. pub offset: Option… }` | Fundstelle. | `src/canary.rs` |
| `InMemoryGraphIndex` | `{ entities: Arc<RwLock<EntityMap>>, edges: Arc<RwLock<EdgeMap>>, staged: Arc<RwLock<StagedGraphTxMap>>, last_tx: Arc<RwLock<TxId>>, }` | Thread-sichere In-Memory-Referenzimplementierung von [`GraphIndex`] für Tests. **Zweck:** Ermöglicht Wissensgraph- und Beziehungstests ohne externe G… | `src/in_memory_graph.rs` |
| `InMemoryStorageEngine` | `{ /// Bestätigter globaler Datenbestand. data: Arc<RwLock<StoreDataMap>>, /// Unbestätigte Staging-Puffer nach Transaktions-ID geordnet. staged: Arc<RwLock<Stage… }` | Thread-sichere In-Memory-Implementierung von `StorageEngine` für Tests. **Zweck:** Ermöglicht Unit- und Integrationstests von Engines und Abfrageschi… | `src/in_memory_store.rs` |
| `InMemoryTextIndex` | `{ /// Bestätigter Dokumentendatenbestand. data: Arc<RwLock<TextMap>>, /// Unbestätigte Transaktionsänderungen. staged: Arc<RwLock<StagedTextTxMap>>, /// ID der l… }` | Thread-sichere In-Memory-Referenzimplementierung von [`TextIndex`] für Tests. **Zweck:** Ermöglicht Volltext- und Stichwortsuchen in Tests ohne exter… | `src/in_memory_text.rs` |
| `InMemoryVectorIndex` | `{ /// Erwartete Dimension der Vektoren. dim: usize, /// Bestätigter Vektordatenbestand. data: Arc<RwLock<VectorMap>>, /// Unbestätigte Staging-Änderungen nach Tr… }` | Thread-sichere Referenzimplementierung von [`VectorIndex`] für Tests. **Zweck:** Ermöglicht semantische Vektorsuchen in Unit- und Integrationstests,… | `src/in_memory_vector.rs` |
| `ManualClock` | `{ /// Nanosekunden seit UNIX_EPOCH (1970-01-01 00:00:00 UTC). nanos: AtomicU64, }` | Thread-sichere, manuell vorstellbare Uhr für reproduzierbare Tests. **Zweck:** Ermöglicht deterministische zeitabhängige Tests ohne Abhängigkeit von… | `src/manual_clock.rs` |
| `ManualIoBudget` | `{ remaining: Mutex<Option<u64>>, pressure: Mutex<PressureHint>, log: Mutex<Vec<(IoClass, u64)>>, }` | Manuell gesteuertes I/O-Budget; wartet nie, sondern meldet `Busy`. | `src/erasure_mocks.rs` |
| `MockEmbedder` | `{ /// Ziel-Dimensionalität der generierten Embeddings. pub dim: usize, /// Fester Ausgabevektor für reproduzierbare Assertions in Tests. pub fixed_output: Option… }` | Deterministischer Mock-Embedding-Provider für Testläufe. **Zweck:** Ermöglicht semantische Vektortests ohne teure oder nicht-deterministische externe… | `src/mocks.rs` |
| `MockErasureKernel` | `{ state: Arc<Mutex<KernelState>>, expected_layers: Vec<WitnessLayer>, reader_data: Arc<Mutex<BTreeMap<Vec<u8>, Bytes>>>, }` | In-Memory-Kernel, der ausschließlich erlaubte Zustandsübergänge zulässt. Das Gate bleibt ab `publish_gate` bis `Completed` gesetzt, auch über `Failed… | `src/erasure_mocks.rs` |
| `MockLayer` | `(tuple/unit)` | Referenzschicht: ein Dokument je Datei in [`CrashVfs`]. | `src/erasure_mocks.rs` |
| `MockLayerFixture` | `{ layer: MockLayer, reader: Arc<MockPrivilegedRead>, }` | [`LayerFixture`] um [`MockLayer`]; `D` wählt den Defekt zur Übersetzungszeit. | `src/erasure_mocks.rs` |
| `MockPrivilegedRead` | `{ scope: KeyScope, data: Mutex<BTreeMap<Vec<u8>, Bytes>>, violations: AtomicU64, }` | Scope-prüfender Reader über einer In-Memory-Tabelle. | `src/erasure_mocks.rs` |
| `MockProgressSink` | `{ records: Mutex<Vec<(WitnessLayer, LayerProgress)>>, fail_after: Mutex<Option<usize>>, }` | Zeichnet Fortschrittsmeldungen auf. | `src/erasure_mocks.rs` |
| `ModelDiff` | `{ /// Im Modell, aber nicht im System (beschädigte Nachbarn, Verlust). pub missing: Inventory, /// Im System, aber nicht im Modell (Wiederaufleben, Löschrest). p… }` | Abweichung zwischen Modell und System. | `src/erasure_model.rs` |
| `ObjRef` | `{ /// Mandant. pub tenant: TenantId, /// Objektname. pub name: String, }` | Graphobjekt, mandantengebunden. | `src/erasure_model.rs` |
| `OpRecord` | `{ /// Operationsart. pub kind: OpKind, /// FNV-1a-Hash des Pfades (bei `rename`/`link`: Zielpfad), siehe [`path_hash`]. pub path_hash: u64, }` | Protokolleintrag einer ausgeführten Operation. | `src/crash_vfs.rs` |
| `RecordingGate` | `{ inner: Arc<dyn ReadGate>, calls: Arc<Mutex<Vec<GateCall>>>, }` | Zeichnet jeden Aufruf auf und delegiert an ein inneres Gate. `Clone` teilt das Protokoll. | `src/gates.rs` |
| `ReferenceModel` | `{ /// Versionshistorie: Schlüssel -> Liste von (Sequenznummer, Optionaler Wert). #[allow(clippy::type_complexity)] history: BTreeMap<Vec<u8>, Vec<(u64, Option<Ve… }` | Deterministic, std-only MVCC reference model for Contextra store verification. **Zweck:** Bietet eine überprüfbare "Ground Truth" für Transaktionsiso… | `src/reference_model.rs` |
| `ScanOpts` | `{ /// Dokumentiert die Absicht; dateigestützte Mappings sind Dateiinhalt und werden /// ohnehin gelesen. Anonymer Speicher (Heap, Swap) wird **nie** durchsucht.… }` | Optionen des Scans. | `src/canary.rs` |
| `Scenario` | `{ run: Box<dyn FnOnce() -> std::result::Result<(), String>>, }` | Ausführbares Szenario. Fehler sind nach dem Crashpunkt erwartet, Panics nie. | `src/crash_vfs.rs` |
| `TestMetricsSink` | `{ /// Mutex-geschützte Liste aller eingegangenen Ereignisse. events: std::sync::Arc<std::sync::Mutex<Vec<MetricEvent>>>, }` | In-Memory-Implementierung von [`contextra_ports::MetricsSink`] für Tests. **Zweck:** Fängt alle Metrik-Aufrufe ab und speichert sie chronologisch in… | `src/mocks.rs` |
| `TreeSnapshot` | `{ /// Pfad → Zustände. pub files: BTreeMap<PathBuf, FileState>, }` | Abbild aller Dateien. | `src/crash_vfs.rs` |

### Öffentliche Datentypen — Enums (11)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `CrashPolicy` | `/// Nur Durables überlebt. DropUnsynced, /// Ungesyncte Schreibvorgänge überleben bis zu einem seed-gewählten Präfix je Datei. TornTail { /// Sektorgröße (1 = byte-genau, 512, 4096). sector: u32, },…` | Verhalten beim Neustart. | `src/crash_vfs.rs` |
| `Defect` | `/// Korrekte Schicht. #[default] None, /// C1: committet bei jedem Lauf erneut Einheiten. RecountsOnRerun, /// C2: überspringt beim Fortsetzen mit Cursor ein Dokument. SkipsOnResume, /// C3: veränder…` | Absichtlicher Fehler in [`MockLayer`]; jede Variante muss genau von der Suite erkannt werden. | `src/erasure_mocks.rs` |
| `Entry` | `/// KV-Version (`None` = Tombstone), inklusive Historie. Version { /// KV-Schlüssel, siehe [`kv_key`]. key: Vec<u8>, /// Sequenznummer. seq: u64, /// Wert. value: Option<Vec<u8>>, }, /// Aktuell sich…` | Ein beobachtbarer Eintrag in irgendeiner Schicht. | `src/erasure_model.rs` |
| `ErrKind` | `/// `ENOSPC`. NoSpace, /// `EIO`. Io, /// `EROFS`. ReadOnly,` | Injizierbare Fehlerart. | `src/crash_vfs.rs` |
| `FaultSpec` | `/// Transienter I/O-Fehler. Io, /// Korrupte Daten. Corrupt, /// Zeitüberschreitung (z. B. Lock). Timeout, /// Der Scanner findet seine Positivkontrolle nicht. BrokenScanner,` | Zu injizierender Fehler. | `src/conformance/erasure_layer.rs` |
| `FileKind` | `Wal, SealedWal, Sst, Manifest, Journal, Quarantine, PendingDelete, Temp, Other,` | Dateiarten, die der Canary-Scan fuer Loesch-Nachweise unterscheidet. | `src/canary.rs` |
| `GateCall` | `/// `is_active`. IsActive, /// `epoch`. Epoch, /// `check`. Check(Vec<u8>), /// `check_version`. CheckVersion(Vec<u8>, Seq), /// `check_prefix`. CheckPrefix(Vec<u8>), /// `discard_rule`. DiscardRule(…` | Protokollierter Gate-Aufruf. | `src/gates.rs` |
| `MetricEvent` | `/// Inkrement-Ereignis eines monotonen Zählers (Counter). Counter { /// Name der Metrik. name: String, /// Um wie viel der Zähler erhöht wurde. value: u64, /// Schlüssel-Wert-Labels (Tags) zur Dimens…` | Ein einzelnes aufgezeichnetes Metrik-Ereignis aus [`TestMetricsSink`]. **Zweck:** Dient in Test-Assertions der genauen Überprüfung, ob Instrumentieru… | `src/mocks.rs` |
| `Op` | `/// Anlegen oder vollständig ersetzen. Insert { /// Mandant. tenant: TenantId, /// Collection. collection: String, /// Dokument-ID. doc: DocId, /// Inhalt. record: DocRecord, }, /// Ersetzt ein vorha…` | Modelloperation. | `src/erasure_model.rs` |
| `OpKind` | `/// Datei oder Verzeichnis angelegt. Create, /// `write_at`. Write, /// `set_len` (auch `truncate` beim Öffnen). SetLen, /// `rename`. Rename, /// `remove_file` / `unlink`. Remove, /// `sync_data`. S…` | Art einer gezählten Operation. | `src/crash_vfs.rs` |
| `RefOp` | `/// Inserts or overwrites a key-value pair. Put { key: Vec<u8>, value: Vec<u8> }, /// Marks a key as deleted (tombstone). Delete { key: Vec<u8> },` | Operation for batch execution on the reference model. | `src/reference_model.rs` |

### Typ-Aliase (2)

| Alias | Definition | Beschreibung |
|---|---|---|
| `ConformanceResult` | `type ConformanceResult= Result<(), ConformanceFailure>` | Spezialisierter Result-Typ für Konformitätsläufe: `Ok(())` oder `Err(ConformanceFailure)`. |
| `Inventory` | `type Inventory= BTreeSet<Entry>` | Vollständiger Bestand eines Systems. |

### Konstanten (2)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `MOCK_QUARANTINE_ATTEMPTS` | `u32` | Versuche, nach denen ein Auftrag in Quarantäne geht. |
| `VALUE_NEEDLE_LEN` | `usize` | Länge der Wertnadel in Bytes. |

### Öffentliche Funktionen (109)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn require_real_fsync() -> io::Result<()>` | Reject durability measurements on fast-memory filesystems or ineffective fsync media. | `src/bench_support.rs` |
| `pub fn canary_scan(root: &Path, canary: &Canary) -> io::Result<Vec<Hit>>` | Scannt einen Canary sowohl in seiner Rohform als auch in JSON-escaped UTF-8-Darstellung. Binäre Nadeln werden unverändert gesucht; ihre JSO… | `src/canary.rs` |
| `pub fn classify(relative: &Path) -> FileKind` | Klassifiziert einen Pfad relativ zum Datenverzeichnis. | `src/canary.rs` |
| `pub fn from_seed(seed: u64, doc_id: u64) -> Self` | Deterministisch aus `seed`; `doc_id` ist die vom System vergebene ID. Kleine `doc_id`s ergeben kurze Dezimalnadeln mit zufälligen Treffern;… | `src/canary.rs` |
| `pub fn scan_tree(root: &Path, needles: &[&[u8]], opts: ScanOpts) -> io::Result<Vec<Hit>>` | Durchsucht `root` rekursiv (Inhalte, Namen, Linkziele). Symlinks werden nicht verfolgt. # Errors Fehlende Wurzel, nicht lesbare Einträge, S… | `src/canary.rs` |
| `pub fn run_clock_suite<C: Clock>(clock: &C) -> ConformanceResult` | Führt die vollständige Konformitätsprüfung für eine [`Clock`]-Implementierung durch. **Ablauf:** 1. Ruft zweimal hintereinander `monotonic_… | `src/conformance/clock.rs` |
| `pub async fn c1_idempotence<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult` | C1: Idempotenz. | `src/conformance/erasure_layer.rs` |
| `pub async fn c2_resumption<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult` | C2: Wiederaufnahme von jedem Cursor, auch in einer Fixture ohne Vorgeschichte im RAM. | `src/conformance/erasure_layer.rs` |
| `pub async fn c3_scope_isolation<F: LayerFixture>( make: impl Fn(CrashVfs) -> F, ) -> ConformanceResult` | C3: Scope-Isolation. | `src/conformance/erasure_layer.rs` |
| `pub async fn c4_witness_honesty<F: LayerFixture>( make: impl Fn(CrashVfs) -> F, ) -> ConformanceResult` | C4: Witness-Ehrlichkeit. | `src/conformance/erasure_layer.rs` |
| `pub async fn c5_fault_injection<F: LayerFixture>( make: impl Fn(CrashVfs) -> F, ) -> ConformanceResult` | C5: Fehlerinjektion. | `src/conformance/erasure_layer.rs` |
| `pub async fn c6_cancel_safety<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult` | C6: Abbruchsicherheit — kooperativ (Token) und durch Verwerfen des Futures. | `src/conformance/erasure_layer.rs` |
| `pub async fn c7_gate_respect<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult` | C7: Gate-Respekt. | `src/conformance/erasure_layer.rs` |
| `pub fn expected_error(self) -> (LayerErrorKind, &'static str)` | Erwartete Klassifikation (Spezifikation 06 §5.5) mit Detailtext. | `src/conformance/erasure_layer.rs` |
| `pub async fn k1_gate_idempotent<F: LayerFixture>( make: impl Fn(CrashVfs) -> F, ) -> ConformanceResult` | K1: `on_gate` ist idempotent und kurz. | `src/conformance/erasure_layer.rs` |
| `pub async fn k2_determinism<F: LayerFixture>(make: impl Fn(CrashVfs) -> F) -> ConformanceResult` | K2: Zwei Läufe liefern identische Cursorfolgen und Endzustände. | `src/conformance/erasure_layer.rs` |
| `pub fn new( suite_name: &'static str, test_case: &'static str, details: impl Into<String>, ) -> Self` | Erstellt eine neue [`ConformanceFailure`]-Instanz. | `src/conformance/failure.rs` |
| `pub async fn run_graph_index_suite<F, Fut, G>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = G>, G: GraphIndex,` | Führt die vollständige Konformitätsprüfung für eine [`GraphIndex`]-Implementierung durch. **Parameter:** - `factory`: Asynchrone Closure, d… | `src/conformance/graph.rs` |
| `pub fn run_metrics_sink_suite<M: MetricsSink>(sink: &M) -> ConformanceResult` | Führt die vollständige Konformitätsprüfung für eine [`MetricsSink`]-Implementierung durch. **Ablauf:** 1. Ruft in einem geschützten Block (… | `src/conformance/metrics.rs` |
| `pub fn run_rng_suite<R: Rng>(rng: &R) -> ConformanceResult` | Führt die vollständige Konformitätsprüfung für einen [`Rng`]-Port durch. **Ablauf:** 1. Zieht 3x `next_u64()` und verifiziert Varianz. 2. F… | `src/conformance/rng.rs` |
| `pub async fn run_storage_engine_suite<F, Fut, S>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = S>, S: StorageEngine,` | Führt die vollständige Konformitätsprüfung für eine [`StorageEngine`]-Implementierung durch. **Parameter:** - `factory`: Eine Closure, die… | `src/conformance/storage.rs` |
| `pub async fn run_text_index_suite<F, Fut, T>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = T>, T: TextIndex,` | Führt die vollständige Konformitätsprüfung für eine [`TextIndex`]-Implementierung durch. **Parameter:** - `factory`: Asynchrone Closure, di… | `src/conformance/text.rs` |
| `pub async fn run_vector_index_suite<F, Fut, V>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = V>, V: VectorIndex,` | Führt die vollständige Konformitätsprüfung für eine [`VectorIndex`]-Implementierung durch. **Parameter:** - `factory`: Asynchrone Closure,… | `src/conformance/vector.rs` |
| `pub fn run_vfs_suite<V: Vfs>(vfs: &V) -> ConformanceResult` | Führt die umfassende Konformitätsprüfsuite gegen eine gegebene [`Vfs`]-Instanz aus. **Geprüfte Verträge:** 1. `non_existent_read_fails`: Ni… | `src/conformance/vfs.rs` |
| `pub fn crash_after(&self, n: u64)` | Absturz **nach** der n-ten Operation (sie wird noch ausgeführt). `0` = sofort. | `src/crash_vfs.rs` |
| `pub fn crash_before(&self, n: u64)` | Absturz **vor** der n-ten Operation (1-basiert; sie wird nicht ausgeführt). | `src/crash_vfs.rs` |
| `pub fn fail_sync(&self, path_prefix: &Path, after: u64, errno: ErrKind)` | Syncs unter `path_prefix` schlagen nach `after` erfolgreichen dauerhaft fehl. | `src/crash_vfs.rs` |
| `pub fn fail_write(&self, path_prefix: &Path, after: u64, errno: ErrKind)` | Schreibende Operationen (`create`, `write_at`, `set_len`, `write_atomic`) unter `path_prefix` schlagen nach `after` erfolgreichen dauerhaft… | `src/crash_vfs.rs` |
| `pub fn find(&self, needle: &[u8]) -> Vec<PathBuf>` | Pfade, deren durabler oder flüchtiger Inhalt `needle` enthält. | `src/crash_vfs.rs` |
| `pub fn for_each_crash_point<F>( setup: impl Fn(&CrashVfs) -> Scenario, policies: &[CrashPolicy], check: F, ) -> std::result::Result<CrashReport, CrashLoopFailure> where F: Fn(&CrashVfs, CrashPoint) -> std::result::Result<(), String>,` | Bricht das Szenario nach jeder Operation `n ∈ 0..=N` unter jeder Politik ab, startet neu und ruft `check` (Wiederaufnahme und Endzustandspr… | `src/crash_vfs.rs` |
| `pub fn for_each_crash_point_with<F>( config: &CrashLoopConfig, setup: impl Fn(&CrashVfs) -> Scenario, policies: &[CrashPolicy], check: F, ) -> std::result::Result<CrashReport, CrashLoopFailure> where F: Fn(&CrashVfs, CrashPoint) -> std::result::Result<(), Str…` | [`for_each_crash_point`] mit expliziter Konfiguration. | `src/crash_vfs.rs` |
| `pub fn is_crashed(&self) -> bool` | `true`, sobald der Crashpunkt erreicht wurde. | `src/crash_vfs.rs` |
| `pub fn last_ops(&self) -> Vec<OpRecord>` | Vollständiges Operationsprotokoll in Ausführungsreihenfolge. | `src/crash_vfs.rs` |
| `pub fn link(&self, from: &Path, to: &Path) -> io::Result<()>` | Testhilfe: Hardlink (zwei Namen, ein Inode). Nicht Teil des `Vfs`-Ports. | `src/crash_vfs.rs` |
| `pub fn mark(&self, name: &str)` | Benannter Marker am aktuellen Op-Zähler (nur für Szenario-Code, nie für Code unter Test). | `src/crash_vfs.rs` |
| `pub fn marks(&self) -> Vec<(String, u64)>` | Gesetzte Marker als `(Name, Op-Zähler)`. | `src/crash_vfs.rs` |
| `pub fn new(seed: CrashSeed) -> Self` | Leeres, nicht abgestürztes Dateisystem. | `src/crash_vfs.rs` |
| `pub fn new(run: impl FnOnce() -> std::result::Result<(), String> + 'static) -> Self` | Verpackt den Szenariokörper. | `src/crash_vfs.rs` |
| `pub fn op_count(&self) -> u64` | Anzahl ausgeführter mutierender Operationen. | `src/crash_vfs.rs` |
| `pub fn path_hash(path: &Path) -> u64` | Deterministischer Pfad-Hash für [`OpRecord`]. | `src/crash_vfs.rs` |
| `pub fn restart(&self, policy: CrashPolicy) -> CrashVfs` | Zustand nach Neustart gemäß `policy` als frisches Dateisystem. `self` bleibt unverändert. | `src/crash_vfs.rs` |
| `pub fn seed(&self) -> CrashSeed` | Seed dieser Instanz. | `src/crash_vfs.rs` |
| `pub fn snapshot_tree(&self) -> TreeSnapshot` | Alle Dateien mit durablem und flüchtigem Inhalt (auch nach einem Crash lesbar). | `src/crash_vfs.rs` |
| `pub fn fail_after(&self, n: usize)` | Ab der `n+1`-ten Meldung schlägt `record` fehl. | `src/erasure_mocks.rs` |
| `pub fn insert(&self, key: impl Into<Vec<u8>>, value: impl Into<Bytes>)` | Legt einen Eintrag an. | `src/erasure_mocks.rs` |
| `pub fn insert_data(&self, key: impl Into<Vec<u8>>, value: impl Into<Bytes>)` | Daten, die [`ErasureKernel::privileged_reader`] sichtbar macht. | `src/erasure_mocks.rs` |
| `pub fn log(&self) -> Vec<(IoClass, u64)>` | Bewilligte Anforderungen. | `src/erasure_mocks.rs` |
| `pub fn mock_fixture(defect: Defect) -> MockLayerFixture` | Frische Referenz-Fixture mit festem Seed. | `src/erasure_mocks.rs` |
| `pub fn new(scope: KeyScope) -> Self` | Leerer Reader für `scope`. | `src/erasure_mocks.rs` |
| `pub fn new() -> Self` | Leerer Sink. | `src/erasure_mocks.rs` |
| `pub fn new(expected_layers: Vec<WitnessLayer>) -> Self` | Kernel, der bei `seal` für jede Schicht in `expected_layers` einen Witness verlangt. | `src/erasure_mocks.rs` |
| `pub fn records(&self) -> Vec<(WitnessLayer, LayerProgress)>` | Angenommene Meldungen. | `src/erasure_mocks.rs` |
| `pub fn set_pressure(&self, hint: PressureHint)` | Setzt den Druckhinweis. | `src/erasure_mocks.rs` |
| `pub fn set_remaining(&self, bytes: Option<u64>)` | Setzt die Restbytes (`None` = unbegrenzt). | `src/erasure_mocks.rs` |
| `pub fn unlimited() -> Self` | Unbegrenztes Budget. | `src/erasure_mocks.rs` |
| `pub fn violations(&self) -> u64` | Anzahl abgewiesener Zugriffe. | `src/erasure_mocks.rs` |
| `pub fn with_defect(vfs: CrashVfs, defect: Defect) -> Self` | Fixture mit gewähltem Defekt. | `src/erasure_mocks.rs` |
| `pub fn apply(&mut self, op: Op)` | Wendet eine Operation an. | `src/erasure_model.rs` |
| `pub fn assert_matches<S: SystemUnderTest>(&self, sut: &S) -> Result<(), ModelDiff>` | Vergleicht Bestand und Sichtbarkeit aller bekannten und der angegebenen Mandanten. | `src/erasure_model.rs` |
| `pub fn erase(&mut self, target: &EraseTarget)` | Entfernt das Ziel physisch aus **allen** Schichten, inklusive Historie. Betroffene Daten im Referenzmodell verwerfen. Unbekannte Zielvarian… | `src/erasure_model.rs` |
| `pub fn expected_visible(&self, tenant: TenantId) -> BTreeSet<(String, DocId)>` | Aktuell sichtbare Dokumente eines Mandanten. | `src/erasure_model.rs` |
| `pub fn get_at_seq( &self, tenant: TenantId, collection: &str, doc: DocId, seq: u64, ) -> Option<Vec<u8>>` | Wert zum Stand `seq` (Zeitreise). | `src/erasure_model.rs` |
| `pub fn inventory(&self) -> Inventory` | Soll-Bestand. | `src/erasure_model.rs` |
| `pub fn kv_key(tenant: TenantId, collection: &str, doc: DocId) -> Vec<u8>` | Kollisionsfreier KV-Schlüssel eines Dokuments (längenpräfigierte Collection). | `src/erasure_model.rs` |
| `pub fn new() -> Self` | Leeres Modell. | `src/erasure_model.rs` |
| `pub fn seq(&self) -> u64` | Aktuelle Sequenz. | `src/erasure_model.rs` |
| `pub fn new() -> Self` | Erstellt eine neue, leere [`FaultVfs`]-Instanz ohne aktive Fehlerregeln. | `src/fault_vfs.rs` |
| `pub fn read_count(&self) -> usize` | Liefert die Anzahl der bisher versuchten Leseoperationen. | `src/fault_vfs.rs` |
| `pub fn read_file(&self, path: &Path) -> io::Result<Vec<u8>>` | Liest Bytes vom angegebenen Pfad unter Berücksichtigung der Fehlerrichtlinien. **Fehlerbehandlung:** Liefert einen Lesefehler bei injiziert… | `src/fault_vfs.rs` |
| `pub fn reset_counters(&self)` | Setzt die Operationszähler und den Crash-Status zurück. Die bestehenden Dateiinhalte in `files` bleiben dabei unverändert erhalten. | `src/fault_vfs.rs` |
| `pub fn set_config(&self, config: FaultConfig)` | Aktualisiert die aktive Konfiguration für Fehlerinjektion. **Parameter:** - `config`: Die neue [`FaultConfig`]. | `src/fault_vfs.rs` |
| `pub fn sync(&self) -> io::Result<()>` | Simuliert einen `fsync`-Aufruf zur dauerhaften Bestätigung auf dem Speichermedium. **Ablauf:** 1. Crash-Zustand prüfen. 2. `fail_all` prüfe… | `src/fault_vfs.rs` |
| `pub fn sync_count(&self) -> usize` | Liefert die Anzahl der bisher versuchten Sync-Operationen. | `src/fault_vfs.rs` |
| `pub fn trigger_crash(&self)` | Simuliert einen abrupten Systemabsturz (Power-Cut). Nach diesem Aufruf schlagen alle folgenden Schreib-, Lese- und Sync-Operationen mit `Er… | `src/fault_vfs.rs` |
| `pub fn write_count(&self) -> usize` | Liefert die Anzahl der bisher versuchten Schreiboperationen. | `src/fault_vfs.rs` |
| `pub fn write_file(&self, path: &Path, data: &[u8]) -> io::Result<()>` | Schreibt Bytes an den angegebenen Pfad unter Berücksichtigung der Fehlerrichtlinien. **Fehlerbehandlung:** Schlägt fehl, falls ein Crash ak… | `src/fault_vfs.rs` |
| `pub fn calls(&self) -> Vec<GateCall>` | Bisherige Aufrufe in Reihenfolge. | `src/gates.rs` |
| `pub fn new(inner: Arc<dyn ReadGate>) -> Self` | Umhüllt `inner`. | `src/gates.rs` |
| `pub fn new() -> Self` | Erstellt einen neuen, leeren `InMemoryGraphIndex`. | `src/in_memory_graph.rs` |
| `pub fn new() -> Self` | Erstellt eine neue, leere In-Memory-Speicher-Engine. | `src/in_memory_store.rs` |
| `pub fn new() -> Self` | Erstellt einen neuen, leeren `InMemoryTextIndex`. | `src/in_memory_text.rs` |
| `pub fn new(dim: usize) -> Self` | Erstellt einen neuen `InMemoryVectorIndex` mit der erwarteten Vektordimension `dim`. | `src/in_memory_vector.rs` |
| `pub fn mint_witness_for_tests( layer: impl Into<contextra_ports::scanner::WitnessLayer>, scanned: u64, remaining: u64, technique: contextra_ports::scanner::ScanTechnique, ) -> contextra_ports::scanner::LayerWitness` | Hilfsfunktion zum Erzeugen eines synthetischen [`contextra_ports::scanner::LayerWitness`]. **Zweck:** Ermöglicht Testsuiten das Instanziier… | `src/lib.rs` |
| `pub fn advance(&self, duration: Duration)` | Stellt die Uhr um eine bestimmte Dauer vor. **Ablauf:** 1. Konvertiert die [`Duration`] in Nanosekunden (`u128` zu `u64`). 2. Bei Überlauf… | `src/manual_clock.rs` |
| `pub fn new(initial_nanos: u64) -> Self` | Erstellt eine neue `ManualClock` mit einem gegebenen Nanosekundenwert. **Parameter:** - `initial_nanos`: Startzeit in Nanosekunden seit UNI… | `src/manual_clock.rs` |
| `pub fn now_nanos(&self) -> u64` | Liest den aktuellen Zeitstempel in Nanosekunden seit UNIX_EPOCH aus. | `src/manual_clock.rs` |
| `pub fn now_secs_f64(&self) -> f64` | Gibt den aktuellen Zeitstempel als Fließkommazahl in Sekunden zurück. | `src/manual_clock.rs` |
| `pub fn now_system_time(&self) -> SystemTime` | Konvertiert den aktuellen Zustand in einen Standard-Rust-[`SystemTime`]-Zeitpunkt. | `src/manual_clock.rs` |
| `pub fn set_nanos(&self, nanos: u64)` | Setzt die Uhr absolut auf einen bestimmten Nanosekunden-Zeitstempel. **Hinweis:** Kann die Zeit auch rückwärts setzen; sollte mit Bedacht g… | `src/manual_clock.rs` |
| `pub fn clear(&self)` | Leert die Liste aller aufgezeichneten Metrik-Ereignisse. | `src/mocks.rs` |
| `pub fn events(&self) -> Vec<MetricEvent>` | Erstellt einen Schnappschuss (Snapshot) aller bisher aufgezeichneten Ereignisse. Behandelt vergiftete Mutexe (`PoisonError`) defensiv via `… | `src/mocks.rs` |
| `pub fn new(dim: usize) -> Self` | Erzeugt einen `MockEmbedder` mit der vorgegebenen Dimension. Standardmäßig wird ein Vektor aus `0.1f32` der Länge `dim` erzeugt. | `src/mocks.rs` |
| `pub fn new() -> Self` | Erstellt eine leere [`TestMetricsSink`]. | `src/mocks.rs` |
| `pub fn with_fixed_output(fixed_output: Vec<f32>) -> Self` | Erzeugt einen `MockEmbedder` mit einem festen Vektor. Die Dimension wird automatisch aus der Länge von `fixed_output` abgeleitet. | `src/mocks.rs` |
| `pub fn commit(&mut self) -> u64` | Commits all pending operations under a new sequence number. Returns the sequence number assigned to this commit batch. **Ablauf:** 1. Ist d… | `src/reference_model.rs` |
| `pub fn commit_batch(&mut self, ops: Vec<RefOp>) -> u64` | Appends `ops` to pending buffer and commits them under a new sequence number. | `src/reference_model.rs` |
| `pub fn delete(&mut self, key: &[u8])` | Stages a `Delete` operation in uncommitted pending buffer. | `src/reference_model.rs` |
| `pub fn erase_key(&mut self, key: &[u8])` | Entfernt einen Schlüssel physisch: gesamte Historie und vorgemerkte Schreibvorgänge. Anders als [`Self::delete`] ist danach auch jede Zeitr… | `src/reference_model.rs` |
| `pub fn get_at(&self, key: &[u8], seq: u64) -> Option<Vec<u8>>` | Retrieves the value of `key` as visible at `seq`. Returns `Some(value)` if key exists and was active (not deleted) at `seq`, `None` otherwi… | `src/reference_model.rs` |
| `pub fn get_latest(&self, key: &[u8]) -> Option<Vec<u8>>` | Gets the latest committed value for `key`. | `src/reference_model.rs` |
| `pub fn new() -> Self` | Creates a new empty reference model initialized at sequence number 0. | `src/reference_model.rs` |
| `pub fn put(&mut self, key: &[u8], value: &[u8])` | Stages a `Put` operation in uncommitted pending buffer. | `src/reference_model.rs` |
| `pub fn rollback(&mut self)` | Clears any uncommitted pending writes without advancing sequence number. | `src/reference_model.rs` |
| `pub fn scan_prefix_at(&self, prefix: &[u8], seq: u64) -> Vec<(Vec<u8>, Vec<u8>)>` | Scans keys starting with `prefix` and returns key-value pairs visible at `seq`. **Ablauf:** Nutzt `BTreeMap::range` ab dem Präfix und filte… | `src/reference_model.rs` |
| `pub fn scan_prefix_latest(&self, prefix: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)>` | Scans all entries starting with `prefix` at latest sequence number. | `src/reference_model.rs` |
| `pub fn scan_range_at( &self, start: Bound<&[u8]>, end: Bound<&[u8]>, seq: u64, ) -> Vec<(Vec<u8>, Vec<u8>)>` | Scans key range `[start, end]` (using `Bound`) and returns visible pairs at `seq`. | `src/reference_model.rs` |
| `pub fn snapshot_map_at(&self, seq: u64) -> BTreeMap<Vec<u8>, Vec<u8>>` | Returns a full snapshot map of latest visible key-values at `seq`. | `src/reference_model.rs` |
| `pub fn snapshot_seq(&self) -> u64` | Returns the current high water mark sequence number. | `src/reference_model.rs` |
| `pub fn versions(&self) -> impl Iterator<Item = (&[u8], u64, Option<&[u8]>)>` | Alle committeten Versionen als `(Schlüssel, Sequenz, Wert)`. | `src/reference_model.rs` |


---

## Anhang A — Querschnittliche Invarianten (gelten crateübergreifend)

* **Zero-Panic-Doktrin:** `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable` sind workspace-weit als Clippy-Lint verboten.
* **`unsafe_code = "deny"`** ist Workspace-Default; nur `contextra-sys`, `contextra-simd` heben dies explizit auf.
* **Sync-Kern, Async-Schale (P26):** Ring-0-Crates verwenden kein `tokio`.
* **DAG-Integrität (P5):** Aufwärtskanten sind verboten.
* **`#[non_exhaustive]`-Disziplin** bei zentralen Fehler-Enums (u. a. `ContextraError`).
* **Deletion-Proof-Kette:** kryptographisch extern verifizierbare Löschbeweise (`contextra-crypto`).
* **Feature-Ring-Trennung:** `fast` / `sovereign` / `compliance` (Crate `contextra`) trennen Lizenzstufen auf Kompilierungsebene.

## Anhang B — Nicht tiefenanalysierte Hilfs-Targets

| Target | Pfad | Rolle |
|---|---|---|
| `contextra-bench` | `benchmarks/contextra-bench` | Criterion-Benchmark-Harness, kein Teil der Produktions-API. |
| `xtask` | `xtask/` | Cargo-`xtask`-Automatisierungsbinary, von `[workspace] exclude` ausgenommen. |

## Anhang C — Referenzierte Primärquellen im Repository

* `README.md`, `ARCHITECTURE.md`, `CONSTITUTION.md`, `VETOES.md`, `AGENTS.md`
* `capabilities.toml`, `deny.toml`, `supply-chain/`
* `docs/spec/CONTEXTRA_FINALE_PRODUKTSPEZIFIKATION.md`
* `docs/refactor/router-db-edge-audit.md`, `docs/refactor/mcp-upward-edges-audit.md`

---

*Ende der globalen Schnittstellenspezifikation — automatisch generiert. Für Implementierungsdetails unterhalb der öffentlichen API-Grenze (private Module, `pub(crate)`-Symbole) den Quellcode direkt konsultieren.*
