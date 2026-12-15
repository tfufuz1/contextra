# Contextra – Backlog

Offene Arbeit steht genau einmal (`D-194`): in der `BACKLOG.md` des Crates, das geändert wird. Diese Datei enthält nur Regeln, Verträge über mehrere Crates und Arbeit ohne Crate.

Überblick über alles, was jetzt begonnen werden kann: `python3 tools/backlog.py` (ein Crate: `python3 tools/backlog.py contextra-store`).

## Regeln

1. **Auswahl:** höchste Priorität zuerst, nur Einträge ohne offene Einträge unter „Wartet auf“. Eine Kennung, die in keinem Backlog mehr steht, ist erledigt.
2. **Prioritäten:** P0 Datenverlust oder Sicherheitslücke, P1 Fehler und Nachweise am vorhandenen Kern, P2 Pflicht für 1.0, P3 Pflicht für 1.1 (Robotik-Profil, `D-195`), P4 Pflege ohne Termin.
3. **Vor der Arbeit** den Befund am Code prüfen. Ist er schon behoben, Zeile entfernen und enden.
4. **Erledigt:** Zeile im selben Commit entfernen, Commit-Nachricht nennt die Kennung. Teilweise erledigt: Zeile auf den Rest kürzen.
5. **Neuer Befund:** in die Datei des Crates eintragen, in dem die Ursache liegt, mit Datei, rotem Test und Evidenzklasse. Kennung: nächste freie aus dem Bereich dieses Crates.
6. **Evidenz:** **Verifiziert**, **Statisch geprüft**, **Soll** oder **Ungeprüft**. Nicht Prüfbares (Windows, macOS, R1) bleibt **Ungeprüft**.

## Parallel arbeiten

1. Ein Agent bearbeitet genau ein Crate und ändert nur dessen Verzeichnis. Braucht er etwas aus einem anderen Crate, trägt er dort eine Zeile ein und nimmt sich den nächsten Eintrag.
2. Die Verträge unten legen Schnittstellen vorab fest. Wer davon abweichen muss, ändert zuerst den Vertrag hier.
3. Öffentliche Schnittstellen in drei Schritten ändern: Neues ergänzen, Aufrufer umstellen, Altes entfernen. `main` übersetzt nach jedem Commit.
4. Wurzeldateien (`Cargo.toml`, `capabilities.toml`, `clippy.toml`, `docs/`, diese Datei) nur kurz anfassen und sofort committen.
5. Cargo nur über `tools/cc/iso.sh`: Das Werkzeug lässt immer nur einen Lauf zu, weitere warten. Wartet ein Lauf lange, ist das kein Hänger.
6. Committen mit `git commit -m … -- <eigene Pfade>`, neue Dateien vorher mit `git add <Pfad>`. Nie `git add -A` oder `-u`, kein Stash, kein Pull, Rebase oder Push, solange fremde Änderungen im Arbeitsbaum liegen. Der Bericht nennt Commit-Hash und „nicht gepusht“.

## Crates

