# TASKS.md — contextra-crypto (Ring 0)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| Clippy / `RUSTSEC-2026-0620` | **ERLEDIGT** (F1.1-Rückbau, `clippy` 0, `cargo deny`/`audit` PASS am 02.12.) | Inventar §0.1 |
| `B-04` Fuzz-Manifest | **DEFEKT:** `fuzz/Cargo.toml` `[lints] workspace = true` ohne `[workspace.lints]` ⇒ `wal_hmac_chain_verify_fuzz` baut nicht | `fuzz/Cargo.toml:1-10` |
| `loom__crypto` | **SKIPPED** (kein Modell) | `summary.md` |
| Workspace-Nutzung | `store` hängt von `contextra-crypto` ab (WAL-HMAC/`KeyManager`) — Kernmodule bleiben; Legacy-Module bereits entfernt | `capabilities.toml` |

## §2 Offene Arbeitspakete
- [ ] **`WP-03` (`F0.5`) — Fuzz-Manifest** · **Spezifikation:** `[lints] workspace = true` im Fuzz-Manifest durch explizite Lint-Tabellen ersetzen (oder `[workspace.lints]` spiegeln); `cargo fuzz build` + 60-s-Smoke für `wal_hmac_chain_verify_fuzz` (Korpus: gültige Kette, abgeschnittene Kette, vertauschte Einträge). **Gate:** Fuzz-Target baut und läuft 0 Crashes.
- [ ] **`WP-04` (`F1.3`) — `ContextraError`-Sync (`R-6`)** · **Depends on:** `types` `WP-03`. **Gate:** `./scripts/verify.sh -p contextra-crypto`.
- [ ] **`NEU-CR-1` (`F1.4`) — Schlüsselhygiene für WAL (`D-06`)** · **Spezifikation:** `KeyManager` liefert `Zeroizing<[u8; 32]>`; Datei-Persistenz des Schlüssels nur mit Modus `0600` (Prüfung + Test, Fehler bei `0644`); `Debug` darf keine Schlüsselbytes ausgeben (Test). **Gate:** `cargo test -p contextra-crypto`.
- [ ] **`loom__crypto`** — entweder Loom-Modell für nebenläufigen Key-Zugriff **oder** Eintrag im Runner „nicht anwendbar (kein geteilter Zustand)“ mit Begründung statt `SKIPPED`.

## §3 Handoffs
- **Liefert an:** `store` (`WP-W1`: `KeyManager`, `0600`).
