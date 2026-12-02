# TASKS.md — contextra-sync (Ring 0)

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Ist-Stand
`loom__sync` ist PASS (1 Modell). Das `cfg(loom)`-Schaltprinzip kollidiert mit Fremd-Crates (tokio) — siehe `contextra-mvcc` `WP-02a`.

## §2 Offene Arbeitspakete
- [ ] **`WP-01a` (`R1.2`) — Cfg-Umstellung `loom` → `contextra_loom`**
  - **Scope:** `src/lib.rs`, `Cargo.toml`, Workspace-`Cargo.toml` (`check-cfg`) · **Spezifikation:** alle `#[cfg(loom)]`/`cfg(not(loom))` → `contextra_loom`; Parität `RwLock::try_{read,write}` zwischen `parking_lot`- und Loom-Variante (`PLAN.md` `WP-01`). **Gate:** `loom__sync` PASS mit `--cfg contextra_loom`; `cargo check --workspace` ohne `unexpected_cfgs`-Fehler.
- [ ] **`WP-02` (`R4.1`) — Loom-CI-Gate** · **Spezifikation:** Nightly-Job führt `loom__{sync,mvcc,store,engine,graph,vector}` mit `RUSTFLAGS=--cfg contextra_loom`; Attrappen-Check: jedes Loom-Test-Crate muss ≥ 1 Symbol aus dem Produktions-Crate importieren (Skript-Test in `tools/tests/`). **Gate:** Runner meldet 0 Attrappen.

## §3 Handoffs
- **Liefert an:** `mvcc`, `store`, `engine`, `vector`, `testkit` (einheitliches Loom-Cfg).
