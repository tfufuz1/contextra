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

- **Befund (geprüft).** `analyzer_fingerprint(cfg: &AnalyzerConfig) -> [u8; 16]` **existiert bereits** (`src/analyzer.rs:251`) und ist exportiert (`src/lib.rs:70`); `domain-vocabs` ist als Feature verdrahtet (`src/analyzer.rs:15,136`). Offen ist damit nicht die Einführung, sondern (a) der Nachweis, dass **jeder** verhaltensrelevante Eingang in den Abdruck eingeht (Sprache, Normalisierung, `ANALYZER_VERSION`, `domain-vocabs`-Zustand) und (b) `search_stoppable` auf `DEADLINE_CHECK_STRIDE = 64`.
- **Roter Test zuerst.** Je Eingang ein Test, der den Abdruck bei geänderter Einstellung als **verschieden** erwartet. Fällt einer dieser Tests nicht rot aus, wenn man den Eingang aus dem Abdruck entfernt, prüft er nichts.

- **Zieldateien:** `src/analyzer.rs`, `src/search.rs`.
- **Umsetzung:**
  1. `AnalyzerConfig::fingerprint_128(&self) -> [u8; 16]` berechnet deterministisch BLAKE3 über `ANALYZER_VERSION`, `Lang`, Normalisierungsflags und aktiven `DomainSet` (gekürzt auf 16 Bytes).
  2. `search_stoppable` (`src/search.rs:162`) prüft `should_stop()` alle `DEADLINE_CHECK_STRIDE` (`64`, aus `contextra-types`) Kandidaten statt alle 256.
- **Tests:** Änderung an `DomainSet` oder `Lang` ändert `fingerprint_128()` deterministisch; `search_stoppable`-Test bricht bei `should_stop = true` nach ≤ 64 Kandidaten ab.

### `B-404`: Kennungs-Tokenizer für Seriennummern, Fehlercodes und Robotik-Frames

- **Zweck.** Kennungen wie `base_link`, `ERR-4021` oder `/arm/joint_3` zerfallen im Standard-Analyzer in bedeutungslose Teile. Für Physical AI ist genau diese exakte Kennung das wichtigste Suchsignal.
- **Umsetzung.** Eine Tokenregel, die Kennungen **zusätzlich** als ganzes Token behält, ohne die Zerlegung zu entfernen (beides indexieren: `ERR-4021` **und** `err` + `4021`). Trennzeichen `-`, `_`, `/`, `.` werden innerhalb einer Kennung nicht gebrochen, wenn das Token Ziffern **und** Buchstaben mischt oder mit `/` beginnt.
- **Zwingende Kopplung an `B-403`.** Jede Änderung an der Tokenisierung verändert den Textindex. `analyzer_fingerprint` (`src/analyzer.rs:251`) **muss** sich dadurch ändern, sonst liest ein alter Index weiter mit neuer Analyse — ein stiller Qualitätsfehler. `ANALYZER_VERSION` im selben Commit erhöhen.
- **Roter Test zuerst.** `kennung_bleibt_als_ganzes_token`: Eine Suche nach `ERR-4021` findet das Dokument, eine Suche nach `4021` ebenfalls. Zusätzlich ein Fingerabdruck-Test, der beim Ändern der Regel **fehlschlägt**, solange die Version nicht erhöht wurde.
- **Fallstrick.** Die Regel darf die Tokenzahl nicht vervielfachen; `AnalyzerLimits` begrenzt sie weiterhin. Deutsche Komposita sind davon nicht betroffen und bleiben unverändert.

### `B-53f`: `API.md`

- Entfernen nach dem zentralen Vertrag `B-53` in der Wurzel-[`BACKLOG.md`](../../BACKLOG.md).

## Wissen für Änderungen

- Ändert sich die Analyse, muss sich `analyzer_fingerprint()` ändern, sonst nutzt die Engine veraltete Textindex-Dateien.
- `domain-vocabs` (`legal_de`, `medical_de`) ist optionales Feature (`D-195`).
