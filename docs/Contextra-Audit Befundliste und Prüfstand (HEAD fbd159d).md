# Contextra-Audit: Befundliste und Prüfstand (HEAD fbd159d)

*Principal-Rust-Review · rustc 1.89.0 · 1 vCPU, 4 GB RAM · Stand 05.12.2026 · Quellen: Zwischenbericht der Vorsitzung plus Prüfung in dieser Sitzung*

## 1. Zusammenfassung

Dieses Dokument führt alle bisher gefundenen Fehler, Lücken und Inkonsistenzen in einer Liste zusammen. Jeder Eintrag trägt einen Verifikationsstatus. **Verifiziert** heißt: in dieser Sitzung am Code gelesen oder ausgeführt. **Übernommen** heißt: aus dem Zwischenbericht, nicht erneut geprüft. **Hypothese** heißt: statisch plausibel, nicht durch einen Test reproduziert.

Die größten Risiken sind:

- **Gates schützen weniger, als sie behaupten.** Die CI läuft nur auf Linux, die Fault- und Legacy-Suites werden still übersprungen, `verify.sh` meldet COMPLETE auch ohne sie, 17 Tests sind `#[ignore]` ohne Gate (F-01, F-03, F-17).
- **Normative Zusagen sind im Code nicht erfüllt.** SPEC verlangt genau 1× Hydration nach der Fusion und `supersedes` unter demselben `seq`. Der Produktionspfad hydriert pro Signal vor der Fusion und liest Links mit `u64::MAX` (F-07, F-08).
- **Korruption wird zu stillem Erfolg.** Ein defektes Vorwärtsindex-Blob führt beim Löschen zu Waisen-Postings, ein defektes Dokument wird als „nicht gefunden“ gemeldet (F-10, F-11, F-05).
- **Dokumentation lügt an mehreren Stellen.** D-28 und D-30 tragen „✔ Code“, sind aber nicht umgesetzt; KNOWLEDGE.md und Crate-Docs verweisen auf tote Pfade und einen nicht existierenden Crate (F-13, F-21, F-24).

Kein Befund ist durch einen Fehlschlag in der Produktionslogik reproduziert. Die einzigen ausgeführten Gates sind `cargo deny` (grün), `cargo fmt --check` (grün), zwei Clippy-Läufe auf `contextra-store` (grün, Vorsitzung) und die Fault-Suite des Store (läuft, siehe Abschnitt 6).

## 2. Befundliste

Schwere: **kritisch** (Datenverlust oder falsche Isolation möglich), **hoch**, **mittel**, **niedrig**, **Hypothese** (Auswirkung unbelegt).

### 2.1 Gates, CI und Prozess

