# Backlog: `contextra-ingest`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ingest --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ingest`).
- **Änderungen wirken auf:** Fassade.
- **Neue Kennungen:** `B-600` bis `B-649`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-600` | P2 | Frühere Befunde am Code nachprüfen und dann beheben oder streichen: PDF-Extraktion ohne echte Speichergrenze (`src/limits.rs` begrenzt Seiten und entpackte Bytes), kein getrennter Prozess für fehlerhafte Dateien. Test: präpariertes PDF unter `ISO_MEM=1G`. | — | — | Ungeprüft |
| `B-601` | P2 | PDF-, DOCX-, RTF-, LaTeX- und E-Mail-Extraktoren hinter optionalem Cargo-Feature `ingest-office` entkoppeln (im CLI standardmäßig an, für schlanke Edge-/Robotik-Builds abwählbar). | — | `D-195` | Soll |

## Wissen für Änderungen

- Deterministisch: gleiche Bytes ergeben gleiche Chunks. Änderungen am Chunker ändern die Textindizes bestehender Daten.
- Eingaben sind nicht vertrauenswürdig, jede Grenze braucht einen Test.
