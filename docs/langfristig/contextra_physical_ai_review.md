# CONTEXTRA: Umsetzbarkeitsprüfung für Physical-AI

**Stand:** 2026-12-15 · **Commit:** `HEAD 514dd2537bc1` · **Toolchain:** Rust 1.89.0 (conda-forge)
**Umgebung:** 1 vCPU, 3,9 GB RAM, kein Swap, Plattenkontingent knapp

## Fazit

Die Engineering-Qualität ist hoch: strenge Lint-Gates, Architekturregeln, Fault-Injection-Tests. Für Physical-AI ist das Projekt in der aktuellen Form **nicht freigabefähig**, aus drei Gründen:

1. **Dauerhaftigkeitsdefekt bei Compaction:** Der Store wird ab ca. 40k bis 70k Dokumenten nach einem erfolgreichen Ingest unlesbar. Reproduziert in drei unabhängigen Stores.
2. **Kaltstart verfehlt das Budget deutlich:** 1,1 s bei 10k, 4,7 s bei 40k, linear skalierend.
3. **Speicherbedarf überschreitet das Ziel:** RSS 365 MiB bei 40k Dokumenten (ohne Vektoren), hochgerechnet ca. 900 MiB bei 100k.

Die Abfragelatenz dagegen ist gut: 1,2 ms p50 bei 10k, 2,4 ms p50 bei 40k.

## Verifiziert

| Prüfung | Ergebnis |
|---|---|
| `cargo check --workspace --all-targets --locked` | grün (3m15s) |
| `cargo fmt --check` | sauber |
| `clippy -D warnings` (Workspace) | 0 Warnungen |
| Zero-Panic-Gate (SPEC R-1) | 0 Verstöße |
| Architektur-Tests (`contextra-arch-tests`) | grün |
| `cargo test -p contextra` | grün |
| Fault-Injection `contextra-store --test fault` | 20/20 grün |

Release-Binary `contextra`: 12,4 MB.

## Kritischer Befund: Compaction-Durability

