# PLAN — `contextra-engine`

> Rev. 10 · Stand 2026-12-07 · HEAD `55e121e26` · Ring 3/C
> Norm: `docs/SPEC.md` §5, §6.9, §8.2; `D-66`…`D-87`. Befund-Herleitung: `docs/architektur-neuentscheidung-2026-12-05.md` (`A-01`…`A-22`).
> Alte Fassung (`WP-00a`…`WP-15`, `INV-E1`…`E9`, Commit-Saga): `git show ad9f3cd99:crates/contextra-engine/PLAN.md`.

## Auftrag

Die Engine besitzt das Dokumentmodell, den Slot-Raum, die Sichtbarkeitstabelle, die Fusion und den Kontext-Packer. Sie baut einen Commit-Batch und übergibt ihn dem Store. Danach wendet sie ihn auf die RAM-Sichten (Flat/HNSW, Text, optional Graph) an. Sie kompensiert nie.

## Soll-Struktur

| Modul | Verantwortung | Paket |
| --- | --- | --- |
| `collection/slots.rs` | `ChunkSlot(u32)` dicht je `(TenantId, CollectionId, GenerationId)`, append-only; Slot-Vergabe erst in Schritt 2 (`D-79`); Slot-Stabilität über `blake3(Text ‖ heading_path)` + Fingerprint | `V2`/`V3` |
| `collection/visibility.rs` | `OnceLock`-`VisTable` (`ins_seq[slot]`, `ret_seq[slot]`, initialisiert mit `NEVER = u64::MAX`, ohne `arc-swap`, `D-79`) + `has_vector: RoaringBitmap` (`D-86`) | `V2` |
| `collection/record.rs` | Datensatz `t:{tenant}:c:{col_id}:r:{slot_be32}` binär (`D-86`: Header, kompakte Metadaten, Text einmal, kein Vektor) | `V3` |
| `collection/document.rs` | Dokument-Manifest `t:{tenant}:c:{col_id}:dm:{doc_key}` mit `chunk_slots` + `gen: GenerationId`; idempotentes `upsert`, zweiphasiges `compact()` (`D-86`) | `V3`/`V4` |
| `commit.rs` | Slot-losen `PreparedCommit` bauen → WAL-Writer-Aktor → Anwendung über `CommitApplier`-Port (`D-80`, `D-86`) | `V3` |
| `query/scope.rs` | `QueryScope { seq, tenant, allowed, exclude_tainted }` einmal je Anfrage aus Pin, Mandant, `FilterIndex`, ACL-, Taint- und G1-Bitmap | `V1`, `F2.4` |
| `search/` | Signale parallel (`rayon::join` ab `V5`), Kandidatenpool `max(4·k, 50)`, genau 1× Hydration über `multi_get_at` | `V1`, `F3.3` |
| `search/fusion/` (aus `rank`) | Gewichtetes RRF über `ChunkSlot`, **eine** Konstante `k=60, 1.0 / 0.65 / 0.35`, `select_nth_unstable`, Tie-Break Slot ↑ | `V1` |
| `recall/` | Kontext-Packer, Quittung (`CommitSeq` + Modell-Fingerprint + BLAKE3(`QueryScope`) + BLAKE3 je Chunk, optional HMAC) | `F2.3`, `D-75` |
| `erasure/` | Löschkette, G1 als Bitmap in `allowed`, Layer-Registry | `F1.2` |

## Invarianten

