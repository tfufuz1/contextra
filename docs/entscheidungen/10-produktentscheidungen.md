<!-- Teil von docs/ENTSCHEIDUNGEN.md (Rev. 14). Index: docs/ENTSCHEIDUNGEN.md. -->
# Register Teil 10: Produktentscheidungen (Rev. 14, 13.12.2026)

Grundlage ist `docs/PRODUKTSPEZIFIKATION.md` (zitiert als „PS §x“, Rang 1). `D-153`…`D-169` entsprechen `SE-01`…`SE-17`, `D-170` der Abnahme aus PS §9. Die W- und R-Nummern der PS sind eigene Namensräume, nicht die Registerwidersprüche oder die Regeln aus SPEC §4. Die Nummer 151 bleibt für die offene Rückfrage RF-1 reserviert.

## 1n. Entscheidungen

### D-153 Produkt und MVP-Zielwerte (`SE-01`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Contextra ist ein lokaler, quellenbelegter Wissensspeicher für MCP-fähige KI-Assistenten mit CLI; deutschsprachige Dokumente im Vordergrund, vollständig offline. Zielwerte nach PS §2.4: Top-1-Nutzlast Median < 2 KB; bei 100.000 Chunks (nur BM25) RSS Pflicht ≤ 1 GiB (Ziel 512 MiB), Neustart Pflicht ≤ 5 s (Ziel 2 s), p50 ≤ 10 ms, p95 ≤ 30 ms; erster Treffer ≤ 5 min nach Installation. Verschlüsselung at rest, Versionierung, Reranker und LLM im Produkt gehören nicht zum MVP.
- **Ersetzt/präzisiert.** `D-44` (Latenzziel bewusst gelockert), `D-55` (512 MiB ist nur noch Ziel), `D-63` (nicht Teil des MVP; vorhandener Code bleibt).
- **Gate / Rückfall.** G-MEM, G-UX (PS §9.1).
- **Auswirkung.** Phase 5 (SPEC §11).

### D-154 Zielgruppe (`SE-02`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Einzelnutzer und Kleinteams (2–10 Personen) ohne Servervorsatz. Enterprise (Mandanten, Netzwerkbetrieb, ACL-Produktpfad, signierte Löschnachweise) ist zurückgestellt; vorhandener Code wird weder ausgeliefert noch beworben. Die Zielgruppe ist eine Hypothese bis zum Nutzertest.
- **Ersetzt/präzisiert.** `D-46` (Zielgruppe Unternehmen), `D-54` und `D-100` (ACL-Filter nicht im MVP).
- **Gate / Rückfall.** Nutzertest mit fünf Personen.
- **Auswirkung.** Phase 6 (SPEC §11).

### D-155 Store bleibt und ist eingefroren (`SE-03`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** `contextra-store` bleibt; nur Fehlerbehebungen und Tests, keine neuen Funktionen, kein SQLite-Spike. Rückfall-Kriterien (PS §6.1): RSS > 1 GiB bei 100.000 Chunks nur BM25; im Store entstandener Datenverlust oder Korruption; Store verursacht > 30 % der Fehlerbehebungen über zwei Phasen. Formatänderungen, die PS §6.4/§6.8 verlangen (Quellenstatus, Analyzer-Fingerabdruck), sind erlaubt; `D-92` gilt.
- **Ersetzt/präzisiert.** `D-60` (Leitlinie), `D-136` (nur noch Fehlerbehebung).
- **Gate / Rückfall.** Rückfall-Kriterien wie oben.
- **Auswirkung.** Phase 0 (SPEC §11).

### D-156 Genau ein Text-Index (`SE-04`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Der Analyzer und die Postings aus `contextra-text` sind der einzige Textpfad. `TextTail`, `tokenize_deterministic` und das eigene BM25 der Engine entfallen; die Kante `engine` → `text` wird genutzt. Je Slot nur Postings (`term → (slot, tf)`, numerische Term-IDs) und Länge; `txt-`-Segmente sind das Persistenzformat; Analyzer-Fingerabdruck je Collection, bei Abweichung Neuaufbau aus dem Rohtext. BM25 `k1` = 1,2, `b` = 0,75.
- **Ersetzt/präzisiert.** `D-133` (präzisiert), SPEC §10.6 `k1` = 1,5 (ersetzt).
- **Gate / Rückfall.** F-01-Test, Referenzvergleich innerhalb 0,01 R@10.
- **Auswirkung.** Phase 2 (SPEC §11).

### D-157 Deutscher Analyzer (`SE-05`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Komposita-Zerlegung (Mindestlänge 5, außer Fachvokabular; die Schwelle wird auf dem Realkorpus bestätigt), Faltung `ü`→`ue` und `ß`→`ss`, leichter deutscher Stemmer, unzerlegte gefaltete Form zusätzlich indiziert. `ANALYZER_VERSION` steigt.
- **Ersetzt/präzisiert.** `D-45` (Analyzer), `D-133` (präzisiert).
- **Gate / Rückfall.** G-DE: `Müllerstrasse`, `Muellerstrasse`, `Haftpflicht`, `Versicherungsvertrag`, `Kündigungsfristen` finden das Beispieldokument.
- **Auswirkung.** Phase 2 (SPEC §11).

