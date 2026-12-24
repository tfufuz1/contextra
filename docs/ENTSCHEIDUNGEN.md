# Contextra – Entscheidungsregister Rev. 28 (synchronisiert mit SPEC v10.3, `HEAD 82611d4e0`)

Eine Datei je Entscheidung unter `docs/entscheidungen/`. Kennung suchen: `tools/cc/lookup.sh D-200`.

| Kennung | Entscheidung |
| --- | --- |
| [`D-180`](entscheidungen/D-180-physical-ai.md) | Dual-Purpose-Architektur: DSGVO-RAG und Physical AI auf einem Kern |
| [`D-181`](entscheidungen/D-181-entscheidungsregister.md) | Entscheidungsregister als Einzeldokumente |
| [`D-182`](entscheidungen/D-182-publikationsprotokoll.md) | Publikation und Aufräumen von Segmentdateien (gilt für den heutigen Kern; nur bei Neubau ersetzt durch `D-207`) |
| [`D-183`](entscheidungen/D-183-stromausfall-gate.md) | Stromausfall-Gate mit Verlustprüfung |
| [`D-184`](entscheidungen/D-184-kaltstart-und-speicher.md) | Kaltstart und Speicherspitze: messen, dann Vollscan entfernen |
| [`D-185`](entscheidungen/D-185-deterministisches-hashing.md) | Deterministisches Hashing |
| [`D-186`](entscheidungen/D-186-frist-und-anytime.md) | Frist und Anytime-Antwort an Lese-APIs |
| [`D-187`](entscheidungen/D-187-beobachtungs-warteschlange.md) | Nicht blockierende Beobachtungs-Warteschlange |
| [`D-188`](entscheidungen/D-188-herkunft-zeit-vertrauen.md) | Herkunft, Roboterzeit und Vertrauen ohne neuen Formatbruch |
| [`D-189`](entscheidungen/D-189-schutz-vor-automatischer-loeschung.md) | `RetentionPin` und eindeutige Pin-Begriffe |
| [`D-190`](entscheidungen/D-190-c-abi.md) | C-ABI als dritte Unsafe-Insel |
| [`D-191`](entscheidungen/D-191-schluesselquelle.md) | Austauschbare Schlüsselquelle für unbeaufsichtigten Start |
| [`D-192`](entscheidungen/D-192-einsatzprofile.md) | Einsatzprofile, RAM-/Flash-Budgets, Platzreserve und Threads |
| [`D-193`](entscheidungen/D-193-loeschung-und-sicherungen.md) | Löschgarantie und Sicherungen |
| [`D-194`](entscheidungen/D-194-backlog-je-crate.md) | Backlog je Crate |
| [`D-195`](entscheidungen/D-195-freigabe-in-zwei-stufen.md) | Gestufte Freigabe: 1.0 Kern & Compliance, 1.1 Physical AI & Kognition, 1.2 Adaptivität |
| [`D-196`](entscheidungen/D-196-sstable-lesepfad.md) | Einheitlicher Lesepfad: `O_DIRECT` + S3-FIFO statt `mmap` und SIEVE |
| [`D-197`](entscheidungen/D-197-loeschen-nebenlaeufig-und-vollstaendig.md) | Löschen: nebenläufig sicher und vollständig ohne Vollscan |
| [`D-198`](entscheidungen/D-198-suche-nicht-auf-dem-executor.md) | Suche rechnet nicht auf dem Tokio-Executor |
| [`D-199`](entscheidungen/D-199-lebenszyklus-und-herunterfahren.md) | Lebenszyklus, geordnetes Herunterfahren und Fassaden-Schnitt |
| [`D-200`](entscheidungen/D-200-dual-purpose-epag-wiederherstellung.md) | Vertikale Verschmelzung, Vier Nähte und EPAG-Wiederherstellung historischer Algorithmen |
| [`D-201`](entscheidungen/D-201-speicherbudget-io-und-enospc.md) | Hartes Speicherbudget, ENOSPC-Kopplung, fsyncgate und Flash-Schutz |
| [`D-202`](entscheidungen/D-202-retrieval-pipeline-und-zeitmodell.md) | Retrieval-Pipeline (Pre-Scope, SQ8-Crossover, Rohfeature-Kalibrierung), Zeitmodell und Vertikale Relations-Schicht |
| [`D-203`](entscheidungen/D-203-eu-compliance-subject-dek-und-audit.md) | EU-Compliance-Konvergenz: Subject-DEK CryptoShred, zweistufiges verify-erased, Audit-Log und CRA |
| [`D-204`](entscheidungen/D-204-adaptive-regelung-und-ffi-haertung.md) | Korrigierte Adaptive Regelung, Thread-Topologie, P0-Coalescing und gehärtete C-ABI |
| [`D-205`](entscheidungen/D-205-relationen-in-der-engine.md) | Relationen, Ableitungskaskade und Pfadsuche in der Engine |
| [`D-206`](entscheidungen/D-206-types-spec-angleichung.md) | Angleichung SPEC und `contextra-types` (DocId, Fehlerklassen, Fusionsgewichte, StepFloor) |
| [`D-207`](entscheidungen/D-207-store-kern.md) | **Speicherkern-Entwurf & dreistufige Entscheidungsregel (revidiert durch `D-211`):** Dreistufige Abnahme (`Single-Truth-8R` → bedingtes `Blob-V6` → bedingter Fallback `Format 9S`); Zielentwurf Format 9S für den Fallback-Fall |
| [`D-208`](entscheidungen/D-208-wurzelkorrektur-und-implementierungsspezifikation.md) | **Wurzelkorrektur, Hybrid-Entscheidung & Implementierungsspezifikation (P01–P20, Rev. 3):** Evidenz-Bereinigung (`HEAD 6a0c70380`), Ablehnung der `redb`-Hybridlösung (`H1`/`H3` verworfen, `F2` nur Notfall-Fallback), Produkt-Phasen, Experimente `EXP-1`–`EXP-7` und 1:1-Rückverfolgung (Store-Entscheidung fortgeschrieben in `D-211`) |
| [`D-209`](entscheidungen/D-209-lesepfad-vertraege-format-9s.md) | **Lesepfad-Verträge (`INV-VIEW-2`, `INV-DELETE-2`, nicht-blockierender `CommitSink`, `ProfileId`):** Verbindliche Verträge für `Single-Truth-8R` (`D-211`) und den bedingten Fallback Format 9S |
| [`D-210`](entscheidungen/D-210-tiefenaudit-konsolidierung.md) | **Konsolidierung Tiefenaudit (`D-NEU-1..12`), Audit-Bericht und Dokument-Governance:** Geltungsbereich `Single-Truth-8R` gegen bedingten Fallback 9S, zwölf Bausteine, abgelehnte Vorschläge (`IndexKey`, Ringpuffer, v11.0), Recherchen nur unter `docs/research/` |
| [`D-211`](entscheidungen/D-211-single-truth-8r-architekturentscheid.md) | **Finaler Speicherkern-Entscheid `O7 — Single-Truth-8R` mit VoI-gegatetem Stufenpfad:** Reduktion von Format 8 auf `MFW5`-WAL + `SSTable V5` + `MANIFEST` v3 als einzige Wahrheit, Abschaffung von `CSG2`/`ACT7`, Lethe/FADE-Compaction, ersetzbare `IndexCache`-Dateien (`Z-9`), `0 tokio` im Store, Laufzeit-Kernel-Detection (`5.15`/`6.8`+), dreistufige Eskalation (`8R` → bed. `Blob-V6` → bed. `O2 Format 9S`), [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md) |
| [`D-215`](entscheidungen/D-215-recovery-slot-und-schluesseltresor.md) | `keys.hdr` v2 (256 B) mit asymmetrischem Recovery-Slot; dauerhafte Geheimnisse in `vault::LockedRegion`, Kante `crypto` → `sys` |
| [`D-216`](entscheidungen/D-216-signaturschluessel-loeschnachweis.md) | Signaturschlüssel des `DeletionProof` v4: eigener Seed je Store in `subjects.kdb`; Prüfer verlangt erwarteten Schlüssel und `store_id` |
| [`D-217`](entscheidungen/D-217-vfs-statt-vfs9.md) | Kein `Vfs9` unter `Single-Truth-8R`: `Vfs` wird erweitert, `Vfs9` bleibt Teil des Fallbacks Format 9S |
| [`D-219`](entscheidungen/D-219-quellverweis-nach-purged.md) | `Purged` mit `Keep` ersetzt den Quellschlüssel in behaltenen Ableitungen durch deren eigene Quellen; alte Fassungen werden mitgelöscht |
| [`D-220`](entscheidungen/D-220-pdf-objektstroeme.md) | PDF-Objektströme: Einträge im Ladefilter begrenzen; harte Speichergrenze nur im getrennten Prozess (nicht gebaut) |
| [`D-221`](entscheidungen/D-221-subjects-kdb-zweistufig.md) | `subjects.kdb` wächst zweistufig (Wurzel mit Blatt-KEKs, Blattdateien) statt über Hash-Shards; rund 519.000 Einträge |
| [`D-222`](entscheidungen/D-222-loeschkette-vertrag.md) | Vertrag der Löschkette: `Purged` umfasst Katalog und Dateiinventar, Ausnahmen stehen im Beleg, feste Reihenfolge mit Schlüsselwiderruf |
| [`D-223`](entscheidungen/D-223-exp1-ergebnis-und-schreibverstaerkung.md) | Ergebnis von `EXP-1`: Single-Truth-8R wird gebaut, die Schreibverstärkung sinkt vor der Abnahme (`B-584`) |
| [`D-224`](entscheidungen/D-224-loeschkette-vor-physical-ai.md) | Löschkette hat oberste Priorität, Physical AI und Release 1.1 sind zurückgestellt; überholt die Ausrichtung aus `D-180`, `D-195`, `D-200` |
| [`D-225`](entscheidungen/D-225-eigenbau-nur-bei-gleichwertiger-loeschung.md) | Eigenbau bleibt nur bei mindestens gleichwertiger Löschung; `CSG2`/`ACT7`, `full_audit.py` und überflüssiges `unsafe` zum Entfernen freigegeben, kein Ersatz durch Fremdlösungen |
| [`D-226`](entscheidungen/D-226-purged-aus-dem-siegel.md) | `Purged` nennt seine Grundlage; verschlüsselt und nach verlorenem Scan belegt allein das Siegel des Löschkerns (`basis=seal`) |
| [`D-227`](entscheidungen/D-227-loeschfrist-ab-retire-commit.md) | Die Löschfrist zählt ab dem Retire-Commit (Katalog + Zeitindex, kein neues Format); Fristlauf und CLI richten sich nach dem Alter |
| [`D-228`](entscheidungen/D-228-worktree-je-auftrag.md) | Jeder Implementierungsauftrag läuft in einem eigenen Git-Worktree; Integration nur durch den Orchestrator als Fast-Forward |
| [`D-229`](entscheidungen/D-229-dek-je-dokument.md) | Ein DEK je Dokument im Schreibpfad; Schutzart je Persistenzstelle, höchstens 519.178 Dokumente je Store, Bestandsstores nie `crypto_erased` (Entwurf) |
| [`D-230`](entscheidungen/D-230-exit-codes.md) | Exit-Codes folgen der Fehlerklasse; `erase`/`delete` melden Erfolg nur bei erreichter Zielstufe |

Ältere Kennungen (`D-01`…`D-179`, `E-xx`, `W-xx`, `PA-xx`): [`00-historische-kennungen.md`](entscheidungen/00-historische-kennungen.md). Ihre Herleitungstexte sind entfernt, der verbindliche Wortlaut steht in der SPEC.

**Regeln (`D-181`):**
- Kennungen werden nie wiederverwendet. Die nächste freie ist D-230; D-218 ist reserviert.
- Jede Datei beschreibt den geltenden Stand und wird bei Änderungen umgeschrieben. Eine neue Kennung gibt es nur für ein neues Thema.
- Wer an Contextra arbeitet, entscheidet selbst, wenn es dem Produkt hilft. SPEC, Entscheidung, Code und Backlog ändern sich im selben Commit.
- Bei Widerspruch gilt die SPEC, danach die neuere Entscheidung.
- Jede Entscheidung nennt Kontext, Optionen oder Begründung, Festlegung und Abnahme. Umsetzungsschritte stehen im Backlog des jeweiligen Crates (`D-194`).
