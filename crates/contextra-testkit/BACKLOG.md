# Backlog: `contextra-testkit`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-testkit --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-testkit`).
- **Änderungen wirken auf:** Tests von `store`, `engine` und anderen (nur `dev-dependencies`).
- **Neue Kennungen:** `B-900` bis `B-949`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-900` | P2 | Erasure-Conformance-Suite (`c1_idempotence` bis `c7_gate_respect`) für neue/wiederhergestellte Layer (`RelationIndex`, `GraphErasure`, `Checkpoints`) sowie Positiv-Kontroll-Test für zweistufiges `verify-erased` bereitstellen. | — | `D-200`, `D-203` | Soll |
| `B-903` | P3 | 3-Backend-Concurrency-Facade (`std` / `contextra_loom` / `contextra_shuttle` mit `compile_error!` gegen Doppelaktivierung, `SHARD_COUNT = 2`, `STRIPES = 4`) für `memtable`, `block_cache`, `actor` und `ViewSlot` sowie Shuttle-PCT-, `Kani ≥ 6` Codec-Proofs, `cargo-mutants ≥ 85 %` und VOPR-DST-Suites ergänzen (Phase 3 / Release 1.1). | `B-901` | `D-208` | Soll |
| `B-906` | P2 | Rest (ehemals fälschlich als `B-107` eingetragen, kollidierte mit `contextra-types/BACKLOG.md`): `FaultVfs` und `CrashVfs` übernehmen den Standard `Vfs::link_count` = `Ok(None)` (nicht feststellbar). Für den Hardlink-Test aus `B-571` eine einstellbare Namenszahl ergänzen (`D-222` Nr. 6). | — | `D-222` | Statisch geprüft |

## Spezifikationen

### `B-900`: `c1`–`c7` Erasure-Conformance & `verify-erased`-Positivkontrolle

- **Umsetzung:** Generischer Conformance-Test-Harness für jede `ErasureLayer` + `LayerScanner`-Implementierung (Idempotenz, Gate-Respekt, Vollständigkeit nach `Purged`, Fehlerausbreitung, Positiv-Kontrolle mit absichtlich zurückgelassenem verschlüsseltem Canary-Datensatz).

### `B-903`: 3-Backend-Concurrency-Fassade (`std` / Loom / Shuttle)

- **Zweck.** Derselbe Nebenläufigkeitscode muss unter drei Ausführungsmodellen laufen, ohne dass die Produktionspfade `#[cfg]`-Zweige tragen: `std` im Betrieb, Loom für erschöpfende Verschränkungen, Shuttle für PCT-Stichproben auf größeren Zustandsräumen.
- **Umsetzung.** Ein Modul, das `Arc`, `AtomicU64`, `Mutex`, `thread` je nach `cfg` auf das passende Backend abbildet. Gegen die Doppelaktivierung steht ein `compile_error!` — zwei gleichzeitig aktive Backends ergäben stillschweigend `std`-Semantik unter einem Loom-Testnamen, also einen Test, der nichts prüft.
- **`SHARD_COUNT = 2` / `STRIPES = 4` unter Loom.** Die Produktionswerte (128-Byte-`CachePadded`-Shards) sprengen den Loom-Zustandsraum. Die verkleinerten Werte müssen **dieselbe** Codebahn nehmen, nicht eine vereinfachte — sonst prüft Loom eine andere Implementierung als die ausgelieferte.
- **Abnahme.** `RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --locked --release --test loom_gate` bleibt grün; ein absichtlich eingebauter fehlender `Release`-Store lässt das Gate **rot** laufen (`R-12`), bevor der Eintrag als erledigt gilt.
- **Nachrangig.** `Kani`-Codec-Proofs und `cargo-mutants ≥ 85 %` hängen an dieser Fassade und werden erst danach bewertet.

## Windows (`B-771`, Stand 2026-12-25)

- `CrashVfs` hielt nur `/` für eine Wurzel. Bei Pfaden aus `tempdir()` (`C:\…`) überlebte unter Windows keine Datei einen Neustart; das erklärt die Datenverluste in den Store- und Engine-Absturztests. Jetzt ist Wurzel, was keinen Elternpfad hat.
- `canary::scan_tree` und `canary::read_file` lesen leere Dateien nicht. Die Sperrdateien einer offenen Datenbank sind leer und unter Windows verbindlich gesperrt. Verzeichnis-Scans in Tests nutzen `read_file`.
- Der Plattenscan der Engine (`collection/purge.rs`), an dem die `erase*`-Tests unter Windows zusätzlich scheitern, ist Teil von `B-769` (Branch `wt/fix-win-scan`).
- Ungeprüft auf Windows: nur `cargo check --target x86_64-pc-windows-gnu`; der Test `windows_wurzel_tests` lief noch nie.

