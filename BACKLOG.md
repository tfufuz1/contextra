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
| [`contextra-adapt`](crates/contextra-adapt/BACKLOG.md) | `B-1150`…`B-1199` | niemandem (Features aus) |

## Verträge über mehrere Crates

Teilstücke tragen die Kennung mit Buchstaben und stehen im Backlog des jeweiligen Crates.

| Vorhaben | Reihenfolge | Vertrag | Grundlage |
| --- | --- | --- | --- |
| `B-11` ungenutzte Port-Traits | vector, text → ports | Keine neue Schnittstelle. | `D-178` |
| `B-37` erzwungenes Verdichten | engine → contextra → mcp | `compact_now()` neben `compact_if_due()`, gleicher Rückgabetyp. | `D-95` |
| `B-39` WAL-Reparatur | store → contextra → cli | Gilt für den alten Kern und entfällt mit ihm (der neue hat keine `WalTailPolicy`). Funktion nimmt Verzeichnis, Schlüssel (optional) und `WalTailPolicy`, hält die Verzeichnissperre, liefert `OpenReport`. | `D-171` |
| `B-41` Aufräumfehler und Öffnungsbericht | store, engine → contextra | Neues Feld `cleanup_failed_total: u64` am Ende von `OpenReport`. `Engine::open_report()` gibt ihn als Referenz heraus. Der neue Kern liefert dasselbe Feld. | `D-183`, `D-207` |
| `B-43` Kaltstart | bench (Messung) → store → vector, text → engine | Zuerst M7 (`B-1063`). Index-Dateien sind Cache mit `covered_seq` und `fingerprint`; die Engine spielt ab diesem Stand nach. Der Port `IndexCache` steht in `D-207` Abschnitt 3.2. | `D-184`, `D-207` |
| `B-44` deterministisches Hashing | types → store, vector, graph → arch | `DetMap<K, V>` und `DetSet<T>` mit fest eingebautem Seed, `Default` baut sie leer. | `D-185` |
| `B-45` Frist | types, ports, text, vector → engine → contextra → mcp | `SearchBudget { start_ns, deadline_ns, signal_deadline_ns, cancel }` (`signal_deadline_ns` = 80 %), `DegradedSignal`, `DeadlineTimer::sleep_until_mono_ns`. `text`, `vector` und `relations`/`graph` prüfen kooperativ über `should_stop: &dyn Fn() -> bool` (`DEADLINE_CHECK_STRIDE = 64` [P]). `SearchLimiter` trennt L1- und L2-Permits im `ComputePool`; der Besitzer hält das Permit bis zum echten Ende. | `D-186`, `D-198`, `D-204` |
| `B-46` Beobachtungen & Shutdown | types → engine → contextra | `ObservationHandle<'_>` über `Contextra::observations()`, `BudgetLedger`-Vorabreservierung (8 MiB), P0-Coalescing + `CTX_ERR_P0_OVERFLOW` (`INV-ROB-2`/`INV-ROB-9`), `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>` (Hintergrundstopp zuerst, danach `fdatasync` der letzten Gruppe). | `D-187`, `D-199`, `D-201`, `D-204` |
| `B-47` Beobachtungen | types, ports, sys → engine → contextra | `BootClock::now() -> Option<(boot_id: [u8; 16], mono_ns: u64)>` (`CLOCK_BOOTTIME`) + persistierte `(boot_epoch, last_kernel_boot_uuid)` im Superblock (alter Kern: Manifest). Feldnamen `_ctx.*` und `SourceKind`/`Trust`/`ClockKind` nur in `types`. `TimeIndex::remap` in `rekey_view`. | `D-188`, `D-189`, `D-202` |
| `B-48` C-ABI | contextra → contextra-ffi | `CtxHandle`, `struct_size` an allen Eingabe-Structs, `ctx_str`-Slices, 1:1-Statuscodes + `CTX_ERR_P0_OVERFLOW`/`CTX_ERR_PANIC`, `catch_unwind` (`panic = "unwind"`), `ctx_open`, `ctx_create_collection`, `ctx_try_observe` (ohne `deadline_ms`), `ctx_flush`, `ctx_search`, `ctx_recall`, `ctx_erase_source`, `ctx_emergency_wipe`, `ctx_health`, `ctx_prepare_shutdown`, `ctx_close` (`CTX_ERR_BUSY`). | `D-190`, `D-204` |
| `B-49` Schlüsselquelle & Compliance | crypto, sys → store, engine → contextra | `KeyProvider` (inkl. TPM2 Signed PCR + Offline-Recovery), `SubjectKeyRegistry` (`CryptoShred`), Ed25519-`DeletionProof` v4, Key-Commitment, Epochen-Schlüssel, PII-freies Audit-Log, `RetentionClass`/`LegalHold` (`EraseStage::Restricted`), HPKE-Export, `mlock` in `contextra-sys`. | `D-191`, `D-203`, `D-207` |
| `B-50` Einsatzprofile & ENOSPC | types, sys, store, engine → contextra | `DeploymentProfile` (`Micro`, `Edge`, `Standard`, `Regulated`) in `types`; `BudgetLedger` (`Σ ≤ 0,88 · max_ram_mb`); `INV-ENOSPC-1` (`MAX_FILE_BYTES` ↔ `erase_reserve_bytes`) + CoW-FS-Ablehnung (`statfs`); `O_DIRECT` + S3-FIFO (`D-196`); SQ8-in-RAM + `f32`-Nachbewertung aus dem Log-Record + ARM64-NEON-`u8`. Durchsetzung nur im neuen Kern. | `D-192`, `D-196`, `D-201`, `D-207` |
| `B-54` Speicherkern | bench, storebench → store (Abnahme `B-539`) → Entscheidung nach `D-207` Abschnitt 1.5 → bei Härten: store; bei Neubau: types, ports, sys, crypto → store → vector, text → engine → contextra → arch | Bis zur Entscheidung kein Code für Format 9 und keine neuen Funktionen im heutigen Kern. Bei Neubau stehen Formate, Signaturen und Port-Delta in `D-207` Abschnitt 3 und werden dort zuerst geändert; der neue Kern wächst hinter dem Feature `kern9`, Umschaltung und Entfernen sind getrennte Commits. | `D-207`, `D-208` |
| `B-55` atomare Collection-Anlage | ports → store → engine | `CommitRequest::CreateCollection` trägt `expected_dim: Option<u32>` und `fingerprint_bytes: Option<Vec<u8>>` in einem atomaren `MFW5`-Frame (schließt Crash-Lücke zwischen `CreateCollection` und `BindFingerprint`). | `D-208` |
| `B-56` Erase-Transparenz & Race-Fix | types → store | PII-freies `ErasureIoStage` + `os_errno: Option<i32>` an `ErasureError::Io` (ohne Dateipfade); `erase_segments_cost`/`erase_segments_inner` unter `flush_mutex` gegen `segment_merge` synchronisieren; `LeaseCheck::PendingBackupLease` → `ErasureError::Busy`. | `D-208` |
| `B-57` `EntityId(NonZeroU64)` | types → graph | `EntityId(NonZeroU64)` mit `new(u64) -> Option<Self>` und `get() -> u64` (*Illegal State Unrepresentable*, eliminiert Laufzeit-Panics bei ID 0). | `D-208` |
| `B-58` Cross-ISA-Determinismus | simd → vector | SQ8-Bulk-Scan mit bit-exakter `i32`-Akkumulation + feste, FMA-freie `f64`-Reduktion im Top-`3·k`-Rescoring; identische SHA-256-Rankings über AVX-512, AVX2, NEON und Scalar. | `D-208` |
| `B-53` veraltete `API.md` | je Crate unabhängig | — | `D-119` |

