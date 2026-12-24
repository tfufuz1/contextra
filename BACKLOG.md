# Contextra – Backlog

Offene Arbeit steht genau einmal (`D-194`): in der `BACKLOG.md` des Crates, das geändert wird. Diese Datei enthält nur Regeln, Verträge über mehrere Crates und Arbeit ohne Crate.

Überblick über alles, was jetzt begonnen werden kann: `python3 tools/backlog.py` (ein Crate: `python3 tools/backlog.py contextra-store`).

## Regeln

1. **Auswahl:** höchste Priorität zuerst, nur Einträge ohne offene Einträge unter „Wartet auf“. Eine Kennung, die in keinem Backlog mehr steht, ist erledigt.
2. **Prioritäten:** **Zuerst die Löschkette** (Abschnitt unten, `D-224`), vor allen anderen P0- und P1-Arbeiten. Danach P0 Datenverlust oder Sicherheitslücke, P1 Fehler und Nachweise am vorhandenen Kern, P2 Pflicht für 1.0, P3 zurückgestellt ohne Zusage (früher Release 1.1), P4 Pflege ohne Termin.
3. **Vor der Arbeit** den Befund am Code prüfen. Ist er schon behoben, Zeile entfernen und enden.
4. **Erledigt:** Zeile im selben Commit entfernen, Commit-Nachricht nennt die Kennung. Teilweise erledigt: Zeile auf den Rest kürzen.
5. **Neuer Befund:** in die Datei des Crates eintragen, in dem die Ursache liegt, mit Datei, rotem Test und Evidenzklasse. Kennung: nächste freie aus dem Bereich dieses Crates.
6. **Evidenz:** **Verifiziert**, **Statisch geprüft**, **Soll** oder **Ungeprüft**. Nicht Prüfbares (Windows, macOS, R1) bleibt **Ungeprüft**.

## Löschkette (oberste Priorität, `D-224`)

Release-Gate ist `SPEC §10` A-9 mit den Kriterien `L-1` bis `L-9` aus `SPEC §9.2.1`: keine Reste, verschlüsselt und unverschlüsselt, auch nach Absturz, und nie Erfolg ohne Nachweis. Reihenfolge nach dem Audit am Stand `a183a5d01`; die Arbeit selbst steht im Backlog des Crates.

| Befund | Inhalt | Stand | Kriterium |
| --- | --- | --- | --- |
| F1 | **Kritisch:** `Purged` scheitert im verschlüsselten Store. | offen, Store-Agent arbeitet daran | `L-1`, `L-2` |
| F2 | Löschfrist (`INV-DELETE-5`). | Fassade, CLI und MCP geschrieben, **Ungeprüft**; dauerhafter Zeitstempel fehlt (`B-761`, verwandt `B-592`, `B-593`) | `L-4` |
| F3 | Crypto-Shred und `DeletionProof` v4 am Store anschließen. | offen (`B-573`) | `L-7` |
| F4 | Verschlüsselung in CLI und MCP. | geschrieben, **Ungeprüft** | `L-6` |
| F5 | Reste in `segment-loss/`. | erledigt (`65995cb71`) | `L-3` |
| F6 | Plattenprüfung ist nur eine Stichprobe. | offen (`B-760`) | `L-3`, `L-5` |
| F7 | `LegalHold` und `drop_collection`. | offen (`D-222` Nr. 12; `drop_collection` meldet „nicht unterstützt“) | `L-8` |

Zum Abschluss: E2E-Abnahme `B-1003` gegen das Release-Binary (`L-9`).

## Parallel arbeiten

1. Ein Agent bearbeitet genau ein Crate und ändert nur dessen Verzeichnis. Braucht er etwas aus einem anderen Crate, trägt er dort eine Zeile ein und nimmt sich den nächsten Eintrag.
2. Die Verträge unten legen Schnittstellen vorab fest. Wer davon abweichen muss, ändert zuerst den Vertrag hier.
3. Öffentliche Schnittstellen in drei Schritten ändern: Neues ergänzen, Aufrufer umstellen, Altes entfernen. `main` übersetzt nach jedem Commit.
4. Wurzeldateien (`Cargo.toml`, `capabilities.toml`, `clippy.toml`, `docs/`, diese Datei) nur kurz anfassen und sofort committen.
5. Cargo nur über `tools/cc/iso.sh`: Das Werkzeug lässt je nach freiem Speicher bis zu drei Läufe zugleich zu, weitere warten. Wartet ein Lauf lange, ist das kein Hänger.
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
| [`contextra-store`](crates/contextra-store/BACKLOG.md) | `B-500`…`B-599` | `engine`, Fassade, `bench` |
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

