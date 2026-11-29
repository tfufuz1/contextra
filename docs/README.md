# Dokumentationsindex

**Stand:** 29.11.2026 · **Repository-HEAD bei Erstellung:** `d5fa77f`

Dieser Index ordnet alle Dokumente unter `docs/` nach Status und zeigt, welche Quelle für welche Aussage gilt. Er ersetzt keine Norm. Normativ ist `docs/SPEC.md`; bei Widerspruch gilt SPEC §2.

## 1. Statusklassen

| Klasse | Bedeutung | Umgang |
| --- | --- | --- |
| **normativ** | Norm und verbindliche Entscheidungen | Änderung nur als Erratum (SPEC Anhang A) bzw. über das Entscheidungsregister |
| **detail** | Ist-/Soll-Spezifikation eines Crates oder Themas | Gilt nur für den angegebenen HEAD. Vor Nutzung Stand prüfen (`git rev-parse HEAD`, Diff seit dem Stand) |
| **analyse** | Zeitgebundene Analyse, Plan oder Evidenzbewertung | Historie. Nicht als aktueller Ist-Zustand zitieren |
| **überholt** | Durch ein genanntes Dokument ersetzt. Kopf trägt einen Hinweis | Nur zur Nachvollziehbarkeit lesen |
| **generiert** | Aus dem Code erzeugt | Nicht von Hand editieren. Generator siehe Tabelle |

## 2. Metadaten für neue Dokumente

Jedes neue Dokument beginnt direkt unter dem Titel mit einem Metadatenblock:

> **Typ:** detail · **Crate:** `contextra-…` · **Stand:** JJJJ-MM-TT · **HEAD:** `<sha>` · **Status:** aktuell

Ist ein Dokument ersetzt, lautet der Status `überholt durch `<datei>``.

**Benennung.** Neue Dateien in kebab-case, Muster `contextra-<crate>-spezifikation.md` oder `<thema>-analyse-JJJJ-MM-TT.md`. Bestehende Namen bleiben unverändert, weil SPEC, ENTSCHEIDUNGEN und Code-Kommentare sie per Dateiname zitieren. Eine Umbenennung ist ein eigener, geprüfter Schritt mit Aktualisierung aller Verweise.

## 3. Inventar

| Datei | Klasse | Gilt für | Stand / HEAD | Hinweis |
| --- | --- | --- | --- | --- |
| `SPEC.md` | normativ | gesamtes Repository | Rev. 4, 29.11.2026, HEAD `b6c2716` | Lesekarte §0 veraltet (E-DOC-01…03) |
| `ENTSCHEIDUNGEN.md` | normativ | Entscheidungen D-01…D-22 | Rev. 3, 28.11.2026 | Bei Widerspruch zu einem Eingangsdokument gilt das Register |
| `contextra-checkpoint – Spezifikation (Ist-Stand und Soll-Zustand).md` | detail | `checkpoint` | 29.11.2026, HEAD nicht angegeben | – |
| `contextra-crypto-spezifikation.md` | detail | `crypto` | 29.11.2026, HEAD nicht angegeben | SPEC-CRYPTO-001 v1.0 |
| `contextra-durable-fs_SPEZIFIKATION.md` | detail | `durable-fs` | HEAD `56f2fd43b` | Reife laut Manifest `beta` |
| `contextra-engine — Spezifikation Ist- und Soll-Zustand (ENG-SPEC v1.0).md` | detail | `engine` | HEAD `56f2fd43b` | Entwurf zur Freigabe |
| `contextra-graph-spezifikation.md` | detail | `graph` | HEAD `56f2fd43b` | Entwurf zur Freigabe |
| `contextra-mvcc — Ist-Analyse und Soll-Spezifikation.md` | detail | `mvcc` | HEAD `56f2fd43b` | – |
| `contextra-store_Ist-Soll-Spezifikation.md` | detail | `store` | HEAD `56f2fd43b`, Rev. 5 | **Maßgeblich für Store.** Konsolidiert die drei Store-Dokumente darunter |
| `contextra-text-SPEC.md` | detail | `text` | HEAD `56f2fd43b` | – |
| `contextra-vector – Spezifikation Ist- und Soll-Zustand.md` | detail | `vector` | HEAD `56f2fd43b` | **Maßgeblich für Vector** |
| `Contextra – Implementierungsspezifikation vollständige Löschung (Erasure).md` | detail | Löschkette, Querschnitt | 29.11.2026, HEAD `b6c2716` | Quelle `docs/erasure/` fehlt im Repository |
| `contextra-store Implementierungsspezifikation.md` | überholt | `store` | 27.11.2026, HEAD `9173b20eb` | Durch Rev. 5 ersetzt |
| `contextra-store Implementierungsspezifikation Teil 2 – evidenzbasierte Korrektur.md` | überholt | `store` | HEAD `c93788a02` | Durch Rev. 5 konsolidiert |
| `contextra-vector – Implementierungsspezifikation.md` | überholt | `vector` | 27.11.2026 | Laut eigenem Kopf durch das Ist-/Soll-Dokument ersetzt |
| `BENCHMARK_EVIDENCE_ANALYSE_2026-11-28.md` | analyse | Benchmarks, Evidenz | 28.11.2026 | Enthält Messstand `ff2c2a41c` |
| `IMPLEMENTIERUNGSPLAN_VERIFIKATION_UND_FIXES_2026-11-28.md` | analyse | querschnittlich | 28.11.2026, Code-Stand `c93788a02` | Plan, kein Ist-Zustand |
| `CONTEXTRA_INTERFACE_SPECIFICATION.md` | generiert | alle Crates | 29.11.2026 | Rund 8 000 Zeilen. Nur mit `rg` oder `sed -n` lesen |
| `CONTEXTRA_INTERFACE_SPECIFICATION_20261129.md` | generiert | identisch zu obiger Datei | 29.11.2026 | Datierte Kopie, bytegleich (md5 identisch) |
| `crate-coupling-report.md` | generiert | alle Crates | 27.11.2026 | Enthält lokalen Pfad `/home/freddy/…`. Nicht editieren |

