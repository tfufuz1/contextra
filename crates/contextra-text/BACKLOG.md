# Backlog: `contextra-text`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-text --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-text`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-400` bis `B-449`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-405` | P2 | Textindex über den Port `IndexCache` speichern und blockweise lesen, sodass `Micro` ohne Postings im RAM auskommt. Suche unter `search_stoppable` unverändert. | `B-152` | `D-207` | Soll |

## Spezifikationen

## Übergaben an andere Crates

Dieses Crate ist abgeschlossen, soweit es ohne die Ports des Zielkerns geht. Offen ist nur die Verdrahtung außerhalb:

- **`contextra-engine` (`B-713`):** Beim Öffnen des Textindex `analyzer_fingerprint(&cfg)` mit dem gespeicherten Abdruck vergleichen und bei Abweichung neu bauen. `search_stoppable` mit `should_stop` aus der Abfragefrist (`D-204`) aufrufen. Beides wird außerhalb von `contextra-text` heute nirgends verwendet (Grep `analyzer_fingerprint|search_stoppable`: keine Fundstelle).
- **Bestehende Textindizes:** Wegen `ANALYZER_VERSION = 3` (`B-404`) müssen sie einmal neu gebaut werden.
- **`contextra-ports` (`B-152`) und `contextra-store` (`B-536`):** Voraussetzung für `B-405`.
- **Messung (`tools/bench/bench_all.py`):** Ungeprüft. Der Abbruchtakt 64 statt 256 und die zusätzlichen Kennungs-Terme verändern Suchzeit und Indexgröße, daher neue Baseline messen, nicht vorhandene Werte übernehmen.

## Wissen für Änderungen

- Kennungen (`ERR-4021`, `base_link`, `/arm/joint`) bleiben als ganzes Token und werden zusätzlich zerlegt (`ANALYZER_VERSION = 3`, `B-404`). Jede weitere Änderung der Termbildung hebt die Version an und schreibt den Golden-Abdruck in `tests/analyzer_golden.rs` neu fest.
- `search_stoppable` prüft `should_stop` alle `DEADLINE_CHECK_STRIDE` (64) Kandidaten (`D-204`).
- `API.md` entfällt (`B-53`); Schnittstellen: `python3 tools/ctx.py kontext -c text --ebene api`.

- Ändert sich die Analyse, muss sich `analyzer_fingerprint()` ändern, sonst nutzt die Engine veraltete Textindex-Dateien.
- `domain-vocabs` (`legal_de`, `medical_de`) ist optionales Feature (`D-195`).
