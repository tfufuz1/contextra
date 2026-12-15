# Contextra – Backlog (`BACKLOG.md`)

*Stand: 2026-12-15 (Pflege-Regel siehe unten) · Einzige priorisierte Arbeitsliste (keine weiteren Plan-, Handoff- oder Inventardateien, `D-179`).*

> **Evidenz-Regel:** Jeder Eintrag trägt seine Evidenzklasse (**Verifiziert**, **Statisch geprüft**, **Soll / Ziel**, **Ungeprüft**). Erledigte Einträge werden entfernt oder knapp in der Git-Historie geführt — kein endloses Anhängen.

> **Pflege-Regel (jeder Agent, sofort nach erledigter Aufgabe):** Die Ergebnisse werden **direkt in dieser Datei** gespeichert und im selben Commit wie die Arbeit mitgeführt — nicht erst im Abschlussbericht und nicht beim Workspace-Agent.
>
> 1. **Vollständig erledigt:** Zeile der ID entfernen. Commit-Nachricht nennt die ID (`… (B-xx)`), die Git-Historie ist der Nachweis.
> 2. **Teilweise erledigt:** Zeile auf den verbleibenden Rest kürzen und den erledigten Teil mit Commit-Hash und Evidenzklasse benennen (z. B. „erledigt: (1), `abc1234`, Verifiziert; offen: (2)“).
> 3. **Neuer Befund / Übergabe an ein anderes Crate:** als neue Zeile mit der nächsten freien `B-xx`-ID, Datei:Zeile, benötigter API und rotem Test in die passende Prioritätsstufe eintragen.
> 4. **Vor jeder Änderung** `git pull --rebase origin main` ausführen, damit parallele Einträge nicht überschrieben werden; bei Konflikt in dieser Datei beide Seiten behalten und doppelte IDs zusammenführen.
> 5. **Nicht prüfbare Aussagen** (Windows/macOS, R1-Host, Nightly-Loom/Miri) als **Ungeprüft** stehen lassen, nie als erledigt melden.
> 6. Kein `Stand:`-Datum von Hand pflegen müssen: wer die Datei ändert, setzt es auf den Tag der Änderung.

> **Hinweis zum Stand (2026-12-15, ungeprüft):** Laut Git-Historie sind für folgende IDs bereits Commits auf `main` gelandet, die Zeilen unten aber noch nicht bereinigt: `B-10` (`7f2bb9459`), `B-11` (`0fb2527ed`, `27c041361`; `contextra-ports` selbst noch gegenprüfen), `B-12` (`e4d335a62`, `e91c60e2d`), `B-13` (`e91c60e2d`), `B-15` (`27c041361`, `801ae813b`), `B-17`/`B-18`/`B-19` (`48779fc18`, `867db300b`), `B-20`/`B-21` (`46836d698`, `STORE_FORMAT 8`), `B-23` (`191febbc2`, `100d92072`), `B-24` (`a5bc658a0`), `B-25` (`866d4251f`, `7518bd712`), `B-26` (`a5bc658a0`, `e91c60e2d`, `0fb2527ed`), `B-32` (`0d61e6ef6`, `fbee1892b`; MCP-Teil erledigt, siehe Zeile). Der jeweils zuständige Agent prüft den Rest am Code und entfernt oder kürzt die Zeile nach Regel 1/2; **Ungeprüft**, bis das geschehen ist.

---

## P0 — Sofort-Blocker

Derzeit keine offenen Punkte.

---

## P1 — Formatneutrale Stabilisierung (`D-173`, `D-175`, `D-178`)

