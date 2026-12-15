# Backlog: `contextra-types`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-types --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-types`).
- **Änderungen wirken auf:** allen anderen Crates (öffentliche Typen).
- **Neue Kennungen:** `B-100` bis `B-149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-47a` | P3 | `Observation`, `Origin`, `SourceKind`, `Trust`, `ClockKind` anlegen. `Origin` ist Pflicht im Konstruktor, kein `Default`; `mono_ns <= i64::MAX` geprüft. Konstanten für die `_ctx.`-Felder (inkl. `_ctx.record_kind`) hier und nirgends sonst. `MemoryType` ja, `DecayFunction` nein. Compile-Fail-Test. | — | `D-188`, `D-189` | Soll |
| `B-101` | P3 | `DeploymentProfile` (`Standard`, `Edge`, `Regulated`) anlegen. Vertrag: Wurzel, `B-50`. | — | `D-192` | Soll |
| `B-53a` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt die entfernten Features `docid-128` und `auto-extraction-opt-out`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Neue `ContextraError`-Varianten nur am Ende anhängen, `size_of` ≤ 24 Byte.
- `ProvenanceRecord` beschreibt Suchsignale, nicht die Herkunft einer Beobachtung. Für diese heißt der Typ `Origin`.
- `MemoryType` und `DecayFunction` gibt es schon, wiederverwenden.
