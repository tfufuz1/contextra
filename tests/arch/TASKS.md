# TASKS.md — tests/arch (Architektur-Gate gegen `capabilities.toml`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §3/§8/§9 · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §3 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen. **Baselines (`baseline_*.json`) nur mit reproduzierbarem Messbeleg ändern (Regel 6).**

---

## §1 Verifizierter Ist-Stand
- `tests/arch/src/lib.rs` hält `RING_TABLE` (`:28`) inkl. `contextra-infer-ollama`/`-onnx` (Ring 2, `:42-43`) und `contextra-db` (Ring 3, `:45`), obwohl beide `infer-*` nicht im Workspace liegen und `contextra-db` aufgelöst werden soll. Das Gate meldet `nicht in RING_TABLE eingetragen` (`:126`) für neue Crates.
- `capabilities.toml` führt `contextra-db` (`:52-63`, Capability `volatile-vault`) und Abhängigkeiten auf `contextra-db` (`:21`, `:256`).
- Arch-Tests: Miri (5×2) und ASan (8) **PASS**; `unsafe`-Inselprüfung nutzt `store=1`-Scanner-False-Positive (`G-03`, siehe `tools/unsafe_boundary_auditor.py`).

## §2 Offene Arbeitspakete
- [ ] **`WP-ARCH-02` (`F1.1`/`F1.7`/`F3.1`/`F0.2`) — Synchronisation bei Crate-Änderungen** · **Spezifikation:** Jede Aufnahme/Entfernung eines Crates (`contextra-db` entfernen, `infer-ollama`/`infer-onnx` aufnehmen, Vault-Capability streichen) ändert **im selben PR** `Cargo.toml`, `capabilities.toml`, `docs/SPEC.md` §3.1 + Anhang A und `RING_TABLE` (Regel 2). Test erzwingt Gleichheit: Menge(`RING_TABLE`) == Menge(Workspace-`members` ohne `tests/arch`/`bench`) == Menge(`capabilities.toml`-Crates); `may_depend_on` ⊇ tatsächliche Kanten aus `cargo metadata` (Ring-Richtung 0→4, keine Zyklen). **Gate:** `cargo test -p contextra-arch-tests`.
- [ ] **`WP-ARCH-01` (`F0.5`) — Gate-Härtung** · **Spezifikation:** zusätzliche Tests: (a) `#![forbid(unsafe_code)]` in allen Crates außer `contextra-sys`/`contextra-simd` (Quelltext-Prüfung statt Regex-Zählung ⇒ beseitigt `store=1`-False-Positive); (b) `autotests = false` ⇒ ≤ 8 `[[test]]`/Crate (`R-9`); (c) keine `bincode`-Abhängigkeit (nach `F1.5`); (d) `no_blanket_allow_deprecated` bleibt. **Gate:** `cargo test -p contextra-arch-tests`; Miri/ASan PASS bleibt.

## §3 Handoffs
- Läuft als CI-Gate für jeden Paket-PR; blockiert Crate-Aufnahmen ohne synchrone Doku.