| ID | Bereich | Aufgabe (Statisch geprüft / Soll) | Entscheidung |
| --- | --- | --- | --- |
| `B-11` | `contextra-ports` | Ungenutzte async Traits `VectorIndex` (`src/vector_index.rs`) und `TextIndex` (`src/text_index.rs`) entfernen (0 Produktionsaufrufer). | `D-178` |
| `B-15` | `testkit` | *Teilweise erledigt: Stub-Adapter `TantivyAdapterSketch`/`LanceDbAdapterSketch` entfernt in `801ae813b`, Verifiziert.* Offen: veralteten `cfg(feature = "stage2")`-Kommentar in `contextra-testkit/src/contract/seal.rs` bereinigen. | Anti-Pattern (`CLAUDE.md`) |
| `B-16` | `tests/arch` & `ignore`-Abbau | Alle 13 `#[ignore]`-Tests im Workspace prüfen und Produkt-Blocker abbauen (`v0_red_d94_kein_u64_max_in_seq_pfad`, `pa24_document_anomaly`, `tests/e2e/tests/e2e.rs:66` `e2e_0_pdf_docx`, `e2e_2_degraded_then_backfill`). `contextra-infer-http`: der eine `#[ignore]` (`src/client/tests.rs`, „requires running Ollama instance“) bleibt bewusst manuell (geprüft, Statisch geprüft). | `R-11`, `D-169` |
| `B-17` | `contextra-types` / `store` | **`TY-01` & `TY-02`:** `ErasureState::Failed` fehlt in `gate_active()` (`crates/contextra-types/src/erasure.rs:483-494`) und liefert `false`, sodass Recovery (`crates/contextra-store/src/erasure/mod.rs:465`) für `Failed`-Jobs kein Gate installiert; `tst_types_05_state_transition_matrix` (`crates/contextra-types/tests/erasure_types.rs:401-413`) deckt `Failed::gate_active()` nicht ab. | `D-34`, `D-179` |
| `B-19` | `contextra-types` / `ports` | **`TY-03`, `TY-04`, `TY-05`, `TY-08` & `KeyScope`:** (1) `CollectionName` (`crates/contextra-types/src/ids.rs:394-423`) und `KeyScope` (`crates/contextra-ports/src/erasure.rs:87-90`) leiten `Deserialize` direkt ab und umgehen Validierung/Kanonisierung; (2) `CollectionName::try_new` (`ids.rs:402-423`) erlaubt führendes `_`; (3) `From<ErasureError>` (`erasure.rs:683-715`) mappt `IdempotencyConflict`, `ScopeAmbiguous`, `TenantViolation`, `NotFound`, `InvalidTransition`, `Cancelled` pauschal auf `Internal`; (4) `Entity.attributes` (`types/domain/misc.rs:129`) nutzt `AHashMap` statt `BTreeMap`. | `R-3`, `R-6` |
| `B-23` | `contextra-ports` | **`PP-1`, `PP-3`, `PP-4`:** (1) `impl Vfs for Arc<T>` (`crates/contextra-ports/src/vfs.rs:397-470`) leitet `set_readonly` nicht weiter (fällt auf No-Op `:347-349`); (2) `NoopCommitApplier::freeze_at` (`commit_applier.rs:414-419`) liefert immer `Ok(...)` entgegen Vertrag `:369-371` (Vertragstest fehlt); (3) `EmbeddingError::Unavailable` (`embedding.rs:167, 178`) wird im Blanket-`TextEmbeddingEngine` auf `ContextraError::Internal` gemappt (Klasse geht verloren; `infer-http`-Seite ist erledigt, `100d92072`, siehe `B-36`). | `R-6`, `D-178` |
| `B-24` | `contextra-engine` | **`EX-04` (Rest):** erledigt in `a5bc658a0` (Statisch geprüft + Unit-Tests `views::…` grün, Verifiziert): `CollectionView::freeze` filtert zum Stand `seq` retirte Slots (`vis.visible`), `TextView::purge_dead_now` + `CollectionView::purge_text_now` bereinigen im Löschpfad (`collection/purge.rs::purge_keys`) ohne Schwelle (Normalbetrieb: `PURGE_MIN_DEAD = 64`, nicht 128). **Offen (Ungeprüft):** `tests/erase_residue.rs` und `verify_erased` nach dem Fix noch nicht gelaufen; Rot-Test „erase mit < 64 toten Einträgen hinterlässt keine CSG2-Reste nach Flush“ als Integrationstest ergänzen. Hinweis: Vektorindex-Retire (`VectorState::retire`) wurde nicht auf Reste geprüft. | `D-34`, `D-158` |
| `B-26` | `contextra-engine` / `vector` | **Offene Engine-/Parameter-Reste:** (1) `Engine::open` (`crates/contextra-engine/src/engine.rs:325-397`, `apply/mod.rs:448-449`) baut den Textindex aus Rohtext (`analyze_text`) statt aus `CSG2`-Postings neu; (2) `PS-F07`-Rest: `reembed_bind_fingerprint` (`collection/mod.rs:705-723`, `actor.rs:716-727`) lehnt Modellwechsel mit `ModelMismatch` ab; (3) `DEFAULT_FLAT_THRESHOLD` (`contextra-vector/src/index.rs:22`: `20_000` Vektoren statt Byte-Budget); (4) **erledigt** in `a5bc658a0`: `chars_per_token` Default und Fallback `2.5`; Test `estimate_tokens("abcdef", 0.0) == 3` angepasst (Verifiziert nur teilweise: Lauf der Golden-/Budget-Integrationstests steht aus). Hinweis für (2): `PS-F07` per `tools/cc/lookup.sh PS-F07` lesen, Ziel-Ablauf skizzieren; Entscheidungsbedarf bei `D-`Änderung. (1) wartet auf die P-05-API. | `D-179` |
| `B-27` | `Cargo.toml` / `capabilities.toml` | **Reife-Bereinigung (beide Teile umgesetzt):** `contextra-checkpoint` nicht mehr in `default-members`; `contextra-ports` steht in `capabilities.toml:144` auf `beta`. Offen: nach Abschluss von `B-11` und `B-23` wieder auf `stable` heben. | `D-178`, `D-179` |

