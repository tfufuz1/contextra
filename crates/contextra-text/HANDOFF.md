# HANDOFF `contextra-text` (Stand 2026-12-12)

Auftrag: „`contextra-text` produktionsreif machen“, Arbeitspakete WP-T0 bis WP-T12, Befunde TG-9 bis TG-33 (`docs/fehlerinventar.md`). Umsetzungsplan und Status: `PLAN.md` daneben. Der Auftragstext selbst liegt nicht im Repo; das Nötige steht in §2.

## 1. Erledigt und gepusht

| Commit | Inhalt |
| --- | --- |
| `62d9366fe` | WP-T0 Baseline unter Rust 1.89.0, Inventar; WP-T1 `tracing` entfernt, `bytes` nur dev, Lint `unused_crate_dependencies` |
| `852d5c0b5` | WP-T2 Teil 1: `analyzer.rs` (`analyze`, `analyze_query`, `ANALYZER_VERSION = 1`, `analyzer_fingerprint`) |
| `536b6b63d` | WP-T4 crate-seitig: `tail.rs` (`TextTail`, `PostingSource`, `SegmentPostings`), `search.rs` |

Stand bei `536b6b63d`: beide Clippy-Läufe für das Crate grün, 252 Tests grün, 1 ignoriert. `cargo fuzz build` (nightly) lief beim Stand `852d5c0b5`.

**Der neue Code hat keinen Produktaufrufer.** Die Engine sucht weiter mit `tokenize_deterministic` und eigenem `TextTail`.

## 2. Offen, in dieser Reihenfolge

1. **WP-T2 Rest:** `tests/golden/compounds_de.tsv` mit ≥ 500 Komposita und ≥ 100 Negativfällen, von Hand geschrieben (nicht aus der Ausgabe des Zerlegers erzeugt), mit BLAKE3-Prüfsumme; weitere Golden-Termlisten DE/EN/Kennungen; `Box::leak` in `domain/mod.rs` entfernen (TG-20). Offsets und `Truncate` verschwinden erst mit der alten `AnalyzerPipeline` (WP-T8).
2. **WP-T3 Engine-Anschluss:** Test `compound_query_finds_part` zuerst (rot). Kante `engine → text` (in `capabilities.toml` schon erlaubt), `analyze`/`analyze_query` für Applier, Restore und Anfrage. Persistenz erst nach R-1. Insert-p99 vorher/nachher nach `evidence/`.
3. **WP-T4 Rest:** Engine-`TextTail` und `run_text_signal` durch `TextTail`/`search` ersetzen; Schnellpfad-Zähler vom Applier (nur gültig, wenn `allowed` alle sichtbaren Slots sind); Insert-Skalierung 1k/10k/100k; Hybrid-p50 bei 30k ≤ 9,4 ms; Wechsel `k1` 1,2 → 1,5 in `evidence/` festhalten.
4. **WP-T5:** Test Restore ≡ Tail im Engine-Testbaum (`freeze` → `encode_csg2_text` → `decode_csg2_text` → `SegmentPostings`), Fuzz-Ziel für `from_decoded`.
5. **WP-T6:** synchroner `TextIndex`-Adapter, wartet auf `ports` (D-72); Arch-Gate „kein `async` in Ring 0“.
6. **WP-T7:** `store`-PLAN §14 bestätigen lassen: Segment-Scanner mit Positivkontrolle über `encode_csg2_text` (TG-31).
7. **WP-T8:** Altpfad löschen. Vorher jede Testdatei in PLAN §11 einordnen und Verhaltensfälle portieren. Danach `SlotHit` → `TextHit`, `types` wird Pflichtkante, alte Tokenizer weg, `alloc_profiler.rs` entfällt (sein Zählallokator wird von `tail_search.rs` gebraucht und muss umziehen).
8. **WP-T9 bis T12:** restliche Abhängigkeiten, WAND nur bei messbarem Gewinn, BM25F gesperrt (R-3), README/API.md (nennen noch `docid-128`).

## 3. Offene Rückfragen an den Nutzer (keine Antwort bisher)

- **R-1** (blockiert die Persistenz in WP-T3): Wo liegt die Analyzer-Version? (a) Katalogeintrag je Collection, Empfehlung; (b) ungenutzte Felder `flags`/`dim` im `CSG2`-Textheader. Bei Abweichung Neuaufbau aus den `ChunkRecord`s (D-92). Vorher prüfen, ob `26407aee4` (EX-05, Version im Manifest) den Platz schon vorgibt.
- Später: **R-3** BM25F/`heading_path`, **R-4** Segmentformat der Postings, **R-6** Klasse „A“ trotz Pflichtkante `types`, **R-7** `contextra-bench` und Baselines, **R-9** `tools/local-llm/contextra-dev` (nutzt `Bm25Scorer`), **R-10** Stemming.

R-5 (NFC) ist entschieden: `unicode-normalization`, lag schon im Lock.

## 4. Fallstricke

- **Parallele Sitzungen** arbeiten im selben Verzeichnis (`store`, `engine`, `vector`). Nur eigene Pfade committen (`git commit -- <Pfade>`), vor dem Push `git log origin/main..HEAD` ansehen. Vor WP-T3 prüfen, dass an `engine` niemand arbeitet.
- **Vorbestehend rot, nicht aus diesem Crate:** `cargo deny` (`serde_json`, `ttf-parser`), `tools/docs_consistency.py` (43 Befunde), `cargo test -p contextra-text --no-default-features` baut nicht (`memory_index.rs`). `fmt` und Arch-Gate (D-94 in `store/src/limits.rs`) waren zeitweise durch fremde Stände rot; neu prüfen.
- Workspace-weite Clippy-Läufe, Workspace-Tests und Benchmarks sind in diesem Auftrag noch nicht gelaufen.
- Der Fingerprint-Pin in `tests/analyzer_golden.rs` darf nur zusammen mit `ANALYZER_VERSION` geändert werden, sobald Terme persistiert sind.
- Bekannte Grenzen des Analyzers: kein Stemming; `ue` und `ü` fallen zusammen; die IBAN-Erkennung kann eine direkt folgende kurze Zahl mit in die Kennung ziehen (die Teile bleiben einzeln auffindbar); `splitter_limit_hits` zählt nur die Längengrenze, nicht `max_depth`.
