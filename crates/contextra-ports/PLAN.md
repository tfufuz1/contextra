# PLAN — `contextra-ports`

> Rev. 10 · Stand 2026-12-07 · HEAD `55e121e26` · Ring 0/B · Änderungen ⇒ `./scripts/verify.sh --workspace`
> Norm: `docs/SPEC.md` §3.1, §6.4, §6.5, §6.9; `D-66`, `D-67`, `D-71`, `D-72`, `D-75`, `D-84`, `D-86`.
> Alte Fassung (`WP-01`…`WP-06`): `git show ad9f3cd99:crates/contextra-ports/PLAN.md`.

## Auftrag

Schmale Traits an echten Austauschgrenzen: Dateisystem, Zeit, Zufall, Store, Embedding, Löschkern, Indizes. Ein Trait ohne zweite Implementierung (Test-Attrappe zählt) wird gestrichen.

## Soll-Verträge

| Trait | Vertrag Rev. 9 | Paket |
| --- | --- | --- |
| `StorageEngine` | `append_batch(Batch) -> CommitSeq` (ein `fsync`); `snapshot_seq()`; `get_at`/`multi_get_at`/`scan_*` nur mit `CommitSeq`; `KvPair = (Bytes, Bytes)` mit `limit`-Pushdown | `V1`, `V3`, `WP-05`, `WP-06` |
| `CommitApplier` | synchroner Kernel-Port (`apply_batch(&DurableBatch) -> Result<()>`, `freeze_at(CommitSeq) -> Result<FrozenViews>`), trennt Ring-1-Store sauber von Ring-3-Engine (`D-86`; `Err` ⇒ Poison, kein `catch_unwind`) | `V3`, `V4` |
| `VectorIndex`, `TextIndex`, `GraphIndex` | nur `search(&QueryScope, …)`; kein `search` ohne Sequenz, kein `search_at`-Default (`vector_index.rs:86-112`); kein `commit`/`rollback`; Anwenden = `apply(&Batch, CommitSeq)` | `V1`, `V3` |
| dieselben | synchron, ohne `async` (`D-72`) | `V5` |
| `Vfs` | `sync_dir` gibt `Result<DirSyncStatus>` (`Synced \| UnsupportedOnPlatform`) zurück (`D-84`: kein Self-Poisoning auf Windows, echte I/O-Fehler ⇒ `Err`); Temp-Schema `.{ziel}.{pid}.{zähler}.tmp` | `WP-04` |
| `ErasureLayer`, `ErasureKernel`, `ReadGate`, `ResolvedScope` | bleiben; G1 liefert eine Bitmap für `QueryScope.allowed` | `WP-03`, `F2.4` |
| `EmbeddingProvider`, `Reranker`, `Clock`, `Rng`, `QueryRewriter` | unverändert | – |

## Rückbau

- `checkpoint.rs`: entfällt, falls nach `D-77` kein zweiter Implementierer bleibt (`rg`-Nachweis in `V4`).
- `report_signer.rs`: entfällt. Die Quittung (`D-75`) rechnet die Engine.
- Ungenutzte Erasure-Items (`ProgressSink`, `Cancel`, `IoBudget`, `PressureHint`): nur bei 0 Nutzern.
- Index-Transaktionsmethoden (`commit`, `rollback`, `stage_*`) mit `V3`.

## Invarianten

- **PO-1** Kein Trait nimmt eine Sichtbarkeit als `u64` oder `TxId`.
- **PO-2** Konformitätstests (`conformance.rs`) decken jede Implementierung ab, auch `InMemoryStorageEngine` aus `testkit`.
- **PO-3** Ring 0: `async` nur an echten I/O-Rändern (`Vfs`, `EmbeddingProvider`).

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V1-PO` | `&QueryScope`; Sequenz-lose Lese-APIs entfernen | Arch-Gate kein `u64::MAX` im Query-Pfad |
| `V3-PO` | `append_batch`, `apply`; Index-Commits entfernen | `verify.sh --workspace` |
| `WP-03` | Erasure-Restaudit | 0 tote `pub` |
| `WP-04` | `sync_dir`-Vertrag + Conformance | Conformance grün |
| `WP-05`/`WP-06` | `KvPair`, `multi_get_at` (nach Pilot, `F3.2`) | Conformance Default vs. LSM |
| `V5-PO` | Index-Traits synchron | Arch-Gate kein `block_on` |