| `B-36` | `contextra-engine` / `ports` / `cli` | **Nachholen nach Embedder-Ausfall (`B-09`-Mitdiagnose, aus `infer-http`):** `OllamaEmbedder` meldet vorübergehende Ausfälle (Netz, Timeout, 5xx, offener Breaker) jetzt als `EmbeddingError::Unavailable`, endgültige Fehler als `ComputationFailed`. Engine/Backfill (`P-09`/`P-14`) soll `Unavailable` als „später erneut“ und `ComputationFailed` als endgültig behandeln; kein enger Wiederholungstakt gegen einen offenen Breaker (weist sofort ab; Probe-Request erst nach `circuit_reset_timeout`, Standard 30 s). Das Blanket-`TextEmbeddingEngine` (`contextra-ports/src/embedding.rs:167, 178`) verliert die Klasse (`B-23`(3)). Roter Test fehlt in `engine`; Referenz: `crates/contextra-infer-http/tests/recovery.rs`. **Ungeprüft:** `e2e_2_degraded_then_backfill` gegen die neue Klassifikation. | `B-09`, `D-178` |
---

## P1-R — Robotik und Physical AI (`D-180`, SPEC §8)

Reihenfolge: zuerst Nachweise am vorhandenen Kern (`B-40`…`B-43`), dann neue Verträge. `B-48` setzt `B-45`…`B-47` voraus. Alle Einträge **Soll / Ziel**, Ist-Befunde in der jeweiligen Entscheidung.

