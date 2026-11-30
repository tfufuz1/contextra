# AGENTS.md — `contextra-graph`

> Crate-spezifische Regeln. Ergänzt `/AGENTS.md` und `/CLAUDE.md` (Rangfolge `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente). Ersetzt die frühere Fassung. Markierung: **[BEIBEHALTEN]** = aus Vorgängerfassung übernommen, **[GEÄNDERT]** = bewusste Änderung (mit `DEC`), **[NEU]**.
> Die frühere Referenz `docs/contextra-graph-spezifikation.md` existiert nicht; Detailspezifikation = `SPEC.md` (+ `API.md`, `PLAN.md`, `STATUS.md`).

| Merkmal | Wert |
|---|---|
| Pfad / Ring / Klasse / Reife | `crates/contextra-graph` / Ring 0 / A / stable (`capabilities.toml`) [BEIBEHALTEN] |
| Unsafe | nein (`#![forbid(unsafe_code)]`) [BEIBEHALTEN] |
| Interne Abhängigkeiten (Obergrenze) | `contextra-ports`, `contextra-types` (hart, nicht optional — `DEC-01`) [GEÄNDERT] |
| Features | `default=[types-compat, ports-compat, experimental-graph]`, `docid-128`(→types, `DEC-14`), `graph-connectivity-health`, `physio-percolation`(Alias), `edge-reinforcement-learning`, `ppr-forward-push`(no-op), `k-path-diffusion`, `apprh-diffusion`, `test-utils`(SOLL `DEC-13`) |
| Testbefehl | `RUSTUP_TOOLCHAIN=stable cargo test -p contextra-graph --locked` (+ `--all-features`) |

## 1. Lesereihenfolge (kontextschonend) [NEU]
1. `AGENTS.md` (diese Datei) → 2. `STATUS.md` (Board, Locks, Handoffs) → 3. `API.md` (nur falls `pub`/Features/Consumer betroffen) → 4. `SPEC.md` (nur §1 `DEC` des Themas, §4 bei Concurrency, §5 Schnittstellentabelle) → 5. `PLAN.md` (nur dein `WP-xx` §4 + §2 Ownership) → 6. erst dann gezielt `src/` (`grep`/`sed -n`, nie ganze Dateien > 400 Zeilen; große: `cascade.rs`, `session_dag.rs`, `ppr/tests/algo_tests.rs`).
Nie laden: `docs/CONTEXTRA_INTERFACE_SPECIFICATION*.md`, `docs/crate-coupling-report.md` (Root-`CLAUDE.md` §2).

## 2. Harte Regeln
- **Lock-Hierarchie [BEIBEHALTEN + erweitert]:** `SessionBranchTree`: `nodes` → `edges`/`active_head`. `CsrGraph`: L1 `write_state` → L2 `DocEdgeIndex` → (L3 Enforcer nur vor L1) → L4 `cascade_queue` (Tabelle `SPEC.md` §4.1). Abweichung = Deadlock-Risiko = verboten.
- **Keine Guards über `.await` [BEIBEHALTEN]** (`await_holding_lock`, `clippy.toml`-Typliste).
- **Determinismus [GEÄNDERT, `DEC-08`]:** Die alte Regel „BTreeMap/BTreeSet statt HashMap" war am HEAD nicht erfüllt (Hash-Container in 35 Dateien). Neu: Hash-Container nur für Lookup; jede **ausgegebene** Reihenfolge, Persistenz-Iteration und jeder Tie-Break ist total geordnet (`total_cmp` desc, dann `EntityId` asc). Kein globaler Zufall/keine Wall-Clock im Algorithmus; falls nötig als Parameter (die alte „Clock/Rng werden injiziert"-Aussage war unzutreffend, `DEC-02`).
- **Snapshot-Invariante [NEU, `DEC-03`]:** Der veröffentlichte Snapshot enthält nur committeten Zustand; Veröffentlichung nur in `commit`/`compact`/Tombstone/Purge, nie implizit im `Drop`.
- **Commit-Vertrag [NEU, `DEC-04/05/06`]:** `commit` nach Storage-Commit, idempotent; `remove_entity` committet nie implizit; `rollback` räumt Staging **und** Provenienz.
- **Persistenzformate [BEIBEHALTEN, Root-Regel 3]:** `__graph:*`-Schlüssel (`API.md` §4), `PersistedEdgePayload`-bincode, Hyperedge-Payload ändern sich nur mit Migrationstest + Fixture. `key_prefix` mit leerem Default ist byte-identisch.
- **Schreibpfade brauchen Crash-/Fault-Injection-Tests [BEIBEHALTEN, Root-Regel 4]:** `graph_persist`, `cascade`, Hyperedge-Persistenz, `purge_doc`.
- **Löschaussagen nicht erfinden [Root-Regel 8]:** Zähler/`bytes_freed` nur aus tatsächlichen Mutationen (`DEC-09`).
- **Produktionscode ohne `unwrap/expect/panic/todo/unreachable` und ohne `[]`-Indexierung** (`DEC-15`); Tests dürfen unwrappen.
- **Features [BEIBEHALTEN]:** Experimentelles hinter Features; Default-Änderungen brauchen Feature-Matrix-Tests (`default`, `--no-default-features`, `--all-features`, `docid-128`). Alias `physio-percolation` nicht erweitern; Feature-Namen nie umbenennen (Breaking).
- **Neue interne Abhängigkeit [Root-Regel 2]:** gleichzeitig `capabilities.toml`, `docs/SPEC.md` §3.1, Anhang A; `cargo tree` auf Zyklen.
- **Jede `src/**/*.rs` muss per `mod` erreichbar sein** (`tests/module_reachability.rs`, WP-01) [NEU].

