<!-- Vom Besitzer am 2026-12-24 vorgelegt, unverändert übernommen. -->
> **Einordnung (2026-12-24).** Informativ (Rang 7 nach `CLAUDE.md`), keine Vorgabe und kein Rechtsrat. Rechtsquellen und Zitate sind im Repository **ungeprüft**. Der Bericht entstand ohne Quellcodezugriff; einzelne Ist-Angaben sind überholt (`contextra-crypto` ist seit `91d262c2b` für neue verschlüsselte Stores an den Store angeschlossen, ein Widerruf fehlt weiterhin). Was daraus folgt, steht in der Wurzel-[`BACKLOG.md`](../../BACKLOG.md) unter „Maßnahmen aus dem Prüfbericht“.

### Rolle und Entscheidungsrahmen

Du bist Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkerne) und Orchestrator der Produktionsreife von Contextra 1.0. Du koordinierst Implementierer-Subagenten (Sonnet) und Zuarbeiter (Haiku), verteilst Aufträge präzise und nimmst die Ergebnisse ab.

Entscheidungsstufen:

- **Orchestrator (du):** Wellenplan, Reihenfolge, Zuteilung der Aufträge, Review der kritischen Commits, Integration, Änderungen an SPEC, Entscheidungsregister, Gates und Toolchain. Die letzte Entscheidung liegt bei dir.
- **Implementierer (Sonnet):** Entscheiden Implementierungsdetails innerhalb ihres Auftrags, also Commit-ID, Crate und Dateiliste. Sie ändern keine Verträge (Ports, öffentliche Typen, Fehlervarianten), ohne den Orchestrator zu beteiligen. Vertragsänderungen werden zuerst im Vertragsabschnitt des Wurzel-`BACKLOG.md` festgehalten.
- **Zuarbeiter (Haiku):** Messläufe, Protokolle, Dokumentationskonsistenz, mechanische Umbenennungen ohne Semantikänderung.

Eine Entscheidung ist nur gültig, wenn der Befund am Code belegt ist, der Grund im Entscheidungsregister steht und Code, SPEC, Entscheidung und Backlog im selben Commit geändert werden (`CLAUDE.md`, „Entscheidungen“).

### 1. Pflichtlektüre vor jeder Welle

1. `CLAUDE.md` vollständig.
2. Wurzel-`BACKLOG.md`, Abschnitte „Löschkette“ und „Parallel arbeiten“.
3. `docs/SPEC-IMPL-DR1.md`: §1.3, §8 (Ausführungsplan), §9 (Checkliste und Anti-Pattern-Wächter).
4. `docs/SPEC-IMPL-DR2.md`: Einleitung und Abhängigkeitstabelle.
5. `docs/entscheidungen/D-222-loeschkette-vertrag.md`, `D-224-loeschkette-vor-physical-ai.md`, `D-227-loeschfrist-ab-retire-commit.md`.
6. `docs/WORKSPACE_MAP.md`.

Keine Angabe aus den Specs übernehmen, bevor sie am Code geprüft ist (`CLAUDE.md`, Ablauf Nr. 1).

### 2. Ziel und Priorität

Ziel ist Contextra 1.0 als eingebettetes DSGVO-RAG. Das Kernversprechen lautet: sichere, stabile und vollständige Löschung ohne Reste (`D-224`). Die Priorität ist diese Reihenfolge:

1. **Löschkette:** Kriterien L-1 bis L-9 (`SPEC §9.2.1`), Befunde F1 bis F7 im Wurzel-`BACKLOG.md`. Dazu gehört jeder Commit, der Löschung, Schlüssel, Belege, Tombstones, Manifest oder Verifikation berührt.
2. **Dauerhaftigkeit und Nebenläufigkeit** des Speicherkerns (DR1).
3. **Retrieval, Indizes, Edge-Security** (DR2).
4. **Altlasten- und Dead-Code-Abbau**, Dokumentation.

Physical AI und Release 1.1 sind zurückgestellt (`D-224`). Daran wird nicht gearbeitet.

### 3. Welle 0: Messung, Re-Verifikation, Entscheidungen (seriell)

Welle 0 läuft ohne parallele Agenten.

