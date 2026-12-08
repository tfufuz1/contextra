<!-- Teil von docs/ENTSCHEIDUNGEN.md (Rev. 13). Index: docs/ENTSCHEIDUNGEN.md. Nur diesen Teil lesen. -->
# Register Teil 7: Widerspruchsregister Rev. 13 (`W-39` …)

*Stand 08.12.2026 · Basis `HEAD ec076072c` · Fortsetzung von Teil 5 §3 (`W-1`…`W-38`). Jede Zeile nennt Fundstelle, Auflösung und die Entscheidung.*

## 1. Auftragshypothesen `AS-01` … `AS-16`

Der Auftrag nannte sie `S-01`…`S-16`. Umbenannt, weil `S-01`, `S-05`, `S-07` im Fehlerinventar schon Store-Befunde sind.

| ID | Hypothese (Kurzform) | Ergebnis am Code | W | Entscheidung |
| --- | --- | --- | --- | --- |
| `AS-01` | `contextra-ingest` ist kein Member und hängt nicht an `cli` | bestätigt und schlimmer: baut nicht, 12 Workspace-Abhängigkeiten fehlen, Metadaten `ring = "4"`, keine `types`-Kante | `W-39` | `D-139` |
| `AS-02` | SPEC-Kanten stimmen nicht mit Manifesten | bestätigt: `mvcc` bei `vector`/`engine`, `graph` in `engine` Pflicht, `crypto`/`sys` in `capabilities` für `engine` ungenutzt | `W-40` | `D-108` |
| `AS-03` | `bench`-Kanten falsch | bestätigt: `bench → rank` nicht erlaubt, SPEC nennt `bench → contextra`, Code nicht | `W-41` | `D-148` |
| `AS-04` | `capabilities`-Beschreibungen veraltet | bestätigt (sechs Crates) | `W-42` | `D-108`, Diff Teil 9 |
| `AS-05` | Verweise auf gelöschte Dateien | bestätigt: SPEC §2, §11, §8.4, §8.10, Register `D-77`-Gate, `README.md` | `W-43` | `D-106` |
| `AS-06` | Verweise auf nicht vorhandene Dokumente | bestätigt: `docs/concepts`, `architektur-neuentscheidung`, `archiv-extrakt`, `beratung`, `crate-coupling-report` | `W-44` | `D-119` |
| `AS-07` | Generierte Berichte im Repo | Nutzer hat beide Kopien unter `docs/` gelöscht (nicht committet); Kopie in `docs/research/archive/` ist Eingang von `R2` | `W-45` | `D-119` |
| `AS-08` | „0 offene Fachfragen“ und P0-Zahl stimmen nicht | bestätigt: `PA-35`…`PA-40` „keiner ist entschieden“; 22 P0-Zeilen, davon 11 erledigt; `D-104`/`D-105` fehlen in SPEC; SPEC §5.1 nennt `store_format` 5 | `W-46` | `D-111`, `D-116`, `D-117` |
| `AS-09` | `QueryScope` fehlt im Code | bestätigt: nur als Text im Arch-Gate; `D-71` und `D-100` tragen trotzdem „✔ Code“ | `W-47` | `D-107`, `D-140` |
| `AS-10` | Engine schreibt `__tx_intent:` | wörtlich widerlegt (`ST-28` erledigt; `__tx_intent` nur in Store-Ablehnung und Tests); echte Lücke: Engine ohne `submit_commit`/`PutManifest`/FCW, kein `CommitApplier` außer `NoopCommitApplier` | `W-48` | `D-115`, `D-118` |
| `AS-11` | `engine` enthält fremde Module | bestätigt: `chunker/`, `extraction/`, `decay_controller.rs`, `orchestration/`, `transaction/` | `W-49` | `D-140` |
| `AS-12` | `mcp` enthält Python-Paket | bestätigt: `python/contextra_mcp`, `python/tests`, `pyproject.toml` | `W-60` | `D-142` |
| `AS-13` | `gui` Member und `default-member`; `cli` hat 2 von 13 Befehlen | bestätigt | `W-51` | `D-143`, `D-144` |
| `AS-14` | Composition Root unklar | bestätigt: `cli → infer-http`, `contextra` darf es nicht | `W-52` | `D-141` |
| `AS-15` | `bincode` in `types`, `text`, `graph` | bestätigt (12 Dateien in `src`/Tests dieser drei Crates; 19 im Workspace) | `W-53` | `D-126`, `D-133`, `D-134` |
| `AS-16` | Research-Berichte widersprechen sich | bestätigt, Einzelauflösung `W-54` | `W-54` | `D-120`…`D-124` |

