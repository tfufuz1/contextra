# Contextra — Globale Mikrofeingranulare Schnittstellenspezifikation

**Repository:** `contextra` (Workspace-Root) · **Generiert am:** 2026-12-14
**Erzeugt durch:** `scripts/generate_interface_spec.py` (automatisierte, reproduzierbare Vollanalyse aller Workspace-Crates)
**Methodik:** Statische Extraktion aller `pub`-Symbole (Traits, Structs, Enums, Funktionen, Typ-Aliase, Konstanten) aus jedem `src/**/*.rs` je Crate, angereichert mit den Original-Doc-Kommentaren (`///`, `//!`), den `Cargo.toml`-Metadaten (Abhängigkeiten, Feature-Flags) und der `lib.rs`-Re-Export-Oberfläche. Test-Module (`#[cfg(test)] mod tests`) sind ausgeschlossen.

> **Hinweis zur Reproduzierbarkeit:** Dieses Dokument wird bei jedem Lauf von `scripts/generate_interface_spec.py` vollständig neu aus dem aktuellen Quellcode-Stand erzeugt. Es spiegelt exakt den Commit wider, gegen den es generiert wurde — bei Architekturänderungen (neue Crates, geänderte Traits/Ports) einfach das Skript erneut ausführen.

## Umfang der Analyse

| Kennzahl | Wert |
|---|---|
| Analysierte Fach-Crates (`crates/*`) | 14 |
| Extrahierte öffentliche Symbole gesamt | **2185** |
| — davon Public Traits (Schnittstellen im engeren Sinn) | 64 |
| — davon Public Structs | 418 |
| — davon Public Enums | 129 |
| — davon Public Funktionen | 1382 |
| — davon Typ-Aliase | 31 |
| — davon Konstanten | 161 |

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
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `blake3`, `crc32fast`, `serde`, `serde_json`, `thiserror` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod codec;
pub mod durability;
pub mod error;
pub mod error_dto;
pub mod model_fingerprint;
pub mod narrow;
pub mod provenance;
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
pub use provenance::{ProvenanceRecord, SignalContribution};
pub use erasure::{ AwaitLevel, Cursor, EraseTarget, ErasureError, ErasureException, ErasurePolicy, ErasureReason, ErasureState, ErasureStatus, Guarantee, LayerErrorKind, LayerProgress, LayerState, LayerStatus, ReinsertPolicy, TargetKind, };
pub use ids::{ CatalogColId, ChunkSlot, CollectionName, CommitSeq, ErasureId, FileId, GateId, GenerationId, Seq, StoreId, Timestamp, };
pub use refs::{CollectionRef, DocKey, OperatorRef, SubjectRef, TenantRef, MAX_REF_LEN};
pub use codec::{open_crc, seal_crc, ByteReader, ByteWriter, CodecFault};
pub use durability::DurabilityMode;
pub use error::{ CapabilityUnsupportedDetail, ChecksumMismatchDetail, ContextraError, CrossDeviceLinkDetail, ErrorClass, FsClass, HnswDeletionError, LimitExceededDetail, ModelLoadDetail, ModelMismatchDetail, OrphanedVectorReferenceDetail, PoisonCauseKind, Result, SegmentCorruptDetail, TimeoutDetail, WalCorruptionDetail, WalTailAmbiguousDetail, WalTruncationDetectedDetail, };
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

### Öffentliche Datentypen — Structs (69)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `ByteReader` | `{ rest: &'a [u8], }` | Leser über einem Byte-Slice. Hält nur den noch ungelesenen Rest; allokiert nie. | `src/codec.rs` |
| `ByteWriter` | `{ buf: Vec<u8>, }` | Schreiber in einen wachsenden Puffer. Längenpräfixe werden geprüft; ein abgelehnter Wert schreibt nichts. | `src/codec.rs` |
| `CapabilityUnsupportedDetail` | `{ /// Unique capability identifier. pub capability: String, /// Detail text describing why capability is unsupported. pub reason: String, }` | Details of [`ContextraError::CapabilityUnsupported`]. | `src/error.rs` |
| `CatalogColId` | `(tuple/unit)` | Dichte `u32`-Collection-ID pro `TenantId` im Store-Katalog (`SPEC §5.1`, `D-86`, `D-97`). | `src/ids.rs` |
| `ChecksumMismatchDetail` | `{ /// File path of corrupted storage block. pub path: String, /// Block identifier. pub block_id: u64, }` | Details of [`ContextraError::ChecksumMismatch`]. | `src/error.rs` |
| `ChunkSlot` | `(tuple/unit)` | Dichte Chunk-Slot-Nummer innerhalb `(TenantId, CatalogColId, GenerationId)` (`D-68`, `D-86`, `V2`). | `src/ids.rs` |
| `CollectionId` | `(tuple/unit)` | — | `src/types/domain/ids.rs` |
| `CollectionName` | `(tuple/unit)` | Validierter Collection-Name (`1..=64` Zeichen ASCII `[a-zA-Z0-9_-]`, `SPEC §5.1`). | `src/ids.rs` |
| `CommitSeq` | `(tuple/unit)` | Streng monotone Commit-Sequenznummer aus dem WAL-Writer-Aktor (`D-66`, `D-79`, `I-3`). Bewusst **ohne** `From<u64>`, **ohne** `From<TxId>` und **ohne… | `src/ids.rs` |
| `ContextChunk` | `{ /// Document identifier associated with this chunk. pub doc_id: DocId, /// Text content of the chunk. pub content: String, /// Computed relevance score. pub re… }` | — | `src/types/saos.rs` |
| `ContextWindow` | `{ /// List of included context chunks. pub chunks: Vec<ContextChunk>, /// Total aggregated token count. pub total_tokens: usize, /// Indicates whether context ch… }` | — | `src/types/saos.rs` |
| `ContextraErrorDto` | `{ /// Stable string identifier for the error variant (e.g. `"NotFound"`, `"PolicyViolation"`). pub kind: String, /// Human-readable error message. pub message: S… }` | — | `src/error_dto.rs` |
| `CrossDeviceLinkDetail` | `{ /// Path of source file. pub source_path: String, /// Path of target file. pub target_path: String, }` | Details of [`ContextraError::CrossDeviceLink`]. | `src/error.rs` |
| `Cursor` | `(tuple/unit)` | Undurchsichtiger Wiederaufnahmepunkt eines Layers. Maximal 256 Byte (Journal-Limit). | `src/erasure.rs` |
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
| `ProvenanceRecord` | `{ /// Distanz-Score des Vektor-Suchsignals. #[serde(default, skip_serializing_if = "Option::is_none")] pub vector_distance: Option<f32>, /// BM25-Score des Text-… }` | Auditierbarer Herkunftsnachweis (Provenance) über alle beteiligten Retrieval-Kanäle. | `src/provenance.rs` |
| `QueryRewriteOutput` | `{ /// Textual reformulation intended for lexical keyword search. pub text_query: Option<String>, /// Semantic reformulation intended for dense vector embedding s… }` | — | `src/types/saos.rs` |
| `RequestContext` | `{ /// Tenant identifier for authorization and scope isolation. pub tenant_id: crate::TenantId, /// Transaction ID allocated for the operation. pub tx_id: crate::… }` | — | `src/witness.rs` |
| `RerankResult` | `{ /// Rank position after reranking (0-based). pub index: usize, /// Original index in the input candidate array. pub original_index: usize, /// Raw model output… }` | — | `src/types/domain/document.rs` |
| `Reservation` | `{ budget: &'a TokenBudget, amount: usize, settled: AtomicBool, }` | — | `src/types/budget.rs` |
| `ResourceBudget` | `{ /// Maximum allowed memory usage in bytes. pub memory_limit: u64, }` | — | `src/types/budget.rs` |
| `ResourceTracker` | `{ /// The configured budget. budget: ResourceBudget, /// Current memory usage in bytes. memory_used: std::sync::atomic::AtomicU64, }` | — | `src/types/budget.rs` |
| `SagaRecord` | `{ /// BLAKE3 hash of deleted keys. pub deleted_keys_hash: [u8; 32], }` | — | `src/witness.rs` |
| `ScoredDocument` | `{ /// Identifier of the scored document. pub doc_id: DocId, /// Relevance or similarity score. pub score: f32, }` | — | `src/types/domain/document.rs` |
| `ScoredEntry` | `{ /// Unique result identifier. pub id: String, /// Combined final score after signal fusion. pub final_score: f32, /// Associated entry metadata. pub metadata:… }` | — | `src/types/saos.rs` |
| `SegmentCorruptDetail` | `{ /// Segment file name or path. pub file: Box<str>, /// Block index where corruption was detected (`0` for header/footer). pub block: u32, /// Short corruption… }` | Details of [`ContextraError::SegmentCorrupt`]. | `src/error.rs` |
| `Seq` | `(tuple/unit)` | Streng monoton steigende Sequenznummer (SPEC 8.7, I-12, TY-08). | `src/ids.rs` |
| `SeqBitTombstone` | `(tuple/unit)` | — | `src/tombstone.rs` |
| `SignalContribution` | `{ /// Roh-Score vor Normalisierung/Fusion. pub raw_score: f32, /// 1-basierter Rang in der Ergebnisliste des Signals. pub rank: u32, /// Berechneter RRF- oder no… }` | Beitrag eines einzelnen Signals zum aggregierten Fusions-Score. | `src/provenance.rs` |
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

### Öffentliche Datentypen — Enums (35)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `AutoExtractionMode` | `/// Automatic entity extraction is enabled. Enabled, /// Automatic entity extraction is disabled. Disabled,` | — | `src/types/domain/misc.rs` |
| `AwaitLevel` | `/// Auftrag wurde akzeptiert und geplant. Accepted, /// Read-Gate ist aktiv (G1). #[default] Gated, /// Physische Bereinigung und Verifikation abgeschlossen (G3). Purged,` | Erwartete Synchronisationsstufe beim Warten auf einen Löschauftrag. | `src/erasure.rs` |
| `BudgetStrategy` | `/// Konservativ: 80% des Limits als sicherer Puffer (Standard) Conservative, /// Aggressiv: 95% des Limits nutzen Aggressive, /// Exakt: Angabe des verfügbaren Fensters direkt Exact(usize),` | — | `src/types/budget.rs` |
| `CacheDirective` | `/// Segment is explicitly pinned in memory until TTL expiration or explicit release. Pin { /// Optional maximum duration for which the segment remains pinned. `None` indicates indefinite pinning. ttl…` | — | `src/error.rs` |
| `CodecFault` | `/// Es fehlen Bytes: `need` angefordert, nur `have` vorhanden. #[error("abgeschnitten: {need} Byte benötigt, {have} vorhanden")] Truncated { /// Angeforderte Byte-Zahl. need: usize, /// Noch vorhande…` | Fehlersignal des Codecs. | `src/codec.rs` |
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
| `ErrorClass` | `/// Eingabe oder Konfiguration ist falsch; Aufrufer muss sie ändern. Input, /// Ziel existiert nicht (oder ist gelöscht). NotFound, /// Gleichzeitiger Zugriff oder Versionskonflikt. Conflict, /// Vor…` | Grobe Fehlerklasse (`D-110`). Steuert CLI-Exit-Code, MCP-Antwort und den „nächsten Schritt“ für Agenten. | `src/error.rs` |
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