| ID | Bereich | Aufgabe | Entscheidung |
| --- | --- | --- | --- |
| `B-40` | `contextra-store` | Nachweis Publikation: Soak mit 100.000 Dokumenten, Öffnen und `doctor`, zehnmal grün; Loom-Modell Merge/Flush/`pending-delete`. | `D-182` |
| `B-41` | `contextra-store` / `contextra` | Zähler `cleanup_failed_total` über `MetricsSink`, Warnung an den drei stillen Stellen in `crates/contextra-store/src/lsm/recovery.rs`, Ausgabe in `doctor`. | `D-182` |
| `B-42` | `contextra-store` (Test) | **Zuerst.** Orakel in `crates/contextra-store/tests/core/crash_prefix_enumeration.rs` erkennt fehlende bestätigte Commits nicht. Frame-Enden erfassen, Rot-Probe, Vollmatrix in die Release-Pipeline. | `D-183` |
| `B-43` | `contextra-engine` / `store` / `bench` | Kaltstart und RSS messen (auch mit WAL-Rest), dann `load_records` streamen, dann Segmente mit WAL-Rest nutzen. Enthält `B-26`(1). | `D-184` |
| `B-44` | `types` / `store` / `graph` / `vector` | `DetMap`/`DetSet`, Stellen umstellen, Lint scharf schalten. | `D-185` |
| `B-45` | `types` / `ports` / `engine` / `contextra` | `SearchBudget`, Timer-Port, `search_within`, `recall_within`, `deadline_hit`, `degraded_signals`. | `D-186` |
| `B-46` | `contextra` | Beobachtungs-Warteschlange mit vier Stufen, Tickets, `flush_observations`, `prepare_shutdown`. | `D-187` |
| `B-47` | `types` / `sys` / `ports` / `engine` | `Observation`, `Origin`, Präfix `_ctx.` reservieren, Uhr ab Boot, Index-Ausnahmen, `RetentionPin`, Löschen nach Quelle. | `D-188`, `D-189` |
| `B-48` | `contextra-ffi` (neu) | C-ABI samt Header-Gate und C-Beispiel. Im selben Commit: `capabilities.toml`, `UNSAFE_ISLANDS`, R-2, `WORKSPACE_MAP`. | `D-190` |
| `B-49` | `contextra-crypto` / `engine` / `contextra` | `KeyProvider`, `CredentialFileProvider`, Passphrasenwechsel an der Fassade. | `D-191` |
| `B-50` | `contextra` / `engine` | `DeploymentProfile`, begrenzter Suchpool, Test auf vollem echtem Dateisystem. | `D-192` |
| `B-51` | `contextra` / `contextra-checkpoint` | `verify-erased` meldet Dateien mit mehreren Hardlinks, Test mit Klon. | `D-193` |

---

## P2 — Gebündelter Formatschnitt `store_format = 8` vor 1.0 (`D-175`)

Erst starten, wenn P0 und die formatneutralen P1-Fixes abgeschlossen sind. Genau **ein** gebündelter Formatbruch vor 1.0 (danach Migrationspflicht):

| ID | Thema | Umfang (Soll / Ziel) | Entscheidung |
| --- | --- | --- | --- |
| `B-22` | Zwei Manifest-Generationen *(optional; `B-20`/`B-21` erledigt in `46836d698`, Verifiziert)* | Erhöhte Crash-Festigkeit unter Windows ohne POSIX-`rename`-Garantie. | `D-175` |

---

## P3 — Produkt-, OEM- und Release-1.0-Fertigstellung (`D-171`, `D-172`, `D-177`, `D-179`)

