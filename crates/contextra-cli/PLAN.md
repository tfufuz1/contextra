# PLAN — `contextra-cli`

> Rev. 10 · Stand 2026-12-07 · HEAD `55e121e26` · Ring 4/C
> Norm: `docs/SPEC.md` §3.1, §9; `D-48`, `D-50`, `D-65`, `D-73`, `D-74`, `D-81`, `D-85`.

## Auftrag

Ein Binary `contextra` mit den Befehlen `mcp`, `ingest`, `search`, `recall`, `delete`, `eval`, `doctor`, `backup`, `restore`, `reembed`, `ingest-worker`, `migrate`, `wal inspect|repair`, `gui`. Heute gibt es `gui` und `mcp`, ohne Argument-Parser-Abhängigkeit.

## Invarianten

- **CL-1** Optionale Teile hinter Features: `http` (Default an im Binary), `gui` und `graph` (Default aus, `D-73`, `D-85`; kein `onnx`).
- **CL-2** `ingest` bündelt wie MCP (64 Dokumente / 4 MiB je Commit, `D-74`) und schreibt nur über die Dokument-API.
- **CL-3** `ingest-worker` läuft als eigener Prozess für fremde Formate (PDF/DOCX); sein Absturz beendet die Datenbank nicht.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V3-CL` | `migrate`, `wal inspect\|repair` (`D-81`) | Migrationsfixture, Präfix-Reparaturtest |
| `F0.4` | `mcp`, `ingest` (Text/Markdown), `search`, `delete`, `doctor`; minimaler PDF/DOCX-Worker (`D-76`) | E2E je Befehl; Kill-Test des Workers |
| `F2.3` | `recall` | T-19 |
| `F2.x` | `eval`, `backup`/`restore` (Checkpoint aus `store`, `D-77`), `reembed` | je Befehl ein Test |
| `G.1` | Nach 1.0 (sobald Advisory-freies `eframe` vorliegt, `D-85`): CI drei OS, Bench | CI grün |
| `V5-CL` | Feature `graph` | Build mit/ohne |