### D-158 Löschsemantik je Oberfläche (`SE-06`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** CLI `delete` löscht physisch (`erase`, Grund `user_request`, Bestätigung oder `--yes`, wartet auf `Purged`, verifiziert die Platte, gibt den Nachweis aus). `delete --soft` ist Retire, `purge` entfernt weich gelöschte Quellen physisch. MCP `contextra_delete` ist Retire und meldet `state: "retired"`, `physically_erased: false`; `contextra_erase` nur mit `--allow-write --allow-erase` und `confirm: true`. Dafür hält der Store je Quelle einen Datensatz mit Status `aktiv | retired | purged` (PS §6.8).
- **Ersetzt/präzisiert.** `D-01` (gilt weiter für die Bibliothek; CLI-Verhalten neu), `D-142`, `D-143` (präzisiert).
- **Gate / Rückfall.** G-DEL: 0 Vorkommen auf der Platte nach Löschung und Neustart.
- **Auswirkung.** Phase 4 (SPEC §11).

### D-159 Sucheinheit ist der Chunk (`SE-07`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Nie das ganze Dokument. Jeder Treffer trägt Quelle, Abschnittspfad, Chunk-Index, bei PDF die Seite. Chunking nach PS §6.3: Überschriften 1–3 harte Grenzen, Ziel ≈ 1.000 Zeichen, Obergrenze 2.000, Zusammenlegen unter ≈ 200.
- **Ersetzt/präzisiert.** `D-49` (bestätigt), `D-50` und SPEC §7.3 (Wortgrenzen 300/450/60, Überlappung: ersetzt).
- **Gate / Rückfall.** Median-Nutzlast Top-1 < 2 KB, R@10 ≥ 0,967.
- **Auswirkung.** Phase 3 (SPEC §11).

### D-160 Ingest über die Fassade (`SE-08`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** `contextra-ingest` wird über die Fassade angebunden; `mcp` und `cli` bleiben ohne Kante zu Engine, Store und `infer-http`. Reihenfolge TXT/Markdown, PDF, DOCX. Idempotenz über BLAKE3 je Quelle, eine Quelle je Commit-Batch. E-Mail, RST, LaTeX und Archive später. MCP hat kein `contextra_ingest`.
- **Ersetzt/präzisiert.** `D-139`, `D-141`, `D-143` (präzisiert).
- **Gate / Rückfall.** E2E-0.
- **Auswirkung.** Phase 3 (SPEC §11).

### D-161 BM25 ist Standard (`SE-09`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Kein Embedding-Modell im MVP. Hybrid wird nur aktiv, wenn ein lokaler Endpunkt konfiguriert ist und ein Messlauf mit Paraphrasen ≥ 3 Punkte R@10 oder MRR Gewinn gegenüber BM25 bei gleicher Nutzlast zeigt. Der Graph-Anteil der Fusion entfällt.
- **Ersetzt/präzisiert.** `D-59`, `D-120`, SPEC §8.2 Fusions-Defaults (bleiben unbelegt).
- **Gate / Rückfall.** Messlauf nach PS §9.2; Rückfall: BM25.
- **Auswirkung.** Phase 6 (SPEC §11).

### D-162 Injection: strukturelle Trennung (`SE-10`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Zufälliger Begrenzer je Sitzung (≥ 128 Bit, Hex); Trefferinhalt, der ihn enthält, wird abgelehnt und protokolliert; Treffer erscheinen nur als Tool-Ergebnis mit versioniertem Format (PS §6.5); Phrasenfilter nur als Zusatz.
- **Ersetzt/präzisiert.** `D-123` (Blockmarker aus `install_key`: im MCP durch Sitzungsbegrenzer ersetzt), SPEC §8.6 Rendering.
- **Gate / Rückfall.** G-INJ (Angriffsset PS §9.4, Ratetest, 0 Fehlalarme).
- **Auswirkung.** Phase 4 (SPEC §11).

### D-163 Fassade ohne Engine-Zugriff (`SE-11`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** `Contextra::engine()` wird `pub(crate)` oder entfernt; alle Produktpfade nutzen Fassadenmethoden (≤ 20 `pub fn`, I-FAS-2); Fehler werden als `ContextraError` durchgereicht; Exit-Codes folgen `ErrorClass`.
- **Ersetzt/präzisiert.** `D-141` (präzisiert).
- **Gate / Rückfall.** Arch-Gate Fassade.
- **Auswirkung.** Phase 1 (SPEC §11).

### D-164 Kernfehler test-first beheben (`SE-12`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** F-02, F-04, F-05, F-06, F-07 (und F-01 über `D-156`) werden je mit einem Test über die öffentliche API behoben, der vorher rot war. `Any` heißt Last-Writer-Wins mit begrenzten Wiederholungen; `close()` gibt die Sperre frei, Handles liefern `Closed`; abweichendes `create_collection` liefert `ModelMismatch`; abweichender Embedding-Fingerprint beim Schreiben liefert `ModelMismatch`.
- **Ersetzt/präzisiert.** `D-116` (ergänzt).
- **Gate / Rückfall.** G-BUG.
- **Auswirkung.** Phase 1 (SPEC §11).