| ID | Bereich | Aufgabe (Soll / Ziel / Ungeprüft) | Entscheidung |
| --- | --- | --- | --- |
| `B-30` | Lizenz-Umstellung | `Cargo.toml`, `deny.toml` und Lizenzdateien vor Release 1.0 von `MIT OR Apache-2.0` auf Dual-Licensing (**AGPLv3 + kommerzielle OEM-Lizenz**) umstellen. | `D-172` |
| `B-31` | OEM-Schnittstelle | Python-/Node-Bindings nach 1.0 auf der C-ABI (`B-48`) bauen. Vorarbeit erledigt, **Verifiziert**: Snapshot der öffentlichen Fassadenoberfläche in `crates/contextra/tests/api_surface.rs` (13 `Contextra`-Methoden plus `builder`/`open`/`wal_inspect`/`verify_erased`; jede Änderung der `pub fn`-Liste muss dort bewusst nachgezogen werden, Grenze `I-FAS-2` ≤ 20). Signaturen und Fehlerklassen: `crates/contextra/API.md`. | `D-171` |
| `B-32` | CLI & MCP-Vertrag | Erledigt (MCP): `contextra_recall`, `contextra_compact`, `0d61e6ef6`, **Verifiziert**. Erledigt (Fassade `contextra`), **Verifiziert** (`cargo test -p contextra --locked`, beide clippy-Läufe, `--no-default-features`-Build, `check_release_without_fault_code.sh` grün): `Contextra::recall` (Rahmung `D-177` kommt aus dem Engine-Packer; Providerfehler setzen `degraded`), `Contextra::compact`, `Contextra::doctor` (`DoctorReport::healthy()`), freie Funktion `wal_inspect(data_dir)` (rein lesend, ohne Schlüssel; verschlüsselte Segmente erscheinen mit `error`); Kante `contextra → contextra-store` in `capabilities.toml` freigegeben. Erledigt (CLI, Statisch geprüft): `doctor`, `wal inspect`. **Offen (CLI):** `wal repair` wartet auf `B-39`, `reembed` auf `B-26(2)`. Hinweis: Der WAL-Teil von `doctor` kann bei laufendem Schreiber den aktiven Tail kurz als `tail_issue` melden. | `D-171`, `D-177` |
| `B-37` | Engine-Fassade | `contextra_compact` kann nur über `CollectionHandle::compact_if_due` verdichten (Schwelle `compact_retired_ratio`); ein erzwungenes Compact fehlt an der Fassade. Benötigt: pub `compact`-API in `contextra-engine` (`collection/mod.rs:831`). Danach MCP-Parameter `force` ergänzen. | `D-95` |
| `B-38` | Workspace / Test-Infrastruktur | Parallele Agenten blockieren `target/` (`Blocking waiting for file lock`); `cargo test -p contextra-mcp` brach so mehrfach nach 120 s ab, was wie ein Hänger von `idle_does_not_terminate` aussah (B-06, nicht reproduzierbar, 0,3–0,7 s). Benötigt: je Agent eigenes `CARGO_TARGET_DIR` dokumentieren (`tools/README.md`). | `D-179` |
| `B-33` | Plattform-CI & E2E | Windows-CI (`windows-latest`) scharf schalten (`continue-on-error` entfernen), macOS nachziehen; `E2E-0`…`E2E-3` gegen Release-Binary ohne Testfeatures grün. | `D-179`, `R-11` |
| `B-34` | R1-Referenzmessung | *Teilweise erledigt: Harness `r1-measure` in `85f8b4238`, Verifiziert (Ablauf, Tests, Clippy; Probelauf nur 2000 Chunks × 16 d).* **Offen: der Lauf auf R1** (4C/8T, 8–9,6 GiB, ext4): `cargo build --release --locked -p contextra-bench --bin r1-measure && target/release/r1-measure --data-dir <ext4-Pfad> --r1-bestaetigt`. Zielwerte: RSS ≤ 512 MiB (Pflicht ≤ 1 GiB), Kaltstart ≤ 2 s (Pflicht ≤ 5 s), BM25 p50 ≤ 10 ms / p95 ≤ 30 ms, Top-1-Nutzlast < 2 KB, Trefferquote ≥ 0,95. Bis dahin **Ungeprüft auf R1**; keine Zielwerte aus anderen Läufen als erreicht melden. | `D-153`, `D-179` |
| `B-35` | `contextra-checkpoint` | Fail-closed Restore-Pfad mit Löschsperre erst dann produktiv verdrahten, wenn Format 8 stabil ist; bis dahin ruhend halten. | `D-179` |
| `B-39` | `contextra-store` | **Öffentliche WAL-Reparatur-API fehlt:** `repair_wal_dir` (`crates/contextra-store/src/wal/mfw5.rs:1546`) darf nur unter der Verzeichnissperre laufen, `acquire_dir_lock` (`crates/contextra-store/src/lsm/lifetime.rs:47`) ist aber `pub(crate)`. Ohne Sperre kann die Reparatur eine laufende Instanz beschädigen, daher gibt es in der Fassade bewusst kein `wal_repair` (keine Stubs). Benötigt: öffentliche Funktion, die Sperre hält und `WalTailPolicy` entgegennimmt (`AlreadyLocked` bei laufender Instanz), dazu roter Test „Reparatur bei offener Instanz → `AlreadyLocked`“. Danach `Contextra`-seitig `wal_repair` ergänzen (Skizze `crates/contextra/API.md` §5) und `api_surface.rs` nachziehen. Statisch geprüft. | `D-171` |

---

## Hinweise für Implementierer (Bestand, kein Auftrag)

**Benchmarks (`contextra-bench`, Stand `85f8b4238`)** — für alle, die Messwerte erzeugen oder auswerten:

- `r1-measure` (`src/bin/r1_measure.rs`, Logik `src/r1.rs`) misst RSS (Kaltstart/Ende/Spitze `VmHWM`), Kaltstart bis erste Suche, BM25 p50/p95, Top-1-Nutzlast und Trefferquote/Recall@10 auf 60 deutschen Fragen (Komposita, Umlaute). Die Messphase läuft bewusst in einem frischen Kindprozess, sonst verfälscht das Allokator-Erbe der Build-Phase den RSS.
- **Ehrlichkeitsregel im Code:** `Metric::new` setzt den Status nur dann auf „Ziel erreicht/Pflicht …“, wenn `--r1-bestaetigt` gesetzt ist **und** `HostInfo::is_r1()` (8 CPUs, 7,5–9,6 GiB `MemTotal`, ext4 am Datenpfad) zutrifft. Sonst steht überall `Ungeprüft auf R1`. Diese Logik nicht aufweichen; der Test `status_nie_erreicht_ohne_r1` und `tests/r1_measure_smoke.rs` sichern sie (R-12 rot/grün geprüft).
- Grenzen: Page-Cache wird nicht geleert (Kaltstart ist dateicache-warm); Zufallsvektoren statt Embeddings; nur BM25-Anfragen ohne Vektorsignal; der Datenpfad muss auf R1 ein ext4 sein, `/tmp` ist hier `tmpfs` und würde als Nicht-R1 gewertet.
- Clippy-Fallen im Benchmark-Code: `Instant::now` braucht `#[allow(clippy::disallowed_methods)]` mit Begründung „Benchmark misst Wandzeit“ (P28); `.ok()`/`unwrap_or_default()` sind verboten (`D-93`) — `/proc`-Lesefehler werden als `Result` weitergereicht, nie als 0 gemeldet. `#[tokio::main]` meiden (erzeugt `allow(expect_used)`), Runtime explizit bauen.
- Neue Adapter für Drittsysteme (Tantivy, LanceDB) erst zusammen mit der echten Anbindung anlegen; `adapters.rs` enthält absichtlich nur Traits (kein `Ok` ohne Arbeit, `B-15`).
- Benchmark-Baselines (`baseline_*.json`) sind geschützt; Berichte nur nach `target/reports/`.

**MCP-Tools (`contextra-mcp`, Stand `0d61e6ef6`)** — 14 Tools; neue Tools müssen an vier Stellen konsistent sein, sonst schlagen die Zähler-Tests an:

- `sandbox.rs` `TOOL_REGISTRY` (Kategorie `DatabaseRead|Write|Erase`), das handgeschriebene `tools/list` in `server_dispatch.rs`, der Match in `server_tools.rs::call_tool` und die Direktmethoden-Liste in `server_dispatch.rs`. `tools/list` ist **nicht** aus dem Register generiert (doppelte Pflege).
- Zähler/Erwartungslisten: `src/tests.rs` (`tools.len()`, `EXPECTED_TOOLS`), `tests/dispatch_direct_tests.rs`, `tests/tool_registry_classification.rs`.
- `contextra_recall` (`tools_recall.rs`): die `install.key`-Rahmung erzeugt ausschließlich `CollectionHandle::recall`; mcp rahmt nichts selbst. Der Kontext läuft als Feld `text` durch `injection_guard.process_result` (Strict redigiert den **ganzen** Kontext) und trägt `content_provenance = retrieved_untrusted_data`. Fehler enthalten keinen Klartext. `contextra_compact` ist `DatabaseWrite` (nur mit `--allow-write`).
- `idle_does_not_terminate` (`tests.rs`) ist grün und aussagekräftig (120 s pausierte Uhr, danach `ping`, EOF über `shutdown`). Bei scheinbarem Hänger zuerst Cargo-Lock und `/tmp`-Platz prüfen, nicht den Server.
- Lokale Builds bei Konkurrenz: `CARGO_TARGET_DIR=/tmp/<eigen> CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0`. `/tmp` ist ein 4,9-GB-tmpfs; ein Debug-Target mit Debuginfo (4,6 GB) füllt es, ohne Debuginfo reichen ca. 700 MB.

**`RESERVE` und WAL-`ENOSPC` (`D-98`, `D-176`, umgesetzt in `713d3ad6c`)** — Invarianten, die bei Änderungen an `crates/contextra-store/src/lsm/{actor,reserve,flush,recovery}.rs` erhalten bleiben müssen:

