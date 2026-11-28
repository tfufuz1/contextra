---
title: "Lock-Rangordnung (RULE-05)"
kind: spec
status: normativ
source: MSA v2.0 §4, R-5
---

**RULE-05 Nebenläufigkeit.** Ring 0 ohne `tokio`; `async` erst in Store-Rändern, Engine, Fassade. Kein `.await` unter Sync-Lock. Kein `block_on` in Erase-/Purge-Pfaden (G-1). Blockierende Datei-I/O in async nur über `spawn_blocking`. Schreibende Locks nie über unbeschränkt lange I/O.


Lock-Rangordnung des Stores, Erwerb strikt aufsteigend:

| Rang | Lock |
| --- | --- |
| 100 | `DOCUMENT_INTENT` |
| 150 | `ERASURE_KERNEL` |
| 200 | `COMMIT_MUTEX` |
| 300 | `FLUSH_MUTEX` |
| 350 | `CATALOG_MUTEX` |
| 400 | `STATE_RWLOCK` |
| 500 | `WAL_TRUNCATE` |
| 600 | `SSTABLES_RWLOCK` |
| 700 | `MEMTABLE_SHARDS` |
| 800 | `MANIFEST_MUTEX` |
| 900 | `OBSERVER_REGISTRY` |
| 950 | `BLOCK_CACHE` |
| 960 | `ERASURE_GATE` |

 Rang 150 wird nie über einen Layer-Aufruf gehalten. Außerhalb des Stores: `collections (RwLock) → kv_locks → embedder (RwLock)`. 
