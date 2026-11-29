# AGENTS.md — `contextra-sync`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-sync` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | – (keine internen Abhängigkeiten) |
| Features (`Cargo.toml`) | – |
| Detailspezifikation | – (Entscheidung D-02, Plan WP-A; Register in `docs/ENTSCHEIDUNGEN.md`) |
| Testbefehl | `cargo test -p contextra-sync --locked` |

## Zweck und Module
Einheitliche Sync-Primitive (Entscheidung D-02). Im Normalbau Re-Exports aus `parking_lot` und `std` ohne Laufzeitkosten. Unter `cfg(loom)` Loom-Typen hinter derselben, an `parking_lot` angelehnten Schnittstelle (ohne Poisoning).

Bewusst nicht enthalten: `Condvar` (die `wait`-Signaturen von `parking_lot` und Loom sind unvereinbar), `ArcSwap` (D-15; erst mit dem ersten Verbraucher und ADR-Eintrag), `UnsafeCell` (noch kein Verbraucher).

## Harte Regeln
- `#![forbid(unsafe_code)]` bleibt bestehen.
- Neue Primitive nur mit Verbraucher und ADR-Eintrag.
- Jeder neue Re-Export braucht ein Loom-Gegenstück hinter `cfg(loom)`.
- Poisoning wird wie bei `parking_lot` ignoriert.
- Interne Abhängigkeiten: keine. Externe: `parking_lot` (normal), `loom` (nur `cfg(loom)`).
- **Drift:** Das Crate fehlt in SPEC §3.1, wird aber von `mvcc` und `store` genutzt (E-DOC-10).

## Verifikation
- `cargo test -p contextra-sync --locked`
- `RUSTFLAGS="--cfg loom" cargo test -p contextra-sync --test loom_facade --locked`

## Optimierungsfokus
Im Normalbau keine zusätzliche Indirektion; reine Re-Exports.

## Bekannte Befunde
- **E-DOC-10 (offen):** Aufnahme in SPEC §3.1 ausstehend.