## 3. Arbeitsprotokoll [NEU]
1. Ein `WP` pro PR (Root-Regel 10); HEAD-Stand im PR nennen. 2. Vor Start: in `STATUS.md` §2 Status `IN_PROGRESS` + Owner-Lock `<Name>@<Datum>` setzen. 3. Nur Dateien aus `PLAN.md` §2 deines WPs ändern; fremde Datei ⇒ Handoff in `STATUS.md` §4 und warten. 4. Abschluss: Gate (`PLAN.md` §4) ausführen, Ergebnis **wahrheitsgemäß** berichten (Root-Regel 9), Status `REVIEW`→`DONE`, Lock entfernen. 5. Cross-Crate-Folgen als `X-xx` in `STATUS.md` §3.

## 4. Synchronisations-Trigger-Matrix [NEU]
| Änderung | Pflicht-Update (im selben PR) |
|---|---|
| `pub`-Item, Re-Export in `lib.rs`, `Cargo.toml` (Features/Deps), Workspace-Importe, Consumer-Aufrufe, Schlüsselformat | `API.md` |
| internes Modul/`pub(crate)`-Signatur, Lock/Atomic/Ordering, Invariante, Layer-/Importgrenze, Persistenz-Ablauf | `SPEC.md` (§2–§5) |
| WP-Abschluss, -Split, Scope-/Ownership-Änderung, neue/behobene Schwachstelle (`V-xx`) | `PLAN.md` **und** `STATUS.md` |
| neue Architekturentscheidung / Widerspruchsauflösung | neue `DEC-xx` in `SPEC.md` §1 (fortlaufend, nie wiederverwenden) + Verweis in `PLAN.md`/`API.md` |
| neue Cross-Crate-Auswirkung | `X-xx` in `STATUS.md` §3 |
| Änderung dieser Regeln | `AGENTS.md` + Hinweis `[GEÄNDERT]`/`[NEU]` |
ID-Register: `DEC-01..15`, `WP-01..10`, `V-01..19`, `X-01..06` (nächste freie Nummer fortschreiben). Ein Fakt lebt an **einer** kanonischen Stelle (Signaturen → `API.md`; Interna/Invarianten/Locks → `SPEC.md`; Aufgaben → `PLAN.md`; Zustand → `STATUS.md`), anderswo nur per ID/Pfad referenziert.

## 5. `STATUS.md`-Kompaktheit [NEU]
Erledigte WPs: Zeile bleibt, Detailnotizen → ein Satz. Handoffs älter als 14 Tage oder erledigt: löschen/verdichten. Format `[YYYY-MM-DD] [Autor/Agent] [WP-xx]: Fakten & Aktion`.

## 6. Definition of Done [NEU]
Kein Task/PR gilt als abgeschlossen, solange nicht **alle** zutreffen: (a) Code umgesetzt; (b) Gate G0 (`PLAN.md` Kopf) grün — bei Schreib-/Persistenzpfaden G1; (c) Tests zum geänderten Verhalten vorhanden (inkl. Crash-/Property-/Loom-Test falls im WP gefordert); (d) Kommentare/Doku im Code synchron; (e) betroffene Markdown-Dateien gemäß §4 aktualisiert; (f) `STATUS.md`-Board aktuell; (g) nicht ausgeführte Prüfungen im PR benannt.

## 7. Verifikation [BEIBEHALTEN + erweitert]
`cargo test -p contextra-graph --locked` · `… --all-features --locked` · `cargo clippy -p contextra-graph --all-targets --all-features -- -D warnings` · `cargo check --workspace --locked` (bei `pub`/Port-Änderung) · `cargo test -p contextra-engine --locked` (Konsument) · `cargo bench -p contextra-graph` (`benches/`; Baselines nur mit Begründung ändern) · PPR-Änderungen gegen Referenzimplementierung (`tests/ppr_reference_validation.rs`).

## 8. Bekannte Befunde [GEÄNDERT]
Die frühere Angabe „Keine am HEAD offen" war unzutreffend. Offene Befunde: `PLAN.md` §1 (`V-01..V-19`), insbesondere P0: V-01..V-04.
