# Backlog: `contextra-text`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-text --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-text`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-400` bis `B-449`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-45c` | P3 | Suche abbrechbar: `search_stoppable` mit `should_stop`, geprueft alle 256 Kandidaten. Code und Test `abbruch_prueft_alle_256_kandidaten` committed. UNGEPRUEFT: Rot-Lauf nicht beobachtet, `clippy --all-targets` Exit-Code nicht belegt. Nachpruefen. Vertrag: Wurzel, `B-45`. | — | `D-186` | Ungeprüft |
| `B-400` | P2 | Fachwortschätze (`legal`, `medical`) hinter optionalem Cargo-Feature `domain-vocabs` entkoppeln (im CLI standardmäßig an, für schlanke Edge-/Robotik-Builds abwählbar). | — | `D-195` | Soll |
| `B-53f` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt das entfernte Feature `docid-128`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Ändert sich die Analyse, muss sich der Analyzer-Fingerabdruck ändern, sonst nutzt die Engine veraltete Textsegmente.