## 2. Widersprüche `W-39` …

| ID | Widerspruch | Fundstellen | Auflösung | Entscheidung |
| --- | --- | --- | --- | --- |
| `W-39` | Ingest „im Workspace“ vs. nicht baubar | SPEC §3.1; `Cargo.toml` `members`; `crates/contextra-ingest/Cargo.toml` (`ring = "4"`, 12× `workspace = true` ohne Eintrag) | WP `F0.6` | `D-139` |
| `W-40` | Kanten SPEC vs. Manifest | SPEC §3.1 Zeilen `vector`, `engine`; `crates/contextra-engine/Cargo.toml` | SPEC §3.1 neu aus Manifesten | `D-108` |
| `W-41` | `bench → rank` verboten, `tests/arch` ohne Eintrag | `capabilities.toml` `[crates.contextra-bench]`; `benchmarks/contextra-bench/Cargo.toml` | Diff Teil 9 | `D-146`, `D-148` |
| `W-42` | Beschreibungen veraltet (`engine` „Compute Pool ADR-N02“, `crypto` „Egress-Verschlüsselung“, `mcp` „Cloud Egress Gateway“, `store` „wal-v3-hmac“, `graph` „GraphRAG Community Detection“, `rank` „Isotonische Kalibrierung“) | `capabilities.toml` | Diff Teil 9 | `D-108` |
| `W-43` | `TASKS.md`, `AGENTS.md`, `scripts/verify.sh` genannt, existieren nicht | SPEC §2, §11, §8.4, §8.10; Register `D-77` Gate; `README.md` | ersetzt durch `PLAN.md`, `tools/cc/gate.sh` | `D-106` |
| `W-44` | Nicht vorhandene Dokumente als Quelle | SPEC §0, §2, §3.4; `D-62` | entfernt | `D-119` |
| `W-45` | Generierte Berichte | `docs/` (gelöscht), `docs/research/archive/` | nicht einchecken | `D-119` |
| `W-46` | „0 offene Fachfragen“ vs. sechs unentschiedene PA; SPEC `store_format` 5 vs. Code 6 | SPEC Kopf, §5.1; Register Teil 5 §2 | Messvorbehalte §10.6; Format 6 | `D-111`, `D-117` |
| `W-47` | „✔ Code“ ohne Code | `D-71`, `D-100`; `rg QueryScope crates` nur `tests/arch` | Statusmodell | `D-107` |
| `W-48` | Store V3/V4, Engine Altstand | `engine/src/transaction/`; `ports` `CommitApplier` nur `NoopCommitApplier` | `V3E` | `D-118` |
| `W-49` | Engine-Module gegen `D-64`/`D-46` | `engine/src/{chunker,extraction,decay_controller.rs,orchestration}` | Rückbau `F1.8` | `D-140` |
| `W-50` | LLM-Module in `infer-http` gegen `D-46`/`D-64` | `infer-http/src/{query_rewriter,importance,context_prefixer}.rs` | Rückbau `F1.8` | `D-138` |
| `W-51` | `gui` Member trotz „nicht 1.0“ | `Cargo.toml` `members`/`default-members` | Workspace-Ausschluss | `D-144` |
| `W-52` | Composition Root | `CLAUDE.md`; `cli/Cargo.toml` | `contextra` | `D-141` |
| `W-53` | `bincode` gegen R-7 | `types/src/{error,error_dto,lib}.rs`, `text/src/{posting_list,erasure}.rs`, `text/src/inverted/index_struct.rs`, `graph/src/{hyperedge,csr/graph_persist}.rs` | eigener Kodierer | `D-126`, `D-133`, `D-134` |
| `W-54` | Research untereinander (Einzelpunkte unten) | `R1`…`R6` | s. §3 | `D-120`…`D-124` |
| `W-55` | Register-Tabellen abgeschnitten: „`V0`-Testspezifikation Rev. 11“ und „Diagnoseplan Rev. 11“ haben nur Kopfzeile | Teil 4 §1h, Teil 5 | Inhalt nicht rekonstruierbar ohne Git-Historie; die Testnamen stehen in SPEC §11 `V0` und in `crates/contextra-store/PLAN.md` §11 | `D-115` |
| `W-56` | R-5 nennt `450 WAL_PTR_RWLOCK`, nicht `970 SNAPSHOT_REGISTRY` | SPEC R-5; `store/src/lsm/lock_order.rs` | R-5 = HEAD | `D-112` |
| `W-57` | SPEC „blockierend auf drei OS“ vs. `continue-on-error` | `.github/workflows/ci.yml:43,56` | Ziel `F0.5` | `D-113` |
| `W-58` | `WalHmac` noch im Code | `crypto/src/wal_crypto.rs`; `D-29` vs. `D-92` | entfernen | `D-131` |
| `W-59` | MCP-Tools im Code ≠ SPEC §8.8 | `mcp/src/sandbox.rs:365` (`contextra_cloud_query`), `mcp/src/tests.rs:950`; fehlend `recall`, `compact` | Rechte-Stufen | `D-142` |
| `W-60` | Python-Paket in `mcp` | `crates/contextra-mcp/python/`, `pyproject.toml` | entfernen | `D-142` |
| `W-61` | Migration in `D-37`/`D-49` vs. keine Migration `D-92` | Teil 2 `D-37`, `D-49` | `D-92` gilt | `D-111` |
| `W-62` | `tokio::join!` (`D-35`) vs. `rayon::join` (`D-72`) | Teil 2, Teil 3 | `D-72` gilt | `D-127` |
| `W-63` | Bench `overflow-checks = false` (`D-36`) vs. `true` (`D-87`); Code erbt `true` | Teil 2, Teil 3; `Cargo.toml` `[profile.bench]` | `D-87` gilt | `D-148` |
| `W-64` | Sandbox verworfen (`D-61`) vs. Linux-Sandbox (`E-57`) | Teil 2, Teil 5 | Worker mit Limits, keine Sandbox in 1.0 | `D-139` |
| `W-65` | HTML in SPEC §7.2 vs. „nach 1.0“ in §11 | SPEC Teil 4, Teil 5 | nach 1.0 | `D-139` |
| `W-66` | Zufallsbegrenzer je Anfrage (`E-57`) zerstört Prefix-Cache von `StableFirst` | SPEC §8.6; `R2` Z6 | deterministischer Marker | `D-123` |
| `W-67` | Inventar `AU-F10` „LICENSE fehlt“ ist falsch | `LICENSE-APACHE`, `LICENSE-MIT` im Wurzelverzeichnis | Zeile geschlossen | `D-116` |
| `W-68` | `AU-S02` doppelt vergeben (positiver Befund und Passphrase als `String`) | `docs/fehlerinventar.md` | zweite Verwendung heißt `AU-S02b` | `D-131` |
| `W-69` | Inventar-Nachträge ohne Tabellenform (`ST-38`, `AU-S02`, `DEP-01`, `ST-39`, `FL-01`) | `docs/fehlerinventar.md` §4 | in Tabelle „Rev. 13“ übernommen | `D-116` |
| `W-70` | `store/src/lib.rs` beschreibt HMAC und `mvcc` | Modul-Doku | Doku-Korrektur in `V3R` | `D-136` |
| `W-71` | `graph` enthält `community/`, `percolation`, `path_rag` trotz `D-33`/`D-64` „Nein“ | `crates/contextra-graph/src/` | Rückbau `F1.7` | `D-134` |
| `W-72` | Inventar verweist auf Store-Plan „S1…S7 / Zielentwurf A…H“ ohne Dokument | `docs/fehlerinventar.md` | ersetzt durch `crates/contextra-store/PLAN.md` | `D-106` |
| `W-73` | `checkpoint` mit eigenem `sync_all` und Testartefakten im Crate-Wurzelverzeichnis | `checkpoint/src/hardlink_cloner.rs` (3 Stellen); `crates/contextra-checkpoint/*_orphaned_checkpoints.json` | Rückbau `F1.5` | `D-137` |
| `W-74` | `tools/zero_panic_analyzer.py` existiert, `D-85` ersetzt ihn | `tools/` | entfernen `F0.5` | `D-119` |
| `W-75` | `README.md` verweist auf `TASKS.md`, nennt ONNX-Adapter (`E-52` entfernt) und „Phase R4“ | `README.md` | korrigiert | `D-106` |
| `W-76` | Feature `docid-128` beruft sich auf „ADR-082“ (kein Registereintrag) | `types/src/types/domain/ids.rs:165` | Feature entfällt | `D-126` |
| `W-77` | `engine/orchestration` ist ein Workflow-Automat (Nicht-Ziel „kein Agenten-Framework“) | `engine/src/orchestration/mod.rs:1` | entfernen | `D-140` |
| `W-78` | Ingest-Metadaten Ring 4 vs. SPEC/`capabilities` Ring 2 | `crates/contextra-ingest/Cargo.toml` | Ring 2 | `D-139` |
| `W-79` | Auftrag verlangt Arbeitsbranch; Projektregel des Nutzers: keine Branches, Arbeit auf `main`, kein Push | Auftrag §8; Nutzer-Memory | Commits auf `main`, kein Push | – (Prozess) |

