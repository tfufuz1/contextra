# Backlog: `contextra-types`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-types --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-types`).
- **Änderungen wirken auf:** allen anderen Crates (öffentliche Typen).
- **Neue Kennungen:** `B-100` bis `B-149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-44a` | P2 | `DetMap` und `DetSet` (fester Seed) als Aliase über `ahash` anlegen. Vertrag: `BACKLOG.md` der Wurzel, `B-44`. `src/provenance.rs` mit umstellen. | — | `D-185` | Soll |
| `B-100` | P2 | Konstante für das reservierte Metadaten-Präfix `_ctx.` anlegen. | — | `D-195` | Soll |
| `B-45a` | P3 | `SearchBudget` anlegen (Ring 0, ohne Uhr): absolute Frist in ns und gemeinsames Abbruchflag. Vertrag: Wurzel, `B-45`. Test: abgelaufen bei `now == deadline`, Abbruch wirkt über Klone. | — | `D-186` | Soll |
| `B-47a` | P3 | `Observation`, `Origin`, `Trust` anlegen. `Origin` ist Pflicht im Konstruktor, kein `Default`. Konstanten für die `_ctx.`-Felder hier und nirgends sonst. `MemoryType` ja, `DecayFunction` nein. Compile-Fail-Test. | — | `D-188`, `D-189` | Soll |
| `B-53a` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt die entfernten Features `docid-128` und `auto-extraction-opt-out`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Neue `ContextraError`-Varianten nur am Ende anhängen, `size_of` ≤ 24 Byte.
- `ProvenanceRecord` beschreibt Suchsignale, nicht die Herkunft einer Beobachtung. Für diese heißt der Typ `Origin`.
- `MemoryType` und `DecayFunction` gibt es schon, wiederverwenden.
