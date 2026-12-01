# STATUS.md — `contextra-ports`

> Live-Board. Inhalte der Pakete: `PLAN.md`. Hier nur Status, Locks, Handoffs.

## Gesamtstand
- **Phase:** Spezifikation auf `docs/SPEC.md` (MSA v3.1, 2026-12-01) erstellt; Umsetzung über Master-Phasen `R0.2`, `R0.3a`, `R1.1`, `R2.1`.
- **Verifiziert:** Statische Code-Inspektion gegen `docs/SPEC.md` §3.2, §4 (`R-4`), §6.4 (`S-05`).
- **Aktive Warnung:** `StorageEngine` nutzt im IST noch `Vec<(Vec<u8>, Vec<u8>)>` (Allokations-Engpass vor `R2.1`); `license`, `plugin` und `scanner`/Erasure-Traits sind noch vorhanden bis `R0.2`/`R0.3a`.

## Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | `license` & `plugin` entfernen (`R0.2`) | TODO | – | `src/{license,plugin,policy,lib}.rs` | – | Mit `R0.2` starten |
| `WP-02` | `scanner` & Erasure-Traits entfernen (`R0.3a`) | TODO | – | `src/{scanner,lib,contract_tests}.rs` | `WP-01` | Nach `WP-01` |
| `WP-03` | `Vfs::sync_dir` `DirSyncUnavailable` (`R1.1`) | TODO | – | `src/{vfs,contract_tests}.rs` | `WP-02` | Nach `WP-02` |
| `WP-04` | `StorageEngine` `KvPair = (Bytes, Bytes)` (`R2.1`) | TODO | – | `src/{storage,checkpoint,contract_tests}.rs` | `WP-03` | Koordiniert mit `store` in `R2.1` |

## Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [Principal/Spec] [WP-04]`: Umstellung auf `KvPair = (Bytes, Bytes)` bricht alle `StorageEngine`-Impls (`contextra-store`, `contextra-testkit`, Mocks in `checkpoint`/`text`/`engine`) — muss im selben `R2.1`-PR mit `./scripts/verify.sh --workspace` landen.

## Regel für Kompaktheit
Erledigte Detailnotizen verdichten; `STATUS.md` bleibt unter 80 Zeilen.