## 3. Auflösung der Research-Widersprüche (`W-54`)

| Thema | Positionen | Entscheidung |
| --- | --- | --- |
| Fusion | `R2` Z1+Z2 (ScoreNormalized, Router) · `R3` (CC oder RRF k=10, kein Router) · `R4`, `R5`, `R6` (CC) · Bestand RRF k=60 | RRF bleibt bis Messung `E-F1`, CC einziger Kandidat, kein Router (`D-120`) |
| Graph | `R3` auslagern · `R1` bedingt behalten · `R2` Router-gesteuert · Bestand Feature aus | zurückstellen nach 1.0 (`D-134`) |
| HNSW-Löschung | `R1` DiskANN-Reparatur · `R3` feste Schwelle 10–20 % + Neuaufbau · `R6` 30–50 % · Bestand Partial-Rebuild | Reparatur + Neuaufbau ab 20 % (Ziel), Partial-Rebuild entfernt (`D-122`) |
| Flat-Schwelle | `R1`, `R4` ungemessen, Crossover eher 5–10k | Ziel 20 000, Messung `E-V1` (`D-122`) |
| SIEVE-Cache | `R1` widersprüchlich · `R5` S3-FIFO | SIEVE bleibt, `E-S1` (`D-124`) |
| Statistiktest | `R3` t-Test/Permutation · `R2` Bootstrap · `R4` Wilcoxon | gepaarter t-Test + BH-FDR (`D-121`) |
| Goldset-Größe | `R2` 640–800 · `R3` 450 · `R5` ≥ 300 · `R4` 200–440 | 450 + 60 (`D-121`) |
| RaBitQ | `R4`, `R5`, `R6` zurückholen (bedingt) · `R2` verworfen | zurückgestellt mit Auslöser (`D-124`) |
| Krypto-Shredding | `R4`, `R6` nötig für SSD · `R2`, `D-61` verworfen | verworfen, Garantiegrenze präzisiert (`D-125`) |
| Chunkgröße | SPEC §7.3 300 Wörter · `R5` 120–200 Wörter | 300 Wörter bleibt Ziel, Messung in `F2.5` (`D-139`) |
| Token-Schätzung | SPEC 3,6 · `R4` 3,0 · `R3` Tokenizer-Port | 3,0 konfigurierbar, `E-P1` (`D-123`) |
| Packer-Marker | `E-57` Zufall je Anfrage · `R2` Z6 präfixstabil | deterministisch und geheim (`D-123`) |
| Reranker | `R3` E4 testen · `R4` nur optional · `R6` ≤ 33M ONNX · `E-52` ONNX entfernt | HTTP-Rerank hinter Feature, Default aus (`D-124`, `D-138`) |
| SPLADE | `R4` optional · `R3` streichen | verworfen (`D-124`) |