| ID | Ort | Schwere | Status | Befund |
| --- | --- | --- | --- | --- |
| F-01 | `.github/workflows/ci.yml` (alle Jobs) vs. `SPEC.md:48,355,374`, D-57 | hoch | verifiziert | Die Norm verlangt eine blockierende CI-Matrix für Linux, macOS und Windows. Real gibt es nur `ubuntu-latest`, kein `matrix`. Windows gilt als Tier 1, wird aber nie gebaut. |
| F-02 | `vector/persistence/durable.rs:166-177` | hoch | verifiziert (gelesen, nicht unter Windows ausgeführt) | Unter `cfg(windows)` liefert `sync_parent` immer `Err`. Jeder HNSW-Save und `unlink_durable` scheitert nach erfolgreichem `rename` und vergiftet den `DurabilityState`. Der Kommentar beruft sich auf das überholte D-10 (Tier 2). |
| F-03 | `store/Cargo.toml` (`[[test]]` fault, legacy), `scripts/verify.sh:341,357` | hoch | verifiziert | `fault` verlangt `fault-injection`, `legacy` verlangt `legacy-wal-key` und `test-hooks`. Ohne diese Features werden beide Suites (51 und 20 Tests laut Zwischenbericht) lautlos übersprungen. `verify.sh --fault` setzt nur `fault-injection`, die `legacy`-Suite und alle `test-hooks`-Tests laufen also nie über das Skript (K-031 räumt das selbst ein). Ohne `--fault`, `--miri`, `--deny` endet das Skript trotzdem mit COMPLETE. Das verletzt AGENTS-Regel 4 de facto. |
| F-17 | `mvcc/src/ssi.rs:1054`, `store/tests/core/wal_spec_pending.rs`, 15 weitere | mittel | verifiziert | 17 `#[ignore]`-Tests, kein CI-Gate führt sie aus (nur `tools/bench_*.py`). Darunter der SSI-Test `m7_full_register_does_not_reject_disjoint_transactions` (rot, im PLAN als hoch geführt) und sechs WAL-Tests zu ADR-N12/N13 (HWM-Verankerung, segmentübergreifender HMAC, V4-Header-Integrität, Torn-Tail-Policy, Rückwärtskompatibilität). Ob die Features inzwischen implementiert und die Ignores veraltet sind, ist unbekannt. |
| F-23 | `ci.yml`, `verify.sh` | mittel | verifiziert | Es gibt kein Benchmark- oder Recall-Gate (nur `bench_inventory_gate.py --self-test`), obwohl Regel 6 Recall-Regressionen zum Blocker erklärt. Miri läuft nur für `contextra-sys` (`ci.yml:108`), nur nachts, mit ungepinntem `+nightly`. `contextra-simd` (zweite unsafe-Insel) steht in keinem Miri- oder Loom-Schritt. |
| F-22 | `Cargo.toml` Profile und Lints | mittel | verifiziert | `[profile.bench]` setzt `overflow-checks = false`, `release` hat `true`: Benchmarks messen ein anderes Binary als das ausgelieferte. `release-dist` (`panic = abort`, fat LTO) wird nie getestet. `clippy::arithmetic_side_effects` ist nicht aktiv, Überläufe paniken im Release, ohne dass der Zero-Panic-Gate sie sieht. `cast_possible_truncation` und `cast_sign_loss` stehen nur auf `warn`. |
| F-28 | `deny.toml` | niedrig | verifiziert | `cargo deny` meldet zwei veraltete Einträge (Wrapper `contextra-mvcc`, Lizenz `MPL-2.0`). Die tokio-Wrapper tragen „TRANSITION E29, bis 2027-04-30“, nichts erzwingt das Datum. Das bincode-Advisory-Ignore (RUSTSEC-2025-0141) hat nur „befristet bis R1.3“, kein Datum. |
| F-29 | `mutants-guarantees.toml` | mittel | verifiziert | Die Konfiguration für G2 (Löschung/Krypto) und G3 (Audit) verweist auf `kv_shredding.rs`, `deletion_proof.rs`, `ed25519_proof.rs`, `audit_chain.rs`. Diese Dateien sind laut Prüfung entfernt (D-29). Die Mutationsmessung für das Löschversprechen zielt damit ins Leere. |
| F-25 | Repo | niedrig | übernommen | Durch den Einzelcommit sind Belege auf frühere HEADs (z. B. `a4dfa1e79`) nicht prüfbar, Bisect ist unmöglich. |

### 2.2 Korrektheit und Snapshot-Isolation

