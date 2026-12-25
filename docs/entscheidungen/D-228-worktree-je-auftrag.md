# D-228 — Jeder Implementierungsauftrag läuft in einem eigenen Git-Worktree

**Status:** Angenommen 2026-12-24 (Weisung des Besitzers) · **Ersetzt:** das Verbot von Branches und Worktrees in `CLAUDE.md` und `AGENTS.md`

## Befund

Parallel arbeitende Agenten im selben Arbeitsbaum haben sich gegenseitig gestört: Halbfertige Dateien brachen fremde Builds, und der Sammelcommit `66f135b04` nahm die Zwischenstände mehrerer Agenten ohne Kennung mit (Zuordnung in der Wurzel-`BACKLOG.md`).

## Verworfen

- **Weiter im gemeinsamen Arbeitsbaum mit Prüf-Token:** verhindert gleichzeitige Cargo-Läufe, aber nicht die Vermischung von Dateien und Commits.
- **Gemeinsames `CARGO_TARGET_DIR`:** Cargo entscheidet nach Zeitstempeln. Artefakte eines anderen Arbeitsbaums könnten als frisch gelten, und ein grüner Lauf bewiese dann nichts. Außerdem serialisiert die Build-Sperre alle Läufe.

## Festlegung

1. Jeder Implementierer-Auftrag läuft in `../contextra-wt/<kennung>` auf Branch `wt/<kennung>`, ausgehend von `main`. Die Kennung steht in Kleinbuchstaben (`dr1-12`). Werkzeug: `tools/cc/worktree.sh`.
2. Ein Arbeitsbaum bearbeitet genau ein Crate. Die Regel „ein Agent je Crate“ bleibt.
3. Nur der Orchestrator integriert: Rebase auf den aktuellen `main`, Prüfbefehl erneut auf dem rebasierten Stand, dann Fast-Forward (`worktree.sh fertig`). Kein Merge-Commit.
4. `main` übersetzt nach jeder Integration und besteht das Gate der betroffenen Crates.
5. Zuarbeiter arbeiten im Hauptarbeitsbaum nur lesend, außer bei Doku-Aufträgen.
6. Nach der Integration werden Arbeitsbaum und Branch entfernt (`worktree.sh weg`) und das wird im Backlog vermerkt.
7. Jeder Arbeitsbaum hat ein eigenes `target/`. Messung vom 2026-12-24: `target/debug` des ganzen Workspace 17 GB, `release` 1,9 GB, frei 77 GB. Drei Arbeitsbäume passen damit auch im ungünstigsten Fall. `worktree.sh neu` verweigert unter 20 GB freiem Platz.
8. `tools/cc/iso.sh` legt seine Sperren im Hauptarbeitsbaum ab, damit sich alle Arbeitsbäume Plätze und Speicherreserve teilen (`ISO_SLOTS` bleibt 3).

## Grenzen

Bestehende lokale Branches (`wp-*`, `plan/*`, `mvcc/*` und weitere) bleiben unberührt. Nachtrag 2026-12-25 (Besitzer): Nach erledigten Aufgaben darf ohne Rückfrage gepusht werden, auch wenn fremde uncommittete Änderungen im Arbeitsbaum liegen; kein Force-Push.
