# `contextra-rank` — Status & Entwickler-Kommunikation (`STATUS.md`)

> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1) · Stand: 2026-12-01

## 1. Aktueller Gesamtstand

- **Phase:** Spezifikations-Synchronisation auf MSA v3.1 (`R0`–`R4` Vorbereitung).
- **Letzter verifizierter Build-/Test-Stand:** Statischer Audit am `HEAD` (`a4dfa1e79`). Aktuell kompilieren noch die Altmodule (`dibud`, `explain`, `metrics`, `conformal`, `platt`, `drift`, `local_types`), die in `WP R0.3b` (`D-33`) entfernt werden.
- **Aktive Blocker:** Keine technischen Blocker; `WP-RK-01` (`R0.1`) und `WP-RK-02` (`R0.3b`) stehen zur Umsetzung an.

---

## 2. Work-Package-Board

| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- |
| **WP-RK-01** | Test-Binaries konsolidieren (`R0.1`) | `TODO` | – | `Cargo.toml`, `tests/*` | – | `autotests = false` + ≤ 8 Test-Binaries einrichten |
| **WP-RK-02** | Rückbau toter Ranking-Module (`R0.3b` / `D-33`) | `TODO` | – | `Cargo.toml`, `src/lib.rs`, `src/{dibud,explain,metrics,drift,local_types}`, `src/fusion/global.rs`, `src/calibration/{conformal,platt}.rs` | `WP-RK-01` | Aufrufer in `engine`/`mcp` prüfen, dann Module entfernen |
| **WP-RK-03** | Gewichtete RRF-Defaults (`1.0/0.65/0.35`) & `ContextraError`-Fix (`R2.4`) | `TODO` | – | `src/fusion/rrf.rs`, `src/fusion/types.rs` | `WP-RK-02`, `R1.1` | Normative RRF-Defaults & Tests ergänzen |

---

## 3. Offene Übergaben / Handoff-Notizen

- `[2026-12-01] [Principal-Eng] [WP-RK-02]:` Vor dem Löschen von `explain.rs` prüfen, ob `contextra-mcp` (`contextra_explain`) bereits vollständig auf `ProvenanceRecord` umgestellt ist (`docs/SPEC.md` §7.6: `contextra_explain` gibt den echten `ProvenanceRecord` zurück).
- `[2026-12-01] [Principal-Eng] [WP-RK-03]:` In `src/fusion/types.rs:39` wird `ContextraError::InvalidInput(format!(...))` direkt konstruiert — bei `R1.1` (`ContextraError` mit `Box<str>`) auf `ContextraError::invalid_input(...)` umstellen.