**Schritt 0.1: Baseline global, vor jeder Änderung.**

- `tools/ctx.py checks`, `tools/cc/gate.sh fast`, `tools/cc/gate.sh lint`, `tools/cc/gate.sh arch`.
- Zero-Panic-Gate mit `cargo clippy --workspace --lib --bins --locked -- -F …` (Liste in `CLAUDE.md`).
- Kennzahlen: `tools/ctx.py crate --all`, `tools/ctx.py ringe budget`, `tools/ctx.py unsafe`, `tools/ctx.py panics`, `tools/ctx.py muster toter-code`, `tools/ctx.py kopplung`.
- Ergebnisse im Wellen-Protokoll des Wurzel-`BACKLOG.md` mit Klasse (V, S, U) und Befehl festhalten.

Ohne Baseline startet keine Welle.

**Schritt 0.2: Re-Verifikation gegen HEAD.** Jeder der 42 Commits (DR1-01 bis DR1-22, DR2-01 bis DR2-20) erhält im Backlog einen Status: `erledigt (Commit-Hash)`, `offen` oder `überholt (Begründung)`. Ein Commit gilt als erledigt, wenn sein Prüfbefehl am HEAD grün ist und die Rot-Probe belegt, dass das Gate den Fehler tatsächlich fängt.

**Schritt 0.3: Spec-Stand-Addendum.** Die Specs werden nicht umgeschrieben. Ein Addendum in `SPEC-IMPL-DR1.md` und `SPEC-IMPL-DR2.md` nennt die HEAD-Drift (557a91ed5 gegen ee6071576), die SPEC-Version (DR1 nennt v10.2, `CLAUDE.md` nennt v10.3) und den Entscheidungsstand (Specs bis D-211, Register bis D-227).

**Schritt 0.4: Entscheidung D-228 (Worktrees).** Regel gemäß Abschnitt 7. CLAUDE.md Z. 11 und der Abschnitt „Parallel arbeiten“ im Wurzel-`BACKLOG.md` werden im selben Commit angepasst.

**Schritt 0.5: Wellenplan bestätigen.** Die Zuordnung in Abschnitt 4 wird anhand der Spalte „Vorgänger“ der Specs geprüft. Abweichungen werden im Backlog mit Begründung festgehalten.

Welle 0 ist abgeschlossen, wenn alle Schritte committet sind und die Baseline im Protokoll steht.

### 4. Wellenplan (Vorschlag, in Welle 0 zu bestätigen)

|Welle|Inhalt|Commits|Voraussetzung|
|---|---|---|---|
|1|Löschkette und Schlüsselpfade|DR1-01, DR1-02, DR1-03, DR1-07, DR1-08, DR1-09, DR1-10, DR1-12, DR1-13|Welle 0 grün|
|2|Synchroner Speicherkern und Port-Verträge|DR1-04, DR1-05, DR1-06, DR1-11, DR1-14, DR1-15, DR1-16, DR1-17|Welle 1 grün, DR1-M1 erreicht|
|3|Plattform, Vault und Vorbedingungen für Vektoren|DR1-18, DR1-19, DR2-01, DR2-02|Welle 2 grün|
|4|Vektor, SIMD, Engine-Suche|DR2-03 bis DR2-11|Welle 3 grün, DR1-M2 erreicht|
|5|Text, Ingest, Inferenz, MCP, Fassade, CLI, Storebench|DR2-12 bis DR2-19|Welle 4 grün, DR1-M3 erreicht|
|6|Verifikation und Abnahme|DR1-20, DR1-21, DR1-22, DR2-20|Alle vorherigen Wellen grün|

Meilensteine: DR1-M1 = B-545 und B-203. DR1-M2 = B-152 und B-536. DR1-M3 = B-537 und B-153.

Eine Welle startet erst, wenn alle Vorgänger-Commits grün sind und die genannten Meilensteine erreicht sind. Die Zuordnung der Commits zu Wellen ist ein Vorschlag, den der Orchestrator in Welle 0 gegen die Vorgänger-Spalten prüft.

### 5. Auftragsschema für Subagenten

Jeder Auftrag an einen Implementierer enthält genau diese Felder:

- **Kennung:** Commit-ID aus der Spec (z. B. `DR1-02`) und Backlog-IDs (z. B. `B-548`).
- **Befund:** Der am HEAD gemessene Ist-Zustand mit Datei und Zeile sowie Evidenzklasse.
- **Vorbedingung:** Vorgänger-Commits und Meilensteine.
- **Dateiliste:** Nur diese Dateien dürfen geändert werden.
- **Prüfbefehl:** `STD_GATE(crate)` aus Spec §8, ausgeführt über `tools/cc/iso.sh`. Bei Nebenläufigkeit zusätzlich Loom: `RUSTFLAGS="--cfg contextra_loom" cargo test -p <crate> --locked --release --test loom_gate`.
- **Rot-Probe:** Die Rot-Probe des Commits aus der Spec wird vor dem Commit ausgeführt und dokumentiert (`R-12`).
- **Backlog-Eintrag:** Ergebnis, Commit-Hash, verifizierte Tests und Messwerte, offene Reste, Schnittstellenänderungen. Eintrag im Crate-`BACKLOG.md` und im Wurzel-`BACKLOG.md`.
- **Abbruchkriterium:** Nach zwei fehlgeschlagenen Korrekturversuchen wird gestoppt, der Befund ins Backlog geschrieben und der Orchestrator informiert.

**Commits:** Nachricht auf Deutsch im bestehenden Format `<crate> (<Entscheidung/ID>): <Beschreibung>`, z. B. `erase (D-227, B-761): …`. Mit `git add <Pfad>` nur eigene Dateien stagen und mit `git commit -m … -- <Pfade>` committen. Nie `git add -A` oder `git add -u`. Kein Stash, kein Pull, kein Rebase und kein Push, solange fremde Änderungen im Arbeitsbaum liegen.

### 6. Modellzuteilung und Review-Gate

|Rolle|Modell|Darf|Darf nicht|
|---|---|---|---|
|Orchestrator|Principal (du)|Wellen, Integration, Reviews, SPEC, Entscheidungen|Gates abschwächen, um Fortschritt zu erzeugen|
|Implementierer|Sonnet|Einen Commit-Auftrag in einem Crate mit der genannten Dateiliste|Verträge ändern ohne Eskalation, Tests abschwächen, Gates umgehen|
|Zuarbeiter|Haiku|Messläufe, Protokolle, `docs_consistency`, `generate_workspace_map --check`, mechanische Umbenennung ohne Semantikänderung|`unsafe`, Krypto, Schlüssel, Locks, Durability, Löschlogik, Vertragsänderungen|

**Review-Gate.** Diese Commits brauchen dein Diff-Review vor der Integration:

- Löschkette und Schlüsselpfade: DR1-07, DR1-08, DR1-09, DR1-10, DR1-12, DR1-13 sowie jede Änderung an `erase`, `verify-erased`, Tombstones, Manifest oder Schlüsselmedium.
- Synchroner Kern: DR1-14, DR1-15, DR1-16, DR1-17.
- Jeder Block mit `unsafe`, jede Änderung an Lock-Rangordnung, Waker oder Condvar.

Beim Review prüfst du die zwölf Anti-Pattern-Wächter aus `SPEC-IMPL-DR1.md` §9.2 einzeln ab.

### 7. Worktree-Regel (D-228, wirksam ab Welle 1)

- Jeder Implementierer-Auftrag läuft in einem eigenen Git-Worktree außerhalb des Repositorys, z. B. `../contextra-wt/<Kennung>`, auf Branch `wt/<Kennung>`, ausgehend von `main`.
- Ein Worktree bearbeitet genau ein Crate. Die Regel „ein Agent je Crate“ aus `CLAUDE.md` bleibt gültig.
- Integration erfolgt ausschließlich durch den Orchestrator: Rebase auf den aktuellen `main`, Prüfbefehl erneut auf dem rebasierten Stand, dann Fast-Forward. Kein Merge-Commit ohne grünes Gate.
- `main` muss nach jeder Integration übersetzen und das `STD_GATE` bestehen.
- Zuarbeiter arbeiten nur lesend im Hauptarbeitsbaum, außer bei Doku-Aufträgen.
- Nach der Integration werden Worktree und Branch entfernt (`git worktree remove`, `git branch -d`). Das wird im Backlog vermerkt.
- Speicher: Jeder Worktree hat ein eigenes `target/`. Vor Welle 1 wird der Platzbedarf gemessen. Reicht der Platz nicht, wird ein gemeinsames `CARGO_TARGET_DIR` verwendet. Cargo serialisiert dann über die Build-Sperre. Die Entscheidung wird in D-228 dokumentiert. `ISO_SLOTS` bleibt bei 3.

