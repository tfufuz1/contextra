# PLAN — `contextra-sync` (aufgelöst)

> Rev. 9 · `D-77` · Stand 2026-12-05 · HEAD `ad9f3cd99`

Dieses Crate geht in `contextra-store` auf (Paket `V3`). Der verbindliche Plan steht in `crates/contextra-store/PLAN.md` §Aufgenommen (`sync.rs`).

- **Was wandert:** Fassade `parking_lot` / `cfg(contextra_loom)` → `store/src/sync.rs`; `WP-01a` (Cfg-Umstellung) und `WP-02` (Loom-CI-Gate) gelten dort weiter.
- **Bis zum Umzug:** nur Fehlerbehebungen mit rotem Test; keine neuen Funktionen, keine Optimierung.
- **Beim Umzug (ein PR):** Code und Tests verhaltensgleich verschieben, Workspace-Member, `capabilities.toml`, `docs/SPEC.md` §3.1 und diesen Ordner entfernen.
- **Alte Fassung (Befunde, Messhistorie):** `git show ad9f3cd99:crates/contextra-sync/PLAN.md`