## 4. Rot-Team-Befunde `W-80` … `W-129`

Fünf Kategorien × zehn Szenarien. „Behoben“ heißt: Entscheidung, SPEC-Text oder `PLAN.md`-Schritt angepasst; „Grenze“ heißt: bewusst nicht abgedeckt und in SPEC §5.5 bzw. §7 benannt.

### 4.1 Widersprüche in Rev. 13 selbst

| ID | Befund | Ergebnis |
| --- | --- | --- |
| `W-80` | `install_key` (`D-123`) liegt in `keys.hdr`, aber unverschlüsselte Stores haben kein `keys.hdr` | behoben: eigene Datei `install.key` (32 B, `write_atomic`, Rechte 0600 bzw. Windows-ACL); in `D-111`-Formatliste aufgenommen (SPEC §5.1) |
| `W-81` | Filterplan `σ·N ≤ 4096` (Bestand §8.2) vs. `allowed ≤ flat_threshold` (`D-122`) | behoben: SPEC §8.2 nennt nur noch `D-122` |
| `W-82` | `INVALID ⇒ FAIL` (`D-38`) vs. „unter N = 450 blockiert nur `F4.1`“ (`D-121`) | behoben: Eval-Gate ist kein PR-Gate; `INVALID` blockiert die Freigabe |
| `W-83` | Worker-Frames JSON (`D-139`) vs. `DEP-01` (`serde_json`-Advisories) | behoben: `F1.5` hebt `serde_json` auf eine Version ohne Advisory; Gate `cargo deny` |
| `W-84` | `compact` unter `--allow-erase` (`D-142`) vs. SPEC §8.8 („nur Lösch-Tools“) | behoben: SPEC §8.8 übernimmt die drei Stufen; `compact` löst physisches Entfernen aus (`D-95`) |
| `W-85` | Feature `http-embeddings` Default an in `contextra` vs. R-7 „schwere Abhängigkeiten hinter Features“ | kein Widerspruch: Feature abschaltbar; `reqwest` liegt in Ring 2 |
| `W-86` | `graph` bleibt Member, `gui` nicht | kein Widerspruch: `graph` zieht keine Advisory-Abhängigkeit; begründet in `D-134`/`D-144` |
| `W-87` | `ErrorClass::Conflict` setzt eine FCW-Konfliktvariante voraus | behoben: `crates/contextra-types/PLAN.md` Schritt 1 ordnet die vorhandenen Varianten zu, keine neue Variante |
| `W-88` | `D-109` behält `checkpoint`, `D-77` absorbiert es | behoben: Supersede-Hinweis an `D-77` |
| `W-89` | SPEC §10.4 `E2E-0` „drei OS“ in `F0.4`, CI blockiert erst ab `F0.5` | behoben: Gate `F0.4` = Linux; drei OS ab `F0.5` (SPEC §11) |

