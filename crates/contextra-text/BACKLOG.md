# Backlog: `contextra-text`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-text --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-text`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-400` bis `B-449`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-403` | P2 | `analyzer_fingerprint()` (128-Bit BLAKE3 über Sprache, Normalisierung, `ANALYZER_VERSION`, `domain-vocabs`-Zustand) exportieren, damit Textindex-Dateien bei Abweichung neu gebaut werden (`D-202`), sowie `search_stoppable` auf `DEADLINE_CHECK_STRIDE = 64` umstellen (`D-204`). | — | `D-202`, `D-204` | Statisch geprüft |
| `B-404` | P3 | Kennungs-Tokenizer für Seriennummern, Fehlercodes und Robotik-Frames (`base_link`, `ERR-4021`, `/arm/joint_3`: ganzes Token **und** zerlegt) verifizieren/ergänzen. | — | `D-202` | Soll |
| `B-53f` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. | — | `D-119` | Statisch geprüft |
| `B-405` | P2 | Textindex über den Port `IndexCache` speichern und blockweise lesen, sodass `Micro` ohne Postings im RAM auskommt. Suche unter `search_stoppable` unverändert. | `B-152`, `B-403` | `D-207` | Soll |

## Spezifikationen

### `B-403`: 128-Bit-`analyzer_fingerprint` & Stride-64-Abbruch

- **Zieldateien:** `src/analyzer.rs`, `src/search.rs`.
- **Umsetzung:**
  1. `AnalyzerConfig::fingerprint_128(&self) -> [u8; 16]` berechnet deterministisch BLAKE3 über `ANALYZER_VERSION`, `Lang`, Normalisierungsflags und aktiven `DomainSet` (gekürzt auf 16 Bytes).
  2. `search_stoppable` (`src/search.rs:162`) prüft `should_stop()` alle `DEADLINE_CHECK_STRIDE` (`64`, aus `contextra-types`) Kandidaten statt alle 256.
- **Tests:** Änderung an `DomainSet` oder `Lang` ändert `fingerprint_128()` deterministisch; `search_stoppable`-Test bricht bei `should_stop = true` nach ≤ 64 Kandidaten ab.

## Wissen für Änderungen

- Ändert sich die Analyse, muss sich `analyzer_fingerprint()` ändern, sonst nutzt die Engine veraltete Textindex-Dateien.
- `domain-vocabs` (`legal_de`, `medical_de`) ist optionales Feature (`D-195`).