| ID | Ort | Schwere | Status | Befund |
| --- | --- | --- | --- | --- |
| F-04 | `text/wand.rs:346`, `:372` | kritisch (nach P3) | verifiziert (Erreichbarkeit offen) | Der Fallback-Pfad liest `scan_prefix_at(&prefix, u64::MAX)` und die Dokumentlänge per ungepinntem `storage.get`. Das bricht die Snapshot-Isolation im BM25-Pfad. Ob der Fallback in der Praxis erreicht wird, ist ungeprüft. |
| F-05 | `wand.rs:338` | hoch | verifiziert | `PostingList::decode_compact(..).ok()` verschluckt eine korrupte Posting-Liste und fällt still auf den Legacy-Scan zurück, statt `Err` zu melden. |
| F-06 | `wand.rs:301-304`, `:404-407` | hoch | verifiziert, Folgen abgeleitet | K-003 ist unverändert vorhanden: `take_while(&#124;&b&#124; b != b'0')`. Der Tombstone-Präfix lautet `__txt:{ns}:tbs:0:`. Enthält der Namespace eine `'0'` (z. B. `col_0`, `bench_100k`), wird er zu `__txt:col_`. Dann scannt jede BM25-Query alle Schlüssel aller Collections mit diesem Präfix (`pl:`, `plb:`, `dl:`, `fw:`) samt Werten und lädt sie in den Speicher. Die Doc-ID-Extraktion schlägt fehl, Tombstones werden nicht gezählt, die Dokumenthäufigkeit ist falsch. Zusätzlich O(Terme × Tombstones) pro Query und ein `ends_with(:term)`-Vergleich, der auch `plb:`-Schlüssel treffen kann. |
| F-07 | `engine/collection/search/hybrid/query.rs:349,376,480`, `search/hydrate.rs:67-115`, `docs/SPEC.md:263` | hoch | verifiziert | SPEC verlangt „genau 1× Hydration via `multi_get_at` unter `seq`“. Der Produktionspfad (`Collection::query().execute()` ruft den als `#[deprecated]` markierten `hybrid_search_with_query_and_report_at`) hydriert **pro Signal vor der Fusion** (Text, Vektor, Graph), bei adaptivem Oversampling sogar pro Stufe erneut. `hydrate_from_tuples_at` ist eine sequentielle Schleife mit einem `get_at_seq`-Await pro Dokument. `multi_get_at` existiert nur im Port-Trait und in Benchmarks, nicht im Engine-Code. Pre-RRF-Filter (ADR-024) und „1× nach Fusion“ (P1) widersprechen sich in der Norm. |
| F-08 | `crud/links.rs:222`, `hybrid/query.rs:575`, `query_builder/builder_exec.rs:56-66`, `crud/read.rs:37` | hoch | verifiziert | `get_links` liest mit `u64::MAX` und wird im Hybrid-Pfad pro Treffer sequentiell aufgerufen (N+1): der `supersedes`-Filter sieht den aktuellen Zustand statt den Query-Snapshot, genau das, was K-004 verbietet. Der Query-Builder liest `snapshot_seq()` ungepinnt und pinnt erst danach in `_and_report_at`. Das ist das TOCTOU-Fenster, das `query.rs:50` im Kommentar als „pin-first, read-after“ vermeidet. `Collection::get` nutzt `u64::MAX`, obwohl `snapshot_seq()` direkt daneben liegt. |
| F-09 | `hybrid/query.rs:568-569` | mittel | verifiziert | `fused_results.truncate(k*3)` vor dem Supersedes-Filter, danach `truncate(k)`. Sind mehr als 2k der Top-3k Treffer überholt, kommen weniger als k Ergebnisse zurück, obwohl weitere existieren. |
| F-12 | `store/lsm/ops/read.rs:34-41` vs. `:82-90`, `:20,71` | Hypothese | verifiziert (Lesepfad), Auswirkung offen | Es gibt zwei Watermarks. `get` und die getrackten Varianten nutzen `last_applied_seq` (die getrackte klemmt laut Doc-Kommentar darauf). Das ungetrackte `get_at_seq` klemmt nicht und filtert mit `last_committed_tx`. Ob ein committeter, aber noch nicht angewendeter Commit über `get_at_seq(MAX)` sichtbar wird, ist ungeprüft. Jeder Punkt-Read nimmt zudem einen async `RwLock` und klont Vektoren von `Arc`s (Performance ungemessen). |
| F-19 | `store/lsm/ops/compaction.rs:236-243`, `mvcc/src/ssi.rs` (M-7) | Hypothese | statisch | Das SSI-Register wird nur beim MemTable-Flush bereinigt, begrenzt durch den ältesten aktiven Snapshot. Pinnt ein langlebiger Leser (Backup, langsamer MCP-Client), wächst es bis `DEFAULT_MAX_TRACKED_COMMIT_KEYS = 1_000_000`. Laut mvcc-PLAN weist M-7 dann alle Transaktionen mit nicht-leerem ReadSet fail-closed ab: Verfügbarkeitsausfall. Nur im PLAN belegt, nicht reproduziert. |

### 2.3 Stille Fehler und Löschsemantik