### 4.2 Lücken

| ID | Befund | Ergebnis |
| --- | --- | --- |
| `W-90` | Sicherung länger als `max_pin_age` (60 s) endet mit `SnapshotExpired` | behoben: Sicherung nutzt eine Datei-Lease statt Lese-Pin; Lease zählt in `doctor`, Dateien unter Lease sind für `erase` `Pending` (`crates/contextra-checkpoint/PLAN.md` §5) |
| `W-91` | Collection löschen und Namen neu vergeben | abgedeckt: neue `GenerationId`, Schlüssel mit `:g:` (`D-105`); Zustandsmatrix Teil 8 §2.10 |
| `W-92` | Passphrasenwechsel ohne Absturzregel | behoben: nur KEK neu, DEK bleibt; `keys.hdr` per `write_atomic`; Crash-Test (`crates/contextra-crypto/PLAN.md` Schritt 4) |
| `W-93` | Modellwechsel/`reembed` ohne Regel für alte Vektoren | behoben: neue Vektorsicht unter neuem Fingerprint, Umschalten atomar per Commit, alte Sicht über Löschkette (`crates/contextra-engine/PLAN.md` Schritt 9) |
| `W-94` | Ingest-Wiederaufnahme ohne Fortschrittsdefinition | abgedeckt: ein Commit je Dokument, Fortschritt = Manifest mit `content_hash`; `E2E-3` |
| `W-95` | Logs ohne Gate für Inhalte | behoben: Test in `mcp`/`cli` (Fehlermeldungen mit Kanarienwort ⇒ kein Treffer) (`D-125`) |
| `W-96` | Cloud-Sync-Ordner nur über Pfadmuster | behoben: echte FS-Erkennung + Pfadmuster als zweite Stufe (`D-129`) |
| `W-97` | Quarantäne-Datei und Sicherung | behoben: Sicherung kopiert keine Quarantäne-Dateien; `doctor` meldet sie |
| `W-98` | Ressourcenbudget für Worker-Prozess fehlt | behoben: Worker-Speicherlimit 512 MiB (Ziel), Zeitlimit 60 s je Datei (`D-139`) |
| `W-99` | Kein Gate für Fassadengröße | behoben: Arch-Gate `pub fn` ≤ 20 (`D-141`) |

