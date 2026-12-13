<!-- Teil von docs/ENTSCHEIDUNGEN.md (Rev. 13). Index: docs/ENTSCHEIDUNGEN.md. Nur diesen Teil lesen. -->
# Register Teil 6: Rev. 13, finale Projektentscheidung (`D-106` … `D-148`)

*Stand 08.12.2026 · Basis `HEAD ec076072c` (Arbeitsbaum mit zwei vom Nutzer gelöschten, nicht committeten Dateien `docs/CONTEXTRA_INTERFACE_SPECIFICATION*.md`) · Normtext: `docs/SPEC.md` MSA v5.0 · Widersprüche: [`07-rev13-widerspruchsregister.md`](07-rev13-widerspruchsregister.md) · Abdeckung und Bericht: [`08-rev13-abdeckung-und-bericht.md`](08-rev13-abdeckung-und-bericht.md) · Kantenänderungen: [`09-capabilities-diff.md`](09-capabilities-diff.md)*

## Lesehilfe

**Form.** Jeder Eintrag hat: Geltungsbereich, Entscheidung, Ersetzt/präzisiert, Begründung (Code-Fundstelle, Research-Fundstelle mit Evidenzgrad, Befund-IDs), verworfene Alternativen, Gate und Rückfall, Reversibilität, Auswirkung auf Arbeitspakete (WP, SPEC §11) und `PLAN.md`.

**Evidenzgrade (Research).** `A` belegt und repliziert · `B` plausibel, peer-reviewed oder mehrfach gestützt · `C` einzelne Quelle (meist Preprint 2026) · `D` Herstellerangabe. Die Berichte vergeben eigene Grade; hier gilt die eigene Bewertung. Die Kürzel der Berichte:

| Kürzel | Datei unter `docs/research/` |
| --- | --- |
| `R1` | `Forschungsbericht_Contextra.md` |
| `R2` | `Contextra_ Rückholung verworfener Algorithmen.md` |
| `R3` | `arXiv-Evidenz_ Hybrid-Retrieval und Agentengedächtnis.md` |
| `R4` | `Evidenzbericht Retrieval-Engine (arXiv).md` |
| `R5` | `Technische Literaturanalyse und Architekturempfehlungen für Contextra.md` |
| `R6` | `literature_review_contextra.md` |

**Statusmarker (`D-107`).** Jede Entscheidung trägt vier Marker: `E` entschieden · `C` im Code vorhanden · `T` durch Test belegt · `M` durch Messung belegt. `✔` = ja, `✗` = nein, `◐` = teilweise. Ein `✔` bei `C`, `T` oder `M` nennt die Fundstelle.

**Begriffe.** *Gate:* eine automatische Prüfung, die rot wird, wenn eine Zusage nicht erfüllt ist. *Rot-Probe:* das Gate einmal absichtlich brechen, um zu zeigen, dass es anschlägt. *Ziel:* ein Wert ohne Messung; er wird erst durch eine Messung auf R1 zum *Messwert*.

---

## 1k. Globale Entscheidungen

### D-106 Rangfolge v5.0, `PLAN.md` je Crate, ein Ort je Aussage (SPEC §2, `CLAUDE.md`)

`E ✔ · C ✗ · T ◐ (tools/docs_consistency.py) · M –`

- **Entscheidung.** Rangfolge bei Widerspruch: 1 `docs/SPEC.md` · 2 Register `docs/ENTSCHEIDUNGEN.md` · 3 `capabilities.toml` · 4 `PLAN.md` des Crates · 5 Code am HEAD mit grünen Tests · 6 `API.md`/`README.md` der Crates (generiert bzw. beschreibend) · 7 informativ (`docs/research/`, Archiv). Normtext steht nur in der SPEC, Herleitung nur im Register, Crate-Umsetzung nur in der `PLAN.md`. Eine `PLAN.md` verweist auf SPEC und Register und wiederholt keinen Normtext; widerspricht sie der SPEC, gilt die SPEC und die `PLAN.md` ist fehlerhaft.
- **Ersetzt/präzisiert.** SPEC §2 (MSA v4.4, Rang 4 Code, Rang 5 Crate-Doku `AGENTS/TASKS/PLAN/SPEC/API.md`, `TASKS.md`); `D-62` (Gate „WP in `TASKS.md`“).
- **Begründung.** `TASKS.md`, `AGENTS.md`, `scripts/verify.sh` gibt es nicht mehr (`W-43`); SPEC §11 verweist trotzdem auf `TASKS.md`. Ohne Crate-Plan fehlt die Ebene, auf der ein Coding-Agent ohne Rückfrage anfangen kann. Code steht unter dem Plan, weil der HEAD ein Übergangsstand ist (SPEC §6.9).
- **Verworfen.** Ein zentraler `TASKS.md`: wird zu groß und veraltet als Ganzes. Code über Plan: würde Übergangszustände normativ machen.
- **Gate / Rückfall.** `python3 tools/docs_consistency.py` prüft: jedes Crate, `tests/arch`, `tests/e2e`, `benchmarks/contextra-bench` hat `PLAN.md` mit 15 Pflichtüberschriften; keine veralteten Dateinamen außerhalb von Supersede-Hinweisen. Rückfall: keiner nötig, das Gate läuft lokal.
- **Reversibilität.** leicht.
- **Auswirkung.** Alle `PLAN.md`; `CLAUDE.md`; WP `F0.5` nimmt das Skript in die CI auf.

### D-107 Vier Statusmarker statt „vorhanden“ (SPEC §3.1, Register, alle `PLAN.md`)

`E ✔ · C – · T ◐ (docs_consistency prüft Spaltenkopf) · M –`

- **Entscheidung.** Die Status-Spalte in SPEC §3.1, jeder Registereintrag ab `D-106` und jede Fähigkeitstabelle in `PLAN.md` §3 tragen die vier Marker `E`/`C`/`T`/`M`. Ältere Marker (`◆ ✔ Code ✔ Lauf`) bleiben stehen; `08-rev13-abdeckung-und-bericht.md` §4 überträgt sie für `D-79`…`D-105` in das neue Schema.
- **Ersetzt/präzisiert.** Status-Spalte SPEC §3.1 v4.4 („vorhanden“).
- **Begründung.** `D-100` trägt „✔ Code“, aber den Typ `QueryScope` gibt es im Code nicht (nur als Text im Arch-Gate, `W-47`). Ein Marker „vorhanden“ vermischt Entscheidung, Code, Test und Messung.
- **Verworfen.** Freitext-Status: nicht prüfbar.
- **Gate / Rückfall.** `docs_consistency.py` prüft, dass SPEC §3.1 die Spalten `E C T M` hat. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** SPEC §3.1, alle `PLAN.md` §3.

### D-108 Ring- und Klassenmodell bestätigt; Kanten folgen den Manifesten; Aufnahmekriterien erweitert (SPEC §3.1, §3.3, `capabilities.toml`)

`E ✔ · C ◐ · T ◐ (tests/arch capabilities_kanten_gelten) · M –`

