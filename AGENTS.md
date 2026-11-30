# AGENTS.md — Contextra

Repository-weite Anweisungen für alle Coding-Agenten. Claude-spezifische Hinweise stehen in `CLAUDE.md`, crate-spezifische in `crates/<crate>/AGENTS.md` (bzw. `benchmarks/contextra-bench/AGENTS.md`). Die Norm ist `docs/SPEC.md`; bei Widerspruch gilt die Rangfolge aus SPEC §2.

## Auftrag

Contextra ist eine eingebettete Speicher- und Abrufmaschine für RAG-Agenten. Dazu gehören ein WAL/LSM-Store mit Snapshot-Isolation, Vektor-, Text- und Graph-Index, eine Löschkette (Erasure) und ein MCP-Server. Ziele, die jedes Arbeitspaket erfüllen muss, stehen in SPEC §1: kein Datenverlust bei Crash, physische Unauffindbarkeit gelöschter Daten, kein Panic im Produktionspfad, deterministische Testbarkeit.

## Schichten und Crates

Die Ringe folgen `capabilities.toml`. Ring 0 sind Bausteine ohne Abhängigkeiten nach oben, Ring 1 ist das Storage-Bundle, Ring 2 ist reserviert und leer, Ring 3 ist Orchestrierung, Ring 4 sind Fassade und Protokoll. `testkit` und `bench` sind Werkzeuge.

| Crate | Ring | Klasse | Reife | Unsafe | Anweisungen |
| --- | --- | --- | --- | --- | --- |
| `contextra` | 4 | C | stable | – | `crates/contextra/AGENTS.md` |
| `contextra-mcp` | 4 | C | beta | – | `crates/contextra-mcp/AGENTS.md` |
| `contextra-db` | 3 | C | beta | – | `crates/contextra-db/AGENTS.md` |
| `contextra-engine` | 3 | C | beta | – | `crates/contextra-engine/AGENTS.md` |
| `contextra-store` | 1 | B | beta | – | `crates/contextra-store/AGENTS.md` |
| `contextra-checkpoint` | 1 | B | stable | – | `crates/contextra-checkpoint/AGENTS.md` |
| `contextra-mvcc` | 0 | B | stable | – | `crates/contextra-mvcc/AGENTS.md` |
| `contextra-ports` | 0 | B | stable | – | `crates/contextra-ports/AGENTS.md` |
| `contextra-types` | 0 | B | stable | – | `crates/contextra-types/AGENTS.md` |
| `contextra-vector` | 0 | A | beta | – | `crates/contextra-vector/AGENTS.md` |
| `contextra-graph` | 0 | A | stable | – | `crates/contextra-graph/AGENTS.md` |
| `contextra-text` | 0 | A | beta | – | `crates/contextra-text/AGENTS.md` |
| `contextra-rank` | 0 | A | stable | – | `crates/contextra-rank/AGENTS.md` |
| `contextra-crypto` | 0 | A | beta | – | `crates/contextra-crypto/AGENTS.md` |
| `contextra-durable-fs` | 0 | A | beta | – | `crates/contextra-durable-fs/AGENTS.md` |
| `contextra-sync` | 0 | A | beta | – | `crates/contextra-sync/AGENTS.md` |
| `contextra-sys` | 0 | A | stable | Insel | `crates/contextra-sys/AGENTS.md` |
| `contextra-simd` | 0 | A | beta | Insel | `crates/contextra-simd/AGENTS.md` |
| `contextra-testkit` | Tooling | T | stable | – | `crates/contextra-testkit/AGENTS.md` |
| `contextra-bench` | Tooling | T | stable | – | `benchmarks/contextra-bench/AGENTS.md` |

## Verbindliche Regeln für jeden Agenten

1. **Normen ändern sich nur über Errata.** Die Spezifikation wird nicht stillschweigend überschrieben. Ein Erratum ist ein neuer Eintrag in SPEC Anhang A mit Beleg.
2. **Neue interne Abhängigkeit = drei Änderungen im selben PR:** `capabilities.toml`, SPEC §3.1 und Anhang A. Vorher mit `cargo tree` auf Zyklenfreiheit prüfen.
3. **Persistenzformate sind Migrationsfälle.** WAL, SSTable, Manifest, HNSW-Header und Schlüsselformate brauchen Migrationstest, Fixture und Kompatibilitätsnachweis.
4. **Schreibpfade brauchen Crash-Tests.** Jede Änderung an WAL, Flush, Manifest-Commit, Rename oder fsync braucht einen Crash- oder Fault-Injection-Test.
5. **`unsafe` nur in `contextra-sys` und `contextra-simd`**, mit `// SAFETY:` vor jedem Block.
6. **Keine Baseline-Änderung ohne Begründung.** Benchmark-Baselines werden nur mit dokumentierter Verbesserung oder bewusster Änderung angepasst. Recall-Regressionen sind Blocker.
7. **Kein HTTP-Transport im MCP-Server** (ADR-010).
8. **Keine Lösch- oder Datenschutzaussagen erfinden.** Löschversprechen sind nur so weit belegt, wie die Gates sie tragen (SPEC §5.7).
9. **Befunde nennen, nicht verstecken.** Ein PR beschreibt, was ausgeführt wurde und was nicht. Ein fehlschlagender Test wird als solcher gemeldet, nicht umbenannt oder abgeschwächt.
10. **Ein Arbeitspaket pro PR.** Doku-Stand (HEAD) im PR angeben.

## Befehle

Die vollständige Befehlsliste und die Umgebungsbesonderheiten (Toolchain-Pin 1.89 nicht über rustup erfüllbar; Workaround mit `RUSTUP_TOOLCHAIN=stable`) stehen in `CLAUDE.md` §3 und §4. Minimal für jede Änderung:

- `cargo test -p <crate> --locked`
- `cargo clippy -p <crate> --all-targets -- -D warnings`
- `cargo check --workspace --locked`, sobald ein Port, `types` oder ein gemeinsamer Typ betroffen ist.

---

Dieses Projekt wird hauptsächlich von KI und Coding-Agenten entwickelt. Die Coding-Agenten müssen jeweils isoliert und disjunktiv pro Crate oder Komponente fokussiert arbeiten und implementieren. 

Sauberes Systemdesign im Quellcode ist extrem wichtig für eine verständliche und wartbare Architektur und Geschäftslogik. Die ganzen Lebenszyklen müssen sauber durchdacht, die Schnittstellen zwischen Crates ohne lücken und die Geschäftslogik ohne blinde Flecken.
Die Kommentare müssen synchron zum Code gehalten werden und die Codebasis jeweils sauber hinterlassen für die nachfolgenden Sitzungen. Eine Nebenmission ist es immer den Kontext für nachfolgende Sitzungen zu verfeinern um Wiederholungen zu vermeiden.

Jedes Arbeitspaket muss sauber isoliert implementiert werden mit Fokus auf die jeweilige vollständigkeit pro Arbeitsschritt.
Zur Qualitätssicherung muss auch die Testabdeckung sauber mit dem Quellcode gepflegt werden um das System maximal testen und optimieren zu können.

