# PLAN — `contextra-cli`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 4/C
> Norm: `docs/SPEC.md` §3.1, §9; `D-48`, `D-50`, `D-65`, `D-73`, `D-74`.

## Auftrag

Ein Binary `contextra` mit den Befehlen `mcp`, `ingest`, `search`, `recall`, `delete`, `eval`, `doctor`, `backup`, `restore`, `reembed`, `ingest-worker`, `gui`. Heute gibt es nur `gui [--data-dir] [--demo]`, ohne Argument-Parser-Abhängigkeit.

## Invarianten

- **CL-1** Optionale Teile hinter Features, alle Default aus: `gui`, `http`, `onnx`, `graph` (`D-73`).
- **CL-2** `ingest` bündelt wie MCP (64 Dokumente / 4 MiB je Commit, `D-74`) und schreibt nur über die Dokument-API.
- **CL-3** `ingest-worker` läuft als eigener Prozess für fremde Formate (PDF/DOCX); sein Absturz beendet die Datenbank nicht.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `F0.4` | `mcp`, `ingest` (Text/Markdown), `search`, `delete`, `doctor`; minimaler PDF/DOCX-Worker (`D-76`) | E2E je Befehl; Kill-Test des Workers |
| `F2.3` | `recall` | T-19 |
| `F2.x` | `eval`, `backup`/`restore` (Checkpoint aus `store`, `D-77`), `reembed` | je Befehl ein Test |
| `G.1` | CI auf drei OS, Bench mit Schwelle (Ausnahme `E-47` endet) | CI grün |
| `V5-CL` | Feature `graph` | Build mit/ohne |
