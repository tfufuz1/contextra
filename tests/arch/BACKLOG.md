# Backlog: `contextra-arch-tests`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-arch-tests --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-arch-tests`).
- **Änderungen wirken auf:** allen Crates (Gate).
- **Neue Kennungen:** `B-950` bis `B-999`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-950` | P2 | `string_slice` scharf schalten, sobald der Workspace 0 Treffer hat (Stand 2026-12-23: `contextra-ingest` 7: `formats/text/asciidoc.rs:38,111`, `markdown.rs:46`, `rst.rs:135`, `tex.rs:140`, `formats/docx/mod.rs:326,333`; `text`, `store`, `engine`, `vector`, `crypto`, `ports`, `types`, `sys`, `simd`, `infer-http`, Tooling 0; `contextra`, `cli`, `mcp` ungemessen, weil `contextra/src/erase.rs:505` uncommittet nicht übersetzt). Dazu `RankedMutex`/`LockScope`-Gate für alle `Mutex`/`RwLock` (`R-5`) und CRA-SBOM-Prüfung (`R-7`). `await_holding_*` steht seit 2026-12-23 im `-F`-Gate. | — | `D-203`, `D-204`, `D-207` | Verifiziert |
| `B-44e` | P2 | `clippy.toml` verbietet die Seed-Konstruktoren bis auf zwei, weil fremde Treffer das Gate rot machten: `ahash::AHashMap::new` (`contextra-store/src/txn/buffer.rs:224,225,238`; entfällt mit `B-537` oder auf `DetMap` umstellen) und `std::collections::hash_map::RandomState::new` (`contextra-ports/src/rng.rs:77,81`, `from_entropy`: `#[expect]` mit Grund). Danach beide ergänzen. Nicht fassbar für Clippy: `AHashMap::default()`/`AHashSet::default()` (Trait-Methode; heute nur im Store-Test). | `B-537` oder Store | `D-185`, `D-207` | Verifiziert |
| `B-951` | P1 | Regeln für `Single-Truth-8R` (Ring 0 und Ring 1, Phase 3 `C5.4`, `D-211`): `0 tokio`/`tokio-util`/`futures`/`ahash`/`rand`/`async fn`/`use_mmap`/`u64::MAX`-Sentinels in Ring 0/1; höchstens 1 `LockScope::enter_root()` je Thread; `exp1-sst-only-probe` nie im Release-Build; alle 16 Test-`unsafe` außerhalb der Inseln entfernt (`WS-7`). Jede Regel einmal rot zeigen (`R-12`). Mit `B-537` das `#[ignore]` der `D-94`-Prüfung entfernen. | `B-537` | `D-94`, `D-207`, `D-211` | Soll |

## Spezifikationen

### `B-950`: `R-1` / `R-5` Architektur-Gates & `-F`-Clippy-Gate

- **Zieldateien:** `tests/lock_rank.rs` (neu), `.github/workflows/ci.yml`.
- **Umsetzung:** Statischer Scan über `crates/*/src/**/*.rs` (außer `#[cfg(test)]`), dass jede `Mutex`/`RwLock`-Instanz über Compile-Time-`RankedMutex<T, const RANK: u16>` + `LockScope` (`D-207 §3.5`) typisiert ist.
- **Clippy ergänzen:** `await_holding_lock`, `await_holding_refcell_ref`, `string_slice`.
- **Begründung.** `await_holding_lock` setzt `SPEC` §4 R-5 („kein `.await` unter synchronem Lock") maschinell durch — bisher ist diese Regel nur schriftlich. `string_slice` schließt die Lücke, die `indexing_slicing` bei `&s[a..b]` auf `String` lässt: Ein Byte-Index mitten in einem UTF-8-Zeichen paniert, und genau das ist bei deutschen Umlauten im Produkttext realistisch.
- **Vorgehen.** Zuerst messen, wie viele Stellen anschlagen, dann beheben, dann das Gate scharf schalten — nicht umgekehrt. `-F` verbietet auch `#[allow]`, ein Einzelfall lässt sich also nicht ausnehmen.
- **Abnahme.** Beide Clippy-Läufe aus `CLAUDE.md` grün; einmal absichtlich rot (`R-12`) mit einem `.await` unter einem `parking_lot`-Guard.

## Wissen für Änderungen

- Ring- und Kantenregeln kommen aus `capabilities.toml`, nicht aus dem Testcode.
- Jedes neue Gate einmal absichtlich rot prüfen (`R-12`).
- `pub fn`-Gate (`B-952`, `src/public_api_ast.rs`, `tests/public_api_gate.rs`, nur `contextra-vector`): zählt erreichbare `pub fn` auf dem `syn`-Baum, Trait-Methoden und `cfg(test)` nicht; nicht Auflösbares ist ein Fehler. Stand 87 Standard, 8 Opt-in, ohne Spielraum; Anheben nur mit Nutzer außerhalb des Crates. Der Nightly-Job `nightly-public-api` in `ci.yml` ist angelegt (nie gelaufen, Ungeprüft).
- `tests/text_kern.rs` (`B-405`): `contextra-text` bleibt ohne `async` und `tokio`.
- `await_holding_lock` und `await_holding_refcell_ref` stehen mit `-F` in `gate.sh lint`, `ci.yml` und `CLAUDE.md`.
