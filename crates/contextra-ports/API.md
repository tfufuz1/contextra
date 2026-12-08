# API.md — `contextra-ports` (externe Crate-Grenze)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, HEAD `7e17f1b58`).
> Legende: **IST** = im Code am HEAD beobachtet · **SOLL** = Zielzustand laut `docs/SPEC.md` (`D-31`, `D-34` Rev. 6, `R-4`, `S-05`).
> Fakten zur externen Schnittstelle leben hier; interne Architektur in `SPEC.md`; Arbeitspakete in `PLAN.md`; Live-Status in `STATUS.md`.

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Ring 0 / Klasse B. Kanonische, `dyn`-kompatible Port-Traits (`BoxFuture`, `BoxStream`) für Speicher (`StorageEngine`), Dateisystem (`Vfs`, `VfsFile`), Indizes (`VectorIndex`, `TextIndex`, `GraphIndex`, `GraphCollectionMutation`), Löschkette (`ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner` auf `ResolvedScope`), Umgebung (`Clock`, `Rng`, `IdGen`, `MetricsSink`, `ResourceTracker`), Inferenz (`EmbeddingProvider`, `Reranker`, `QueryRewriter`), Checkpoint und Lifecycle.
- **Non-Goals:** Keine konkreten Implementierungen (außer `SystemClock`, `SplitMix64Rng`, `AtomicIdGen`, `InMemoryMetricsSink`), kein `tokio`, kein `unsafe` (`#![forbid(unsafe_code)]`), kein `LicenseGate`/`FeatureRing` (`D-31`), keine Behörden-Compliance-/Ledger-Ports (`LedgerSink`, `LedgerAnchor`, `D-34` Rev. 6).

## 2. Exporte (Public Surface)
Alle Workspace-Crates oberhalb von `contextra-types` konsumieren `contextra-ports` (`store`, `vector`, `text`, `graph`, `rank`, `checkpoint`, `engine`, `contextra`, `mcp`, `infer-*`, `testkit`, `bench`).

| Modul | Zentrale Traits & Typen | Vor-/Nachbedingungen & Concurrency | Status (IST → SOLL) |
|---|---|---|---|
| Root | `BoxFuture<'a, T>`, `BoxStream<'a, T>` + Re-Exports aus `contextra-types` | `Send`-Future/Stream, dyn-kompatibel | Aktiv |
| `storage` | `StorageEngine: Send + Sync + 'static`, `StorageStats`, `MAX_SCAN_MERGE_ACCUMULATOR = 100_000` | `put/delete(tx)` bis `commit(tx)` isoliert. **SOLL (`S-05`, `F3.5`):** `scan*` / `scan_prefix*` auf `Vec<(Bytes, Bytes)>` (statt `Vec<(Vec<u8>, Vec<u8>)>`) umstellen | **SOLL-Upgrade `S-05`** |
| `vfs` | `Vfs`, `VfsFile`, `VfsOpenOptions`, `VerifiedVia` | Crash-konsistentes `write_atomic` + `sync_dir`. **SOLL (`R-4`, `F1.3`):** `DirSyncUnavailable` auf Windows Tier 2 propagieren (kein stilles `Ok(())`) | **SOLL-Upgrade `R-4`** |
| `vector_index` | `VectorIndex`, `VectorIndexStats` | Snapshot-isolierte Suche (`search_at`) + `compact` | Aktiv |
| `text_index` | `TextIndex`, `TextIndexStats` | Snapshot-isolierte BM25-Suche (`search_at`) | Aktiv |
| `graph_index`, `graph` | `GraphIndex`, `GraphIndexStats`, `GraphCollectionMutation`, `HyperEdgeId`, `RoleBinding`, `RoleId`, `GraphMutationError` | `commit` post-durable; `rollback_to_tx` | Aktiv |
| `env` / `clock` / `rng` / `id_gen` / `metrics` | `Clock`, `SystemClock`, `Rng`, `IdGen`, `MetricsSink`, `InMemoryMetricsSink` | Deterministische Testbarkeit (`R-3`: keine globale Zeit/Zufall im Produktionspfad) | Aktiv |
| `inference` / `embedding` / `reranker` / `query_rewriter` | `EmbeddingProvider`, `TextEmbeddingEngine`, `LlmTextGenerator`, `Reranker`, `QueryRewriter` | Async via `BoxFuture` | Aktiv (`R3.2`) |
| `checkpoint` / `lifecycle` / `observability` | Checkpoint-, Lifecycle- & Observability-Traits | `Send + Sync` | Aktiv |
| `conformance` | Trait-Conformance-Assertions (`#[cfg(any(feature = "contract-tests", feature = "conformance"))]`) | Nur Test-/Conformance-Builds | Aktiv |
| `license` / `policy` / `plugin` | `LicenseGate`, `FeatureRing`, `AuthorizedRing`, `PluginCapability` | **IST:** `FeatureRing::Sovereign` bricht `PerformanceProfile::Compliance` (`D-31`) | **SOLL (`D-31`, `F1.1`):** `license.rs` & Lizenz-Checks in `plugin.rs` entfernen (`VectorDeleteMode` nach `vector_index` verschieben) |
| `erasure` / `gate` / `scanner` | `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner`, `WitnessLayer`; **IST-Altlast:** `Purger`, `PurgeStats`, `ScanTarget`, `ledger.rs` (`LedgerSink`, `LedgerAnchor`) | **SOLL (`D-34` Rev. 6 / `F1.2`):** `ErasureKernel`/`ErasureLayer`/`ReadGate`/`LayerScanner` auf `ResolvedScope` bleiben; `ledger.rs` sowie deprecated `Purger`/`ScanTarget` entfallen | **Entschlackung `F1.2`** |

## 3. Feature-Flags (`Cargo.toml`)
`default = []`, `conformance = ["contract-tests"]`, `contract-tests = []`, `testkit = []`, `stage2 = []`.

## 4. Importe (Externe Abhängigkeiten & Annahmen)
- `contextra-types`: Kanonische IDs, DTOs, `ContextraError`, `Result`. Annahme: `ContextraError` ≤ 24 B (`R-6`).
- Dritt-Crates: `bytes`, `blake3`, `futures-util`, `serde`, `serde_json`, `ahash`, `thiserror`.

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Breaking für alle Downstream-Crates:** Jede Änderung an Trait-Signaturen (z. B. `StorageEngine::scan*` in `S-05`) erfordert gleichzeitigen Update aller Implementierer (`store`, `engine`, `testkit`) und `cargo check --workspace --locked`.
- **Frei refaktorierbar:** Interne Conformance-Helfer und `#[doc(hidden)]`-Test-Adapter.
