# PLAN — `contextra-rank` (aufgelöst)

> Rev. 9 · `D-77` · Stand 2026-12-05 · HEAD `ad9f3cd99`

Dieses Crate geht in `contextra-engine` auf (Paket `V1`). Der verbindliche Plan steht in `crates/contextra-engine/PLAN.md` §Aufgenommen (`search/fusion/`).

- **Was wandert:** Gewichtetes RRF und Top-k → `engine/src/search/fusion/`; `ProvenanceRecord` → `contextra-types`; ungenutzte Module (`M-07`, `WP-RK-03`) werden nicht mitgenommen.
- **Bis zum Umzug:** nur Fehlerbehebungen mit rotem Test; keine neuen Funktionen, keine Optimierung.
- **Beim Umzug (ein PR):** Code und Tests verhaltensgleich verschieben, Workspace-Member, `capabilities.toml`, `docs/SPEC.md` §3.1 und diesen Ordner entfernen.
- **Alte Fassung (Befunde, Messhistorie):** `git show ad9f3cd99:crates/contextra-rank/PLAN.md`
