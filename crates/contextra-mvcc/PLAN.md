# PLAN — `contextra-mvcc` (aufgelöst)

> Rev. 10 · `D-77`, `D-79`, `D-83` · Stand 2026-12-07 · HEAD `55e121e26`

Dieses Crate geht in `contextra-store` auf (Paket `V3`). Der verbindliche Plan steht in `crates/contextra-store/PLAN.md` §Aufgenommen (`txn/`).

- **Was wandert:** `TxBuffer` → `store/src/txn/buffer.rs`; `SnapshotRegistry`/`PinGuard` (mit gelocktem `pin_current`/`gc_horizon`, Loom L1, `D-79`) → `store/src/txn/pins.rs`. `PA-24` ist entschieden (`D-83`): SSI (`ssi.rs`, `seq_log.rs`, `committed.rs`, `ReadSet`) wird in `V3` gelöscht; `F1.0` entfällt.
- **Bis zum Umzug:** nur Fehlerbehebungen mit rotem Test; keine neuen Funktionen, keine Optimierung.
- **Erledigte Fehlerbehebungen:** `WP-1` (Befund `U-02` / Audit `F-19`, `D-78`): `m7_full_register_does_not_reject_disjoint_transactions` aktiviert; Coarsening in `validate_and_register`/`confirm`/`validate_and_record` ergänzt und `CommittedWrites::coarsen_to_before` auf Alt-Bucket-Merge-Priorität umgestellt; Proptest + 1-Mio.-Commit-Test + 2 Loom-Modelle ergänzt.
- **Beim Umzug (ein PR):** Code und Tests verhaltensgleich verschieben, Workspace-Member, `capabilities.toml`, `docs/SPEC.md` §3.1 und diesen Ordner entfernen.
- **Alte Fassung (Befunde, Messhistorie):** `git show ad9f3cd99:crates/contextra-mvcc/PLAN.md`