| ID | Ort | Schwere | Status | Befund |
| --- | --- | --- | --- | --- |
| F-10 | `text/inverted/index_struct.rs:523` in `delete_document` (`:502`) | hoch | verifiziert | `if let Ok(old_terms) = bincode::deserialize(..)` verschluckt ein korruptes Vorwärtsindex-Blob. Danach wird `fw_key` trotzdem gelöscht. Die Postings des Dokuments bleiben als Waisen, ohne Tombstone: Phantom-Treffer, Löschversprechen (P4) gebrochen. Update (`:369`) und Erasure (`erasure.rs:288`) melden denselben Defekt als Fehler; Kommentar `:460` verlangt Fehlerweitergabe. |
| F-11 | `engine/crud/read.rs:42-55`, `search/hydrate.rs:67-115`, `crud/links.rs:222-232` | hoch | verifiziert | Ein nicht parsbares Dokument ergibt `Ok(None)` („nicht gefunden“). Die Hydration zählt es als `skipped_tombstones` und überspringt es. `get_links` liefert bei defekten Metadaten eine leere Liste. Korruption ist von Löschung nicht unterscheidbar; ein Upsert kann darauf aufbauen. |
| F-30 | `wal/replay.rs:362`, `wal/io.rs:77`, `wal/encode.rs:269`, `wal/file.rs:166`, `sstable/reader.rs:586`, `io_seam.rs:122` | niedrig (herabgestuft) | verifiziert | Im Zwischenbericht „zu prüfen“. Fünf der sechs `.get(range).unwrap_or_default()` sind unerreichbar (durch Längenprüfung oder Konstruktion gesichert); ein Pfad von Korruption zu Erfolg wurde nicht gefunden. Code-Smell: `encode.rs:269` nutzt in der Nachbarzeile korrekt `ok_or_else`. Echte Schwäche: `io_seam.rs:122` beendet die Schleife als Erfolg, wenn ein fehlerhaftes `Vfs::write_at` mehr Bytes meldet als übergeben. |
| F-18 | `text/posting_list.rs:300-302`, `text/inverted/index_struct.rs`, `types/error.rs:308`, `Cargo.toml:66` | mittel | verifiziert | `bincode 1.3.3` ist Persistenzformat für `TextIndexMetadata` und das Vorwärtsindex. Das Format hängt von der Feldreihenfolge ab, die Bibliothek ist laut `deny.toml` unmaintained (RUSTSEC-2025-0141, ignoriert). `TASKS.md:113` plant die Entfernung (F1.5). Ob Migration und Fixtures nach Regel 3 existieren, ist nicht belegt. |
| F-26 | `store/src/wal/tests/io_tests.rs:477-522` | mittel | verifiziert (Fault-Lauf) | Der Test `test_wal_rotate_and_seal_readonly_guarantee` schlägt als root fehl („Schreibversuch auf versiegeltes WAL-Segment muss fehlschlagen“). Die Versiegelung stützt sich auf Dateiberechtigungen, die root umgeht. Container laufen häufig als root. Entweder Test mit klarem Skip bei euid 0 oder die Garantie anders erzwingen. |

### 2.4 Dokumentation, Spezifikation und Wartbarkeit

