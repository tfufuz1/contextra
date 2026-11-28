---
title: "Arbeitsanweisungen für Agenten"
kind: reference
status: normativ-Prozess
source: MSA v2.0 §10
---

### 10.1 Arbeitsregeln (aus `AGENTS.md`/`CLAUDE.md`, verbindlich)

1. Kontext sparen: gezielt mit `rg`/`grep`/`sed -n` suchen, Dateien nicht vollständig laden, wenn ein Symbol genügt.
2. Immer nur das aktuelle WP bearbeiten und vollständig abschließen, bevor das nächste beginnt. Arbeitsschritte und Kontingent sparen.
3. Toolchain Rust **1.89.0** (`rust-toolchain.toml`), Installation über conda-forge, da `conda.anaconda.org` in der Allowlist steht:

```bash
mkdir -p /tmp/mm && curl -sSfL https://conda.anaconda.org/conda-forge/linux-64/micromamba-2.3.0-0.tar.bz2 | tar -xj -C /tmp/mm bin/micromamba
MAMBA_ROOT_PREFIX=$HOME/mamba /tmp/mm/bin/micromamba create -y -q -p $HOME/rust189 -c conda-forge rust=1.89
export PATH=$HOME/rust189/bin:$PATH && cargo --version
```

4. Kein Agent ändert diese Spezifikation stillschweigend. Ein Erratum ist ein neuer Eintrag in Anhang A mit Begründung und Beleg (Datei:Zeile).

### 10.2 Ablauf je WP

1. **Vorher.** MSA-Abschnitt des WP lesen, dann die Detailquelle nur an der genannten Stelle. `git rev-parse HEAD`. Baseline `cargo check --workspace --all-targets` muss grün sein.
2. **Währenddessen.** Ein WP je Branch; jeder Commit kompiliert; `cargo clippy -p <crate> --all-targets -- -D warnings` grün. Formatänderungen (Manifest, WAL, Journal, Vector) nur mit Migrationstest und Fixture. Neue interne Kante nur nach §3.2 Regel 3. Bei S1-Befunden den Test **zuerst** schreiben und rot sehen.
3. **Definition of Done.** (1) `cargo build --workspace --locked`, `cargo test --workspace --locked`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo deny check` grün; (2) Feature-Matrix des Crates (§6.5); (3) relevante Gates aus §8, Ratsche nicht gewachsen; (4) Regressionstest je Befund, benannt nach Verhalten, mit `// Invariante: …`; (5) Doku und Anhang A aktualisiert (CRC, Ring, Crate-Liste); (6) Crash-/Loom-Satz des Pakets grün; (7) kein `#[ignore]` ohne Verweis auf Anhang A oder Issue; (8) `capabilities.toml` unverändert, außer das WP ändert §3.1.

### 10.3 Eskalation (keine Rückfragen)

1. Ist die Frage in Anhang A oder C geregelt: danach handeln.
2. Sonst, wenn ein Prüfauftrag existiert: ausführen und nach der festgelegten Folge handeln.
3. Sonst: Befund mit Beleg als Erratum-Entwurf in Anhang A eintragen, das WP auf „blockiert“ setzen, mit dem nächsten unabhängigen WP fortfahren.