- `LsmConfig::erase_reserve_bytes` ist Default `0` (aus). Nur `ContextraBuilder::with_erase_reserve(true)` schaltet 128 MiB ein; die CLI (`commands.rs`, `mcp.rs`) tut das. Neue Einstiegspunkte des Produkt-Binarys müssen es ebenfalls aufrufen. Tests setzen kleine Werte (`wal_reserve.rs`: 4 KiB).
- Der Writer-Aktor sichert den Platz **vor** `admit_request` (`ensure_wal_space`): So gibt es bei ENOSPC nichts zurückzurollen und die Absage `Rejected(ReadOnlyDegraded)` ist wahr. Nicht hinter die Zulassung verschieben.
- `prepare_segment_rotation` behält ein vorgefülltes Segment ohne Header bei. Sonst bliebe ein unbeschriebenes, nicht letztes Segment zurück, das die Recovery als Korruption wertet.
- `RESERVE` wird über `AppendFile` geschrieben (`D-109`: kein `sync_all` außerhalb `contextra-sys`). Flush-/Compaction-ENOSPC und WAL-ENOSPC geben sie frei; `run_space_recovery` legt sie vor dem Aufheben von `ReadOnlyDegraded` neu an.
- Bekannte Grenze: ENOSPC beim Überschreiben bereits belegter Blöcke (Copy-on-Write-Dateisysteme) vergiftet weiter (`Poisoned`, ehrlich dokumentiert).
- **Ungeprüft:** echte volle Platte (Tests simulieren über `CrashVfs` und einen Wrapper), Windows/macOS, `E2E-0`…`E2E-3` mit eingeschalteter Reserve (gehört zu `B-33`).

---

**`contextra-infer-http`: Clock/Rng, Fehlerklassen, Retry (`B-25`, `B-23`(3), `B-09`, `100d92072`)** — Stand und Invarianten für Folgearbeit:

- **Ports statt Eigenbau:** `LocalClock`/`LocalRng`/`LocalSeededRng`/lokales `SystemClock` sind entfernt; der Crate nutzt `contextra_ports::{Clock, Rng, SeededRng, SystemClock}` (re-exportiert in `lib.rs`). `with_ports_rng` heißt `with_rng`. `contextra-ports` ist jetzt **nicht optional**; `ports-compat` zieht nur noch `contextra-types`. Standard-Jitter-Seed ist fest (`DEFAULT_JITTER_SEED`), kein Entropie-Zugriff. **Entscheidungsbedarf:** `capabilities.fragment.toml` nennt als Ziel `may_depend_on = []` (Klasse A autonom, Welle 6); das widerspricht der Ports-Kante aus `B-25`. `capabilities.toml` erlaubt die Kante bereits.
- **Fehlerklassen (eine zentrale `From<OllamaError> for EmbeddingError`, `error.rs`):** `Network`, `Timeout`, `Server`, `CircuitBreakerOpen`, `ModelNotFound`, `InvalidInput` → `Unavailable`; alles andere (`Deserialization`, `EgressViolation`, `Internal`) → `ComputationFailed`. Vorher war es für die vorübergehenden Fälle umgekehrt (toter Port = `ComputationFailed`). Neue `OllamaError`-Varianten müssen dort bewusst eingeordnet werden.
- **Retry:** `max_retries` zählt **Gesamtversuche**; `0` führte vorher zu null Versuchen („retries exhausted with no error captured“), jetzt mindestens ein Versuch (`core.rs`, 3 Stellen). Der Backoff wartet über `tokio::time::sleep` und folgt **nicht** der injizierten Uhr; nur der Circuit-Breaker nutzt `Clock`. Tests mit Breaker-Reset brauchen eine von Hand vorrückende Uhr (`with_clock`, Muster in `tests/recovery.rs`).
- **Wiederkehr:** Breaker öffnet nach `failure_threshold` Fehlern in Folge, bleibt bis `circuit_reset_timeout` fail-closed, lässt dann einen Probe-Request zu; Erfolg schließt ihn. Der Client meldet sich ohne Zutun der Engine wieder (`tests/recovery.rs`, nur Loopback, kein echtes Netz).
- **Ungeprüft:** 20×-Wiederholung der Recovery-Tests; Loom/Nightly; `e2e_2` gegen die neue Klassifikation (`B-36`); Verhalten gegen echtes Ollama (manueller `#[ignore]`-Test).