- **EN-1** Kein Durables vor `store.append`; nach `append` ist der Commit endgültig (ersetzt `INV-E1`…`E3`).
- **EN-2** Indizes haben weder einen eigenen Commit noch eine Kompensation. Ein Fehler beim Anwenden markiert die Sicht als defekt; sie wird aus Segmenten und WAL neu aufgebaut.
- **EN-3** Jede Leseoperation nimmt `&QueryScope`. Der Abfragepfad enthält kein `u64::MAX` und keine `TxId`.
- **EN-4** Update = neue Slots für geänderte Chunks + `Retire` der entfallenen; gleiche Chunks behalten den Slot.
- **EN-5** Ein Mandant je Anfrage aus dem Aufrufer; kein fester `TenantId::try_new(1)` im Commit (`A-10`).
- **EN-6** Kein `parking_lot`-Guard über `.await`; Lock-Ränge: `collections` < `consolidation_guard` < `kv_locks` < Blätter.
- **EN-7** Korrupte Datensätze ⇒ typisierter Fehler oder Quarantäne mit Zähler, nie `Err(_) => continue` (`collection/mod.rs:579-609`).

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V0` | Rot-Tests T-1, T-3, T-7a, T-7b, T-8, T-13, T-14, T-15, T-17, `PA-24` | rot aus benanntem Grund oder widerlegt |
| `V1` | `QueryScope`; `rank` einziehen, Gewichte an genau einer Stelle (`A-21`: `fusion.rs:21`, `rank/fusion/types.rs:258-260`, `normalized.rs:191,202`); Flat ∪ HNSW-Orchestrierung | T-18, B-8 |
| `V2` | Slots + Sichtbarkeitstabelle; HNSW/Flat/Text indizieren über Slots | T-1, T-11, T-4 |
| `V3` | Rückbau `transaction/{intent,compensating_actions,cleanup,db_transaction_commit,db_transaction_rollback}.rs` und Intent-Recovery; binärer Datensatz; Dokument-Manifest; Migration Alt-Schema | B-1, T-6, T-7a, `E2E-1` |
| `WP-00b` | `drop_collection`/`erase` verdrahten, Rotfall `test_tenant_drop_…` | `deletion_e2e` grün |
| `N9-ENGINE-1` | `EmbeddingBackend::Onnx` in `lifecycle.rs:161-176` entfernen / typisiertes `CapabilityUnsupported` (`E-52`, `D-85`) | roter Test zuerst |
| `F2.3` | Packer `recall`, Quittung | T-19 byte-gleich |
| `F2.4` | ACL-Bitmaps, Taint-Bitmap aus dem Ingest-Wächter | T-20, T-8, ACL-Property |
| `V4` | `load_index` entfernen; Start aus Manifest + `mmap` + WAL-Tail | B-7, T-13 |
| `V5` | synchrone Index-Traits, `rayon::join`; `graph` optional (`insert.rs:375-378`, `collections.rs:130-133`) | mit/ohne `graph`; 0 Graph-Keys ohne Feature |
| `WP-06` | `TenantId::DEFAULT = 1`, Keyspace-Migration `t:0:`→`t:1:` (`F3.1`) | Migrationsfixture + Crash-Test |
| `F3.3` | `FilterIndex` (`RoaringBitmap`), Teilausfall-Semantik `BestEffortDegrade`/`FailFast`/`RequirePrimarySignal`, Latenzbudget (`WP-13`, `WP-15`) | RRF 2×10k ≤ 600 µs; `hybrid_query_bench` p50 ≤ 2 ms, p99 ≤ 8 ms, ≤ 256 KiB/Query |
| `WP-08`/`WP-14` | `AutoExtractionState` als Feld der Collection (Default `Off`, `D-64`); `relate_*` atomar in einem Batch, echte `doc_id`, `RoleId` per `try_from`; Worker Start/Stop-Join ohne Task-Leak (nur Feature `graph`) | `relate`-Crash-Test alles-oder-nichts |
| `WP-11` | Clippy 0 + `-F`-Clippy-Integritätsgate (`D-85`) | `cargo clippy --lib --bins -- -F ...` |
| `WP-12` | Lock-Hierarchie-Test, `Send+Sync`, Loom für Commit-Publikation | `loom__engine` |

## Aufgenommen (`D-77`)

- **Aus `contextra-rank`:** `WP-RK-04` (Defaults, Kalibrierung `IsotonicCalibrator`) und `WP-RK-05` (allokationsarmer Kern) gelten als Teil von `search/fusion/`. `rrf.rs` wird beim Umzug nach Fusion, Gewichtung und Tie-Break geteilt. `ProvenanceRecord` geht nach `contextra-types`. `WP-RK-03` (Rückbau toter Module) erledigt sich, weil diese Module nicht umziehen.
- **Aus `contextra-db`:** `QueryRewriter` liegt in `contextra-ports`; der Re-Export entfällt (`E-51`, `E-52`).

## Rückbau

- Commit-Saga, alle `Compensate*Action`, `CommitLedger`, `CommitIntent` und `TxAllocator` als Sichtbarkeitsquelle.
- Altwert-Lesezugriffe vor dem Insert (`insert.rs:323,344-351,359-362`).
- Doppeltes `insert_text_only`/`upsert_text_only` (`insert.rs:19-99`).
- JSON-`StoredDocument` mit Embedding (`collection/mod.rs:81-101`).
- `N9-ENGINE-2`: entfällt mit der Intent-Recovery.

## Nicht-Ziele

Kein Reranker im Standardpfad, kein Netzwerk, keine Aussage zur Fälschungssicherheit oder Rechtskonformität (`D-75`).