- **Entscheidung.** Ringe 0–4 und T sowie Klassen A (austauschbarer Baustein), B (Fundament mit Format- oder Typvertrag), C (Komposition) bleiben. SPEC §3.1 nennt je Crate die Kanten aus `Cargo.toml` am HEAD und daneben die Zielkanten; `capabilities.toml` wird nach `09-capabilities-diff.md` im WP `F0.5` angeglichen. §3.3 bekommt zwei weitere Aufnahmekriterien: (7) `PLAN.md` mit 15 Pflichtüberschriften; (8) das Crate ist Workspace-Member und baut mit `--locked`.
- **Ersetzt/präzisiert.** SPEC §3.1 Kantenspalte v4.4 (nennt `mvcc` bei `vector` und `engine`, `contextra` bei `bench`); `D-50` (Ingest „im Workspace“).
- **Begründung.** SPEC §3.1 nennt Kanten, die es nicht gibt (`W-40`, `W-41`); `contextra-ingest` steht in SPEC und `capabilities.toml`, ist aber kein Member und baut nicht (`W-39`). Kriterium (8) hätte das verhindert.
- **Verworfen.** `capabilities.toml` jetzt ändern: im Auftrag untersagt; Diff-Dokument statt Änderung. Klassen abschaffen: Klasse B markiert genau die Crates mit Formatvertrag, das ist für Reviews nützlich.
- **Gate / Rückfall.** `tests/arch` (`capabilities_kanten_gelten`) nach Übernahme des Diffs; `docs_consistency.py` vergleicht SPEC §3.1 mit Manifesten und Diff. Rückfall: Kante bleibt verboten, Code wird angepasst.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F0.5` (Diff übernehmen), `F0.6` (Ingest).

### D-109 Crate-Schnitt 1.0: `rank` → `engine`, `sync` → `store`, `durable.rs` → `sys`; `checkpoint` bleibt eigenes Crate (SPEC §3.2)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** `contextra-rank` wird Modul `engine/src/search/fusion/` (WP `V1`). `contextra-sync` wird `store/src/sync.rs` (WP `V3R`), denn `store` ist der einzige Nutzer (`Cargo.toml`-Kanten am HEAD). `vector/src/persistence/durable.rs` liegt bereits in `contextra-sys/src/durable.rs` (`W-130`). `contextra-checkpoint` bleibt eigenes Crate in Ring 1; es nutzt für jedes dauerhafte Schreiben ausschließlich `contextra-sys` (keine eigenen `sync_all`-Aufrufe) und verliert den `hardlink_cloner`.
- **Ersetzt/präzisiert.** `D-77` (Teil „`contextra-checkpoint` → `store/src/checkpoint/` als Hardlink-Klon“) — ersetzt; SPEC §3.2 Nr. 1a (Teil `checkpoint`); übrige Teile von `D-77` sowie `D-27`, `D-82`, `D-84` bestätigt.
- **Begründung.** `checkpoint` hängt nur von `ports` und `types` ab und hat eine klare Grenze (Sicherungsformat); im `store` würde es 5 435 Zeilen in das größte Crate (37 982 Zeilen `src`) tragen, während dort der Umbau läuft. `D-77` plante den Checkpoint als Hardlink-Klon im Store; das bringt einen zweiten Durable-Write-Pfad: `checkpoint/src/hardlink_cloner.rs` ruft selbst `sync_all` (3 Stellen). Der wird entfernt; damit entfällt der Grund für die Absorption. Hardlinks sind zudem unter NTFS auf 1 023 je Datei begrenzt (laut `R3` §C Streichliste, Grad C).
- **Verworfen.** Absorption jetzt: großes Risiko während `V3E`. `sync` als Crate behalten: ein Crate mit einem Nutzer und 103 Zeilen kostet mehr, als es trennt.
- **Gate / Rückfall.** `tests/arch` neues Gate „kein `sync_all`/`sync_data` außerhalb `contextra-sys`“ (Ausnahmeliste nur sinkend). Rückfall: scheitert die Umstellung von `checkpoint` auf `sys`, wird `checkpoint` doch nach `D-77` absorbiert.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `V1`, `V3R`, `V4`, `F1.5`; `PLAN.md` von `rank`, `sync`, `store`, `sys`, `vector`, `checkpoint`.

### D-110 Fehlerklassen über `ContextraError::class()` (SPEC §4 R-6, §8.8)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** `contextra-types` erhält `enum ErrorClass { Input, NotFound, Conflict, Overloaded, Degraded, Expired, Integrity, OutcomeUnknown, Internal }` und `ContextraError::class(&self) -> ErrorClass` als vollständiges `match` ohne Wildcard. Keine neue Fehlervariante. MCP und CLI leiten aus der Klasse Exit-Code, Wiederholbarkeit und den „nächsten Schritt“ ab. Zuordnung: `Overloaded` → `Overloaded` (wiederholbar), `SnapshotExpired` → `Expired`, `ReadOnlyDegraded` → `Degraded`, `Poisoned`/`WalCorruption`/`WalApplyFailed`/`UnsupportedStoreVersion`/`WalTailAmbiguous` → `Integrity`, `DurabilityOutcomeUnknown` → `OutcomeUnknown`, FCW-Konflikt → `Conflict`.
- **Ersetzt/präzisiert.** R-6 (nur Variantenliste); SPEC §8.8 („Fehler sind für LLMs lesbar“).
- **Begründung.** SPEC §8.8 verlangt „Code, Ursache, nächster Schritt“, ohne Taxonomie. Eine Funktion mit vollständigem `match` zwingt bei jeder neuen Variante zur Einordnung (Compiler-Fehler statt Vergessen).
- **Verworfen.** Fehlertypen je Crate: würde `≤ 24 B` und die Fassade sprengen. String-Codes: nicht prüfbar.
- **Gate / Rückfall.** Unit-Test je Variante; Arch-Gate: kein `_ =>` in `class()`. Rückfall: keiner.
- **Reversibilität.** mittel (öffentliche API).
- **Auswirkung.** WP `F1.3`; `PLAN.md` von `types`, `mcp`, `cli`.

### D-111 Formatstand 1.0 = `store_format` 6 (SPEC §5.1, §6; `D-92`, `D-104`, `D-105`)

`E ✔ · C ✔ (store/src/lsm/catalog_state.rs, record.rs) · T ◐ (s2_live_state_equals_replay_state, st10_record_key_separates_generations) · M ✗`

- **Entscheidung.** Das Plattenformat für 1.0 ist `store_format` 6 mit: `MFW5`-WAL-Frames, Aktor-Snapshot `ACT6`, Datensatzschlüssel `t:{tenant}:c:{col_id}:g:{gen}:r:{slot_be32}`, Manifestschlüssel `t:{tenant}:c:{col_id}:dm:{doc_key}`, Generationswert `gen_le64 ‖ next_slot_le32`, SSTable V5, `keys.hdr` (Argon2id, `D-63`), `install.key` (32 Zufallsbytes, Rechte nur Eigentümer; `D-123`, `W-80`). Bis zur Freigabe 1.0 erhöht jede Formatänderung `store_format` und lehnt Altbestände mit `UnsupportedStoreVersion` ab (`D-92`). Ab 1.0 braucht jede Formatänderung eine Migration mit Crash-Test.
- **Ersetzt/präzisiert.** SPEC §5.1 („`store_format` 5“) — ersetzt; `D-104`/`D-105` werden in die SPEC übernommen (vorher nur Register, `W-46`).
- **Begründung.** Der Code nutzt bereits den Schlüssel mit `:g:` (`D-105`); SPEC nannte noch Format 5. Eine Liste aller Formate an einem Ort verhindert stille Änderungen.
- **Verworfen.** Migration schon vor 1.0: verdoppelt Testaufwand ohne Bestandsdaten (`D-92`).
- **Gate / Rückfall.** Ablehnungs-Fixtures für Format 5 und älter (`UnsupportedStoreVersion`, Verzeichnis bitgleich); Golden-Fixture für Format 6 je Formatbestandteil (WP `V0`). Rückfall: keiner; Format bleibt.
- **Reversibilität.** schwer.
- **Auswirkung.** SPEC §5.1, §6; WP `V0`; `PLAN.md` `store`, `crypto`, `engine`.

### D-112 Lock-Ordnung R-5 = Liste am HEAD (SPEC §4 R-5)

`E ✔ · C ✔ (store/src/lsm/lock_order.rs) · T ◐ (debug_assertions-Prüfung) · M –`

- **Entscheidung.** R-5 nennt die Ränge aus `store/src/lsm/lock_order.rs`: `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 950 BLOCK_CACHE → 960 ERASURE_GATE → 970 SNAPSHOT_REGISTRY`. Neue Locks bekommen einen Rang im selben PR in Datei und SPEC.
- **Ersetzt/präzisiert.** R-5 v4.4 (Übergangs- und Zielliste mit `450 WAL_PTR_RWLOCK`, ohne `970`).
- **Begründung.** Die Zielliste ist erreicht; `WAL_PTR_RWLOCK` existiert nicht mehr, `SNAPSHOT_REGISTRY` fehlte (`W-56`).
- **Verworfen.** Zwei Listen (Übergang/Ziel): Ursache des Widerspruchs.
- **Gate / Rückfall.** `docs_consistency.py` vergleicht die Rangnamen in R-5 mit `lock_order.rs`. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** `PLAN.md` `store`.

### D-113 Plattformen bestätigt; CI blockiert auf drei Betriebssystemen ab `F0.5` (SPEC §9.2, §10.1)

`E ✔ · C ◐ (.github/workflows/ci.yml: Matrix vorhanden, continue-on-error für macOS/Windows) · T ✗ · M –`

- **Entscheidung.** Tier 1 bleibt nach `D-57`. Bis `F0.5` blockiert nur Linux; ab `F0.5` entfällt `continue-on-error` für macOS und Windows. Vorher rote Tests auf macOS/Windows werden in `F0.5` behoben, nicht ignoriert.
- **Ersetzt/präzisiert.** SPEC §10.1 („blockierend auf drei OS“ als Ist-Aussage) — korrigiert auf Ziel mit Termin.
- **Begründung.** `ci.yml` Zeilen 43 und 56: `continue-on-error: ${{ matrix.os != 'ubuntu-latest' }}`. Die SPEC behauptete einen Ist-Zustand, der nicht gilt (`W-57`).
- **Verworfen.** Tier 1 auf Linux reduzieren: Zielgruppe nutzt Windows-Büro-Rechner (`D-46`).
- **Gate / Rückfall.** CI-Lauf grün auf drei OS ohne `continue-on-error`. Rückfall: ein OS bleibt nicht blockierend mit Ablaufdatum in `ci.yml` und Eintrag in `docs/fehlerinventar.md`.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F0.5`.

### D-114 Umfang 1.0 und „nach 1.0“ (SPEC §1, §3.1, §11)

`E ✔ · C – · T – · M –`

- **Entscheidung.** **1.0 enthält:** `types`, `ports`, `sys`, `simd`, `crypto`, `vector`, `text`, `store`, `checkpoint`, `infer-http` (nur Embedding, Rerank hinter Feature aus), `ingest` (TXT/MD/Quelltext/CSV/JSON, PDF, DOCX, E-Mail), `engine`, `contextra`, `mcp`, `cli` sowie T-Crates `testkit`, `tests/arch`, `tests/e2e`, `contextra-bench`. **Verschmolzen:** `rank` (in `engine`), `sync` (in `store`). **Zurückgestellt nach 1.0:** `graph` (bleibt Member, nicht in `default-members`, `engine`-Kante optional, Default aus), `gui` (verlässt den Workspace, `D-144`), Python-Paket, `privacy-lite`, weitere Ingest-Formate, Cross-Encoder-Rerank als Default, RaBitQ.
- **Ersetzt/präzisiert.** SPEC §3.1 Zeile „Später“; `D-58` (präzisiert), `D-85` (präzisiert für `gui`).
- **Begründung.** P0 bis P5 (§1) brauchen keinen Graph und keine GUI. Jede unbelegte Zeile vergrößert die Fehlerfläche für Coding-Agenten (laut `R3` §C, Grad C).
- **Verworfen.** Graph in 1.0 einschalten: kein Eval-Nachweis (`D-58`). Graph löschen: Rückweg teuer, Evidenz für Multi-Hop bedingt positiv (laut `R1`, Grad B).
- **Gate / Rückfall.** `cargo build --release --locked -p contextra-cli` ohne `graph` im Abhängigkeitsbaum (`cargo tree -e normal`). Rückfall: keiner.
- **Reversibilität.** mittel.
- **Auswirkung.** WP `V5`, `F1.9`, `F3.7`.

### D-115 Arbeitsplan Rev. 13 (SPEC §11) · Rev. 14: ersetzt/präzisiert durch `D-168`

`E ✔ · C – · T – · M –`

- **Entscheidung.** SPEC §11 ersetzt die Reihenfolge durch: `V0` → `V3E` → `F0.2` → `F0.6` → `F0.4` → `F0.5` → `F1.1` → `V1` → `V3R` → `F1.8` → `F1.9` → `F2.3` → `F2.4` → `F2.1` → `F2.2` → *Pilot* → `F1.2` … `F1.7` → `V4` → `F2.5` → `F3.1` … `F3.6` → `V5`/`F3.7` → `F4.1` → `F4.2`. Neue WP: `V3E` (Engine schreibt über den Store-Commitpfad), `V3R` (Rest-Rückbau Store: Observer-Tests, `sync`), `F0.6` (Ingest baut im Workspace), `F1.8` (Rückbau fremder Module in `engine`, `infer-http`, `mcp`), `F1.9` (`gui` aus dem Workspace). Jedes WP verweist auf Schritte in den `PLAN.md` der betroffenen Crates; ein Schritt ist ein PR.
- **Ersetzt/präzisiert.** SPEC §11 v4.4, `D-47` (präzisiert), `D-76` (Pilot-Zeitpunkt präzisiert).
- **Begründung.** Der Store ist am Stand V3/V4, die Engine schreibt noch über den alten Saga-Pfad (`TxBuffer`→Aktor) ohne `PutManifest`/FCW und ohne `CommitApplier`-Implementierung (`W-48`; Befunde `ST-02` Vektoren nach `close` verloren, `ST-36` verlorene Aktualisierung). Jede Produktfunktion (CLI, Ingest, Packer) auf diesem Pfad wäre doppelte Arbeit. Deshalb `V3E` vor dem Durchstich.
- **Verworfen.** Erst CLI, dann Engine: `E2E-0` mit Neustart scheitert an `ST-02`. Big-Bang V1–V5: nicht reviewbar.
- **Gate / Rückfall.** Je WP das Gate in SPEC §11. Rückfall: WP wird geteilt, nie übersprungen.
- **Reversibilität.** leicht.
- **Auswirkung.** Alle `PLAN.md` §10.

### D-116 Behandlung der P0-Befunde (`docs/fehlerinventar.md`)

`E ✔ · C ◐ · T ◐ · M –`