---

**Quellendatensatz und versiegelte SST-Metadaten (`B-20`, `B-21`, `D-158`, `D-175`, erledigt in `46836d698`, `STORE_FORMAT = 8`)** — Stand und Invarianten für Folgearbeit:

- **Format 7 → 8:** Katalog-Snapshot `ACT6` → `ACT7` (je Quelle Zustand `Active | Retired | Purged`, Generation, Slots); SST-Index und Bloom bei aktiver Verschlüsselung in `CSB1`-Hülle (`BlobClass::SstIndex`/`SstBloom`, Trailer bleibt V5); Text-Codec `format8` (`B-03`). Format-7-Bestände werden mit `UnsupportedStoreVersion` abgelehnt. Jede weitere Formatänderung wäre ein zweiter Bruch (Migrationspflicht).
- **API:** `LsmStorage::source_record` und `mark_source_purged` (`crates/contextra-store/src/lsm/engine.rs`). Der Zustand wird beim WAL-Replay aus `PutManifest`/`KvDelete` neu aufgebaut; `Retired` behält die Slots. **Offen für `B-24`:** `erase` in `contextra-engine` muss `source_record` zur Slot-Suche nutzen und danach `mark_source_purged` aufrufen (noch nicht angebunden).
- **Fail-safe-Grenze:** `Purged` wird erst mit dem nächsten Snapshot dauerhaft; nach einem Absturz davor erscheint die Quelle wieder als `Retired` (erneutes `erase` ist idempotent). Eine WAL-feste Markierung bräuchte ein neues `WalOp` in `contextra-ports` (Haltepunkt).
- **Entscheidungsbedarf:** Der Katalog hält den `doc_key` auch nach `Purged` (ABA-Schutz `D-83`) im verschlüsselten Snapshot. Ob das für `G-DEL` zulässig ist, ist nicht entschieden.
- **Fixtures:** Die SST-Dateischlüssel werden aus dem **Dateinamen** abgeleitet. `sst_mfsx_v5_sealed.sst` muss beim Lesen unter genau diesem Namen liegen. Neue Golden-Fixtures brauchen eine Zeile in `tests/fixtures/golden/CHECKSUMS.blake3` (sortiert nach Name).
- **Ungeprüft:** Messung der Auswirkung auf Bereichs-Pruning/Bloom-Pfad (Index und Bloom werden einmal beim `open` entschlüsselt); Nebenläufigkeitstests 20× wiederholt; Windows.

---

**Git im geteilten Arbeitsbaum (Anweisung des Besitzers, 2026-12-15)** — gilt für alle Implementierer und Agenten:

- Mehrere Agenten arbeiten parallel im **selben** Arbeitsbaum auf `main`; fremde, uncommittete Änderungen sind normal.
- **Kein** `git stash`/`--autostash`, **kein** `git pull --rebase` und **kein** Push, solange fremde uncommittete Dateien im Arbeitsbaum liegen. Ein Stash entzieht den anderen Agenten ihre Dateien mitten im Lauf.
- Nur die **eigenen** Dateien gezielt committen (`git add <Pfad>`, nie `git add -A`/`-u`). Der Commit bleibt lokal; Push und Rebase entscheidet der Besitzer.
- Der Stand wird im Abschlussbericht genannt (Commit-Hash, „nicht gepusht“).
- Offener lokaler Commit zum Zeitpunkt dieser Notiz: `7518bd712` (`ingest`: `DocId` aus `contextra-types`, `B-25`-Anteil ingest).

---

## Nach 1.0 (bewusst zurückgestellt)

- `contextra-graph` als Default-Feature (nur mit gemessenem nDCG@10-Gewinn ≥ +0,02)
- `supersedes`-Dokumentketten (`D-178`)
- Zeitliche Gültigkeit je Chunk (`valid_from`/`valid_to`, `D-179`)
- Vertrauensstufe / Abstention (`E-A1`, `D-179`)
- Dünner, zustandsloser HTTP-/MCP-Wrapper für Pilot-Demos (`D-171`)
- `contextra-gui` (ausgelagert)
