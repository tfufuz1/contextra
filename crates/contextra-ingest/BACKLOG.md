# Backlog: `contextra-ingest`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ingest --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ingest`).
- **Änderungen wirken auf:** `engine`, Fassade.
- **Neue Kennungen:** `B-600` bis `B-649`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-600` | P2 | Frühere Befunde am Code nachprüfen und dann beheben oder streichen: PDF-Extraktion ohne echte Speichergrenze (`src/limits.rs` begrenzt Seiten und entpackte Bytes), kein getrennter Prozess für fehlerhafte Dateien. Test: präpariertes PDF unter `ISO_MEM=1G`. | — | — | Ungeprüft |
| `B-601` | P2 | PDF-, DOCX-, RTF-, LaTeX- und E-Mail-Extraktoren hinter optionalem Cargo-Feature `ingest-office` entkoppeln (im CLI standardmäßig an, für schlanke Edge-/Robotik-Builds per `--no-default-features` abwählbar). | — | `D-195`, `D-200` | Soll |
| `B-602` | P2 | Chunker-Größenbegrenzung je Profil (`MAX_RECORD_BYTES`: `256 KiB` Micro, `1 MiB` Edge, `4 MiB` Standard/Regulated) erzwingen, sodass 10-MiB-Rohdokumente (`MAX_INGEST_DOC_BYTES`) verlustfrei in WAL-konforme Chunks zerlegt werden (`D-201`). | `B-100` | `D-201` | Soll |

## Spezifikationen

### `B-601` & `B-602`: Feature-Schnitt & Profil-Chunk-Limits

- **Zieldateien:** `Cargo.toml`, `src/lib.rs`, `src/chunker.rs`, `src/limits.rs`.
- **Umsetzung:**
  1. `ingest-office` als Feature in `crates/contextra-ingest/Cargo.toml` definieren (`zip`, `quick-xml`, `lopdf`, `mail-parser` optional); `--no-default-features` kompiliert nur Text/Markdown/Beobachtungs-Validierung ohne Office-Parser.
  2. `ChunkLimits::for_profile(profile)` begrenzt jeden erzeugten Chunk hart auf `<= MAX_RECORD_BYTES` des Zielprofils; Überschreitung eines Rohdokuments über `MAX_INGEST_DOC_BYTES = 10 MiB` wird fail-closed mit `ContextraError::InvalidInput` abgelehnt.
- **Tests:** Build-Gate `cargo check -p contextra-ingest --no-default-features --locked`; Chunker-Test mit 9-MiB-Dokument im `Micro`-Profil liefert ausschließlich Chunks `<= 256 KiB`.

## Wissen für Änderungen

- Deterministisch: gleiche Bytes ergeben gleiche Chunks. Änderungen am Chunker ändern die Textindizes bestehender Daten.
- Eingaben sind nicht vertrauenswürdig, jede Grenze braucht einen Test.
