# PLAN — `contextra-testkit`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Tooling (nur `[dev-dependencies]`)
> Norm: `docs/SPEC.md` §10.3; `D-67`, `D-68`, `D-76`. Alte Fassung (`WP-TK-01`…`04`): `git show ad9f3cd99:crates/contextra-testkit/PLAN.md`.

## Auftrag

Attrappen, `CrashVfs`/`FaultVfs`, `InMemoryStorageEngine` und das **Referenzmodell**, gegen das die Phase-V-Tests prüfen.

## Referenzmodell (`V0`)

`model::Db`: eine `BTreeMap<(doc_key, chunk_index), Chunk>` mit `ins_seq`/`ret_seq` je Chunk und einer monotonen `CommitSeq`. Operationen: `upsert`, `delete`, `erase`, `restart`, `as_of`. Das Modell liefert für jeden `s` die erwartete Treffermenge je Signal. Es ist naiv, hat keine Indizes und dient T-1, T-6, T-11 und T-17 als Orakel.

## Invarianten

- **TK-1** Attrappen bilden Produktionsverträge ab. Ein reines Protokollmodell (z. B. `loom_erasure.rs`) ist als solches gekennzeichnet und zählt nicht als Loom-Abdeckung.
- **TK-2** `CrashVfs` kann an jedem `write`/`sync_*`/`rename`/`sync_dir` abbrechen; Zustand danach = was ein echter Absturz hinterließe.
- **TK-3** Keine Produktcrate hängt normal von `testkit` ab.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V0-TK` | Referenzmodell + Generator für Operationsfolgen (Proptest, feste Seeds) | Modell-Selbsttests |
| `V3-TK` | `CrashVfs`-Absturzpunkte vor/nach Batch-Append; `InMemoryStorageEngine::append_batch` | T-6 |
| `NEU-TK-1` | Miri-taugliche `InMemoryVfs` (`sync_*` = Zustandsmaschine) | `store`-Tests unter Miri |
| `WP-TK-02` | Attrappen-Abbau (`erasure_mocks.rs` verkleinern), Kennzeichnung Protokollmodelle | `verify.sh -p contextra-testkit` |
| `WP-TK-03` | `KvPair` + Conformance mit `limit`-Zähl-Double (nach `ports` `WP-05`) | `conformance::storage` |
| `WP-TK-01/04` | Clippy 0; `mocks.rs` ≤ 8 Test-Binaries | Clippy |
