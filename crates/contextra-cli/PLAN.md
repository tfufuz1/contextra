# PLAN.md — `contextra-cli`

Grundgerüst aus `G.0` (`D-65`): nur `gui [--data-dir <PFAD>] [--demo]`, ohne Argument-Parser-Abhängigkeit.
WP `F0.4` (`TASKS.md`) ergänzt `mcp`, `ingest`, `search`, `delete`, `doctor` und die weiteren Kanten aus `docs/SPEC.md` §3.1.
Das Feature `gui` bleibt Default aus.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- Nicht in der Evidenz (Crate neuer als der Lauf).
- Umfang: ≈77 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): nicht belegt (Abhängigkeit zur Engine).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testabdeckung

- `E2E-0`…`E2E-3` sind die Abnahme (`F0.1`, `F0.4`).

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 69,0 % (42 Zeilen, Aussagekraft gering).
