<!-- Teil von docs/SPEC.md (MSA v6.0). Index: docs/SPEC.md. Nur diesen Teil lesen. -->
# SPEC Teil 1: Versionsstand, Produktauftrag, Quellen

*Stand 08.12.2026 · **v5.0** = v4.4 + Rev. 13 (`D-106`…`D-148`, HEAD `ec076072c`): finale Projektentscheidung je Crate, Rangfolge mit `PLAN.md`, Statusmodell `E/C/T/M`, Arbeitsplan mit `V3E` · v4.4 = v4.3 + Erratum `E-57` (Rev. 12, `D-98`…`D-103`) · v4.3 = v4.2 + Erratum `E-56` (Rev. 11, `D-88`…`D-97`) · v4.2 = v4.1 + Erratum `E-54` (`D-79`…`D-87`) · Status: normativ; 0 offene Fachfragen; Werte ohne Messung sind als **Ziel** markiert und in §10.6 mit Messgate geführt · Register: `docs/ENTSCHEIDUNGEN.md` Rev. 13 (`D-01`…`D-148`)*

> **v6.0 (Rev. 14, 13.12.2026).** `docs/PRODUKTSPEZIFIKATION.md` (PS) wird Rang 1. Neu: Zielgruppe Einzelnutzer und Kleinteams, ein Textpfad mit deutschem Analyzer, Chunk als Sucheinheit, Ingest über die Fassade, physisches CLI-`delete`, Arbeitsplan in Phasen 0–6 (`D-153`…`D-170`).

> **v5.0 (Rev. 13).** Entscheidet je Crate über Behalten, Umbauen, Verschmelzen, Entfernen oder Zurückstellen (`D-126`…`D-148`) und ordnet den Arbeitsplan neu (`D-115`): Zuerst schreibt die Engine über den Store-Commitpfad (`V3E`), dann folgt der Durchstich. Neu sind die Rangfolge mit `PLAN.md` je Crate (`D-106`), die vier Statusmarker (`D-107`), der Formatstand `store_format` 6 (`D-111`), die Auflösung der Research-Widersprüche (`D-120`…`D-124`) und Sicherheitsgrenzen (`D-125`). Widersprüche und Rot-Team: Register Teil 7. Änderungsprotokoll je Absatz: Register Teil 8 §5.

> **v4.4 (Rev. 12).** Übernimmt sechs Mechanismen aus dem Abgleich mit `docs/concepts/` (contextra-storage R9.1, Acta 2.0), ohne deren Architektur: Neuschreib-Reserve für `erase` bei vollem Datenträger (`D-98`), gebündelte Löschkosten (`D-99`), BM25-Statistik über `QueryScope` (`D-100`), Garantiegrenze als eigener Abschnitt §5.5 mit Sprachgate (`D-101`), Löschnachweis mit echter Positivkontrolle (`D-102`), Frist für Lese-Halter (`D-103`).

> **v4.3 (Rev. 11).** Präzisiert v4.2 an zehn Stellen: Slot-Reuse nur bei byte-gleichem Datensatz (`D-88`), dreiwertiges `CommitOutcome` (`D-89`), totales `apply_batch` mit Apply-Reservierung (`D-90`), Quarantäne als Löschschicht (`D-91`), keine Formatmigration bis 1.0 (`D-92`), Gate „Kein stilles Verwerfen“ (`D-93`), Seq-Gate (`D-94`), `compact()`-Auslösung (`D-95`), P3-Wortlaut (`D-96`), FCW-Reichweite (`D-97`).

> **v4.2 (Rev. 10).** Contextra ist ein Prozess mit **einer** Wahrheit: ein Commit = ein `MFW5`-Batch-Frame (Klartext oder AEAD-verkettet) mit atomarer Vergabe von `CommitSeq`, dichten `ChunkSlot`s je `(TenantId, CollectionId)` und Dokument-Manifest-FCW in Schritt 2; Store-eigene zweistufige Pipeline (WAL-Writer-Aktor → Applier-Task über den Ring-0-Port `CommitApplier`); ein dichter Slot-Raum je Collection-Generation mit `OnceLock`-Sichtbarkeitstabelle und `has_vector`-Bitmap; Indizes als abgeleitete Sichten, die mit demselben Flush persistiert werden; kein Observer, kein SSI, kein `contextra-infer-onnx`. Herleitung: `docs/ENTSCHEIDUNGEN.md` §1f/§1g sowie `D-79`…`D-87`. Wo ältere Abschnitte widersprechen, gilt §6.9.

> **Verifikationsgrenze v5.0.** Code-Lesung am `HEAD ec076072c` (Manifeste, Modulbäume, Zeilen- und `pub fn`-Zählung je Crate, gezielte Fundstellen); Auswertung der sechs Berichte unter `docs/research/`; Baseline `cargo check`/`cargo test --workspace` siehe Register Teil 8 §6. Keine neue Messung auf R1. Die folgende Grenze von v4.2 gilt für die damals genannten Läufe.

> **Verifikationsgrenze.** Grundlage dieser Fassung sind: (1) Code-Lesung am `HEAD 55e121e26` (alle relevanten Store-, MVCC-, Vector-, CLI- und E2E-Pfade direkt geprüft); (2) gezielter Testlauf `cargo test -p contextra-mvcc --locked m7_full_register_does_not_reject_disjoint_transactions` (1/1 grün, 0.00 s; Harness-Härtung `2d53bbe65` und Observer-Probe/nextest-Overrides `55e121e26` am HEAD vorhanden); (3) Auswertung von `evidence/bench-20261202T011303Z-b792f7f32/` (248 Criterion-Benchmarks, 45 davon nicht belastbar), `evidence/2026-12-01-*`, `evidence/2026-11-30-*`, `target/criterion/` und `benchmarks/results/local_llm_contextra_bench.md`; (4) gezielte Lektüre von `docs/concepts/*` und des Archivstands vom 10.11.2026 (Commit `b0ec208dc`). Jede Zielzahl ist ein Gate, kein Messwert; Messwerte sind als solche markiert.

