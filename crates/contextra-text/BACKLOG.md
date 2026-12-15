# Backlog: `contextra-text`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-text --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-text`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-400` bis `B-449`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-45c` | P3 | Suche abbrechbar machen: neuer Aufruf mit `should_stop: &dyn Fn() -> bool`, geprüft alle 256 Kandidaten. Vertrag: Wurzel, `B-45`. | — | `D-186` | Soll |
| `B-400` | P2 | Fachwortschätze (`legal`, `medical`) hinter optionalem Cargo-Feature `domain-vocabs` entkoppeln (im CLI standardmäßig an, für schlanke Edge-/Robotik-Builds abwählbar). | — | `D-195` | Soll |
| `B-401` | P2 | D-94-Scanner: `unwrap_or(u64::MAX)` in `src/inverted/index_struct.rs` Zeile 616. Vermutlich kein Sequenzbezug, Einordnung offen. | — | `D-94` | Verifiziert |
| `B-402` | P2 | D-94-Scanner: `unwrap_or(u64::MAX)` in `src/erasure.rs` Zeilen 462, 466. Vermutlich kein Sequenzbezug, Einordnung offen. | — | `D-94` | Verifiziert |
| `B-53f` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt das entfernte Feature `docid-128`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Ändert sich die Analyse, muss sich der Analyzer-Fingerabdruck ändern, sonst nutzt die Engine veraltete Textsegmente.