| Backlog | Neue Kennungen | Änderungen wirken auf |
| --- | --- | --- |
| [`contextra-types`](crates/contextra-types/BACKLOG.md) | `B-100`…`B-149` | allen anderen Crates (öffentliche Typen) |
| [`contextra-ports`](crates/contextra-ports/BACKLOG.md) | `B-150`…`B-199` | `store`, `engine`, `vector`, `text`, `crypto`, `infer-http`, `mcp`, Fassade |
| [`contextra-sys`](crates/contextra-sys/BACKLOG.md) | `B-200`…`B-249` | `store`, `vector` |
| [`contextra-simd`](crates/contextra-simd/BACKLOG.md) | `B-250`…`B-299` | `vector` |
| [`contextra-crypto`](crates/contextra-crypto/BACKLOG.md) | `B-300`…`B-349` | `store`, `engine` |
| [`contextra-vector`](crates/contextra-vector/BACKLOG.md) | `B-350`…`B-399` | `engine` |
| [`contextra-text`](crates/contextra-text/BACKLOG.md) | `B-400`…`B-449` | `engine` |
| [`contextra-graph`](crates/contextra-graph/BACKLOG.md) | `B-450`…`B-499` | niemandem (zurückgestellt, nicht im Produkt) |
| [`contextra-store`](crates/contextra-store/BACKLOG.md) | `B-500`…`B-549` | `engine`, Fassade, `bench` |
| [`contextra-checkpoint`](crates/contextra-checkpoint/BACKLOG.md) | `B-550`…`B-599` | niemandem (ruht) |
| [`contextra-ingest`](crates/contextra-ingest/BACKLOG.md) | `B-600`…`B-649` | Fassade |
| [`contextra-infer-http`](crates/contextra-infer-http/BACKLOG.md) | `B-650`…`B-699` | Fassade |
| [`contextra-engine`](crates/contextra-engine/BACKLOG.md) | `B-700`…`B-749` | Fassade, `bench` |
| [`contextra`](crates/contextra/BACKLOG.md) | `B-750`…`B-799` | `cli`, `mcp`, `storebench`, später `contextra-ffi` |
| [`contextra-mcp`](crates/contextra-mcp/BACKLOG.md) | `B-800`…`B-849` | `cli` |
| [`contextra-cli`](crates/contextra-cli/BACKLOG.md) | `B-850`…`B-899` | Endnutzer, `e2e` |
| [`contextra-testkit`](crates/contextra-testkit/BACKLOG.md) | `B-900`…`B-949` | Tests von `store`, `engine` und anderen (nur `dev-dependencies`) |
| [`contextra-arch-tests`](tests/arch/BACKLOG.md) | `B-950`…`B-999` | allen Crates (Gate) |
| [`contextra-e2e`](tests/e2e/BACKLOG.md) | `B-1000`…`B-1049` | der Release-Freigabe |
| [`contextra-bench`](benchmarks/contextra-bench/BACKLOG.md) | `B-1050`…`B-1099` | niemandem |
| [`storebench`](tools/storebench/BACKLOG.md) | `B-1100`…`B-1149` | niemandem |

## Verträge über mehrere Crates

Teilstücke tragen die Kennung mit Buchstaben und stehen im Backlog des jeweiligen Crates.

| Vorhaben | Reihenfolge | Vertrag | Grundlage |
| --- | --- | --- | --- |
| `B-11` ungenutzte Port-Traits | vector, text → ports | Keine neue Schnittstelle. | `D-178` |
| `B-37` erzwungenes Verdichten | engine → contextra → mcp | `compact_now()` neben `compact_if_due()`, gleicher Rückgabetyp. | `D-95` |
| `B-39` WAL-Reparatur | store → contextra → cli | Funktion nimmt Verzeichnis, Schlüssel (optional) und `WalTailPolicy`, hält die Verzeichnissperre, liefert `OpenReport`. | `D-171` |
| `B-41` Aufräumfehler und Öffnungsbericht | store, engine → contextra | Neues Feld `cleanup_failed_total: u64` am Ende von `OpenReport`. `Engine::open_report()` gibt ihn als Referenz heraus. | `D-182`, `D-183` |
| `B-43` Kaltstart | bench (Messung), store → engine → store → engine | Blockweiser Scan ruft je Block `FnMut(&[(Bytes, Bytes)]) -> Result<()>` auf, Blockgröße 2.048 Paare, ein Lesestand über alle Blöcke. | `D-184` |
| `B-44` deterministisches Hashing | types → store, vector, graph → arch | `DetMap<K, V>` und `DetSet<T>` mit fest eingebautem Seed, `Default` baut sie leer. | `D-185` |
| `B-45` Frist | types, ports, text, vector → engine → contextra → mcp | `SearchBudget { start_ns, deadline_ns, signal_deadline_ns, cancel }` (`signal_deadline_ns` = 80 %), `DegradedSignal`, `DeadlineTimer::sleep_until_mono_ns`. `text` und `vector` bekommen `should_stop: &dyn Fn() -> bool`. `SearchLimiter` trennt L1- und L2-Permits; der Besitzer hält das Permit bis zum echten Ende. | `D-186`, `D-198` |
| `B-46` Beobachtungen & Shutdown | types → engine → contextra | `ObservationHandle<'_>` über `Contextra::observations()`, `BudgetLedger`-Vorabreservierung (8 MiB), `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>`. | `D-187`, `D-199` |
| `B-47` Beobachtungen | types, ports, sys → engine → contextra | `BootClock::now() -> Option<(boot_id: [u8; 16], mono_ns: u64)>`. `None` heißt Prozessuhr (`ClockKind::Process`). Feldnamen `_ctx.*` und `SourceKind`/`Trust`/`ClockKind` nur in `types`. `TimeIndex::remap` in `rekey_view`. | `D-188`, `D-189` |
| `B-48` C-ABI | contextra → contextra-ffi | `CtxHandle`, `CtxOpenOptions`, 1:1-Statuscodes aus `ErrorClass`, `ctx_create_collection`, `ctx_search`, `ctx_recall`, `ctx_try_observe`, `ctx_flush`, `ctx_erase_source`, `ctx_prepare_shutdown`, `ctx_close` (`CTX_ERR_BUSY`). | `D-190` |
| `B-49` Schlüsselquelle | crypto → engine → contextra | `KeyProvider::secret(&self, ctx: &KeyResolveContext<'_>) -> Result<SecretString, ContextraError>` mit `SameDevicePolicy`. | `D-191` |
| `B-50` Einsatzprofile | types, engine, store → contextra | `DeploymentProfile` (`Standard`, `Edge`, `Regulated`) in `types`; Suchthreads als Feld der Engine-Konfiguration (`None` = globaler Pool); `CompactionConfig::max_io_bytes_per_second`. | `D-192` |
| `B-53` veraltete `API.md` | je Crate unabhängig | — | `D-119` |