### 4.3 Unmögliche oder unprüfbare Gates

| ID | Befund | Ergebnis |
| --- | --- | --- |
| `W-100` | Kaltstart ≤ 1 s bei 100k Chunks vor `V4` (Indizes werden beim Öffnen neu gebaut) | behoben: Gate gilt ab `V4` (SPEC §10.2) |
| `W-101` | Recall auf echten Embeddings braucht Embedder in CI | behoben: eingefrorene Fixture 5 000 × 384 f16 (≈ 3,75 MiB) in CI; volle Messung nur auf R1 |
| `W-102` | Goldset N = 450 braucht menschliche Arbeit | Grenze: Nutzerfrage im Abschlussbericht; Rückfall `D-121` |
| `W-103` | Query-p99 während Compaction auf geteilten CI-Runnern | abgedeckt: nur R1 (`D-38`) |
| `W-104` | `strace -c`-Gate nur Linux | abgedeckt: Gate ist Linux-only markiert |
| `W-105` | `docs_consistency` „kein ‚offen‘“ träfe „offene Pins“ | behoben: Phrasenliste („TBD“, „später klären“, „noch offen“, „offene Frage“) |
| `W-106` | AVX-512-Gate auf R1 nicht messbar | behoben: Default aus bis Messung auf fremdem Gerät (`D-130`) |
| `W-107` | `E2E-2` braucht Ollama-Attrappe | abgedeckt: `tests/e2e` startet einen lokalen HTTP-Stub (`FakeOllama` in `tests/e2e/src/lib.rs:300`) |
| `W-108` | Argon2id ≤ 1 s gilt nur für R1 | abgedeckt: absolute Werte nur auf R1 (`D-38`) |
| `W-109` | „0 Advisory-Ausnahmen ab `F1.5`“ solange `gui` Member ist | behoben: `F1.9` vor `F1.5` |

### 4.4 Unklarer Besitz

| ID | Fähigkeit | Besitzer (genau einer) |
| --- | --- | --- |
| `W-110` | Chunker | `contextra-ingest` (`D-139`) |
| `W-111` | Provider-Fabrik | `contextra-infer-http`, aufgerufen von `contextra` (`D-138`, `D-141`) |
| `W-112` | Modell-Fingerprint | Typ `contextra-types::ModelFingerprint`, Berechnung `contextra-infer-http` |
| `W-113` | `QueryScope` | `contextra-engine` (`D-140`) |
| `W-114` | Ersetzungen (`supersedes`) | `contextra-engine`, nicht `graph` (`D-134`) |
| `W-115` | `ProvenanceRecord` | `contextra-types` (`D-77`, `D-135`) |
| `W-116` | Lösch-Scanner (`D-102`) | `contextra-store/src/erasure` für alle Dateien des Datenverzeichnisses; Positivkontroll-Fixtures `contextra-testkit` |
| `W-117` | Crash-Matrix | `contextra-testkit` (`D-145`) |
| `W-118` | `install_key` | `contextra-crypto` (`D-123`) |
| `W-119` | Durable Write | `contextra-sys` (`D-109`, `D-129`) |

### 4.5 Datenverlust- und Sicherheitsszenarien

