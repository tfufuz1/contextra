# PLAN — `contextra-mvcc` (aufgelöst)

> Rev. 9 · `D-77` · Stand 2026-12-05 · HEAD `ad9f3cd99`

Dieses Crate geht in `contextra-store` auf (Paket `V3`). Der verbindliche Plan steht in `crates/contextra-store/PLAN.md` §Aufgenommen (`txn/`).

- **Was wandert:** `TxBuffer` → `store/src/txn/buffer.rs`; `SnapshotRegistry`/`PinGuard` → `store/src/txn/pins.rs`; SSI (`ssi.rs`, `seq_log.rs`, `committed.rs`) nur, wenn `PA-24` eine Anomalie ohne SSI belegt, sonst löschen. `F1.0` ruht bis `PA-24`.
- **Bis zum Umzug:** nur Fehlerbehebungen mit rotem Test; keine neuen Funktionen, keine Optimierung.
- **Beim Umzug (ein PR):** Code und Tests verhaltensgleich verschieben, Workspace-Member, `capabilities.toml`, `docs/SPEC.md` §3.1 und diesen Ordner entfernen.
- **Alte Fassung (Befunde, Messhistorie):** `git show ad9f3cd99:crates/contextra-mvcc/PLAN.md`

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `M-7` | SSI-Register: Kapazität durch Vergröberung (älteste Buckets zuerst zusammenfassen) statt Abweisung; auch `validate_and_register`/`validate_and_record` halten die Grenze | `verify.sh -p contextra-mvcc`, `tests/ssi_capacity_proptest.rs` |