- **Entscheidung.** Von 22 als P0 geführten Zeilen sind 11 erledigt und werden mit Verweis geschlossen (`ST-00a`, `ST-00b`, `ST-01`, `ST-04`, `ST-06`, `ST-07`, `ST-08`, `ST-09`, `ST-11`, `ST-25`, `ST-28`). `AU-N01` ist durch `ST-18` erledigt. Die übrigen 10 bekommen je ein WP: `A-05` → `V3E` (ein Commit je Dokument statt vier); `A7` → `V0` (Zeugenprotokoll) und `V3E`; `ST-02` → `V3E` (Wiederherstellung der Sichten über `CommitApplier`); `ST-13` → `V3E` (Rot-Test mit Sichten zweier Collections; Code-Korrektur `ea7ed298f` liegt vor); `BX-03` → `V3R` (Truncate-Nebenläufigkeit im Store); `AU-F01` → `F3.5` (Skalierungsgate bis dahin als bekannt rot); `BX-01` → `F0.4`; `BX-09` → `F0.5` (Loom-, Fuzz-Build in CI); `BX-02` → `F4.1`; `Spez. P-02` → `F3.4` (`D-122`). Jede Zuordnung steht in der Spalte „Rev. 13“ des Inventars.
- **Ersetzt/präzisiert.** Register §4 „Offene Punkte“ (Rev. 11).
- **Begründung.** Die Zahl „22 P0“ war durch erledigte Zeilen aufgebläht (`W-46`); ohne WP-Zuordnung bleibt ein P0 liegen.
- **Verworfen.** Alle P0 vor jeder anderen Arbeit: `AU-F01` hängt am Textindex-Umbau, ein Vorziehen erzeugt Doppelarbeit.
- **Gate / Rückfall.** `docs_consistency.py` prüft: keine Inventarzeile ohne Status oder WP. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** `docs/fehlerinventar.md`, WP wie genannt.

### D-117 „0 offene Fachfragen“ ersetzt durch Messvorbehalte mit Gate; `PA-35` … `PA-40` entschieden (SPEC Kopf, Register §2)

`E ✔ · C – · T – · M ✗`

- **Entscheidung.** Der SPEC-Kopf sagt „0 offene Fachfragen; N Werte sind Ziele mit Messgate (Liste SPEC §10.6)“. `PA-35` geschlossen durch `ST-18`. `PA-36` (`AU-F01`): Skalierungsmessung 1k/2k/4k/8k Dokumente in `F3.5`; Standard: Rewrite wird inkrementell (`D-133`). `PA-37`: Bench-Tempdir fest auf ext4 (`D-38`), tmpfs-Werte ungültig; WP `F4.1`. `PA-38`: Soft-Delete-Gate im ABBA-Design mit ≥ 20 Läufen in `F3.4`. `PA-39`: Recovery-Bench mit Prozess-Kill in `F3.2`. `PA-40`: Graph-Mutation bleibt ohne Profil, solange `graph` zurückgestellt ist (`D-134`); Profil Pflicht vor Wiederaufnahme.
- **Ersetzt/präzisiert.** SPEC-Kopf v4.4 („0 offene Fachfragen“), Register §2 Zeile „keiner ist entschieden“.
- **Begründung.** Der Kopf behauptete, es gebe keine unentschiedenen Fachfragen, während sechs Prüfaufträge ausdrücklich unentschieden waren (`W-46`).
- **Verworfen.** Prüfaufträge offen lassen: Auftrag verlangt Entscheidung mit Standardwert.
- **Gate / Rückfall.** `docs_consistency.py` Prüfung K7: keine Formulierung aus der Liste `OPEN_PHRASES` in normativen Abschnitten; Statusbegriffe wie „offene Pins“ sind erlaubt. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** SPEC §10.6 (neu), Register §2.

### D-118 Brückenregel für den Alt-Schreibpfad der Engine bis `V3E` (`engine`, `store`)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Bis `V3E` abgeschlossen ist, bekommt der Alt-Schreibpfad der Engine (`engine/src/transaction/`, Nutzung von `TxBuffer`) keine neuen Aufrufer und keine neuen Funktionen. `V3E` ersetzt ihn vollständig; es gibt keinen Parallelbetrieb und keinen Schalter. Tests, die am Alt-Pfad rot sind, bleiben rot und tragen `#[ignore = "V3E: <Grund>"]` nur, wenn sie die CI blockieren würden; der Zähler-Gate aus SPEC §10.1 zählt sie.
- **Ersetzt/präzisiert.** Neu (beantwortet Auftragshypothese AS-10).
- **Begründung.** Die wörtliche Hypothese (Engine schreibt `__tx_intent:`) ist widerlegt: `ST-28` ist erledigt, `__tx_intent` steht nur noch in der Store-Ablehnung und in Tests. Die echte Lücke: Die Engine nutzt weder `submit_commit` noch `PutManifest`/FCW, und es gibt keine Engine-Implementierung von `CommitApplier` (nur `NoopCommitApplier`, `W-48`).
- **Verworfen.** Schrittweiser Parallelbetrieb beider Pfade: zwei Wahrheiten, genau was `D-79` verbietet.
- **Gate / Rückfall.** `tests/arch`: Anzahl Dateien mit `TxBuffer`-Nutzung außerhalb `store` darf nur sinken, Ziel 0 nach `V3E`. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `V3E`; `PLAN.md` `engine`, `store`, `tests/arch`.

### D-119 Generierte Berichte und Verweise auf gelöschte Dokumente (SPEC §0, §2, §3.4; `tools/`)

`E ✔ · C ◐ · T ◐ (docs_consistency) · M –`

- **Entscheidung.** Generierte Berichte (`CONTEXTRA_INTERFACE_SPECIFICATION_*.md`, `crate-coupling-report.md`) werden nicht eingecheckt; Werkzeuge schreiben nach `target/reports/`. Die Kopie in `docs/research/archive/` bleibt als Eingangsdokument von `R2` (Rang 7). Verweise auf nicht vorhandene Dokumente (`docs/concepts/*`, `docs/architektur-neuentscheidung*`, `docs/archiv-extrakt-2026-11-10.md`, `docs/beratung-produktstrategie-2026-12-03.md`) werden aus normativen Texten entfernt; SPEC §3.4 behält nur die Tabelle mit Archiv-Commit und Ziel-WP. Die vom Nutzer gelöschten Kopien unter `docs/` bleiben gelöscht.
- **Ersetzt/präzisiert.** SPEC §0 und §2 (Verweise), `D-62` (Archiv-Extrakt-Dokument).
- **Begründung.** Die Dateien fehlen im Baum (`W-44`, `W-45`); ein generierter Bericht mit 1 000+ Zeilen im Repo veraltet bei jedem Commit.
- **Verworfen.** Berichte einchecken und per CI aktualisieren: Lärm in jedem Diff.
- **Gate / Rückfall.** `docs_consistency.py`: jede in `docs/` und `CLAUDE.md` genannte Datei existiert. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F0.5` (Ausgabepfad `tools/generate_interface_spec.py`, `tools/crate_coupling_report.py`; Entfernen `tools/zero_panic_analyzer.py` nach `D-85`).

### D-120 Fusion: gewichtetes RRF bleibt Default; konvexe Kombination ist der einzige Kandidat; kein Router (SPEC §8.1, `D-59`)

`E ✔ · C ◐ (rank/src/fusion, RRF k=60) · T ◐ · M ✗`

- **Entscheidung.** Default bleibt gewichtetes RRF mit `k = 60`, Gewichte 1,0/0,65/0,35 (`D-59`), eine Konstante (`V1`). In `F2.5` misst Experiment `E-F1` auf dem Goldset (`D-121`): konvexe Kombination `α·minmax(vec) + (1−α)·minmax(text)` mit `α ∈ {0,3 … 0,8}` und RRF mit `k ∈ {10, 20, 60}`. Gewinnt eine Variante ≥ +0,02 nDCG@10 (gepaarter t-Test, BH-FDR, `D-121`) ohne Verschlechterung des 10-%-Quantils der Einzelanfragen, wird sie Default. Kein query-adaptiver Router, keine Gewichtsmodulation, kein Konsens-Bonus.
- **Ersetzt/präzisiert.** `D-59` (präzisiert), `D-64` (Router bleibt verworfen; `ScoreNormalized` nur als Implementierungsdetail der konvexen Kombination).
- **Begründung.** Konvexe Kombination schlägt RRF in- und out-of-domain bei einem Parameter (laut `R1`, `R4` §1.2, `R5`, `R6`; Quelle 2210.11934, peer-reviewed, Grad B). Query-adaptive Gewichte versagen im Transfer (laut `R3` §D Nr. 5, Grad C). Der Rückholungsbericht fordert einen Router (`R2` Z2, Grad C) — verworfen, weil zwei unabhängige Berichte dagegen stehen und ein Router Testfläche ohne Messung schafft.
- **Verworfen.** Sofort auf CC umstellen: ohne eigenes Goldset ist `α` unbestimmt. Router (`R2` Z2): s. o.
- **Gate / Rückfall.** `E-F1` in `F2.5`. Rückfall: RRF `k = 60` bleibt.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `V1`, `F2.5`; `PLAN.md` `engine`, `rank`, `contextra-bench`.

### D-121 Eval-Statistik und Goldset-Größe (SPEC §10.5, `D-59`) · Rev. 14: ersetzt/präzisiert durch `D-170`

`E ✔ · C ✗ · T ✗ · M ✗`

- **Entscheidung.** Freigabe-Gate: Nicht-Unterlegenheit (Δ nDCG@10 ≥ −0,02, einseitiger gepaarter t-Test, α = 0,05) auf dem zusammengelegten Goldset. Verbesserungsbehauptungen: Δ ≥ +0,02 mit gepaartem t-Test und Benjamini-Hochberg-Korrektur über alle Varianten eines Experiments. Goldset-Ziel: 450 deutsche Fragen (≥ 20 % ohne Antwort) auf ≥ 25 000 realen Chunks plus 60 Repo-Fragen. Unter 450 Fragen gilt ein Ergebnis als `INVALID` (D-38) und blockiert nur `F4.1`. Recall-Gates laufen auf eingefrorenen echten Embeddings; Zufallsvektoren nur als Belastungstest.
- **Ersetzt/präzisiert.** SPEC §10.5 v4.4 (≥ 200 + ≥ 60, UND-Regel „+0,02 auf beiden Goldsets“) — ersetzt.
- **Begründung.** Mit 200 Fragen liegt die Teststärke für Δ = 0,02 bei etwa 35 % (laut `R2` Power-Audit, Grad B); N ≈ 444 für 80 % bei σ_d = 0,15 (laut `R3` §E, Grad B, Standardstatistik). Die UND-Regel lehnt viele echte Gewinne ab (laut `R5` §1, Grad C). Rang-Wechsel zwischen 5k- und 200k-Korpora (laut `R3` §D Nr. 12, Grad C) spricht für ≥ 25 000 Chunks. Bei der Testwahl widersprechen sich die Berichte (t-Test `R3`, Bootstrap `R2`, Wilcoxon `R4`); gewählt ist der gepaarte t-Test, weil `R3` eine Simulationsstudie (1905.11096) mit erhöhtem Fehler erster Art bei Wilcoxon und Bootstrap zitiert.
- **Verworfen.** Wilcoxon (`R4`), Bootstrap (`R2`): s. o. 1 000+ Fragen: Aufwand ohne Mehrwert für Δ = 0,02.
- **Gate / Rückfall.** `contextra eval` meldet N, Teststärke und `INVALID`; Rot-Probe mit N = 50. Rückfall: Wird N = 450 bis `F4.1` nicht erreicht, wird 1.0 mit Vermerk „Qualitätsgate unterpowert“ freigegeben, nur wenn der Nutzer das bestätigt.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F2.5`, `F4.1`; `PLAN.md` `contextra-bench`, `cli`.

