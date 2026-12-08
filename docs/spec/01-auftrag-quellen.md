<!-- Teil von docs/SPEC.md (MSA v5.0). Index: docs/SPEC.md. Nur diesen Teil lesen. -->
# SPEC Teil 1: Versionsstand, Produktauftrag, Quellen

*Stand 08.12.2026 · **v5.0** = v4.4 + Rev. 13 (`D-106`…`D-148`, HEAD `ec076072c`): finale Projektentscheidung je Crate, Rangfolge mit `PLAN.md`, Statusmodell `E/C/T/M`, Arbeitsplan mit `V3E` · v4.4 = v4.3 + Erratum `E-57` (Rev. 12, `D-98`…`D-103`) · v4.3 = v4.2 + Erratum `E-56` (Rev. 11, `D-88`…`D-97`) · v4.2 = v4.1 + Erratum `E-54` (`D-79`…`D-87`) · Status: normativ; 0 offene Fachfragen; Werte ohne Messung sind als **Ziel** markiert und in §10.6 mit Messgate geführt · Register: `docs/ENTSCHEIDUNGEN.md` Rev. 13 (`D-01`…`D-148`)*

> **v5.0 (Rev. 13).** Entscheidet je Crate über Behalten, Umbauen, Verschmelzen, Entfernen oder Zurückstellen (`D-126`…`D-148`) und ordnet den Arbeitsplan neu (`D-115`): Zuerst schreibt die Engine über den Store-Commitpfad (`V3E`), dann folgt der Durchstich. Neu sind die Rangfolge mit `PLAN.md` je Crate (`D-106`), die vier Statusmarker (`D-107`), der Formatstand `store_format` 6 (`D-111`), die Auflösung der Research-Widersprüche (`D-120`…`D-124`) und Sicherheitsgrenzen (`D-125`). Widersprüche und Rot-Team: Register Teil 7. Änderungsprotokoll je Absatz: Register Teil 8 §5.

> **v4.4 (Rev. 12).** Übernimmt sechs Mechanismen aus dem Abgleich mit `docs/concepts/` (contextra-storage R9.1, Acta 2.0), ohne deren Architektur: Neuschreib-Reserve für `erase` bei vollem Datenträger (`D-98`), gebündelte Löschkosten (`D-99`), BM25-Statistik über `QueryScope` (`D-100`), Garantiegrenze als eigener Abschnitt §5.5 mit Sprachgate (`D-101`), Löschnachweis mit echter Positivkontrolle (`D-102`), Frist für Lese-Halter (`D-103`).

> **v4.3 (Rev. 11).** Präzisiert v4.2 an zehn Stellen: Slot-Reuse nur bei byte-gleichem Datensatz (`D-88`), dreiwertiges `CommitOutcome` (`D-89`), totales `apply_batch` mit Apply-Reservierung (`D-90`), Quarantäne als Löschschicht (`D-91`), keine Formatmigration bis 1.0 (`D-92`), Gate „Kein stilles Verwerfen“ (`D-93`), Seq-Gate (`D-94`), `compact()`-Auslösung (`D-95`), P3-Wortlaut (`D-96`), FCW-Reichweite (`D-97`).

> **v4.2 (Rev. 10).** Contextra ist ein Prozess mit **einer** Wahrheit: ein Commit = ein `MFW5`-Batch-Frame (Klartext oder AEAD-verkettet) mit atomarer Vergabe von `CommitSeq`, dichten `ChunkSlot`s je `(TenantId, CollectionId)` und Dokument-Manifest-FCW in Schritt 2; Store-eigene zweistufige Pipeline (WAL-Writer-Aktor → Applier-Task über den Ring-0-Port `CommitApplier`); ein dichter Slot-Raum je Collection-Generation mit `OnceLock`-Sichtbarkeitstabelle und `has_vector`-Bitmap; Indizes als abgeleitete Sichten, die mit demselben Flush persistiert werden; kein Observer, kein SSI, kein `contextra-infer-onnx`. Herleitung: `docs/ENTSCHEIDUNGEN.md` §1f/§1g sowie `D-79`…`D-87`. Wo ältere Abschnitte widersprechen, gilt §6.9.

> **Verifikationsgrenze v5.0.** Code-Lesung am `HEAD ec076072c` (Manifeste, Modulbäume, Zeilen- und `pub fn`-Zählung je Crate, gezielte Fundstellen); Auswertung der sechs Berichte unter `docs/research/`; Baseline `cargo check`/`cargo test --workspace` siehe Register Teil 8 §6. Keine neue Messung auf R1. Die folgende Grenze von v4.2 gilt für die damals genannten Läufe.

> **Verifikationsgrenze.** Grundlage dieser Fassung sind: (1) Code-Lesung am `HEAD 55e121e26` (alle relevanten Store-, MVCC-, Vector-, CLI- und E2E-Pfade direkt geprüft); (2) gezielter Testlauf `cargo test -p contextra-mvcc --locked m7_full_register_does_not_reject_disjoint_transactions` (1/1 grün, 0.00 s; Harness-Härtung `2d53bbe65` und Observer-Probe/nextest-Overrides `55e121e26` am HEAD vorhanden); (3) Auswertung von `evidence/bench-20261202T011303Z-b792f7f32/` (248 Criterion-Benchmarks, 45 davon nicht belastbar), `evidence/2026-12-01-*`, `evidence/2026-11-30-*`, `target/criterion/` und `benchmarks/results/local_llm_contextra_bench.md`; (4) gezielte Lektüre von `docs/concepts/*` und des Archivstands vom 10.11.2026 (Commit `b0ec208dc`). Jede Zielzahl ist ein Gate, kein Messwert; Messwerte sind als solche markiert.