## Arbeit ohne Crate

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-42` | P1 | Tests `p6_full_*` als Pflichtschritt in die Release-Pipeline aufnehmen (`.github/workflows/`). Sie laufen heute nur nicht blockierend im Schritt „Ignorierte Tests“. | — | `D-183` | Statisch geprüft |
| `B-33` | P4 | Tier-2-CI (`D-195`): Windows-CI scharf schalten (`continue-on-error` entfernen), danach macOS. `E2E-0`…`E2E-3` auch dort. Pflicht erst bei erstem Windows-Piloten oder 1.2. | — | `R-11`, `D-195` | Ungeprüft |
| `B-48` | P3 | Neues Crate `contextra-ffi` (C-ABI), Header-Gate, C-Beispiel (`ctx_open`, `ctx_create_collection`, `ctx_try_observe`, `ctx_flush`, `ctx_search`, `ctx_recall`, `ctx_erase_source`, `ctx_prepare_shutdown`, `ctx_close`). Im selben Commit: `Cargo.toml`, `capabilities.toml`, `UNSAFE_ISLANDS` in `tests/arch`, SPEC R-2, Workspace-Karte, eigene `BACKLOG.md` mit Bereich `B-1150`…`B-1199`. | `B-45f`, `B-46`, `B-47e` | `D-190` | Soll |
| `B-30` | P2 | Lizenz vor 1.0 auf AGPLv3 plus kommerzielle OEM-Lizenz sowie Startup-/Pilot-Evaluierungslizenz umstellen (`Cargo.toml`, `deny.toml`, Lizenzdateien). Nur auf ausdrückliche Anweisung des Besitzers. | — | `D-172`, `D-195` | Soll |
| `B-27` | P2 | `contextra-ports` in `capabilities.toml` von `beta` auf `stable` heben. | `B-11b`, `B-23` | `D-178` | Soll |
| `B-38` | P4 | `tools/cc/gate.sh` über `tools/cc/iso.sh` leiten, sobald der Speicherbedarf der Workspace-Läufe gemessen ist. | — | `D-194` | Soll |

## Freigabe 1.0 und 1.1

Es gelten die Kriterien aus SPEC §7. Zusätzlich darf kein Backlog einen Eintrag mit P0, P1 oder P2 enthalten. Für 1.1 gilt zusätzlich SPEC §8.8 und kein Eintrag mit P3.

## Nach 1.0 (bewusst zurückgestellt)

- `contextra-graph` als Default-Feature (nur mit gemessenem nDCG@10-Gewinn ≥ +0,02)
- `supersedes`-Dokumentketten (`D-178`)
- Zeitliche Gültigkeit je Chunk (`valid_from`/`valid_to`, `D-179`)
- Vertrauensstufe / Abstention (`E-A1`, `D-179`)
- Dünner, zustandsloser HTTP-/MCP-Wrapper für Pilot-Demos (`D-171`)
- `contextra-gui` (ausgelagert)
- Python- und Node-Bindings auf der C-ABI (`D-171`, `B-48`)