### D-122 Vektor: Flat-Schwelle, Löschreparatur, Filter-Rückfall (SPEC §8.2, `D-43`, `D-53`, `D-64`)

`E ✔ · C ◐ (hnsw/, partial_rebuild.rs) · T ◐ · M ✗`

- **Entscheidung.** (1) `flat_threshold` = 20 000 bleibt als **Ziel**; Experiment `E-V1` misst Crossover bei N ∈ {5k, 10k, 20k, 40k} × d ∈ {384, 768} auf R1. (2) Löschen: Tombstone plus In-place-Nachbarreparatur (Nachbarn des gelöschten Knotens erhalten Kandidaten aus dessen Nachbarliste, 2-Hop), dazu ein vollständiger Neuaufbau im Hintergrund, sobald der Anteil gelöschter Knoten ≥ 20 % (**Ziel**) ist. Feature `partial-index-rebuild` (`TraversalTracker`, `PartialRebuildConfig`) wird entfernt. (3) Gefilterte Suche: Liegt die Zahl erlaubter Slots ≤ `flat_threshold`, wird exakt über die erlaubten Slots gerechnet; sonst ACORN mit Nachfüllen bis k. (4) Recall-Gates auf echten Embeddings (`D-121`).
- **Ersetzt/präzisiert.** `D-43` Gate „≥ 0,93 nach 50 % Löschung ohne Neuaufbau“ — ersetzt durch „≥ 0,95 Recall@10 bei bis zu 20 % gelöschten Knoten mit Reparatur, Neuaufbau darüber“; `D-53` (präzisiert: Schwelle ist Ziel); `D-64` (Backfill bestätigt, Partial-Rebuild entfernt). Löst `Spez. P-02`.
- **Begründung.** Signalgesteuerte Teilreparatur hat keinen Vorteil gegenüber fester Kadenz; die Quelle hat ihr v1-Ergebnis widerrufen (laut `R3` §D Nr. 7, 2607.00728v2, Grad C). Reparatur nach DiskANN-Art ist peer-reviewed (laut `R1`, 2105.09613, Grad B). Die Schwellen in der Literatur streuen: 10–20 % (`R1`, `R3`), 30–50 % (`R6`); 20 % ist der konservative Mittelwert. Der gemessene Wert 0,436 (`partial_rebuild`, Zufallsdaten, SPEC §10.2) zeigt, dass der Ist-Pfad nicht trägt.
- **Verworfen.** RaBitQ jetzt (`R4`, `R5`, `R6`): löst ein RAM-Problem ab d ≥ 768 und N ≥ 10⁵, das 1.0 mit 384 d nicht hat; zurückgestellt (`D-124`). Signalgesteuerte Reparatur: widerrufen.
- **Gate / Rückfall.** `E-V1` und `E-V2` (Kadenz 10/15/20/25 %) in `F3.4`; Gate SPEC §10.2. Rückfall: Schwelle auf den letzten Punkt mit Recall@10 ≥ 0,95 setzen.
- **Reversibilität.** leicht (Index ist abgeleitet und neu aufbaubar).
- **Auswirkung.** WP `V1` (Flat-Pfad), `F3.4`; `PLAN.md` `vector`, `engine`, `contextra-bench`.

### D-123 Kontext-Packer: Blockmarker deterministisch, Token-Schätzung, MMR und Nachbarn nur bedingt (SPEC §8.6, `D-52`, `E-57`)

`E ✔ · C ✗ · T ✗ · M ✗`

- **Entscheidung.** (1) Marker je Block: `hex16(BLAKE3-keyed(install_key, block_text))`; tritt der Marker im Blocktext auf, wird mit Zähler neu gehasht. `install_key` sind 32 Zufallsbytes in `keys.hdr` bzw. `install.key`. (2) Token-Schätzung: `ceil(utf8_chars / chars_per_token)`, Default `chars_per_token` = 3,0 (**Ziel**), konfigurierbar je Modell; `E-P1` misst echte Tokenizer auf 1 000 deutschen Chunks. (3) MMR (λ = 0,7) und Nachbar-Expansion bleiben aus, bis `E-P2` einen Gewinn ≥ +0,02 zeigt. (4) Anfragezeitliche Deduplikation byte-gleicher Chunks ist immer an.
- **Ersetzt/präzisiert.** `E-57` (zufälliger Begrenzer je Anfrage) — ersetzt durch (1); `D-52` (präzisiert); SPEC §8.6.
- **Begründung.** Ein Zufallsmarker je Anfrage ändert jedes Mal die Bytes vor dem Block und zerstört damit den Prefix-Cache, den `StableFirst` nutzen will (laut `R2` Z6, Grad C). Ein geheimer, inhaltsabhängiger Marker ist für einen Angreifer, der nur Dokumenttext kontrolliert, nicht vorhersagbar und bleibt über Anfragen stabil. Marker sind Datamarking und kein Ersatz für Taint-Ausschluss (laut `R4` §3 J, Grad B, 2403.14720). 3,6 Zeichen je Token unterschätzt deutsche Texte (laut `R4` §1.2 Nr. 8, Grad C); 3,0 ist konservativ.
- **Verworfen.** Echter Tokenizer im Kern: neue schwere Abhängigkeit je Modellfamilie. Marker je Anfrage: s. o.
- **Gate / Rückfall.** Golden-Test „gleiche Anfrage zweimal ⇒ byte-gleicher Kontext“; Test „Marker im Text ⇒ anderer Marker“; `E-P1` p95-Budgetüberlauf ≤ 5 %. Rückfall: `chars_per_token` je Modell aus `E-P1`.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F2.3`; `PLAN.md` `engine`, `crypto`.

### D-124 Rückholkatalog und Streichliste aus den Research-Berichten (SPEC §8.9, `D-64`)

`E ✔ · C – · T – · M ✗`

- **Entscheidung.** Je Empfehlung (Grad nach Lesehilfe):

| Empfehlung | Quelle | Grad | Entscheidung | WP / Gate |
| --- | --- | --- | --- | --- |
| Z1 `ScoreNormalized` | `R2` | B | nur als Teil der konvexen Kombination (`D-120`) | `F2.5` |
| Z2 regelbasierter Query-Router | `R2` | C | verworfen (`D-120`) | – |
| Z3 Retrieval-Konfidenz / Abstention | `R2`, `R3` E9, `R6` | C | zurückgestellt bis Goldset; dann Experiment `E-A1` (Score-Lücke, Abstentions-F1) | `F2.5` |
| Z4 bitemporaler Filter `as_of × valid_at` | `R2` | C | angenommen in einfacher Form: `valid_from`/`valid_to` + `CommitSeq`, keine Bitemporal-Graph-Traversierung | `F2.4` |
| Z5 Nachbar-Expansion | `R2` | C | bedingt (`D-123`) | `F2.3` |
| Z6 präfixstabiler Packer | `R2` | C | angenommen (`D-123`) | `F2.3` |
| Z7 MinHash-Versionserkennung | `R2` | C | zurückgestellt nach 1.0; Supersede bleibt explizit | – |
| Z8 HTTP-Cross-Encoder | `R2`, `R3` E4, `R4`, `R6` | B | Feature `rerank` in `infer-http`, Default aus; Gate p50 ≤ 100 ms bei 50 Paaren auf R1 und Δ ≥ +0,02 | `F3.3` |
| Z9 bedingtes MMR | `R2` | C | bedingt (`D-123`) | `F2.3` |
| Z10 `heading_path`-Feld | `R2`, `R4` Q3, `R5` | B | angenommen (`D-133`) | `F3.5` |
| Z11 LLM-Kontextpräfix | `R2` | C | verworfen für 1.0 (eigene LLM-Aufrufe, `D-46`) | – |
| RaBitQ / Extended RaBitQ | `R4`, `R5`, `R6` | B | zurückgestellt; Wiederaufnahme, wenn RSS-Gate bei d ≥ 768 reißt | – |
| SPLADE als drittes Signal | `R4` | C | verworfen (CPU-Kosten, `R3` §C) | – |
| Krypto-Shredding je Löscheinheit | `R4`, `R6` | B | verworfen bleibt (`D-61`); Garantiegrenze §5.5 nennt SSD/FTL ausdrücklich (`D-125`) | `F1.2` |
| Supersede-Ausblendung als Default | `R3` | C | bestätigt (SPEC §8.5) | – |
| ≤ 8 sichtbare MCP-Tools | `R3` | C | angenommen über Rechte-Stufen (`D-142`) | `F1.8` |
| BM25 `k1`/`b`-Raster | `R4`, `R5`, `R6` | C | Experiment `E-T1` `k1 ∈ {0,9; 1,2; 1,5}`, `b ∈ {0,4; 0,75}` | `F3.5` |
| Kennungs-Tokenizer (§, IBAN, Aktenzeichen) | `R5`, `R6` | C | angenommen als Doppel-Emission im Analyzer | `F3.5` |
| Compaction-Trigger 10–15 % | `R4`, `R6` | C | Messung in `F3.4` (`D-95` bleibt) | `F3.4` |
| SIEVE vs. S3-FIFO | `R1`, `R5` | C | SIEVE bleibt; Experiment `E-S1` bei Wechsel nur mit ≥ 10 % Trefferquote | `F3.2` |
| Strukturorientiertes Chunking mit Überschriftenpfad | `R4` Q3, `R6` | B | angenommen, Ingest besitzt den Chunker (`D-139`) | `F0.4` |
| Default-Embedder deutsch-stark | `R5` | C | Produktdefault bleibt konfigurierbar; Eval in `F2.5` vergleicht ≥ 2 Modelle mit Lizenzprüfung | `F2.5` |
| Graph aus dem Kern | `R3` | C | zurückgestellt (`D-134`) | `F1.7`/`V5` |
| LLM-Query-Rewriter | `R3`, `D-64` | C | entfernt (`D-138`) | `F1.8` |

- **Ersetzt/präzisiert.** `D-64` (Einträge zu Z1–Z11 präzisiert).
- **Begründung.** Je Zeile; ohne eigene Messung übernimmt Contextra nur Grad-B-Empfehlungen sofort, Grad-C-Empfehlungen nur hinter einem Experiment.
- **Verworfen.** Alles zurückholen: widerspricht `D-114`.
- **Gate / Rückfall.** Je Zeile. Rückfall: Verfahren bleibt aus.
- **Reversibilität.** leicht.
- **Auswirkung.** WP wie genannt.

### D-125 Sicherheitsgrenzen: Embeddings sind Rohdaten, Netzwerk nur auf Loopback, kein Schlüsselmaterial in Logs, ACL vor Statistik (SPEC §5.5, §6.8, §7, §8.4)

`E ✔ · C ◐ (infer-http client/policy.rs Egress-Liste; R-2 Typliste) · T ◐ · M –`

- **Entscheidung.** (1) Vektoren sind wie Klartext zu behandeln: gleiche Löschkette, gleiche Verschlüsselung, nie in Logs (Embeddings sind invertierbar, laut `R1` I2 und `R4` §3 I, 2310.06816, Grad B). (2) `infer-http` verbindet sich ohne Konfiguration nur mit Loopback-Adressen; entfernte Endpunkte brauchen `allow_remote_endpoint = true` und erscheinen in `contextra doctor`. (3) Logs und Fehlermeldungen enthalten nie Passphrasen, Schlüssel, Dokumenttext oder Vektoren; Arch-Gate über die `R-2`-Typliste plus Test, der `Debug` aller Konfigurationstypen mit Geheimnis prüft. (4) Zugriffsfilter wirkt vor jeder Statistik und jedem Score (`D-100`, `QueryScope`). (5) §5.5 nennt ausdrücklich: Überschreiben auf SSD erreicht keine physischen Zellen (FTL); Schutz gegen forensische Datenträgeranalyse gibt nur Verschlüsselung at rest mit Löschung des Schlüssels für den ganzen Store.
- **Ersetzt/präzisiert.** `D-61` (bestätigt), `D-63`, `D-101` (Garantiegrenze präzisiert), `AU-S02` (Passphrase als `String`).
- **Begründung.** Rot-Team-Szenarien in `07` (`W-80`…`W-89`). Ghost-Vector-Rekonstruktion aus nicht gelöschten Vektoren (laut `R4` §3 I, 2606.18497, Grad C) stützt (1).
- **Verworfen.** Krypto-Shredding je Dokument: verschiebt das Problem in den Schlüsselspeicher auf derselben SSD (laut `R6` I1, Grad B).
- **Gate / Rückfall.** Tests je Punkt in `F1.2`, `F1.3`, `F0.2`. Rückfall: keiner; Sicherheitsgrenzen werden nur verschärft.
- **Reversibilität.** mittel.
- **Auswirkung.** `PLAN.md` `infer-http`, `crypto`, `engine`, `tests/arch`.

---
## 1l. Entscheidungen je Crate (Disposition)

Disposition: **behalten** · **umbauen** · **verschmelzen in X** · **entfernen** · **zurückstellen nach 1.0**. Umsetzung steht in der `PLAN.md` des Crates (Rang 4).

### D-126 `contextra-types`: umbauen (Ring 0/B)

`E ✔ · C ◐ · T ◐ · M –`

- **Entscheidung.** Bleibt Besitzer von `CommitSeq`, `ChunkSlot`, `GenerationId`, `CollectionId`, `CollectionName`, `TenantId`, `DocId`, `ContextraError` (≤ 24 B) und `ErrorClass` (`D-110`). Entfernt werden: `bincode` (aus `error.rs`, `error_dto.rs`, `lib.rs`), `sha2` samt `ConfigFingerprint` (`types/domain/misc.rs:525`; Nutzer sind nur `rank`-Kalibrierung und OpenIE, die beide entfallen), Feature `docid-128` (`DocId` bleibt `u64`), Feature `auto-extraction-opt-out` (Extraktion entfällt, `D-140`).
- **Ersetzt/präzisiert.** R-7 (Umsetzung für `types`), `D-33`.
- **Begründung.** `docid-128` verdoppelt die Testmatrix für einen Fall ohne Nutzer (ADR-082 ist kein Registereintrag). `bincode` verstößt gegen R-7 (`W-53`). Hashes nach R-8 sind BLAKE3.
- **Verworfen.** `docid-128` als Default: ändert Schlüssellängen im Plattenformat (schwer) ohne Bedarf.
- **Gate / Rückfall.** `cargo tree -p contextra-types -e normal` ohne `bincode`/`sha2`; `cargo deny check` ohne `bincode`-Advisory. Rückfall: keiner.
- **Reversibilität.** mittel (öffentliche Typen).
- **Auswirkung.** WP `F1.3`, `F1.5`; `PLAN.md` `types`.

### D-127 `contextra-ports`: umbauen (Ring 0/B)

`E ✔ · C ◐ · T ◐ · M –`

- **Entscheidung.** Ports für Speicher und Indizes sind synchron (`D-72`), Ports für Netz-I/O (`EmbeddingProvider`, neu `Reranker`) sind `async fn` ohne `tokio`-Typen. `CommitApplier` bleibt in `ports` mit `apply_batch(&DurableBatch) -> Result<(), ApplyInvariantViolation>` und `freeze_at(CommitSeq) -> Result<FrozenViews>`. Vertragstests (`conformance.rs`, `contract_tests.rs`) wandern nach `contextra-testkit::contract`; die Features `conformance`, `contract-tests`, `stage2`, `testkit` entfallen.
- **Ersetzt/präzisiert.** `D-35` („`tokio::join!`“) — ersetzt durch `D-72` (`rayon::join` im Suchpfad); `D-72` bestätigt.
- **Begründung.** Test-Features in einem Ring-0-Crate gefährden die Regel „keine Test-Features im Release-Baum“; `testkit` ist der Ort für Vertragstests (SPEC §3.1).
- **Verworfen.** Async-Ports überall: zieht Laufzeit-Annahmen in Ring 0.
- **Gate / Rückfall.** `cargo tree -p contextra --edges features` zeigt kein Feature aus `ports`; Vertragstests laufen über `testkit`. Rückfall: keiner.
- **Reversibilität.** mittel.
- **Auswirkung.** WP `F1.3`, `V3E` (`CommitApplier`-Implementierung in `engine`); `PLAN.md` `ports`, `testkit`.

### D-128 `contextra-sync`: verschmelzen in `contextra-store` (Ring 0/A)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** Inhalt wird `store/src/sync.rs`; `cfg(contextra_loom)` bleibt. Kante und `capabilities`-Eintrag entfallen.
- **Ersetzt/präzisiert.** Bestätigt `D-82`, SPEC §3.2 Nr. 1a.
- **Begründung.** 103 Zeilen `src`, einziger Nutzer `store` (Manifest-Kanten).
- **Verworfen.** Eigenes Crate behalten: s. `D-109`.
- **Gate / Rückfall.** Loom-Tests `loom_gate`, `loom_txn` grün nach Umzug. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `V3R`.

### D-129 `contextra-sys`: behalten und ausbauen (Ring 0/A, Unsafe-Insel)

`E ✔ · C ◐ (durability.rs, fsclass.rs, acl_win32.rs, mmap.rs) · T ◐ · M –`

- **Entscheidung.** Einziger Ort für `fsync`, `sync_dir`, `write_atomic`, `DirLock`, `mmap`, `FsClass` und Windows-ACL. Hat `durable.rs` aus `vector` bereits übernommen (`src/durable.rs`, `W-130`). `FsClass` erkennt Dateisysteme echt (Linux `statfs`-Magic, macOS `statfs.f_fstypename`, Windows `GetVolumeInformationW`), nicht nur über Pfadmuster. `sync_dir` liefert `DirSyncStatus` (`D-84`). Miri läuft nicht in der CI (gepinnte stabile Toolchain); stattdessen hat jeder `unsafe`-Block einen eigenen Test.
- **Ersetzt/präzisiert.** `D-27`, `D-84` (bestätigt), `D-109`.
- **Begründung.** Ein Durable-Write-Pfad statt drei (`vector`, `checkpoint`, `store`).
- **Verworfen.** Miri per Nightly: bricht die Toolchain-Regel.
- **Gate / Rückfall.** Arch-Gate „kein `sync_all` außerhalb `sys`“ (`D-109`); FsClass-Tests auf drei OS. Rückfall: Pfadmuster bleiben als zweite Stufe.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F1.3`, `V4`.

