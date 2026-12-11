---
name: rust-rules
description: Harte Code-Regeln von Contextra (Zero-Panic, unsafe-Inseln, Determinismus, Locks, Löschsemantik). Vor jeder Rust-Änderung beachten.
user-invocable: false
---

# Harte Regeln (SPEC §4, per Lint erzwungen)

- Produktionscode: kein `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!`/`unreachable!`, keine Indexierung `x[i]` → `.get(i)` + `ContextraError`. `#[allow]` hilft nicht (`-F`). In `#[cfg(test)]` erlaubt.
- `unsafe` nur in `contextra-sys` und `contextra-simd`, jeder Block mit `// SAFETY:`.
- Zeit nur über `Clock`-Port (kein `Instant::now`/`SystemTime::now`), Zufall über `Rng`, kein `std::env::var` in Kernlogik.
- Kein `std::collections::HashMap`/`HashSet` → `BTreeMap`/`BTreeSet` oder `ahash`.
- Kein `.await` unter synchronem Lock. Store-Lock-Rangordnung R-5.
- Neue `ContextraError`-Varianten nur am Ende anhängen.
- Fehler nie verschlucken (`let _ =`, `.ok()`, nur `warn!`), besonders bei Schreiben/`fsync`. Erfolg erst melden, wenn Daten dauerhaft sind.
- Keine unbegrenzten Puffer/Queues. Keine Stubs, die Erfolg vortäuschen.
- Tests nie abschwächen, ignorieren oder Grenzwerte anheben.
- Ringe: Abhängigkeiten nur nach unten (`capabilities.toml`), Ring 0 ohne `tokio`. Keine neuen Abhängigkeiten.
- Löschen: `delete` = Retire per Tombstone; physisch erst `erase(…, AwaitLevel::Purged)`.
- Keine neuen Aufrufer von `begin_transaction` (D-118).
- Toolchain 1.89.0, Edition 2021, immer `--locked`. Gates nur über `tools/cc/gate.sh`.