## Arbeit ohne Crate

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-33` | P4 | Tier-2-CI (`D-195`): Windows-CI scharf schalten (`continue-on-error` entfernen), danach macOS. `E2E-0`…`E2E-3` auch dort. Pflicht erst bei erstem Windows-Piloten oder 1.2. | — | `R-11`, `D-195` | Ungeprüft |
| `B-48` | P3 | Neues Crate `contextra-ffi` (C-ABI), Header-Gate, C-Beispiel (`ctx_open`, `ctx_create_collection`, `ctx_try_observe`, `ctx_flush`, `ctx_search`, `ctx_recall`, `ctx_erase_source`, `ctx_prepare_shutdown`, `ctx_close`). Im selben Commit: `Cargo.toml`, `capabilities.toml`, `UNSAFE_ISLANDS` in `tests/arch`, SPEC R-2, Workspace-Karte, eigene `BACKLOG.md` mit Bereich `B-1200`…`B-1249`. | `B-45f`, `B-46`, `B-47e` | `D-190` | Soll |
| `B-30` | P2 | Lizenz vor 1.0 auf AGPLv3 plus kommerzielle OEM-Lizenz sowie Startup-/Pilot-Evaluierungslizenz umstellen (`Cargo.toml`, `deny.toml`, Lizenzdateien). Nur auf ausdrückliche Anweisung des Besitzers. | — | `D-172`, `D-195` | Soll |
| `B-38` | P4 | `tools/cc/gate.sh` über `tools/cc/iso.sh` leiten, sobald der Speicherbedarf der Workspace-Läufe gemessen ist. | — | `D-194` | Soll |

## Freigabe 1.0, 1.1 und 1.2

Es gelten die Kriterien aus SPEC §10 (Gates A, B und C). Für 1.0 darf kein Backlog einen Eintrag mit P0, P1 oder P2 enthalten; für 1.1 zusätzlich keinen Eintrag mit P3.

## Gestufte Erweiterungen nach 1.0 (verbindlich nach SPEC §2.4 und `D-195`)

- **Release 1.1 (Gate B, `D-200`, `D-202`):** Physical-AI-Profil (`B-45`–`B-48`), vertikale `_ctx.relations`/`contextra-graph`-Verschmelzung (Hyperkanten, gewichtetes Forward-Push-PPR, PathRAG, Leiden, `CONTRADICTS`, Edge-Reinforcement), Clean-Room-Habituation, korrigierter `StepFloor` & adaptiver Decay, Konsolidierung Stufe 1 + Transitivity Veto + Art.-17-Kaskade, `ClmScratchpad` + Missionsschleife/DLQ, optionaler Reranker, `DiBuD`, `AdaptiveEf`, Sicherungen erst nach Löschlisten-Sperre bei Wiederherstellung (`E-9`).
- **Release 1.2 (Gate C, `D-204`):** `contextra-adapt` im Schattenmodus (`Velocity-PI`, Homöostat, `JSD-CUSUM` + `Catoni-CUSUM`, `Cholesky-Discounted-LinUCB`, `FC-TS`, `Online-ACI`, `IPS`, `Replicator`), `DiskANN`, `RaBitQ`, Konsolidierung Stufe 2 + `GASP`, `KV-Cache`/`KIVI`, `contextra-py`, optionales Ring-4-`contextra-egress-guard` (nie im Robotik-Build).
- **Dauerhaft ausgelagert / gestrichen (`D-200`, `D-201`):** `contextra-gui` (ausgelagert), Legacy-2PC / `TxBuffer` / SSI, WASM-Merge-Operator, wählbare Storage-Backends (`redb`/`sled`), WAL-Segment-Recycling und `mmap`-Lesepfad (`D-207`).