### D-130 `contextra-simd`: behalten (Ring 0/A, Unsafe-Insel)

`E ✔ · C ✔ · T ◐ · M ◐`

- **Entscheidung.** AVX2 und NEON sind Grundpfade. Feature `simd-avx512` bleibt Default aus, bis auf einem AVX-512-Gerät ≥ 1,2× gegenüber AVX2 gemessen ist (R1 hat kein AVX-512). NaN/Inf werden einmal beim Einfügen geprüft (`InvalidInput`), nicht in jedem Kernel. Feature `tracing` und `serde` entfallen, wenn kein Nutzer im Workspace sie einschaltet.
- **Ersetzt/präzisiert.** SPEC §3.1 Zweck („mit NaN/Inf-Prüfung“) — präzisiert auf Einfügegrenze.
- **Begründung.** Prüfung im Kernel kostet in jeder Distanz; die Grenze ist der einzige Eingang.
- **Verworfen.** AVX-512 als Default: ohne Messung.
- **Gate / Rückfall.** Property-Test Kernel = Skalar-Referenz (ULP-Grenze); Einfüge-Test mit NaN ⇒ Fehler. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F1.3`; `PLAN.md` `simd`, `vector`.

### D-131 `contextra-crypto`: umbauen (Ring 0/A)

`E ✔ · C ◐ (crypto.rs try_new_argon2id, wal_crypto.rs) · T ◐ · M ✗`

- **Entscheidung.** Besitzt `KeyManager` (Argon2id → KEK, HKDF → Teilschlüssel), `MFW5`-AEAD (AES-256-GCM-SIV), `ledger_mac` (Integrität des Lösch-Ledgers, Nutzer `store/src/erasure`) und neu `install_key` für Packer-Marker (`D-123`). `WalHmac` wird entfernt. Argon2id-Defaults: m = 64 MiB, t = 3, p = 1 (**Ziel**; Gate ≤ 1 s auf R1). Passphrasen nur als `Zeroizing<String>`/`SecretString`, nie `String` (`AU-S02`).
- **Ersetzt/präzisiert.** `D-29` (Teil „WalHmac bleibt“) — ersetzt, gilt seit `D-92`; `D-63` bestätigt.
- **Begründung.** `wal_crypto.rs` enthält noch `WalHmac`, der WAL nutzt `MFW5`-AEAD (`W-58`).
- **Verworfen.** Eigene Krypto-Primitive: nie.
- **Gate / Rückfall.** Ableitungszeit ≤ 1 s (Messung R1); `MFW5`-Klartext/AEAD-Fixtures; `R-2`-Typliste. Rückfall: m = 32 MiB, wenn > 1 s.
- **Reversibilität.** schwer (`keys.hdr`).
- **Auswirkung.** WP `F1.6`; `PLAN.md` `crypto`.

### D-132 `contextra-vector`: umbauen (Ring 0/A)

`E ✔ · C ◐ (hnsw/, persistence/, partial_rebuild.rs, compat/) · T ◐ · M ◐`

- **Entscheidung.** Flat-Scan (SQ8 + Rescoring) ist der Grundpfad, HNSW der Beschleuniger über `flat_threshold` (`D-122`). Entfernt werden: Feature `partial-index-rebuild` mit `partial_rebuild.rs`, `compat/` mit Feature `ports-compat`, Feature `docid-128`. ACORN bleibt mit exaktem Rückfall (`D-122`). `durable.rs` liegt schon in `sys`. Ziel nach Rückbau: ≤ 70 Dateien `src`.
- **Ersetzt/präzisiert.** `D-43`, `D-53`, `D-64` (s. `D-122`).
- **Begründung.** 114 Dateien, Flat-Pfad fehlt laut SPEC §3.1 (`A-14`), Persistenz unverdrahtet (`A-16`).
- **Verworfen.** HNSW-only: Kleinbestände zahlen Indexkosten ohne Nutzen.
- **Gate / Rückfall.** SPEC §10.2 Vektor-Gates; Recall auf echten Embeddings. Rückfall: `D-122`.
- **Reversibilität.** leicht (abgeleiteter Index), Segmentformat schwer.
- **Auswirkung.** WP `V1`, `V4`, `F3.4`.

### D-133 `contextra-text`: umbauen (Ring 0/A) · Rev. 14: ersetzt/präzisiert durch `D-156`

`E ✔ · C ◐ · T ◐ · M ◐`

- **Entscheidung.** BM25 mit WAND, deutscher Analyzer, Statistik über `allowed` aus `QueryScope` (`D-100`) als Funktionsparameter `&RoaringBitmap`. Feld `heading_path` mit eigenem Gewicht (BM25F, Default 2,0 **Ziel**); Feature `bm25f` wird Standard und entfällt als Schalter. Der quadratische `plb:`-Rewrite (`AU-F01`) wird durch Anhängen von Delta-Postings mit Zusammenführung beim Flush ersetzt. `bincode` entfällt (`posting_list.rs`, `erasure.rs`, `inverted/index_struct.rs`) zugunsten eines eigenen Little-Endian-Kodierers mit Versionsbyte. Features `docid-128`, `types-compat`, `inspect` entfallen; `std` bleibt.
- **Ersetzt/präzisiert.** `R-02`, `D-100` (Signatur präzisiert).
- **Begründung.** `AU-F01` (P0) und R-7. Überschriftenpfad als Feld ist für deutsche Unternehmensdokumente gut gestützt (laut `R4` Q3, 2605.19806, Grad C; `R6`).
- **Verworfen.** Ersatz durch `tantivy`: große Abhängigkeit, eigene Löschsemantik.
- **Gate / Rückfall.** Skalierungsgate geschriebene Bytes je Dokument konstant bei 1k/2k/4k/8k (`PA-36`); `E-T1`. Rückfall: keiner.
- **Reversibilität.** mittel (Postingformat, bis 1.0 ohne Migration).
- **Auswirkung.** WP `F2.4`, `F3.5`, `F1.5`.

### D-134 `contextra-graph`: zurückstellen nach 1.0 (Ring 0/A) · Rev. 14: ersetzt/präzisiert durch `D-165`

`E ✔ · C ◐ · T ◐ · M ✗`

- **Entscheidung.** Bleibt Workspace-Member, verlässt `default-members`. `engine` hängt nur noch hinter Feature `graph` (Default aus) davon ab (`D-73`, WP `V5`). Vor 1.0 werden `community/`, `percolation`, `path_rag`, `hyperedge`, `cascade` und Feature `graph-connectivity-health` entfernt (`D-33`, `D-64` „Nein“); es bleiben CSR und PPR. `arc-swap` und `bincode` entfallen mit den Modulen bzw. durch eigenen Kodierer. Ersetzungen (`supersedes`) sind Metadaten der Engine und brauchen keinen Graphen.
- **Ersetzt/präzisiert.** `D-58` (präzisiert), `D-73` (bestätigt).
- **Begründung.** 16 342 Zeilen `src`, kein Eval-Nachweis. Die Berichte streiten: Auslagern (laut `R3` §C, Grad C), bedingt behalten für Multi-Hop (laut `R1`, 2506.05690, Grad B). Zurückstellen hält den Rückweg offen und nimmt das Risiko aus 1.0.
- **Verworfen.** Löschen: Rückweg teuer. In 1.0 einschalten: kein Nachweis.
- **Gate / Rückfall.** Build `contextra-cli` ohne `graph` im Baum; Wiederaufnahme nur mit Eval-Gewinn ≥ +0,02 auf Multi-Hop-Teilset und Profil (`PA-40`). Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F1.7`, `V5`, `F3.7`.

