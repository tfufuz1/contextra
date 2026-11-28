# WP E2 (Teil) – Löschtests und Koaleszenz-Fix

**Befund 1 (Koaleszenz, rot belegt):** `Contextra::erase(…, AwaitLevel::Purged)` setzte `first_seen = now − window`. Die monotone Uhr war kurz nach Start ~0,2 s; die Subtraktion sättigte auf 0 und der Job wurde erst nach 300 s fällig. Test `erasure::api::tests::await_purged_starts_purge_without_coalescing_delay`: rot ohne Fix („kein Purge innerhalb von 10 s“), grün mit Fix.
**Fix:** `JobSched.skip_coalescing` statt rückdatiertem Zeitstempel (`engine/src/erasure/{driver,api}.rs`).

**Befund 2 (blockiert, nicht behoben):** `test_tdel_1_canary_bytes_erased_after_erase_purged` bleibt rot. Der Job erreicht `Gated`, dann `Failed{SsTableAllLevels, Retryable}`, nach 10 Versuchen `Quarantined`. Ursache: `KernelStoreScanner` (SSTable-Zeuge, `store/src/erasure/purge_lsm.rs:~745`) meldet jede SSTable, deren Schlüsselbereich den Mandanten-Präfix überlappt, als Rest; der Verify-Schritt verlangt `remaining == 0`, also Rückkehr in Purge, ohne dass der Erase-Kern Bereiche ausschließt. Das entspricht K-51 (WP E4, `docs/SPEC.md` §9), das nach E0 und S1 kommt. Der Test ist **nicht** grün gemeldet; er bleibt rot bis E4.
**Abbruch:** Im Test lief `erase` bis zum Timeout; in der Diagnose zeigte sich `Gated` ohne Fortschritt über 20 s (Fenster-Befund oben), danach die Quarantäne.

**Befund 3 (Baseline):** `test_delete_is_retire_not_purge` grün (D-01).

**Offen:** E4 (K-51). `test_tdel_3` (wertlos laut Plan §6.2) noch nicht ersetzt.
