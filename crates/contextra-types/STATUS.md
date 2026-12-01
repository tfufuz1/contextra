# STATUS.md — `contextra-types`

> Live-Board. Inhalte der Pakete: `PLAN.md`. Hier nur Status, Locks, Handoffs.

## Gesamtstand
- **Phase:** Spezifikation auf `docs/SPEC.md` (MSA v3.1, 2026-12-01) erstellt; Umsetzung über Master-Phasen `R0.3a`, `R1.1`, `R2.4`.
- **Verifiziert:** Statische Code-Inspektion gegen `docs/SPEC.md` §3.2, §4 (`R-6`, `R-7`), §6.2 (`S-04`), §7.1 (`D-37`).
- **Aktive Warnung:** `ContextraError` ist aktuell > 24 B und enthält noch `bincode` (`RUSTSEC-2025-0141`); `TenantId::DEFAULT` steht im IST noch auf `Self(0)` (`SYSTEM`).

## Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Erasure-Typen rückbauen (`R0.3a`) | TODO | – | `src/{erasure,lib,ids,refs,witness}.rs` | – | Mit `R0.3a` starten |
| `WP-02` | `ContextraError` ≤ 24 B & `bincode` raus (`R1.1`) | TODO | – | `Cargo.toml`, `src/{error,error_dto,schema}.rs` | `WP-01` | `Box<str>` + `Box<...Detail>` + Assert |
| `WP-03` | `TenantId::DEFAULT = TenantId(1)` (`R2.4`) | TODO | – | `src/types/domain/ids.rs` | `WP-01` | `Self(1)` setzen + Workspace prüfen |
| `WP-04` | Test-Konsolidierung & Clippy-Hygiene (`R-9`) | TODO | – | `Cargo.toml`, `tests/*.rs` | `WP-02`, `WP-03` | Nach `WP-02`/`WP-03` |

## Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Principal/Spec] [WP-02]`: Änderungen an `ContextraError` (`Box<str>`, entfernte/neue Varianten) erfordern `./scripts/verify.sh --workspace` (siehe Root `AGENTS.md` §5).
- `[2026-12-01] [Principal/Spec] [WP-03]`: Umstellung `TenantId::DEFAULT = TenantId(1)` muss koordiniert mit `contextra-engine` (`R2.4`, Legacy-Migration nach `t:1:`) erfolgen.

## Regel für Kompaktheit
Erledigte Detailnotizen verdichten; `STATUS.md` bleibt unter 80 Zeilen.