### D-135 `contextra-rank`: verschmelzen in `contextra-engine` (Ring 0/A)

`E ✔ · C ✗ · T ✗ · M –`

- **Entscheidung.** RRF und Top-k werden `engine/src/search/fusion/`; `ProvenanceRecord` geht nach `contextra-types` (`D-77`). Isotonische Kalibrierung, Resonanz-Bonus und `ConfigFingerprint`-Nutzung entfallen. Eine RRF-Konstante (`rank/fusion/types.rs:257` vs. `types/saos.rs:162`). `mcp` und `contextra-bench` beziehen Typen über `contextra` bzw. `engine`.
- **Ersetzt/präzisiert.** Bestätigt `D-77`; SPEC §3.2 Nr. 1a.
- **Begründung.** Ein Nutzer (`engine`); die Fusion braucht `QueryScope` und Hydrationswissen aus der Engine.
- **Verworfen.** Eigenes Crate für spätere Wiederverwendung: Abstraktion ohne zweiten Nutzer.
- **Gate / Rückfall.** RRF-Bench ≤ 600 µs (2×10k, `D-39`); `tests/arch` ohne `contextra-rank`. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `V1`.

### D-136 `contextra-store`: umbauen (Ring 1/B)

`E ✔ · C ◐ (MFW5, CatalogState, VisTable, txn/) · T ◐ · M ◐`

- **Entscheidung.** Zielmodule: `wal/` (MFW5, Tail-Klassifikation), `lsm/` (MemTable, SST V5, Compaction, Aktor, `catalog_state.rs`, `recovery.rs`, `lock_order.rs`), `txn/` (Pins, Puffer; FCW über Manifest), `vis_table.rs`, `record.rs`, `segments.rs`, `time_index.rs`, `erasure/`, `sync.rs` (`D-128`). Observer-Tests (`tests/core/wal_observer*.rs`, `ST-23`) und `stage`-/Legacy-Reste werden gelöscht (`V3R`). Format: `D-111`. Die Engine schreibt ausschließlich über `submit_commit` (`V3E`).
- **Ersetzt/präzisiert.** `D-80`…`D-83` (bestätigt), `D-104`, `D-105` (in SPEC übernommen).
- **Begründung.** Store ist am Stand V3/V4; offen sind `ST-13` (P0), Rückbau von Testresten, Ankopplung der Engine.
- **Verworfen.** Absorption von `checkpoint`: `D-109`.
- **Gate / Rückfall.** Crash-Matrix SPEC §10.3; Loom L1–L3; `s2_live_state_equals_replay_state`. Rückfall: keiner.
- **Reversibilität.** schwer (Format).
- **Auswirkung.** WP `V3E`, `V3R`, `V4`, `F1.4`, `F3.2`.

### D-137 `contextra-checkpoint`: umbauen (Ring 1/B)

`E ✔ · C ◐ · T ◐ · M ✗`

- **Entscheidung.** Eigenes Crate (`D-109`). Entfernt: `hardlink_cloner.rs`, die `*_orphaned_checkpoints.json`-Dateien im Crate-Wurzelverzeichnis (Testartefakte). Sicherung = Kopie der unveränderlichen Dateien plus WAL-Präfix bis `CommitSeq`, Wiederherstellung baut Indizes nach SPEC-Vertrag neu. `bincode` und eigene `fsync`-Aufrufe entfallen.
- **Ersetzt/präzisiert.** `D-77` (Teil Absorption) — ersetzt durch `D-109`.
- **Begründung.** Hardlinks: Plattformgrenzen (NTFS, laut `R3` §C, Grad C) und zweiter Durable-Pfad.
- **Verworfen.** Hardlink-Klon: s. o.
- **Gate / Rückfall.** Restore-Crash-Test (Kill während Restore ⇒ altes oder neues Verzeichnis, nie Mischung). Rückfall: Absorption nach `D-77`.
- **Reversibilität.** mittel (Sicherungsformat).
- **Auswirkung.** WP `F1.5`, `F4.2`.

### D-138 `contextra-infer-http`: umbauen (Ring 2/A)

`E ✔ · C ◐ (client/, client/policy.rs) · T ◐ · M ✗`

- **Entscheidung.** Nur Embedding (Ollama, OpenAI-kompatibel) und hinter Feature `rerank` (Default aus) ein HTTP-Cross-Encoder. Entfernt: `query_rewriter.rs`, `importance.rs`, `context_prefixer.rs`. Provider-Fabrik `ProviderConfig → Box<dyn EmbeddingProvider>` liegt hier; `contextra` ruft sie auf (`D-141`). Fingerprint = BLAKE3 über (Dialekt, Modell, Dimension, Normalisierung). Degradierter Modus: Provider nicht erreichbar ⇒ BM25-only mit `degraded: ["vector"]`, Chunks bleiben `pending`. `reqwest` hinter Feature `http` (Default an), `rustls`, keine System-Proxies ohne Konfiguration. Egress nur Loopback ohne `allow_remote_endpoint` (`D-125`).
- **Ersetzt/präzisiert.** `D-48` (bestätigt), `D-46`, `D-64` (LLM-Module).
- **Begründung.** Die drei LLM-Module widersprechen „keine eigene LLM-Inferenz“ und dem Verwerfen von Multi-Step-Retrieval (`W-50`); sie haben keinen Aufrufer.
- **Verworfen.** ONNX in-process: entfernt (`E-52`).
- **Gate / Rückfall.** `E2E-2`; Test „entfernter Endpunkt ohne Freigabe ⇒ Fehler“. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F0.2`, `F1.8`, `F3.3`.

### D-139 `contextra-ingest`: umbauen und in den Workspace aufnehmen (Ring 2/A)

`E ✔ · C ◐ (122 Dateien, baut nicht) · T ✗ · M ✗`

- **Entscheidung.** WP `F0.6` macht das Crate zum Member: Manifest-Metadaten `ring = "2"`, Kante `contextra-types`, nur die Abhängigkeiten der 1.0-Formate in `[workspace.dependencies]`. 1.0-Formate: Text (TXT, MD, Quelltext, CSV, JSON), PDF (`lopdf`), DOCX (`zip` + `quick-xml`), E-Mail (`mail-parser`). Features `fmt-web`, `fmt-pptx`, `fmt-odf`, `fmt-sheets`, `fmt-ole`, `fmt-structured` und ihr Code werden entfernt. Ingest besitzt den einzigen Chunker (strukturorientiert, Überschriftenpfad, Ziel 300 Wörter nach SPEC §7.3); `engine/src/chunker` entfällt. Parser laufen im Worker-Prozess `contextra ingest-worker` (Stdio, längenpräfixierte JSON-Frames, Zeit- und Speicherlimit über `setrlimit` auf Unix, Zeitlimit auf Windows). Landlock-/Seccomp-Sandbox ist nach 1.0. Jeder Parser hat ein Fuzz-Target (§3.3).
- **Ersetzt/präzisiert.** `D-50` (präzisiert), `E-57` (Teil Linux-Sandbox) — ersetzt durch Worker mit Ressourcenlimits; `D-61` (Sandbox verworfen) — wieder in Kraft für 1.0. SPEC §7.2 (HTML) und §11 („HTML nach 1.0“) — vereinheitlicht: HTML nach 1.0.
- **Begründung.** Das Crate baut nicht: 12 Workspace-Abhängigkeiten fehlen in `[workspace.dependencies]` und `Cargo.lock` (`W-39`). Prozessisolation fängt Parser-Abstürze und Speicherexplosionen; eine Sandbox braucht eigene Abhängigkeiten und drei Plattformpfade.
- **Verworfen.** Alle Formate in 1.0: Fuzz- und Wartungslast. Parser im Hauptprozess: ein PDF-Fehler beendet den MCP-Server.
- **Gate / Rückfall.** `cargo build -p contextra-ingest --locked`; Fuzz baut; Ingest ≥ 2 000 Chunks/s Markdown (**Ziel**); `E2E-0` mit PDF/DOCX. Rückfall: PDF/DOCX nach `F2.1`, `E2E-0` zunächst nur Text.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F0.6`, `F0.4`, `F2.1`.

