# Backlog: `contextra-text`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-text --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-text`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-400` bis `B-449`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-406` | P1 | Golden-Test rot: `analyzer_golden::komposita_golden_liste_und_abweichungen` (`tests/analyzer_golden.rs:330`) meldet `antragsfrist`, `auskunftsrecht`, `bewerbungsfrist`, `bindungsfrist` als „behoben“, sie stehen noch in `tests/golden/compounds_de_deviations.tsv`. Gesehen am 2026-12-22 bei unverändertem `src/` (170 von 171 Tests grün). Verifiziert ist nur der Fehlschlag, die Ursache ist ungeprüft: erst klären, welche Änderung die Zerlegung verschoben hat, dann Abweichungsliste und ggf. `ANALYZER_VERSION` nachziehen. | — | `B-404` | Verifiziert |
| `B-407` | P4 | Budgets in `tests/alloc_profiler.rs::alloc_budget_gate` liegen weit über dem Ist (Debug, 500 Dokumente, 2026-12-22: Tokenizer 2.476.269 Allokationen / 55.314.932 Byte gegen 22 Mio. / 300 MB; Index 4.647.461 / 2.096.293.674 gegen 24 Mio. / 2,9 GB; Suche 199.620 / 9.164.570 gegen 300.000 / 18 MB). Der Doc-Kommentar nennt veraltete Ausgangswerte. Budgets nachziehen und Kommentar berichtigen; Rot-Probe je Phase. | — | `R-12` | Verifiziert |
| `B-405` | P2 | Textindex auf synchrone Ports (`IndexCache` + `KvRead`, `Single-Truth-8R` Phase 3 `C5.4`, `D-211`) umstellen und blockweise lesen (`Micro` ohne Postings im RAM); `futures = "0.3"` (`futures::executor::block_on` in `inverted/scanner.rs:33`) und alle 69 `async fn` (37 in Produktionscode: `inverted/index_struct.rs` 20, `lib.rs` 11, `stream.rs` 3, `erasure.rs` 2, `wand.rs` 1; 32 in Tests) durch Entfernung von `StorageEngine` auflösen. Synchroner, blockweiser Kern auf geliehenen `PL\x02\x00`-Bytes steht bereits (`PostingBlocks`, `block_max_wand_search_bytes`). | `B-152`, `B-153`, `B-536` | `D-207`, `D-211` | Soll |
| `B-408` | P4 | `src/inverted/tests/search_tests.rs`: Zeile `links: Vec::new(),` entfernen, im selben Commit wie das Feld `ContextChunk::links` in `contextra-types` (sonst übersetzt eine Seite nicht). | `B-102` | `D-179` | Statisch geprüft |
| `B-410` | P4 | `src/format8.rs` (321 Zeilen, `pub mod`) entfernen: kein Aufrufer, kein Plan verdrahtet es, die Umschaltung aus `D-175` ist mit `D-211` entfallen. `README.md` Zeile 29 und die Modulliste in `docs/SPEC-IMPL-DR2.md` mitziehen. | — | `D-211` | Statisch geprüft |

## Spezifikationen

## Übergaben an andere Crates

Dieses Crate ist abgeschlossen, soweit es ohne die Ports des Zielkerns geht. Offen ist nur die Verdrahtung außerhalb:

- **`contextra-text` (Welle 1, Vorarbeit `B-405`):**
  - `src/posting_list.rs`: `PostingBlocks<'a>` dekodiert `PL\x02\x00`-Postinglisten blockweise (`BLOCK_SIZE = 64`) in einen Stack-Puffer ohne Heap-Allokation, inklusive `seek` und `PostingBlockInfo`.
  - `src/wand.rs`: `block_max_wand_search_bytes` führt Block-Max-WAND synchron und I/O-frei auf geliehenen Bytes (`&[(&str, &[u8])]`) + `allowed` mit kooperativem `should_stop` im Takt `DEADLINE_CHECK_STRIDE` (64) aus. Kein neuer öffentlicher Port/Trait eingeführt (`R-14`).
  - `src/tokenizer.rs` & `src/posting_list.rs`: `clippy::string_slice` und geprüfte Arithmetik (`saturating_*`) gehärtet; Multibyte-`Truncate`-Test und `PostingBlocks`-Tests ergänzt.
- **`contextra-engine`:** `analyzer_fingerprint(&cfg)` (`apply/views.rs`) und `search_stoppable` (`search/signals.rs`) sind inzwischen verdrahtet. Offen bleibt die Prüfung/Neubau-Strategie beim Öffnen alter Textindizes (`B-43e`/`B-713`).
- **Bestehende Textindizes:** Wegen `ANALYZER_VERSION = 3` (`B-404`) müssen sie einmal neu gebaut werden.
- **`contextra-ports` (`B-152`, `B-153`) und `contextra-store` (`B-536`):** Voraussetzung für `B-405`.
- **Messung (`tools/bench/bench_all.py`):** **Ungeprüft.** Der Abbruchtakt 64 statt 256 und die zusätzlichen Kennungs-Terme verändern Suchzeit und Indexgröße, daher neue Baseline messen, nicht vorhandene Werte übernehmen.

## Wissen für Änderungen

- **Allokationsbudgets (`DR2-15`, erledigt im Crate):** `tests/alloc_profiler.rs` ist Modul des Test-Binarys `integration` und stellt dessen `#[global_allocator]`: `contextra_sys::counting_alloc::ThreadCountingAlloc`, ohne eigenes `unsafe`. Messen mit `thread_snapshot()` und `since(vorher)`; `allocated_bytes()` nutzt auch `tail_search.rs`. Gezählt wird nur der Test-Thread (Current-Thread-Runtime); Arbeit auf anderen Threads fällt aus dem Budget. `realloc` zählt mit voller neuer Größe. Die Zählerstände vor und nach der Umstellung waren identisch.
- Kennungen (`ERR-4021`, `base_link`, `/arm/joint`) bleiben als ganzes Token und werden zusätzlich zerlegt (`ANALYZER_VERSION = 3`, `B-404`). Jede weitere Änderung der Termbildung hebt die Version an und schreibt den Golden-Abdruck in `tests/analyzer_golden.rs` neu fest.
- `search_stoppable` prüft `should_stop` alle `DEADLINE_CHECK_STRIDE` (64) Kandidaten (`D-204`).
- `API.md` entfällt (`B-53`); Schnittstellen: `python3 tools/ctx.py kontext -c text --ebene api`.

- Ändert sich die Analyse, muss sich `analyzer_fingerprint()` ändern, sonst nutzt die Engine veraltete Textindex-Dateien.
- `domain-vocabs` (`legal_de`, `medical_de`) ist optionales Feature (`D-195`).
