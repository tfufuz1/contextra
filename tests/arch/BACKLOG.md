# Backlog: `contextra-arch-tests`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-arch-tests --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-arch-tests`).
- **Änderungen wirken auf:** allen Crates (Gate).
- **Neue Kennungen:** `B-950` bis `B-999`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-952` | P1 | Rest des `pub fn`-Gates: Nightly-Job `cargo public-api` + `cargo semver-checks` in `.github/workflows/ci.yml` anlegen (Text unten), **Sofort:** `STANDARD_BUDGET` auf 112 senken (`tests/public_api_gate.rs`). Die Rückstufung in `contextra-vector` ist committet; bis dahin sind `rot_probe_pub_fn_in_oeffentlichem_modul` und `rot_probe_pub_use_aus_privatem_modul` rot. | — | `D-208` | Soll |
| `B-950` | P2 | Workspace-weites `-F`-Clippy-Gate um `await_holding_lock`, `await_holding_refcell_ref` und `string_slice` erweitern (`R-1`) sowie ein `RankedMutex`/`LockScope`-Architektur-Gate für alle `Mutex`/`RwLock` im Produktionscode (`R-5`) und CRA-SBOM-Prüfung (`R-7`) einrichten. | — | `D-203`, `D-204`, `D-207` | Soll |
| `B-44e` | P2 | `clippy.toml`: Konstruktoren mit Zufallsseed verbieten und den Lint einmal rot zeigen (Gate A-2 / Release 1.0). | `B-44c`, `B-44d` | `D-185`, `D-207` | Soll |
| `B-951` | P1 | Regeln für `Single-Truth-8R` (Ring 0 und Ring 1, Phase 3 `C5.4`, `D-211`): `0 tokio`/`tokio-util`/`futures`/`ahash`/`rand`/`async fn`/`use_mmap`/`u64::MAX`-Sentinels in Ring 0/1; höchstens 1 `LockScope::enter_root()` je Thread; `exp1-sst-only-probe` nie im Release-Build; alle 16 Test-`unsafe` außerhalb der Inseln entfernt (`WS-7`). Jede Regel einmal rot zeigen (`R-12`). Mit `B-537` das `#[ignore]` der `D-94`-Prüfung entfernen. | `B-537` | `D-94`, `D-207`, `D-211` | Soll |

## Spezifikationen

### `B-950`: `R-1` / `R-5` Architektur-Gates & `-F`-Clippy-Gate