## Wissen für Änderungen

- **Toter Code (`B-905`, erledigt).** `ManualIoBudget` ist unbegrenzt und schreibt nur mit; `set_remaining`, `set_pressure`, `mock_fixture` und die Dev-Abhängigkeit `loom` sind entfernt. `src/contract/` bleibt: `tests/arch` verlangt das Modul, `check` prüft die Port-Signaturen beim Übersetzen (`SyncTextIndex` darin fällt mit `B-154`).
- Darf nie in den Release-Abhängigkeitsbaum gelangen.
- Referenzmodelle bleiben einfach und unabhängig vom Produktionscode, sonst prüfen sie sich selbst.

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-testkit` (`bd9520850`, Worktree `../contextra-wt/prod-testkit`), **nicht in `main`**. Code für B-906 bis B-912 geschrieben (nur rustfmt). FaultVfs/CrashVfs werden strenger: store, engine, crypto mitprüfen.

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-907` | P1 | `fault_vfs.rs`: Handles hängen am Pfad statt am Inhalt; `write_at`/`set_len` nach `remove_file` oder `rename` lassen die gelöschte Datei wieder auftauchen. Ohne Zugriffsmodi und `append`, `open`/`len` gelingen nach `trigger_crash`, `read` meldet `Io` statt `NotFound`, leeres Schreiben verlängert, riesiger Offset alloziert unbegrenzt. | — | `SPEC §4` | Statisch geprüft |
| `B-908` | P2 | `crash_vfs.rs`: `set_readonly` ist wirkungslos; ein gescheiterter Verzeichnis-Sync **nach** dem Ersetzen in `write_atomic` (F-03) ist nicht nachstellbar; `for_each_crash_point` besteht leer bei `max_points = 0` oder ohne mutierende Operation. | — | `R-12` | Statisch geprüft |
| `B-909` | P1 | `in_memory_store.rs`: keine Versionshistorie (`get_at_seq` nach Überschreiben liefert `None`), `scan` mit verdrehten Grenzen löst eine Panik aus, `rollback_to_tx` meldet Erfolg ohne Wirkung, leere Schlüssel angenommen (Store weist sie ab), `put_if_absent` sieht fremde Ansprüche nicht. | — | `SPEC §4` | Statisch geprüft |
| `B-910` | P1 | `conformance`: Die meisten Prüffälle haben keinen Mutanten (`R-12`); Storage-Suite verlangt leere Schlüssel und prüft keine Snapshots, Text-Fall `empty_query` kann am Ergebnis nicht rot werden, VFS-Suite verschluckt den Fehler von `exists` und prüft keine Handles. | — | `R-12` | Statisch geprüft |
| `B-911` | P1 | `erasure_model.rs::assert_matches` prüft die Sichtbarkeit nur für Mandanten mit Restbestand: Zeigt der Suchpfad nach dem Löschen noch Dokumente eines sonst leeren Mandanten, bleibt das unbemerkt. `erasure_mocks.rs::MockLayer::present` deutet einen `exists`-Fehler (Absturz) als „schon gelöscht“. | — | `D-203` | Statisch geprüft |
| `B-912` | P3 | `manual_clock.rs::advance` läuft über, obwohl die Doku Sättigung zusagt; `sim_clock.rs` ändert Zustand mit getrenntem Lesen und Schreiben. | — | `SPEC §4` | Statisch geprüft |
| `B-913` | P3 | `FaultVfs` verlangt kein Elternverzeichnis (`write_atomic`, `open`, `sync_dir`, `list_dir` gelingen ohne). Die Prüfung braucht zuerst angelegte Verzeichnisse in `contextra-store/tests/core/io_seam_temp_names.rs` (gesperrtes Crate). | `store` | — | Statisch geprüft |
| `B-914` | P2 | Fremdbefund für `store`: `tests/core/wal_systematic_crash.rs` konfiguriert ein `FaultVfs`, das `LsmStorage::new` nie erhält; die Fehlerinjektion dort ist wirkungslos. | `store` | `R-12` | Statisch geprüft |