| ID | Ort | Schwere | Status | Befund |
| --- | --- | --- | --- | --- |
| F-13 | `docs/ENTSCHEIDUNGEN.md:188-196` (D-28, D-30) | hoch | verifiziert | D-28 („Auflösung von `contextra-db`“) und D-30 tragen „✔ Code“, sind aber nicht umgesetzt: `contextra-db` (2,1k LOC) existiert, ist Default-Member und Abhängigkeit von `contextra` (`contextra/Cargo.toml:16`, `builder.rs:32`, `agent_memory.rs:31`). `volatile_vault.rs` (598 LOC), `homeostat.rs`, `pid_latency_controller.rs`, `multistep.rs` sind noch da. D-29 und D-31 stimmen dagegen. Die Status-Marker sind nicht verlässlich (57 Einträge mit „✔ Code“). |
| F-14 | `engine/contextra_impl/collections.rs:95-103`, `:213-221`, `types/erasure.rs:107-127`, `mcp/validation.rs:22-35` | mittel | verifiziert, Folge statisch | Drei widersprüchliche Regeln für Collection-Namen. Engine: höchstens 64 Zeichen aus `[A-Za-z0-9_-]`, leerer Name und `__`-Präfix erlaubt. Erasure: 1 bis 255 Bytes, `__`-Präfix verboten. MCP: bis 256 Bytes, `:`, `/` und NUL verboten. Folge: Eine Collection `__x` oder \`\` lässt sich anlegen, aber vermutlich nicht erasen (nicht ausgeführt). Die Engine-Validierung steht zweimal kopiert im selben File. `InvertedIndex::new` validiert gar nicht. |
| F-21 | `crates/contextra-infer-onnx`, `SPEC.md:88`, Docs | mittel | verifiziert | `cargo metadata --manifest-path` auf den Crate endet mit Exit 101 („believes it's in a workspace when it's not“): weder Member noch `exclude`, kein eigenes Lockfile, nicht baubar. `SPEC.md:88` fordert `load-dynamic` und „außerhalb Workspace“; das Manifest nutzt `download-binaries` (Netz-Download zur Buildzeit) mit `ort 2.0.0-rc.12`. Neun Dateien verweisen auf den nicht existierenden `contextra-infer-ollama` (u. a. `mcp/API.md`, `mcp/AGENTS.md`, `types/API.md`, `infer-onnx/API.md`). |
| F-24 | `KNOWLEDGE.md` | niedrig | verifiziert | K-004 verweist auf `engine/src/hybrid/hydrate.rs` und `query.rs:566-577`; das Verzeichnis `hybrid/` existiert nicht mehr (richtig: `collection/search/hybrid/query.rs`, `collection/search/hydrate.rs`). Gate 0 zählt nur Zeilen (39 Zeilen, aber 13.073 Bytes, längste Zeile 626 Zeichen) und ist damit umgehbar. K-001 und K-002 gelten laut Zwischenbericht als behoben, die Einträge als veraltet (nicht erneut geprüft). |
| F-20 | `tests/arch/src/lib.rs:73-120` | mittel | verifiziert | `load_crates` liest nur `crates/*` und nur `[dependencies]`. Nicht erfasst: `[dev-dependencies]`, `[build-dependencies]`, `[target.*.dependencies]` und alles unter `benchmarks/`. Die Abhängigkeit `contextra-bench → contextra-rank` (`benchmarks/contextra-bench/Cargo.toml:35`) fehlt in `may_depend_on` (`capabilities.toml:306`) und bleibt unentdeckt. |
| F-16 | `contextra-simd/src/**` | mittel | verifiziert | 335 unsafe-Stellen, 349 SAFETY-Kommentare, keine Lücke in den drei Zeilen davor. Inhaltlich überwiegend Boilerplate: „Preconditions … verified by caller“ steht 27-mal, 20 Kommentare sind leer, Grenzen werden nicht begründet. Kein Miri, Loom oder Differenzialtest gegen Skalar in CI. |
| F-15 | `store/wal/io.rs:70-77` | mittel | verifiziert, Obergrenze ungeprüft | Beim V4-WAL-Open wird die ganze Datei in einen `Vec` geladen. Verletzt P2 (begrenztes RAM), falls die WAL-Größe nicht hart begrenzt ist. Es gibt nur ein Limit pro Eintrag (`MAX_WAL_ENTRY_SIZE`), eine Segmentgrenze habe ich nicht gefunden. |
| F-27 | `store compaction::tests::advanced::test_compaction_stress_and_gc` | niedrig | verifiziert (Fault-Lauf) | Der Test erreicht auf 1 vCPU das nextest-Timeout von 180 s. Ob Hang oder nur langsam, ist offen. Relevant für das Ziel „schwache Hardware“. |
| F-31 | `vector/persistence/durable.rs` (705 LOC) | mittel | übernommen | Dupliziert das Atomic-Write-Protokoll aus `contextra-sys` und dem `Vfs`-Port: drei Implementierungen derselben Durability-Logik. Das Tmp-Namensschema weicht von SPEC R-4 ab (`{rand}` zusätzlich). |
| F-32 | `tests/arch/src` (Lexer `strip_comments_and_strings`, ca. 170 LOC) | niedrig | übernommen | Handgeschriebener Parser und Lexer. `cargo_metadata` plus eine Prüfung auf das `forbid`-Attribut würde ihn ersetzen. |

## 3. Korrekturen am Zwischenbericht

- **Befund 7 herabgestuft** (jetzt F-30): kein Pfad von Korruption zu Erfolg gefunden.
- **Befund 14 präzisiert** (jetzt F-12): getrackter und ungetrackter Lesepfad klemmen unterschiedlich.
- **`cargo fmt` ist am HEAD sauber** (Exit 0, 0 Diffs). Der Hinweis in der Gates-Skill auf 141 Abweichungen gilt für einen älteren HEAD (7e17f1b).
- **Eigener Irrtum:** Der Eindruck, `prune_through` werde in Produktion nie aufgerufen, war falsch. Es wird beim Flush aufgerufen (`compaction.rs:236-243`), siehe F-19.
- **Befund 9 teilweise relativiert:** Dass der Crate außerhalb des Workspace liegt, ist laut `SPEC.md:88` gewollt. Fehlerhaft ist, dass er nicht ausgeschlossen und nicht baubar ist (F-21).

## 4. Geprüft, keine Treffer

- **Zero-Panic:** Scanner fand 0 `unwrap`/`expect`/`panic!` in Produktionscode (Zwischenbericht, heuristisch).
- **Unsafe-Inseln:** Alle Crates außer `sys` und `simd` tragen `forbid(unsafe_code)`. In `sys` und `simd` fehlt kein SAFETY-Kommentar (Qualität siehe F-16).
- **MCP-Netzwerk (Regel 7):** Keine Treffer für `TcpListener`, `std::net`, `hyper`, `reqwest`, `axum` in `contextra-mcp/src`.
- **Supply Chain:** `cargo deny --locked check` Exit 0 (advisories, bans, licenses, sources ok).
- **Format:** `cargo fmt --all --check` Exit 0.
- **Clippy:** `contextra-store` mit Standard- und Feature-Satz Exit 0 (Vorsitzung). Der Workspace wurde nicht geprüft.
- **Tautologien:** `assert!(true)` und ähnliche Muster: 0 Treffer. 3.227 Tests, 80 `proptest!`-Blöcke, 12 `should_panic`. Die Aussagekraft einzelner Assertions ist nicht bewertet.
- **Architektur und MemTable:** Ring-Tabelle, `capabilities.toml` und Cargo-Metadaten stimmen für `crates/*` überein; keine Deadlock-Evidenz in `merge_range` (Zwischenbericht).

## 5. Maßnahmenplan

### Sofort

1. F-10 beheben: `delete_document` reicht den Fehler weiter, löscht erst nach erfolgreichem Parsen. F-05 und F-11 analog: Korruption wird zu `Err`, nicht zu `None`.
2. F-04, F-06, F-08: Snapshot-`seq` im ganzen Query-Pfad durchreichen, Tombstone-Präfix über einen eigenen `tombstone_prefix_helper()` bauen.
3. CI-Matrix für Linux, macOS und Windows (F-01), Job für `nextest -p contextra-store --features fault-injection,test-hooks,legacy-wal-key` (F-03), Fault-, Miri- und Deny-Gates in den Default von `verify.sh`.
4. F-02 klären: Windows als Tier 1 ernst nehmen (Verzeichnis-Sync über `FlushFileBuffers` auf Handle) oder die Norm ändern.
5. F-13: Status-Marker korrigieren oder D-28/D-30 umsetzen; ein Gate, das jede „✔ Code“-Behauptung gegen die Existenz der genannten Dateien prüft, fängt Agenten-Halluzinationen ab.
6. F-17: nicht blockierender CI-Job mit `--run-ignored only`, damit die Ignores sichtbar bleiben.

### Paranoide Tests

- **BM25-Snapshot:** `seq` pinnen, danach weitere Dokumente committen, identisches Ergebnis erwarten. Collection-Namen wie `col_0` und `bench_100k` gegen eine naive Referenz-BM25.
- **Korruption:** Defektes `fw:`-Blob, dann `delete_document`, dann Suche: `Err`, keine Phantom-Treffer. Defekte Posting-Liste: `Err`. Defektes Dokument: `Err`, nicht `None`.
- **Hybrid:** Zähler für Hydrationen je Query (genau 1×), `supersedes` unter gepinntem Snapshot, Ergebnisanzahl gleich k bei vielen überholten Treffern.
- **Namen:** Property-Test über alle drei Validatoren: Jeder von der Engine akzeptierte Name muss erasebar sein.
- **SSI:** Langlebiger Leser plus Schreiblast bis 1 Mio. Schlüssel; Schreiber müssen lebendig bleiben (F-19).
- **WAL und SSTable:** Truncate-at-every-Offset und Bitflip-Fuzz; erwartet immer „Fehler“ oder „exaktes Präfix wiederhergestellt“. Speicherobergrenze beim V4-Open mit großem WAL in einem 512-MB-Container messen (F-15).
- **Crash-Punkte:** Über `CrashVfs` jeden `write`/`sync`/`rename`/`sync_dir`-Schritt durchzählen, auch für die separate `FsOps`-Naht im Vector-Crate.
- **SIMD:** Differenzialtest gegen Skalar für Längen 0 bis 130, unausgerichtete Slices, NaN, Inf, Denormale; CPU-Feature-Override, damit AVX-512-Pfade auf schwacher Hardware nie laufen.
- **Root-Test:** F-26 mit explizitem Skip bei euid 0 oder alternativer Erzwingung.
- **Benchmarks:** `bench`-Profil an `release` angleichen, Instruktionszahlen zusätzlich zur Wallclock, Gate auf p99 und RSS im 2-vCPU/4-GB-Container.

### Reduktion und Aufräumen

- Newtype `CollectionName` in `contextra-types` als einzige Validierung (F-14).
- Fünf unerreichbare `unwrap_or_default()`-Stellen durch einen Helfer mit `Err` ersetzen, z. B. über `split_at_checked` (F-30).
- Atomic-Write auf einen Pfad zurückführen (F-31), Arch-Test auf `cargo_metadata` umstellen und auf `benchmarks/` und alle Abhängigkeitsarten erweitern (F-20, F-32).
- `contextra-infer-onnx` mit `exclude` und eigenem Lockfile baubar machen oder löschen; `load-dynamic` laut SPEC (F-21). Ollama-Verweise bereinigen.
- `deny.toml` aufräumen und die Fristen (2027-04-30, bincode) per Test erzwingen (F-28). `mutants-guarantees.toml` auf `store/src/erasure/` umstellen (F-29).
- KNOWLEDGE.md: tote Pfade korrigieren, Byte-Budget ergänzen (F-24).

## 6. Ausgeführte Läufe

| Lauf | Ergebnis |
| --- | --- |
| `cargo deny --locked check` | Exit 0, 2 Warnungen (F-28) |
| `cargo fmt --all --check` | Exit 0 |
| `cargo metadata` für `contextra-infer-onnx` | Exit 101 (F-21) |
| Fault-Suite `contextra-store` mit `fault-injection,test-hooks,legacy-wal-key` | **Läuft noch.** Zwischenstand: 354 von 700 PASS, 1 FAIL (F-26, root-Artefakt), 1 TIMEOUT (F-27). Kein Endergebnis, keine Aussage „grün“. Log: `/home/claude/ctx-logs/fault.log`, Zeile `EXIT=` am Ende. |
| Clippy `contextra-store` (Vorsitzung) | Exit 0, zwei Feature-Sätze |

## 7. Nicht geprüft

- Endergebnis der Fault-Suite und der `legacy`-Suite.
- Clippy, Tests und Loom für den gesamten Workspace.
- Benchmarks, Recall, Speicherbudgets auf schwacher Hardware (nur statisch; keine Messung).
- Ob die Features hinter den sechs `wal_spec_pending`-Tests inzwischen existieren (Lauf mit `--run-ignored only` steht aus).
- Hybrid-Pfad im Detail unterhalb von `hybrid_search_with_query_and_report_at` (Vektor-Signal, Graph-Pfad) und der Pfad `execute_with_scope`.
- Zwischenbericht-Aussagen F-25, F-31, F-32 und die Behauptungen zu K-001/K-002 sind übernommen, nicht erneut geprüft.
- HNSW-Persistenz, Crypto, Checkpoint, MCP-Eingabevalidierung über die Collection-Namen hinaus.

*Statisch analysiert; ausgeführt wurden nur die in Abschnitt 6 genannten Läufe.*
