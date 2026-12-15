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
| `B-102` | P1 | Zwei Varianten am Ende von `ContextraError` anhängen: `EmbeddingUnavailable(Box<str>)` (Vorschlag Klasse `Degraded`, vorübergehend, Nachholen sinnvoll) und `EmbeddingFailed(Box<str>)` (Klasse `Internal`, endgültig). `class()` ohne Wildcard ergänzen. `size_of` ≤ 24 per Gate prüfen. Vorbedingung für `B-23` in `contextra-ports`; danach Aufrufer in engine, infer-http und mcp umstellen (`D-178`). | — | `R-6`, `D-178` | Statisch geprüft |
| `B-45a` | P3 | `SearchBudget` (`start_ns`, `deadline_ns` via `saturating_add`, `signal_deadline_ns`, `cancel`) und `DegradedSignal` (`AdmissionQueue`, `Scope`, `Text`, `Vector`, `Embedder`, `Hydration`) in Ring 0 anlegen. Vertrag: Wurzel, `B-45`. Test: abgelaufen bei `now == deadline`, Abbruch wirkt über Klone. | — | `D-186` | Soll |
| `B-47a` | P3 | `Observation`, `Origin`, `SourceKind`, `Trust`, `ClockKind` anlegen. `Origin` ist Pflicht im Konstruktor, kein `Default`; `mono_ns <= i64::MAX` geprüft. Konstanten für die `_ctx.`-Felder (inkl. `_ctx.record_kind`) hier und nirgends sonst. `MemoryType` ja, `DecayFunction` nein. Compile-Fail-Test. | — | `D-188`, `D-189` | Soll |
| `B-101` | P3 | `DeploymentProfile` (`Standard`, `Edge`, `Regulated`) anlegen. Vertrag: Wurzel, `B-50`. | — | `D-192` | Soll |
| `B-53a` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt die entfernten Features `docid-128` und `auto-extraction-opt-out`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Neue `ContextraError`-Varianten nur am Ende anhängen, `size_of` ≤ 24 Byte.
- `ProvenanceRecord` beschreibt Suchsignale, nicht die Herkunft einer Beobachtung. Für diese heißt der Typ `Origin`.
- `MemoryType` und `DecayFunction` gibt es schon, wiederverwenden.