- **Zieldateien:** `tests/lock_rank.rs` (neu), `.github/workflows/ci.yml`.
- **Umsetzung:** Statischer Scan über `crates/*/src/**/*.rs` (außer `#[cfg(test)]`), dass jede `Mutex`/`RwLock`-Instanz über Compile-Time-`RankedMutex<T, const RANK: u16>` + `LockScope` (`D-207 §3.5`) typisiert ist.
- **Clippy ergänzen:** `await_holding_lock`, `await_holding_refcell_ref`, `string_slice`.
- **Begründung.** `await_holding_lock` setzt `SPEC` §4 R-5 („kein `.await` unter synchronem Lock") maschinell durch — bisher ist diese Regel nur schriftlich. `string_slice` schließt die Lücke, die `indexing_slicing` bei `&s[a..b]` auf `String` lässt: Ein Byte-Index mitten in einem UTF-8-Zeichen paniert, und genau das ist bei deutschen Umlauten im Produkttext realistisch.
- **Vorgehen.** Zuerst messen, wie viele Stellen anschlagen, dann beheben, dann das Gate scharf schalten — nicht umgekehrt. `-F` verbietet auch `#[allow]`, ein Einzelfall lässt sich also nicht ausnehmen.
- **Abnahme.** Beide Clippy-Läufe aus `CLAUDE.md` grün; einmal absichtlich rot (`R-12`) mit einem `.await` unter einem `parking_lot`-Guard.

### `B-952`: `pub fn`-Gate, Stand und Rest

**So zählt das Gate** (`src/public_api_ast.rs`, `tests/public_api_gate.rs`, nur `contextra-vector`):

- Modulbaum ab `lib.rs` auf dem `syn`-Syntaxbaum (`x.rs`, `mod.rs`, inline, `#[path]`).
- Gezählt: erreichbare freie `pub fn` (auch per `pub use` aus privaten Modulen, umbenannt, Glob) und inhärente `pub fn` von Typen, die benennbar sind oder über öffentliche Signaturen und Felder erhalten werden. Jede Funktion einmal. Trait-Methoden zählen nicht.
- `cfg(test)` fällt weg. Was ein Feature verlangt (auch `any(test, feature = …)`), ist Opt-in. `doc(hidden)` zählt getrennt.
- Nicht Auflösbares ist ein Fehler: Makros in Item-Position, die `pub` erzeugen können, unbekannte Attribute, `cfg_attr` mit `path`/`cfg`/`hidden`, `impl` in Funktionsrümpfen, fehlende Ziele.
- Fremd-Re-Exporte (auch das Modul `contextra_sys::durable`) stehen fest in `EXTERNAL`; ihre Funktionen werden nicht gezählt.

**Zahl und Schranke** (2026-12-22, gezählt während `DR2-05` die Vektorquellen änderte): Standard 114/114, Opt-in 8/8 (6 `rabitq`, 2 `adaptive-ef`), `doc(hidden)` 4/4 (`flush_segment`/`open_segment`), 11 Fremd-Re-Exporte. Ziel der `SPEC-IMPL-DR2` §6.4: Standard <= 112, nach `B-356` <= 96. Die alte Zeilenzählung sah 120 + 6: sie zählte `BatchContext::new` (nicht erreichbar) mit, übersah `const fn` `HnswHeader::compiled_doc_id_width` und trennte `adaptive-ef` und `doc(hidden)` nicht ab.

**Schranke ändern:** `*_BUDGET` und `EXTERNAL` in `tests/public_api_gate.rs`, ohne Spielraum. Senken jederzeit. Anheben nur, wenn die neue Funktion einen Nutzer außerhalb des Crates hat; Grund im Kommentar an der Konstante und im Commit. Die Namen zeigt `tools/cc/iso.sh cargo test -p contextra-arch-tests --test public_api_gate --locked -- --nocapture vector_haelt`.

**Offen:**

1. `STANDARD_BUDGET` = 112 (gezählt 2026-12-22 nach der Rückstufung von `HnswHeader::compiled_doc_id_width` und `NodeRecord::from_bytes`).
2. Nightly-Job (nicht ausgeführt, Ungeprüft). Es gibt noch keinen Tag `v*`, der SemVer-Schritt warnt dann nur; ab dem ersten Release `exit 1`. Werkzeugversionen passend zum Nightly festschreiben; baut `semver-checks` nicht mit 1.89.0, am Schritt `RUSTUP_TOOLCHAIN=stable` setzen.

```yaml
  nightly-public-api:
    name: Nightly public-api & semver-checks
    if: github.event_name == 'schedule' || github.event_name == 'workflow_dispatch'
    runs-on: ubuntu-latest
    env:
      NIGHTLY_TOOLCHAIN: nightly-2026-12-01   # wie fuzz.yml und sanitizers-nightly.yml
    steps:
      - uses: actions/checkout@v4
        with:
          fetch-depth: 0                      # semver-checks braucht den Basis-Tag
      - name: Install pinned nightly toolchain
        run: rustup toolchain install "$NIGHTLY_TOOLCHAIN" --profile minimal
      - uses: taiki-e/install-action@v2
        with:
          tool: cargo-public-api,cargo-semver-checks
      - name: Öffentliche Oberfläche ausgeben
        run: |
          mkdir -p public-api
          for p in contextra contextra-vector contextra-text contextra-types; do
            cargo "+$NIGHTLY_TOOLCHAIN" public-api -p "$p" --simplified > "public-api/$p.txt"
          done
      - uses: actions/upload-artifact@v4
        with:
          name: public-api
          path: public-api/
      - name: SemVer gegen den letzten Release-Tag
        run: |
          tag=$(git tag --list 'v[0-9]*' --sort=-v:refname | head -n 1)
          if [ -z "$tag" ]; then
            echo "::warning::Kein Release-Tag v*: semver-checks NICHT gelaufen."
            exit 0
          fi
          cargo semver-checks check-release --baseline-rev "$tag" \
            -p contextra -p contextra-vector -p contextra-text -p contextra-types
```

## Wissen für Änderungen

- Ring- und Kantenregeln kommen aus `capabilities.toml`, nicht aus dem Testcode.
- Jedes neue Gate einmal absichtlich rot prüfen (`R-12`).