**Außerhalb von `docs/`:** `AGENTS.md` und `CLAUDE.md` (Repository-Anweisungen), `crates/<crate>/AGENTS.md`, `crates/<crate>/README.md` und `API.md`, `benchmarks/README.md`, `evidence/*/summary.md` (generierte Messberichte, nur Evidenz).

## 4. Befunde und fehlende Referenzen

Die Befunde sind als Errata in `docs/SPEC.md` Anhang A eingetragen (Einträge `E-DOC-01` bis `E-DOC-11`).

**Fehlende Dateien, auf die Code, Tests oder Tools verweisen:**

| Referenz | Verwiesen von |
| --- | --- |
| `docs/erasure/00–14` (Erasure-Quellen) | `docs/SPEC.md` §0, §2; `crates/contextra-testkit/tests/invariant_coverage.rs:18`; `tools/erasure_gates.py`; `mutants-guarantees.toml` |
| `docs/REDUCTION_SPEC.md` | `tests/arch/src/lib.rs:10` |
| `docs/specs/CONTEXTRA_SPEC_v2.md` | `crates/contextra-store/tests/wal_backpressure.rs:1`; `crates/contextra-vector/tests/sq8_bias_calibration.rs:2` |
| `ARCHITECTURE.md`, `CONSTITUTION.md`, `VETOES.md`, `PLAN.md` | `docs/SPEC.md` §2; `tools/generate_interface_spec.py` |
| `scripts/generate_interface_spec.py` | Doku-Kopf der generierten Datei. Der Generator liegt in `tools/` |
| `docs/spec/`, `docs/refactor/` | Eingabeliste von `tools/generate_interface_spec.py` |

**Kein Fehler, aber zu beachten:** `docs/diagnostics/` ist das Ausgabeverzeichnis mehrerer Werkzeuge in `tools/` und wird nicht versioniert.

**Fehlschlagender Test:** `contextra-testkit`, `invariant_coverage::every_invariant_test_id_exists_or_is_pending` (wegen der fehlenden Erasure-Quelle).

## 5. Lesereihenfolge nach Aufgabe

| Aufgabe | Lesen |
| --- | --- |
| Jede Aufgabe | `AGENTS.md`, `CLAUDE.md`, `docs/SPEC.md` §1–§4, §10 |
| Was ist als Nächstes zu tun? | `docs/SPEC.md` §9 |
| Store (WAL, Manifest, Compaction) | `contextra-store_Ist-Soll-Spezifikation.md`, nur das betroffene Arbeitspaket |
| Vector (Persistenz, Format, Concurrency) | `contextra-vector – Spezifikation Ist- und Soll-Zustand.md`, nur das Arbeitspaket |
| Erasure, Gates, Löschtests | `SPEC.md` §5, §8; `Contextra – Implementierungsspezifikation vollständige Löschung (Erasure).md` |
| Warum gilt X, Abweichung von einer Quelle | `docs/SPEC.md` Anhang A und B; `docs/ENTSCHEIDUNGEN.md` |
| Ein einzelnes Crate | `crates/<crate>/AGENTS.md`, dann die Detailspezifikation aus Tabelle §3 |
| Benchmarks | `benchmarks/README.md`, `BENCHMARK_EVIDENCE_ANALYSE_2026-11-28.md` |

Generierte Dateien nie vollständig laden. Eine Schnittstelle sucht man mit `rg -n "pub (fn|struct|enum|trait) <Name>" docs/CONTEXTRA_INTERFACE_SPECIFICATION.md`.