### D-165 Ballast aus dem Standardbuild (`SE-13`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Graph raus aus Standardbuild und `stable`, GUI aus dem Repository auslagern, Checkpoint weder bauen noch vermarkten, `erase_and_persist` (HNSW) löschen, `supersedes` und Stichtagsabfragen aus dem MVP. Reifegrade nach PS §8.3 und nur aus laufenden Tests.
- **Ersetzt/präzisiert.** `D-134`, `D-144` (verschärft), `D-137` (zurückgestellt).
- **Gate / Rückfall.** Build ohne `graph`/`gui`/`checkpoint`; Vorher/Nachher-Zahlen.
- **Auswirkung.** Phase 0 (SPEC §11).

### D-166 Repository-Hygiene (`SE-14`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** `target-vec`/`target-loom-vec` aus dem Git-Index, `.gitignore` um `target*`; `mcp` und `cli` in `default-members`. Umschreiben der Historie nur nach ausdrücklicher Freigabe und Sicherung.
- **Ersetzt/präzisiert.** –
- **Gate / Rückfall.** `git ls-files | grep -c '^target'` = 0; `cargo build` baut das Produkt.
- **Auswirkung.** Phase 0 (SPEC §11).

### D-167 Lizenz (`SE-15`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** `MIT OR Apache-2.0` (Dual-Licensing); die README sagt das in einem Satz.
- **Ersetzt/präzisiert.** –
- **Gate / Rückfall.** README.
- **Auswirkung.** Phase 0 (SPEC §11).

### D-168 Reihenfolge in Phasen (`SE-16`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Phase 0 Hygiene, 1 Kernfehler, 2 Textsuche, 3 Ingest und CLI, 4 Löschung und Schutz, 5 Messung, 6 Nutzertest; jede mit Exit-Gate (SPEC §11).
- **Ersetzt/präzisiert.** `D-115`, `D-47`, `D-76` (Reihenfolge ersetzt; WP-Kennungen bleiben als Zuordnung).
- **Gate / Rückfall.** Exit-Gate je Phase.
- **Auswirkung.** Phase 0–6 (SPEC §11).

### D-169 Aussagen nur mit Test (`SE-17`, PS §1)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Eine Aussage in README oder Spezifikation gilt nur, wenn ein ohne `#[ignore]` laufender Test sie belegt. Befunde werden nur durch solche Tests geschlossen; Befund, Doku und Code ändern sich im selben Commit.
- **Ersetzt/präzisiert.** `D-107` (verschärft).
- **Gate / Rückfall.** `tools/docs_consistency.py`; `#[ignore]`-Zähler mit Befundnummer, Grund, Ablaufdatum.
- **Auswirkung.** Phase 0 (SPEC §11).

### D-170 Abnahme und Messung (PS §9)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Realkorpus im Repository mit ≥ 50 von Hand geprüften Abfragen (je ≥ 10 Paraphrasen, Schreibvarianten, Komposita-Teile, Negativfälle), unabhängige Python-BM25-Referenz; gesättigte Benchmarks zählen nicht; Gates G-BUG, G-DE, G-MEM, E2E-0, G-RET, G-DEL, G-DUR (`kill -9` in CI), G-INJ, G-UX laufen gegen das Release-Binary. Das `u64::MAX`-Gate wird AST-basiert mit Allowlist.
- **Ersetzt/präzisiert.** `D-59`, `D-121` (450-Fragen-Goldset ist kein MVP-Gate), `D-94` (Prüfart).
- **Gate / Rückfall.** Gates selbst.
- **Auswirkung.** Phase 5 (SPEC §11).

## 1o. Supersede-Liste Rev. 14

| Alt | Neu | Was sich ändert |
| --- | --- | --- |
| `D-01` | `D-158` | CLI `delete` löscht physisch; Retire bleibt Bibliotheks- und MCP-Verhalten. |
| `D-44` | `D-153` | p50 ≤ 10 ms, p95 ≤ 30 ms. |
| `D-46` | `D-154` | Zielgruppe Einzelnutzer und Kleinteams. |
| `D-55` | `D-153` | 1 GiB Pflicht, 512 MiB Ziel. |
| `D-59`, `D-121` | `D-161`, `D-170` | Realkorpus statt 450-Fragen-Gate. |
| `D-115` | `D-168` | Phasen 0–6. |
| `D-133` | `D-156`, `D-157` | Ein Textpfad, Stemmer, `k1` = 1,2. |
| `D-134`, `D-144` | `D-165` | Ballast aus Standardbuild und Repository. |
| `D-142` | `D-158`, `D-162` | Löschrechte und Trefferformat. |
| `D-143` | `D-158`, `D-160` | CLI-Vertrag PS §7.1. |
