# AGENTS.md — `contextra-gui`

> Crate-spezifische Governance. Ergänzt `/AGENTS.md`. Norm: `docs/SPEC.md` §8.10, `D-65`.

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `crates/contextra-gui` / 4 / C / alpha |
| Unsafe | nein (`forbid`) |
| Interne Abhängigkeiten | `contextra`, `contextra-types` |
| Implementierungsspezifikation (verbindlich) | [PLAN.md](PLAN.md), Pakete in [TASKS.md](/TASKS.md) |

## Harte Regeln
- `api`, `state`, `actions`, `worker`, `backend`, `text` importieren kein egui.
- Commands entstehen nur in `actions.rs`; die Bestätigung ist UI-Zustand, nie ein Command-Feld.
- Die Sperre `SINGLE_DOCUMENT_DELETION_ENABLED` fällt erst mit `D-49` und grünem Test.
- Dokumentdaten nur als Klartext; keine Inhalte oder Suchtexte in Logs.
- Kein Netzwerk, keine Subprozesse, kein `HashMap`.

## Verifikation
```
./scripts/verify.sh -p contextra-gui
cargo clippy -p contextra-cli --features gui-demo --all-targets -- -D warnings
cargo clippy -p contextra-gui --features window,mock --all-targets -- -D warnings
cargo run -p contextra-cli --features gui-demo -- gui --demo
```
Ohne die Feature-Läufe bleiben `app.rs` und `views/` ungeprüft.
