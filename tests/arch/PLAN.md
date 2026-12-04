# PLAN.md — `contextra-arch-tests` (`tests/arch`, Implementierungs- & Gate-Spezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `b792f7f32`
> **Ring / Klasse / Reife:** Tooling / Klasse T (`tests/arch/Cargo.toml`) · **Unsafe-Politik:** `#![forbid(unsafe_code)]` / Workspace-Lint `unsafe_code = deny`
> **Normative Rangfolge (`docs/SPEC.md` §2):**
> 1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2, §4 `R-2`, §8.1, §9 `F0.5`/`F1.1`/`F1.7`/`F3.1`/`F0.2`)
> 2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-27`, `D-28`, `D-32`)
> 3. `capabilities.toml` (verbindliche Ring-Hierarchie 0→1→2→3→4, erlaubte Kanten & Unsafe-Inseln)
> 4. Verifizierter Codebestand in `tests/arch/` am `HEAD b792f7f32`
> 5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):**
>    - `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`B-05`, `G-05`, `M-07`)
>    - `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`G-05`, `P-07`)

---

## §1 Verifizierte Baseline & Quellen-Traceability (`HEAD b792f7f32`)

### 1.1 Verifizierter Ist-Stand (`tests/arch/`)
- **CI-Anbindung (`F0.5`):** `.github/workflows/ci.yml` wurde in Commit `faa991a9d` bereits angelegt; `tests/arch/tests/arch.rs` prüft `ring_regeln_gelten` und `unsafe_nur_in_inseln`.
- **Offener Drift in `tests/arch/src/lib.rs` am `HEAD b792f7f32`:**
  - `src/lib.rs:10` referenziert noch veraltet `docs/REDUCTION_SPEC.md` und `engine` als Ring 2 (normativ laut `docs/SPEC.md` §3.1: `contextra-engine` ist **Ring 3**; `RING_TABLE` in `:45` führt bereits `Ring::Ring3`).
  - `RING_TABLE` (`:27-51`) listet noch die Rückbau-Crates `contextra-durable-fs` (`:35`), `contextra-ingest` (`:44`) und `contextra-db` (`:46`), welche in `F1.1`, `F1.7` und `F3.1` entfallen.
  - `ALLOWLIST` (`:57-59`) enthält noch `("contextra-text", "tokio")` bis zum Abschluss von `F1.2`.
  - Root-Altlasten `tests/layering.rs` & `tests/unsafe_islands.rs` (falls noch im Repo-Root vorhanden) laut `docs/SPEC.md` §3.2 Nr. 5 bereinigen; zudem Abgleich zwischen `tests/arch/src/lib.rs` und `capabilities.toml` sicherstellen (inkl. AST-/Token-freier Erkennung von `unsafe` statt Kommentar-Fehlalarm `store=1` in `G-05`).

### 1.2 Quellen- & Befund-Traceability
| Quelle & ID | Befund / Vorgabe für `tests/arch` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-05` · Audit `G-05` · `SPEC` §3.2 #5, §4 `R-2`, §8.1 | `tests/arch` als CI-Gate gegen `capabilities.toml` schärfen, Alt-Verweise (`REDUCTION_SPEC.md`, Root-`tests/{layering,unsafe_islands}.rs`) bereinigen, Kommentar-/String-Fehlalarme bei `unsafe`-Prüfung vermeiden | `WP-ARCH-01` | `F0.5` |
| Fehlerinventar `B-05`, `M-07` · Audit `P-07` · `SPEC` §3.1, §3.2 `D-27`/`D-28`/`D-32` | Synchronisation von `RING_TABLE` / `capabilities.toml` / `ALLOWLIST` bei Rückbau (`durable-fs` `F1.1`, `text`/`tokio` `F1.2`, `ingest` `F1.7`, `db` `F3.1`) und Aufnahme von `infer-ollama` / `infer-onnx` (`F0.2`) | `WP-ARCH-02` | `F1.1`–`F0.2` |

---

## §2 Architektur & Invarianten