- Ingest meldet `rc=0` und `added=10000`.
- Danach schlägt jeder Öffnungsversuch fehl: `Not found: …-m0001.csg`. Das MANIFEST referenziert ein Compaction-Segment, das auf der Platte fehlt.
- Reproduziert in drei frischen Stores, mit unterschiedlichen Segmentnamen, bei 40k bis 70k Dokumenten.
- Verletzt das Anti-Pattern aus `CLAUDE.md` („Erfolg vor Dauerhaftigkeit melden"). Der Store bleibt dauerhaft unlesbar, ohne Warnung.
- Eingegrenzt: `Drop for LsmStorage` bricht nur ein Cancel-Token ab. `close()` flusht und wartet auf Tasks. Das Löschjournal `pending-delete.list` ist leer und nicht die Ursache.
- **Nicht abschließend identifiziert.** Nächster Schritt: Compaction und Manifest-Commit instrumentieren, mit Fokus auf den Zeitpunkt, an dem ein neues `m0001`-Segment referenziert, aber noch nicht durabel geschrieben ist.

## Messungen (Ist-Stand, 1 vCPU)

### Latenz

| Größe | Öffnen (Init) | Abfrage p50 | Abfrage p95 | CLI-Aufruf (Prozess pro Abfrage) |
|---|---|---|---|---|
| 10k Dokumente | 1,1 s | 1,2 ms | 1,9 ms | ca. 1,0 s |
| 40k Dokumente | 4,7 s | 2,4 ms | 4,4 ms | ca. 4,4 s |

**Zielvergleich (aus `README.md`, Referenzgerät R1, 100k × 384 d):**

| Ziel | Soll | Ist (40k, BM25) | Bewertung |
|---|---|---|---|
| BM25 p50 | ≤ 10 ms | 2,4 ms | erfüllt |
| BM25 p95 | ≤ 30 ms | 4,4 ms | erfüllt |
| Kaltstart | ≤ 2 s (Pflicht ≤ 5 s) | 4,7 s | **verfehlt**, linear hochgerechnet >10 s bei 100k |
| RSS | ≤ 512 MiB (Pflicht ≤ 1 GiB) | 365 MiB | knapp, bei 100k voraussichtlich überschritten |

Die CLI-Latenz pro Aufruf wird vom Öffnen dominiert. Für Robotik ist der langlebige Prozess (MCP-Server oder Bibliothek) der richtige Betriebsmodus.

### Speicher

- **RSS des langlebigen Servers:** 99 MiB bei 10k, 365 MiB bei 40k. Das sind ca. 9 KB pro Dokument, linear.
- **Ingest-Peak:** 84 MB bei 10k, 333 MB bei 40k, 613 MB bei 70k. Hier wird ein Mehrfaches des Steady-State erreicht.
- **Fester Platzbedarf:** Die Datei `RESERVE` belegt 128 MiB. Das ist eine bewusste ENOSPC-Sicherung (`D-176`) und auf Flash-Speicher ein relevanter Fixposten. Konfigurierbarkeit nicht geprüft.
- **Nicht enthalten:** Vektoren. Bei 100k × 384 d kommen ca. 147 MB Rohdaten hinzu, das Budget wäre damit nicht zu halten.

### Ingest-Durchsatz

10.000 Dokumente in 3 bis 11 s, je nach Store-Größe.

## Retrieval-Qualität

- **de_mini-Eval:** nDCG@10 = 1,000 über alle 50 Queries. Eval-Code validiert (Distraktoren liefern keine Treffer). **Der Korpus ist zu leicht**: 25 Themen, je 8 Dokumente, Queries nennen das Thema wörtlich. Die Zahl ist kein Beleg für Qualität.
- **Paraphrasen ohne Schlüsselbegriff (BM25):** falsche Treffer. „Strom fällt während des Schreibens aus" → B-Tree vs LSM. Für natürlichsprachige Bedienung durch Operatoren unbrauchbar ohne Embedder.
- **Vektorsuche:** nicht gemessen (kein Embedding-Endpunkt in der VM).
- **Projekt-Baseline:** `baseline_metrics.json` nennt LoCoMo Recall@5 = 0,0045 und MRR = 0,0022. Das wirkt wie ein gebrochener Pfad oder Messfehler. `results_old/` verweist auf `/app/crates/contextra-index`, also eine frühere Struktur.

## Code-Hygiene

- Zero-Panic-Gate: 0 Verstöße. Roh-grep-Zählungen (1.399 `unwrap` in `src/`) sind irreführend, weil Test-Module in `src/` liegen.
- `unsafe` im Produktionscode außerhalb `sys`/`simd`: `contextra-ingest` (2) und `contextra-testkit` (2) ungeprüft. Die Arch-Tests sind grün, die Ausnahmen sind zu verifizieren.
- Umfang: 231.700 Zeilen Rust, 853 Dateien. Größtes Crate: `contextra-store` mit 74.583 Zeilen.

## Nicht durchgeführt

- Vektorsuche mit echtem Embedder
- Criterion-Benchmarks, Loom-Tests, E2E-Abnahme `E2E-0`…`E2E-3`
- Windows- und macOS-CI
- Stromausfall-Simulation über die Fault-Injection-Tests hinaus
- Ursachenanalyse des Öffnungs-Skalierungsverhaltens (vermutlich Rebuild oder Replay beim Öffnen, nicht belegt)

## Empfohlene Reihenfolge

1. Compaction-Durability-Defekt beheben, mit Regressionstest über Prozessgrenzen bei 40k bis 70k Dokumenten.
2. Ursache des linearen Öffnungsaufwands prüfen (Index-Rebuild oder WAL-Replay) und den Kaltstart auf ≤ 2 s bringen.
3. Ingest-Speicherpeak und Steady-State-RSS begrenzen, bevor 100k-Ziele bewertet werden.
4. Eval-Korpus mit echten Paraphrasen aufbauen, Vektorsuche mit realem Embedder testen.
5. LoCoMo-Baseline prüfen.