### Konstanten (23)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `DEFAULT` | `Self` | Der implizite Default-Mandant für alle bestehenden Single-Tenant-Deployments. |
| `DEFAULT_RRF_WEIGHTS` | `(f32, f32, f32)` | Kanonische Standard-RRF-Gewichte `(vector, text, graph)` nach SPEC §8.3. |
| `EXPIRY_METADATA_KEY` | `&str` | — |
| `INITIAL` | `Self` | Startgeneration (`0`). |
| `INTERNAL_BASE` | `u64` | Lower bound of the internal system transaction ID range. Exact numeric value: `u64::MAX - 1_000_000` (`18_446_744_073_708_551_615`). Dieser Grenzwert… |
| `INVALID` | `Self` | Invalid tenant identifier sentinel value (`0`). |
| `INVALID` | `Self` | Invalid collection identifier sentinel value (`0`). |
| `INVALID` | `Self` | Invalid or uninitialized transaction identifier sentinel value (`0`). `TxId(0)` is reserved as an uninitialized sentinel or null identifier across th… |
| `MAX` | `Self` | Maximum possible `DocId` value (`u64::MAX`). |
| `MAX_COLLECTION_SEQUENCE` | `u64` | Upper bound of the Collection-sequenced transaction ID range (`10^12`). Transaction allocation sequences managed by `Collection::allocate_tx()` opera… |
| `MAX_FILTER_DEPTH` | `usize` | Maximale Verschachtelungstiefe eines Filterausdrucks (Schutz vor Stack-Überlauf). |
| `MAX_FILTER_NODES` | `usize` | Maximale Knotenzahl eines Filterausdrucks (Schutz vor unbegrenzter Allokation). |
| `MAX_LEN` | `usize` | Maximale Länge in Bytes/ASCII-Zeichen. |
| `MAX_LEN` | `usize` | Maximale Bytelänge eines Cursors im Journal. |
| `MAX_REF_LEN` | `usize` | Maximale Bytelänge für Referenz-Strings / Byte-Identifier. |
| `MAX_SEARCH_K` | `usize` | — |
| `MIN` | `Self` | Minimum possible `DocId` value (`0`). Note: `DocId(0)` is conventionally treated as a sentinel/null value by the MCP layer (`contextra-mcp/src/lib.rs… |
| `NONE` | `Self` | Keine Garantie erreicht (`G0`). |
| `RRF_K` | `u32` | Default-RRF-Gewichte (Vektor, Text, Graph): `1.0 : 0.65 : 0.35` (`docs/SPEC.md` §8.2), auf Summe 1 normiert. Die RRF-Reihenfolge hängt nur vom Verhäl… |
| `SYSTEM` | `Self` | SYSTEM tenant identifier (`0`). |
| `TOMBSTONE_BIT` | `u64` | — |
| `ZERO` | `Self` | Anfangszustand eines leeren Stores vor dem ersten Commit (`0`). |
| `ZERO` | `Self` | Erster Slot (`0`). |

### Öffentliche Funktionen (147)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], CodecFault>` | Liest genau `n` Bytes. # Errors [`CodecFault::Truncated`], wenn weniger als `n` Bytes übrig sind. | `src/codec.rs` |
| `pub fn bytes(&mut self, raw: &[u8])` | Hängt rohe Bytes ohne Präfix an. | `src/codec.rs` |
| `pub fn bytes_u32(&mut self) -> Result<&'a [u8], CodecFault>` | Liest Bytes mit `u32`-Längenpräfix (LE). Atomar: bei Fehler wird nichts verbraucht. # Errors [`CodecFault::Truncated`] bei zu kurzer Eingab… | `src/codec.rs` |
| `pub fn bytes_u32(&mut self, raw: &[u8]) -> Result<(), CodecFault>` | Schreibt Bytes mit `u32`-Längenpräfix (LE). # Errors [`CodecFault::Overflow`], wenn `raw` länger als `u32::MAX` Bytes ist. | `src/codec.rs` |
| `pub fn into_vec(self) -> Vec<u8>` | Gibt den Puffer heraus. | `src/codec.rs` |
| `pub fn is_empty(&self) -> bool` | `true`, solange nichts geschrieben ist. | `src/codec.rs` |
| `pub fn len(&self) -> usize` | Anzahl geschriebener Bytes. | `src/codec.rs` |
| `pub fn new(buf: &'a [u8]) -> Self` | Beginnt am Anfang von `buf`. | `src/codec.rs` |
| `pub fn new() -> Self` | Leerer Schreiber. | `src/codec.rs` |
| `pub fn open_crc(framed: &[u8]) -> Result<&[u8], CodecFault>` | Prüft einen mit [`seal_crc`] gerahmten Block und liefert den Inhalt ohne Prüfsumme. # Errors [`CodecFault::Truncated`], wenn kürzer als die… | `src/codec.rs` |
| `pub fn remaining(&self) -> usize` | Anzahl noch ungelesener Bytes. | `src/codec.rs` |
| `pub fn seal_crc(body: &[u8]) -> Vec<u8>` | Rahmt `body` als `body ‖ crc32(body)` (CRC-32/ISO-HDLC, u32 LE). | `src/codec.rs` |
| `pub fn str_u16(&mut self) -> Result<&'a str, CodecFault>` | Liest UTF-8-Text mit `u16`-Längenpräfix (LE). Atomar: bei Fehler wird nichts verbraucht. # Errors [`CodecFault::Truncated`] bei zu kurzer E… | `src/codec.rs` |
| `pub fn str_u16(&mut self, text: &str) -> Result<(), CodecFault>` | Schreibt UTF-8-Text mit `u16`-Längenpräfix (LE). # Errors [`CodecFault::Overflow`], wenn der Text länger als `u16::MAX` Bytes ist. | `src/codec.rs` |
| `pub fn u16_le(&mut self) -> Result<u16, CodecFault>` | Liest ein `u16` (Little Endian). # Errors [`CodecFault::Truncated`], wenn weniger als 2 Bytes übrig sind. | `src/codec.rs` |
| `pub fn u16_le(&mut self, v: u16)` | Schreibt ein `u16` (Little Endian). | `src/codec.rs` |
| `pub fn u32_le(&mut self) -> Result<u32, CodecFault>` | Liest ein `u32` (Little Endian). # Errors [`CodecFault::Truncated`], wenn weniger als 4 Bytes übrig sind. | `src/codec.rs` |
| `pub fn u32_le(&mut self, v: u32)` | Schreibt ein `u32` (Little Endian). | `src/codec.rs` |
| `pub fn u64_le(&mut self) -> Result<u64, CodecFault>` | Liest ein `u64` (Little Endian). # Errors [`CodecFault::Truncated`], wenn weniger als 8 Bytes übrig sind. | `src/codec.rs` |
| `pub fn u64_le(&mut self, v: u64)` | Schreibt ein `u64` (Little Endian). | `src/codec.rs` |
| `pub fn u8(&mut self) -> Result<u8, CodecFault>` | Liest ein Byte. # Errors [`CodecFault::Truncated`] am Ende der Eingabe. | `src/codec.rs` |
| `pub fn u8(&mut self, v: u8)` | Schreibt ein Byte. | `src/codec.rs` |
| `pub fn with_capacity(capacity: usize) -> Self` | Leerer Schreiber mit vorab reservierter Kapazität. | `src/codec.rs` |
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
| `pub fn class(&self) -> ErrorClass` | Ordnet den Fehler einer [`ErrorClass`] zu (`D-110`). Bewusst ohne Wildcard-Arm: eine neue Variante muss hier eingeordnet werden, sonst bric… | `src/error.rs` |
| `pub fn cross_device_link( source_path: impl Into<String>, target_path: impl Into<String>, ) -> Self` | — | `src/error.rs` |
| `pub fn invalid_input(msg: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn is_occ_conflict(&self) -> bool` | — | `src/error.rs` |
| `pub fn limit_exceeded(limit: usize, context: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn model_load(path: impl Into<String>, reason: impl Into<String>) -> Self` | — | `src/error.rs` |
| `pub fn orphaned_vector_reference( doc_id: impl Into<String>, index_id: impl Into<String>, ) -> Self` | — | `src/error.rs` |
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
| `pub fn explain_human_readable(&self) -> String` | Erzeugt eine prägnante, deterministische menschenlesbare Erklärung auf Deutsch. | `src/provenance.rs` |
| `pub fn as_u8(self) -> u8` | Returns the numeric version byte. | `src/schema.rs` |
| `pub fn current() -> Self` | Returns the active `DocIdWidth`. `DocId` ist fest `u64` (I-TYP-3); `Bit128` bleibt nur, damit ältere Schemata lesbar sind. | `src/schema.rs` |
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
| `pub fn has_memory_capacity(&self) -> bool` | Returns true if memory usage is below 95% of the limit. | `src/types/budget.rs` |
| `pub fn memory_used(&self) -> u64` | Returns current memory usage in bytes. | `src/types/budget.rs` |
| `pub fn new(max_tokens: usize, reserve_tokens: usize) -> Self` | Creates a new token budget with an exact max limit and reserve tokens. | `src/types/budget.rs` |
| `pub fn new(budget: ResourceBudget) -> Self` | Creates a new ResourceTracker with the given budget. | `src/types/budget.rs` |
| `pub fn release_memory(&self, bytes: u64)` | Releases memory from the budget. Uses saturating subtraction to prevent atomic underflow (wrapping to `u64::MAX`) which would permanently b… | `src/types/budget.rs` |
| `pub fn reserve(&self, amount: usize) -> Result<Reservation<'_>>` | Reserviert `amount` Tokens atomar. Schlägt fehl, wenn das verfügbare Budget (limit - reserved - consumed) unterschritten würde. | `src/types/budget.rs` |
| `pub fn settle(self)` | Bestätigt den Verbrauch endgültig. Nach `settle()` erfolgt bei Drop KEINE Rückerstattung mehr. # Compile-time Duplicate Call Prevention `se… | `src/types/budget.rs` |
| `pub fn with_reserved(mut self, system_tokens: usize, answer_tokens: usize) -> Self` | Reserviert Token für System-Prompt und Antwort. | `src/types/budget.rs` |
| `pub fn with_strategy(mut self, strategy: BudgetStrategy) -> Self` | Sets the budget strategy. | `src/types/budget.rs` |
| `pub fn as_slice(&self) -> &[f32]` | Returns the vector data as an `f32` slice. | `src/types/domain/document.rs` |
| `pub fn compute(&self, a: &[f32], b: &[f32]) -> Result<f32>` | Computes the distance between two f32 vectors using this metric. | `src/types/domain/document.rs` |
| `pub fn dim(&self) -> usize` | Returns the dimension (length) of the embedding vector. | `src/types/domain/document.rs` |
| `pub fn l2_norm(&self) -> f32` | Computes the Euclidean L2 norm of the vector. | `src/types/domain/document.rs` |
| `pub fn new(data: Vec<f32>) -> Self` | Creates a new vector embedding from `f32` slice or vector. | `src/types/domain/document.rs` |
| `pub fn new(doc_id: DocId, score: f32) -> Self` | Creates a new `ScoredDocument` with document ID and score. | `src/types/domain/document.rs` |
| `pub fn normalize(&self) -> Self` | Returns an L2-unit-normalized clone of this embedding. Guarded against zero and subnormal/near-zero vector norms (`norm < 1e-12`). Vectors… | `src/types/domain/document.rs` |
| `pub fn as_bytes(&self) -> Vec<u8>` | Converts the entity identifier into its string byte representation. | `src/types/domain/ids.rs` |
| `pub fn from_doc_id(doc_id: DocId) -> Self` | Creates an `EntityId` directly from a `DocId`. | `src/types/domain/ids.rs` |
| `pub fn from_key(key: &str) -> Result<Self>` | Derives a `DocId` from a string key using the first 8 bytes (64 bits) of its BLAKE3 hash. # Kollisionssicherheit & Entwurfsentscheidung (AD… | `src/types/domain/ids.rs` |
| `pub fn from_key(key: &str) -> Result<Self>` | Derives an `EntityId` from a string key using the first 8 bytes of its BLAKE3 hash. # Errors Returns `ContextraError::InvalidInput` if `key… | `src/types/domain/ids.rs` |
| `pub fn is_system(self) -> bool` | Returns `true` if this tenant ID is `SYSTEM` (0). | `src/types/domain/ids.rs` |
| `pub fn is_valid_origin(&self) -> bool` | Checks if the transaction ID originates from a valid range per AGT-GRAPH-001. Returns `true` if `self.0 <= MAX_COLLECTION_SEQUENCE` (Collec… | `src/types/domain/ids.rs` |
| `pub fn try_new(id: u64) -> Result<Self>` | Sicherer Konstruktor. Gibt Err wenn id == 0. | `src/types/domain/ids.rs` |
| `pub fn try_new(id: u64) -> Result<Self>` | Creates a new `CollectionId`, ensuring `id != 0`. | `src/types/domain/ids.rs` |
| `pub fn as_metadata_key(&self) -> &'static str` | Gibt den kanonischen Metadaten-Key zurück (für JSON-Serialisierung). | `src/types/domain/misc.rs` |
| `pub fn default_decay(&self) -> crate::types::importance::DecayFunction` | Gibt den Standard-Decay-Typ für diesen Gedächtnistyp zurück. | `src/types/domain/misc.rs` |
| `pub fn default_ttl_tx(&self) -> Option<u64>` | Gibt die empfohlene TTL (in Transaktionen) für Session-scoped Working Memory zurück. None bedeutet kein automatisches Ablaufen. | `src/types/domain/misc.rs` |
| `pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8` | — | `src/types/domain/misc.rs` |
| `pub fn new(id: EntityId, name: impl Into<String>, entity_type: impl Into<String>) -> Self` | Creates a new `Entity` with id, name, and type. | `src/types/domain/misc.rs` |
| `pub fn new(from: EntityId, to: EntityId, label: impl Into<String>) -> Self` | Creates a new `Edge` between source and target entities with a label. | `src/types/domain/misc.rs` |
| `pub fn serialize<S>(bytes: &[u8; 32], serializer: S) -> Result<S::Ok, S::Error> where S: Serializer,` | — | `src/types/domain/misc.rs` |
| `pub fn try_new( id: EntityId, name: impl Into<String>, entity_type: impl Into<String>, ) -> Result<Self>` | Creates a new `Entity`, validating that `name` and `entity_type` are non-empty. # Errors Returns `ContextraError::InvalidInput` if `name` o… | `src/types/domain/misc.rs` |
| `pub fn try_new( from: EntityId, to: EntityId, label: impl Into<String>, weight: f32, ) -> Result<Self>` | Creates a new `Edge`, validating non-empty label and finite non-negative weight. # Errors Returns `ContextraError::InvalidInput` if `label`… | `src/types/domain/misc.rs` |
| `pub fn with_business_validity(mut self, from: Option<i64>, to: Option<i64>) -> Self` | Sets business validity window (business time in Unix ms) on the edge. | `src/types/domain/misc.rs` |
| `pub fn with_source_doc_id(mut self, doc_id: DocId) -> Self` | Sets the optional source document ID from which this edge was derived for provenance tracking. | `src/types/domain/misc.rs` |
| `pub fn with_tx_validity(mut self, from: Option<TxId>, to: Option<TxId>) -> Self` | Sets transaction validity window (system time / MVCC) on the edge. | `src/types/domain/misc.rs` |
| `pub fn with_validity(self, from: Option<TxId>, to: Option<TxId>) -> Self` | Sets transaction validity window on the edge (alias for `with_tx_validity` for backward compatibility). | `src/types/domain/misc.rs` |
| `pub fn with_weight(mut self, weight: f32) -> Self` | Sets a custom weight on the edge. | `src/types/domain/misc.rs` |
| `pub fn evaluate(&self, metadata: &serde_json::Value) -> bool` | Evaluates the filter expression against a JSON metadata object. | `src/types/filter.rs` |
| `pub fn validate_bounds(&self) -> Result<()>` | Prüft Tiefe (`MAX_FILTER_DEPTH`) und Knotenzahl (`MAX_FILTER_NODES`). # Errors `InvalidInput`, wenn eine der Grenzen überschritten ist. | `src/types/filter.rs` |
| `pub fn decay_factor(&self, created_at_tx: TxId, now_tx: TxId) -> f32` | Pure non-failing decay factor calculation. Returns a factor in `[0.0, 1.0]`. # Invarianten & Edge Cases - If `now_tx < created_at_tx` (e.g.… | `src/types/importance.rs` |
| `pub fn decay_factor_wallclock( &self, created_at_epoch_secs: u64, now_epoch_secs: u64, created_at_tx: TxId, now_tx: TxId, ) -> f32` | Wall-clock based decay factor calculation. Returns a factor in `[0.0, 1.0]` based on elapsed wall-clock seconds. For non-WallClockExponenti… | `src/types/importance.rs` |
| `pub fn effective_score(&self, now_tx: TxId) -> f32` | Computes the effective importance score: `base_score * decay_factor`. # Zero-Panic Guarantee Always returns a valid `f32` in `[0.0, 1.0]`. | `src/types/importance.rs` |
| `pub fn new(raw: f32) -> Self` | Creates a new `ImportanceScore` clamped strictly within `[0.0, 1.0]`. # Zero-Panic Guarantee NaN inputs return `ImportanceScore(0.0)`. Posi… | `src/types/importance.rs` |
| `pub fn new(base_score: ImportanceScore, decay: DecayFunction, created_at_tx: TxId) -> Self` | Creates a new `MemoryImportance` configuration. | `src/types/importance.rs` |
| `pub fn value(&self) -> f32` | Returns the raw `f32` importance score value. | `src/types/importance.rs` |
| `pub fn build(self) -> Result<HybridQuery>` | Builds the `HybridQuery` instance. # Errors `InvalidInput`, wenn [`HybridQuery::validate`] die Anfrage ablehnt (`k` außerhalb `1..=MAX_SEAR… | `src/types/saos.rs` |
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
| `pub fn text(&self) -> f32` | Returns the text signal weight component. | `src/types/saos.rs` |
| `pub fn uniform(strategy: FusionStrategy) -> Self` | Creates a uniform configuration where all signals use the specified strategy. | `src/types/saos.rs` |
| `pub fn validate(&self) -> Result<()>` | Prüft die Eingabegrenzen der Anfrage (I-TYP-5, Wurzel `RP-5`/`B-8`). Die Grenze sitzt am Typ, damit kein Aufrufer ein unbegrenztes `k` in d… | `src/types/saos.rs` |
| `pub fn vector(&self) -> f32` | Returns the vector signal weight component. | `src/types/saos.rs` |
| `pub fn with_filter(mut self, filter: FilterExpr) -> Self` | Sets a metadata expression filter on the query. | `src/types/saos.rs` |
| `pub fn with_fusion_strategy(mut self, strategy: impl Into<SignalFusionStrategies>) -> Self` | Sets search fusion strategy per signal or globally (`FusionStrategy` or `SignalFusionStrategies`). | `src/types/saos.rs` |
| `pub fn with_fusion_weights(mut self, weights: FusionWeights) -> Self` | Sets custom signal fusion weights. | `src/types/saos.rs` |
| `pub fn with_graph_start_node(mut self, start: impl Into<String>) -> Self` | Sets the graph start node for graph traversal search. | `src/types/saos.rs` |
| `pub fn with_graph_strategy(mut self, strategy: GraphTraversalStrategy) -> Self` | Sets the graph traversal strategy (Hops or PersonalizedPageRank). | `src/types/saos.rs` |
| `pub fn with_include_superseded(mut self, include: bool) -> Self` | Sets whether to include superseded memory chunks (ADR-038). | `src/types/saos.rs` |
| `pub fn with_k(mut self, k: usize) -> Self` | Sets the top-K limit for the query. | `src/types/saos.rs` |
| `pub fn with_memory_type_filter(mut self, types: Vec<MemoryType>) -> Self` | Sets the memory_type pre-RRF filter. | `src/types/saos.rs` |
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
| **Externe Abhängigkeiten (Auswahl)** | `blake3`, `bytes`, `futures-util`, `serde`, `serde_json`, `thiserror` |

### Architekturbeschreibung

Core trait definitions for Contextra subsystems.  These traits define the abstract interfaces that concrete implementations must fulfill, enabling modularity and testability.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod backup;
pub mod checkpoint;
pub mod clock;
pub mod commit_applier;
pub mod embedding;
pub mod graph_index;
pub mod id_gen;
pub mod lifecycle;
pub mod metrics;
pub mod observability;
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
pub mod erasure;
pub mod gate;
pub mod observer;
pub use contextra_types::{ error, ids, model_fingerprint, refs, tenant_scope, types, witness, CatalogColId, ChunkSlot, CollectionName, CollectionRef, CommitSeq, ContextChunk, ContextWindow, ContextraError, DocId, DocKey, EntityId, ErasureId, FileId, FsClass, GateId, GenerationId, ModelFingerprint, OperatorRef, QueryRewriteOutput, RequestContext, RerankResult, ResourceBudget, ResourceTracker, Result, RetrievalStrategy, SagaRecord, ScanMethod, ScoredEntry, Seq, StoreId, SubjectRef, TenantId, TenantRef, TenantScopeViolation, TenantScoped, Timestamp, TokenBudget, TxId, WalTailAmbiguousDetail, WorkflowState, MAX_REF_LEN, };
pub use backup::{BackupFile, BackupLease, BackupSet, BackupSource};
pub use checkpoint::*;
pub use clock::*;
pub use commit_applier::*;
pub use embedding::*;
pub use graph_index::*;
pub use id_gen::*;
pub use lifecycle::*;
pub use metrics::*;
pub use observability::*;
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
```

### Schnittstellen — Public Traits (38)

**`BackupSource`** — *Quelle für konsistente Sicherungen eines Stores (synchron, D-72).* (`src/backup.rs`)

```rust
pub trait BackupSource : Send + Sync {
/// Friert eine konsistente Dateimenge bei `seq` ein und nimmt die Lease.
    fn begin_backup(&self) -> Result<BackupSet>;
}
```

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

**`CommitApplier`** — *Synchroner Kernel-Port zur Ring-sauberen Entkopplung Store ↔ Engine (`SPEC §6.5`, `D-86`, `D-90`). # Vertrag 1. **Reihenfolge.** Der Store ruft `apply_batch` nur aus dem einen Applier-Task auf, und zwar in aufsteigender `commit_seq` ohne Lücken (`I-WAL-1`). E…* (`src/commit_applier.rs`)

```rust
pub trait CommitApplier : Send + Sync {
/// Wendet einen vorvalidierten Batch deterministisch und synchron auf RAM-Sichten an (`D-90`).
    /// Vertrag: siehe Trait-Dokumentation (Reihenfolge, Totalität, Idempotenz).
    fn apply_batch(&self, batch: &DurableBatch)
        -> std::result::Result<(), ApplyInvariantViolation>;

    /// Friert Sichten für einen verschmolzenen Flush bei `seq` ein (`V4`, `D-80`).
    /// `Err`, solange `seq` noch nicht angewendet ist.
    fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews>;

    /// Friert nur die Änderungen in `(since, seq]` ein (Delta-Flush, `V4`, WPS-04).
    ///
    /// Das Ergebnis enthält je Collection mindestens:
    /// - Vektoren, Postings und `doc_lengths` aller Slots mit Einfüge-Sequenz in `(since, seq]`,
    /// - `vis_entries` aller Slots, deren Einfüge- **oder** Retire-Sequenz in `(since, seq]` liegt
    ///   (vollständiger Eintrag mit dem Stand bei `seq`),
    /// - `next_slot` beim Stand `seq`.
    ///
    /// Der Store legt die Deltas als Segmentkette ab und setzt sie beim Öffnen slotweise
    /// zusammen; ein späterer Eintrag für denselben Slot ersetzt einen früheren. Eine Obermenge
    /// des Deltas ist daher immer korrekt, nur teurer. Der Standard liefert deshalb den
    /// Vollstand über [`Self::freeze_at`]; Implementierungen mit großem Bestand sollen ihn
    /// überschreiben, damit Flush-I/O proportional zum Delta bleibt (SB-03).
    fn freeze_delta(&self, _since: CommitSeq, seq: CommitSeq) -> Result<FrozenViews> {
        // Standard: Der Vollstand ist eine gültige Obermenge des Deltas.
        self.freeze_at(seq)
    }

    /// Setzt die Sichten beim Öffnen auf den persistierten Segmentstand `views.seq` (`V4`, WPS-03).
    ///
    /// Der Store ruft `restore` höchstens einmal je Open auf, vor dem ersten `apply_batch`,
    /// mit dem Stand des letzten `FusedFlush`. Danach kommen nur Frames mit
    /// `commit_seq > views.seq`. Eine Implementierung muss sich danach so verhalten, als
    /// hätte sie alle Frames bis `views.seq` selbst angewendet (`applied_seq = views.seq`).
    /// `Err` bricht das Öffnen ab. Ohne I/O. Bewusst ohne Default (Entscheidung E-5):
    /// Ein Applier, der Segmente ignoriert, muss das ausdrücklich tun.
    fn restore(&self, views: &FrozenViews) -> Result<()>;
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

**`GraphIndex`** — *Lesender Graph-Port: Traversierung und Personalized PageRank auf einem Snapshot. Synchron und ohne I/O (`I-GRA-4`, graph `G4`): Aufrufer dürfen die Methoden aus jedem Kontext aufrufen, auch unter einer Sperre. `scope` legt fest, welche Kanten sichtbar sind (`…* (`src/graph_index.rs`)

```rust
pub trait GraphIndex : Send + Sync + 'static {
/// Breitensuche ab `start_node` bis `max_hops` über sichtbare Kanten; Ergebnis
    /// absteigend nach Score.
    fn traverse_at(
        &self,
        start_node: EntityId,
        max_hops: usize,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>>;

    /// Breitensuche ab mehreren Ankern; je Entität zählt der höchste Score.
    ///
    /// Ergebnis absteigend nach Score, bei Gleichstand aufsteigend nach `EntityId`.
    fn multi_traverse_at(
        &self,
        start_nodes: &[EntityId],
        max_hops: usize,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        let mut combined: BTreeMap<EntityId, f32> = BTreeMap::new();
        for &start in start_nodes {
            for (entity_id, score) in self.traverse_at(start, max_hops, scope)? {
                combined
                    .entry(entity_id)
                    .and_modify(|s| *s = s.max(score))
                    .or_insert(score);
            }
        }
        let mut results: Vec<(EntityId, f32)> = combined.into_iter().collect();
        results.sort_by(|a, b| b.1.total_cmp(&a.1));
        Ok(results)
    }

    /// Personalized PageRank ab `seed_nodes` über sichtbare Kanten.
    ///
    /// Erreicht die Potenziteration `config.max_iterations` ohne Konvergenz,
    /// liefert die Methode das letzte Zwischenergebnis (kein Fehler).
    fn personalized_page_rank_at(
        &self,
        seed_nodes: &[EntityId],
        config: &PprConfig,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>>;

    /// Kennzahlen des Graphen.
    fn stats(&self) -> Result<GraphIndexStats>;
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
/// Generates a text stream for a given prompt; the model comes from the provider configuration.
    fn generate_stream<'a>(
        &'a self,
        prompt: &'a str,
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

**`SourceScope`** — *Sichtbarkeitsumfang einer Graph-Abfrage (`D-150`). Eine Kante ist sichtbar, wenn ihr Quelldokument erlaubt ist. Die Engine bildet den Umfang aus `QueryScope.allowed`; damit gelten `CommitSeq`, Ersetzung (`E-53`), Zugriffsfilter (`D-54`) und Mandantengrenze wi…* (`src/graph_index.rs`)

```rust
pub trait SourceScope : Send + Sync {
/// `true`, wenn eine Kante mit Quelle `source` sichtbar ist. `None` heißt: Kante ohne
    /// Herkunft.
    fn allows(&self, source: Option<DocId>) -> bool;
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

**`SyncTextIndex`** — *Synchroner, zustandsloser Textsuch-Port über `ChunkSlot`s (Ring 0, `D-72`, `D-156`). Kein `TxId`, kein `async`, kein Schreibpfad (Schreiben erfolgt über [`CommitApplier`](crate::CommitApplier)).* (`src/text_index.rs`)

```rust
pub trait SyncTextIndex : Send + Sync + 'static {
/// Liefert bis zu `k` beste Treffer `(slot, score)` für `query` über die erlaubten Slots.
    ///
    /// # Errors
    /// Liefert `ContextraError` bei ungültigen Parametern (`k == 0`) oder beschädigten Quellen.
    fn search_slots(
        &self,
        query: &str,
        k: usize,
        allowed: &dyn Fn(crate::ChunkSlot) -> bool,
    ) -> Result<Vec<(crate::ChunkSlot, f64)>>;

    /// Statistik über die indizierten Dokumente.
    fn stats(&self) -> TextIndexStats;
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

    /// Wie [`Vfs::write_atomic`], aber die Datei ist nur für den Eigentümer lesbar
    /// (Unix `0600`, Windows Eigentümer-ACL) — für Schlüsseldateien (`D-123`).
    ///
    /// # Crash-Consistency Contract
    /// Wie `write_atomic`. Die Rechte gelten schon für die Temp-Datei und bleiben über den
    /// `rename` erhalten; es gibt kein Fenster, in dem der Inhalt mit Standardrechten liegt.
    ///
    /// # Fehler
    /// Die Standardimplementierung liefert `Io(Unsupported)`: ein Adapter, der keine Rechte
    /// setzen kann, darf eine Schlüsseldatei nicht stillschweigend mit Standardrechten anlegen.
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()> {
        let _ = (path, data);
        Err(crate::error::ContextraError::Io(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "write_atomic_private wird von diesem Vfs nicht unterstützt",
        )))
    }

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

### Öffentliche Datentypen — Structs (39)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AcceptReceipt` | `{ /// Job identifier. pub id: ErasureId, /// `true` if an identical `(id, plan_hash)` job already existed. pub existing: bool, }` | Receipt returned by [`ErasureKernel::accept`]. | `src/erasure.rs` |
| `AllSources` | `(tuple/unit)` | Umfang ohne Einschränkung: jede Kante ist sichtbar (Werkzeuge, Tests, Verwaltung). | `src/graph_index.rs` |
| `AllowedSources` | `(tuple/unit)` | Umfang über eine feste Menge erlaubter Dokumente; Kanten ohne Herkunft sind unsichtbar. | `src/graph_index.rs` |
| `ApplyInvariantViolation` | `{ /// Betroffene Commit-Sequenz. pub seq: CommitSeq, /// Nullbasierter Index der fehlgeschlagenen Operation im Batch. pub op_index: usize, /// Diagnosegrund. pub… }` | Fehler einer Invariantenverletzung im eigentlich totalen [`CommitApplier::apply_batch`] (`D-90`). | `src/commit_applier.rs` |
| `BackupFile` | `{ /// Pfad relativ zum Datenverzeichnis. pub path: PathBuf, /// Zu kopierende Bytes; beim WAL-Segment die Bytegrenze von `seq`. pub len: u64, }` | Eine einzelne Datei der Sicherungsmenge. | `src/backup.rs` |
| `BackupLease` | `{ /// Wird nie gelesen; wirkt allein über seinen `Drop`. _guard: Box<dyn Send + Sync>, }` | Hält die Quelldateien einer Sicherung; solange sie lebt, löscht der Store keine davon (W-90). Die Freigabe erfolgt per `Drop` des enthaltenen Guards. | `src/backup.rs` |
| `BackupSet` | `{ /// Commit-Sequenz, bei der die Menge eingefroren wurde. pub seq: CommitSeq, /// Store-Formatversion der Menge. pub store_format: u32, /// Zu kopierende Dateie… }` | Eine eingefrorene, konsistente Sicherungsmenge mit ihrer Lease. | `src/backup.rs` |
| `CommitReceipt` | `{ /// Vergebene Commit-Sequenz. pub seq: CommitSeq, /// Im Aktor vergebene Slots, je [`StagedOp::PutChunk`] in Batch-Reihenfolge. pub slots: Vec<ChunkSlot>, }` | Quittung eines erfolgreichen Commits (ST-03). | `src/commit_applier.rs` |
| `ContextSegment` | `{ /// Unique identifier for the chunk. pub chunk_id: u64, /// Text content of the segment. pub text: &'a str, /// Optional model fingerprint reference. pub model… }` | Representation of a context segment passed to context-aware text generation. | `src/embedding.rs` |
| `DurableBatch` | `{ /// Strikte Commit-Sequenz (`I-WAL-1`). pub commit_seq: CommitSeq, /// Monoton geklemmter Unix-Millisekunden-Zeitstempel des Frames (`D-87`). pub commit_unix_m… }` | Persistierter, vom Aktor validierter Batch für den Applier-Task (`SPEC §6.9`). | `src/commit_applier.rs` |
| `EraseRequest` | `{ /// Unique job identifier. pub id: ErasureId, /// Target specification. pub target: EraseTarget, /// Structured reason without PII. pub reason: ErasureReason,… }` | Request to initiate an erasure job on the kernel. | `src/erasure.rs` |
| `ErasureEvent` | `{ /// Unique identifier of the erasure operation. pub id: ErasureId, /// Kind of target affected. pub target_kind: TargetKind, /// Current phase reached. pub pha… }` | Event published to an [`ErasureObserver`] upon reaching an erasure lifecycle phase (SPEC D-118). | `src/observer.rs` |
| `FrozenCollectionView` | `{ /// Mandant. pub tenant: TenantId, /// Collection-ID. pub col: CatalogColId, /// Aktive Generation. pub gen: GenerationId, /// Nächster Slot in dieser Generati… }` | Eingefrorene Sicht einer einzelnen Collection-Generation für den V4-Flush (`SPEC §6.9`, `D-69`). | `src/commit_applier.rs` |
| `FrozenViews` | `{ /// Eingefrorene Commit-Sequenz. pub seq: CommitSeq, /// Eingefrorene Collection-Sichten für V4-Segmentpersistenz. pub collections: Vec<FrozenCollectionView>, }` | Eingefrorener Sichten-Stand eines verschmolzenen Flushs bei `seq` (`SPEC §6.5`, `V4`). | `src/commit_applier.rs` |
| `GateReceipt` | `{ /// Job identifier. pub id: ErasureId, /// Sequence watermark at which the gate became active. pub gated_seq: Seq, /// Monotonic gate epoch after publication.… }` | Receipt returned by [`ErasureKernel::publish_gate`]. | `src/erasure.rs` |
| `GraphIndexStats` | `{ /// Number of active nodes (Entities). pub num_entities: usize, /// Number of active edges. pub num_edges: usize, /// Total bytes allocated by CSR representati… }` | Statistics for the GraphIndex layer. | `src/graph_index.rs` |
| `GroundingAssessment` | `{ /// Raw or calibrated confidence score in [0.0, 1.0] indicating attribution quality. pub score: f32, /// Indicates whether the grounding score meets the requir… }` | Result of a post-hoc grounding / attribution validation check. | `src/lifecycle.rs` |
| `HistogramSnapshot` | `{ /// Sum of all observed values. pub sum: f64, /// Total count of observations. pub count: u64, /// Minimum observed value (None if empty). pub min: Option<f64>… }` | Snapshot of a recorded histogram metric. | `src/metrics.rs` |
| `InMemoryMetricsSink` | `{ counters: RwLock<BTreeMap<MetricKey, Arc<AtomicU64>>>, gauges: RwLock<BTreeMap<MetricKey, f64>>, histograms: RwLock<BTreeMap<MetricKey, HistogramState>>, }` | Production-ready local thread-safe implementation of [`MetricsSink`]. Stores metrics strictly in-process with no external network exports (privacy-pr… | `src/metrics.rs` |
| `JobView` | `{ /// Job identifier. pub id: ErasureId, /// Current state machine state. pub state: ErasureState, /// Resolved erasure scope. pub scope: Arc<ResolvedScope>, ///… }` | Snapshot view of an open erasure job for recovery and orchestration. | `src/erasure.rs` |
| `KeyScope` | `{ rules: Vec<(KeyPattern, Verdict)>, }` | Canonical rule-based key scope using longest-match-wins semantics (WP-02 §4.2, Index §3.1). - Longest matching pattern wins. - For equal byte length,… | `src/erasure.rs` |
| `LayerError` | `{ /// Retry classification. pub kind: LayerErrorKind, /// Layer that produced the error. pub layer: WitnessLayer, /// Static diagnostic detail (must never contai… }` | Structured error returned by an [`ErasureLayer`] implementation. | `src/erasure.rs` |
| `LayerWitness` | `{ layer: WitnessLayer, scanned: u64, remaining: u64, technique: ScanTechnique, measure_kind: MeasureKind, method: ScanMethod, digest: [u8; 32], measured_at: u64, }` | Verifiziertes Messergebnis eines Storage-Scanners (SPEC §12.7.4). Unter INV-WITNESS-MINT-1 kann ein `LayerWitness` ausschließlich in `ScanSession::fi… | `src/scanner/witness.rs` |
| `MetricKey` | `{ /// Metric identifier (e.g. `lsm_commit_total`). pub name: String, /// Sorted label key-value pairs. pub labels: Vec<(String, String)>, }` | Key identifying a metric by name and sorted key-value labels. | `src/metrics.rs` |
| `MetricSnapshot` | `{ /// Counter metrics (accumulated values). pub counters: BTreeMap<MetricKey, u64>, /// Gauge metrics (last recorded f64 values). pub gauges: BTreeMap<MetricKey,… }` | In-memory snapshot of all metrics collected by [`InMemoryMetricsSink`]. | `src/metrics.rs` |
| `NoopCommitApplier` | `(tuple/unit)` | Standard-No-op-Applier für reine Store-Instanzen ohne angebundene Ring-3-Engine. | `src/commit_applier.rs` |
| `NoopMetricsSink` | `(tuple/unit)` | A no-op implementation of [`MetricsSink`] that silently discards all metrics events. | `src/metrics.rs` |
| `PurgeCx` | `{ /// Identifier of the active erasure job. pub erasure_id: ErasureId, /// Deterministic clock source. pub clock: &'a dyn Clock, /// Cooperative cancellation sig… }` | Execution context passed to layer purgers. | `src/erasure.rs` |
| `PurgeOutcome` | `{ /// Progress snapshot (`cursor == None` indicates layer completion). pub progress: LayerProgress, /// Units durably committed during this invocation. pub units… }` | Result of a resumable layer purge tick. | `src/erasure.rs` |
| `ResolvedScope` | `{ /// Unique erasure job identifier. pub id: ErasureId, /// Target kind classification. pub target_kind: TargetKind, /// Canonical key scope rules. pub keys: Key… }` | Fully resolved erasure plan shared across the kernel and all storage layers. | `src/erasure.rs` |
| `ScanSession` | `{ layer: WitnessLayer, plan_hash: [u8; 32], technique: ScanTechnique, scanned: u64, remaining: u64, control_matches: u64, unit_hashes: Vec<[u8; 32]>, }` | Laufende Scan-Session zur kontrollierten Erzeugung eines `LayerWitness`. | `src/scanner/session.rs` |
| `SealReceipt` | `{ /// Job identifier. pub id: ErasureId, /// Achieved guarantee level (downgraded if any layer is `NotMeasured`). pub guarantee: Guarantee, /// Documented except… }` | Receipt returned by [`ErasureKernel::seal`]. | `src/erasure.rs` |
| `SeededRng` | `{ state: AtomicU64, }` | A fast, deterministic 64-bit pseudorandom number generator using SplitMix64 with atomic state transitions (`AtomicU64`). Lock-free and thread-safe wi… | `src/rng.rs` |
| `SequentialIdGen` | `{ next: AtomicU64, }` | A thread-safe ID generator that produces monotonically increasing 64-bit IDs. Wraps around safely on integer overflow (`u64::MAX` -> `0`) via atomic… | `src/id_gen.rs` |
| `StorageStats` | `{ /// Number of SSTable segments. pub num_segments: usize, /// Total size of all SSTables in bytes. pub total_size_bytes: u64, /// Total size of memtables in byt… }` | Statistics for the storage engine. | `src/storage.rs` |
| `SystemClock` | `{ start_instant: Instant, }` | Standard production implementation of [`Clock`] backed by [`SystemTime`] and [`Instant`]. | `src/clock.rs` |
| `TextIndexStats` | `{ /// Total number of documents indexed. pub num_documents: usize, /// Total number of tokens across all documents. pub num_tokens: usize, /// Estimated memory u… }` | Statistics for a text index. | `src/text_index.rs` |
| `VectorIndexStats` | `{ /// Number of active (non-deleted) vectors. pub num_vectors: usize, /// Estimated memory usage in bytes. pub memory_usage_bytes: usize, /// Number of HNSW laye… }` | Statistics for a vector index. | `src/vector_index.rs` |
| `VfsOpenOptions` | `{ /// Opens the file with read access. pub read: bool, /// Opens the file with write access. pub write: bool, /// Creates a new file if it does not exist. pub cr… }` | Options configuring how a file is opened via [`Vfs::open`]. | `src/vfs.rs` |

### Öffentliche Datentypen — Enums (21)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `CommitOutcome` | `/// Frame ist durable geschrieben **und** im Applier publiziert (`visible_seq >= seq`). Committed(CommitReceipt), /// Vor Eintritt in den Schreibpuffer abgewiesen — beweisbar nichts geschrieben. Reje…` | Dreiwertiges Ergebnis eines Commits an der Schreibpuffer-Grenze (`D-89`). | `src/commit_applier.rs` |
| `CommitRequest` | `/// Gewöhnlicher Batch-Commit (slot-lose Operationsfolge aus Schritt 1). SubmitBatch { /// Operationen des Commits. ops: Vec<StagedOp>, }, /// Atomare Collection-Anlage im Aktor-Katalog (`D-97` Nr. 1…` | Typisierte Anfrage an den WAL-Writer-Aktor (`SPEC §6.9`, `D-89`, `D-97`). | `src/commit_applier.rs` |
| `DiscardRule` | `/// Version must be retained (e.g. `Open` or `Restricted`). Keep, /// Version is erased within the active scope and may be physically dropped. MayDrop,` | Discard rule for compaction and flush operations. | `src/gate.rs` |
| `DocScope` | `/// Explicit set of document IDs within a collection. Set { /// Tenant ID. tenant: TenantId, /// Collection name without internal prefix. collection: String, /// Sorted set of document IDs. docs: BTr…` | Document-level scope for secondary indices (text, vector, graph). | `src/erasure.rs` |
| `EgressDecision` | `/// Request is permitted to leave without modification. Allow, /// Request is permitted but payload must be redacted or sanitized. Redact(String), /// Request is denied. Deny(String),` | Egress evaluation decision. | `src/policy.rs` |
| `EmbeddingError` | `/// Provider is unreachable or unavailable. #[error("Provider unavailable: {0}")] Unavailable(String), /// Computation failed during embedding generation. #[error("Embedding failed: {0}")] Computatio…` | Error types encountered during embedding operations. | `src/embedding.rs` |
| `GateDecision` | `/// Key or document is open for reading. Open, /// Key or document is temporarily restricted (e.g. pending gate sequence); never discard. Restricted, /// Key or document has been erased. Access must…` | Gate decision for point queries and document lookups. | `src/gate.rs` |
| `IoClass` | `/// Foreground user queries and writes (highest priority). Interactive, /// Background physical erasure. Erase, /// Background LSM compaction. Compaction,` | I/O scheduling class for budget arbitration. | `src/erasure.rs` |
| `KeyPattern` | `/// Matches any key starting with the given byte prefix. Prefix(Vec<u8>), /// Matches only the exact byte sequence. Exact(Vec<u8>),` | Pattern matching raw storage keys in a [`KeyScope`]. | `src/erasure.rs` |
| `MeasureKind` | `/// Vollständige Prüfung aller aktiven Einheiten/Schlüssel/Slots. Complete, /// Stichprobenartige Inhaltsprüfung (`n` von `total` Einheiten). Sample { /// Geprüfte Stichprobenanzahl. n: u64, /// Gesa…` | Messart eines Löschnachweises je Schicht (`SPEC §5.3`, `D-102`). | `src/scanner/layer.rs` |
| `ObservedPhase` | `/// Read-gate is established; all future reads will see target as erased. Gated, /// Physical purge and verification complete. Completed, /// Access restriction policy is activated (D-116). Restricte…` | Observed lifecycle phase of an erasure operation (SPEC D-118). | `src/observer.rs` |
| `ObserverError` | `/// Delivery failed due to transient network or backend error. #[error("transient delivery failure: {0}")] Transient(String), /// Delivery rejected permanently by the receiver. #[error("permanent del…` | Error returned by an [`ErasureObserver`] during notification delivery (SPEC D-118). | `src/observer.rs` |
| `PressureHint` | `/// Normal load. Normal, /// Elevated load; background work should throttle. Elevated, /// Critical load; `Erase` and `Compaction` pause while `Interactive` continues. Critical,` | System I/O pressure signal for cooperative throttling. | `src/erasure.rs` |
| `RangeGate` | `/// Entire prefix range is open for reading. EntirelyOpen, /// Prefix range contains both open and blocked keys; per-key checks required. Partial, /// Entire prefix range is blocked; scan can short-c…` | Gate decision for a prefix or range scan. | `src/gate.rs` |
| `ScanTechnique` | `/// Direkter struktureller Scan. Structural, /// Scan über entschlüsselte Ansicht. DecryptedView, /// Index-Introspektion. IndexIntrospection, /// Nadel-Scan (Needle Scan). NeedleScan, /// Schicht wu…` | Angewandte Methode/Technik während der Verifikation. | `src/scanner/layer.rs` |
| `StagedOp` | `/// Einfügen eines neuen Chunks samt optionalem Vektor; `ChunkSlot` vergibt erst Schritt 2. PutChunk { /// Mandant. tenant: TenantId, /// Collection. col: CatalogColId, /// Kanonisch kodierter Chunk-…` | Slot-lose vorbereitete Operation aus Schritt 1 (außerhalb des Aktors, `I-2`). | `src/commit_applier.rs` |
| `VectorDeleteMode` | `/// Synchronous graph repair during vector deletion. SynchronousRepair, /// Asynchronous background graph repair during vector deletion. BackgroundRepair,` | Vector deletion mode for vector index maintenance (§15). | `src/vector_index.rs` |
| `Verdict` | `/// Keys matching this pattern are included in the erasure scope. In, /// Keys matching this pattern are excluded from the erasure scope. Out,` | Scope inclusion verdict for a [`KeyPattern`]. | `src/erasure.rs` |
| `VerifiedVia` | `/// Read bypassed page cache via Direct I/O (`O_DIRECT` or `F_NOCACHE`). Direct, /// Read performed after page cache eviction hint (`posix_fadvise(POSIX_FADV_DONTNEED)`). CacheDropped, /// Read perfo…` | Method via which medium verification was performed (SPEC D-113). | `src/vfs.rs` |
| `WalOp` | `/// Kanonisch kodierter Chunk-Datensatz `t:{tenant}:c:{col}:r:{slot_be32}`. PutRecord { /// Mandanten-ID. tenant: TenantId, /// Dichte Collection-ID. col: CatalogColId, /// Generation der Collection,…` | Einzelne Operation innerhalb eines `MFW5`-Batch-Frames (`SPEC §6.3`, `I-15`). | `src/commit_applier.rs` |
| `WitnessLayer` | `/// LSM Memtable LsmMemtable, /// SsTable Dateien über alle Level SsTableAllLevels, /// HNSW Vektorgraph-Index HnswIndex, /// Write-Ahead-Log Segmente WalAllSegments, /// Compressed Sparse Row Graph…` | Identifikator für die physische Storage-Schicht. | `src/scanner/layer.rs` |

### Typ-Aliase (3)

| Alias | Definition | Beschreibung |
|---|---|---|
| `BoxFuture` | `type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>` | Type alias for a pinned, heap-allocated `Future` that is `Send` and dyn-compatible. |
| `BoxStream` | `type BoxStream<'a, T> = Pin<Box<dyn futures_util::stream::Stream<Item = T> + Send + 'a>>` | Type alias for a pinned, heap-allocated `Stream` that is `Send` and dyn-compatible. |
| `KvPair` | `type KvPair= (Bytes, Bytes)` | Schlüssel-Wert-Paar der Scan- und Batch-Schnittstellen (`WP-R2`): referenzgezählte Ausschnitte, damit Engines ohne Kopie liefern können. |

### Konstanten (5)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `LAYER_CHECKPOINTS` | `&str` | Wire-Name der Checkpoint-Schicht (Erasure A-3). Journal-Format unverändert. |
| `LAYER_TEXT` | `&str` | Wire-Name der Text-Index-Schicht (Erasure A-3). Entspricht dem bisherigen `Custom("TextIndex")`. |
| `MAX_BYTES` | `usize` | Maximum total pattern byte length permitted in a single [`KeyScope`] (1 MiB). |
| `MAX_RULES` | `usize` | Maximum number of rules permitted in a single [`KeyScope`]. |
| `MAX_SCAN_MERGE_ACCUMULATOR` | `usize` | Harte Obergrenze für die Anzahl distinkter Keys, die eine StorageEngine- Implementierung während eines einzelnen scan()/scan_prefix_bounded()-Aufrufs… |

### Öffentliche Funktionen (37)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn new<G: Send + Sync + 'static>(guard: G) -> Self` | Erzeugt eine Lease aus einem Guard; dessen `Drop` gibt die Dateien frei. | `src/backup.rs` |
| `pub fn new() -> Self` | Creates a new [`SystemClock`] using the current [`Instant`] as the monotonic baseline. | `src/clock.rs` |
| `pub fn into_result(self) -> Result<CommitSeq>` | Wandelt ein [`CommitOutcome`] für Alt-Schnittstellen in `Result<CommitSeq>` um. | `src/commit_applier.rs` |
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
| `pub fn remaining(&self) -> u64` | Gibt die Anzahl der verbleibenden Lebendeinträge zurück. | `src/scanner/witness.rs` |
| `pub fn scanned(&self) -> u64` | Gibt die Anzahl der während der Verifikation gescannten Einheiten zurück. | `src/scanner/witness.rs` |
| `pub fn technique(&self) -> &ScanTechnique` | Gibt die angewandte Scantechnik zurück. | `src/scanner/witness.rs` |
| `pub fn witness_layer(&self) -> &WitnessLayer` | Gibt die gescannte Storage-Schicht als &WitnessLayer zurück. | `src/scanner/witness.rs` |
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
pub mod dir;
pub mod dirlock;
pub mod durability;
pub mod durable;
pub mod error;
pub mod fsclass;
pub mod memory;
pub mod mmap;
pub mod posix;
pub use acl_win32::{set_restrictive_file_acl, verify_file_acl_owner_only};
pub use dir::{sync_dir, DirSyncStatus, SyncDirError};
pub use dirlock::{DirLock, DIR_LOCK_FILE};
pub use durability::{ atomic_rename_durable, durable_flush_file, write_all_durable, write_atomic, DurableFile, };
pub use error::{Error, Result};
pub use fsclass::{classify_filesystem, SysFsClass};
pub use memory::physical_memory_bytes;
pub use mmap::{mmap_readonly, ReadOnlyMap, SealedFile, SealedMap, SealedReadOnly, Unsealed};
pub use posix::{available_space, ensure_fd_limit, set_fd_limit};
```

### Schnittstellen — Public Traits (1)

**`FsOps`** — *Dateisystem-Naht für Fehlerinjektion (Crash-/Fault-Harness, WP-8).* (`src/durable.rs`)

```rust
pub trait FsOps {
/// Legt die Temp-Datei exklusiv an. Bei `private` hat sie von Anfang an nur den Eigentümer
    /// als Berechtigten (Unix `0600`, Windows Eigentümer-ACL), ohne Fenster mit Standardrechten.
    fn create_new(&self, path: &Path, private: bool) -> io::Result<File>;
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
    /// Ob die Plattform `fsync` auf Verzeichnisse unterstützt (`D-84`). Windows: nein, dort
    /// ist der Verzeichnis-Sync ein planmäßiges `UnsupportedOnPlatform` und kein Fehler.
    fn dir_sync_supported(&self) -> bool {
        !cfg!(windows)
    }
}
```

### Öffentliche Datentypen — Structs (13)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AtomicFileWriter` | `{ fs: F, tmp: PathBuf, dest: PathBuf, file: Option<File>, bytes: u64, /// Erster Schreibfehler (`write`, `flush`, `seek`); `commit` verweigert dann (I-SYS-2). wr… }` | Schreibt eine Datei atomar: Temp-Datei → fsync → rename → fsync(dir). Ohne `commit` wird die Temp-Datei beim Drop entfernt (Best Effort). | `src/durable.rs` |
| `AtomicWriteOptions` | `{ /// Nur der Eigentümer darf lesen und schreiben (Unix `0600`, Windows Eigentümer-ACL); /// gilt schon für die Temp-Datei und bleibt über `rename` erhalten (`D-… }` | Optionen für atomares Schreiben ([`write_atomic_with`]). | `src/durable.rs` |
| `CommitReceipt` | `{ /// Ziel der Veröffentlichung. pub dest: PathBuf, /// Geschriebene Bytes. pub bytes: u64, /// Ergebnis des Verzeichnis-Syncs. `UnsupportedOnPlatform` heißt: Di… }` | Quittung eines erfolgreichen Commits. | `src/durable.rs` |
| `DirLock` | `{ _file: File, }` | Exklusive Sperre auf einer Datei, die beim `Drop` bewusst liegen bleibt. Ein Unlink beim Freigeben öffnete eine Race: A löscht die Datei, B hält die… | `src/dirlock.rs` |
| `DurabilityState` | `{ poisoned: AtomicBool, }` | Durability-Zustand eines Index. Nach einem Sync-Fehler `poisoned` bis zum Neuladen. | `src/durable.rs` |
| `DurableError` | `{ /// Fehlgeschlagener Schritt. pub step: DurableStep, /// Zugrunde liegender I/O-Fehler. pub source: io::Error, }` | Fehler der Durable-Write-Sequenz mit Schrittangabe. | `src/durable.rs` |
| `DurableFile` | `{ file: File, poisoned: bool, }` | Ein sicherer RAII-Wrapper um [`std::fs::File`], der die Invariante **INV-SYS-FSYNC-1** erzwingt: Sobald ein Schreibzugriff oder ein `fsync`/`fdatasyn… | `src/durability.rs` |
| `Poisoned` | `(tuple/unit)` | Der Zustand ist vergiftet (SYS-15): nach einem `fsync`-Fehler wird nicht erneut synchronisiert. | `src/durable.rs` |
| `RealFs` | `(tuple/unit)` | Echte Dateisystem-Operationen. | `src/durable.rs` |
| `SealedFile` | `{ file: File, expected_len: u64, _marker: std::marker::PhantomData<State>, }` | Ein typisierter Dateiwächter, der den Versiegelungszustand einer Datei zur Compilezeit und Laufzeit abbildet. | `src/mmap.rs` |
| `SealedMap` | `{ inner: memmap2::Mmap, }` | Sichere Nur-Lese-Speicherabbildung für versiegelte, unveränderliche Dateien (INV-IO-1). | `src/mmap.rs` |
| `SealedReadOnly` | `(tuple/unit)` | Typzustands-Marker: Zeigt an, dass eine Datei vollständig versiegelt, unveränderlich und prüfsummenverifiziert ist (gemäß INV-IO-1 und INV-ENCRYPT-RE… | `src/mmap.rs` |
| `Unsealed` | `(tuple/unit)` | Typzustands-Marker: Zeigt an, dass eine Datei noch unversiegelt oder potenziell veränderlich ist. | `src/mmap.rs` |

### Öffentliche Datentypen — Enums (6)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `DirSyncStatus` | `/// Verzeichnis-Metadaten wurden physisch synchronisiert. Synced, /// Die Plattform unterstützt kein Verzeichnis-`fsync` (Windows + `MoveFileExW`). UnsupportedOnPlatform,` | Ergebnis eines plattformbewussten Verzeichnis-Syncs (`R-4`, `D-84`). | `src/dir.rs` |
| `DurableStep` | `/// Anlegen der Temp-Datei. Create, /// Schreiben in die Temp-Datei. Write, /// `fsync` der Temp-Datei. SyncFile, /// Atomares `rename` auf das Ziel. Rename, /// Öffnen des Elternverzeichnisses. DirO…` | Schritt der Durable-Write-Sequenz, in dem ein Fehler auftrat. | `src/durable.rs` |
| `Error` | `/// Eine physische Synchronisation (`fsync`/`fdatasync`/`FlushFileBuffers`) ist fehlgeschlagen. /// Nach diesem Fehler ist das betroffene Handle unwiderruflich vergiftet (INV-SYS-FSYNC-1). #[error("d…` | Typisierter Systemfehler für Low-Level-OS-Operationen. | `src/error.rs` |
| `SyncDirError` | `/// Der Zustand ist vergiftet: nach einem `fsync`-Fehler wird nicht erneut synchronisiert (R-4). Poisoned(Poisoned), /// Ein echter I/O-Fehler mit Schritt (`DirOpen` oder `DirSync`) und Fehlerart. Io…` | Fehler von [`DurabilityState::sync_dir`] (SYS-15). Vergiftet und echtes I/O sind getrennte Varianten, damit der Aufrufer sie nicht am Text unterschei… | `src/dir.rs` |
| `SysFsClass` | `/// Lokales Dateisystem ohne CoW-Besonderheit (`ext4`, `xfs`, `ntfs`). Local, /// Arbeitsspeicher-Dateisystem (`tmpfs`, `ramfs`): `fsync` ist dort wirkungslos, /// Durability-Messwerte sind ungültig…` | Rohe Dateisystem-Klasse von `contextra-sys` ohne Abhängigkeit zu `contextra-types`. | `src/fsclass.rs` |
| `TmpScheme` | `/// `.{ziel}.{pid}.{seq}.tmp` (Standard; Vector-Index, Store-`RealFs`). #[default] Hidden, /// `{ziel}.new.{pid}.{seq}` (Manifest: `MANIFEST.new.<pid>.<seq>`). NewSuffix,` | Namensschema der Temp-Datei neben dem Ziel. Die Namen sind Format auf der Platte (`I-21`): Recovery erkennt verwaiste Reste daran. | `src/durable.rs` |

### Typ-Aliase (2)

| Alias | Definition | Beschreibung |
|---|---|---|
| `ReadOnlyMap` | `type ReadOnlyMap= memmap2::Mmap` | Typ der Nur-Lese-Abbildung aus [`mmap_readonly`]; Aufrufer brauchen so keine eigene `memmap2`-Abhängigkeit (einziger Weg zur Abbildung führt über `sy… |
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
| `pub fn set_restrictive_file_acl(_path: &Path) -> std::io::Result<()>` | Ohne Rechtemodell `Unsupported`: ein No-op würde Schutz vortäuschen (ES-5). | `src/acl_win32.rs` |
| `pub fn verify_file_acl_owner_only(path: &Path) -> std::io::Result<()>` | Verifiziert unter Unix, dass eine Datei strikt auf den Besitzer beschränkt ist (`0600`) und dem aktuellen Prozess gehört. # Ablauf 1. Liest… | `src/acl_win32.rs` |
| `pub fn verify_file_acl_owner_only(path: &Path) -> std::io::Result<()>` | Verifiziert unter Windows, dass die Datei über eine geschützte DACL verfügt, die ausschließlich dem aktuellen Prozessbesitzer Zugriff gewäh… | `src/acl_win32.rs` |
| `pub fn verify_file_acl_owner_only(_path: &Path) -> std::io::Result<()>` | Ohne Rechtemodell `Unsupported` (ES-5). | `src/acl_win32.rs` |
| `pub fn sync_dir(path: &Path) -> io::Result<DirSyncStatus>` | Synchronisiert ein Verzeichnis und unterscheidet `Synced` und `UnsupportedOnPlatform` (`D-84`). Ein `Err` ist ein echter I/O-Fehler. Der Au… | `src/dir.rs` |
| `pub fn sync_dir(&self, path: &Path) -> Result<DirSyncStatus, SyncDirError>` | [`sync_dir`] mit Vergiftung (R-4/R-10). Ein `fsync`-Fehler vergiftet, danach verweigert jeder weitere Aufruf den Sync ohne erneuten `fsync`… | `src/dir.rs` |
| `pub fn try_acquire(dir: &Path) -> Result<Self>` | Sperrt `dir/.dirlock` mit genau einem Versuch. # Errors Siehe [`DirLock::try_acquire_file`]. | `src/dirlock.rs` |
| `pub fn try_acquire_file(path: PathBuf) -> Result<Self>` | Sperrt die Datei `path` mit genau einem Versuch und legt sie bei Bedarf an. # Errors [`Error::AlreadyLocked`], wenn ein anderer Halter die… | `src/dirlock.rs` |
| `pub fn atomic_rename_durable(src: &Path, dst: &Path) -> IoResult<()>` | Benennt `src` atomar nach `dst` um (`MoveFileExW` mit `WRITE_THROUGH` unter Windows, `D-84`). | `src/durability.rs` |
| `pub fn durable_flush_file(file: &File, metadata_changed: bool) -> IoResult<()>` | Flasht Dateiinhalt und optional Metadaten auf den physischen Datenträger gemäß den Garantien der Zielplattform. | `src/durability.rs` |
| `pub fn get_ref(&self) -> Result<&File>` | Gibt eine Referenz auf die innere [`File`] zurück, sofern das Handle nicht vergiftet ist. | `src/durability.rs` |
| `pub fn is_poisoned(&self) -> bool` | Gibt `true` zurück, wenn das Datei-Handle infolge eines früheren Flush-Fehlers vergiftet ist. | `src/durability.rs` |
| `pub fn new(file: File) -> Self` | Kapselt eine geöffnete [`File`] in einem gesunden, unvergifteten Zustand. | `src/durability.rs` |
| `pub fn sync_all(&mut self) -> Result<()>` | Flasht Dateiinhalt und Metadaten auf das physische Speichermedium. | `src/durability.rs` |
| `pub fn sync_data(&mut self) -> Result<()>` | Flasht den Dateiinhalt (ohne Metadaten, z. B. via `fdatasync` unter Linux). | `src/durability.rs` |
| `pub fn write_all(&mut self, buf: &[u8]) -> Result<()>` | Schreibt `buf` vollständig (ohne `fsync`). Ein Fehler vergiftet das Handle, weil nach einem Teilschreiben die Append-Position ungewiss ist… | `src/durability.rs` |
| `pub fn write_all_durable(file: &mut File, mut buf: &[u8]) -> IoResult<()>` | Schreibt die gesamten Bytes aus `buf` zuverlässig in `file`, unter robuster Behandlung partieller Schreibvorgänge und Signal-Unterbrechunge… | `src/durability.rs` |
| `pub fn write_atomic(target: &Path, data: &[u8]) -> IoResult<DirSyncStatus>` | Schreibt `data` atomar und dauerhaft nach `target`. Dünne Hülle um [`crate::durable::write_atomic_bytes`], die einzige Implementierung dies… | `src/durability.rs` |
| `pub fn clear(&self)` | Zurücksetzen, nachdem der Index neu geladen wurde. Öffentlich, weil nur der Besitzer des Zustands (`contextra-vector`) weiß, wann das gesch… | `src/durable.rs` |
| `pub fn commit(mut self) -> Result<CommitReceipt, DurableError>` | `fsync(file) -> rename -> fsync(dir)`; jeder Fehler wird propagiert. Schlug vorher ein Schreibzugriff fehl, wird nichts veröffentlicht und… | `src/durable.rs` |
| `pub fn create(dest: &Path) -> Result<Self, DurableError>` | Legt den Writer auf dem echten Dateisystem an. | `src/durable.rs` |
| `pub fn create_with(fs: F, dest: &Path) -> Result<Self, DurableError>` | Legt den Writer mit austauschbarer Dateisystem-Naht an (`create_new`). | `src/durable.rs` |
| `pub fn create_with_opts( fs: F, dest: &Path, opts: &AtomicWriteOptions, ) -> Result<Self, DurableError>` | Wie [`Self::create_with`], mit Rechte- und Namensoptionen. | `src/durable.rs` |
| `pub fn is_poisoned(&self) -> bool` | `true`, wenn Saves verweigert werden. | `src/durable.rs` |
| `pub fn observe(&self, e: &DurableError)` | Markiert den Zustand als vergiftet, wenn der Schritt dies verlangt. | `src/durable.rs` |
| `pub fn poisons(&self) -> bool` | Poison-Matrix (SYS-03). Vergiftet wird bei jedem `fsync`-Fehler (`SyncFile`, `DirSync`), weil ein zweiter `fsync` nach einem Fehler falsch… | `src/durable.rs` |
| `pub fn publish(tmp: &Path, dest: &Path) -> Result<DirSyncStatus, DurableError>` | [`publish_with`] auf dem echten Dateisystem. | `src/durable.rs` |
| `pub fn publish_with<F: FsOps>( fs: &F, tmp: &Path, dest: &Path, ) -> Result<DirSyncStatus, DurableError>` | Veröffentlicht eine bereits vollständig geschriebene und synchronisierte Temp-Datei: `rename -> fsync(dir)`. Bei Rename-Fehler wird die Tem… | `src/durable.rs` |
| `pub fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64>` | Positioniert die Temp-Datei neu (Header-Backpatch). | `src/durable.rs` |
| `pub fn sweep(self, dir: &Path, stem: &str) -> io::Result<usize>` | Entfernt verwaiste Temp-Dateien dieses Schemas zum Ziel `stem` nach einem Crash (nur reguläre Dateien). Gibt die Anzahl zurück. Unix: Datei… | `src/durable.rs` |
| `pub fn sweep_stale_tmp(dir: &Path, stem: &str) -> io::Result<usize>` | Entfernt verwaiste Temp-Dateien (`.{stem}.{pid}.{seq}.tmp`) nach einem Crash. Gibt die Anzahl zurück. | `src/durable.rs` |
| `pub fn sync_and_publish(tmp: &Path, dest: &Path) -> Result<(), DurableError>` | Synchronisiert `tmp` (fsync) und veröffentlicht sie anschließend. | `src/durable.rs` |
| `pub fn sync_file(file: &File) -> io::Result<()>` | `fsync` einer Datei; einziger erlaubter Einstieg für Appends (WAL) außerhalb des Writers. | `src/durable.rs` |
| `pub fn tmp_path(self, dest: &Path) -> PathBuf` | Erzeugt einen prozess- und aufrufeindeutigen Temp-Pfad neben `dest`. | `src/durable.rs` |
| `pub fn tmp_path(&self) -> &Path` | Pfad der Temp-Datei (für Diagnose und Tests). | `src/durable.rs` |
| `pub fn unique_tmp_path(dest: &Path) -> PathBuf` | Erzeugt einen prozess- und aufrufeindeutigen Temp-Pfad neben `dest` im Standardschema [`TmpScheme::Hidden`]: `.{name}.{pid}.{seq}.tmp`. | `src/durable.rs` |
| `pub fn unlink_durable(path: &Path) -> Result<(), DurableError>` | [`unlink_with`] auf dem echten Dateisystem. | `src/durable.rs` |
| `pub fn unlink_with<F: FsOps>(fs: &F, path: &Path) -> Result<(), DurableError>` | Entfernt `path` durable: `unlink -> fsync(dir)`. Jeder Fehler wird propagiert (INV-VEC-FSYNC-1); der Aufrufer vergiftet seinen `DurabilityS… | `src/durable.rs` |
| `pub fn write_atomic_bytes(dest: &Path, data: &[u8]) -> Result<CommitReceipt, DurableError>` | Schreibt `data` atomar nach `dest` (Wrapper um [`AtomicFileWriter`]). | `src/durable.rs` |
| `pub fn write_atomic_with( dest: &Path, data: &[u8], opts: &AtomicWriteOptions, ) -> Result<CommitReceipt, DurableError>` | Schreibt `data` atomar nach `dest` mit [`AtomicWriteOptions`] (Rechte, Temp-Namensschema). | `src/durable.rs` |
| `pub fn classify_filesystem(path: &Path) -> SysFsClass` | Klassifiziert den Speicherpfad gemäß `SPEC §9.3`. Stufe 1 fragt das Betriebssystem (Linux `statfs`, macOS `f_fstypename`, Windows `GetVolum… | `src/fsclass.rs` |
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
| `pub fn mmap_readonly(file: &File) -> io::Result<ReadOnlyMap>` | Erstellt eine unveränderliche Nur-Lese-Speicherabbildung (Read-Only Memory Map) für eine geöffnete Datei. # Vorbedingung Solange die Abbild… | `src/mmap.rs` |
| `pub fn new_verified(file: File, expected_len: u64) -> io::Result<Self>` | Erstellt eine versiegelte Dateireferenz nach erfolgreicher Integritäts- und Prüfsummenverifikation. | `src/mmap.rs` |
| `pub fn verified_len(&self) -> u64` | Gibt die verifizierte Dateilänge in Bytes zurück. | `src/mmap.rs` |
| `pub fn available_space(path: &Path) -> std::io::Result<u64>` | Ermittelt den für unprivilegierte Prozesse verfügbaren freien Speicherplatz (in Bytes) auf dem Dateisystem, das `path` (bzw. dessen existie… | `src/posix.rs` |
| `pub fn ensure_fd_limit(min_fds: u64) -> bool` | Stellt sicher, dass das weiche Limit für offene Dateideskriptoren (`RLIMIT_NOFILE`) mindestens `min_fds` beträgt. Hebt es höchstens bis zum… | `src/posix.rs` |
| `pub fn set_fd_limit(limit: u64) -> bool` | Setzt das weiche und harte Dateideskriptorlimit (`RLIMIT_NOFILE`) des aktuellen Prozesses exakt auf `limit`. | `src/posix.rs` |


---

## `contextra-simd`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | Fertig |
| **Zweck** | AVX2/AVX-512/NEON SIMD-Distanzberechnungskerne mit Laufzeit-Dispatch (Unsafe-Insel). |
| **Unsafe-Code** | Ja (deklarierte Unsafe-Insel) |
| **Interne Abhängigkeiten** | — |
| **Externe Abhängigkeiten (Auswahl)** | `thiserror` |

### Architekturbeschreibung

# Crate `contextra-simd`  **Ring-Zugehörigkeit:** Ring 0 (Kern, unsafe-Insel).  **Zweck:** Diese Crate stellt hochoptimierte Vektor-Distanzberechnungen bereit. SIMD (Single Instruction, Multiple Data) nutzt spezielle Prozessorregister (z. B. 128-Bit bei ARM NEON, 256-Bit bei x86 AVX2, 512-Bit bei x86 AVX-512), um mehrere Gleitkomma- oder Ganzzahl-Operationen parallel mit einem einzigen CPU-Befehl auszuführen.  **Verbindung im System:** - **Abhängigkeiten (normal):** `thiserror`. Keine internen Crates. - **Wird eingebunden von:** `contextra-vector` (Ring 1) zur Beschleunigung von Ähnlichkeitssuchen in Vektorindizes (z. B. HNSW = Hierarchical Navigable Small World).  **Architektur:** 1. `kernels/`: Enthält isolierte Implementierungen für Skalar (Referenz), AVX2, AVX-512 und ARM NEON. 2. `dispatch.rs`: Ermittelt beim Start dynamisch die CPU-Fähigkeiten und wählt den schnellsten sicheren Pfad. 3. `lib.rs`: Bietet die sichere öffentliche Schnittstelle. Kernels setzen **endliche Eingaben** voraus (die NaN/±Inf-Prüfung liegt an der Einfügegrenze in `contextra-vector`).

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

### Öffentliche Funktionen (37)

| Signatur | Beschreibung | Datei |
|---|---|---|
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
| `pub fn compute_distance_f32_bytes_trusted( a: &[f32], b_bytes: &[u8], metric: DistanceMetric, ) -> Result<f32>` | Berechnet die Distanz zwischen einem `f32`-Vektor und einem rohen Byte-Puffer (`&[u8]`), der `f32`-Werte darstellt. Dies ist besonders nütz… | `src/lib.rs` |
| `pub fn compute_distance_trusted(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32>` | Berechnet die Distanz zwischen zwei `f32`-Vektoren. **Vorbedingung:** beide Eingaben sind endlich (kein NaN/±Inf). Die Prüfung macht `conte… | `src/lib.rs` |


---

## `contextra-crypto`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | In Migration |
| **Zweck** | AES-256-GCM-SIV, WAL-HMAC-Integritätsketten, Zeroize und Deletion-Proofs. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `aes-gcm-siv`, `argon2`, `crc32fast`, `hkdf`, `hmac`, `rand`, `sha2`, `thiserror`, `zeroize` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod crypto;
pub mod error;
pub mod install;
pub mod keys_file;
pub use crypto::{hkdf_expand, ledger_mac, KdfParams, KeyManager, KeysHeader, SecretString};
pub use error::{CryptoError, Result};
pub use install::InstallKey;
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |
| `test-utils` | `[]` |

### Öffentliche Datentypen — Structs (5)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `InstallKey` | `(tuple/unit)` | Installationsschlüssel. Kein `Clone`, `Default` oder `Serialize` (SPEC R-2). | `src/install.rs` |
| `KdfParams` | `{ /// Speicherkosten in KiB. pub m_kib: u32, /// Anzahl der Durchläufe. pub t_cost: u32, /// Parallelität (Lanes). pub p_cost: u32, }` | Zentraler kryptographischer Schlüsselmanager für symmetrische Verschlüsselung. Hält den Master-Key im RAM, leitet per HKDF-Expand datei- und mandante… | `src/crypto.rs` |
| `KeyManager` | `{ key: Zeroizing<[u8; 32]>, cipher: Aes256GcmSiv, /// Zufallsbasis der Nonces (96 Bit, Bits 96..128 bleiben 0), CG-01. nonce_base: u128, nonce_counter: AtomicU64, }` | — | `src/crypto.rs` |
| `KeysHeader` | `{ /// Zufälliges Salt (mindestens 8 Byte, siehe [`KeyManager::open`]). pub salt: Vec<u8>, /// Argon2id-Kosten. pub params: KdfParams, }` | Ableitungsparameter einer Passphrase: Salt und Argon2id-Kosten (`I-CRY-4`). Reine Rechengröße im Speicher; das Plattenformat von `keys.hdr` liegt in… | `src/crypto.rs` |
| `SecretString` | `(tuple/unit)` | Passphrase, die beim Freigeben im Speicher überschrieben wird (`AU-S02b`, SPEC R-2). Absichtlich weder `Clone`, `Default` noch `Serialize`; `Debug` z… | `src/crypto.rs` |

### Öffentliche Datentypen — Enums (1)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `CryptoError` | `#[error("encryption failed: {0}")] Encryption(String), #[error("decryption failed: {0}")] Decryption(String), #[error("AEAD operation failed: {0}")] Aead(String), #[error("invalid nonce or key length…` | Standalone error type for all operations within `contextra-crypto`. | `src/error.rs` |

### Typ-Aliase (1)

| Alias | Definition | Beschreibung |
|---|---|---|
| `Result` | `type Result<T> = std::result::Result<T, CryptoError>` | Result type alias for cryptographic operations in `contextra-crypto`. |

### Konstanten (4)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `DEFAULT` | `Self` | Standard für neue Stores: 64 MiB, 3 Durchläufe, 1 Lane. |
| `ENCODED_LEN` | `usize` | Kodierte Länge der Datei `KDF`. |
| `INSTALL_KEY_FILE` | `&str` | Dateiname im Store-Verzeichnis. |
| `KEYS_FILE` | `&str` | Dateiname im Store-Verzeichnis. |

### Öffentliche Funktionen (20)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn decode(bytes: &[u8]) -> Result<Self>` | Dekodiert und prüft den Inhalt der Datei `KDF`. | `src/crypto.rs` |
| `pub fn decrypt_auto_nonce(&self, ciphertext: &[u8], nonce_bytes: &[u8; 12]) -> Result<Vec<u8>>` | Entschlüsselt mit 12-Byte-Nonce. Jede Fehlerursache ist `IntegrityViolation` (kein Detailtext, CG-06). Decrypts a block of data using a ful… | `src/crypto.rs` |
| `pub fn decrypt_with_nonce_and_aad( &self, nonce_bytes: &[u8; 12], aad: &[u8], ciphertext: &[u8], tag_bytes: &[u8; 16], ) -> Result<Vec<u8>>` | Entschlüsselt `ciphertext` mit explizitem 12-Byte-Nonce, AAD und 16-Byte-Tag (`MFW5`, `SPEC §6.3`). | `src/crypto.rs` |
| `pub fn derive_file_key(&self, file_id: &[u8]) -> Result<Self>` | Derives a sub-key for a specific file or logical stream. This prevents nonce-reuse when multiple files use the same master key. | `src/crypto.rs` |
| `pub fn encode(&self) -> [u8` | Kodiert die Parameter für die Datei `KDF`. | `src/crypto.rs` |
| `pub fn encrypt_auto_nonce(&self, data: &[u8]) -> Result<(Vec<u8>, [u8` | Encrypts a block of data with a deterministically generated 12-byte nonce. Returns the ciphertext and the full 12-byte nonce used. | `src/crypto.rs` |
| `pub fn encrypt_with_nonce_and_aad( &self, nonce_bytes: &[u8; 12], aad: &[u8], plaintext: &[u8], ) -> Result<(Vec<u8>, [u8` | Verschlüsselt `plaintext` mit explizitem 12-Byte-Nonce und AAD (für `MFW5`, `I-13`, `SPEC §6.3`). | `src/crypto.rs` |
| `pub fn hkdf_expand(prk: &[u8], info: &[u8], out: &mut [u8]) -> Result<()>` | HKDF-SHA256 expand helper. | `src/crypto.rs` |
| `pub fn inspect_key_bytes_for_test(&self) -> &[u8` | Provides access to the key bytes ONLY during testing. | `src/crypto.rs` |
| `pub fn ledger_mac(key: &[u8], bytes: &[u8]) -> Result<[u8` | Computes an HMAC-SHA256 authentication tag for erasure ledger entries. | `src/crypto.rs` |
| `pub fn new(passphrase: String) -> Self` | Übernimmt die Passphrase; der übergebene `String` wandert ohne Kopie in den Schutztyp. | `src/crypto.rs` |
| `pub fn open(passphrase: SecretString, hdr: &KeysHeader) -> Result<Self>` | Öffnet den Schlüssel aus Passphrase und Ableitungskopf (Argon2id). Die Passphrase wird nur als [`SecretString`] angenommen; ein bloßer `Str… | `src/crypto.rs` |
| `pub fn try_new(passphrase: &str, salt: &[u8]) -> Result<Self>` | Leitet den Schlüssel per HKDF-SHA256 ab, **ohne** Stretching. Nur für Tests, Benches und Golden-Fixtures (Feature `test-utils`, nie im Rele… | `src/crypto.rs` |
| `pub fn validate(&self) -> Result<()>` | Prüft die Kosten gegen feste Grenzen (8 MiB…1 GiB, t 1…16, p 1…8). | `src/crypto.rs` |
| `pub fn wal_corruption(offset: u64, reason: impl Into<String>) -> Self` | Helper to construct a `WalCorruption` error. | `src/error.rs` |
| `pub fn load_or_create(vfs: &dyn Vfs, dir: &Path) -> Result<Self>` | `dir` muss bereits dauerhaft existieren. Lädt `dir/install.key` oder legt die Datei mit 32 Zufallsbytes (`OsRng`) neu an. Eine vorhandene D… | `src/install.rs` |
| `pub fn marker(&self, text: &str) -> Result<[u8` | Deterministischer 8-Byte-Marker zu `text` (`HMAC-SHA256`, erste 8 Byte). # Errors `Crypto`, falls die MAC-Initialisierung scheitert (bei 32… | `src/install.rs` |
| `pub fn change_passphrase( vfs: &dyn Vfs, dir: &Path, old: &SecretString, new: SecretString, ) -> Result<()>` | Ändert die Passphrase: nur der KEK ist neu, der DEK bleibt (`W-92`). Die Datei wird per `write_atomic` ersetzt; bei Fehler oder Absturz ble… | `src/keys_file.rs` |
| `pub fn create( vfs: &dyn Vfs, dir: &Path, passphrase: &SecretString, params: &KdfParams, ) -> Result<Self>` | Legt `keys.hdr` mit neuem Zufalls-DEK an und liefert den `KeyManager` dazu. `dir` muss bereits dauerhaft existieren (Aufgabe des Aufrufers… | `src/keys_file.rs` |
| `pub fn unlock(vfs: &dyn Vfs, dir: &Path, passphrase: &SecretString) -> Result<Self>` | Entsperrt `keys.hdr` mit der Passphrase. # Errors `UnsupportedStoreVersion` ohne `keys.hdr` (`D-92`); `InvalidInput` mit immer gleicher Mel… | `src/keys_file.rs` |


---

## `contextra-vector`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | In Migration |
| **Zweck** | HNSW- und DiskANN-Vektorindex-Implementierungen. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-simd`, `contextra-sys`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `blake3`, `parking_lot`, `roaring`, `serde`, `thiserror`, `tracing`, `zeroize` |

### Architekturbeschreibung

HNSW-Vektorindex mit SQ8-Quantisierung, ACORN-Filtersuche und Snapshot-Persistenz.  Der Graph liegt im RAM. Snapshots schreibt [`persistence::durable`] atomar (tmp -> fsync -> rename -> fsync(dir)); gelesen werden sie per mmap ([`MmapIndex`]). Der Crate enthält kein `unsafe`: mmap liegt in `contextra-sys`, SIMD in `contextra-simd`.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod error;
pub mod types;
pub mod distance;
pub mod flat;
pub mod hnsw;
pub mod index;
pub mod persistence;
pub mod publish;
pub mod quantize;
pub mod scan;
pub mod acorn;
pub use error::{CorruptKind, FormatError, Result as VectorResult, Section, VectorError};
pub use flat::{FlatIndex, FlatScratch};
pub use hnsw::{HnswConfig, HnswIndex, HNSW_REBUILD_DELETION_RATIO};
pub use index::{ recommended_ef, recommended_ef_with_cert, BuildJob, BuiltGraph, EfCertificate, FrozenVectors, InsertOutcome, PublishOutcome, SearchRequest, SearchScratch, VectorConfig, VectorIndex, VectorReader, VectorStats, VectorWriter, DEFAULT_FLAT_THRESHOLD, DEFAULT_TAIL_LIMIT, DEFAULT_TARGET_RECALL, RECALL_EF_FLOOR, };
pub use persistence::{HnswHeader, HnswHeaderFields, MmapIndex};
pub use quantize::ScalarQuantizer;
pub use roaring::RoaringBitmap;
pub use types::{ layer_rng, ChunkSlot, Clock, DistanceMetric, MetricsSink, Rng, ScoredDocument, SeededRng, };
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["mmap"]` |
| `mmap` | `[]` |

### Schnittstellen — Public Traits (1)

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
    ) -> Result<Vec<(ChunkSlot, f32)>, AcornError>;
}
```

### Öffentliche Datentypen — Structs (46)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `AdaptiveEfPolicy` | `{ /// Initial search depth ef for layer 0. pub min_ef: usize, /// Maximum search depth ef limit. pub max_ef: usize, /// Growth factor for increasing ef in each e… }` | Configuration policy for adaptive ef_search (Ada-ef). | `src/hnsw/adaptive_ef.rs` |
| `AdaptiveEfStateMachine` | `{ policy: AdaptiveEfPolicy, k: usize, current_ef: usize, previous_top_k: Vec<ChunkSlot>, stable_rounds: usize, round_count: usize, is_terminated: bool, converged… }` | Deterministic state machine managing Ada-ef expansion rounds. | `src/hnsw/adaptive_ef.rs` |
| `AdaptiveEfStats` | `{ /// Final ef depth reached at termination. pub final_ef: usize, /// Total expansion rounds executed. pub rounds: usize, /// Whether search terminated due to ca… }` | Execution statistics for an adaptive search run. | `src/hnsw/adaptive_ef.rs` |
| `BacklinkTable` | `{ pub map: BTreeMap<BacklinkKey, Vec<u32>>, }` | Deterministic backlink connection table using `BTreeMap`. | `src/hnsw/arena.rs` |
| `BatchContext` | `{ pub running_max_layer: usize, pub has_entry_point: bool, pub has_ram_entry_point: bool, pub backlink_map: BacklinkTable, }` | Batch tracking context for running state across multi-operation transaction commits. | `src/hnsw/batch.rs` |
| `BuildJob` | `{ flat: FlatIndex, upto: u32, retired: RoaringBitmap, metric: DistanceMetric, seed: u64, generation: u64, rewrite_seq: u64, }` | Reiner CPU-Job für den HNSW-Aufbau über `[0, upto)` (`PLAN` §5.3). Hält einen Snapshot der Eingabe (geteilte Flat-Seiten), kein I/O, keine Wanduhr. E… | `src/index.rs` |
| `BuiltGraph` | `{ hnsw: HnswIndex, graph_len: usize, upto: u32, retired: RoaringBitmap, generation: u64, rewrite_seq: u64, }` | Fertiger Graph aus [`BuildJob::run`]; wird über [`VectorWriter::publish_build`] aktiv. | `src/index.rs` |
| `Candidate` | `{ pub index: usize, pub distance: f32, }` | Search candidate. | `src/hnsw/types.rs` |
| `CosineSimilarityPartsU8` | `{ /// Accumulated dot product $\sum a_i b_i$. pub dot: u32, /// Accumulated squared L2 norm $\sum a_i^2$. pub norm_a_sq: u32, /// Accumulated squared L2 norm $\s… }` | Raw integer sum components for u8 cosine similarity calculation. | `src/distance.rs` |
| `EfCertificate` | `{ /// Kalibriertes `ef_search` für `k = 10` auf dem ungefilterten Präfix. pub ef: usize, /// Ziel-Recall@10, gegen den kalibriert wurde (Standard `0.98`). pub ta… }` | Zertifikat über das selbstkalibrierte `ef_search` eines veröffentlichten Graphen (`VEC-WP-60`/`61`). Wird nach `publish_build` gegen den exakten Flat… | `src/index.rs` |
| `FlatIndex` | `{ dimension: usize, metric: DistanceMetric, pages: Vec<Option<Arc<Page>>>, len: usize, /// Eins hinter dem höchsten belegten Slot (`0` bei leerem Index). next_sl… }` | Exakter Flat-Index über SQ8-Codes mit `f32`-Rescoring (SPEC §8.3). Adressiert direkt über den Slot (Seite = `slot / PAGE_SLOTS`), ohne Positionstabel… | `src/flat.rs` |
| `FlatScratch` | `{ query: Query, heap: BinaryHeap<HeapCandidate>, }` | Wiederverwendbarer Arbeitsspeicher für [`FlatIndex::search_into`] (Anfrage-Codes, Heap). | `src/flat.rs` |
| `FrozenVectors` | `{ /// Distanzmetrik der Collection. pub metric: DistanceMetric, /// Vektordimension (`0`, falls leer). pub dimension: usize, /// Belegte Slots ohne `skip` und oh… }` | Eingefrorene Sicht auf den Rohvektor-Bestand für den verschmolzenen `CSG2`-Flush (`E-3`, `D-99`). Hält nur geteilte `FlatIndex`-Seiten und eine Präse… | `src/index.rs` |
| `HnswArena` | `{ pub arena: RwLock<Vec<u32>>, pub offsets: RwLock<Vec<usize>>, pub capacities: RwLock<Vec<usize>>, pub count_offsets: RwLock<Vec<usize>>, pub counts: RwLock<Vec… }` | Contiguous 64-byte aligned arena allocator for HNSW node connections. Slots are append-only; they are reclaimed only by a full index rebuild (INV-HNS… | `src/hnsw/arena.rs` |
| `HnswColdCore` | `{ pub config: HnswConfig, pub validation_error: Option<String>, pub quantizer: RwLock<Option<crate::quantize::ScalarQuantizer>>, #[cfg(test)] pub sq8_bias: RwLoc… }` | — | `src/hnsw/types.rs` |
| `HnswConfig` | `{ /// Vector dimensionality. pub dimension: usize, /// Maximum number of elements. pub max_elements: usize, /// Number of connections per element (M parameter).… }` | — | `src/hnsw/config.rs` |
| `HnswConfigBuilder` | `{ config: HnswConfig, }` | Builder for HnswConfig with resource limit enforcements to prevent OOM. | `src/hnsw/config.rs` |
| `HnswHeader` | `{ magic: u32, version: u16, dimension: u32, m: u32, metric: u8, quantized: u8, q_min: f32, // Legacy v1 field q_max: f32, // Legacy v1 field node_count: u64, ent… }` | The header of an HNSW persistent file. | `src/persistence/header.rs` |
| `HnswHeaderFields` | `{ pub dimension: u32, pub m: u32, pub metric: u8, pub quantized: u8, pub q_min: f32, pub q_max: f32, pub node_count: u64, pub entry_point: i64, pub nodes_offset:… }` | Inhaltsfelder eines [`HnswHeader`] ohne Magic, Version und ChunkSlot-Breite. Ersetzt die früheren Positions-Konstruktoren mit bis zu 15 Parametern (V… | `src/persistence/header.rs` |
| `HnswHotCore` | `{ pub nodes: RwLock<Vec<HnswNode>>, pub doc_to_node: RwLock<super::slot_table::SlotTable>, pub entry_point: AtomicU32, pub ram_entry_point: AtomicU32, pub max_la… }` | WP-V4 RCU-Entwurf & Stopp-Punkt (D-15 / INV-VEC-ZEROIZE-1): - Ziel war `nodes: RwLock<Arc<CoreSnapshot>>` (RCU ohne `arc-swap`). - Konfliktstelle: `H… | `src/hnsw/types.rs` |
| `HnswIndex` | `{ pub(crate) inner: std::sync::Arc<HnswIndexCore>, }` | HNSW (Hierarchical Navigable Small World) vector index. | `src/hnsw/types.rs` |
| `HnswIndexCore` | `{ pub hot: HnswHotCore, pub cold: HnswColdCore, }` | The core implementation of the HNSW index. | `src/hnsw/types.rs` |
| `HnswNode` | `{ pub(crate) doc_id: ChunkSlot, pub(crate) vector: VectorData, #[cfg(test)] pub(crate) max_layer: usize, pub(crate) committed_tx: u64, }` | A node in the HNSW graph. | `src/hnsw/types.rs` |
| `MmapIndex` | `{ mmap: std::sync::Arc<MappedBytes>, header: HnswHeader, }` | A reader for memory-mapped HNSW indices. Felder sind privat (Kapselung, WP-4). Vertrag: Eine Datei ist nach dem Commit immutable; Writer ersetzen sie… | `src/persistence/mmap.rs` |
| `MonotonicCounterClock` | `{ nanos: AtomicU64, }` | Deterministic monotonic counter clock for HNSW vector index. Implements [`Clock`] without any reference to system wall-clock or non-deterministic OS… | `src/hnsw/clock.rs` |
| `NaiveReferenceIndex` | `{ vectors: Vec<(ChunkSlot, Vec<f32>)>, metric: DistanceMetric, }` | Naive reference index performing brute-force search over all stored points. **NICHT für Produktion — O(n) Referenzimplementierung** Serves exclusivel… | `src/acorn/naive_reference.rs` |
| `NeighborBacklink` | `{ pub neighbor_ram_idx: usize, pub layer: usize, pub updated_connections: Vec<u32>, }` | Back-link connection update for a neighbor node at a specific layer. | `src/hnsw/batch.rs` |
| `NodeRecord` | `{ pub doc_id: u64, pub max_layer: u8, pub vector_offset: u64, pub connections_offset: u64, }` | Represents a node's metadata in the flat file. | `src/persistence/node.rs` |
| `PreparedInsert` | `{ pub doc_id: ChunkSlot, pub vector_data: VectorData, pub new_layer: usize, pub new_idx: usize, pub final_connections: Vec<Vec<u32>>, pub neighbor_backlinks: Vec… }` | — | `src/hnsw/batch.rs` |
| `PublishCell` | `{ current: Arc<RwLock<Arc<T>>>, }` | Teilbare Zelle mit dem jeweils veröffentlichten Snapshot. | `src/publish.rs` |
| `RebuildGuard` | `(tuple/unit)` | — | `src/hnsw/types.rs` |
| `ScalarQuantizer` | `{ pub(crate) mins: Vec<f32>, pub(crate) maxes: Vec<f32>, pub(crate) scales: Vec<f32>, pub(crate) inv_scales: Vec<f32>, pub(crate) dimension: usize, #[serde(skip,… }` | An 8-bit Scalar Quantizer (SQ8) with per-dimension scaling. Quantization reduces the memory footprint of vector storage by 4x. Per-dimension scaling… | `src/quantize/mod.rs` |
| `ScanReport` | `{ /// Verwendete Messart. pub measurement: ScanMeasurement, /// Anzahl geprüfter Bytes. pub bytes_scanned: usize, /// Anzahl gefundener Marker-Treffer. pub hits:… }` | Ergebnis eines [`VectorScanner`]-Laufs. | `src/scan.rs` |
| `ScoredDocument` | `{ /// Dokument-ID des Treffers. pub doc_id: ChunkSlot, /// Ähnlichkeitswert (Score, höher ist ähnlicher). pub score: f32, /// Distanzwert (niedriger ist näher).… }` | Suchergebnis mit Dokument-ID und Relevanz-Score / Distanz. | `src/types.rs` |
| `SearchRequest` | `{ /// Suchvektor in `f32`. pub query: &'a [f32], /// Maximale Anzahl zurückgegebener Treffer. pub k: usize, /// Sichtbare Slots aus `QueryScope` (`I-VEC-1`: Tref… }` | Suchanfrage für [`VectorIndex::search`] (abgestimmt mit `contextra-engine`). | `src/index.rs` |
| `SearchScratch` | `{ flat: crate::flat::FlatScratch, hnsw: crate::hnsw::HnswScratch, tail_hits: Vec<(ChunkSlot, f32)>, }` | Wiederverwendbarer Arbeitsspeicher für [`VectorReader::search_into`] (`VEC-WP-23`). Hält Scratch-Puffer für Flat-Scan, HNSW/ACORN-Traversierung und T… | `src/index.rs` |
| `SegmentHeader` | `{ pub version: u32, pub dimension: u32, pub metric: DistanceMetric, pub vector_count: u64, pub payload_blake3: [u8; 32], }` | Geparster Header einer Vektor-Segmentdatei (zero-panic, fuzzbar). | `src/index.rs` |
| `SlotTable` | `{ entries: Vec<Option<usize>>, len: usize, }` | Dichte Tabelle `slot → node_idx`. | `src/hnsw/slot_table.rs` |
| `Sq8Bias` | `{ /// Mean quantization error across distance computations. pub mean_bias: f32, /// Variance of quantization error across distance computations. pub variance_bia… }` | Measured quantization bias and variance statistics for SQ8 distance calculations. | `src/hnsw/sq8_bias.rs` |
| `VectorConfig` | `{ /// Distanzmetrik. pub metric: DistanceMetric, /// Bis zu dieser Anzahl Vektoren sucht der Index nur exakt (Flat-Scan). pub flat_threshold: usize, /// Größte T… }` | Konfiguration je Collection; die Engine setzt sie (`PLAN` §10, `E-5`). | `src/index.rs` |
| `VectorIndex` | `{ writer: VectorWriter, }` | Einfache Fassade für Tests, Beispiele und Benchmarks: ein Schreiber, der nach jeder Änderung selbst sucht (`PLAN` §5.2). Nebenläufige Leser nutzen [`… | `src/index.rs` |
| `VectorIndexStats` | `{ /// Anzahl aktiver (nicht gelöschter) Vektoren. pub num_vectors: usize, /// Geschätzter Speicherbedarf in Bytes. pub memory_usage_bytes: usize, /// Anzahl der… }` | Laufzeitstatistik eines Vektorindex (lokale Form, Abbildung auf den Port in `compat`). | `src/types.rs` |
| `VectorReader` | `{ published: PublishCell<View>, }` | Lesender Zugriff auf den zuletzt veröffentlichten Stand (`PLAN` §5.2). Klonbar, `Send + Sync`; jede Suche arbeitet auf genau einem Snapshot (`I-VEC-6… | `src/index.rs` |
| `VectorScanner` | `(tuple/unit)` | Scanner zum Nachweis, dass nach `compact_into`/`erase` keine Marker-Bytes verbleiben. | `src/scan.rs` |
| `VectorStats` | `{ /// Gespeicherte Vektoren. pub len: usize, /// Präfixgrenze: Slots `< covered` liegen im HNSW, alle anderen im Flat-Tail. pub covered: u32, /// Vektoren mit Sl… }` | Kennzahlen eines Standes. | `src/index.rs` |
| `VectorWriter` | `{ work: View, published: PublishCell<View>, config: VectorConfig, /// Zurückgezogene Slots (Retire); ein neuer Aufbau lässt sie aus. retired: RoaringBitmap, ///… }` | Einziger Schreiber eines Vektorindex (`PLAN` §5.2). Änderungen landen im Arbeitsstand und werden erst mit [`Self::publish`] für alle [`VectorReader`]… | `src/index.rs` |

### Öffentliche Datentypen — Enums (12)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `AcornError` | `/// Dimension mismatch between query and vector database points. DimensionMismatch { /// Expected dimension. expected: usize, /// Provided query dimension. got: usize, }, /// Invalid search parameter…` | Errors occurring during ACORN search or graph traversal operations. | `src/acorn/mod.rs` |
| `CorruptKind` | `#[error("truncated")] Truncated, #[error("checksum mismatch")] Checksum, #[error("offset or length out of bounds")] OutOfBounds, #[error("bad neighbor")] BadNeighbor,` | Art einer nachgewiesenen Persistenzkorruption. | `src/error.rs` |
| `DistanceMetric` | `/// Kosinus-Distanz ($1 - \text{sim}$). #[default] Cosine, /// Euklidische Distanz ($L_2$). Euclidean, /// Skalarprodukt (Dot-Produkt, invertiert für Minimierung). DotProduct,` | — | `src/types.rs` |
| `FormatError` | `#[error("unsupported format version")] UnsupportedVersion, #[error("unsupported required flags")] UnsupportedFlags, #[error("doc id width mismatch")] DocIdWidth, #[error("bad magic")] BadMagic, /// D…` | Persistenzabschnitt, in dem eine Korruption festgestellt wurde. | `src/error.rs` |
| `InsertOutcome` | `/// Der Vektor ist im Arbeitsstand gespeichert. Inserted, /// Nichts gespeichert: der Tail hat `tail_limit` erreicht. Der Aufrufer muss erst /// einen HNSW-Aufbau veröffentlichen lassen und dann erne…` | Ergebnis von [`VectorWriter::insert`]. | `src/index.rs` |
| `OpenMode` | `/// O(1): Header, Trailer-Magic, gespeicherte Länge und Abschnittsgrenzen. Kein Volltext-Hash; /// eine Bitkippung in den Nutzdaten fällt erst bei [`MmapIndex::verify_integrity`] auf. Fast, /// Wie `…` | Prüftiefe beim Öffnen einer Indexdatei (WP-V02 Schritt 3, V-14). | `src/persistence/mmap.rs` |
| `PublishOutcome` | `/// Der neue Graph ist aktiv und für alle Leser veröffentlicht. Published, /// Der Graph passt nicht mehr zum Schreiber (anderer Aufbau veröffentlicht oder ein /// Slot der Eingabe überschrieben); ni…` | Ergebnis von [`VectorWriter::publish_build`]. | `src/index.rs` |
| `RebuildStatus` | `/// Kein Rebuild läuft oder geplant. Idle, /// Rebuild läuft gerade im Hintergrund. Running,` | — | `src/hnsw/types.rs` |
| `ScanMeasurement` | `/// Vollständiger Scan aller Bytes bzw. Slots. Complete, /// Stichproben-Scan. Sample, /// Deklariert, ohne vollständige Byteprüfung. Declared, /// Nicht gemessen. NotMeasured,` | Messart eines [`VectorScanner`]-Laufs (`D-102`). | `src/scan.rs` |
| `Section` | `#[error("header")] Header, #[error("nodes")] Nodes, #[error("vectors")] Vectors, #[error("connections")] Connections, #[error("calibration")] Calibration, #[error("trailer")] Trailer,` | Persistenzabschnitt einer korrupten Datei. | `src/error.rs` |
| `VectorData` | `/// Standard 32-bit floating point vectors. F32(Vec<f32>), /// 8-bit quantized vectors (SQ8). U8(Vec<u8>),` | — | `src/hnsw/types.rs` |
| `VectorError` | `/// Explizite Format- oder Versionsabweichung. #[error("format: {0}")] Format(FormatError), /// Geprüfte Datei ist korrupt. #[error("corrupt: {section} @{offset}: {kind}")] Corrupt { section: Section…` | Fehlerzustände von `contextra-vector`. | `src/error.rs` |

### Typ-Aliase (3)

| Alias | Definition | Beschreibung |
|---|---|---|
| `BacklinkKey` | `type BacklinkKey= (usize, usize)` | Composite key (neighbor_ram_idx, layer) for backlink lookups. |
| `FixedHashSet` | `type FixedHashSet<T> = AHashSet<T, RandomState>` | A deterministic `HashSet` using constant seeds. |
| `Result` | `type Result<T> = std::result::Result<T, VectorError>` | Standard-Ergebnistyp von `contextra-vector`. |

### Konstanten (30)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `ARENA_ALIGNMENT_BYTES` | `usize` | Slot alignment in bytes (64-byte alignment = 16 u32 elements for SIMD cache-line compatibility). |
| `ARENA_ALIGNMENT_U32` | `usize` | Alignment in u32 elements (64 bytes / 4 bytes = 16 u32 elements). |
| `DEFAULT_FLAT_THRESHOLD` | `usize` | Standard-Umschaltgrenze zwischen reinem Flat-Scan und HNSW+Tail (SPEC §8.3, `E-V1`). |
| `DEFAULT_LAYER_SEED` | `u64` | Default-Seed für die deterministische HNSW-Ebenenzuweisung (wie in hnswlib üblich). |
| `DEFAULT_P_HIGH` | `f32` | Default high percentile for quantization scaling (99.5%). |
| `DEFAULT_P_LOW` | `f32` | Default low percentile for quantization scaling (0.5%). |
| `DEFAULT_TAIL_LIMIT` | `usize` | Standardgrenze für den Flat-Tail oberhalb von `flat_threshold` (`D-70`, `E-5`). |
| `DEFAULT_TARGET_RECALL` | `f32` | Standard-Zielrecall für die Selbstkalibrierung von `ef` (`E-7`, `VEC-WP-61`). |
| `HNSW_MAGIC` | `u32` | Magic number for HNSW files (0x484E5357 = "HNSW"). |
| `HNSW_REBUILD_DELETION_RATIO` | `f64` | Standard-Löschanteil (0.20 = 20 % gelöschte Knoten), ab dem ein Rebuild getriggert wird (SPEC §8.3). |
| `HNSW_V3_COMMIT_MAGIC` | `u64` | Commit marker appended to v3 snapshots. |
| `HNSW_V3_TRAILER_SIZE` | `usize` | Trailersize: commit_magic (8) + file_len (8) + blake3_full (32). |
| `HNSW_VERSION` | `u16` | Current file format version. |
| `HNSW_VERSION_V1` | `u16` | — |
| `HNSW_VERSION_V2` | `u16` | — |
| `HNSW_VERSION_V3` | `u16` | — |
| `HNSW_VERSION_V4` | `u16` | — |
| `MAX_SEARCH_K` | `usize` | Maximal zulässiges `k` für Nachbarschaftssuchen. |
| `MAX_SLOT_GAP` | `u32` | Größter erlaubter Abstand eines neuen Slots hinter dem bisher höchsten Slot. Schützt vor unbegrenzter Allokation durch einen fehlerhaften Slot (gleic… |
| `MAX_SLOT_GAP` | `usize` | Größte erlaubte Lücke zwischen aktueller Tabellenlänge und neuem Slot. Schützt vor unbegrenztem Wachstum bei einem fehlerhaften, weit entfernten Slot… |
| `PAGE_SLOTS` | `usize` | Slots je Seite. Eine Seite ist die Einheit für Copy-on-Write: ein Snapshot teilt alle Seiten, der Schreiber kopiert höchstens die Seite, die ein Lese… |
| `RECALL_EF_FLOOR` | `usize` | Untergrenze für `ef_search` bei Kandidatensuchen, deren Treffer danach fusioniert werden. Gemessen (`evidence/2026-12-12-hnsw-recall/`): bei 128 d, Z… |
| `SEGMENT_HEADER_SIZE` | `usize` | Feste Header-Größe in Bytes (4 Magic + 4 Version + 4 Dim + 1 Metric + 3 Reserved + 8 Count + 32 BLAKE3 = 56). |
| `SEGMENT_MAGIC` | `[u8` | Magic-Bytes für Vektor-Segmentdateien (`VSEG`). |
| `SEGMENT_VERSION` | `u32` | Aktuelle Segment-Formatversion. |
| `SENTINEL_NO_ENTRY_POINT` | `u32` | Sentinel-Wert für ungültigen / nicht gesetzten Entry-Point in HNSW. |
| `SIZE` | `usize` | — |
| `SIZE` | `usize` | — |
| `SQ8_MAX_ERROR_FACTOR_PER_DIM` | `f32` | Theoretical maximum quantization error bound factor per dimension: $1 / (2 \cdot 255) = 1 / 510$. |
| `TOMBSTONE_BIT` | `u64` | Bitmaske für Tombstone-Markierung in Sequenznummern. |

### Öffentliche Funktionen (118)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn compute_gamma_edge_budget(base_degree: usize, predicate_selectivity: f32) -> usize` | Computes the augmented edge budget factor $\gamma$ for graph expansion in ACORN search. Based on Patel et al. 2024 (ACORN: Performant and P… | `src/acorn/gamma_augmentation.rs` |
| `pub fn from_vectors(vectors: Vec<(ChunkSlot, Vec<f32>)>) -> Self` | Creates a `NaiveReferenceIndex` pre-populated with vectors using Euclidean distance. | `src/acorn/naive_reference.rs` |
| `pub fn insert(&mut self, id: ChunkSlot, vector: Vec<f32>)` | Inserts a document vector into the index. | `src/acorn/naive_reference.rs` |
| `pub fn new(metric: DistanceMetric) -> Self` | Creates a new empty `NaiveReferenceIndex` with the specified distance metric. | `src/acorn/naive_reference.rs` |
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
| `pub fn validate_vector(vec: &[f32]) -> Result<()>` | Prüft an der Einfügegrenze, dass ein Vektor kein NaN und kein ±Inf enthält (INV-SIMD-FINITE-1). Die Distanz-Kernels in `contextra-simd` set… | `src/distance.rs` |
| `pub fn is_recoverable_by_rebuild(&self) -> bool` | Ob der Fehler einen Neuaufbau oder einen Fallback erlaubt. | `src/error.rs` |
| `pub fn dimension(&self) -> usize` | Dimension der gespeicherten Vektoren. | `src/flat.rs` |
| `pub fn get_raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]>` | Liefert den gespeicherten `f32`-Rohvektor für `slot`, falls vorhanden. | `src/flat.rs` |
| `pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()>` | Fügt einen Vektor für `slot` ein (oder überschreibt ihn bei erneutem Aufruf). Prüft Dimension, NaN/Inf und den Slot-Abstand ([`MAX_SLOT_GAP… | `src/flat.rs` |
| `pub fn is_empty(&self) -> bool` | `true`, wenn der Index leer ist. | `src/flat.rs` |
| `pub fn len(&self) -> usize` | Anzahl gespeicherter Vektoren. | `src/flat.rs` |
| `pub fn metric(&self) -> DistanceMetric` | Distanzmetrik dieses Index. | `src/flat.rs` |
| `pub fn new(dimension: usize, metric: DistanceMetric) -> Result<Self>` | Erzeugt einen leeren `FlatIndex`. | `src/flat.rs` |
| `pub fn next_slot(&self) -> u32` | Eins hinter dem höchsten belegten Slot (`0` bei leerem Index). | `src/flat.rs` |
| `pub fn search( &self, query: &[f32], k: usize, allowed: &RoaringBitmap, ) -> Result<Vec<(ChunkSlot, f32)>>` | Exakte Suche über alle erlaubten Slots in `allowed` (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`). 1. Grobscan über SQ8-Codes für alle `slot ∈ allowed`… | `src/flat.rs` |
| `pub fn search_into( &self, query: &[f32], k: usize, allowed: &RoaringBitmap, scratch: &mut FlatScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>` | Wie [`Self::search`], schreibt aber nach `out` und nutzt `scratch` wieder. Mit wiederverwendetem `scratch` und `out` allokiert die Suche im… | `src/flat.rs` |
| `pub fn slots_from(&self, start: u32) -> impl Iterator<Item = u32> + '_` | Belegte Slots ab `start` in aufsteigender Reihenfolge. | `src/flat.rs` |
| `pub fn new(core: &HnswIndexCore) -> Self` | — | `src/hnsw/batch.rs` |
| `pub fn calibrate( batch: &[&[f32]], quantizer: &crate::quantize::ScalarQuantizer, metric: crate::types::DistanceMetric, ) -> Self` | Calibrates quantization error statistics across a representative batch of vectors. | `src/hnsw/sq8_bias.rs` |
| `pub fn new(mean_bias: f32, variance_bias: f32, sample_count: u64) -> Self` | Creates a new `Sq8Bias` instance with calibrated parameters. | `src/hnsw/sq8_bias.rs` |
| `pub fn try_new(config: HnswConfig) -> Result<Self>` | Creates a new HNSW index, validating configuration upfront. Uses an internal, non-cryptographic, reproducible default RNG seeded with `DEFA… | `src/hnsw/types.rs` |
| `pub fn build_hnsw_upto(&mut self, upto: u32) -> Result<()>` | Baut den Graphen im Aufruf über `[0, upto)` und veröffentlicht ihn. | `src/index.rs` |
| `pub fn build_job(&self, upto: u32) -> Option<BuildJob>` | Aufbau über `[0, upto)` unabhängig von den Schwellen (Tests, Fassade, erzwungener Aufbau). `None`, wenn keine Daten vorliegen. | `src/index.rs` |
| `pub fn calibrate_ef(&mut self, sample_count: usize, seed: u64) -> Result<EfCertificate>` | Kalibriert `ef_search` gegen den exakten Flat-Scan auf bis zu `sample_count.min(200)` deterministischen Stichproben (`VEC-WP-61`, Ziel-Reca… | `src/index.rs` |
| `pub fn compact_into(&self, old_to_new: &[u32], keep: &RoaringBitmap) -> Result<VectorWriter>` | Erzeugt einen kompaktierten [`VectorWriter`] der nächsten Generation (`SPEC §5.4`, `VEC-WP-32`). Übernimmt nur Slots in `keep` (ohne zurück… | `src/index.rs` |
| `pub fn config(&self) -> VectorConfig` | Konfiguration dieses Schreibers. | `src/index.rs` |
| `pub fn delete(&mut self, slot: ChunkSlot) -> Result<()>` | Zieht `slot` zurück, ohne den Graphen neu zu bauen (`I-VEC-4`). Den Neuaufbau ab 20 % gelöschter Knoten plant der Aufrufer über [`VectorWri… | `src/index.rs` |
| `pub fn ef_certificate(&self) -> Option<EfCertificate>` | Liefert das aktuelle `ef`-Zertifikat des veröffentlichten Snapshots, falls kalibriert. | `src/index.rs` |
| `pub fn flat_threshold(&self) -> usize` | Aktuelle Umschaltgrenze `flat_threshold`. | `src/index.rs` |
| `pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf>` | Persistiert das Vektorsegment atomar über `contextra-sys` (kein eigenes `sync_all`). EIO/ENOSPC-Fehler aus `contextra-sys` werden unverände… | `src/index.rs` |
| `pub fn flush_segment(&self, dir: &Path, segment_id: u64) -> Result<PathBuf>` | Persistiert das Vektorsegment, siehe [`VectorWriter::flush_segment`]. Übergang: ohne Aufrufer außerhalb des Crates, Entfernung bzw. Ersatz… | `src/index.rs` |
| `pub fn freeze(&self, skip: &RoaringBitmap) -> FrozenVectors` | Friert den aktuellen Bestand für den verschmolzenen `CSG2`-Flush ein (`E-3`, `D-99`). Slots in `skip` (G1-gesperrt) und zurückgezogene Slot… | `src/index.rs` |
| `pub fn from_frozen<'a>( config: VectorConfig, entries: impl IntoIterator<Item = (ChunkSlot, &'a [f32])>, ) -> Result<Self>` | Stellt einen [`VectorWriter`] aus `CSG2`-dekodierten `(ChunkSlot, &[f32])`-Paaren ohne HNSW-Neuaufbau wieder her (Kaltstart ohne Modell, `E… | `src/index.rs` |
| `pub fn hnsw_covered(&self) -> usize` | Anzahl der im Arbeitsstand vom HNSW-Präfix abgedeckten Vektoren (inklusive Retires). | `src/index.rs` |
| `pub fn hnsw_covered(&self) -> usize` | Anzahl der bereits vom HNSW-Präfix abgedeckten Vektoren. | `src/index.rs` |
| `pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<InsertOutcome>` | Fügt einen Vektor in den Flat-Tail ein. Wartet niemals auf HNSW. - Slots unterhalb von `covered` sind unveränderlich (`InvalidInput`, kein… | `src/index.rs` |
| `pub fn insert(&mut self, slot: ChunkSlot, vector: &[f32]) -> Result<()>` | Siehe [`VectorWriter::insert`]. | `src/index.rs` |
| `pub fn is_empty(&self) -> bool` | `true`, wenn keine Vektoren eingefroren sind. | `src/index.rs` |
| `pub fn is_empty(&self) -> bool` | `true`, wenn der veröffentlichte Snapshot leer ist. | `src/index.rs` |
| `pub fn is_empty(&self) -> bool` | `true`, wenn der Arbeitsstand leer ist. | `src/index.rs` |
| `pub fn is_empty(&self) -> bool` | `true`, wenn noch kein Vektor eingefügt wurde. | `src/index.rs` |
| `pub fn iter(&self) -> impl Iterator<Item = (ChunkSlot, &[f32])> + '_` | Streamt alle eingefrorenen `(ChunkSlot, &[f32])`-Paare in aufsteigender Slot-Reihenfolge. | `src/index.rs` |
| `pub fn len(&self) -> usize` | Anzahl eingefrorener Vektoren. | `src/index.rs` |
| `pub fn len(&self) -> usize` | Anzahl der Vektoren im veröffentlichten Snapshot. | `src/index.rs` |
| `pub fn len(&self) -> usize` | Anzahl der Vektoren im Arbeitsstand. | `src/index.rs` |
| `pub fn len(&self) -> usize` | Gesamtanzahl gespeicherter Vektoren. | `src/index.rs` |
| `pub fn new(metric: DistanceMetric) -> Self` | Konfiguration mit den Standardgrenzen [`DEFAULT_FLAT_THRESHOLD`] und [`DEFAULT_TAIL_LIMIT`]. | `src/index.rs` |
| `pub fn new(query: &'a [f32], k: usize, allowed: &'a RoaringBitmap) -> Self` | Erzeugt eine neue Suchanfrage ohne explizites `ef`. | `src/index.rs` |
| `pub fn new(config: VectorConfig) -> Self` | Erzeugt einen leeren Schreiber. | `src/index.rs` |
| `pub fn new(metric: DistanceMetric, flat_threshold: usize) -> Self` | Erzeugt einen neuen `VectorIndex` mit gegebener Metrik und Umschaltgrenze. | `src/index.rs` |
| `pub fn open_segment( dir: &Path, segment_id: u64, flat_threshold: usize, tail_limit: usize, ) -> Result<Self>` | Öffnet ein zuvor per [`Self::flush_segment`] geschriebenes Segment ohne HNSW-Neuaufbau. Die Metrik stammt aus dem Segment-Header. Alle Vekt… | `src/index.rs` |
| `pub fn open_segment(dir: &Path, segment_id: u64, flat_threshold: usize) -> Result<Self>` | Öffnet ein Segment ohne HNSW-Neuaufbau, siehe [`VectorWriter::open_segment`]. Übergang: ohne Aufrufer außerhalb des Crates, Entfernung bzw.… | `src/index.rs` |
| `pub fn parse_segment_header(bytes: &[u8]) -> Result<SegmentHeader>` | Parst einen [`SegmentHeader`] aus fremden Bytes ohne Panics (SPEC §8.3). | `src/index.rs` |
| `pub fn plan_build(&self) -> Option<BuildJob>` | Plant einen Aufbau über alle Slots, wenn der Tail die halbe Grenze erreicht hat (oberhalb `flat_threshold`) oder der Graph 20 % gelöschte K… | `src/index.rs` |
| `pub fn publish(&self)` | Veröffentlicht den Arbeitsstand atomar für alle Leser (`I-VEC-6`). | `src/index.rs` |
| `pub fn publish_build(&mut self, built: BuiltGraph) -> Result<PublishOutcome>` | Übernimmt einen fertigen Graphen und veröffentlicht ihn atomar (`I-VEC-6`). Slots ab `upto`, die während des Aufbaus dazukamen, bleiben im… | `src/index.rs` |
| `pub fn raw_vector(&self, slot: ChunkSlot) -> Option<&[f32]>` | Gespeicherter `f32`-Rohvektor von `slot` im Arbeitsstand (zum Umschlüsseln und Einfrieren). | `src/index.rs` |
| `pub fn reader(&self) -> VectorReader` | Neuer Leser auf den veröffentlichten Stand dieses Schreibers. | `src/index.rs` |
| `pub fn recommended_ef(k: usize) -> usize` | Empfohlenes `ef_search` für `k` Kandidaten: `max(4·k, RECALL_EF_FLOOR)`. | `src/index.rs` |
| `pub fn recommended_ef_with_cert(k: usize, cert: Option<EfCertificate>) -> usize` | Empfohlenes `ef_search` unter Berücksichtigung eines optionalen [`EfCertificate`] (`VEC-WP-60`). Ohne Zertifikat gilt `max(4·k, RECALL_EF_F… | `src/index.rs` |
| `pub fn retire(&mut self, slot: ChunkSlot) -> Result<()>` | Zieht `slot` zurück (Retire): reine Buchführung, Sichtbarkeit regelt `allowed`. Der Graph bleibt unverändert, weil er mit veröffentlichten… | `src/index.rs` |
| `pub fn run(self, cancel: &AtomicBool) -> Result<BuiltGraph>` | Baut den Graphen aus den Roh-`f32` aller nicht zurückgezogenen Slots `< upto`. Prüft `cancel` alle [`CANCEL_CHECK_INTERVAL`] Vektoren; ein… | `src/index.rs` |
| `pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>>` | Sucht im aktuell veröffentlichten Snapshot (`I-VEC-1`…`I-VEC-3`, `I-VEC-6`). | `src/index.rs` |
| `pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>>` | Sucht im Arbeitsstand (inklusive unveröffentlichter Änderungen). | `src/index.rs` |
| `pub fn search(&self, req: &SearchRequest<'_>) -> Result<Vec<(ChunkSlot, f32)>>` | Rein lesende Suche im aktuellen Stand (`I-VEC-1`, `I-VEC-2`, `I-VEC-3`). | `src/index.rs` |
| `pub fn search_into( &self, req: &SearchRequest<'_>, scratch: &mut SearchScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>` | Wie [`Self::search`], schreibt nach `out` und nutzt `scratch` wieder (0 Allokationen im eingeschwungenen Zustand, `VEC-WP-23`). | `src/index.rs` |
| `pub fn search_into( &self, req: &SearchRequest<'_>, scratch: &mut SearchScratch, out: &mut Vec<(ChunkSlot, f32)>, ) -> Result<()>` | Wie [`Self::search`], schreibt nach `out` und nutzt `scratch` wieder (`VEC-WP-23`). | `src/index.rs` |
| `pub fn slots(&self) -> impl Iterator<Item = u32> + '_` | Belegte Slots des Arbeitsstandes in aufsteigender Reihenfolge. | `src/index.rs` |
| `pub fn stats(&self) -> VectorStats` | Kennzahlen des veröffentlichten Snapshots. | `src/index.rs` |
| `pub fn stats(&self) -> VectorStats` | Kennzahlen des Arbeitsstandes. | `src/index.rs` |
| `pub fn stats(&self) -> VectorStats` | Kennzahlen des Arbeitsstands (siehe [`VectorWriter::stats`]). | `src/index.rs` |
| `pub fn upto(&self) -> u32` | Obere Grenze (exklusiv) der Eingabe. | `src/index.rs` |
| `pub fn with_default_threshold(metric: DistanceMetric) -> Self` | Erzeugt einen `VectorIndex` mit der Standard-Umschaltgrenze [`DEFAULT_FLAT_THRESHOLD`]. | `src/index.rs` |
| `pub fn with_ef(mut self, ef: usize) -> Self` | Setzt ein explizites `ef_search` für den HNSW-Beschleuniger; effektiv gilt `max(ef, 2·k)`. | `src/index.rs` |
| `pub fn node_count(&self) -> u64` | — | `src/persistence/header.rs` |
| `pub fn sq8_bias_mean(&self) -> f32` | — | `src/persistence/header.rs` |
| `pub fn sq8_bias_variance(&self) -> f32` | — | `src/persistence/header.rs` |
| `pub fn to_bytes(self) -> [u8` | — | `src/persistence/header.rs` |
| `pub fn try_from_bytes(bytes: &[u8]) -> Result<Self>` | — | `src/persistence/header.rs` |
| `pub fn v2(f: HnswHeaderFields) -> Self` | Baut einen v2-Header aus den Feldern. | `src/persistence/header.rs` |
| `pub fn v3(f: HnswHeaderFields) -> Self` | Baut einen v3-Header aus den Feldern. | `src/persistence/header.rs` |
| `pub fn v4(f: HnswHeaderFields) -> Self` | Baut einen v4-Header aus den Feldern. | `src/persistence/header.rs` |
| `pub fn version(&self) -> u16` | — | `src/persistence/header.rs` |
| `pub fn get_connections(&self, record: &NodeRecord, layer: usize) -> Result<Vec<u32>>` | — | `src/persistence/mmap.rs` |
| `pub fn get_node_record(&self, index: usize) -> Result<NodeRecord>` | — | `src/persistence/mmap.rs` |
| `pub fn header(&self) -> &HnswHeader` | Geparster Header. | `src/persistence/mmap.rs` |
| `pub fn open(path: impl AsRef<std::path::Path>) -> Result<Self>` | Öffnet eine Indexdatei im Modus [`OpenMode::Full`] (volle Prüfsumme, bisheriges Verhalten). | `src/persistence/mmap.rs` |
| `pub fn open_with(path: impl AsRef<std::path::Path>, mode: OpenMode) -> Result<Self>` | Öffnet eine Indexdatei im gewählten Prüfmodus. Die Headerlänge folgt aus dem Versionsfeld ([`HnswHeader::encoded_len`]), nie aus der Dateig… | `src/persistence/mmap.rs` |
| `pub fn verify_integrity(&self) -> Result<()>` | Volle Integritätsprüfung (BLAKE3 über die Nutzdaten, O(Dateigröße)). Für Dateien, die mit [`OpenMode::Fast`] geöffnet wurden. V1/V2 tragen… | `src/persistence/mmap.rs` |
| `pub fn from_bytes(bytes: &[u8]) -> Result<Self>` | — | `src/persistence/node.rs` |
| `pub fn to_bytes(self) -> Vec<u8>` | — | `src/persistence/node.rs` |
| `pub fn load(&self) -> Arc<T>` | Liefert den aktuell veröffentlichten Snapshot. Der Lock endet vor der Rückgabe. | `src/publish.rs` |
| `pub fn new(initial: T) -> Self` | Erzeugt eine Zelle mit dem Anfangsstand `initial`. | `src/publish.rs` |
| `pub fn store(&self, next: T)` | Ersetzt den veröffentlichten Snapshot atomar durch `next`. Der alte Snapshot wird erst nach dem Lock freigegeben, damit ein teurer `Drop` k… | `src/publish.rs` |
| `pub fn asymmetric_dist( &self, query: &[f32], quantized: &[u8], metric: DistanceMetric, ) -> crate::error::Result<f32>` | Computes the asymmetric distance between an exact query and a quantized vector. Optimized for zero allocations via inline dequantization. | `src/quantize/mod.rs` |
| `pub fn dequantize(&self, vector: &[u8]) -> crate::error::Result<Vec<f32>>` | Dequantizes a `u8` vector back to `f32`. | `src/quantize/mod.rs` |
| `pub fn max_reconstruction_error_per_dim(&self, dim: usize) -> Option<f32>` | Returns the theoretical maximum quantization reconstruction error bound for dimension `dim`. According to INV-SQ8-ERROR-BOUND-1: $$e_i \le… | `src/quantize/mod.rs` |
| `pub fn maxes(&self) -> &[f32]` | Returns a reference to per-dimension maximum values. | `src/quantize/mod.rs` |
| `pub fn mins(&self) -> &[f32]` | Returns a reference to per-dimension minimum values. | `src/quantize/mod.rs` |
| `pub fn quantize(&self, vector: &[f32]) -> crate::error::Result<Vec<u8>>` | Quantizes an `f32` vector to `u8`. | `src/quantize/mod.rs` |
| `pub fn symmetric_dist( &self, q1: &[u8], q2: &[u8], metric: DistanceMetric, ) -> crate::error::Result<f32>` | Computes symmetric (approximate) distance purely in u8. Optimized for zero allocations via inline dequantization. | `src/quantize/mod.rs` |
| `pub fn train(batch: &[&[f32]], dimension: usize) -> Self` | Creates a new ScalarQuantizer trained on a batch of vectors to find per-dimension min/max. For long-lived or growing collections, callers s… | `src/quantize/mod.rs` |
| `pub fn try_train(batch: &[&[f32]], dimension: usize) -> crate::error::Result<Self>` | Creates a new ScalarQuantizer trained on a batch of vectors to find per-dimension min/max. For long-lived or growing collections, callers s… | `src/quantize/mod.rs` |
| `pub fn scan_bytes(bytes: &[u8], markers: &[&[f32]]) -> ScanReport` | Durchsucht `bytes` vollständig nach Little-Endian-`f32`-Mustern der `markers`. | `src/scan.rs` |
| `pub fn scan_file(path: &Path, markers: &[&[f32]]) -> Result<ScanReport>` | Mappt `path` schreibgeschützt und durchsucht die Datei vollständig. | `src/scan.rs` |
| `pub fn scan_writer(writer: &VectorWriter, markers: &[&[f32]]) -> ScanReport` | Durchsucht alle gespeicherten Rohvektoren eines [`VectorWriter`] vollständig. | `src/scan.rs` |
| `pub fn layer_rng(seed: u64) -> SeededRng` | Zufallsquelle für die HNSW-Ebenenwahl mit der bisherigen Folge des Vector-Crates (`VEC-WP-10`). `contextra_ports::SeededRng::new(s)` liefer… | `src/types.rs` |
| `pub fn new(doc_id: ChunkSlot, score: f32, distance: f32) -> Self` | Erzeugt ein neues ScoredDocument. | `src/types.rs` |


---

## `contextra-text`

| Attribut | Wert |
|---|---|
| **Ring** | 0 — Ring 0 — Foundation & Pure Numerics/Types |
| **Status** | Fertig |
| **Zweck** | BM25/BM25F-Volltextindexierung und deutsche Kompositazerlegung. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `bincode`, `blake3`, `futures`, `itoa`, `parking_lot`, `regex`, `roaring`, `serde`, `thiserror`, `unicode-normalization`, `unicode-segmentation` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod contract;
pub mod error;
pub mod memory_index;
pub mod traits;
pub mod types;
pub mod analyzer;
pub mod bm25;
pub mod domain;
pub mod erasure;
pub mod inverted;
pub mod morphology;
pub mod posting_list;
pub mod search;
pub mod stream;
pub mod tail;
pub mod tokenizer;
pub mod wand;
pub use contract::{Clock, DocKey, Epoch, Error as ContractError, Result as ContractResult, Rng};
pub use error::{Result as LocalResult, TextError};
pub use memory_index::{CompactStats, MemoryTextIndex};
pub use traits::{Index, Maintain};
pub use types::{DocId as LocalDocId, TextHit, MAX_SEARCH_K as LOCAL_MAX_SEARCH_K};
pub use analyzer::{ analyze, analyze_query, analyzer_fingerprint, Analysis, AnalyzerConfig, AnalyzerLimits, DomainSet, Lang, Term, ANALYZER_VERSION, };
pub use bm25::{score_term_bm25f, FieldId, FieldWeight, BM25, BM25F};
pub use domain::{DomainVocabulary, LegalDomainVocabulary, MedicalDomainVocabulary};
pub use erasure::{TextErasure, TextErasureConfig, TextTxSource};
pub use inverted::{text_scanner, InvertedIndex, Language, TextScanner};
pub use morphology::{normalize_umlauts, GermanCompoundSplitter, MorphologicalTokenizer};
pub use posting_list::{Posting, PostingList, ResidentPostingIndex};
pub use search::{search, Bm25Params, CorpusStats, SlotHit};
pub use stream::{Bm25CandidateStream, DEFAULT_STREAM_BATCH_SIZE};
pub use tail::{ FrozenPostings, InsertOutcome, PostingCursor, PostingSource, SegmentPostings, TextTail, TextTailLimits, };
pub use tokenizer::{DefaultTokenizer, GermanMorphTokenizer, Tokenizer};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["std", "types-compat"]` |
| `std` | `[]` |
| `inspect` | `[]` |
| `types-compat` | `["dep:contextra-types", "dep:contextra-ports", "dep:roaring"]` |
| `bm25f` | `[]` |

### Schnittstellen — Public Traits (11)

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

**`PostingSource`** — *Eine durchsuchbare Menge von Postings und Dokumentlängen.* (`src/tail.rs`)

```rust
pub trait PostingSource {
/// Liste eines Terms, nach Slot aufsteigend.
    fn postings(&self, term: &Term) -> Option<PostingCursor<'_>>;
    /// Länge eines enthaltenen Slots.
    fn doc_len(&self, slot: ChunkSlot) -> Option<u32>;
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

### Öffentliche Datentypen — Structs (45)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `Analysis` | `{ /// Alle Emissionen in Textreihenfolge; Wiederholungen zählen als `tf`. pub terms: Vec<Term>, /// Summe der Positionsinkremente. pub doc_len: u32, /// Wörter,… }` | Ergebnis von [`analyze`]. | `src/analyzer.rs` |
| `AnalyzerConfig` | `{ /// Sprache. pub lang: Lang, /// Fachvokabulare. pub domains: DomainSet, /// Grenzen. pub limits: AnalyzerLimits, }` | Konfiguration von [`analyze`]. | `src/analyzer.rs` |
| `AnalyzerLimits` | `{ /// Höchste Eingabelänge in Bytes. pub max_input_bytes: usize, /// Höchste Zahl emittierter Terme. pub max_terms: usize, }` | Ressourcengrenzen. Überschreitungen sind Fehler, nichts wird abgeschnitten. | `src/analyzer.rs` |
| `AnalyzerPipeline` | `{ name: String, version: u32, limits: PipelineLimits, normalization: NormalizationPolicy, stopwords: Option<BTreeSet<String>>, filters: Vec<Arc<dyn TokenFilter>>… }` | Modulare, konfigurierbare Textanalyse-Pipeline. | `src/tokenizer.rs` |
| `BM25` | `{ pub k1: f32, pub b: f32, }` | Konfigurationsparameter für das BM25-Scoring-Modell. - `k1`: Steuert die Sättigung der Termhäufigkeit (TF). Standardwert: 1.5. - `b`: Steuert den Ein… | `src/bm25.rs` |
| `BM25F` | `{ pub k1: f32, pub field_weights: Vec<FieldWeight>, cached_weights: Vec<(FieldId, f32, f32)>, }` | Konfiguration für feldgewichtetes BM25F-Scoring (§11.3). | `src/bm25.rs` |
| `Bm25CandidateStream` | `{ index: &'a InvertedIndex<S>, query: String, max_seq: Option<u64>, batch_size: usize, buffer: VecDeque<(DocId, f32)>, seen: BTreeSet<DocId>, fetched_k: usize, y… }` | Asynchroner Pull-Stream zum bedarfsgerechten Nachladen von BM25-Kandidaten. # Kandidaten-Sortierung & Determinismus Ergebnisse werden strikt determin… | `src/stream.rs` |
| `Bm25Params` | `{ /// Sättigung der Termhäufigkeit. pub k1: f64, /// Gewicht der Längennormierung in `[0, 1]`. pub b: f64, }` | BM25-Parameter. | `src/search.rs` |
| `Bm25Scorer` | `{ index: InvertedIndex<S>, }` | Berechnet Begriffsgewichte und wendet die Standard-BM25-Relevanzbewertung an. `Bm25Scorer` fungiert als primäre Integrationsfassade für den Port [`Te… | `src/lib.rs` |
| `BoundedTopK` | `{ heap: BinaryHeap<Bm25Candidate>, capacity: usize, }` | Begrenzter Min-Heap zur effizienten Verwaltung der K besten Treffer. | `src/wand.rs` |
| `CompactStats` | `{ /// Anzahl physisch bereinigter Tombstones. pub purged_docs: usize, /// Anzahl verbliebener aktiver Dokumente. pub active_docs: usize, }` | Statistiken über den Kompaktierungsvorgang. | `src/memory_index.rs` |
| `CorpusStats` | `{ /// Zahl der Dokumente. pub n: u64, /// Summe der Dokumentlängen. pub total_len: u64, }` | Korpusgröße und Gesamtlänge, auf die sich IDF und `avgdl` beziehen. | `src/search.rs` |
| `DefaultTokenizer` | `(tuple/unit)` | Standard-Tokenizer basierend auf Unicode-Wortgrenzen und generischen Stoppwörtern. | `src/tokenizer.rs` |
| `DocId` | `(tuple/unit)` | Standard 64-Bit Dokument-Identifikator. | `src/types.rs` |
| `DocKey` | `(tuple/unit)` | — | `src/contract.rs` |
| `DomainSet` | `{ /// Rechtsvokabular. pub legal: bool, /// Medizinvokabular. pub medical: bool, }` | Zugeschaltete Fachvokabulare (Default: keines). | `src/analyzer.rs` |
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
| `PostingCursor` | `{ rest: &'a [(u32, u32)], }` | Lesezeiger auf eine Posting-Liste. | `src/tail.rs` |
| `PostingList` | `{ postings: Vec<Posting>, blocks: Vec<PostingBlockInfo>, }` | Zusammenhängende, nach DocId sortierte Posting-Liste für einen Begriff. | `src/posting_list.rs` |
| `ResidentPostingIndex` | `{ index: RwLock<BTreeMap<String, Arc<PostingList>>>, }` | Speicherresidenter Lese-Cache für Posting-Listen mit RCU-Verwaltung. | `src/posting_list.rs` |
| `SegmentPostings` | `{ postings: BTreeMap<Term, Postings>, lengths: Vec<(u32, u32)>, }` | Geprüfte, unveränderliche Listen aus einem dekodierten Store-Segment. | `src/tail.rs` |
| `SlotHit` | `{ /// Chunk-Slot. pub slot: ChunkSlot, /// BM25-Wert. pub score: f64, }` | Ein Treffer. | `src/search.rs` |
| `Term` | `(tuple/unit)` | Ein gefalteter Suchterm, geordnet nach Bytes. | `src/analyzer.rs` |
| `TextErasure` | `{ index: Arc<InvertedIndex<S>>, tx: Arc<dyn TextTxSource>, cfg: TextErasureConfig, gate: Arc<dyn ReadGate>, scanner: TextScanner<S>, erased_docs: RwLock<Arc<BTre… }` | ErasureLayer für genau einen Collection-Textindex. | `src/erasure.rs` |
| `TextErasureConfig` | `{ /// Maximale Zahl Terme pro Transaktion. pub terms_per_tx: usize, /// Dictionary-Fallback, wenn der Forward-Index bereits entfernt wurde. pub fallback_dictiona… }` | Begrenzungen für Textindex-Purge-Ticks. | `src/erasure.rs` |
| `TextHit` | `{ /// Eindeutige ID des Dokuments. pub doc_id: DocId, /// Berechneter BM25-Relevanz-Score. pub score: f32, }` | Ergebnisdokument mit Relevanz-Score für BM25-Suchen. | `src/types.rs` |
| `TextIndexMetadata` | `{ /// Gesamtzahl der aktiven Dokumente im Index. pub total_docs: u64, /// Gesamtzahl aller indizierten Token über alle Dokumente. pub total_tokens: u64, /// Fest… }` | Konsolidierte Metadaten des Textindex zur persistenten Speicherung im Schlüssel `meta:stats`. | `src/inverted/types.rs` |
| `TextScanner` | `{ index: Arc<InvertedIndex<S>>, erasure_scope: Arc<parking_lot::RwLock<Option<ErasureScope>>>, /// Dokument-Treffer `(Dokument, Ziel-Dokumente)`; Scan und Positi… }` | Scanner zur Feststellung verbleibender Restdaten im Textindex. | `src/inverted/scanner.rs` |
| `TextTail` | `{ limits: TextTailLimits, postings: BTreeMap<Term, Postings>, docs: Vec<Option<DocEntry>>, stats: CorpusStats, bytes: usize, }` | Veränderlicher Teil des Textindex: ein Schreiber (Applier), viele Leser. | `src/tail.rs` |
| `TextTailLimits` | `{ /// Slots müssen kleiner als dieser Wert sein (die Längentabelle ist dicht). pub max_slots: u32, /// Obergrenze für [`TextTail::approx_bytes`]. pub max_bytes:… }` | Grenzen des RAM-Tails. Überschreitung ist Rückstau für den Aufrufer, kein Wachstum. | `src/tail.rs` |
| `Token` | `{ /// Normalisierter Termwert. pub term: String, /// Start-Byte-Offset im Originaltext (auf gültiger Zeichengrenze). pub start_offset: usize, /// End-Byte-Offset… }` | Repräsentiert ein strukturiertes Token aus der Textanalyse-Pipeline. Ein Token umfasst den extrahierten Term, Byte-Offsets in den Originaltext (stets… | `src/tokenizer.rs` |
| `WandSearchResult` | `{ /// Gefundene Trefferdokumente mit Relevanzwert. pub results: Vec<(DocId, f32)>, /// Anzahl tatsächlich voll berechneter Dokumente (Pruning-Effektivitätsmetrik… }` | Ergebnis einer Block-Max-WAND-Suche inklusive Top-K-Treffern und Metadaten über evaluierte Dokumente. | `src/wand.rs` |

### Öffentliche Datentypen — Enums (7)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `Error` | `#[error("ungültige Eingabedaten: {0}")] InvalidInput(&'static str), #[error("Kapazitätsgrenze überschritten: gefordert {requested}, maximal {maximum}")] CapacityExceeded { requested: usize, maximum:…` | — | `src/contract.rs` |
| `InsertOutcome` | `/// Neu aufgenommen. Inserted, /// Slot mit gleichem Inhalt war schon da (Replay). Unchanged,` | Wirkung von [`TextTail::insert`]. | `src/tail.rs` |
| `Lang` | `/// Deutsch mit Komposita-Zerlegung. #[default] De, /// Englisch ohne Zerlegung. En,` | Sprache der Eingabe; wählt Stoppwörter und Komposita-Zerlegung. | `src/analyzer.rs` |
| `Language` | `/// Englischer Standard-Tokenizer (Unicode-Wortgrenzen + Stoppwortfilterung). #[default] English, /// Deutscher morphologischer Tokenizer (Komposita-Zerlegung + Umlaut-Normalisierung). German, /// Be…` | Unterstützte Sprachen und Tokenisierungsstrategien für den invertierten Index. Steuert, welcher Tokenizer für die Dokumentenindizierung und Suchabfra… | `src/inverted/types.rs` |
| `NormalizationPolicy` | `/// Nur Unicode Lowercasing. #[default] Lowercase, /// NFKC-Normalisierung (Ligaturen auflösen, ZWJ/Formatzeichen entfernen, Fullwidth normalisieren) + Lowercasing. Nfkc, /// Spezifische deutsche Uml…` | Konfigurierbare Normalisierungsrichtlinie für Textanalyse. | `src/tokenizer.rs` |
| `OverflowPolicy` | `/// Überschüssige Eingaben oder Token werden deterministisch abgeschnitten. #[default] Truncate, /// Eine Überschreitung führt zu einem Fail-Closed Fehler. Error,` | Strategie bei Überschreitung konfigurierter Kapazitätsgrenzen. | `src/tokenizer.rs` |
| `TextError` | `/// Ungültige Eingabedaten (z. B. leere/ungültige Abfrage, ungültige Scoring-Parameter). #[error("ungültige Eingabedaten: {0}")] InvalidInput(String), /// Fehler bei Textanalyse, Regex oder Tokenisie…` | Typisierter Fehler für Volltextindexierung, Tokenisierung und Scoring. | `src/error.rs` |

### Typ-Aliase (5)

| Alias | Definition | Beschreibung |
|---|---|---|
| `DocIdRaw` | `type DocIdRaw= u64` | — |
| `FieldId` | `type FieldId= u32` | Eindeutige Kennung für Dokumentenfelder im feldgewichteten BM25F-Scoring. |
| `FrozenPostings` | `type FrozenPostings= Vec<(String, Vec<(ChunkSlot, u32)>)>` | Form der Textsicht in `FrozenCollectionView` und im `CSG2`-Segment. |
| `Result` | `type Result<T> = core::result::Result<T, Error>` | — |
| `Result` | `type Result<T> = core::result::Result<T, TextError>` | Einheitlicher Result-Typ für `contextra-text`. |

### Konstanten (12)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `ANALYZER_VERSION` | `u16` | Version der Termbildung. Jede Änderung, die andere Terme erzeugt, hebt sie an. |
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

### Öffentliche Funktionen (118)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn analyze(text: &str, cfg: &AnalyzerConfig, out: &mut Analysis) -> Result<()>` | Zerlegt `text` in Terme. `out` wird geleert und wiederverwendet. # Errors [`TextError::CapacityExceeded`], wenn Eingabe oder Termzahl die G… | `src/analyzer.rs` |
| `pub fn analyze_query(text: &str, cfg: &AnalyzerConfig) -> Result<Vec<Term>>` | Terme einer Anfrage, ohne Wiederholungen und nach Bytes sortiert. # Errors Wie [`analyze`]. | `src/analyzer.rs` |
| `pub fn analyzer_fingerprint(cfg: &AnalyzerConfig) -> [u8` | Fingerabdruck über alles, was die Terme bestimmt: Version, Sprache, Vokabularauswahl, Stoppwörter und die Wörterbuchdateien. Grenzen ändern… | `src/analyzer.rs` |
| `pub fn as_str(&self) -> &str` | Der Term als Text. | `src/analyzer.rs` |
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
| `pub fn over(allowed: &RoaringBitmap, sources: &[&dyn PostingSource]) -> Self` | Exakte Statistik über `allowed`; O(`allowed`). Slots ohne Text zählen nicht. | `src/search.rs` |
| `pub fn search( sources: &[&dyn PostingSource], query: &[Term], allowed: &RoaringBitmap, stats: &CorpusStats, params: &Bm25Params, k: usize, ) -> Result<Vec<SlotHit>>` | Die `k` besten erlaubten Slots, Wert absteigend, Slot aufsteigend. `stats` muss zu `allowed` passen ([`CorpusStats::over`] oder, wenn `allo… | `src/search.rs` |
| `pub fn is_exhausted(&self) -> bool` | Prüft, ob der Stream vollständig erschöpft ist (keine gepufferten oder nachladbaren Elemente mehr). | `src/stream.rs` |
| `pub fn new( index: &'a InvertedIndex<S>, query: impl Into<String>, max_seq: Option<u64>, ) -> Self` | Erzeugt einen neuen Kandidaten-Stream für die übergebene Abfrage und Index-Snapshot. # Parameter - `index`: Referenz auf den invertierten I… | `src/stream.rs` |
| `pub async fn next_batch(&mut self) -> Result<Vec<(DocId, f32)>>` | Holt den nächsten Batch von Kandidaten-Dokumenten (bis zu `batch_size`). Liefert einen leeren Vektor, sobald der Stream erschöpft ist. # Ab… | `src/stream.rs` |
| `pub async fn next_doc(&mut self) -> Result<Option<DocId>>` | Holt die nächste einzelne Dokument-ID aus dem Stream. Liefert `Ok(None)`, wenn keine weiteren Treffer vorliegen. | `src/stream.rs` |
| `pub fn with_batch_size(mut self, n: usize) -> Self` | Konfiguriert eine benutzerdefinierte Batch-Größe (mindestens 1). | `src/stream.rs` |
| `pub fn yielded(&self) -> usize` | Liefert die Gesamtzahl aller bisher an den Aufrufer herausgegebenen Treffer. | `src/stream.rs` |
| `pub fn approx_bytes(&self) -> usize` | Geschätzter Speicherbedarf in Bytes, Grundlage für den Rückstau. | `src/tail.rs` |
| `pub fn freeze( &self, in_view: impl Fn(ChunkSlot) -> bool, ) -> (FrozenPostings, Vec<(ChunkSlot, u32)>)` | Sortierte Kopie der Slots, für die `in_view` gilt. | `src/tail.rs` |
| `pub fn from_decoded( doc_lengths: &[(ChunkSlot, u32)], postings: &[(String, Vec<(ChunkSlot, u32)>)], ) -> Result<Self>` | Übernimmt dekodierte Listen. Die Größengrenzen prüft bereits der Segmentleser. # Errors [`TextError::Corrupt`] bei unsortierten oder doppel… | `src/tail.rs` |
| `pub fn insert(&mut self, slot: ChunkSlot, analysis: &Analysis) -> Result<InsertOutcome>` | Nimmt ein analysiertes Dokument auf. # Errors [`TextError::StateConflict`], wenn der Slot mit anderem Inhalt belegt ist (D-88); [`TextError… | `src/tail.rs` |
| `pub fn new(limits: TextTailLimits) -> Self` | Leerer Tail. | `src/tail.rs` |
| `pub fn remap(&self, slots: &BTreeMap<u32, u32>) -> Result<Self>` | Neuer Tail unter anderen Slot-Nummern (Generationswechsel). Slots ohne Zuordnung entfallen. # Errors [`TextError::InvalidInput`], wenn zwei… | `src/tail.rs` |
| `pub fn remove(&mut self, slots: &RoaringBitmap)` | Entfernt Slots samt Postings in einem Durchgang über alle Listen (O(Postings)). Aufrufer sammeln tote Slots und entfernen sie gebündelt. Di… | `src/tail.rs` |
| `pub fn totals(&self) -> CorpusStats` | `(N, Σlen)` über alle aufgenommenen Slots. Als Anfragestatistik nur gültig, wenn `allowed` genau diese Slots enthält (D-100). | `src/tail.rs` |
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
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `blake3`, `bytes`, `parking_lot`, `serde`, `serde_json`, `thiserror`, `tracing` |

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod codec;
pub mod csr;
pub mod erasure;
pub mod error;
pub mod ppr;
pub mod test_doubles;
pub use contextra_types::EntityId;
pub use csr::{CsrGraph, GraphBatch, GraphKvOp};
pub use erasure::{GraphErasure, GraphScanner};
pub use error::GraphError as Error;
pub use error::{GraphError, Result};
pub use ppr::{DeletedView, PprContext};
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `[]` |
| `types-compat` | `[]` |
| `ports-compat` | `[]` |
| `test-utils` | `[]` |

### Öffentliche Datentypen — Structs (18)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `CowDocEdges` | `{ root: ShardTree<ahash::AHashMap<DocId, Arc<DocEdgeSet>>>, len: usize, }` | Geshardete Copy-on-Write-Map `DocId -> Kantenmenge` (Herkunftsindex). Jede Kantenmenge liegt hinter einem eigenen `Arc`: Eine neue Kante klont höchst… | `src/csr/inner/cow.rs` |
| `CowIdMap` | `{ root: ShardTree<ahash::AHashMap<EntityId, InternalIndex>>, len: usize, }` | Zweistufig geshardete Copy-on-Write-Map für `EntityId -> InternalIndex` (1024 Shards). | `src/csr/inner/cow.rs` |
| `CowPendingEdges` | `{ lists: CowVec<Option<Arc<Vec<EdgePayload>>>>, node_count: usize, }` | Copy-on-Write-Liste der Pending-Kanten je Quellknoten (`pending_edges`). Dicht über den Knotenindex in einem [`CowVec`] abgelegt; jede Kantenliste li… | `src/csr/inner/cow.rs` |
| `CowVec` | `{ root: Vec<Arc<Vec<Arc<Vec<T>>>>>, len: usize, }` | Zweistufiger Copy-on-Write-Vektor mit Blockgröße 64 × 64 = 4096. | `src/csr/inner/cow.rs` |
| `CsrEdge` | `{ pub target: EntityId, pub weight: f32, pub edge_type: EdgeType, }` | — | `src/csr/types.rs` |
| `CsrGraph` | `{ pub(crate) config: CsrGraphConfig, /// Schreiber-Lock; Inhalt ist identisch mit dem zuletzt veröffentlichten Snapshot. pub(crate) writer: Mutex<Arc<GraphInner>… }` | — | `src/csr/graph_write/mod.rs` |
| `CsrGraphConfig` | `{ /// Mindestzahl Pending-Kanten vor einer Kompaktierung. Tatsächlich kompaktiert wird erst /// ab `max(rebuild_threshold, Basiskanten / 8)`, damit die Kosten je… }` | — | `src/csr/types.rs` |
| `DeletedView` | `{ deleted_nodes: HashSet<usize>, }` | — | `src/ppr/types.rs` |
| `GraphBatch` | `{ pub(crate) ops: Vec<GraphOp>, }` | Geordnete Folge von Graph-Änderungen, die atomar übernommen wird. | `src/csr/graph_index/mutations.rs` |
| `GraphErasure` | `{ graph: Arc<CsrGraph>, scanner: GraphScanner, }` | Erasure-Layer für [`CsrGraph`] (`D-34`, `D-150`). Garantiegrenze (PLAN §8): Der Graph entfernt nur seine eigene Sicht im RAM und liefert mit [`GraphE… | `src/erasure.rs` |
| `GraphInner` | `{ pub(crate) id_map: CowIdMap, pub(crate) reverse_map: CowVec<EntityId>, pub(crate) entities: CowVec<Entity>, pub(crate) offsets: Arc<Vec<usize>>, pub(crate) tar… }` | — | `src/csr/inner/mod.rs` |
| `GraphScanner` | `{ graph: Arc<CsrGraph>, /// Treffer-Prädikat `(Dokument, breiter Scope, Ziel-Dokumente)`; Scan und /// Positivkontrolle nutzen dasselbe (KA-01). detect: fn(DocId… }` | Scanner für den CSR-Graphen zur Verifikation vollständiger Dokumenten- und Collection-Löschung. | `src/erasure.rs` |
| `GraphStats` | `{ /// Number of active/committed nodes \|V\|. pub node_count: usize, /// Number of directed edges \|E\|. pub edge_count: usize, /// Average outgoing degree \|E\| / \|V\|… }` | — | `src/ppr/cost.rs` |
| `InMemoryStorageEngine` | `{ data: Arc<RwLock<BTreeMap<Vec<u8>, Vec<u8>>>>, last_tx: Arc<AtomicU64>, }` | In-memory storage engine double implementing `contextra_ports::StorageEngine`. | `src/test_doubles.rs` |
| `MemoryEstimate` | `{ pub shared_payload_bytes: usize, pub private_bytes: usize, }` | — | `src/csr/inner/estimate.rs` |
| `PersistedEdgePayload` | `{ pub weight: f32, pub business_valid_from: Option<i64>, pub business_valid_to: Option<i64>, pub source_doc_id: Option<DocId>, }` | — | `src/csr/types.rs` |
| `PprContext` | `{ pub(crate) valid_seeds: Vec<usize>, pub(crate) out_weight_sums: Vec<f32>, pub(crate) ranks: Vec<f32>, pub(crate) next_ranks: Vec<f32>, }` | — | `src/ppr/types.rs` |
| `PprCostEstimate` | `{ /// Estimated edge accesses for Andersen-Chung-Lang ForwardPush: $O(1 / (\epsilon \cdot \alpha))$. pub forward_push: f64, /// Estimated edge accesses for Dense… }` | — | `src/ppr/cost.rs` |

### Öffentliche Datentypen — Enums (4)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `CodecError` | `/// Fremdes Magic, Altformat oder unbekannte Version (`D-33`: keine Migration). #[error("Graph-Format inkompatibel: {0}")] Incompatible(Box<str>), /// Passendes Format, aber defekter Inhalt. #[error(…` | Fehler beim Dekodieren eines Graph-Datensatzes. | `src/codec.rs` |
| `EdgeType` | `#[default] Default,` | — | `src/csr/types.rs` |
| `GraphError` | `/// Invalid input parameter or argument. #[error("Invalid input: {0}")] InvalidInput(String), /// Requested node, edge, or hyperedge not found. #[error("Not found: {0}")] NotFound(String), /// Graph…` | Canonical error taxonomy for `contextra-graph`. | `src/error.rs` |
| `GraphKvOp` | `/// Schlüssel anlegen oder überschreiben. Put { /// Vollständiger Schlüssel inkl. `__graph:`-Präfix. key: Vec<u8>, /// Kodierter Wert (`CGE3` oder `CGP3`). value: Vec<u8>, }, /// Schlüssel löschen. D…` | Eine Schreiboperation auf den Schlüsselraum des Graphen. Der Aufrufer schreibt sie in seinen Commit (ab `G7` der `CommitApplier`); erst danach wird d… | `src/csr/graph_persist.rs` |

### Typ-Aliase (2)

| Alias | Definition | Beschreibung |
|---|---|---|
| `DocEdgeSet` | `type DocEdgeSet= ahash::AHashSet<(EntityId, EntityId)>` | Kanten `(von, nach)` eines Dokuments. |
| `Result` | `type Result<T, E = GraphError> = std::result::Result<T, E>` | Crate-level Result type. |

### Konstanten (6)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `CODEC_VERSION` | `u8` | Einzige unterstützte Formatversion. |
| `EDGE_MAGIC` | `[u8` | Magic eines Kantenpayloads. |
| `ENTITY_MAGIC` | `[u8` | Magic eines Entitäts-Datensatzes. |
| `MAX_TRAVERSAL_HOPS` | `u8` | — |
| `MAX_VISITED_NODES` | `usize` | — |
| `SCORE_DECAY` | `f32` | — |

### Öffentliche Funktionen (58)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn decode_edge_payload(bytes: &[u8]) -> Result<PersistedEdgePayload, CodecError>` | Dekodiert einen `CGP3`-Datensatz; das Gewicht muss endlich und ≥ 0 sein. | `src/codec.rs` |
| `pub fn decode_entity(bytes: &[u8]) -> Result<Entity, CodecError>` | Dekodiert einen `CGE3`-Datensatz. | `src/codec.rs` |
| `pub fn encode_edge_payload(p: &PersistedEdgePayload) -> Vec<u8>` | Kodiert einen Kantenpayload als `CGP3`. | `src/codec.rs` |
| `pub fn encode_entity(entity: &Entity) -> Result<Vec<u8>, CodecError>` | Kodiert eine Entität als `CGE3`. Name oder Typ über `u32::MAX` Byte ist `Corrupt`. | `src/codec.rs` |
| `pub fn add_edge(&mut self, edge: Edge) -> &mut Self` | Fügt eine gerichtete Kante hinzu; Herkunft und Geschäftszeit kommen aus `edge`. | `src/csr/graph_index/mutations.rs` |
| `pub fn add_edge(&self, edge: Edge) -> Result<()>` | Fügt eine gerichtete Kante hinzu (Batch mit einer Änderung). # Errors `InvalidInput` bei nicht endlichem oder negativem Gewicht. | `src/csr/graph_index/mutations.rs` |
| `pub fn add_entity(&self, entity: Entity) -> Result<()>` | Legt eine Entität an oder ersetzt sie (Batch mit einer Änderung). | `src/csr/graph_index/mutations.rs` |
| `pub fn apply(&self, batch: GraphBatch) -> Result<()>` | Übernimmt `batch` atomar: Bei einem Fehler bleibt der veröffentlichte Stand unverändert, sonst wird er mit genau einem `publish()` ersetzt.… | `src/csr/graph_index/mutations.rs` |
| `pub fn new() -> Self` | Leerer Batch. | `src/csr/graph_index/mutations.rs` |
| `pub fn remove_edge(&mut self, from: EntityId, to: EntityId) -> &mut Self` | Entfernt alle Kanten `from → to` physisch. | `src/csr/graph_index/mutations.rs` |
| `pub fn remove_edge(&self, from: EntityId, to: EntityId) -> Result<()>` | Entfernt alle Kanten `from → to` physisch (Batch mit einer Änderung). | `src/csr/graph_index/mutations.rs` |
| `pub fn remove_entity(&mut self, entity: EntityId) -> &mut Self` | Entfernt eine Entität samt ein- und ausgehender Kanten physisch. | `src/csr/graph_index/mutations.rs` |
| `pub fn remove_entity(&self, entity: EntityId) -> Result<()>` | Entfernt eine Entität samt Kanten physisch (Batch mit einer Änderung). Unbekannte Entitäten sind ein No-op. | `src/csr/graph_index/mutations.rs` |
| `pub fn upsert_entity(&mut self, entity: Entity) -> &mut Self` | Legt eine Entität an oder ersetzt sie. | `src/csr/graph_index/mutations.rs` |
| `pub fn traverse(&self, start: EntityId, max_hops: usize) -> Result<Vec<(EntityId, f32)>>` | Breitensuche über alle Kanten (`AllSources`, ohne Geschäftszeit). # Errors `InvalidInput`, wenn `max_hops` über 100 liegt. | `src/csr/graph_index/traversal.rs` |
| `pub fn traverse_scoped( &self, start: EntityId, max_hops: usize, scope: &dyn SourceScope, as_of_business: Option<i64>, ) -> Result<Vec<(EntityId, f32)>>` | Breitensuche über Kanten, deren Herkunft `scope` erlaubt; optional zusätzlich zur Geschäftszeit `as_of_business` gefiltert. Absteigend nach… | `src/csr/graph_index/traversal.rs` |
| `pub fn encode(&self, view: &CsrGraph) -> Result<Vec<GraphKvOp>>` | Prüft den Batch und liefert die Schreiboperationen. Ändert den Graphen nicht. Reihenfolge beim Aufrufer (§5.2, `GX-11`): `encode` → Commit… | `src/csr/graph_persist.rs` |
| `pub async fn load_from_storage<S: StorageEngine + ?Sized>(storage: &S) -> Result<Self>` | Lädt den kompletten Graph-Zustand aus dem Storage (beim Startup). | `src/csr/graph_persist.rs` |
| `pub fn compact(&self)` | — | `src/csr/graph_read/mod.rs` |
| `pub fn compact_within_budget(&self)` | Kompaktiert, wenn nötig und das Speicherbudget es erlaubt; sonst nur eine Warnung. | `src/csr/graph_read/mod.rs` |
| `pub fn edge_count(&self) -> usize` | — | `src/csr/graph_read/mod.rs` |
| `pub fn entity_count(&self) -> usize` | — | `src/csr/graph_read/mod.rs` |
| `pub fn entity_exists(&self, id: EntityId) -> bool` | — | `src/csr/graph_read/mod.rs` |
| `pub fn is_entity_deleted(&self, entity: EntityId) -> bool` | Prüft den Lösch-Marker im Speicher. Ein Lesefehler wird gemeldet und nie als „lebt“ gedeutet (D-93): sonst würde eine gelöschte Entität sic… | `src/csr/graph_read/mod.rs` |
| `pub fn neighbors(&self, start: EntityId) -> Vec<EntityId>` | Direkte Nachbarn (CSR und Pending) ohne gelöschte Ziele. | `src/csr/graph_read/mod.rs` |
| `pub fn neighbors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)>` | Ausgehende Nachbarn eines Knotens mit Kantengewicht (CSR und Pending). Leer für unbekannte oder gelöschte Knoten; jeder Nachbar erscheint h… | `src/csr/graph_read/mod.rs` |
| `pub fn pagerank( &self, damping_factor: f32, max_iterations: usize, tolerance: f32, ) -> HashMap<EntityId, f32>` | — | `src/csr/graph_read/pagerank.rs` |
| `pub fn personalized_page_rank( &self, seed_nodes: &[EntityId], config: &contextra_types::PprConfig, ) -> Vec<(EntityId, f32)>` | Personalized PageRank auf dem aktuellen Snapshot. | `src/csr/graph_read/pagerank.rs` |
| `pub fn personalized_page_rank_with_context( &self, seed_nodes: &[EntityId], config: &contextra_types::PprConfig, ctx: &mut crate::PprContext, ) -> Vec<(EntityId, f32)>` | Personalized PageRank auf dem aktuellen Snapshot mit wiederverwendbarem Arbeitsspeicher. | `src/csr/graph_read/pagerank.rs` |
| `pub fn insert_edge_direct(&self, from: EntityId, to: EntityId, weight: f32) -> Result<()>` | Fügt eine Kante ohne Geschäftszeit und Herkunft ein. # Errors `InvalidInput` bei nicht endlichem oder negativem Gewicht. | `src/csr/graph_write/edge_mutation.rs` |
| `pub fn insert_edge_direct_with_validity( &self, from: EntityId, to: EntityId, weight: f32, business_valid_from: Option<i64>, business_valid_to: Option<i64>, source_doc_id: Option<DocId>, ) -> Result<()>` | Fügt eine Kante mit Geschäftszeitfenster `[von, bis)` und Herkunft ein. # Errors `InvalidInput` bei nicht endlichem oder negativem Gewicht. | `src/csr/graph_write/edge_mutation.rs` |
| `pub fn load_edge_direct( &self, from: EntityId, to: EntityId, weight: f32, business_valid_from: Option<i64>, business_valid_to: Option<i64>, source_doc_id: Option<DocId>, ) -> Result<()>` | Lädt eine persistierte Kante in den Speicher (gleiche Semantik wie [`Self::insert_edge_direct_with_validity`]). # Errors `InvalidInput` bei… | `src/csr/graph_write/edge_mutation.rs` |
| `pub fn insert_entity_direct(&self, entity: Entity) -> Result<()>` | — | `src/csr/graph_write/entity.rs` |
| `pub fn load_entity_direct(&self, entity: Entity) -> Result<()>` | — | `src/csr/graph_write/entity.rs` |
| `pub fn edges_for_doc(&self, doc_id: DocId) -> Vec<(EntityId, EntityId)>` | — | `src/csr/graph_write/mod.rs` |
| `pub fn estimate_compaction_peak_bytes(&self) -> usize` | — | `src/csr/graph_write/mod.rs` |
| `pub fn estimate_memory(&self, presized: bool) -> MemoryEstimate` | — | `src/csr/graph_write/mod.rs` |
| `pub fn estimate_memory_bytes(&self) -> usize` | — | `src/csr/graph_write/mod.rs` |
| `pub fn get_source_doc_id(&self, index: usize) -> Option<DocId>` | — | `src/csr/graph_write/mod.rs` |
| `pub fn inner_read(&self) -> Arc<GraphInner>` | Aktueller Snapshot; der Lese-Lock wird nur für `Arc::clone` gehalten. | `src/csr/graph_write/mod.rs` |
| `pub fn new() -> Self` | — | `src/csr/graph_write/mod.rs` |
| `pub fn source_doc_id_at(&self, from: EntityId, to: EntityId) -> Option<DocId>` | — | `src/csr/graph_write/mod.rs` |
| `pub fn with_config(config: CsrGraphConfig) -> Self` | — | `src/csr/graph_write/mod.rs` |
| `pub fn total_bytes(&self) -> usize` | — | `src/csr/inner/estimate.rs` |
| `pub fn new() -> Self` | — | `src/csr/inner/mod.rs` |
| `pub fn erase_ops(&self, scope: &ResolvedScope) -> Vec<GraphKvOp>` | Löschoperationen für `scope` auf dem aktuellen Stand: alle Kanten der Ziel-Dokumente und die Entitäten, die dadurch kantenlos werden. Der A… | `src/erasure.rs` |
| `pub fn new(graph: Arc<CsrGraph>) -> Self` | Erzeugt einen neuen [`GraphScanner`]. | `src/erasure.rs` |
| `pub fn new(graph: Arc<CsrGraph>) -> Self` | Erzeugt eine neue [`GraphErasure`]-Instanz für den gegebenen Graphen. | `src/erasure.rs` |
| `pub fn cheapest_strategy(&self) -> PprAlgorithm` | — | `src/ppr/cost.rs` |
| `pub fn estimate_ppr_cost( stats: Option<&GraphStats>, seed_count: usize, config: &PprConfig, ) -> (PprCostEstimate, PprAlgorithm)` | — | `src/ppr/cost.rs` |
| `pub fn new(node_count: usize, edge_count: usize) -> Self` | — | `src/ppr/cost.rs` |
| `pub fn contains(&self, idx: usize) -> bool` | — | `src/ppr/types.rs` |
| `pub fn is_empty(&self) -> bool` | — | `src/ppr/types.rs` |
| `pub fn len(&self) -> usize` | — | `src/ppr/types.rs` |
| `pub fn new() -> Self` | — | `src/ppr/types.rs` |
| `pub fn block_on<F: std::future::Future>(future: F) -> F::Output` | Führt ein Future auf dem aufrufenden Thread bis zum Ende aus (graph `G4`). Ersetzt die `tokio`-Laufzeit in Tests und Benches: der Graph ist… | `src/test_doubles.rs` |
| `pub async fn commit_batch(&self, graph: &CsrGraph, tx: TxId, batch: GraphBatch) -> Result<()>` | Schreibweg des Aufrufers (§5.2): `encode` → Schlüssel schreiben → Commit → `apply`. Scheitert ein Schritt, bleibt der Graph unverändert. #… | `src/test_doubles.rs` |
| `pub fn new() -> Self` | Creates a new empty `InMemoryStorageEngine`. | `src/test_doubles.rs` |


---

## `contextra-store`

| Attribut | Wert |
|---|---|
| **Ring** | 1 — Ring 1 — Persistence & Cache |
| **Status** | Fertig |
| **Zweck** | LSM-Tree Storage Engine mit WAL-Group-Commit und HMAC-Integritätsprüfung. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-crypto`, `contextra-ports`, `contextra-sys`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `ahash`, `blake3`, `bytes`, `crc32fast`, `parking_lot`, `rand`, `serde`, `thiserror`, `tokio`, `tokio-util`, `tracing`, `twox-hash` |

### Architekturbeschreibung

# contextra-store (Ring 1)  Die Crate `contextra-store` implementiert das persistente LSM-Tree-Speichertriebwerk (Log-Structured Merge-tree) für die Contextra-Plattform. Sie stellt die primäre Datenspeicherebene bereit und bietet atomare Schreibvorgänge, Konsistenz über Snapshots sowie Ausfallsicherheit durch Write-Ahead-Logging (WAL).  ## Architektur & Datenpfad (`SPEC §6.9`, `store_format` 7) - **Commit-Pipeline:** `submit_commit(CommitRequest)` → Zulassung im WAL-Writer-Aktor (atomare Vergabe von `CommitSeq` und `ChunkSlot`, FCW über `CatalogState`) → `MFW5`-Batch-Frame mit `fsync` → Applier-Task (`CommitApplier::apply_batch`) → Publikation von `visible_seq`. - **WAL (Write-Ahead-Log, `MFW5`):** Persistiert alle Mutationen sequentiell auf Festplatte (Klartext mit CRC-32 IEEE oder AEAD-verkettet über `contextra-crypto`, ohne `WalHmac`), bevor Commits quittiert werden. - **MemTable:** Haltebereich im Arbeitsspeicher (geschardete `BTreeMap`), der schnelle Suchen und Einfügungen bei geordneten Sequenznummern ermöglicht. - **Flush & SSTable:** Bei Erreichen von Größenschwellen oder über `FlushBarrier` wird die aktive MemTable eingefroren und als unveränderliche SSTable (Format V5) samt abgeleiteten Sichten auf Platte geschrieben. - **Compaction & Löschkern:** Führt SSTables zusammen, bereinigt Tombstones und setzt `erase` mit G1-ReadGate, Quarantäne, Reserve und Lösch-Scanner durch.  ## Sicherheitsinvariante Die gesamte Crate erzwingt `#![forbid(unsafe_code)]` in Produktion. Es existieren keinerlei `unsafe`-Blöcke im Produktionscode.  ## Ring-Hierarchie & Abhängigkeiten - **Ring 1 / Klasse B:** Fundament mit Formatvertrag (`store_format` 7, `D-111`). - **Eingehende Abhängigkeiten:** Wird genutzt von `contextra-engine` und `contextra-bench`. - **Ausgehende Abhängigkeiten:** Nutzt `contextra-types`, `contextra-ports`, `contextra-crypto`, `contextra-sys`. Die Sync-Fassade [`sync`] (`D-128`) und die Transaktionsschicht [`txn`] (`D-77`) sind Teil dieses Crates.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod budget;
pub mod compaction;
pub mod csg2;
pub mod engine;
pub mod erasure;
pub mod file_lease;
pub mod io_budget;
pub mod key_source;
pub mod lsm;
pub mod manifest;
pub mod memtable;
pub mod record;
pub mod segments;
pub mod sstable;
pub mod sync;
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

### Öffentliche Datentypen — Structs (84)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `ActorInit` | `{ pub data_dir: PathBuf, pub durability_mode: DurabilityMode, pub max_segment_bytes: u64, pub key_manager: Option<Arc<KeyManager>>, pub clock: Arc<dyn Clock>, pu… }` | Konfigurations- und Initialparameter für den WAL-Writer-Aktor beim Store-Start. | `src/lsm/actor.rs` |
| `AdaptiveCompactionPlan` | `{ pub strategy: CompactionStrategy, pub candidates: Vec<Arc<SstableReader>>, pub is_full_compaction: bool, }` | Resulting plan proposed by adaptive compaction planner. | `src/compaction/adaptive.rs` |
| `BlockBuilder` | `{ data: BytesMut, offsets: Vec<u32>, pub(super) block_size: usize, key_hashes: Vec<(u64, u64)>, v3_bloom: [u64; 4], format_version: u16, }` | A builder for SSTable data blocks (Format v5 default, supports v3/v4). | `src/sstable/builder.rs` |
| `BlockCache` | `{ shards: Vec<BlockCacheShard>, hash_builder: ahash::RandomState, hits: std::sync::atomic::AtomicU64, misses: std::sync::atomic::AtomicU64, }` | — | `src/sstable/block_cache.rs` |
| `Blocker` | `{ /// Sequenznummer der blockierenden Registrierung. pub seq: u64, /// Art der Registrierung (`Guard` oder `Pin`). pub kind: RegistrationKind, /// Zugeordneter M… }` | Beschreibung einer aktiven Registrierung, die ein Gate-Ende oder eine Kompaktierung blockiert. Enthält ausschließlich Metadaten (Sequenz, Art, option… | `src/txn/pins.rs` |
| `BloomFilter` | `{ pub(super) bits: Vec<u64>, pub(super) num_hashes: usize, pub(super) num_bits: usize, pub(super) hash: BloomHash, }` | SPECCED: Speichereffizienter Bloom-Filter für SSTable-Pre-Checks. Ziel: False-Positive-Rate p ≤ 0.01. Formel: m = -n * ln(p) / (ln(2)^2) ≈ 9.6 * n Ha… | `src/sstable/bloom.rs` |
| `BootReport` | `{ /// `true`, wenn das Journal korrupt war und der Store im Fail-Closed-Modus gestartet ist. pub fail_closed: bool, /// Anzahl offener (nicht-terminaler) Aufträg… }` | Startbericht des Erasure-Kernels nach Recovery (§5.4). | `src/erasure/mod.rs` |
| `BudgetLedger` | `{ max_memory_bytes: u64, write_share_bytes: u64, /// MemTables plus In-Flight. Die Zulassung entscheidet allein über diesen Zähler, /// damit das Umbuchen beim A… }` | Lock-freie Buchführung über `AtomicU64`-Zähler (`SPEC §4 R-5`, `§9.1`). | `src/budget.rs` |
| `BudgetReservation` | `{ ledger: Arc<BudgetLedger>, bytes: u64, settled: bool, }` | RAII-Reservierung einer Schreibanfrage im [`BudgetLedger`]. | `src/budget.rs` |
| `CatalogState` | `{ names: BTreeMap<(TenantId, CollectionName), CatalogColId>, cols: BTreeMap<ColKey, ColMeta>, docs: BTreeMap<DocMapKey, DocState>, /// Retirete Slots der aktiven… }` | Katalogzustand des Aktors. | `src/lsm/catalog_state.rs` |
| `ChunkRecord` | `{ pub doc_key: DocKey, pub chunk_index: u32, pub section_id: String, pub flags: RecordFlags, pub metadata: BTreeMap<String, MetadataScalar>, pub text: String, }` | Binärer Chunk-Datensatz ohne Vektor und ohne JSON (`SPEC §5.1`, `D-69`, `D-88`). | `src/record.rs` |
| `CompactCollectionReport` | `{ /// Neue aktive Generation. pub new_gen: GenerationId, /// Übernommene Datensätze; zugleich erster freier Slot der neuen Generation. pub records: u32, /// Umge… }` | Ergebnis von [`LsmStorage::compact_collection`]. | `src/lsm/ops/cutover.rs` |
| `CompactionConfig` | `{ /// Minimum number of SSTables in a size tier to trigger compaction. pub min_sstables_per_tier: usize, /// Number of SSTables in L0 that trigger compaction. pu… }` | Configuration for the compaction engine. | `src/compaction/config.rs` |
| `CompactionEngine` | `{ config: CompactionConfig, pub(super) snapshot_registry: Arc<SnapshotRegistry>, block_cache: Arc<BlockCache>, key_manager: Option<Arc<KeyManager>>, budget: Arc<… }` | Orchestriert die periodische Verdichtung und Bereinigung von SSTables. | `src/compaction/engine.rs` |
| `CostBasedAdaptivePlanner` | `{ read_ratio_threshold: f64, min_sstables_per_tier: usize, size_ratio: f64, }` | Reference implementation of cost-based adaptive compaction (EcoTune / ArceKV inspired). Adjusts compaction aggressiveness based on read-vs-write work… | `src/compaction/adaptive.rs` |
| `Csg2BlockEntry` | `{ pub offset: u64, pub len: u32, pub crc32: u32, }` | Eintrag im Footer-Blockindex (16 Bytes). | `src/csg2.rs` |
| `Csg2Header` | `{ pub kind: Csg2Kind, pub version: u8, pub flags: u8, pub tenant: TenantId, pub col: CatalogColId, pub gen: GenerationId, pub slot_lo: u32, pub slot_hi: u32, pub… }` | 64-Byte-Header eines `CSG2`-Segments. | `src/csg2.rs` |
| `Csg2Reader` | `{ file: Box<str>, bytes: Bytes, header: Csg2Header, blocks: Vec<Csg2BlockEntry>, blake3_digest: [u8; 32], }` | O(1)-geöffneter `CSG2`-Leser über `Bytes` (mmap-gestützt oder Heap). | `src/csg2.rs` |
| `DecodedVisCollection` | `{ pub tenant: TenantId, pub col: CatalogColId, pub gen: GenerationId, pub entries: Vec<(ChunkSlot, CommitSeq, Option<CommitSeq>)>, }` | Dekodierter `VisTable`-Snapshot. | `src/vis_table.rs` |
| `DocumentManifest` | `{ pub content_hash: [u8; 32], pub chunk_count: u32, pub chunk_slots: Vec<ChunkSlot>, pub gen: GenerationId, pub source: ManifestSource, pub acl_labels: BTreeSet<… }` | Dokument-Manifest unter `t:{tenant}:c:{col_id}:dm:{doc_key}` (`SPEC §5.1`, `D-88`). | `src/record.rs` |
| `FaultGuard` | `{ state: Arc<State>, id: u64, latch: Option<Latch>, }` | Entfernt beim Drop die zugehörige Regel (auch beim Unwind) und gibt einen Latch frei. | `src/wal/fault.rs` |
| `FileLeaseGuard` | `{ registry: Arc<FileLeaseRegistry>, paths: Vec<PathBuf>, }` | RAII-Guard für ein aktives Sicherungs-Lease (`W-90`). | `src/file_lease.rs` |
| `FileLeaseRegistry` | `{ active: Mutex<BTreeMap<PathBuf, usize>>, }` | Thread-sicheres Register aktiver Sicherungs-Leases je Dateipfad. | `src/file_lease.rs` |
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
| `Mutex` | `(tuple/unit)` | `parking_lot`-kompatibler Mutex über `loom::sync::Mutex`. | `src/sync.rs` |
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
| `RwLock` | `(tuple/unit)` | `parking_lot`-kompatibler RwLock über `loom::sync::RwLock`. | `src/sync.rs` |
| `SegmentRef` | `{ /// Art des Segments. pub kind: crate::csg2::Csg2Kind, /// Mandant. pub tenant: contextra_types::TenantId, /// Collection. pub col: contextra_types::CatalogCol… }` | Verweis des Manifests auf eine `CSG2`-Segmentdatei (`WPS-02`, PLAN §3.3). `[slot_lo, slot_hi)` ist der Slot-Bereich, für den die Datei gilt; `blake3_… | `src/manifest/entry.rs` |
| `SieveCacheBackend` | `{ state: RwLock<SieveCacheState>, }` | Trait abstraction for block cache backend implementations. ## Approximative LRU & Lock-Optimized Read Path SSTable block caches store immutable 4KB d… | `src/sstable/block_cache.rs` |
| `SnapshotGuard` | `{ registry: Arc<Inner>, id: RegistrationId, seq_no: u64, tenant: Option<TenantId>, revoked: Arc<AtomicBool>, }` | RAII-Guard (Resource Acquisition Is Initialization) für einen aktiven Lese-Snapshot. Hält einen Snapshot in der [`SnapshotRegistry`] gepinnt, solange… | `src/txn/pins.rs` |
| `SnapshotRegistry` | `{ inner: Arc<Inner>, }` | Zentrale Registrierung für aktive Lese-Snapshots im System. ### Synchronisationsstrategie: - `active`: Ein sortierter `BTreeMap`, geschützt durch ein… | `src/txn/pins.rs` |
| `SnapshotRegistryConfig` | `{ /// Maximale Anzahl gleichzeitig aktiver Snapshots (Default: 100.000). pub max_active_snapshots: usize, /// Maximales Alter eines Snapshots (Default: 60 s, `D-… }` | Konfigurationsoptionen für die [`SnapshotRegistry`]. | `src/txn/pins.rs` |
| `SstableBuilder` | `{ path: PathBuf, tmp_path: PathBuf, file: Option<Box<dyn VfsFile>>, vfs: Arc<dyn Vfs>, block_builder: BlockBuilder, block_size: usize, index: Vec<(Bytes, u64)>,… }` | Erzeugt deterministisch geordnete SSTable-Dateien mit Datenbloecken und Index. | `src/sstable/builder.rs` |
| `SstableMetadata` | `{ pub first_key: Bytes, pub last_key: Bytes, pub file_size: u64, pub min_tx_id: u64, pub max_tx_id: u64, pub min_seq: u64, pub max_seq: u64, }` | Metadata for an SSTable. | `src/sstable/builder.rs` |
| `SstableReader` | `{ pub(super) source: BlockSource, pub(super) index: Vec<(Bytes, u64)>, pub(super) metadata: SstableMetadata, /// Byte offset where the index data begins (= end o… }` | Liest SSTable-Dateien mit Block-Cache und Bloom-Filter-Unterstuetzung. | `src/sstable/reader.rs` |
| `SstableStream` | `{ pub(super) cursor: SstableCursor<Arc<SstableReader>>, pub(super) since_budget: u32, }` | — | `src/sstable/stream.rs` |
| `StagedDocumentManifest` | `{ pub content_hash: [u8; 32], pub chunk_slots: Vec<ChunkSlotRef>, pub source: ManifestSource, pub acl_labels: BTreeSet<String>, pub embedding_fingerprint: Vec<u8… }` | Vorbereitetes Dokument-Manifest vor der Slot-Auflösung durch den Store-Aktor (`G-1`). | `src/record.rs` |
| `StaticKeyMaterialSource` | `{ key_stream: std::sync::Arc<parking_lot::Mutex<Vec<u8>>>, }` | Fixed deterministic key material source for reproducible testing and fault simulation. | `src/key_source.rs` |
| `StoreEnv` | `{ /// Datei- und Verzeichniszugriffe (WAL, SST, Manifest, Erasure). pub io: StoreIo, /// Zeitquelle (Commit-Zeitstempel, Pin-Alter, Sperr-Wartezeit). pub clock:… }` | Dateisystem, Uhr und Zufallsquelle eines Stores. | `src/io_seam/env.rs` |
| `StoreErasureConfig` | `{ /// Ablageverzeichnis für Journal und Pending-Delete-Liste (`<data_dir>/erasure`). pub dir: PathBuf, /// Vorab reservierter Speicherplatz für das Journal (Defa… }` | Konfiguration für den [`StoreErasureKernel`] (§3.1). Besitzt bewusst kein `Default`, da `dir` explizit vom Datenpfad abgeleitet muss. | `src/erasure/mod.rs` |
| `StoreErasureKernel` | `{ cfg: StoreErasureConfig, health: Arc<crate::lsm::health::HealthState>, clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>, deps: OnceLock<StoreDe… }` | Zentraler Erasure-Kernel des `contextra-store` (Ring 1). Implementiert [`ports::ErasureKernel`]. | `src/erasure/mod.rs` |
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
| `WalCheckpoint` | `{ /// Kleinste noch nötige WAL-Segment-ID beim Replay. pub min_replay_seg_id: u32, /// Start-Byte-Offset im ersten zu replienden Segment (`>= MFW5_HEADER_LEN` od… }` | Checkpoint-Anker vor dem Löschen versiegelter WAL-Segmente (`I-12`, `D-81`). | `src/wal/mfw5.rs` |
| `WalFaults` | `(tuple/unit)` | Fault-Regeln einer WAL- bzw. Store-Instanz. Klone teilen sich den Zustand. | `src/wal/fault.rs` |
| `WalSegmentInspection` | `{ /// Segment-ID aus dem Dateinamen bzw. Header. pub seg_id: u32, /// Pfad zur Segmentdatei. pub path: PathBuf, /// Ob das Segment AEAD-verschlüsselt ist. pub en… }` | Diagnose-Ergebnis für ein einzelnes `MFW5`-WAL-Segment (`F1.4`, `wal inspect`). | `src/wal/mfw5.rs` |
| `WalTailLossReport` | `{ /// Betroffene Segment-ID. pub segment: u32, /// Byte-Offset des verworfenen letzten Frames. pub offset: u64, /// Anzahl gesicherter Rohbytes. pub bytes: usize… }` | Verlustbericht über ein abgeschnittenes `Ambiguous`-WAL-Ende (`D-81`, `D-96`). | `src/wal/mfw5.rs` |
| `WorkloadMetrics` | `{ read_count: AtomicU64, write_count: AtomicU64, last_seq_no: AtomicU64, }` | Operational workload metrics captured deterministically without wall-clock time (P28 compliance). All trigger decisions are strictly derived from tra… | `src/compaction/adaptive.rs` |
| `WorkloadMetricsSnapshot` | `{ pub read_count: u64, pub write_count: u64, pub last_seq_no: u64, }` | Point-in-time snapshot of operational workload metrics. | `src/compaction/adaptive.rs` |

### Öffentliche Datentypen — Enums (17)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `Action` | `/// Schreibfehler vor dem ersten Byte; der Aktor vergiftet mit `WriteFailed` (R-4). Fail(ErrorKind), /// Torn Write: nur `bytes` Bytes des Batches erreichen die Datei. PartialWrite { bytes: usize },…` | Wirkung einer Regel. | `src/wal/fault.rs` |
| `BloomHash` | `/// ID 0: BLAKE3-Präfix (nur Lesepfad und explizit geschriebene Altformate). Blake3Legacy, /// ID 1: XXH3-128 (Standard ab V5). #[default] Xxh3_128,` | Hash-Funktion der Bloom-Bits. Persistent als `bloom_hash_id` im SSTable-V5-Footer codiert (`WP-P1r`, `D-41`); V2–V4 verwenden implizit [`BloomHash::B… | `src/sstable/bloom.rs` |
| `ChunkSlotRef` | `/// Bestehender, wiederverwendeter Slot aus der aktuellen Generation (`D-88`). Existing(ChunkSlot), /// Neuer Slot, der vom Store-Aktor für das `i`-te `StagedOp::PutChunk` im selben Batch vergeben wi…` | Referenz auf einen Chunk-Slot in einem vorbereiteten Manifest vor der Slot-Vergabe (`G-1`). | `src/record.rs` |
| `CompactionStrategy` | `/// Standard Size-Tiered Compaction Strategy optimized for write throughput. WriteOptimizedSTCS, /// Aggressive compaction merging more tiers / full LSM to reduce read amplification. ReadOptimizedAgg…` | Compaction strategy variants selected by adaptive planner. | `src/compaction/adaptive.rs` |
| `Csg2Kind` | `/// Vektorsegment (SQ8-Region + f32-Region). Vector = 1, /// Textsegment (Doc-Lengths + Postings). Text = 2, /// Sichtbarkeits-Delta (`(slot, ins_seq, ret_seq)`). Vis = 3,` | Art eines `CSG2`-Segments. | `src/csg2.rs` |
| `IndexOp` | `/// Einfügen eines Dokuments mit Nutzlast (z. B. Einbettungs-Vektoren oder Schlüssel-Werte). Insert { /// Kennung des Dokuments. doc_id: DocId, /// Assoziierte Nutzdaten. data: T, }, /// Entfernen ei…` | Eine im Puffer vorgemerkte Operation auf einem Index. | `src/txn/buffer.rs` |
| `LeaseCheck` | `/// Kein aktives Lease: Datei darf physisch entfernt werden. Clear, /// Mindestens eine Sicherung hält ein Lease: Löschung bleibt `Pending`. PendingBackupLease,` | Ergebnis der Lease-Prüfung vor dem physischen Löschen einer Datei (`W-90`). | `src/file_lease.rs` |
| `ManifestEntry` | `/// A new SSTable file was created and fully fsynced. Add { path: PathBuf, max_tx: u64 }, /// An SSTable file was removed or superseded. Remove { path: PathBuf }, /// A transaction rollback operation…` | An entry in the SSTable manifest log. | `src/manifest/entry.rs` |
| `MetadataScalar` | `Null, Bool(bool), Int(i64), FloatBits(u64), Str(String),` | Kanonisch kodierbarer Metadatenwert ohne JSON-Serialisierung. | `src/record.rs` |
| `PressureLevel` | `Normal, Elevated, // Warnung: System unter Last Critical, // Backpressure aktiv: neue Inserts verlangsamen` | — | `src/system_pressure.rs` |
| `RecoveryPolicy` | `/// Move unknown SSTables into a durable quarantine directory. #[default] Quarantine, /// Abort startup and preserve the unknown files in place. Fail, /// Validate unknown SSTables with the reader an…` | Startup handling for SSTables that are absent from an otherwise valid manifest. | `src/lsm/config.rs` |
| `RegistrationKind` | `/// RAII-geschützter Lese-Snapshot ([`SnapshotGuard`]). Guard, /// Dauerhaft gepinnte Sequenznummer (z. B. für Checkpoints oder Backups). Pin,` | Art einer aktiven Snapshot-Registrierung in der [`SnapshotRegistry`]. # Fehler / # Crash Reiner Aufzählungstyp ohne fehlbare Operationen. | `src/txn/pins.rs` |
| `StorageHealth` | `Healthy, /// Flush oder Segment-Merge scheitert; der Store versucht es erneut. FlushFailing, /// WAL oder Erasure-Journal vergiftet. JournalPoisoned, /// `ReadOnlyDegraded`: Platte voll, nur noch Lös…` | Zustand des Stores. Bei mehreren Ursachen gewinnt die schwerste: `JournalPoisoned` (nur Neustart) vor `DiskFull` vor `FlushFailing`. | `src/lsm/engine.rs` |
| `TxMatch` | `/// Der nächste Append dieser Instanz. Any, /// Der nächste Append, der die Transaktion mit dieser ID enthält. Tx(u64), /// Der n-te Append nach dem Scharfschalten (1-basiert; 0 löst nie aus). Nth(u3…` | Auswahl des Appends, auf den eine Regel wirkt. Für [`Action::FailTruncate`] wird die Auswahl ignoriert: ein Truncate trägt keine Transaktion, die Reg… | `src/wal/fault.rs` |
| `UpsertPlan` | `/// Identischer Inhalt, Fingerprint, Quelle und ACL-Labels -> No-op. NoOp { existing_version: u64 }, /// Inhalt und Fingerprint gleich, nur `source` oder `acl_labels` geändert -> nur `PutManifest`. P…` | Ergebnis der Idempotenz- und Aktualisierungsprüfung beim `upsert` (`D-88` Nr. 5). | `src/record.rs` |
| `ViewFreeze` | `/// Vollstand über [`CommitApplier::freeze_at`] (erster Flush oder neue Kette). Full, /// Nur Änderungen in `(since, cut_seq]` über [`CommitApplier::freeze_delta`]. DeltaSince(CommitSeq),` | Welche Sichten die `FlushBarrier` einfriert (WPS-04). | `src/lsm/actor.rs` |
| `WalTailPolicy` | `/// Rohbytes nach `wal.quarantine/<seg>-<off>.bin` retten, kürzen und in `OpenReport.wal_tail_loss` ausweisen. #[default] Quarantine, /// Fail-stop mit `ContextraError::WalTailAmbiguous` ohne Dateiän…` | Politik für ein mehrdeutiges WAL-Ende (`D-81`, `D-91`, `D-96`). | `src/wal/mfw5.rs` |

### Typ-Aliase (7)

| Alias | Definition | Beschreibung |
|---|---|---|
| `BlockCacheShard` | `type BlockCacheShard= SieveCacheBackend` | — |
| `FreeSpaceProbe` | `type FreeSpaceProbe= dyn Fn(&Path) -> std::io::Result<u64> + Send + Sync` | Liefert den freien Platz in Bytes auf dem Dateisystem, das den Pfad enthält. |
| `MemTableVersion` | `type MemTableVersion= (u64, Bytes, u64)` | One version of a key as stored in the MemTable: `(seq_no incl. TOMBSTONE_BIT, value, tx_id)`. |
| `SlotCount` | `type SlotCount= (ChunkSlot, u32)` | Dokumentlänge oder Posting: `(slot, wert)`. |
| `TermPostings` | `type TermPostings= (String, Vec<SlotCount>)` | Postingliste eines Terms. |
| `VectorEntry` | `type VectorEntry= (ChunkSlot, u32, Vec<f32>)` | Vektoreintrag eines Segments: `(slot, dim, values)`. |
| `VisEntry` | `type VisEntry= (ChunkSlot, CommitSeq, Option<CommitSeq>)` | Sichtbarkeitseintrag: `(slot, ins_seq, ret_seq)`. |

### Konstanten (56)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `ALL_RANKS` | `[u32` | Alle Ränge in aufsteigender Reihenfolge. |
| `BLOCKING_UTIL_CRITICAL` | `f32` | — |
| `BLOCKING_UTIL_ELEVATED` | `f32` | — |
| `BLOCK_CACHE_SHARDS` | `usize` | Sharded block cache: 64 independent shards to reduce contention. Shard selection uses ahash tuple hashing on (file_id, offset). |
| `CHUNK_RECORD_VERSION` | `u8` | Aktuelle Formatversion eines binären Chunk-Datensatzes (`r:{slot}`). |
| `COPY_CHUNK_BYTES` | `usize` | Blockgröße der streamenden Kopie in [`StoreIo::copy_durable`]. |
| `CSG2_DEFAULT_BLOCK_SIZE` | `u32` | Standard-Blockgröße (64 KiB). |
| `CSG2_END_MAGIC` | `&[u8` | Magic-Bytes am Dateiende. |
| `CSG2_FLAG_AEAD` | `u8` | Flag-Bit 0: Blöcke sind AEAD-verschlüsselt. |
| `CSG2_HEADER_LEN` | `usize` | Feste Header-Größe in Bytes. |
| `CSG2_MAGIC` | `&[u8` | Magic-Bytes am Dateianfang. |
| `CSG2_VERSION` | `u8` | Aktuelle Container-Version. v2: Vektor-Nutzlast mit fester Zeilenbreite, Bitmap, SQ8 und f32 (V-1); v1 wird abgelehnt. |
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
| `MAX_KEY_SIZE` | `usize` | Größte Schlüssellänge in Byte; SSTable-Index und -Blöcke speichern die Länge als `u16`. |
| `MAX_MFW5_PAYLOAD_LEN` | `usize` | Maximale Nutzlastgröße je `MFW5`-Frame (64 MiB; begrenzt Streaming-Puffer `I-9`). |
| `MAX_VALUE_SIZE` | `usize` | Größter Wert, den ein **neuer** Commit schreiben darf (15 MiB). Liegt mit Abstand unter der SSTable-Blockgrenze, die jeder ältere Leser durchsetzt. |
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
| `STAGED_MANIFEST_VERSION` | `u8` | Formatversion eines vorbereiteten (slot-losen) Dokument-Manifests in `StagedOp::PutManifest` (`G-1`). Wird vom Store-Aktor vor dem Schreiben des WAL-… |
| `STAGING_ENTRY_OVERHEAD_BYTES` | `usize` | Fester Speicher-Overhead pro gepufferter Operation (32 Bytes). |
| `STORE_CLOSED_MSG` | `&str` | Fehlertext für Schreibzugriffe nach `close()`. |
| `STORE_FORMAT` | `u32` | Verbindlicher Format-Marker ab `V3` (`SPEC §5.1`, `D-92`). |
| `STREAM_READ_CHUNK_BYTES` | `usize` | Größe des Streaming-Lesepuffers (`I-9`: 1 MiB). |
| `WAL_QUEUE_CRITICAL_THRESHOLD` | `usize` | — |
| `WAL_QUEUE_ELEVATED_THRESHOLD` | `usize` | — |

### Öffentliche Funktionen (482)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn add_memtable_bytes(&self, bytes: u64)` | Verbucht Apply-Bytes direkt auf `memtable_used` (z. B. Replay ohne Vorab-Guard). | `src/budget.rs` |
| `pub fn in_flight_used(&self) -> u64` | Aktuell reservierte In-Flight-Bytes im Schreibpfad. | `src/budget.rs` |
| `pub fn max_memory_bytes(&self) -> u64` | Konfiguriertes Gesamtspeicherbudget in Bytes. | `src/budget.rs` |
| `pub fn memtable_used(&self) -> u64` | Aktuell genutzter MemTable-Speicher. | `src/budget.rs` |
| `pub fn new(max_memory_bytes: u64) -> Self` | Erstellt ein neues `BudgetLedger` für `max_memory_bytes`. | `src/budget.rs` |
| `pub fn release_memtable_bytes(&self, bytes: u64)` | Gibt MemTable-Bytes nach Flush frei (sättigend bei `0`). | `src/budget.rs` |
| `pub fn settle_to_memtable(mut self, applied_bytes: u64)` | Löst die Reservierung beim Apply auf und verbucht `applied_bytes`, den tatsächlichen Zuwachs der MemTable. Der Flush gibt MemTable-Größen f… | `src/budget.rs` |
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
| `pub fn blake3_prefix(&self) -> [u8` | Liefert den 8-Byte-BLAKE3-Präfix für `SegmentRef`. | `src/csg2.rs` |
| `pub fn block_count(&self) -> u32` | Anzahl der Blöcke. | `src/csg2.rs` |
| `pub fn decode(data: &[u8], file: &str) -> Result<Self>` | Dekodiert und prüft einen 64-Byte-Header. | `src/csg2.rs` |
| `pub fn decode_csg2_text( bytes: Bytes, file: &str, key_manager: Option<&KeyManager>, ) -> Result<(Csg2Header, Vec<SlotCount>, Vec<TermPostings>)>` | Dekodiert einen `CSG2`-Textcontainer. | `src/csg2.rs` |
| `pub fn decode_csg2_vector( bytes: Bytes, file: &str, key_manager: Option<&KeyManager>, ) -> Result<(Csg2Header, Vec<VectorEntry>)>` | Dekodiert einen `CSG2`-Vektorcontainer zurück in `(ChunkSlot, dim, Vec<f32>)`, aufsteigend nach Slot. Prüft Nutzlastlänge, Bitmap gegen `co… | `src/csg2.rs` |
| `pub fn decode_csg2_vis( bytes: Bytes, file: &str, key_manager: Option<&KeyManager>, ) -> Result<(Csg2Header, Vec<VisEntry>)>` | Dekodiert einen `CSG2`-Vis-Container. | `src/csg2.rs` |
| `pub fn encode(&self) -> [u8` | Serialisiert den Header in exakt 64 Bytes inkl. Header-CRC32. | `src/csg2.rs` |
| `pub fn encode_csg2_container( mut header: Csg2Header, raw_payload: &[u8], key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, [u8` | Kodiert Nutzdaten-Blöcke in einen vollständigen `CSG2`-Container inkl. optionaler AEAD-Verschlüsselung. Gibt `(container_bytes, blake3_pref… | `src/csg2.rs` |
| `pub fn encode_csg2_text( tenant: TenantId, col: CatalogColId, gen: GenerationId, doc_lengths: &[(ChunkSlot, u32)], postings: &[(String, Vec<(ChunkSlot, u32)>)], gated_slots: &BTreeSet<ChunkSlot>, key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, Csg2Hea…` | Kodiert Text-Doc-Lengths und Postings in einen `CSG2`-Textcontainer (beachtet `gated_slots`, `D-99`). | `src/csg2.rs` |
| `pub fn encode_csg2_vector( tenant: TenantId, col: CatalogColId, gen: GenerationId, vectors: &[VectorEntry], gated_slots: &BTreeSet<ChunkSlot>, key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, Csg2Header, [u8` | Kodiert Vektoren eines Deltas in einen `CSG2`-Vektorcontainer (beachtet `gated_slots`, `D-99`). Alle nicht gesperrten Vektoren müssen diese… | `src/csg2.rs` |
| `pub fn encode_csg2_vis( tenant: TenantId, col: CatalogColId, gen: GenerationId, entries: &[(ChunkSlot, CommitSeq, Option<CommitSeq>)], key_manager: Option<&KeyManager>, ) -> Result<(Vec<u8>, Csg2Header, [u8` | Kodiert Sichtbarkeits-Änderungen `(slot, ins_seq, ret_seq)` in einen `CSG2`-Vis-Container. | `src/csg2.rs` |
| `pub fn from_u8(v: u8) -> Option<Self>` | Dekodiert ein Wire-Byte in [`Csg2Kind`]. | `src/csg2.rs` |
| `pub fn header(&self) -> &Csg2Header` | Liefert den geparsten Header. | `src/csg2.rs` |
| `pub fn is_encrypted(&self) -> bool` | Ob die Blöcke AEAD-verschlüsselt sind. | `src/csg2.rs` |
| `pub fn open(bytes: Bytes, file: impl Into<Box<str>>) -> Result<Self>` | Öffnet und prüft Header, Footer und BLAKE3-Hash in O(1) (Blöcke erst bei `read_block`). | `src/csg2.rs` |
| `pub fn read_all_payload(&self, key_manager: Option<&KeyManager>) -> Result<Vec<u8>>` | Liest und prüft alle Blöcke zusammenhängend. | `src/csg2.rs` |
| `pub fn read_block(&self, idx: u32, key_manager: Option<&KeyManager>) -> Result<Bytes>` | Liest und prüft Block `idx` (CRC32 + ggf. AEAD-Entschlüsselung). | `src/csg2.rs` |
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
| `pub async fn any_outstanding(&self, paths: &[PathBuf]) -> bool` | Ob einer der Pfade noch in der Liste steht, also physisch oder per `sync_dir` nicht bestätigt entfernt ist. | `src/erasure/pending.rs` |
| `pub async fn drain_pending(&self) -> Result<u32, ErasureError>` | Versucht, alle aktuell in der Liste stehenden Dateien physisch zu entfernen. | `src/erasure/pending.rs` |
| `pub async fn has_outstanding(&self) -> bool` | Ob noch Einträge auf ihre Löschung warten (`seal` verweigert dann, WPS-06). | `src/erasure/pending.rs` |
| `pub fn leases(&self) -> &Arc<FileLeaseRegistry>` | Register der Sicherungs-Leases, das vor jedem Löschen geprüft wird (`W-90`). | `src/erasure/pending.rs` |
| `pub fn notify_handle(&self) -> Arc<Notify>` | — | `src/erasure/pending.rs` |
| `pub async fn open( io: StoreIo, erasure_dir: &Path, data_dir: PathBuf, retry_limit: u32, ) -> Result<Self, ErasureError>` | Öffnet oder initialisiert die Pending-Delete-Liste. | `src/erasure/pending.rs` |
| `pub async fn remove_after_commit(&self, paths: &[PathBuf]) -> Result<u32, ErasureError>` | Fügt Pfade atomar zur Liste hinzu, löscht sie physisch, synchronisiert das Verzeichnis und entfernt erledigte Pfade wieder aus der Liste (§… | `src/erasure/pending.rs` |
| `pub fn new(deps: StoreDeps, scope: Arc<ResolvedScope>, sealed: Arc<AtomicBool>) -> Self` | — | `src/erasure/purge_lsm.rs` |
| `pub fn new(layer: WitnessLayer, deps: StoreDeps) -> Self` | — | `src/erasure/purge_lsm.rs` |
| `pub fn acquire(self: &Arc<Self>, paths: Vec<PathBuf>) -> FileLeaseGuard` | Belegt ein RAII-Lease für die angegebenen Dateipfade. Beim `Drop` des zurückgegebenen [`FileLeaseGuard`] werden alle Pfade automatisch frei… | `src/file_lease.rs` |
| `pub fn active_path_count(&self) -> usize` | Anzahl aktuell geleaseder eindeutiger Pfade. | `src/file_lease.rs` |
| `pub fn check_erase(&self, path: &Path) -> LeaseCheck` | Prüft vor einem `erase`-Purge, ob `path` gelöscht werden darf oder `Pending` bleibt (`W-90`). | `src/file_lease.rs` |
| `pub fn is_leased(&self, path: &Path) -> bool` | Prüft, ob für `path` aktuell ein Sicherungs-Lease aktiv ist. | `src/file_lease.rs` |
| `pub fn new() -> Self` | Erzeugt ein leeres Lease-Register. | `src/file_lease.rs` |
| `pub fn paths(&self) -> &[PathBuf]` | Die durch dieses Lease geschützten Pfade. | `src/file_lease.rs` |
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
| `pub async fn flush_barrier(&self, views: ViewFreeze) -> Result<FlushBarrierSnapshot>` | Synchronisiert eine `FlushBarrier` durch WAL-Writer -> Applier (`V4`, `D-80`). | `src/lsm/actor.rs` |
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
| `pub fn file_leases(&self) -> Arc<crate::file_lease::FileLeaseRegistry>` | Register der Sicherungs-Leases (`W-90`). Eine Sicherung hält je gelesener Datei einen [`crate::file_lease::FileLeaseGuard`]; Löschungen die… | `src/lsm/engine.rs` |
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
| `pub fn failed_segment_merges(&self) -> u64` | Fehlgeschlagene Merge-Läufe seit dem Start (Fehler werden nicht verschluckt, `Q8`). | `src/lsm/flush.rs` |
| `pub async fn force_flush(&self) -> Result<()>` | — | `src/lsm/flush.rs` |
| `pub async fn force_segment_merge(&self) -> Result<u64>` | Führt zu lange Segmentketten sofort zusammen (derselbe Pfad wie der Hintergrund-Job). Liefert die Zahl ersetzter Fenster. Für Tests und War… | `src/lsm/flush.rs` |
| `pub async fn maybe_compact(&self) -> Result<bool>` | Evaluates whether compaction should run and performs it if needed. Uses the persistent CompactionEngine instance to maintain a stable count… | `src/lsm/flush.rs` |
| `pub fn merged_segment_windows(&self) -> u64` | Anzahl ersetzter Merge-Fenster seit dem Start (Zähler für `T-FLUSH-2`). | `src/lsm/flush.rs` |
| `pub fn set_segment_merge_paused(&self, paused: bool)` | Pausiert bzw. startet den Merge-Job (Test-Naht für `T-FLUSH-2`). | `src/lsm/flush.rs` |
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
| `pub async fn compact_collection( &self, tenant: TenantId, col: CatalogColId, ) -> Result<CompactCollectionReport>` | Verdichtet die Datensätze einer Collection in die nächste Generation (WPS-10). Nur Datensätze, die ein Manifest referenziert, wandern mit;… | `src/lsm/ops/cutover.rs` |
| `pub async fn new(config: LsmConfig) -> Result<Self>` | — | `src/lsm/recovery.rs` |
| `pub async fn new_with_merge_operator( config: LsmConfig, merge_operator: Option<Arc<dyn MergeOperator>>, ) -> Result<Self>` | — | `src/lsm/recovery.rs` |
| `pub async fn new_with_recovery_policy( config: LsmConfig, recovery_policy: super::config::RecoveryPolicy, ) -> Result<Self>` | — | `src/lsm/recovery.rs` |
| `pub async fn open_with_recovery_policy( config: LsmConfig, recovery_policy: super::config::RecoveryPolicy, ) -> Result<Self>` | — | `src/lsm/recovery.rs` |
| `pub async fn point_lookup_metrics(&self, key: &[u8]) -> (usize, usize, usize, usize, bool)` | Evaluates detailed traversal metrics (evaluated_sstables, bloom_passes, range_passes, block_reads, found) for point lookups. | `src/lsm/scan.rs` |
| `pub fn derive_doc_id(key: &[u8]) -> DocId` | — | `src/lsm/validate.rs` |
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
| `pub fn decode(data: &[u8]) -> Result<Self>` | Dekodiert ein vorbereitetes Manifest fail-closed. | `src/record.rs` |
| `pub fn decode_catalog_key(key: &[u8]) -> Option<(TenantId, contextra_types::CollectionName)>` | — | `src/record.rs` |
| `pub fn decode_manifest_key(key: &[u8]) -> Option<(TenantId, CatalogColId, DocKey)>` | Dekodiert einen physischen Manifestschlüssel `t:{tenant}:c:{col_id}:dm:{doc_key}`. | `src/record.rs` |
| `pub fn decode_record_key(key: &[u8]) -> Option<(TenantId, CatalogColId, GenerationId, ChunkSlot)>` | Dekodiert einen physischen Datensatzschlüssel `t:{tenant}:c:{col_id}:g:{gen}:r:{slot_be32}`. | `src/record.rs` |
| `pub fn encode(&self) -> Result<Vec<u8>>` | Kanonische binäre Kodierung (`version | flags | chunk_index | doc_key | section_id | sorted metadata | text`). | `src/record.rs` |
| `pub fn encode(&self) -> Result<Vec<u8>>` | Kanonische binäre Kodierung eines Dokument-Manifests (`D-49`, `D-88`). | `src/record.rs` |
| `pub fn encode(&self) -> Result<Vec<u8>>` | Kanonische binäre Kodierung eines vorbereiteten Manifests (`G-1`). | `src/record.rs` |
| `pub fn manifest_key(tenant: TenantId, col_id: CatalogColId, doc_key: &DocKey) -> Bytes` | Baut den physischen Manifestschlüssel `t:{tenant}:c:{col_id}:dm:{doc_key}` (`I-15`). | `src/record.rs` |
| `pub fn manifest_prefix(tenant: TenantId, col_id: CatalogColId) -> Vec<u8>` | Präfix aller Dokument-Manifeste einer Collection: `t:{tenant}:c:{col_id}:dm:`. | `src/record.rs` |
| `pub fn record_key( tenant: TenantId, col_id: CatalogColId, gen: GenerationId, slot: ChunkSlot, ) -> Bytes` | Baut den physischen Datensatzschlüssel `t:{tenant}:c:{col_id}:g:{gen}:r:{slot_be32}` (`I-15`). | `src/record.rs` |
| `pub fn record_prefix(tenant: TenantId, col_id: CatalogColId, gen: GenerationId) -> Vec<u8>` | Präfix aller Chunk-Datensätze einer Collection-Generation: `t:{tenant}:c:{col_id}:g:{gen}:r:`. | `src/record.rs` |
| `pub fn resolve( self, tenant: TenantId, col: CatalogColId, gen: GenerationId, assigned_chunks: &[(TenantId, CatalogColId, ChunkSlot)], ) -> Result<DocumentManifest>` | Löst alle `ChunkSlotRef::New(i)` gegen die im selben Batch vergebenen Slots auf (`G-1`). | `src/record.rs` |
| `pub fn wal_op_key(op: &contextra_ports::WalOp) -> Option<Bytes>` | Physischer Schlüssel, den eine WAL-Operation schreibt oder (bei `Retire`) betrifft; `PutVector` hat keinen eigenen Schlüssel. | `src/record.rs` |
| `pub fn capacity_bytes(&self) -> usize` | Gesamtkapazität aller Shards in Bytes (Obergrenze von [`Self::current_bytes`]). | `src/sstable/block_cache.rs` |
| `pub fn contains(&self, file_id: u64, offset: u64) -> bool` | — | `src/sstable/block_cache.rs` |
| `pub fn create_block_cache(capacity_mb: usize) -> Arc<BlockCache>` | Creates a new block cache instance with default shard count. Capacity is in MB (assuming 4KB blocks). | `src/sstable/block_cache.rs` |
| `pub fn create_block_cache_with_shards(capacity_mb: usize, num_shards: usize) -> Arc<BlockCache>` | Creates a new block cache instance with configurable shard count. Capacity is in MB. Die Gesamtkapazität ist genau `capacity_mb` (gleich au… | `src/sstable/block_cache.rs` |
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
| `pub fn lock(&self) -> MutexGuard<'_, T>` | Sperrt den Mutex; Poisoning wird wie bei `parking_lot` ignoriert. | `src/sync.rs` |
| `pub fn new(value: T) -> Self` | Neuer Mutex (unter Loom nicht `const`). | `src/sync.rs` |
| `pub fn new(value: T) -> Self` | Neuer RwLock (unter Loom nicht `const`). | `src/sync.rs` |
| `pub fn read(&self) -> RwLockReadGuard<'_, T>` | Lesesperre. | `src/sync.rs` |
| `pub fn try_lock(&self) -> Option<MutexGuard<'_, T>>` | Sperrt ohne zu blockieren. | `src/sync.rs` |
| `pub fn try_read(&self) -> Option<RwLockReadGuard<'_, T>>` | Lesesperre ohne Blockieren. | `src/sync.rs` |
| `pub fn try_write(&self) -> Option<RwLockWriteGuard<'_, T>>` | Schreibsperre ohne Blockieren. | `src/sync.rs` |
| `pub fn write(&self) -> RwLockWriteGuard<'_, T>` | Schreibsperre. | `src/sync.rs` |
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
| `pub fn commit_seq(&self) -> contextra_types::CommitSeq` | Typisierte `CommitSeq` dieses Snapshots. `seq_no` stammt aus `visible_seq`, das nur mit `CommitSeq`s aus WAL-Frames veröffentlicht wird; di… | `src/txn/pins.rs` |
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
| `pub fn fuzz_inspect_frame_slice( buf: &[u8], header: Mfw5Header, frame_offset: u64, prev_tag: &[u8; 16], key_manager: Option<&KeyManager>, )` | Fuzzing-Einstiegspunkt für `inspect_frame_slice` (`SPEC-HO` Schritt 19). Nur unter `feature = "test-hooks"` aktiv; verändert das Release-AP… | `src/wal/mfw5.rs` |
| `pub fn inspect_wal_dir( io: &crate::io_seam::StoreIo, dir: &Path, key_manager: Option<&Arc<KeyManager>>, ) -> Result<Vec<WalSegmentInspection>>` | Prüft alle `MFW5`-WAL-Segmente im Verzeichnis rein lesend ohne Dateien zu verändern (`F1.4`). | `src/wal/mfw5.rs` |
| `pub fn list_mfw5_segments(io: &crate::io_seam::StoreIo, dir: &Path) -> Result<Vec<(u32, PathBuf)>>` | Listet alle `MFW5`-Segmente (`wal_<seg_id>.wal`) deterministisch sortiert nach `seg_id`. | `src/wal/mfw5.rs` |
| `pub fn next_batch(&mut self) -> Result<Option<DurableBatch>>` | Liefert den nächsten gültigen [`DurableBatch`] oder `None` am Segment-Ende. | `src/wal/mfw5.rs` |
| `pub fn open( io: &crate::io_seam::StoreIo, seg_path: &Path, quarantine_dir: &Path, key_manager: Option<&Arc<KeyManager>>, tail_policy: WalTailPolicy, durability_mode: DurabilityMode, min_expected_seq: CommitSeq, initial_prev_tag: [u8; 16], ) -> Result<Self>` | Öffnet ein `MFW5`-Segment und prüft Header sowie Verschlüsselungspflicht. | `src/wal/mfw5.rs` |
| `pub fn repair_wal_dir( io: &crate::io_seam::StoreIo, dir: &Path, quarantine_dir: &Path, key_manager: Option<&Arc<KeyManager>>, policy: WalTailPolicy, ) -> Result<Vec<Mfw5ReplayReport>>` | Repariert alle `MFW5`-WAL-Segmente im Verzeichnis gemäß `WalTailPolicy` (`F1.4`, `wal repair`). Abgerissene Tails (`Torn`) werden sauber ge… | `src/wal/mfw5.rs` |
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
| **Externe Abhängigkeiten (Auswahl)** | `blake3`, `serde`, `serde_json`, `tokio`, `tracing` |

### Architekturbeschreibung

# `contextra-checkpoint` (Ring 1)  Sicherung und Wiederherstellung eines Stores (Zielbild: `PLAN.md` §5, SPEC §6.7).  Übergangsstand nach PLAN-Schritt 3: Das logische Zurückrollen (`rollback_to_tx`), `CheckpointGuard`/`PinGuard` und die Orphan-Registry sind entfernt (Befunde CK-1, CK-2, CK-3, CK-6; Produktentscheidung RF-5 „behalten, umbauen“). Auf dem append-only `MFW5`-WAL konnte ein Zurückrollen unter die aktuelle `CommitSeq` nie gelingen.  Verbleibend bis Schritt 5: [`CheckpointManifest`]/[`CheckpointMeta`] und der Hardlink-Klon (CK-4), die dort durch `backup`/`restore` über einen `BackupSource`-Port und `contextra-sys` ersetzt werden.

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub use hardlink_cloner::{ CheckpointHardlinkCloner, DefaultHardlinkCloner, HardlinkCloneResult, SnapshotPinner, };
pub use manifest::CheckpointManifest;
pub use meta::CheckpointMeta;
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `fault-injection` | `[]` |

### Schnittstellen — Public Traits (2)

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

**`SnapshotPinner`** — *Trait zur Abstraktion von Snapshot-Pinning-Mechanismen während des SSTable-Klonens.* (`src/hardlink_cloner.rs`)

```rust
pub trait SnapshotPinner : Send + Sync {
/// Pinnt eine Sequenznummer und liefert einen RAII-Guard zurück.
    fn pin_seq_no(&self, seq_no: u64) -> Box<dyn std::any::Any + Send + Sync>;
}
```

### Öffentliche Datentypen — Structs (4)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `CheckpointManifest` | `{ pub meta: CheckpointMeta, pub components: Vec<String>, pub checksum: String, }` | Kryptografisch gesichertes Manifest eines gespeicherten Checkpoints. # Zweck Bindet Metadaten (`CheckpointMeta`) und zugehörige Komponenten-Dateien (… | `src/manifest.rs` |
| `CheckpointMeta` | `{ pub name: String, pub collection_id: String, pub seq_no: u64, pub tx_id: TxId, pub metadata: serde_json::Value, pub created_at: u64, }` | Metadaten für einen persistenten, benannten Checkpoint. # Zweck Speichert alle Identifikations-, Versions- und Audit-Informationen zu einem Snapshot… | `src/meta.rs` |
| `DefaultHardlinkCloner` | `(tuple/unit)` | Produktive Implementierung von [`CheckpointHardlinkCloner`]. Führt die Dateisystem-Operationen im Blocking-Pool aus. | `src/hardlink_cloner.rs` |
| `HardlinkCloneResult` | `{ /// Die gepinnte und geklonte Quell-Sequenznummer. pub source_seq_no: u64, /// Liste der Zielpfade, die als Hardlinks oder Kopien erzeugt wurden. pub linked_fi… }` | Ergebnisstruktur einer durchgeführten Hardlink-Klon-Operation für SSTables. # Zweck Liefert dem Aufrufer die Sequenznummer sowie die Liste aller erfo… | `src/hardlink_cloner.rs` |

### Öffentliche Funktionen (5)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn new() -> Self` | Erzeugt eine neue Instanz von [`DefaultHardlinkCloner`]. | `src/hardlink_cloner.rs` |
| `pub fn new(meta: CheckpointMeta, components: Vec<String>) -> Result<Self>` | Erzeugt ein neues [`CheckpointManifest`] und berechnet die BLAKE3-Prüfsumme. # Vorbedingungen - `meta.name` und `meta.collection_id` müssen… | `src/manifest.rs` |
| `pub fn verify(&self) -> Result<()>` | Verifiziert die Integrität des Manifests anhand der gespeicherten Prüfsumme. # Ablauf von `verify`: 1. Tupel `(&self.meta, &self.components… | `src/manifest.rs` |
| `pub fn into_workflow_state(&self) -> WorkflowState` | Konvertiert die Metadaten in einen [`WorkflowState`]. # Kompatibilität Behält `&self` für Rückwärtskompatibilität mit externen Aufrufern be… | `src/meta.rs` |
| `pub fn to_workflow_state(&self) -> WorkflowState` | Konvertiert die Metadaten in einen [`WorkflowState`]. # Ablauf: 1. Transaktions-ID aus `tx_id` übernehmen. 2. Deterministic Hash aus der Se… | `src/meta.rs` |


---

## `contextra-engine`

| Attribut | Wert |
|---|---|
| **Ring** | 3 — Ring 3 — Orchestration & Cognition |
| **Status** | In Migration |
| **Zweck** | Collection-LSM-Anbindung, Multi-Index-Pläne und Schreibtransaktionen. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-crypto`, `contextra-ports`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector` |
| **Externe Abhängigkeiten (Auswahl)** | `blake3`, `bytes`, `parking_lot`, `rayon`, `roaring`, `serde`, `serde_json`, `tokio`, `tracing` |

### Architekturbeschreibung

# Modul: lib.rs  **Zweck:** Zentrale Engine-Fassade (Ring 3, Klasse C).  Implementiert den Zielpfad gemäß MSA v5.0 (`SPEC §4–§8`): - `commit/`: Dokumentoperationen über genau ein `submit_commit` (`AP-2`) - `apply/`: `EngineApplier` mit lock-freier `VisTable` und RAM-Sichten (`AP-3`) - `search/`: `QueryScope`, parallele Signale (`rayon::join`), `fuse_weighted`, einmalige Hydration (`hydrate_once`), `SUPERSEDES` (`AP-5`…`AP-7`) - `packer/`: deterministischer Kontext-Packer `recall` (`AP-12`) - `erasure/`: G1-Gate `ErasureGate` und `EraseTarget` (`AP-13`)

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod apply;
pub mod search;
pub use apply::EngineApplier;
pub use collection::{ BulkOutcome, CollectionHandle, ErasureMarks, ExplainResponse, LoadedDocument, SearchQuery, SearchResponse, };
pub use commit::{DocumentWrite, ExpectedVersion, IngestChunk, WriteOutcome};
pub use contextra_store::lsm::DurabilityMode;
pub use contextra_store::record::{ ChunkRecord, DocumentManifest, ManifestSource, MetadataScalar, RecordFlags, };
pub use engine::{Engine, EngineConfig};
pub use erasure::{EraseOutcome, EraseStage, EraseTarget, ErasureConfig, ErasureGate};
pub use packer::{PackCandidate, PackOrder, RecallContext, RecallEvidence, RecallOptions};
pub use search::{ DegradePolicy, FusedHit, HydratedHit, Principal, QueryScope, ScopeOpts, SignalHit, };
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `test-utils` | `[]` |

### Öffentliche Datentypen — Structs (27)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `BulkOutcome` | `{ pub committed: usize, pub unchanged: usize, pub failed: Vec<(DocKey, ContextraError)>, }` | Ergebnis eines Bulk-Upserts (`AP-11`, `SPEC-HO A5`). | `src/collection/mod.rs` |
| `CollectionHandle` | `{ pub(crate) tenant: TenantId, pub(crate) col: CatalogColId, pub(crate) name: CollectionName, pub(crate) expected_dim: u32, pub(crate) storage: Arc<LsmStorage>,… }` | Handle für alle Fachoperationen auf einer Collection. | `src/collection/mod.rs` |
| `DocumentWrite` | `{ pub collection: CollectionName, pub doc_key: DocKey, pub chunks: Vec<IngestChunk>, pub source: ManifestSource, pub acl_labels: BTreeSet<Box<str>>, pub expected… }` | Eingabe für einen atomaren Dokument-Schreibvorgang (`insert` / `upsert`). | `src/commit/mod.rs` |
| `Engine` | `{ storage: Arc<LsmStorage>, applier: Arc<EngineApplier>, erasure_gate: Arc<ErasureGate>, erasure_config: ErasureConfig, install_key: Arc<InstallKey>, }` | Zentrale Contextra-Engine (Ring 3, Klasse C). | `src/engine.rs` |
| `EngineApplier` | `{ views: RwLock<BTreeMap<(TenantId, CatalogColId), Arc<CollectionView>>>, applied_seq: AtomicU64, }` | Engine-Applier, der alle dauerhaften WAL-Batches in die RAM-Sichten übernimmt. | `src/apply/mod.rs` |
| `EngineConfig` | `{ pub lsm: LsmConfig, pub erasure: ErasureConfig, }` | Konfiguration der `Engine`. | `src/engine.rs` |
| `EraseOutcome` | `{ /// Erreichte Löschstufe (`D-101`). pub stage: EraseStage, /// Anzahl der gesperrten bzw. entfernten Chunk-Slots. pub affected_slots: usize, }` | Ergebnis einer Löschoperation. | `src/erasure/mod.rs` |
| `ErasureConfig` | `{ /// Schwellwert für den Anteil retired Slots, ab dem `compact()` ausgelöst wird (`D-95`). pub compact_retired_ratio: f64, }` | Konfiguration der Löschkette auf Engine-Seite. | `src/erasure/mod.rs` |
| `ErasureGate` | `{ blocked: RwLock<BTreeMap<GateKey, RoaringBitmap>>, }` | G1-Sperr-Gate: hält je `(TenantId, CatalogColId, GenerationId)` die sofort unsichtbaren Slots. Ein über `block_slots` gesperrter Slot wird bei jedem… | `src/erasure/mod.rs` |
| `ErasureMarks` | `{ long_needles: BTreeSet<Vec<u8>>, short_needles: BTreeSet<Vec<u8>>, empty_count: usize, }` | Opake Inhaltsmarken für den Plattenscan nach einer physischen Löschung (`SPEC-HO A1a`). Gewährt keinen Zugriff auf Klartext-Inhalte der gelöschten Ch… | `src/collection/purge.rs` |
| `ExplainResponse` | `{ pub seq: CommitSeq, pub doc_key: DocKey, pub version: u64, pub visible_slots: Vec<ChunkSlot>, pub total_slots: usize, }` | Erklärung zu einem Dokument im aktuellen `QueryScope` (`explain`). | `src/collection/mod.rs` |
| `FusedHit` | `{ pub slot: ChunkSlot, pub score: f64, }` | Ein fusionierter Treffer nach `fuse_weighted`. | `src/search/fusion.rs` |
| `HydratedHit` | `{ pub slot: ChunkSlot, pub doc_key: DocKey, pub chunk_index: u32, pub text: String, pub score: f64, pub taint: bool, pub section_id: String, /// Quell-URI aus de… }` | Hydratisierter Suchtreffer nach Fusion und ACL-Zweitprüfung. | `src/search/hydrate.rs` |
| `IngestChunk` | `{ pub chunk_index: u32, pub section_id: String, pub text: String, pub vector: Option<Vec<f32>>, pub metadata: BTreeMap<String, MetadataScalar>, pub flags: Record… }` | Einzelner vorbereiteter Chunk eines Dokuments (ohne Slot-Vergabe). | `src/commit/mod.rs` |
| `LoadedDocument` | `{ pub doc_key: DocKey, pub version: u64, pub chunks: Vec<ChunkRecord>, pub manifest: DocumentManifest, }` | Geladenes Dokument über `CollectionHandle::get`. | `src/collection/mod.rs` |
| `PackCandidate` | `{ pub doc_key: DocKey, pub chunk_index: u32, pub text: String, pub source: String, pub page: Option<u32>, pub heading_path: Vec<String>, pub score: f64, pub tain… }` | Eingabekandidat für den Kontext-Packer. | `src/packer/mod.rs` |
| `Principal` | `{ /// Mandant des Aufrufers. pub tenant: TenantId, /// ACL-Labels, die der Aufrufer besitzt. pub labels: BTreeSet<Box<str>>, }` | Identität und ACL-Labels eines Aufrufers (`D-54`). | `src/search/scope.rs` |
| `QueryScope` | `{ pub(crate) seq: CommitSeq, pub(crate) tenant: TenantId, pub(crate) allowed: RoaringBitmap, pub(crate) exclude_tainted: bool, pub(crate) view: Arc<CollectionVie… }` | Einziger Lese-Eingang für alle Signale, Direktzugriffe (`get`, `explain`, `export`) und die Hydration (`I-ENG-2`). Bewusst nicht `Clone`. | `src/search/scope.rs` |
| `RecallContext` | `{ /// Gerenderter Kontext mit kollisionsfreien Markern. pub context: String, /// Belegliste in Ausgabereihenfolge. pub evidence: Vec<RecallEvidence>, /// Verbrau… }` | Ergebnis des Kontext-Packers `recall`. | `src/packer/mod.rs` |
| `RecallEvidence` | `{ pub handle: String, pub doc_key: DocKey, pub chunk_index: u32, pub source: String, pub page: Option<u32>, pub heading_path: Vec<String>, pub score: f64, pub ta… }` | Belegeintrag für einen gepackten Block. | `src/packer/mod.rs` |
| `RecallOptions` | `{ /// Maximale Token-Anzahl im Ausgabekontext. pub budget_tokens: usize, /// Anzahl der abzurufenden Kandidaten (Standard: `50`). pub candidate_k: usize, /// Max… }` | Optionen für den Kontext-Packer `recall`. | `src/packer/mod.rs` |
| `ScopeOpts` | `{ /// Tainted Chunks ausschließen (Standard: `true`). pub exclude_tainted: bool, }` | Optionen für den Aufbau eines `QueryScope`. | `src/search/scope.rs` |
| `SearchQuery` | `{ pub vector: Option<Vec<f32>>, pub text: Option<String>, pub k: usize, pub principal: Principal, pub scope_opts: ScopeOpts, pub degrade_policy: DegradePolicy, p… }` | Parameter für eine Hybrid-Suche über `CollectionHandle::search`. | `src/collection/mod.rs` |
| `SearchResponse` | `{ pub seq: CommitSeq, pub hits: Vec<HydratedHit>, pub degraded: bool, }` | Ergebnis einer Hybrid-Suche. | `src/collection/mod.rs` |
| `SignalHit` | `{ pub slot: ChunkSlot, pub score: f64, }` | Ein einzelner Signaltreffer vor der Fusion. | `src/search/fusion.rs` |
| `SignalOutput` | `{ pub hits: Vec<SignalHit>, pub degraded: bool, }` | Ergebnis eines einzelnen Signallaufs. | `src/search/signals.rs` |
| `WeightedSignal` | `{ pub weight: f64, pub hits: &'a [SignalHit], }` | Eine gewichtete Trefferliste eines Signals (nach absteigendem Score sortiert). | `src/search/fusion.rs` |

### Öffentliche Datentypen — Enums (6)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `DegradePolicy` | `/// Standard: verfügbare Signale nutzen und `degraded = true` melden. #[default] BestEffortDegrade, /// Sofortiger Fehler bei jedem ausgefallenen Signal. FailFast, /// Primärsignal (Vektor) muss verf…` | Degradationspolitik bei fehlendem oder unvollständigem Signal (`SPEC §8.4`). | `src/search/signals.rs` |
| `EraseStage` | `/// `Retire` (und bei Dokumenten `DeleteManifest`) ist dauerhaft committed: ab der /// `CommitSeq` unsichtbar, die Bytes liegen noch auf der Platte. Retired, /// Für alle Lesewege unsichtbar, auch fü…` | Erreichte Stufe einer Löschoperation (`D-101`, SPEC §5.5 Nr. 6). Jede Stufe ist dauerhaft, bevor sie gemeldet wird. | `src/erasure/mod.rs` |
| `EraseTarget` | `/// Löscht alle Chunks eines Dokuments (aufgelöst über das Manifest). Document { doc_key: DocKey }, /// Löscht explizit benannte Chunk-Slots. Höchstens bis `Gated`; für `Purged` fehlt im /// Löschker…` | Ziel einer Löschoperation auf Engine-Seite. | `src/erasure/mod.rs` |
| `ExpectedVersion` | `/// Liest die aktuelle Version unter Pin und setzt sie als FCW-Bedingung; kein stilles Retry. Any, /// Dokument darf noch nicht existieren (`insert`). Absent, /// Dokument muss genau diese Version tr…` | Erwartete Dokumentversion für optimistische Nebenläufigkeitskontrolle (FCW, `ST-36`). | `src/commit/mod.rs` |
| `PackOrder` | `/// Stabile Ordnung nach `(doc_key, chunk_index)`. #[default] StableFirst, /// Höchstbewertete Blöcke an Anfang und Ende (Lost-in-the-Middle-Mitigation). EdgesFirst,` | Sortierstrategie für die finale Anordnung im gepackten Kontext. | `src/packer/mod.rs` |
| `WriteOutcome` | `/// Atomar im WAL festgeschrieben und über den Applier sichtbar. Committed { seq: CommitSeq, version: u64 }, /// Inhalt, Fingerprint, Quelle und ACL unverändert (`UpsertPlan::NoOp`). Unchanged { vers…` | Ergebnis eines Dokument-Schreibvorgangs. | `src/commit/mod.rs` |

### Konstanten (14)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `BACKPRESSURE_LEVEL` | `&str` | Metric name for system backpressure level gauge readings (0.0 = Normal, 1.0 = Elevated, 2.0 = Critical). |
| `CHECKPOINT_DURATION` | `&str` | Metric name for checkpoint operation duration histogram observations. |
| `COMMIT_LATENCY` | `&str` | Metric name for engine commit latency histogram observations. |
| `DEFAULT_TERTIARY_WEIGHT` | `f64` | Standardgewicht für ein optionales Tertiärsignal. |
| `DEFAULT_TEXT_WEIGHT` | `f64` | Standardgewicht für das Sekundärsignal (Text / BM25). |
| `DEFAULT_VECTOR_WEIGHT` | `f64` | Standardgewicht für das Primärsignal (Vektor). |
| `INSERT_LATENCY` | `&str` | Metric name for document insert operation duration histogram observations. |
| `MAX_ACL_LABELS` | `usize` | Maximal zulässige Anzahl an ACL-Labels je Dokument (`SPEC §5.1`, `D-54`). |
| `REAPER_DOCS_REAPED` | `&str` | Metric name for expired or decayed document reaper count observations. |
| `REBUILD_DURATION` | `&str` | Metric name for index rebuild duration histogram observations. |
| `RRF_K` | `f64` | Zentrale RRF-Konstante (`SPEC §8.3`). |
| `SEARCH_LATENCY_GRAPH` | `&str` | Reserved metric name for graph signal search latency observations. |
| `SEARCH_LATENCY_TEXT` | `&str` | Reserved metric name for text signal search latency observations. |
| `SEARCH_LATENCY_VECTOR` | `&str` | Reserved metric name for vector signal search latency observations. |

### Öffentliche Funktionen (68)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn applied_seq(&self) -> CommitSeq` | Höchste vollständig angewendete Commit-Sequenz. | `src/apply/mod.rs` |
| `pub fn new() -> Self` | — | `src/apply/mod.rs` |
| `pub async fn bulk_upsert(&self, writes: Vec<DocumentWrite>) -> BulkOutcome` | Bulk-Upsert (`AP-11`): Folge von Einzel-Dokument-Commits (Atomarität bleibt je Dokument; Wiederaufnahme über `content_hash`-Idempotenz). | `src/collection/mod.rs` |
| `pub fn col_id(&self) -> CatalogColId` | Liefert die `CatalogColId` dieser Collection. | `src/collection/mod.rs` |
| `pub async fn compact_if_due(&self) -> Result<bool>` | Verdichtet die Collection, sobald `compaction_due()` erreicht ist (`D-95`). Liefert `Ok(true)`, wenn verdichtet wurde, `Ok(false)`, wenn ke… | `src/collection/mod.rs` |
| `pub fn compaction_due(&self) -> bool` | `true`, wenn der Schwellwert `ErasureConfig::compact_retired_ratio` erreicht ist (`D-95`). | `src/collection/mod.rs` |
| `pub async fn delete( &self, doc_key: &DocKey, expected_version: ExpectedVersion, ) -> Result<CommitSeq>` | Löscht ein Dokument atomar: `Retire` je `chunk_slot` + `DeleteManifest{expected_version}`. | `src/collection/mod.rs` |
| `pub fn dimension(&self) -> u32` | Gebundene Vektordimension; `0` heißt reine Text-Collection. | `src/collection/mod.rs` |
| `pub async fn erase(&self, target: EraseTarget, level: AwaitLevel) -> Result<EraseOutcome>` | Löscht ein Dokument oder einzelne Slots bis zur Stufe `level` (SPEC §5.5, `D-101`). 1. `Retire` (+ `DeleteManifest`) als **ein** Commit; da… | `src/collection/mod.rs` |
| `pub fn explain( &self, doc_key: &DocKey, principal: &Principal, opts: ScopeOpts, ) -> Result<ExplainResponse>` | Erklärt die Sichtbarkeit eines Dokuments im aktuellen `QueryScope`. Unsichtbare Dokumente liefern `NotFound` (`W-121`). | `src/collection/mod.rs` |
| `pub async fn get( &self, doc_key: &DocKey, principal: &Principal, opts: ScopeOpts, ) -> Result<LoadedDocument>` | Liest ein Dokument über einen `QueryScope`. Ein für den Principal unsichtbares Dokument liefert `NotFound` (kein Existenz-Leak, `W-121`). | `src/collection/mod.rs` |
| `pub async fn insert(&self, mut write: DocumentWrite) -> Result<WriteOutcome>` | Fügt ein neues Dokument ein (`ExpectedVersion::Absent`, genau ein `submit_commit`). | `src/collection/mod.rs` |
| `pub fn name(&self) -> &CollectionName` | Liefert den Namen dieser Collection. | `src/collection/mod.rs` |
| `pub fn new(tenant: TenantId, k: usize) -> Self` | Erzeugt eine Standard-Suchanfrage für einen Mandanten. | `src/collection/mod.rs` |
| `pub async fn recall( &self, mut query: SearchQuery, opts: RecallOptions, ) -> Result<RecallContext>` | Kontext-Packer `recall`: ruft `candidate_k` Treffer über `search` ab und packt sie deterministisch mit `pack_recall` (`SPEC §8.6`, `D-123`). | `src/collection/mod.rs` |
| `pub async fn reembed_bind_fingerprint( &self, new_dim: u32, new_fingerprint_bytes: Vec<u8>, ) -> Result<CommitSeq>` | Atomares Umschalten des Embedding-Fingerprints (`AP-11`, `W-93`). | `src/collection/mod.rs` |
| `pub fn retired_ratio(&self) -> f64` | Anteil der retirten Slots in der aktuellen Generation (`D-95`). | `src/collection/mod.rs` |
| `pub async fn search(&self, query: SearchQuery) -> Result<SearchResponse>` | Führt die Hybrid-Suche über genau einen `QueryScope` aus: Pin → Scope → `rayon::join(Vector, Text)` → `fuse_weighted` → 1× `hydrate_once`. | `src/collection/mod.rs` |
| `pub fn sources(&self, principal: &Principal) -> Result<Vec<(DocKey, ManifestSource)>>` | Alle für `principal` sichtbaren Dokumente mit ihrer Herkunft, nach Schlüssel sortiert. | `src/collection/mod.rs` |
| `pub fn tenant(&self) -> TenantId` | Liefert den Mandanten dieser Collection. | `src/collection/mod.rs` |
| `pub async fn upsert(&self, write: DocumentWrite) -> Result<WriteOutcome>` | Fügt ein Dokument ein oder aktualisiert es über `UpsertPlan` (`D-88`, genau ein `submit_commit`). | `src/collection/mod.rs` |
| `pub fn vector_index_idle(&self) -> bool` | `true`, wenn der Hintergrundaufbau des Vektorindex weder läuft noch fällig ist. Messwerkzeuge warten damit, bis Suchlatenzen den Endzustand… | `src/collection/mod.rs` |
| `pub async fn erase_with_marks( &self, doc_key: DocKey, level: AwaitLevel, ) -> Result<(EraseOutcome, ErasureMarks)>` | Löscht ein Dokument bis `level` und sammelt die [`ErasureMarks`] atomar nach dem dauerhaften Retire (vor dem physischen Purge), sodass kein… | `src/collection/purge.rs` |
| `pub async fn erasure_marks(&self, doc_key: Option<&DocKey>) -> Result<ErasureMarks>` | Opake Inhaltsmarken der zu löschenden Datensätze (`SPEC-HO A1a`): mit `doc_key` alle Fassungen dieses Dokuments, sonst alle retirten Datens… | `src/collection/purge.rs` |
| `pub fn extend(&mut self, other: Self)` | Fügt weitere Marken hinzu (z. B. über mehrere Collections beim `purge`). | `src/collection/purge.rs` |
| `pub fn is_empty(&self) -> bool` | `true`, wenn keine prüfbaren Inhaltsmarken vorliegen. | `src/collection/purge.rs` |
| `pub fn len(&self) -> usize` | Anzahl der prüfbaren Inhaltsmarken. | `src/collection/purge.rs` |
| `pub async fn purge_retired(&self) -> Result<EraseOutcome>` | Entfernt alle retirten Datensätze physisch: weich gelöschte Dokumente samt ihren Manifest-Spuren und überschriebene Fassungen lebender Doku… | `src/collection/purge.rs` |
| `pub async fn purge_retired_with_marks(&self) -> Result<(EraseOutcome, ErasureMarks)>` | Entfernt alle retirten Datensätze physisch und liefert die zugehörigen [`ErasureMarks`] aus demselben Scan (`SPEC-HO A1b`, H1). | `src/collection/purge.rs` |
| `pub fn scan_dir(&self, root: &Path) -> Result<(usize, u64, usize)>` | Durchsucht alle Dateien unter `root` nach den Marken und liefert `(files_scanned, bytes_scanned, occurrences)`. # Errors I/O-Fehler beim Le… | `src/collection/purge.rs` |
| `pub fn uncheckable_count(&self) -> usize` | Anzahl der leeren Chunk-Texte ohne prüfbare Marke. | `src/collection/purge.rs` |
| `pub fn applier(&self) -> &Arc<EngineApplier>` | Liefert den zugrundeliegenden `EngineApplier` (nur mit Feature `test-utils`). | `src/engine.rs` |
| `pub fn at_path(path: impl Into<std::path::PathBuf>) -> Self` | Standardkonfiguration für das Datenverzeichnis `path`. Einstieg für die Fassade (`D-141`), die `contextra-store` nicht direkt kennt. | `src/engine.rs` |
| `pub async fn close(self) -> Result<()>` | Schließt die Engine sauber. | `src/engine.rs` |
| `pub async fn collection( &self, tenant: TenantId, name: &CollectionName, ) -> Result<CollectionHandle>` | Liefert ein `CollectionHandle` für eine bereits angelegte Collection. Id und gebundene Dimension kommen bei jedem Aufruf aus dem Store-Kata… | `src/engine.rs` |
| `pub fn collection_by_id( &self, tenant: TenantId, col: CatalogColId, name: CollectionName, expected_dim: u32, ) -> CollectionHandle` | Erzeugt ein `CollectionHandle` direkt über eine bekannte `(TenantId, CatalogColId)`. | `src/engine.rs` |
| `pub async fn collections(&self, tenant: TenantId) -> Result<Vec<CollectionName>>` | Listet die Collections eines Mandanten in Namensordnung aus dem Store-Katalog. # Errors Store-Fehler beim Lesen des Katalogs. | `src/engine.rs` |
| `pub async fn create_collection( &self, tenant: TenantId, name: CollectionName, expected_dim: u32, fingerprint: &[u8], ) -> Result<CollectionHandle>` | Legt eine Collection an oder öffnet sie, falls sie schon existiert, und bindet den Embedding-Fingerprint (`D-48`, `D-97` Nr. 1). Die `Catal… | `src/engine.rs` |
| `pub fn erasure_gate(&self) -> &Arc<ErasureGate>` | Liefert das `ErasureGate` (nur mit Feature `test-utils`). | `src/engine.rs` |
| `pub fn new(lsm: LsmConfig) -> Self` | Erzeugt eine `EngineConfig` mit dem angegebenen `LsmConfig`. | `src/engine.rs` |
| `pub async fn open(config: EngineConfig) -> Result<Self>` | Öffnet die Engine mit `LsmStorage::open_with_applier` und spielt vorhandene WAL-Frames deterministisch in den `EngineApplier` ein (`AP-3`,… | `src/engine.rs` |
| `pub fn storage(&self) -> &Arc<LsmStorage>` | Liefert den zugrundeliegenden `LsmStorage` (nur mit Feature `test-utils`). | `src/engine.rs` |
| `pub fn with_durability(mut self, mode: contextra_store::lsm::DurabilityMode) -> Self` | Setzt den Durability-Modus des WAL. | `src/engine.rs` |
| `pub fn with_passphrase(mut self, passphrase: String) -> Self` | Aktiviert die Verschlüsselung im Ruhezustand mit der Passphrase. | `src/engine.rs` |
| `pub fn block_slots( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, slots: &[ChunkSlot], )` | Sperrt die angegebenen Slots sofort für alle Abfragen in dieser Generation. | `src/erasure/mod.rs` |
| `pub fn blocked_bitmap( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, ) -> RoaringBitmap` | Liefert eine Kopie der aktuell gesperrten Slots einer Generation. | `src/erasure/mod.rs` |
| `pub fn is_blocked( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, slot: ChunkSlot, ) -> bool` | Prüft, ob ein einzelner Slot gesperrt ist. | `src/erasure/mod.rs` |
| `pub fn new() -> Self` | Erzeugt ein leeres `ErasureGate`. | `src/erasure/mod.rs` |
| `pub fn unblock_slots( &self, tenant: TenantId, col: CatalogColId, gen: GenerationId, slots: &[ChunkSlot], )` | Entfernt die Sperre für die angegebenen Slots (z. B. nach abgewiesenem Commit). | `src/erasure/mod.rs` |
| `pub fn record_counter_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: u64, labels: &[(&str, &str)], )` | — | `src/metrics_names.rs` |
| `pub fn record_gauge_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: f64, labels: &[(&str, &str)], )` | — | `src/metrics_names.rs` |
| `pub fn record_histogram_safe( sink: &dyn contextra_ports::MetricsSink, name: &str, value: f64, labels: &[(&str, &str)], )` | — | `src/metrics_names.rs` |
| `pub fn derive_non_colliding_marker(install_key: &InstallKey, block_text: &str) -> Result<String>` | Erzeugt einen kollisionsfreien 16-Hex-Zeichen-Marker über `InstallKey::marker`. Kommt der Marker im Text vor, wird mit aufsteigendem Zähler… | `src/packer/mod.rs` |
| `pub fn estimate_tokens(text: &str, chars_per_token: f64) -> usize` | Berechnet die deterministische Token-Schätzung `ceil(utf8_chars / chars_per_token)`. | `src/packer/mod.rs` |
| `pub fn pack_recall( candidates: &[PackCandidate], opts: &RecallOptions, install_key: &InstallKey, degraded: bool, ) -> Result<RecallContext>` | Reine Funktion: packt `candidates` deterministisch unter `opts` und `install_key`. | `src/packer/mod.rs` |
| `pub fn strip_control_chars(input: &str) -> String` | Entfernt Steuerzeichen (außer `\n` und `\t`), deterministisch. | `src/packer/mod.rs` |
| `pub fn fuse_weighted(signals: &[WeightedSignal<'_>], k: usize) -> Vec<FusedHit>` | Führt gewichtetes RRF über beliebige Signale mittels Sort-Merge über `ChunkSlot` aus und liefert deterministisch die Top-`k` Treffer. Gleic… | `src/search/fusion.rs` |
| `pub async fn hydrate_once( storage: &LsmStorage, scope: &QueryScope, fused: &[FusedHit], ) -> Result<Vec<HydratedHit>>` | Führt **genau eine** Hydrationsphase für die fusionierten Top-k-Treffer aus (`I-ENG-3`) und führt eine ACL-Zweitprüfung am Manifest durch (… | `src/search/hydrate.rs` |
| `pub fn allowed(&self) -> &RoaringBitmap` | Liefert die zulässige Slot-Bitmap (`allowed`). | `src/search/scope.rs` |
| `pub fn allows(&self, doc_labels: &BTreeSet<String>) -> bool` | Prüft die ACL-Regel (`D-54`): Dokument ohne Label ist erlaubt, sonst muss der Schnitt mit den Principal-Labels nicht leer sein. | `src/search/scope.rs` |
| `pub fn check_not_expired(&self) -> Result<()>` | Prüft vor einem Zugriff, ob der Pin abgelaufen ist (`D-103`). | `src/search/scope.rs` |
| `pub fn contains_slot(&self, slot: contextra_types::ChunkSlot) -> bool` | Prüft, ob ein bestimmter Slot im Scope sichtbar ist. | `src/search/scope.rs` |
| `pub fn for_tenant(tenant: TenantId) -> Self` | Erzeugt einen Principal für einen Mandanten ohne zusätzliche ACL-Labels. | `src/search/scope.rs` |
| `pub fn seq(&self) -> CommitSeq` | Liefert den `CommitSeq` dieses Scopes. | `src/search/scope.rs` |
| `pub fn tenant(&self) -> TenantId` | Liefert den Mandanten dieses Scopes. | `src/search/scope.rs` |
| `pub fn run_signals_parallel( scope: &QueryScope, query_vector: Option<&[f32]>, query_text: Option<&str>, candidate_k: usize, ) -> (SignalOutput, SignalOutput)` | Führt Vektor- und Textsignal parallel über `rayon::join` auf demselben `&QueryScope` aus (`I-ENG-2`, `P-17`). | `src/search/signals.rs` |
| `pub fn run_text_signal( scope: &QueryScope, query_text: Option<&str>, candidate_k: usize, ) -> SignalOutput` | Textsignal (BM25) ausschließlich über `scope.allowed` (`D-100`, `I-ENG-8`). Sowohl `N` (Dokumentanzahl), `avgdl` (durchschnittliche Dokumen… | `src/search/signals.rs` |
| `pub fn run_vector_signal( scope: &QueryScope, query_vector: Option<&[f32]>, candidate_k: usize, ) -> SignalOutput` | Vektorsignal über `allowed ∩ has_vector` (`AP-5`). Berechnet den exakten Score im Vektor-Tail (und prüft, ob `pending`-Chunks ohne Vektor e… | `src/search/signals.rs` |


---

## `contextra`

| Attribut | Wert |
|---|---|
| **Ring** | 4 — Ring 4 — Boundary & Composition Roots |
| **Status** | Fertig |
| **Zweck** | Öffentliche Haupt-Fassade und Composition Root für Rust-Anwendungen. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra-engine`, `contextra-infer-http`, `contextra-ingest`, `contextra-ports`, `contextra-types` |
| **Externe Abhängigkeiten (Auswahl)** | `blake3`, `tokio`, `zeroize` |

### Architekturbeschreibung

# Contextra — Fassade (Ring 4, Klasse C)  Composition Root nach `D-141`: Die Fassade baut den Embedding-Provider über die Fabrik (Feature `http-embeddings`), öffnet die Engine intern (ohne sie zu re-exportieren) und reicht Collections als [`CollectionHandle`] heraus. `cli` und `mcp` haben keine Kante zu Engine, Store oder `infer-http` (I-FAS-1).  Auf der Engine-API (`CollectionHandle::{insert, upsert, delete, get, search, recall, erase_with_marks, purge_retired_with_marks, explain}`) koordinieren `ingest` und `erase` das idempotente Einlesen von Dateien (`D-160`) sowie das Löschen samt ehrlichem Plattenscan (`D-158`, [`DiskCheck`]).  ## Invarianten - `#![forbid(unsafe_code)]`, keine Panics im Produktionscode. - Fehler aus Store und Engine werden unverändert als [`ContextraError`] weitergereicht. - Alle Collections einer Instanz liegen unter genau einem Tenant (Builder, Default [`TenantId::SYSTEM`]).  ## Beispiel ```no_run # async fn run() -> Result<(), contextra::ContextraError> { let db = contextra::open("./meine_db").await?; let name = contextra::CollectionName::try_new("notizen".to_string())?; let col = db.create_collection(name, 384, b"modell-v1").await?; # let _ = col; db.close().await # } ```

### Modul- und Re-Export-Oberfläche (lib.rs)

```rust
pub mod builder;
pub mod provider;
pub use builder::ContextraBuilder;
pub use contextra_engine::{ BulkOutcome, ChunkRecord, CollectionHandle, DegradePolicy, DocumentManifest, DocumentWrite, DurabilityMode, EraseOutcome, EraseStage, EraseTarget, ErasureConfig, ExpectedVersion, ExplainResponse, HydratedHit, IngestChunk, LoadedDocument, ManifestSource, MetadataScalar, Principal, RecallContext, RecallEvidence, RecallOptions, RecordFlags, ScopeOpts, SearchQuery, SearchResponse, WriteOutcome, };
pub use contextra_ingest::sections::Section;
pub use contextra_types::{CollectionName, ContextraError, DocKey, ErrorClass, TenantId};
pub use erase::{ source_hash, unix_timestamp_s, verify_erased, DiskCheck, EraseReport, NotCheckable, VerifyReport, };
pub use ingest::{chunk_text, IngestReport, SkippedFile, CHUNKER_VERSION};
pub use provider::ProviderStatus;
```

### Feature-Flags

| Flag | Aktiviert |
|---|---|
| `default` | `["http-embeddings"]` |
| `http-embeddings` | `["dep:contextra-infer-http"]` |

### Öffentliche Datentypen — Structs (6)

| Struct | Felder / Form | Beschreibung | Datei |
|---|---|---|---|
| `Contextra` | `{ engine: Engine, tenant: TenantId, provider: ProviderStatus, data_dir: PathBuf, encrypted: bool, }` | Geöffnete Contextra-Instanz. | `src/lib.rs` |
| `ContextraBuilder` | `{ path: PathBuf, passphrase: Option<Zeroizing<String>>, durability: Option<DurabilityMode>, erasure: ErasureConfig, tenant: TenantId, #[cfg(feature = "http-embed… }` | Builder für [`Contextra`]. | `src/builder.rs` |
| `EraseReport` | `{ /// `Retired`: nur ausgeblendet. `Purged`: physisch entfernt. `Purging`: noch Reste. pub stage: EraseStage, /// Betroffene Abschnitte, bei `Purged` samt früher… }` | Nachweis von [`Contextra::delete_source`](crate::Contextra::delete_source) und [`Contextra::purge`](crate::Contextra::purge). | `src/erase.rs` |
| `IngestReport` | `{ /// Neu aufgenommene Quellen. pub added: u32, /// Geänderte und ersetzte Quellen. pub updated: u32, /// Unveränderte Quellen. pub unchanged: u32, /// Zurückgez… }` | Ergebnis von [`Contextra::ingest_path`](crate::Contextra::ingest_path). | `src/ingest.rs` |
| `SkippedFile` | `{ pub path: String, pub reason: String, }` | Eine nicht aufgenommene Datei. | `src/ingest.rs` |
| `VerifyReport` | `{ /// `Purged`, wenn `disk_check` sauber (`Clean`) ist, sonst `Purging`. pub stage: EraseStage, /// Anzahl geprüfter Dateien unter `data_dir`. pub files_scanned:… }` | Ergebnis von [`verify_erased`]. | `src/erase.rs` |

### Öffentliche Datentypen — Enums (3)

| Enum | Varianten | Beschreibung | Datei |
|---|---|---|---|
| `DiskCheck` | `/// Der Plattenscan war nicht möglich (kein Beweis für Sauberkeit). NotPossible(NotCheckable), /// Der Plattenscan hat alle Marken gesucht und keine Reste gefunden. Clean { files: usize, marks: NonZe…` | Ehrliches Ergebnis des Plattenscans nach einer Löschung (`SPEC-HO A1a`). | `src/erase.rs` |
| `NotCheckable` | `/// Es lagen keine prüfbaren Inhaltsmarken vor (z. B. nur leere Texte). TextTooShort, /// Das Datenverzeichnis ist verschlüsselt; ein Klartextscan im Chiffrat beweist nichts. Encrypted,` | Grund, warum ein Plattenscan nach einer Löschung nicht aussagekräftig möglich war (`SPEC-HO A1a`). | `src/erase.rs` |
| `ProviderStatus` | `/// Kein Provider konfiguriert: nur Volltextsuche (`degraded: ["vector"]`). Disabled, /// Provider per Probe-Aufruf geprüft. Ready { /// Der Provider hinter dem Port. embedder: Arc<dyn EmbeddingProvi…` | Zustand des Embedding-Providers nach dem Öffnen. | `src/provider.rs` |

### Konstanten (1)

| Konstante | Typ | Beschreibung |
|---|---|---|
| `CHUNKER_VERSION` | `u32` | Version der Zerlegung; eine Erhöhung liest alle Quellen neu ein. |

### Öffentliche Funktionen (24)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub async fn build(self) -> Result<Contextra, ContextraError>` | Prüft die Konfiguration, baut den Provider und öffnet die Engine. Der Provider wird vor der Engine gebaut: Ein Konfigurationsfehler bricht… | `src/builder.rs` |
| `pub fn new(path: impl Into<PathBuf>) -> Self` | Builder für das Datenverzeichnis `path`, unverschlüsselt, Tenant [`TenantId::SYSTEM`]. | `src/builder.rs` |
| `pub fn with_durability(mut self, mode: DurabilityMode) -> Self` | Durability-Modus des WAL; ohne Aufruf gilt der Store-Default. | `src/builder.rs` |
| `pub fn with_encryption_passphrase(mut self, passphrase: impl Into<String>) -> Self` | Verschlüsselung im Ruhezustand mit dieser Passphrase (leer wird beim `build` abgelehnt). | `src/builder.rs` |
| `pub fn with_erasure_config(mut self, config: ErasureConfig) -> Self` | Konfiguration des Löschpfads (`erase`). | `src/builder.rs` |
| `pub fn with_provider(mut self, config: ProviderConfig) -> Self` | Embedding-Provider über die Fabrik (`D-138`); ohne Aufruf nur Volltextsuche. | `src/builder.rs` |
| `pub fn with_tenant(mut self, tenant: TenantId) -> Self` | Tenant, unter dem alle Collections dieser Instanz liegen. | `src/builder.rs` |
| `pub fn source_hash(source: &str) -> String` | Stabiler BLAKE3-Hash einer Quellenkennung (ohne Klartext). | `src/erase.rs` |
| `pub fn unix_timestamp_s() -> u64` | Aktueller Unix-Zeitstempel in Sekunden über den `Clock`-Port. | `src/erase.rs` |
| `pub fn verify_erased(data_dir: &Path, target: &str) -> Result<VerifyReport, ContextraError>` | Durchsucht `data_dir` byteweise nach einer Quelle (Dateipfad) oder Bytefolge (WP4). # Fehler `InvalidInput`, wenn `target` leer ist. | `src/erase.rs` |
| `pub fn chunk_text(text: &str) -> Vec<Section>` | Zerlegt freien Text (einschließlich Markdown-Überschriften) mit demselben Chunker wie `ingest_path`. | `src/ingest.rs` |
| `pub fn builder(path: impl Into<PathBuf>) -> ContextraBuilder` | Builder für das Datenverzeichnis `path`. | `src/lib.rs` |
| `pub async fn close(self) -> Result<(), ContextraError>` | Schließt die Instanz; erst nach `Ok` sind alle Daten dauerhaft und die Sperre frei. | `src/lib.rs` |
| `pub async fn collection( &self, name: &CollectionName, ) -> Result<CollectionHandle, ContextraError>` | Öffnet eine bestehende Collection (`NotFound`, wenn sie fehlt). | `src/lib.rs` |
| `pub async fn collections(&self) -> Result<Vec<CollectionName>, ContextraError>` | Namen aller Collections dieses Tenants. | `src/lib.rs` |
| `pub async fn create_collection( &self, name: CollectionName, dim: u32, fingerprint: &[u8], ) -> Result<CollectionHandle, ContextraError>` | Legt eine Collection an und bindet Dimension und Embedding-Fingerprint. `dim == 0` legt eine reine Text-Collection ohne Fingerprint an. | `src/lib.rs` |
| `pub async fn delete_source( &self, collection: &CollectionName, source: &str, soft: bool, ) -> Result<EraseReport, ContextraError>` | Löscht eine Quelle (Pfad wie beim Einlesen). Mit `soft` wird sie nur ausgeblendet, sonst physisch entfernt und der Datenordner nachgeprüft. | `src/lib.rs` |
| `pub async fn ingest_path( &self, collection: &CollectionName, root: impl AsRef<Path>, ) -> Result<IngestReport, ContextraError>` | Liest eine Datei oder einen Ordner ein (TXT, Markdown, PDF, DOCX). Idempotent je Quelle: Unveränderte Dateien werden übersprungen, geändert… | `src/lib.rs` |
| `pub async fn open(path: impl Into<PathBuf>) -> Result<Contextra, ContextraError>` | Öffnet oder erstellt eine unverschlüsselte Instanz mit Standardkonfiguration. | `src/lib.rs` |
| `pub fn provider(&self) -> &ProviderStatus` | Embedding-Provider, wie er beim Öffnen gebaut wurde. | `src/lib.rs` |
| `pub async fn purge(&self) -> Result<EraseReport, ContextraError>` | Entfernt alle weich gelöschten Quellen und überschriebenen Fassungen physisch. | `src/lib.rs` |
| `pub async fn search_text( &self, collection: &CollectionName, query: &str, k: usize, ) -> Result<SearchResponse, ContextraError>` | Sucht mit reinem Text. Mit Embedding-Provider läuft die Suche hybrid; scheitert die Anfrage an den Provider, ist das Ergebnis `degraded`. | `src/lib.rs` |
| `pub fn tenant(&self) -> TenantId` | Tenant dieser Instanz. | `src/lib.rs` |
| `pub fn ready(&self) -> Option<(&Arc<dyn EmbeddingProvider>, &[u8])>` | Provider und Fingerprint, falls bereit. | `src/provider.rs` |


---

## `contextra-mcp`

| Attribut | Wert |
|---|---|
| **Ring** | 4 — Ring 4 — Boundary & Composition Roots |
| **Status** | In Migration |
| **Zweck** | Stdio-JSON-RPC MCP-Server-Protokoll-Adapter. |
| **Unsafe-Code** | Nein (`#![forbid(unsafe_code)]`) |
| **Interne Abhängigkeiten** | `contextra`, `contextra-ports`, `contextra-types` |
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
| `pub async fn backfill_pending(&self) -> Result<usize, ContextraError>` | Holt fehlende Embeddings nach. Ohne Embedder gibt es nichts nachzuholen (`Ok(0)`). # Errors [`ContextraError::CapabilityUnsupported`] mit E… | `src/degraded.rs` |
| `pub async fn check_fingerprints(&self) -> Result<(), ContextraError>` | Prüft die gebundenen Fingerprints aller Collections. # Errors [`ContextraError::CapabilityUnsupported`], sobald ein Fingerprint konfigurier… | `src/degraded.rs` |
| `pub fn shared() -> Arc<dyn EmbeddingProvider>` | Als Port-Objekt für [`McpServer`]. | `src/degraded.rs` |
| `pub fn with_embedding_fingerprint(mut self, fingerprint: Vec<u8>) -> Self` | Fingerprint des Embedders; wird beim Anlegen einer Collection gebunden. | `src/degraded.rs` |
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
| `pub async fn run_stdio( self: Arc<Self>, ) -> Result<(), Box<dyn std::error::Error + Send + Sync>>` | Startet den MCP stdio-Loop. Liest zeilenweise von stdin, dispatcht JSON-RPC-Requests und schreibt Antworten als einzelne JSON-Zeile nach st… | `src/server.rs` |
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
pub mod contract;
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

### Schnittstellen — Public Traits (3)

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

**`RecordSealer`** — *Record sealer contract for crypto envelope management (Stage 2, WP-11).* (`src/contract/seal.rs`)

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

**`SystemUnderTest`** — *System unter Test (Implementierung im jeweiligen E2E-Test, O-X4).* (`src/erasure_model.rs`)

```rust
pub trait SystemUnderTest {
/// **Alles**, was in irgendeiner Schicht noch auffindbar ist, inklusive Historie.
    fn inventory(&self) -> Result<Inventory, String>;
    /// Über den Suchpfad aktuell sichtbare Dokumente.
    fn visible(&self, tenant: TenantId) -> Result<BTreeSet<(String, DocId)>, String>;
}
```

### Öffentliche Datentypen — Structs (39)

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
| `Envelope` | `{ payload: Vec<u8>, }` | Sealed record envelope containing encrypted ciphertext and tag. | `src/contract/seal.rs` |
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
| `SealCtx` | `{ /// Epoch sequence or slot identifier. pub epoch: u64, }` | Sealing context containing metadata and epoch tokens for envelope creation. | `src/contract/seal.rs` |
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

### Öffentliche Funktionen (139)

| Signatur | Beschreibung | Datei |
|---|---|---|
| `pub fn bench_data_dir() -> io::Result<PathBuf>` | Verzeichnis, in dem Durability-Benchmarks messen dürfen (`BENCH_DATA_DIR` oder `target/`). Der Bench muss hier arbeiten, nicht im Temp-Verz… | `src/bench_support.rs` |
| `pub fn require_real_fsync() -> io::Result<()>` | Reject durability measurements on fast-memory filesystems or ineffective fsync media. | `src/bench_support.rs` |
| `pub fn require_real_fsync_in(path: &Path) -> io::Result<()>` | Wie [`require_real_fsync`] für ein gegebenes Verzeichnis. Fehlermeldungen beginnen mit `INVALID`. | `src/bench_support.rs` |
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
| `pub fn run_graph_index_suite<F, G>(factory: F) -> ConformanceResult where F: Fn(&[Entity], &[Edge]) -> G, G: GraphIndex,` | Prüft eine [`GraphIndex`]-Implementierung gegen den lesenden Port-Vertrag. `factory(entities, edges)` liefert einen Graphen, in dem genau d… | `src/conformance/graph.rs` |
| `pub fn run_metrics_sink_suite<M: MetricsSink>(sink: &M) -> ConformanceResult` | Führt die vollständige Konformitätsprüfung für eine [`MetricsSink`]-Implementierung durch. **Ablauf:** 1. Ruft in einem geschützten Block (… | `src/conformance/metrics.rs` |
| `pub fn run_rng_suite<R: Rng>(rng: &R) -> ConformanceResult` | Führt die vollständige Konformitätsprüfung für einen [`Rng`]-Port durch. **Ablauf:** 1. Zieht 3x `next_u64()` und verifiziert Varianz. 2. F… | `src/conformance/rng.rs` |
| `pub async fn run_storage_engine_suite<F, Fut, S>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = S>, S: StorageEngine,` | Führt die vollständige Konformitätsprüfung für eine [`StorageEngine`]-Implementierung durch. **Parameter:** - `factory`: Eine Closure, die… | `src/conformance/storage.rs` |
| `pub async fn run_text_index_suite<F, Fut, T>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = T>, T: TextIndex,` | Führt die vollständige Konformitätsprüfung für eine [`TextIndex`]-Implementierung durch. **Parameter:** - `factory`: Asynchrone Closure, di… | `src/conformance/text.rs` |
| `pub async fn run_vector_index_suite<F, Fut, V>(factory: F) -> ConformanceResult where F: Fn() -> Fut, Fut: Future<Output = V>, V: VectorIndex,` | Führt die vollständige Konformitätsprüfung für eine [`VectorIndex`]-Implementierung durch. **Parameter:** - `factory`: Asynchrone Closure,… | `src/conformance/vector.rs` |
| `pub fn run_vfs_suite<V: Vfs>(vfs: &V) -> ConformanceResult` | Führt die umfassende Konformitätsprüfsuite gegen eine gegebene [`Vfs`]-Instanz aus. **Geprüfte Verträge:** 1. `non_existent_read_fails`: Ni… | `src/conformance/vfs.rs` |
| `pub fn assert_checkpoint_contract<T: Checkpoint>(t: &T, tx: TxId, state: &WorkflowState)` | Verifies that [`Checkpoint`] methods can be invoked in generic contexts. | `src/contract/conformance.rs` |
| `pub async fn assert_checkpoint_coordinator_contract<T: CheckpointCoordinator>(t: &T, tx: TxId)` | Verifies that [`CheckpointCoordinator`] methods can be invoked in generic contexts. | `src/contract/conformance.rs` |
| `pub fn assert_egress_policy_contract<T: contextra_ports::policy::EgressPolicy>( t: &T, ctx: &RequestContext, payload: &str, )` | Verifies dynamic object-safety and evaluation conformance of [`contextra_ports::policy::EgressPolicy`]. | `src/contract/conformance.rs` |
| `pub fn assert_embedding_contract< T: EmbeddingProvider + LlmTextGeneratorStreaming + TextEmbeddingEngine + LlmTextGenerator + TextGenerator, >( t: &T, tenant: TenantId, seg: &[ContextSegment], )` | Verifies that [`EmbeddingProvider`], [`LlmTextGeneratorStreaming`], [`LlmTextGenerator`], and [`TextGenerator`] can be invoked. | `src/contract/conformance.rs` |
| `pub fn assert_erasure_contract< E: contextra_ports::erasure::ErasureLayer, K: contextra_ports::erasure::ErasureKernel, >( e: &E, k: &K, scope: &contextra_ports::erasure::ResolvedScope, cx: &contextra_ports::erasure::PurgeCx<'_>, req: &contextra_ports::erasure…` | Verifies that [`contextra_ports::erasure::ErasureLayer`] and [`contextra_ports::erasure::ErasureKernel`] methods can be invoked. | `src/contract/conformance.rs` |
| `pub fn assert_graph_index_contract<T: GraphIndex>(t: &T, e1: EntityId, e2: EntityId)` | Verifies that [`GraphIndex`] methods can be invoked. | `src/contract/conformance.rs` |
| `pub fn assert_lifecycle_contract< T: GroundingValidator + ResponseGroundingValidator + ContextPreparer, >( t: &T, chunks: &[ContextChunk], assessment: &GroundingAssessment, budget: &TokenBudget, )` | Verifies that [`GroundingValidator`], [`ResponseGroundingValidator`], and [`ContextPreparer`] can be invoked. | `src/contract/conformance.rs` |
| `pub fn assert_observability_contract<T: DriftStatusProvider>(t: &T)` | Verifies that [`DriftStatusProvider`] methods can be invoked. | `src/contract/conformance.rs` |
| `pub fn assert_read_gate_contract<G: contextra_ports::gate::ReadGate>( g: &G, raw_key: &[u8], seq: contextra_ports::Seq, tenant: TenantId, doc: DocId, )` | Verifies that [`contextra_ports::gate::ReadGate`] methods can be invoked in generic contexts. | `src/contract/conformance.rs` |
| `pub fn assert_reranker_contract<T: Reranker>(t: &T, results: &[RerankResult])` | Verifies that [`Reranker`] methods can be invoked. | `src/contract/conformance.rs` |
| `pub fn assert_seal_contract<S: crate::contract::seal::RecordSealer>( s: &S, ctx: &crate::contract::seal::SealCtx, key: &[u8], scope: &contextra_ports::erasure::KeyScope, )` | Verifies that [`crate::contract::seal::RecordSealer`] methods can be invoked under `stage2`. | `src/contract/conformance.rs` |
| `pub fn assert_storage_engine_contract<T: StorageEngine>( t: &T, key: &[u8], val: &[u8], tx: TxId, )` | Verifies that [`StorageEngine`] methods can be invoked. | `src/contract/conformance.rs` |
| `pub fn assert_text_index_contract<T: TextIndex + SegmentSynthesizer>(t: &T)` | Verifies that [`SegmentSynthesizer`] methods can be invoked. | `src/contract/conformance.rs` |
| `pub async fn assert_vector_index_contract<T: VectorIndex + HybridSearchProvider>( t: &T, doc: DocId, )` | Verifies that [`VectorIndex`] and [`HybridSearchProvider`] methods can be invoked. | `src/contract/conformance.rs` |
| `pub fn assert_vfs_file_contract<F: contextra_ports::vfs::VfsFile>(f: &F, buf: &mut [u8])` | Verifies that [`contextra_ports::vfs::VfsFile`] methods can be invoked in generic contexts. | `src/contract/conformance.rs` |
| `pub fn new(payload: Vec<u8>) -> Self` | Creates a new envelope. | `src/contract/seal.rs` |
| `pub fn payload(&self) -> &[u8]` | Returns payload bytes. | `src/contract/seal.rs` |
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
| `pub fn add_edge(&self, tx: TxId, edge: Edge)` | Merkt das Hinzufügen einer gerichteten Kante für die Transaktion `tx` vor. | `src/in_memory_graph.rs` |
| `pub fn add_entity(&self, tx: TxId, entity: Entity)` | Merkt das Hinzufügen einer Entität für die Transaktion `tx` vor. | `src/in_memory_graph.rs` |
| `pub fn commit(&self, tx: TxId)` | Wendet die vorgemerkten Operationen von `tx` deterministisch an. | `src/in_memory_graph.rs` |
| `pub fn from_parts(entities: &[Entity], edges: &[Edge]) -> Self` | Baut einen bestätigten Graphen aus Entitäten und Kanten (Transaktion 1). | `src/in_memory_graph.rs` |
| `pub fn is_empty(&self) -> bool` | `true`, wenn keine Entität bestätigt ist. | `src/in_memory_graph.rs` |
| `pub fn last_tx_id(&self) -> TxId` | Letzte bestätigte Transaktion. | `src/in_memory_graph.rs` |
| `pub fn len(&self) -> usize` | Anzahl bestätigter Entitäten. | `src/in_memory_graph.rs` |
| `pub fn neighbors(&self, start_node: EntityId) -> Vec<EntityId>` | Alle ausgehenden Nachbarn eines Knotens, aufsteigend sortiert. | `src/in_memory_graph.rs` |
| `pub fn new() -> Self` | Erstellt einen neuen, leeren `InMemoryGraphIndex`. | `src/in_memory_graph.rs` |
| `pub fn remove_edge(&self, tx: TxId, from: EntityId, to: EntityId)` | Merkt das Entfernen einer Kante für die Transaktion `tx` vor. | `src/in_memory_graph.rs` |
| `pub fn rollback(&self, tx: TxId)` | Verwirft die vorgemerkten Operationen von `tx`. | `src/in_memory_graph.rs` |
| `pub fn traverse(&self, start_node: EntityId, max_hops: usize) -> Vec<(EntityId, f32)>` | Gewichtete Breitensuche ab `start_node` über höchstens `max_hops` Kanten. Folgescore `score * 0.8 * edge.weight`; je Knoten zählt das Maxim… | `src/in_memory_graph.rs` |
| `pub fn new() -> Self` | Erstellt eine neue, leere In-Memory-Speicher-Engine. | `src/in_memory_store.rs` |
| `pub fn new() -> Self` | Erstellt einen neuen, leeren `InMemoryTextIndex`. | `src/in_memory_text.rs` |
| `pub fn new(dim: usize) -> Self` | Erstellt einen neuen `InMemoryVectorIndex` mit der erwarteten Vektordimension `dim`. | `src/in_memory_vector.rs` |
| `pub fn mint_witness_for_tests( layer: impl Into<contextra_ports::scanner::WitnessLayer>, scanned: u64, remaining: u64, technique: contextra_ports::scanner::ScanTechnique, ) -> contextra_types::Result<contextra_ports::scanner::LayerWitness>` | Erzeugt einen synthetischen [`contextra_ports::scanner::LayerWitness`] für Tests. Läuft über den öffentlichen Prägepfad (`LayerScanner::sca… | `src/lib.rs` |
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
