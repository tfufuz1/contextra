# Backlog: `contextra-arch-tests`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-arch-tests --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-arch-tests`).
- **Änderungen wirken auf:** allen Crates (Gate).
- **Neue Kennungen:** `B-950` bis `B-999`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-952` | P1 | Naives String-Match-`pub fn`-Zähl-Gate durch `cargo-public-api` (Nightly) + `syn`-AST-Prüfung (Stable PR) + `cargo-semver-checks` ersetzen, damit private Module nicht fälschlich gezählt werden und echte SemVer-Brüche erkannt werden. | `B-357` | `D-208` | Soll |
| `B-950` | P2 | Workspace-weites `-F`-Clippy-Gate um `await_holding_lock`, `await_holding_refcell_ref` und `string_slice` erweitern (`R-1`) sowie ein `RankedMutex`/`LockScope`-Architektur-Gate für alle `Mutex`/`RwLock` im Produktionscode (`R-5`) und CRA-SBOM-Prüfung (`R-7`) einrichten. | — | `D-203`, `D-204`, `D-207` | Soll |
| `B-44e` | P2 | `clippy.toml`: Konstruktoren mit Zufallsseed verbieten und den Lint einmal rot zeigen (Gate A-2 / Release 1.0). | `B-44c`, `B-44d` | `D-185`, `D-207` | Soll |
| `B-951` | P1 | Regeln für das Modul des neuen Store-Kerns: kein `tokio`, `ahash`, `rand`, `async fn` oder `u64::MAX`-Sentinel; nur eine Stelle je Thread erzeugt einen `LockScope`; `kern9` nie im Release. Jede Regel einmal rot zeigen. Mit `B-537` auf das ganze Crate ausweiten und das `#[ignore]` der `D-94`-Prüfung entfernen. | `B-539` (Neubau) | `D-94`, `D-207` | Soll |

## Spezifikationen

### `B-950`: `R-1` / `R-5` Architektur-Gates

- **Zieldateien:** `tests/lock_rank.rs` (neu), `.github/workflows/ci.yml`.
- **Umsetzung:** Statischer Scan über `crates/*/src/**/*.rs` (außer `#[cfg(test)]`), dass jede `Mutex`/`RwLock`-Instanz über Compile-Time-`RankedMutex<T, const RANK: u16>` + `LockScope` (`D-207 §3.5`) typisiert ist.

### `B-952`: `pub fn`-Zähl-Gate durch AST-Prüfung ersetzen

- **Warum.** Das heutige String-Match zählt auch `pub fn` in privaten Modulen, in Tests und in Kommentaren — es misst damit nicht die öffentliche Oberfläche, sondern eine Zeichenkette. Deshalb ist „Pub-Budget 150" derzeit eine Richtzahl und kein durchgesetztes Gate; Backlog-Einträge, die sich darauf berufen (`B-102`, `B-103` in `contextra-types`), müssen das so benennen.
- **Umsetzung.** `syn`-AST-Prüfung als Stable-Pfad (zählt nur tatsächlich erreichbare Elemente, inklusive `pub use`-Reexporten), `cargo-public-api` auf Nightly als Gegenprobe, `cargo-semver-checks` für Brüche an der veröffentlichten Oberfläche.
- **Fallstrick.** Die AST-Prüfung muss `#[doc(hidden)]` und `cfg(test)` ausschließen, sonst ersetzt sie eine falsche Zahl durch eine andere. Vor der Übernahme einmal absichtlich rot laufen lassen (`R-12`): ein neu hinzugefügtes `pub fn` muss das Gate reißen.

### `B-950`: `-F`-Clippy-Gate erweitern

- **Ergänzen:** `await_holding_lock`, `await_holding_refcell_ref`, `string_slice`.
- **Begründung.** `await_holding_lock` setzt `SPEC` §4 R-5 („kein `.await` unter synchronem Lock") maschinell durch — bisher ist diese Regel nur schriftlich. `string_slice` schließt die Lücke, die `indexing_slicing` bei `&s[a..b]` auf `String` lässt: Ein Byte-Index mitten in einem UTF-8-Zeichen paniert, und genau das ist bei deutschen Umlauten im Produkttext realistisch.
- **Vorgehen.** Zuerst messen, wie viele Stellen anschlagen, dann beheben, dann das Gate scharf schalten — nicht umgekehrt. `-F` verbietet auch `#[allow]`, ein Einzelfall lässt sich also nicht ausnehmen.
- **Abnahme.** Beide Clippy-Läufe aus `CLAUDE.md` grün; einmal absichtlich rot (`R-12`) mit einem `.await` unter einem `parking_lot`-Guard.

## Wissen für Änderungen

- Ring- und Kantenregeln kommen aus `capabilities.toml`, nicht aus dem Testcode.
- Jedes neue Gate einmal absichtlich rot prüfen (`R-12`).