---

## 1. Produktauftrag und messbare Ziele

**Auftrag.** Contextra ist die lokale, nachvollziehbare Wissensschicht für LLMs und Agenten in europäischen Unternehmen: Dokumente einlesen, mit Quellenangabe finden, unter einem Token-Budget als Kontext liefern, Zugriffsrechte beachten, nachweisbar löschen, Qualität messen. Auslieferung als Rust-Bibliothek (`contextra`), als ein Binary `contextra` (CLI und Stdio-MCP-Server) und später als Python-Paket.

**Zielgruppe (`D-46`).** Unternehmen mit eigenem Entwickler- oder IT-Team, die LLMs mit eigenen Daten auf eigener Hardware betreiben. Referenzgerät ist ein Büro-Rechner (4 Kerne, 8 GB RAM, SSD); größere Server sind zulässig, aber nicht Bemessungsgrundlage.

**Nicht-Ziele (`D-46`, `D-61`).** Kein Agenten-Framework, keine eigene LLM-Inferenz (kein Candle, kein KV-Cache-Store), kein Modell-Routing per Bandit, keine Git-artige Versionierung (Branches, Merges, Prolly-Trees), kein Krypto-Shredding je Löscheinheit, keine signierten Löschbeweise, kein Netzwerk-Listener im MCP-Server, keine Rechtsberatung (AVV-/Art.-30-Generatoren).

**Produktziele in Prioritätsreihenfolge:**

1. **(P0) Benutzbarkeit.** Auf einem frischen Rechner: Binary starten, Ordner einlesen, Frage stellen, Treffer mit Quelle erhalten, Dokument löschen, Treffer verschwinden. Das ist der Abnahmetest `E2E-0` (§10.4); er läuft gegen das Release-Binary ohne Testfeatures.
2. **(P1) Retrieval-Qualität und Latenz.** Hybrid ≥ bester Einzel-Retriever auf der Eval-Suite (§10.5); parallele Signale; genau 1× Hydration nach der Fusion; Hybrid-Query p50 ≤ 2 ms, p99 ≤ 8 ms auf R1 (100k Chunks, 384 d, ohne Embedding).
3. **(P2) Ressourcenschonung.** Feste Speicherobergrenze mit Buchführung statt OOM (`D-55`); 100k Chunks à 384 d ≤ 512 MiB RSS ohne Modell; Kontext-Packer spart LLM-Token (`D-52`); Embedding wird nie doppelt gerechnet (`D-51`).
4. **(P3) Crash-Sicherheit und saubere Nebenläufigkeit.** Kein stiller Verlust (`D-96`). Im Modus `Synced` bleibt jeder quittierte Commit erhalten. Einzige Ausnahme: Der letzte Frame eines Segments ist `Ambiguous` (§6.3), also physisch nicht von einem nicht quittierten Teilschreiben zu unterscheiden. Dann sichert `open()` die Rohbytes (`WalTailPolicy::Quarantine`, Default) und meldet den Verlust in `OpenReport.wal_tail_loss`, oder es bricht ab (`WalTailPolicy::Fail`). Im Modus `Buffered` dürfen quittierte Commits seit dem letzten `fsync` fehlen; `open()` meldet `RecoveredWithLoss`. `MemoryOnly` sagt keine Dauerhaftigkeit zu. Snapshot-Isolation über `CommitSeq` (nie `u64::MAX` im Lesepfad, `D-66`/`D-79`); widerspruchsfreie Lock-Ordnung; 3-Wege-WAL-Tail-Klassifikation (`Torn` / `Ambiguous` / `Corrupt`, `D-81`).
5. **(P4) Ehrliche, atomare Löschung.** Löschen eines Dokuments entfernt **alle** seine Chunks in einer Transaktion (`D-49`); `erase` mit G1-ReadGate und G3-Dateisystem-Purge (`D-34`), auch bei vollem Datenträger (`D-98`), belegt durch Scanner mit echter Positivkontrolle (`D-102`); Garantiegrenze nach §5.5 (`D-101`).
6. **(P5) Produktionsreife.** 0 Panics im Produktionspfad (erzwungen per `cargo clippy --lib --bins -- -F ...`), `unsafe` nur in `contextra-sys`/`contextra-simd`, `deny.toml` ohne Advisory-Ausnahmen ab `F1.5`, CI grün auf Linux, macOS und Windows (`D-57`, `D-85`).

---

## 2. Quellen und Rangfolge

Bei Widerspruch gewinnt die niedrigere Rangzahl (`D-106`):

1. **`docs/SPEC.md` (MSA v5.0)** — Normtext.
2. **`docs/ENTSCHEIDUNGEN.md` (Rev. 13)** — Herleitung, Errata, Widersprüche.
3. **`capabilities.toml`** — Ringe und erlaubte Kanten; Soll-Änderungen in Register Teil 9.
4. **`PLAN.md` des Crates** (`crates/<crate>/PLAN.md`, `tests/arch/PLAN.md`, `tests/e2e/PLAN.md`, `benchmarks/contextra-bench/PLAN.md`) — Umsetzung, Schritte, Tests. Verweist auf SPEC und Register, wiederholt keinen Normtext. Widerspricht sie der SPEC, gilt die SPEC und die `PLAN.md` ist zu korrigieren.
5. **Code am HEAD mit grünen Tests.**
6. **`API.md` (generiert) und `README.md` der Crates** — beschreibend.
7. **Informativ:** `docs/research/` (Index `docs/research/INDEX.md`), Archiv-Commit `b0ec208dc`.

Jede Aussage hat genau einen Ort: Normtext in der SPEC, Herleitung im Register, Crate-Umsetzung in der `PLAN.md`.

---
