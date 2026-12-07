# AGENTS.md — Contextra

Kanonische, tool-neutrale Single Source of Truth für alle Coding-Agenten (Claude Code, Gemini / Antigravity). Crate-spezifische Verträge liegen in `crates/<crate>/AGENTS.md` sowie `benchmarks/contextra-bench/AGENTS.md` und `tests/arch/AGENTS.md`; **jede Crate-`AGENTS.md` verweist verbindlich auf ihre Crate-spezifische `PLAN.md` als disjunkte Implementierungsspezifikation** (ergänzt durch `SPEC.md`, `API.md`; Backlog ausschließlich in der Wurzel-`TASKS.md`). Seit Rev. 9 ist jede `PLAN.md` kompakt (Auftrag, Soll, Invarianten, Arbeit). Abschnittsverweise `PLAN.md §n` aus älteren Dateien zeigen auf `git show ad9f3cd99:<pfad>/PLAN.md`; Crate-`TASKS.md` gibt es nicht mehr (`git show ad9f3cd99:<pfad>/TASKS.md`). Die Pläne aufgelöster Crates (`D-77`) stehen in der Ziel-Crate.

## 1. Auftrag & Erfolgsmaßstab

Contextra ist eine eingebettete, durable hybride Speicher- und Abrufmaschine für LLM-RAG (LSM/WAL + MVCC + HNSW/SQ8 + BM25/WAND + CSR-Graph + RRF + Stdio-MCP). Maßstab für „fertig“ sind die Produktziele P1–P5 in `docs/SPEC.md` §1:
- **P1:** Retrieval-Qualität ≥ bestes Einzelsignal, parallele Signale, exakt 1× Hydration nach RRF.
- **P2:** Begrenztes RAM-Budget (eviction-fähige Posting-Caches, `mmap`, keine `O(N+E)`-Deep-Clones).
- **P3:** Crash-Sicherheit & Snapshot-Isolation über **eine** Sequenzdomäne `CommitSeq` je Commit-Batch (nie `u64::MAX` im Query-Pfad, nie `TxId` als Sichtbarkeit; `docs/SPEC.md` §6.9).
- **Vertikale Verschmelzung & Finale Entscheidungen (Rev. 9/10, `D-66`…`D-87`, `E-50`/`E-54`):** Ein Commit = ein `MFW5`-WAL-Batch-Frame = ein `fsync` (atomare Vergabe von `CommitSeq`, dichten `ChunkSlot`s je `(TenantId, CollectionId)` und Dokument-Manifest-FCW in Schritt 2 im WAL-Writer-Aktor → Applier-Task über Ring-0-Port `CommitApplier`); Indizes sind abgeleitete Sichten ohne eigenen Commit und ohne Kompensation; ein dichter `ChunkSlot`-Raum je Collection-Generation mit `OnceLock`-Sichtbarkeitstabelle und `has_vector`-Bitmap; ein Flush persistiert LSM und Index-Segmente in einem Manifest-Eintrag; kein Observer, kein SSI, kein `contextra-infer-onnx`. Crate-Zuschnitt `D-77`: `mvcc`, `sync`, `checkpoint` → `store`; `rank` → `engine`; `db` entfernt (`E-52`). Phase V in `TASKS.md` hat Vorrang.
- **P4:** Ehrliche Löschsemantik (`D-34` Rev. 6: `delete` Retire/Tombstone + schlanke Löschkette `erase` mit G1-ReadGate & G3-Dateisystem-Purge + `drop_collection` nach `D-06` + `compact()`).
- **P5:** 0 Panics im Produktionspfad, `unsafe` strikt auf Inseln isoliert, grüne deterministische Gates.

## 2. Normative Rangfolge & Minimal Context Principle

