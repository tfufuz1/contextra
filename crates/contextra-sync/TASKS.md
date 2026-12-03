# TASKS.md — contextra-sync (Ring 0)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Ist-Stand
`loom__sync` ist PASS (1 Modell). Das `cfg(loom)`-Schaltprinzip kollidiert mit Fremd-Crates (tokio) — siehe `contextra-mvcc` `WP-02a`.

## §2 Offene Arbeitspakete
- [ ] **`WP-01a` (`F1.4`) — Cfg-Umstellung `loom` → `contextra_loom`**
  - **Scope:** `src/lib.rs`, `Cargo.toml`, Workspace-`Cargo.toml` (`check-cfg`) · **Spezifikation:** alle `#[cfg(loom)]`/`cfg(not(loom))` → `contextra_loom`; Parität `RwLock::try_{read,write}` zwischen `parking_lot`- und Loom-Variante (`PLAN.md` `WP-01`). **Gate:** `loom__sync` PASS mit `--cfg contextra_loom`; `cargo check --workspace` ohne `unexpected_cfgs`-Fehler.
- [ ] **`WP-02` (`F4.1`) — Loom-CI-Gate** · **Spezifikation:** Nightly-Job führt `loom__{sync,mvcc,store,engine,graph,vector}` mit `RUSTFLAGS=--cfg contextra_loom`; Attrappen-Check: jedes Loom-Test-Crate muss ≥ 1 Symbol aus dem Produktions-Crate importieren (Skript-Test in `tools/tests/`). **Gate:** Runner meldet 0 Attrappen.

## §3 Handoffs
- **Liefert an:** `mvcc`, `store`, `engine`, `vector`, `testkit` (einheitliches Loom-Cfg).