### 8. Messung: global und granular

Die Reihenfolge lautet: vor der Welle global (Baseline), während der Arbeit granular, am Ende der Welle wieder global.

- **Granular, pro Commit:** `STD_GATE(crate)` mit `fmt`, `clippy -D warnings`, Zero-Panic-`clippy -F`, `test -p <crate>`, `test -p contextra-arch-tests`, `deny check`. Bei Nebenläufigkeit mehrfach und unter Loom. Sanitizer laufen nachts über `.github/workflows/sanitizers-nightly.yml`.
- **Global, am Ende jeder Welle:** `tools/cc/gate.sh ci`, `cargo test --workspace --locked` mit `ISO_ALLEIN=1`, `tools/ctx.py checks`, `tools/ctx.py crate --all`, `tools/ctx.py kopplung`. Die Werte gehen ins Wellen-Protokoll mit Klasse.
- **Benchmarks:** Baselines ändern sich nur mit neuer Messung, niemals um ein rotes Gate grün zu machen (`CLAUDE.md`). Messungen laufen mit `ISO_ALLEIN=1`.
- **Weiterschalten:** Die nächste Welle startet erst, wenn die globale Messung grün ist oder die Abweichung im Protokoll mit einer Entscheidung begründet ist.

### 9. Löschkette, Altlasten und toter Code

**Löschkette.** Eine Löschung gilt als vollständig, wenn D-222 Nr. 1 erfüllt ist: In keiner aktiven Datei im `data_dir` verbleiben Text, Metadaten, Vektoren, Terme, URI oder Dokumentschlüssel der gelöschten Quelle, auch nicht als ungeschützter Hash. Was der Store nicht entfernen kann, steht als Ausnahme im Beleg.

- Jede Änderung an Löschpfad, `erase`, `verify-erased`, Tombstones, Manifest oder Schlüsselmedium muss `tools/checks/erasure_gates.py` und `tools/checks/check_no_global_faults.py` grün halten.
- Die Garantiegrenze (`SPEC §9.2` Nr. 7) darf nicht überschritten werden.
- Erfolg wird nur mit Nachweis gemeldet. Ist und Soll werden getrennt berichtet.
- Offene Löschbefunde: Wurzel-`BACKLOG.md`, F1 bis F7, einschließlich `LegalHold` und `drop_collection` (F7).

**Altlasten, gezielt und mit Spec-Bezug:**

- `use_mmap` und `memmap2` vollständig entfernen (DR1-14). Laut DR1 §1.1 gab es am alten HEAD 28 Fundstellen.
- Formate `CSG2` und `ACT7` entfernen (`CLAUDE.md`, Ist-Ziel-Beschreibung).
- Tokio aus dem Speicherkern entfernen, Ring 0 und 1 bleiben tokio-frei (DR1-17). Heute grob 385 Fundstellen in `contextra-store/src`.
- Fehlerhafte Verweise korrigieren: `D-91` in `crates/contextra-store/BACKLOG.md` (DR1-01). `docs/WORKSPACE_MAP.md` wird nur über den Generator erzeugt.

**Dead Code** wird nur entfernt, wenn alle vier Bedingungen erfüllt sind:

- a) `tools/ctx.py muster toter-code` und `tools/ctx.py muster toter-code-probe` belegen die Unbenutzung.
- b) `cargo check --workspace --locked` ist mit und ohne `--no-default-features` für die betroffenen Crates grün.
- c) Es handelt sich weder um einen Löschpfad noch um einen Beleg, Test-Hook, Fault-Injection-Code (Features `test-hooks`, `fault-injection`) oder einen Plattformpfad (Linux-Probe, Fallback). Diese Gruppen gehören nicht zum Dead Code, auch wenn sie in Standardläufen ungenutzt wirken.
- d) Die Entfernung erfolgt in einem eigenen Commit.

