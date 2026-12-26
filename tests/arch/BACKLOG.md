# Backlog: `contextra-arch-tests`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-arch-tests --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-arch-tests`).
- **Änderungen wirken auf:** allen Crates (Gate).
- **Neue Kennungen:** `B-950` bis `B-999`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-950` | P2 | `RankedMutex`/`LockScope`-Gate für alle `Mutex`/`RwLock` im Produktionscode (`R-5`) und CRA-SBOM-Prüfung (`R-7`). Die Lints `await_holding_*` und `string_slice` stehen seit 2026-12-23 workspace-weit im `-F`-Gate. | — | `D-203`, `D-204`, `D-207` | Soll |
| `B-951` | P1 | Regeln für `Single-Truth-8R` (Ring 0 und Ring 1, Phase 3 `C5.4`, `D-211`): `0 tokio`/`tokio-util`/`futures`/`ahash`/`rand`/`async fn`/`use_mmap`/`u64::MAX`-Sentinels in Ring 0/1; höchstens 1 `LockScope::enter_root()` je Thread; `exp1-sst-only-probe` nie im Release-Build; alle 16 Test-`unsafe` außerhalb der Inseln entfernt (`WS-7`). Jede Regel einmal rot zeigen (`R-12`). Mit `B-537` das `#[ignore]` der `D-94`-Prüfung entfernen. | `B-537` | `D-94`, `D-207`, `D-211` | Soll |

## Spezifikationen

### `B-950`: `R-5`-Architektur-Gate

- **Zieldatei:** `tests/lock_rank.rs` (neu).
- **Umsetzung:** Statischer Scan über `crates/*/src/**/*.rs` (außer `#[cfg(test)]`), dass jede `Mutex`/`RwLock`-Instanz über Compile-Time-`RankedMutex<T, const RANK: u16>` + `LockScope` (`D-207 §3.5`) typisiert ist.

## Wissen für Änderungen

- Ring- und Kantenregeln kommen aus `capabilities.toml`, nicht aus dem Testcode.
- Jedes neue Gate einmal absichtlich rot prüfen (`R-12`).
- `pub fn`-Gate (`B-952`, `src/public_api_ast.rs`, `tests/public_api_gate.rs`, nur `contextra-vector`): zählt erreichbare `pub fn` auf dem `syn`-Baum, Trait-Methoden und `cfg(test)` nicht; nicht Auflösbares ist ein Fehler. Stand 87 Standard, 8 Opt-in, ohne Spielraum; Anheben nur mit Nutzer außerhalb des Crates. Der Nightly-Job `nightly-public-api` in `ci.yml` ist angelegt (nie gelaufen, Ungeprüft).
- `tests/text_kern.rs` (`B-405`): `contextra-text` bleibt ohne `async` und `tokio`.
- `await_holding_lock`, `await_holding_refcell_ref` und `string_slice` stehen mit `-F` in `gate.sh lint`, `ci.yml` und `CLAUDE.md`. Hinter Features liegender Code (store `fault-injection`, simd `simd-avx512`) sieht diesen Lauf nicht.

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-e2e` (`75a1267a1`, Worktree `../contextra-wt/prod-e2e`), **nicht in `main`**. Code für tests/e2e und tests/arch geschrieben (nur rustfmt). L-4, L-8, L-9 sind unbelegt.

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-953` | P2 | **Phase 1 (2026-12-26), ungeprüft:** geschärft und je mit Rot-Probe: `forbid(unsafe_code)` nur als Attribut; jedes `unsafe`-Wort außerhalb der Inseln, auch `build.rs`; mehrzeiliges `#[expect]` (`D-93`); `File::sync_*` in Pfadform (`D-109`); Ring 0 ohne `tokio-*`; `check_kein_allow`/`check_kein_async` rot ohne Quellen; jedes Workspace-Member erfasst; `RING_TABLE` ohne tote Einträge; Ratsche `ROHE_SPERREN` (Zahlen per Skript ermittelt, Lauf bestätigt sie). Dazu Ring 0 ohne transitives `tokio` (`check_ring0_transitiv`, per Skript vorab grün). Nächster Schritt: `cargo test -p contextra-arch-tests`, beide Clippy-Läufe, committen. | Prüf-Token | `R-12` | Ungeprüft |
| `B-954` | P2 | **Weitere Lücken:** Gates hinter Features (`fault-injection`, `simd-avx512`) laufen nicht; `production_code` ist zeilenbasiert statt `syn`; 2 mehrzeilige `#[expect]` in Testmodulen ohne `D-93`-Kategorie (`contextra-engine/src/sealed/tests.rs:816`, `contextra-vector/src/segmented_hnsw.rs:477`), die der Scan deshalb ausnimmt. Nächster Schritt: Eigner ergänzen die Kategorie, dann Testcode mitprüfen; Feature-Läufe in der CI. Determinismus (`R-3`) ist keine Lücke: `clippy.toml` sperrt Uhr, Umgebung und `HashMap`. | `contextra-engine`, `contextra-vector`, Koordinator (CI) | `R-3`, `D-93` | Statisch geprüft |