1. **Ring-Regel (`docs/SPEC.md` §3.1, `AGENTS.md` Regel 2):**
   - Abhängigkeiten zeigen strikt abwärts oder gleichrangig (`Ring 4 → 3 → 2 → 1 → 0`), Zyklen sind verboten.
   - Ring 0 (`types`, `ports`, `sync`, `sys`, `simd`, `mvcc`, `crypto`, `vector`, `text`, `graph`, `rank`) bleibt strikt frei von `tokio`.
   - Tooling-Crates (`contextra-testkit`, `contextra-bench`, `contextra-arch-tests`) dürfen niemals von Produktcrates als normale `[dependencies]` referenziert werden.
2. **Unsafe-Insel-Regel (`docs/SPEC.md` §4 `R-2`):**
   - `UNSAFE_ISLANDS = ["contextra-sys", "contextra-simd"]`; alle anderen Workspace-Crates erzwingen `#![forbid(unsafe_code)]`.
3. **Disjunkter Datei-Scope:** `tests/arch/Cargo.toml`, `tests/arch/src/lib.rs`, `tests/arch/tests/arch.rs` (sowie abgestimmte Bereinigung von `capabilities.toml` in den jeweiligen Workspace-PRs).

---

## §3 Arbeitspakete (`WP-ARCH-01` … `WP-ARCH-02`)

### `WP-ARCH-01` — Gate-Härtung & Doku-/Altlastenbereinigung (`TASKS.md`: `F0.5`)
- **Scope:** `tests/arch/src/lib.rs`, `tests/arch/tests/arch.rs`, ggf. verwaiste Root-`tests/{layering,unsafe_islands}.rs`.
- **Maßnahmen:**
  1. Veralteten Kommentar `docs/REDUCTION_SPEC.md` / „Ring 2“ in `src/lib.rs:10-11` durch `docs/SPEC.md` §3.1 (`MSA v3.2`) und `capabilities.toml` ersetzen.
  2. Prüfen, ob `check_layering` alle `capabilities.toml`-`may_depend_on`-Kanten (nicht nur numerische Ringe) und `check_unsafe` echte `#![forbid(unsafe_code)]`-Header sowie kommentarfreie `unsafe`-Blöcke prüft (`G-05`).
  3. Verifizieren, dass `tests/arch` als fester Schritt in `.github/workflows/ci.yml` und `./scripts/verify.sh` grün läuft.
- **Gate:** `cargo test -p contextra-arch-tests --locked` und `cargo clippy -p contextra-arch-tests --all-targets -- -D warnings`.

### `WP-ARCH-02` — Synchronisation bei Crate-Rückbau & Ring-2-Aufnahme (`TASKS.md`: `F1.1`, `F1.2`, `F1.7`, `F3.1`, `F0.2`)
- **Scope:** `tests/arch/src/lib.rs` (`RING_TABLE`, `ALLOWLIST`), synchron mit `capabilities.toml` im jeweiligen Rückbau-/Integrations-PR.
- **Maßnahmen:**
  - `F1.1`: `contextra-durable-fs` aus `RING_TABLE` & `capabilities.toml` entfernen (`D-27`).
  - `F1.2`: `("contextra-text", "tokio")` aus `ALLOWLIST` (`src/lib.rs:57-59`) nach Abschluss der `text/erasure.rs`-Entschlackung entfernen.
  - `F1.7`: `contextra-ingest` aus `RING_TABLE` & `capabilities.toml` entfernen (`D-32`).
  - `F3.1`: `contextra-db` aus `RING_TABLE` & `capabilities.toml` entfernen (`D-28`).
  - `F0.2`: `contextra-infer-ollama` und `contextra-infer-onnx` (Ring 2/A, `may_depend_on = ["contextra-ports", "contextra-types"]`) in `capabilities.toml` verankern und gegen `RING_TABLE` verifizieren (`B-05`, `D-32`).
- **Gate:** `cargo test -p contextra-arch-tests --locked` nach jedem dieser PRs grün (`0 violations`).

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- Arch-Tests im Lauf grün (Clippy PASS).
- Umfang: ≈487 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testabdeckung

- Gate ergänzen: jedes Crate-Verzeichnis ist Workspace-Member oder begründet ausgenommen (`infer-*`).