### D-140 `contextra-engine`: umbauen (Ring 3/C)

`E ✔ · C ◐ · T ◐ · M ✗`

- **Entscheidung.** Zielmodule: `collection/`, `contextra_impl/`, `commit/` (neu: Übersetzung Dokumentoperation → `submit_commit` mit `PutManifest` und `expected_version`), `apply/` (neu: `CommitApplier`-Implementierung für Vektor-, Text- und Zeitsicht), `search/` (`scope.rs` mit `QueryScope`, `fusion/` aus `rank`, `hydrate.rs`), `packer/`, `erasure/`, `filter.rs`, `temporal_filter.rs`, `export.rs`, `import.rs`, `background_workers/` (ohne `hyperedge_worker`). Entfernt: `transaction/` (Saga, nach `V3E`), `decay_controller.rs`, `extraction/` (OpenIE, regelbasiert), `chunker/` (→ `ingest`), `orchestration/` (Workflow-Automat, Nicht-Ziel `D-46`), `adapters/`/`backends.rs` soweit nur Alt-Pfad. Features `entity-extraction`, `auto-extraction-opt-out`, `graph-connectivity-health`, `reranking` entfallen; `graph` wird optional. `QueryScope { seq: CommitSeq, tenant: TenantId, allowed: RoaringBitmap, exclude_tainted: bool }` entsteht einmal je Anfrage; alle Signale bekommen dieselbe Instanz; Hydration genau einmal nach der Fusion.
- **Ersetzt/präzisiert.** `D-64` (Decay „Nein“, Export/Import Kern, OpenIE aus) — umgesetzt; `D-79`, `D-100`; `D-118`.
- **Begründung.** 22 940 Zeilen `src`, davon Module ohne Platz in 1.0 (`W-49`); Schreibpfad am Altstand (`W-48`, `ST-02`, `ST-36`).
- **Verworfen.** Engine neu schreiben: zu großes Risiko; Umbau in PR-Schritten.
- **Gate / Rückfall.** `delete_document_removes_every_chunk_across_restart`, `E2E-1`, Hybrid-Gate, Arch-Gate `D-118`. Rückfall: keiner.
- **Reversibilität.** mittel.
- **Auswirkung.** WP `V3E`, `V1`, `F1.8`, `F2.3`, `F2.4`.

### D-141 `contextra` (Fassade): umbauen; Composition Root (Ring 4/C)

`E ✔ · C ◐ (34 pub fn) · T ◐ · M –`

- **Entscheidung.** `contextra` ist der einzige Composition Root: `ContextraBuilder` baut Store, Engine und Provider (über `contextra-infer-http`, Feature `http-embeddings`, Default an) und optional den Ingest (Feature `ingest`). Der Typ `Contextra` hat höchstens 20 öffentliche Methoden; Verwaltung liegt in `contextra.admin()` (`Admin`-Handle). `cli`, `mcp` und künftige Bindungen bauen nur über den Builder.
- **Ersetzt/präzisiert.** `D-17` (präzisiert), `CLAUDE.md` „Composition Root“ (bestätigt, `W-52`).
- **Begründung.** Heute hängt `cli` direkt an `infer-http`, und `contextra` darf es nicht; damit gäbe es zwei Kompositionsorte.
- **Verworfen.** `cli` als Composition Root: Bibliotheksnutzer müssten die Verdrahtung kopieren.
- **Gate / Rückfall.** Arch-Gate: `cli`, `mcp` ohne Kante zu `infer-http`, `engine`, `store`; Zähltest `pub fn` ≤ 20 auf `Contextra`. Rückfall: keiner.
- **Reversibilität.** mittel (öffentliche API).
- **Auswirkung.** WP `F0.2`; `09-capabilities-diff.md`.

### D-142 `contextra-mcp`: umbauen (Ring 4/C) · Rev. 14: ersetzt/präzisiert durch `D-158`

`E ✔ · C ◐ (15 Tools) · T ◐ · M –`

- **Entscheidung.** Werkzeugliste nach SPEC §8.8 mit drei Rechte-Stufen: ohne Flag 5 Lese-Tools (`search`, `recall`, `get`, `collections`, `explain`); `--allow-write` +5 (`insert`, `upsert`, `delete`, `create_collection`, `drop_collection`); `--allow-erase` +4 (`erase`, `erase_status`, `erase_dry_run`, `compact`). Entfernt: `contextra_forget`, `contextra_cloud_query` (mit `ToolCategory::CloudEgress`), `contextra_consolidate`, Python-Paket `python/` und `pyproject.toml`, Mock-Provider-Gerüst in `config.rs`. `sandbox.rs` wird `registry.rs`. Nur Stdio. Fehler über `ErrorClass` (`D-110`).
- **Ersetzt/präzisiert.** SPEC §8.8 (präzisiert), SPEC §3.2 Nr. 3.
- **Begründung.** Code hat 15 Tools, darunter drei, die SPEC entfernt (`W-59`). Kleine sichtbare Werkzeugmengen senken Schema-Kosten (laut `R3` §C Pflichtliste 4, Grad C). Das Python-Paket gehört zu `contextra-py` nach 1.0 (`W-60`).
- **Verworfen.** Alle Tools immer sichtbar: Schreibrechte ohne Freigabe.
- **Gate / Rückfall.** Test `tools/list` je Stufe; `E2E-1`. Rückfall: keiner.
- **Reversibilität.** mittel (Tool-API).
- **Auswirkung.** WP `F1.8`, `F2.3`.

### D-143 `contextra-cli`: ausbauen (Ring 4/C) · Rev. 14: ersetzt/präzisiert durch `D-160`

`E ✔ · C ◐ (gui, mcp) · T ✗ (E2E-0/E2E-3 rot) · M –`

- **Entscheidung.** Reihenfolge der Unterbefehle: `F0.4` `ingest`, `search --json`, `delete`, `doctor` (+ bestehendes `mcp`); `F2.1` `ingest-worker`; `F2.2` `reembed`; `F2.3` `recall`; `F1.2` `erase`; `F1.4` `wal inspect|repair`; `F2.5` `eval`; `F4.2` `backup`, `restore`. Globales Flag `--data-dir`; Provider über `CONTEXTRA_EMBEDDING_PROVIDER`/`CONTEXTRA_EMBEDDING_BASE_URL` (Vertrag `tests/e2e/README.md`). Argumentparser ohne neue Abhängigkeit (bestehende Handanalyse). Kanten nur `contextra`, `mcp` (`D-141`); Feature `gui` entfällt mit `D-144`.
- **Ersetzt/präzisiert.** SPEC §3.1 Zeile `cli`.
- **Begründung.** `BX-01`: `E2E-0`/`E2E-3` sind deterministisch rot, weil `ingest`/`search`/`delete` fehlen.
- **Verworfen.** `clap`: neue Abhängigkeit für 13 Befehle ohne Mehrwert gegenüber dem Vertrag.
- **Gate / Rückfall.** `E2E-0`…`E2E-3` gegen das Release-Binary. Rückfall: keiner.
- **Reversibilität.** mittel (CLI-Vertrag).
- **Auswirkung.** WP `F0.4` und folgende.

### D-144 `contextra-gui`: zurückstellen nach 1.0 und aus dem Workspace nehmen (Ring 4/C) · Rev. 14: ersetzt/präzisiert durch `D-165`

`E ✔ · C ◐ · T ◐ · M –`