| ID | Szenario | Ergebnis |
| --- | --- | --- |
| `W-120` | ACL-Umgehung über BM25-Statistik (Dokumenthäufigkeit verrät unsichtbare Dokumente) | behoben: Statistik über `allowed` (`D-100`, `D-133`); Property-Test in `F2.4` |
| `W-121` | ACL-Umgehung über `get`/`explain` per ID | behoben: auch Direktzugriffe laufen durch `QueryScope`; Test in `crates/contextra-engine/PLAN.md` Schritt 6 |
| `W-122` | Rückschluss über Ersetzung (Fehlen der alten Fassung verrät neue) | Grenze: SPEC §8.5 Regel 3 benennt es ausdrücklich |
| `W-123` | Löschnachweis ohne Positivkontrolle meldet „sauber“, weil der Scanner nichts findet | abgedeckt: `D-102`, `T-SCAN-1` in `V0` |
| `W-124` | Präpariertes PDF nutzt Parserfehler im Worker | Grenze: Worker isoliert Abstürze, nicht Exploits; Worker erhält Dateibytes über stdin, keinen Pfad des Datenverzeichnisses; Sandbox nach 1.0 (SPEC §7.3) |
| `W-125` | Passphrase oder Schlüssel in Logs/`Debug` | behoben: `R-2`-Typliste, `SecretString` (`D-131`), Test `D-125` |
| `W-126` | Core-Dump mit Schlüsselmaterial | Grenze: nur Diagnose in `doctor` (`E-57`); kein `mlock` (`D-29`) |
| `W-127` | Prompt-Injection imitiert Blockmarker | behoben: geheimer, inhaltsabhängiger Marker (`D-123`); Taint-Ausschluss bleibt |
| `W-128` | Entfernter Embedding-Endpunkt erhält Dokumente unbemerkt | behoben: nur Loopback ohne Freigabe (`D-125`) |
| `W-129` | Absturz zwischen Kürzen der Reserve und Neuschreiben bei vollem Datenträger | abgedeckt: Crash-Test SPEC §10.3 (`D-98`) |

## 5. Nachträge beim Schreiben der `PLAN.md`

| ID | Widerspruch | Fundstellen | Auflösung | Entscheidung |
| --- | --- | --- | --- | --- |
| `W-130` | SPEC §3.2 und `D-77`/`D-84` nennen den Umzug `vector/persistence/durable.rs` → `sys` als offen; die Datei liegt bereits in `crates/contextra-sys/src/durable.rs` | `rg --files crates | rg durable` | als erledigt markiert | `D-109`, `D-129` |
| `W-131` | `ports/src/report_signer.rs` beschreibt signierte Berichte („D-130, F.10“ aus fremdem Namensraum); signierte Löschbeweise sind Nicht-Ziel; `D-130` ist hier `simd` | `crates/contextra-ports/src/report_signer.rs:1-5` | Port entfällt in `F1.8` | `D-127` |
| `W-132` | `contextra/src/query_rewriter.rs` und `contextra/src/agent_memory.rs`: LLM-Multi-Step-Rewriter in der Fassade | `crates/contextra/src/query_rewriter.rs:1` | Rewriter entfällt in `F1.8`; `agent_memory` wird an der 20-Methoden-Grenze gemessen | `D-141` |
| `W-133` | `crates/contextra-store/capabilities.fragment.toml` ist eine zweite Kantenquelle neben `capabilities.toml` | Crate-Wurzel `store` | Datei entfällt in `V3R` | `D-108` |
| `W-134` | Befundzuordnung der Erstfassung `D-116` (`ST-13` → `V3R`, `BX-03` → `F0.2`, `BX-02`/`BX-09` → `F0.4`) passte nicht zu den Befundtexten | `docs/fehlerinventar.md` Zeilen `ST-13`, `BX-03`, `BX-02`, `BX-09` | korrigiert in `D-116` | `D-116` |
| `W-135` | Register Teil 3 nutzt `E-1`, `E-7`, `E-9`, `E-10` als Kennungen eines Reviews; im Register sind `E-xx` Errata (Teil 5 §1e) | `docs/entscheidungen/03-d66-d87.md:134,191` | Namensraum-Kollision dokumentiert; `tools/docs_consistency.py` führt sie als `FREMD_IDS` | `D-106` |
| `W-136` | Baseline am HEAD: `contextra-vector` Test `deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes` rot (Verhältnis 1,88 statt ≤ 1,5) unter Volllast des Workspace-Testlaufs | `crates/contextra-vector/tests/deleted_nodes_lock_contention.rs:198` | Zeitmessung in einem Funktionstest (`AU-T01`, `PA-38`); Ersatz durch ABBA-Messung in `contextra-bench` (`F3.4`), bis dahin Lauf in Gruppe `heavy` | `D-117` |
| `W-137` | SPEC §11 (Erstfassung v5.0) führte `V2` als erledigt; `seq_log` und `compact_seq_log` stehen am HEAD noch in 9 Dateien von `contextra-vector` | `rg -l seq_log crates` | Vektor-Teil von `V2` in `V1` (`crates/contextra-vector/PLAN.md` Schritt 2); SPEC §11 korrigiert | `D-115` |
