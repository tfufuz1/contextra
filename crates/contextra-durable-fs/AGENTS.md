# AGENTS.md — `contextra-durable-fs`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-durable-fs` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-sys`, `contextra-types` |
| Features (`Cargo.toml`) | `crc`, `default`, `inspect`, `serde`, `std`, `tracing` |
| Detailspezifikation | `docs/contextra-durable-fs_SPEZIFIKATION.md` |
| Testbefehl | `cargo test -p contextra-durable-fs --locked` |

## Zweck und Module
`vfs` (`RealFs` und Abstraktion), `journal` (append-only mit Prüfsummen), `health` (`AtomicHealthState`, fail-closed), `scrub`, `fault_injector`, `platform`, `error` (`DurableFsError`).

## Harte Regeln
- **INV-FSYNC-1:** Schlägt ein Flush fehl, wird das Handle vergiftet. Auf demselben Deskriptor folgt kein Schreibzugriff mehr.
- **INV-VFS-ATOMIC-1:** Atomare Ersetzung läuft über temporäre Datei, `fsync` und Rename. Die Reihenfolge darf nicht ohne bestandene Crash-Tests verändert werden.
- Der Health-Zustandsautomat bleibt fail-closed. Übergänge sind explizit.
- Jede Änderung an Schreib- oder Rename-Logik braucht einen Crash-Test über den `fault_injector`.
- Keine Abhängigkeit zu höheren Crates (Manifest: `ports`, `sys`, `types`).

## Verifikation
- `cargo test -p contextra-durable-fs --locked`
- `cargo test -p contextra-durable-fs --features inspect --locked`
- `cargo bench -p contextra-durable-fs` (`benches/fs_bench.rs`)

## Fachliche Schwerpunkte
Crash-Matrizen, Fault-Injection, Property-Tests für Journal-Recovery, Verifikation von Verzeichnis-Sync.

## Optimierungsfokus
Batching von `fsync`; Vermeidung unnötiger Syncs; Journal-Kompaktierung ohne Verlust der Recovery-Garantie.

## Bekannte Befunde
- **Reife-Widerspruch (E-DOC-06):** Manifest `beta`, `README.md` (Zeile 9) „Stabil / Produktionsreif“. Gilt das Manifest. Die README-Angabe wird nur mit Testnachweis oder ADR angehoben.