Teilstücke tragen die Kennung mit Buchstaben und stehen im Backlog des jeweiligen Crates. Die Verträge zu `B-45` bis `B-48` gehören zum zurückgestellten Profil (`D-224`): Sie bleiben gültig für vorhandenen Code, neue Arbeit daran ist nicht zugesagt.

| Vorhaben | Reihenfolge | Vertrag | Grundlage |
| --- | --- | --- | --- |
| `B-39` WAL-Reparatur | cli (`Single-Truth-8R`) | Gilt für `MFW5`-WAL (`Single-Truth-8R`, `D-211`) und entfällt nur beim bedingten Fallback `O2` (`Format 9S`). | `D-171`, `D-211` |
| `B-43` Kaltstart | bench (Messung) → engine (Spur A `B-43e`) → `store`/`vector`/`text` (`B-536`) | Zuerst M7 (`B-1063`). Flache `IndexCache`-Dateien (`Kind 4`, `covered_seq` + `fingerprint`, `Z-9`: `MandatorySync` vs. `RankingAsync`) laufen in Phase 1/3 (`B-43e`, `B-536`, Clean Open `≤ 50 ms`). | `D-184`, `D-207`, `D-208`, `D-211` |
| `B-44` deterministisches Hashing | vector → arch | `DetMap<K, V>` und `DetSet<T>` mit festem Seed (in `types` erledigt `B-44a`); Umstellung `B-44c/d`, Lint-Gate `B-44e`. | `D-185` |
| `B-45` Frist | vector → engine → contextra → mcp | `SearchBudget { start_ns, deadline_ns, signal_deadline_ns, cancel }` (`signal_deadline_ns` = 80 %), `DegradedSignal`, `DeadlineTimer::sleep_until_mono_ns`. `text`, `vector` und `relations`/`graph` prüfen kooperativ über `should_stop: &dyn Fn() -> bool` (`DEADLINE_CHECK_STRIDE = 64` [P]). `SearchLimiter` trennt L1- und L2-Permits im `ComputePool`; der Besitzer hält das Permit bis zum echten Ende. | `D-186`, `D-198`, `D-204` |
| `B-46` Beobachtungen & Shutdown | engine → contextra | `ObservationHandle<'_>` über `Contextra::observations()`, `BudgetLedger`-Vorabreservierung (8 MiB), `rtrb`-SPSC-Stripes (gepatchte `rtrb`-Version gegen `RUSTSEC-2026-0274` + `const { assert!(!needs_drop::<P0QueueItem>()) }`) + P0-Coalescing + `CTX_ERR_P0_OVERFLOW` (`INV-ROB-2`/`INV-ROB-9`), `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>` (Hintergrundstopp zuerst, danach `fdatasync` der letzten Gruppe). | `D-187`, `D-199`, `D-201`, `D-204`, `D-208`, `D-211` |
| `B-47` Beobachtungen | types, ports → engine → contextra | `BootClock::now() -> Option<(boot_id: [u8; 16], mono_ns: u64)>` (`CLOCK_BOOTTIME`) + persistierte `(boot_epoch, last_kernel_boot_uuid)` im Superblock (alter Kern: Manifest). Feldnamen `_ctx.*` und `SourceKind`/`Trust`/`ClockKind` nur in `types`. `TimeIndex::remap` in `rekey_view`. | `D-188`, `D-189`, `D-202` |
| `B-48` C-ABI | contextra → contextra-ffi | `CtxHandle`, `struct_size` an allen Eingabe-Structs, `ctx_str`-Slices, 1:1-Statuscodes + `CTX_ERR_P0_OVERFLOW`/`CTX_ERR_PANIC`, `catch_unwind` (`panic = "unwind"`), `ctx_open`, `ctx_create_collection`, `ctx_try_observe` (ohne `deadline_ms`), `ctx_flush`, `ctx_search`, `ctx_recall`, `ctx_erase_source`, `ctx_emergency_wipe`, `ctx_health`, `ctx_prepare_shutdown`, `ctx_close` (`CTX_ERR_BUSY`). | `D-190`, `D-204` |
| Compliance-Krypto (`B-202`, `B-300`–`B-302`, `B-535`) | sys, crypto → store, engine → contextra | `KeyProvider` (inkl. TPM2 Signed PCR + Offline-Recovery), `SubjectKeyRegistry` (`keys/subjects.kdb`, `CryptoShred`), Ed25519-`DeletionProof` v4, 32-B-Key-Commitment (CMT-4), Epochen-Schlüssel, PII-freies Audit-Log, `RetentionClass`/`LegalHold` (`EraseStage::Restricted`), HPKE-Export, selektives `mlock` (`≤ 512 KiB`) in `contextra-sys`. | `D-191`, `D-203`, `D-207`, `D-208` |
| `B-50` Einsatzprofile & ENOSPC | types, engine, store → contextra | `DeploymentProfile` (`Micro`, `Edge`, `Standard`, `Regulated`) in `types`; `BudgetLedger` (`Σ ≤ 0,88 · max_ram_mb`); `INV-ENOSPC-1` + CoW-FS-Ablehnung (`statfs`); `ComputePool` (`B-50b`), `O_DIRECT` + S3-FIFO (`B-546` / `B-531`), SQ8-in-RAM (`B-350`) + ARM64-NEON-`u8` (`B-250`). Gilt auf beiden Store-Pfaden. | `D-192`, `D-196`, `D-201`, `D-207`, `D-208` |
| Store-Kern (`Single-Truth-8R`, `D-211`) | Phase 0 (`B-1071`, `B-1060`, `B-548`) → Phase 1/2 (Spur A + Compliance) → Phase 3 (`B-533`–`B-537`, `B-541`, `0 tokio`, `CSG2`/`ACT7` raus) → Phase 4 (revidierte Abnahme `B-539`) | Finaler 1.0-Architekturentscheid **`O7 — Single-Truth-8R`** ([`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md)): `MFW5`-WAL + `SSTable V5` + `MANIFEST` v3 als einzige Wahrheit, Lethe/FADE-Compaction, `IndexCache`, `0 tokio` im Store (`<= 30.000 Prod-LoC`). Dreistufige Eskalation (`D-207 §1.5`): Freigabe `8R` → bedingtes `Blob-V6` → bedingter Fallback `O2` (`Format 9S`, `B-527`–`B-532`, vorher 0 Code). | `D-207`, `D-208`, `D-211` |
| `B-57` `EntityId(NonZeroU64)` | erledigt (`types`) | `EntityId(NonZeroU64)` mit `try_new(u64) -> Option<Self>` und `get() -> u64` (*Illegal State Unrepresentable*, `d010522f1`; `contextra-graph` archiviert). | `D-208` |
| `B-58` Cross-ISA-Determinismus | erledigt (`simd`, `vector`) | SQ8-Bulk-Scan mit bit-exakter `i32`-Akkumulation (`u8×i8 -> i32`, `batch_dot_u8_i8_x4`) + feste, FMA-freie `f64`-Reduktion (`canonical_distance_f64`: 8 interleavte `f64`-Akkumulatoren, Rest nach `i % 8`, binärer Endbaum `(((s0+s1)+(s2+s3))+((s4+s5)+(s6+s7)))`, kein `mul_add`) im Top-`3·k`-Rescoring; Tie-Break `(distance.total_cmp, slot)`. Schnelle `f32`-SIMD-Kernel sind nicht Teil der Bitgleichheitszusage (`SPEC §2.1` Produktversprechen 4; umgesetzt in `474b0a63b`, `d8b926e4c`, `ef0f4ab21`). | `D-208` |
| `B-53` veraltete `API.md` | erledigt (bis auf `store`) | **Einheitlich entfernt, nicht neu geschrieben.** Verbindlich ist Rustdoc (`cargo doc`), für Kontext ohne Quellcodezugriff `python3 tools/ctx.py kontext -c <crate> --ebene api`. Ausnahme nur bei stabiler C-ABI (`contextra-ffi` ab 1.1) — dort ist der Header die Quelle. In `contextra-store` verbleibt `B-53h` bis `B-537`. | `D-119` |

## Stand der Arbeitspakete `DR1` und `DR2`

Beschreibung: `docs/SPEC-IMPL-DR1.md` und `docs/SPEC-IMPL-DR2.md`; dort geht jeweils §1.3 (Korrekturen) dem übrigen Text vor. Die Arbeit selbst steht im Backlog des genannten Crates.

| Paket | Crate | Stand | Voraussetzung |
| --- | --- | --- | --- |
| `DR1-03` bis `DR1-07`, `DR2-03`/`04`, `DR2-16`, `DR2-17` | types, ports, sys, crypto, simd, infer-http, ingest | erledigt, Reste im jeweiligen Backlog | — |
| `DR1-08`, `DR1-09` (`B-300`, `B-301`, `B-307`) | crypto | Schlüsselregister und Löschnachweis v4 im Crate erledigt (`50135808d` ff.); Anschluss an den Store offen (`B-573`) | `DR1-12` |
| `DR1-10`, `B-545`, `B-554`, `B-571` | store | erledigt (`78d3f770e`), Rollback-Schutz folgt mit `DR1-12` | — |
| `DR1-11` (`B-553`) | store | erledigt ohne Backend `shuttle` | — |
| `DR1-15` (`B-533`, `B-556`) | store | erledigt, vorhandene Sperren noch umzustellen (`B-581`) | — |
| `DR1-12` bis `DR1-14`, `DR1-16` bis `DR1-18` | store | offen, in dieser Reihenfolge | — (Go nach `D-223`) |
| Löschkette nach `D-222` (`B-731` bis `B-733`, `B-736`, `B-578`) | engine | erledigt (`9128783fd`); offen `B-742`, `B-744` | — |
| `DR2-12`, `DR2-13` | vector, text | durch Entfernen der ungenutzten Persistenz und des asynchronen Textindex erledigt (`131872eea`, `efdb1a5ce`) | — |
| `DR2-07` → `DR2-06` (`B-717` → `B-350`) | engine → vector | offen; umgekehrte Reihenfolge verliert Vektoren | — |
| `DR2-08` → `DR2-10` | engine | `DR2-10` erledigt; `DR2-08` offen, `panic_handler` im L1-Pool zuerst | — |

### Sammelcommit `66f135b04` („Shell-Commit“, 2026-12-23)

Der Commit enthält Zwischenstände mehrerer Agenten ohne Kennung. Zuordnung am Diff gelesen; „vermutlich“ heißt, dass weder Diff noch Kommentar eine Kennung nennen:

| Crate | Inhalt | Kennung |
| --- | --- | --- |
| store | `manifest/v3.rs`, `lsm/catalog_kv.rs` samt Tests | `B-585` Schritt 1 |
| text, `docs/SPEC.md` | BM25 `k1` 1,2, Gütetest `de_mini_qualitaet` | `B-411` |
| engine | Abnahmetest `vector_durability` | `B-717` |
| crypto | neue Ableitung `KeyManager::derive_subkey` für andere Crates, HKDF-Präfixe als Konstanten | `B-312` |
| vector | Index ohne Rohvektoren, Abdeckung je Segment | vermutlich `B-350`, `B-366` |
| ports, ingest, `tests/arch`, `clippy.toml` | `SeededRng::from_entropy` entfernt (`SPEC` R-3), Zeichenkettenzugriffe ohne Bereichsindex, schärfere Lints | vermutlich `B-950` |

### Stand 2026-12-24 (Abschluss der unterbrochenen Sitzungen)

- **Verifiziert und auf `main` committet:** `DR2-09`/`B-43e` (`7ab4dba05`: IndexCache-Nutzlastformat & Codecs inkl. fehlendem `contextra-text -> contextra-ports`-Eintrag für `--locked`), `B-200` (`22c744737`: Windows-Korrekturen & `hard_link_count` inkl. `WORKSPACE_MAP.md`), `B-758` (`6f72700ed`: Cutover-Replay-Sichtwiederaufbau, `reopen_cutover` 4/4 grün), `B-590`/`B-593` (`a183a5d01`: Doku/Evidenzwert), `B-583` (`65995cb71`: `segment-loss/` nur leere Vermerke, `reopen_cutover` fmt), `B-551`/`B-587`/`B-585` Schritt 5 (`dabd5e481`: `MFW5` v2 mit `durable_to`, `differential` 10/10, `wal_groups` 3/3, Clippy/Zero-Panic grün). `python3 tools/ctx.py checks`: 6/6.
- **Offene Befunde / Reste:**
  - `B-585` Schritt 4: `contextra-cli::erase_batch::kill_waehrend_des_loeschens_wird_fortgesetzt` (Runde 5) scheitert an `Katalogzeilen weichen von ACT8 ab` (Fenster zwischen `publish_gate` und `retire`, Details in `crates/contextra-store/BACKLOG.md`).
  - `B-528`: 3 Clippy-Verstöße in `crates/contextra-store/tests/fault/b528_absturzzyklen.rs:415-417` (`--features fault-injection --test fault`).
  - Unangewendete Entwurfspatches unter `target/agenten/`: `fade-1..4-*.patch`, `step6-entwurf.patch` (Konflikt u. a. mit `B-583`), `step8-entwurf.patch`.
  - E2E `B-1003`: nach `B-758` (`6f72700ed`) mit neuem Release-Binary noch auszuführen.

### Reihenfolge der nächsten Arbeit (Stand 2026-12-23)

0. Vor allem anderen: die Löschkette oben (F1 zuerst).
1. store: `DR1-12` bis `DR1-14` (Go nach `D-223`), daneben `B-584` (Schreibverstärkung bei Einzel-Commits 6,03 statt `< 6,0`, vorher 8,3; `D-223` Nachtrag).
2. Unabhängig davon engine `B-717`, dann vector `B-350`.

## Arbeit ohne Crate

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-33` | P4 | Tier-2-CI (`D-195`): `clippy`, Tests und Löschgate laufen seit dem 2026-12-23 wieder bei jedem Push und PR auf Linux, macOS und Windows (Repository ist öffentlich, kein Minutenkontingent). Beide Plattformen waren in keinem der ausgewerteten Läufe grün (geprüft: sieben Läufe vom 21./22.12.). Offen: ersten Lauf nach dem nächsten Push auswerten und Befunde beheben (`B-200`), dann `continue-on-error` bei `clippy` und `test` entfernen, Windows zuerst; `E2E-0`…`E2E-3` auch dort. Fuzzing und Sanitizer laufen weiter wöchentlich. | — | `R-11`, `D-195` | Ungeprüft |
| `B-48` | P3 | Zurückgestellt (`D-224`). Neues Crate `contextra-ffi` (C-ABI), Header-Gate, C-Beispiel (`ctx_open`, `ctx_create_collection`, `ctx_try_observe`, `ctx_flush`, `ctx_search`, `ctx_recall`, `ctx_erase_source`, `ctx_prepare_shutdown`, `ctx_close`). Im selben Commit: `Cargo.toml`, `capabilities.toml`, `UNSAFE_ISLANDS` in `tests/arch`, SPEC R-2, Workspace-Karte, eigene `BACKLOG.md` mit Bereich `B-1200`…`B-1249`. | `B-45f`, `B-46`, `B-47e` | `D-190` | Soll |
| `B-38` | P4 | `tools/cc/gate.sh` über `tools/cc/iso.sh` leiten, sobald der Speicherbedarf der Workspace-Läufe gemessen ist. | — | `D-194` | Soll |

## Freigabe 1.0 und 1.2

Es gelten die Kriterien aus SPEC §10 (Gates A und C). Für 1.0 darf kein Backlog einen Eintrag mit P0, P1 oder P2 enthalten, und Gate A-9 (Löschkette) ist zuerst zu bestehen. Release 1.1: zurückgestellt, keine Zusage (`D-224`).

## Gestufte Erweiterungen nach 1.0 (verbindlich nach SPEC §2.4 und `D-195`)

- **Release 1.1 (Physical AI):** Zurückgestellt, keine Zusage (`D-224`). Die Löschlisten-Sperre bei Wiederherstellung (`E-9`) bleibt Voraussetzung jeder Sicherungsfunktion.
- **Release 1.2 (Gate C, `D-204`):** `contextra-adapt` im Schattenmodus (`Velocity-PI`, Homöostat, `JSD-CUSUM` + `Catoni-CUSUM`, `Cholesky-Discounted-LinUCB`, `FC-TS`, `Online-ACI`, `IPS`, `Replicator`), `DiskANN`, `RaBitQ`, Konsolidierung Stufe 2 + `GASP`, `KV-Cache`/`KIVI`, `contextra-py`, optionales Ring-4-`contextra-egress-guard`.
- **Dauerhaft ausgelagert / gestrichen (`D-200`, `D-201`, `D-208`):** `contextra-gui` (ausgelagert), Legacy-2PC / `TxBuffer` / SSI, WASM-Merge-Operator, wählbare Storage-Backends (`redb`/`sled`; `redb`-Hybrid `H1`/`H3` verworfen, `F2` bleibt ausschließlich schlafender Notfall-Fallback in `D-207 §1.5`), WAL-Segment-Recycling und `mmap`-Lesepfad (`D-207`).
