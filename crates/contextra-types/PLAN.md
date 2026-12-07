# PLAN — `contextra-types`

> Rev. 10 · Stand 2026-12-07 · HEAD `55e121e26` · Ring 0/B · Änderungen ⇒ `./scripts/verify.sh --workspace`
> Norm: `docs/SPEC.md` §4 (`R-6`, `R-7`), §5.1, §6.9; `D-37`, `D-66`, `D-68`, `D-71`, `D-77`, `D-79`, `D-81`, `D-86`, `D-87`.
> Alte Fassung (`WP-01`…`WP-05`, Baseline): `git show ad9f3cd99:crates/contextra-types/PLAN.md`.

## Auftrag

Gemeinsame Werttypen ohne Logik und ohne I/O. Hier liegt jedes Byte-Layout, das mehr als ein Crate liest.

## Soll-Typen

| Typ | Vertrag | Paket |
| --- | --- | --- |
| `CommitSeq(u64)` | einzige Sichtbarkeitszeit; kein `From<u64>`/`From<TxId>`/`Into<TxId>`, nur `from_wire` (`D-79`) | `V1` |
| `ChunkSlot(u32)` | dicht je `(TenantId, CollectionId, GenerationId)`, append-only; Renummerierung nur in `compact()` (`D-86`) | `V1` |
| `CollectionId(u32)`, `CollectionName`, `GenerationId(u64)` | kanonischer Name (`1..=64` ASCII `[a-zA-Z0-9_-]`), dichte Katalog-ID, Generationszähler (`D-86`, `D-87`) | `V1`/`F1.3` |
| `QueryScope { seq, tenant, allowed: RoaringBitmap, exclude_tainted }` | einziger Lese-Eingang aller Signale | `V1` |
| `ProvenanceRecord` | aus `contextra-rank` (`D-77`) | `V1` |
| Datensatz `t:{tenant}:c:{col_id}:r:{slot_be32}` | binär (`D-86`): Header (Version, Flags), kompakte Metadaten, Text einmal; Golden-Fixture + Kompatibilitätstest | `V3` |
| `ContextraError` | ≤ 24 B (`Box<str>`, `Box<Detail>`), inkl. `Poisoned{cause}`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable`, `AlreadyLocked`, `NeedsMigration`, `WalTailAmbiguous` (`D-81`) | `WP-03`/`F1.3` |
| `DurabilityMode` | `Synced` (Default, einzige Crash-Garantie), `Buffered`, `MemoryOnly`; der Store hat kein Duplikat | `WP-04` |
| `TenantId::DEFAULT` | `TenantId(1)` | `WP-05` (`F3.1`) |

## Invarianten

- **TY-1** `size_of::<ContextraError>() <= 24` als `const`-Assert.
- **TY-2** Kein `bincode`; persistierte Bytes ändern sich nur mit Migration, Fixture und Kompatibilitätstest (Regel 3).
- **TY-3** Keine Abhängigkeit auf andere Contextra-Crates.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V1-TY` | `CommitSeq`, `ChunkSlot`, `QueryScope`, `ProvenanceRecord` | `verify.sh --workspace` |
| `V3-TY` | Datensatzformat `r:{slot}` | Golden + Kompatibilität |
| `WP-03` | Offen: Punkte 1, 3, 4 (≤ 24 B, `bincode` raus, `API.md`) | Assert, `cargo deny check` |
| `WP-04` | `store` konsumiert `DurabilityMode` | kein Duplikat (`rg`) |
| `WP-02` | Erasure-Typen: ungenutzte `pub` abbauen | `dead_code`-Ratchet |
| `WP-05` | `TenantId::DEFAULT = 1` | mit `engine` `WP-06` |
| `P-11` | echte `types_bench` | Bench mit Schwelle |
| `WP-P0` | Clippy 0 + `-F`-Clippy-Integritätsgate (`D-85`) | `cargo clippy --lib --bins -- -F ...` |

## Rückbau

`DocId` als 64-Bit-Hash bleibt nur als externe Identität `(doc_key, chunk_index)`. Der Index rechnet ausschließlich mit `ChunkSlot`. `docid-128` entfällt, sobald kein Index mehr `DocId` hält (`V2`).