---

## 1. Produktauftrag und messbare Ziele

**Auftrag (`D-153`).** Contextra ist ein lokaler Wissensspeicher für MCP-fähige KI-Assistenten (Desktop-Clients, IDEs) mit CLI. Der Nutzer gibt einen Ordner mit Text-, Markdown-, PDF- und DOCX-Dateien an; Contextra indiziert ihn, beantwortet Suchanfragen mit Abschnitten samt Datei und Überschriftenpfad und löscht Dokumente auf Wunsch physisch mit Nachweis. Vollständig offline. Einzelheiten: PS §2.

**Zielgruppe (`D-154`).** Einzelnutzer und Kleinteams (zwei bis zehn Personen) mit vertraulichen Unterlagen, ohne Servervorsatz; Deutsch im Vordergrund. Die Zielgruppe ist eine Hypothese, geprüft im Nutzertest (Phase 6).

**Nicht-Ziele (PS §2.5, `D-61`).** Graph, GUI, Mehrbenutzerbetrieb, Netzwerkdienst, ACLs und Mandanten im Produktpfad, signierte Löschnachweise, Verschlüsselung at rest (später), Versionierung und Stichtagsabfragen, Reranker, eigene Modellinferenz, LLM im Produkt, Agenten-Framework, Rechtsberatung.

**Produktziele in Prioritätsreihenfolge:**

1. **(P0) Benutzbarkeit.** `ingest`, `search` mit Quelle, `delete`, Neustart weiterhin leer (`E2E-0`, §10.4); erster Treffer höchstens 5 Minuten nach Installation.
2. **(P1) Findbarkeit.** Die Stelle wird gefunden, auch in deutschen Varianten (`D-156`, `D-157`); Median-Nutzlast des Top-1-Treffers unter 2 KB; p50 ≤ 10 ms, p95 ≤ 30 ms bei 100.000 Chunks (BM25).
3. **(P2) Ressourcen.** RSS bei 100.000 Chunks Pflicht ≤ 1 GiB, Ziel ≤ 512 MiB; Neustart Pflicht ≤ 5 s, Ziel ≤ 2 s.
4. **(P3) Crash-Sicherheit und saubere Nebenläufigkeit.** Kein stiller Verlust (`D-96`). Im Modus `Synced` bleibt jeder quittierte Commit erhalten. Einzige Ausnahme: Der letzte Frame eines Segments ist `Ambiguous` (§6.3). Dann sichert `open()` die Rohbytes (`WalTailPolicy::Quarantine`, Default) und meldet den Verlust in `OpenReport.wal_tail_loss`, oder es bricht ab (`WalTailPolicy::Fail`). Im Modus `Buffered` dürfen quittierte Commits seit dem letzten `fsync` fehlen; `open()` meldet `RecoveredWithLoss`. `MemoryOnly` sagt keine Dauerhaftigkeit zu. Snapshot-Isolation über `CommitSeq`; 3-Wege-WAL-Tail-Klassifikation (`Torn` / `Ambiguous` / `Corrupt`, `D-81`).
5. **(P4) Ehrliche Löschung.** `D-158`: CLI `delete` entfernt physisch und belegt es; Garantiegrenze nach §5.5 und PS §6.4.
6. **(P5) Produktionsreife.** 0 Panics im Produktionspfad, `unsafe` nur in `contextra-sys`/`contextra-simd`, CI grün auf Linux, macOS und Windows. Eine Zusage gilt erst mit laufendem Test (`D-169`).

---

## 2. Quellen und Rangfolge

Bei Widerspruch gewinnt die niedrigere Rangzahl (`D-106`):

1. **`docs/PRODUKTSPEZIFIKATION.md`** — Produktentscheidungen, Verträge, Gates, Phasen (`D-153`…`D-170`).
2. **`docs/SPEC.md` (MSA v6.0)** — Architektur- und Engineering-Norm; weicht sie von Rang 1 ab, ist sie zu korrigieren.
3. **`docs/ENTSCHEIDUNGEN.md` (Rev. 14)** — Herleitung, Errata, Widersprüche.
4. **`capabilities.toml`** — Ringe und erlaubte Kanten; Soll-Änderungen in Register Teil 9.
5. **`PLAN.md` des Crates** (`crates/<crate>/PLAN.md`, `tests/arch/PLAN.md`, `tests/e2e/PLAN.md`, `benchmarks/contextra-bench/PLAN.md`) — Umsetzung, Schritte, Tests. Verweist auf SPEC und Register, wiederholt keinen Normtext. Widerspricht sie der SPEC, gilt die SPEC und die `PLAN.md` ist zu korrigieren.
6. **Code am HEAD mit grünen Tests.**
7. **`API.md` (generiert) und `README.md` der Crates** — beschreibend.
8. **Informativ:** `docs/research/` (Index `docs/research/INDEX.md`), Archiv-Commit `b0ec208dc`.

Jede Aussage hat genau einen Ort: Normtext in der SPEC, Herleitung im Register, Crate-Umsetzung in der `PLAN.md`.

---