Bei Widerspruch gewinnt die niedrigere Rangzahl (`docs/SPEC.md` §2):
1. `docs/SPEC.md` (MSA v4.2 — Master-Spezifikation; v4.2 = v4.1 + `E-54`)
2. `docs/ENTSCHEIDUNGEN.md` (Rev. 10, Entscheidungsregister `D-01`..`D-87`; Produktzuschnitt `D-46`..`D-65` via `E-46`/`E-47`; vertikale Verschmelzung & Finalisierung `D-66`..`D-87` via `E-50`/`E-54`)
3. `capabilities.toml` (Ring-Hierarchie 0→1→2→3→4, erlaubte interne Abhängigkeiten, Unsafe-Inseln)
4. Grüner Code am `HEAD`
5. Crate-Doku (`crates/<crate>/{AGENTS,TASKS,PLAN,SPEC,API}.md`, `benchmarks/contextra-bench/{AGENTS,PLAN}.md`, `tests/arch/{AGENTS,PLAN}.md` — `PLAN.md` ist jeweils die verbindliche, aus `docs/SPEC.md`, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` und `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` abgeleitete Crate-Sub-Spezifikation)

**Kontext-Disziplin (< 60 % Auslastung):** Gezielt per `rg` / `sed -n` lesen; generierte Großdateien (`docs/CONTEXTRA_INTERFACE_SPECIFICATION_*.md`, `docs/crate-coupling-report.md`) niemals vollständig laden. Exakte Symbole per `rg` prüfen; konzeptionelle Fragen bedarfsgesteuert über die MCP-Tools `contextra_dev_*` (`docs/local/lokales-llm-setup.md`).

## 3. Verbindliche Regeln (1–10)

1. **Normen ändern sich ausschließlich über Errata:** Abweichungen von `docs/SPEC.md` erfordern einen expliziten Beschluss und einen belegten Eintrag in `docs/SPEC.md` Anhang A (`Datei:Zeile`).
2. **Neue interne Abhängigkeit = drei synchrone Änderungen im selben PR:** `capabilities.toml`, `docs/SPEC.md` §3.1 und Anhang A aktualisieren; vorab Zyklen- und Ring-Freiheit mit `cargo tree` verifizieren.
3. **Persistenzformate erfordern Migrationsnachweise:** Änderungen an WAL, SSTable (V4), Manifest (v2), HNSW-Header oder Schlüsselformaten liefern Migration, Fixture und Abwärtskompatibilitätstest mit.
4. **Schreib- und Durability-Pfade erfordern Crash-Tests:** Jede Änderung an WAL, Flush, Manifest-Commit, `write_atomic`/`rename` oder `fsync`/`sync_dir` enthält einen deterministischen Crash- oder Fault-Injection-Test (`CrashVfs`/`FaultVfs` bzw. `--features fault-injection`).
5. **`unsafe` bleibt auf die Inseln `contextra-sys` und `contextra-simd` beschränkt:** Alle anderen Crates erzwingen `#![forbid(unsafe_code)]`; jeder `unsafe`-Block dokumentiert vorab seine Invariante mit `// SAFETY:`.
6. **Benchmark- & Recall-Baselines sind geschützt:** Baselines werden nur mit reproduzierbarem Messbeleg auf validiertem Medium (`docs/SPEC.md` §10.2) angepasst; Recall-Regressionen sind Blocker.
7. **Stdio-exklusiver MCP-Transport (ADR-010):** `contextra-mcp` kommuniziert ausschließlich über lokales Stdio (kein Netzwerk-/HTTP-Listener).
8. **Ehrliche Lösch- und Garantiegrenzen (`docs/SPEC.md` §5, `D-34` Rev. 6):** Versprich ausschließlich Anwendungs- und Dateisystem-Garantien (logische Unsichtbarkeit ab `delete` bzw. G1-ReadGate, physische Bereinigung aktiver Contextra-Dateien bei `erase()`/`compact()`/`drop_collection`); mache keine Aussagen über SSD-Wear-Leveling, OS-Swap, CoW-Snapshots, externe Backups/Checkpoints oder rechtliche Compliance.
9. **Verifizierte Befunde statt Annahmen:** Berichte transparent, welche Gates tatsächlich liefen und mit welchem Ergebnis; fehlschlagende Tests bleiben sichtbar benannt, bis die Ursache behoben ist.
10. **Ein isoliertes Arbeitspaket pro Loop-Zyklus / PR:** Arbeite disjunktiv im Datei-Scope eines einzelnen Pakets aus `TASKS.md` (`docs/SPEC.md` §11) und nenne den geprüften `HEAD`-Commit.

## 4. Nicht-ableitbare Fallstricke & Invarianten

- **Zero-Panic & P28-Determinismus:** Produktionscode nutzt typisierte `Result`-Pfade (`ContextraError` Ziel ≤ 24 B) ohne `unwrap`/`expect`/`panic!` und ohne Slice-Indexierung `[]` (`Cargo.toml` `[workspace.lints]`). Zeit läuft über `Clock`, Zufall über `Rng`, deterministische Maps über `BTreeMap`/`BTreeSet` (`clippy.toml`). Keine Sync-Locks über `.await`.
- **Toolchain & Ressourcen:** `rust-toolchain.toml` pinnt `1.89.0`. Nur in Offline-Sandboxen ohne vorinstalliertes `1.89.0` wird `RUSTUP_TOOLCHAIN=stable` genutzt (im Bericht vermerken). Bei knappem RAM `CARGO_BUILD_JOBS` begrenzen; vor Arbeitsbeginn `git status -s` auf fremde Änderungen prüfen.
- **Lokaler RAG-Index (`DirLock`):** Wenn der MCP-Server `contextra-local-dev` läuft, hält er den exklusiven `DirLock` auf `target/local-llm/contextra-repo-db` — dann die MCP-Tools `contextra_dev_*` statt paralleler `./tools/local-llm/ctx-llm`-Aufrufe verwenden.
- **Human-in-the-Loop-Pflicht:** Irreversible oder sicherheitskritische Eingriffe (`git push --force`, Verwerfen fremder Working-Tree-Änderungen, Spezifikations-/Baseline-Overrides, `sudo`/Systemeingriffe) erfordern explizite Nutzerfreigabe.

## 5. Agentischer Loop & Zustandsdateien

- **Zustandsübergabe über Dateien (Fresh Context):**
  - `docs/SPEC.md` — Eingefrorene Master-Spezifikation (Rang 1).
  - `TASKS.md` — Schrumpfendes Backlog der offenen Pakete (Phasen `V`, `F0`–`F4`, `docs/SPEC.md` §11).
  - `PROGRESS.log` — Append-only Protokoll abgeschlossener Zyklen und Gate-Nachweise.
  - `KNOWLEDGE.md` — Kuratierter Anti-Recurrence-Speicher für verifizierte Wurzelursachen und verworfene Sackgassen.
- **Loop & Verifikation:** Zyklus `Research → Plan → Implement → Verify`. Nach max. 12 nicht-konvergierenden Aktionen abbrechen, Ursache sichern und neu planen (Circuit Breaker). Jeder Implementierungszyklus schließt zwingend über `./scripts/verify.sh -p <crate>` (bzw. `--workspace` bei Änderungen an `contextra-types`/`contextra-ports`) ab; `<promise>COMPLETE</promise>` gilt nur nach Exit-Code `0`.