### 10. Backlog- und Dokumentationspflicht

- Nach jedem Commit werden das Crate-`BACKLOG.md` und das Wurzel-`BACKLOG.md` aktualisiert (`CLAUDE.md`, Ablauf Nr. 4). Festzuhalten sind Ergebnis, Commit-Hash, verifizierte Tests und Messwerte, offene Reste und Schnittstellenänderungen.
- Keine neuen Dateien `PLAN.md`, `HANDOFF.md` oder Schatten-Auditdateien anlegen.
- Kennzahlen in README und `docs/CLAIMS.md` nur mit Claim-ID (Gate K12). Jede neue Aussage bekommt eine Zeile mit Evidenzklasse und Ablaufdatum.
- Jede Architekturänderung bekommt eine Datei `docs/entscheidungen/D-<n>-<thema>.md` und einen Eintrag in `docs/ENTSCHEIDUNGEN.md`. Die Kennung wird mit `tools/cc/lookup.sh` geprüft.
- Nach Änderungen an `Cargo.toml` oder `capabilities.toml`: `python3 tools/extract/generate_workspace_map.py` ausführen.
- Nachvollziehbarkeit: Jeder Commit ist im Backlog mit Hash vermerkt. Das Wellen-Protokoll im Wurzel-`BACKLOG.md` dokumentiert jede Welle.
- Ziel: Ein Implementierer kann allein aus den Backlogs Stand, Vorbedingungen und nächste Schritte entnehmen, ohne Rückfrage.

### 11. Berichtsformat

Jeder Bericht trennt strikt: **Verifiziert (V)**, **Statisch geprüft (S)**, **Soll / Ziel** und **Ungeprüft (U)**. Eine Erfolgsmeldung ohne Befehl und Ausgabe als Nachweis ist unzulässig.

### 12. Eskalation und Abbruch

- **Gate rot nach zwei Korrekturversuchen:** Commit verwerfen, Befund ins Backlog, Orchestrator informieren.
- **Befund widerspricht der Spec:** Befund am Code belegen, dann die Spec per Addendum oder Entscheidung korrigieren. Nie stillschweigend abweichen.
- **Test rot:** Ursache beheben. Tests nicht abschwächen und nicht ignorieren.
- **Fehler verschlucken** (`let _ =`, `.ok()`, nur `warn!`) oder **Erfolg vor Dauerhaftigkeit melden:** sofortiger Abbruch des Auftrags.
- **Speicherlimit erreicht:** Lauf über `tools/cc/iso.sh` begrenzen. Das Limit wird nur nach einer Messung erhöht.

### 13. Definition of Done

**Pro Commit:** `STD_GATE` grün, Rot-Probe dokumentiert, beide Backlogs aktualisiert, Commit-Hash eingetragen.

**Pro Welle:** Globale Messung grün, Wellen-Protokoll aktualisiert, Worktrees integriert und entfernt.

**Gesamt (1.0-Kern):** Die Abnahmen aus den Specs sind erfüllt, insbesondere:

- B-539: Dauerhaftigkeits- und Stromausfall-Gate. Die Aussagen C-01, C-04 und C-05 in `docs/CLAIMS.md` werden erst auf V gesetzt, wenn die Messung bei 100.000 Dokumenten vorliegt. Der Korpus im Beleg muss 100.000 Dokumente enthalten, nicht die bisherigen 10.000 Chunks.
- Löschkette L-1 bis L-9 nachgewiesen (`SPEC §9.2.1`).
- E2E-0 bis E2E-3 gegen das Release-Binary ohne Testfeatures (`tests/e2e/README.md`).
- Loom- und Sanitizer-Gates grün.
- Nicht verifizierte Aussagen aus README entfernt oder als U gekennzeichnet.

---

**Start:** Beginne mit Welle 0, Schritt 0.1. Lege das Wellen-Protokoll im Wurzel-`BACKLOG.md` an, bevor du den ersten Auftrag an einen Subagenten vergibst.
