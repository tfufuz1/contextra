---
name: pruefen
description: Verwenden vor jedem Commit oder Pull Request in Contextra, um die passenden Gates auszuführen.
---

# Prüfen

Befehle stehen in `CLAUDE.md` unter „Befehle“. Reihenfolge, vom schnellsten zum langsamsten:

1. `cargo fmt --all -- --check`
2. Beide `clippy`-Läufe, zunächst mit `-p <crate>`, vor dem PR mit `--workspace`.
3. `cargo test -p <crate> --locked --no-fail-fast`, Ausgabe in eine Datei umleiten und nach `FAILED|panicked|test result` filtern.
4. `cargo test -p contextra-arch-tests --locked`
5. Je nach Änderung: Löschkette → `tools/erasure_gates.py`; Nebenläufigkeit → Loom-Tests; neue Tests mit Zeitverhalten mindestens 20-mal wiederholen.

Rote Tests mit dem Stand von `main` vergleichen, dafür ein zweites `git worktree` nutzen. Im Bericht neue und vorbestehende Fehler getrennt nennen.