- **Entscheidung.** WP `F1.9` entfernt `contextra-gui` aus `members` und `default-members` (Eintrag in `[workspace] exclude`), entfernt Feature `gui`/`gui-demo` aus `cli` und markiert den `capabilities`-Eintrag als zurückgestellt. Der Code bleibt im Verzeichnis. Wiederaufnahme nach 1.0 mit Advisory-freiem `eframe` und §3.3.
- **Ersetzt/präzisiert.** `D-65`, `D-85` (präzisiert), `E-47` (Ausnahme endet).
- **Begründung.** Als Member und `default-member` zieht `gui` `eframe` in `Cargo.lock` und `cargo deny` (`W-51`), obwohl es nicht Teil von 1.0 ist.
- **Verworfen.** Nur aus `default-members` nehmen: `Cargo.lock` und `deny` sehen es weiter.
- **Gate / Rückfall.** `cargo deny check` ohne `eframe`-Advisory-Ausnahme. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F1.9`.

### D-145 `contextra-testkit`: behalten (T)

`E ✔ · C ✔ · T ✔ · M –`

- **Entscheidung.** Besitzer von `CrashVfs`, `FaultVfs`, Referenzmodell, Erasure-Konformanz und Port-Vertragstests (`D-127`). Die Crash-Matrix SPEC §10.3 ist als Tabelle `testkit/src/crash_matrix.rs` (Absturzpunkt × Erwartung) maschinenlesbar. Features `testkit` und `erasure-conformance` bleiben Default; nie im Release-Baum.
- **Ersetzt/präzisiert.** –
- **Begründung.** Zentrale Fehlerinjektion verhindert divergierende Mocks.
- **Verworfen.** Mocks je Crate: Divergenz.
- **Gate / Rückfall.** CI-Check „Test-Features nicht im Release-Baum“; jede Matrixzeile hat einen Test. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `V0`, `F1.4`.

### D-146 `tests/arch`: behalten und erweitern (T)

`E ✔ · C ✔ (8 Tests) · T ✔ · M –`

- **Entscheidung.** Bekommt einen `capabilities.toml`-Eintrag (Ring T, keine internen Kanten). Neue Gates: `D-109` (kein `sync_all` außerhalb `sys`), `D-118` (`TxBuffer`-Nutzer nur sinkend), `D-141` (Fassadenkanten, `pub fn` ≤ 20), `D-110` (kein Wildcard in `class()`), `R-2` Schlüsseltypen. Jedes neue Gate mit Rot-Probe (R-12).
- **Ersetzt/präzisiert.** `D-87`, `D-93`, `D-94` (bestätigt).
- **Begründung.** `tests/arch` fehlt in `capabilities.toml` (`W-41`).
- **Verworfen.** Gates als Python-Skripte: Rust-Tests laufen mit `cargo test` auf drei OS.
- **Gate / Rückfall.** Rot-Probe je Gate im PR. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `V0`, `F0.5`, `V3E`, `F0.2`, `F1.3`.

### D-147 `tests/e2e`: behalten (T)

`E ✔ · C ✔ · T ✗ (rot bis F0.4) · M –`

- **Entscheidung.** `E2E-0`…`E2E-3` laufen gegen das Release-Binary ohne Testfeatures (R-11) und sind ab `F0.5` CI-Pflicht auf den in SPEC §10.4 genannten Plattformen. Der Binary-Vertrag in `tests/e2e/README.md` ist normativ über SPEC §10.4. Kein `default-member`.
- **Ersetzt/präzisiert.** SPEC §10.4 (Vertrag präzisiert).
- **Begründung.** Einzige Prüfung der Produktversprechen (§1).
- **Verworfen.** E2E mit Mock-Embedder als Abnahme: R-11.
- **Gate / Rückfall.** CI-Job `e2e` ab `F0.5`. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `F0.4`, `F0.5`, `F2.2`.

### D-148 `contextra-bench`: behalten (T)

`E ✔ · C ✔ · T ◐ · M ◐`

- **Entscheidung.** Schwellen stehen nur in SPEC §10.2 und werden von `tools/bench_inventory_gate.py` geprüft; `benchmarks/budget.toml` enthält nur Laufzeit- und Speichergrenzen der Läufe. Kante zu `contextra-rank` entfällt mit `V1` (bis dahin Übergang im Diff). Messregeln `D-38`. `[profile.bench]` erbt `overflow-checks = true` (`D-87`). Neue Experimente `E-F1`, `E-V1`, `E-V2`, `E-V3`, `E-T1`, `E-P1`, `E-P2`, `E-S1`, `E-A1`, `E-R1` (SPEC §10.6) liegen hier.
- **Ersetzt/präzisiert.** `D-36` (Teil `overflow-checks = false` im Bench) — ersetzt durch `D-87`; `D-38` bestätigt.
- **Begründung.** `bench → rank` ist laut `capabilities.toml` nicht erlaubt (`W-41`).
- **Verworfen.** Schwellen in `budget.toml`: zweiter Ort.
- **Gate / Rückfall.** `bench_inventory_gate.py --self-test`; Rot-Probe. Rückfall: keiner.
- **Reversibilität.** leicht.
- **Auswirkung.** WP `V1`, `F2.5`, `F3.x`, `F4.1`.

### D-149 `compact` Phase A/B: Stage-SST, Zulassung über Mutationsstand, Waisen beim Öffnen (Store, 2026-12-10)

`E ✔ · C ✔ · T ◐ · M –`

- **Entscheidung.** Ohne neues Plattenformat (`store_format` bleibt 7). Phase A schreibt die von Manifesten referenzierten Datensätze am Snapshot `S_base` dicht nummeriert unter `g + 1`-Schlüsseln in eine SST (`*.stage.sst`, Einträge mit Seq 0, damit der Replay-Stand ST-01 nicht steigt) und meldet sie über `ManifestEntry::Add` an. Phase B ist **ein** `CompactCutover`-Frame (umgeschlüsselte Manifeste + Generationsschlüssel). Der Aktor lässt ihn nur zu, wenn `expected_mutation` gleich der letzten Mutation der Collection ist und kein Erasure-Auftrag die Collection berührt; sonst `Conflict` bzw. `Erased`. Phase A und Frame laufen unter `flush_mutex`. Beim Öffnen werden SSTs, deren Schlüssel alle einer Generation über der des Katalogs angehören, aus dem Manifest ausgetragen und gelöscht; `*.stage.*`-Dateien ohne Manifesteintrag ebenso.
- **Ersetzt/präzisiert.** Präzisiert `D-86` (Crash-Reihenfolge) und SPEC §5.4; ersetzt den Vorschlag `GenStage`/`GenActivate` aus `crates/contextra-store/PLAN.md` WPS-10.
- **Begründung.** Ein Frame ist der einzige Umschaltpunkt: vor ihm ist die Stage eine erkennbare Waise, nach ihm stellt das Replay `g + 1` aus Frame und Stage her. Zwei neue Manifest-Einträge hätten einen Formatwechsel und einen zweiten Umschaltpunkt bedeutet.
- **Verworfen.** Delta-Übertragung `(S_base, S_cut]` im Store (Zulassung weist stattdessen ab, der Aufrufer wiederholt); Stage-Marker im Frame (Formatänderung).
- **Gate / Rückfall.** `tests/fault/gen_cutover.rs` (T-CUT-1…3, veralteter Stand), `s2_live_state_equals_replay_state` mit Cutover über den Treiber. Rückfall: keiner.
- **Reversibilität.** mittel (Stage-Dateien sind ohne Formatwechsel ersetzbar).
- **Auswirkung.** WP `V4`/`F3.4` (Store WPS-10). Offen: physisches Entfernen der Generation `g`, Umschlüsseln der Vektor-/Text-Sichten (Engine), Befund `SB-24`.

### D-150 Graph-Sichtbarkeit nur über Scope und Kanten-Herkunft (Graph, 2026-12-10)

`E ✔ · C ◐ · T ◐ · M –`

- **Entscheidung.** Graph-Sichtbarkeit nur über QueryScope.allowed und Kanten-Herkunft (source: DocId). Der Graph führt keine eigenen Tombstones und keine TxId-Fenster; tx_valid_from/to, tombstoned_edges, visibility.rs und die AGT-GRAPH-001-Heuristik entfallen. Zurückgezogene Kanten bleiben bis zur Kompaktierung physisch, sind aber unsichtbar; physisch entfernt wird über GraphErasure (D-34). Business-Zeitfenster bleiben.
- **Ersetzt/präzisiert.** Präzisiert `D-72` und `E-53` für das Graph-Signal; entscheidet graph `PLAN.md` §5.3; behebt `GX-2` (Staging im Snapshot) und `GX-3` (TxId-Sichtbarkeit).
- **Begründung.** Ein Index ist eine abgeleitete Sicht (SPEC §6.9); eine zweite, eigene Sichtbarkeitslogik im Graph widerspricht dem Scope des Lesepfads und lief bereits auseinander. Der Port `GraphIndex` nimmt einen `SourceScope` (`AllSources`, `AllowedSources`); Mutationen laufen als `GraphBatch` mit genau einem `publish`.
- **Verworfen.** `CommitSeq`-Fenster je Kante (zweiter Sichtbarkeitsstand neben dem Scope); Beibehalten der Tombstones bis zur Kompaktierung.
- **Gate / Rückfall.** `tests/arch/tests/graph_entfernung.rs` `g5_graph_sichtbarkeit_ohne_txid` (`I-GRA-5`), Konformitätsfall `source_scope` in `contextra-testkit` mit Mutante `ScopeBlindGraphIndex`. Rückfall: keiner.
- **Reversibilität.** mittel (Port-Signatur und Batch-API).
- **Auswirkung.** WP `F3.7` (graph `G5`), Partner `contextra-ports`, `contextra-testkit`, `tests/arch`. Der Persistenz-Adapter (`graph_persist.rs`) schreibt bis `G7` weiter über `StorageEngine` mit `TxId`.

### D-152 Schlüsselzufall nur aus `OsRng`, Allowlist statt `Rng`-Port (Crypto, 2026-12-11)

`E ✔ · C ✔ · T ✔ · M –`

- **Entscheidung.** Zufall für Schlüsselmaterial (Salt, DEK, Nonce-Präfix, `install.key`, Löschschlüssel) stammt direkt aus dem Betriebssystem (`rand::rngs::OsRng`), nie aus dem deterministischen `Rng`-Port. Erlaubt ist das nur in `crates/contextra-crypto/src/{crypto, keys_file, install}.rs` und `crates/contextra-store/src/key_source.rs` (`OsKeyMaterialSource`, fail-closed). Scheitert die Entropiequelle, gibt es einen Fehler, keinen Rückfall auf schwachen Zufall.
- **Ersetzt/präzisiert.** Präzisiert SPEC §4 R-3 (Zufall nur über `Rng`) um eine benannte Ausnahme; setzt `crates/contextra-crypto/PLAN.md` Schritt 8 um.
- **Begründung.** Ein deterministischer, in Tests seedbarer `Rng` darf nie Schlüssel erzeugen: ein reproduzierbarer Seed macht Schlüssel vorhersagbar. Die Ausnahme ist als Liste festgeschrieben, damit sie kein Schlupfloch für weitere Nichtdeterminismen wird. Tests mit festen Schlüsseln nutzen `KeyManager::from_key` bzw. `try_new` (Feature `test-utils`) und Golden-Vektoren.
- **Verworfen.** Schlüsselzufall über den `Rng`-Port (vorhersagbar unter Testseeds); eigener `KeyRng`-Port in `ports` (zweiter Port ohne zweiten Anwendungsfall, `KeyMaterialSource` im `store` deckt den Löschkern ab).
- **Gate / Rückfall.** `tests/arch` `r3_osrng_nur_in_allowlist` (`OSRNG_ALLOWLIST`; weitere Fundstelle oder Eintrag ohne Treffer ist rot) mit Selbsttest `r3_osrng_gate_erkennt_verstoesse_und_veraltete_eintraege`. Rückfall: keiner.
- **Reversibilität.** hoch (Liste im Arch-Test).
- **Auswirkung.** `contextra-crypto` (I-CRY-6), `contextra-store` (`key_source.rs`), `tests/arch`.

---

## 1m. Supersede-Liste (ältere Einträge mit neuem Status)

Die Einträge bleiben in ihren Dateien stehen; ihre Überschrift trägt den Hinweis.

| Alt | Status | Neu | Was sich ändert |
| --- | --- | --- | --- |
| `D-29` | teilweise ersetzt | `D-131` | `WalHmac` entfällt (seit `D-92`). |
| `D-35` | teilweise ersetzt | `D-127` | `rayon::join` statt `tokio::join!` im Suchpfad (`D-72`). |
| `D-36` | teilweise ersetzt | `D-148` | Bench erbt `overflow-checks = true` (`D-87`). |
| `D-37` | teilweise ersetzt | `D-111` | Keine Migration ungescopeter Altbestände bis 1.0 (`D-92`). |
| `D-43` | teilweise ersetzt | `D-122` | Lösch-Gate mit Reparatur und Neuaufbau ab 20 %. |
| `D-49` | teilweise ersetzt | `D-111` | Keine Migration über `source_id` bis 1.0 (`D-92`). |
| `D-53` | präzisiert | `D-122` | `flat_threshold` ist Ziel, kein Messwert. |
| `D-59` | teilweise ersetzt | `D-121` | Nicht-Unterlegenheit, N = 450, gepaarter t-Test. |
| `D-61` | präzisiert | `D-125`, `D-139` | Sandbox für 1.0 verworfen, Worker-Prozess mit Limits. |
| `D-62` | teilweise ersetzt | `D-106`, `D-119` | Gate „WP in `TASKS.md`“ entfällt; Archiv-Extrakt-Dokument existiert nicht. |
| `D-64` | präzisiert | `D-124`, `D-140` | Rückholkatalog Z1–Z11. |
| `D-71` | Status korrigiert | `D-107`, `D-140` | „✔ Code“ war falsch: `QueryScope` fehlt im Code. |
| `D-77` | teilweise ersetzt | `D-109` | `checkpoint` bleibt eigenes Crate, kein Hardlink-Klon. |
| `D-100` | Status korrigiert | `D-107`, `D-133` | „✔ Code“ war falsch: `QueryScope` fehlt im Code. |
| `D-85` | präzisiert | `D-144` | `gui` verlässt den Workspace. |
| `E-57` | teilweise ersetzt | `D-123`, `D-139` | Blockmarker deterministisch; keine Sandbox in 1.0. |
