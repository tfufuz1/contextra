# Contextra: Beratungsbericht (Principal Rust Engineer)

Stand: 2026-12-05. Geklonter HEAD `ad9f3cd` ("Shell-Commit"). Toolchain 1.89.0.
Prüfart: **statisch, nicht kompiliert, nicht getestet.** Jede Code-Aussage wurde per `rg`/`sed` an der Zeile gelesen.

## 0. Vorab: Was die Belege hergeben und was nicht

| Quelle | Stand | Folge |
|---|---|---|
| Hochgeladener Audit | HEAD `fbd159d` | Weicht vom Klon ab. Aussagen sind nur dort bestätigt, wo es unten steht. |
| Benchmark-Evidenz `bench-20261205T071236Z-dbfc0e6d8` | Commit `dbfc0e6d8`, Arbeitsbaum dirty, `reproduzierbar: NEIN` | Beide Stände sind im Klon nicht mehr vorhanden. Er hat einen einzigen Squash-Commit. |
| Dieselbe Evidenz | 42 PASS, 2 FAIL, 106 PENDING, 1 INFO. Kopfzeile: "Zwischenstand (Lauf noch aktiv)" | **Korrektur:** Der Lauf war noch aktiv. PENDING heißt "noch nicht gelaufen" und ist kein Befund. Die Stress-Ergebnisse (§2) sind Zwischenstände. Leistungszahlen kommen erst mit dem fertigen Lauf. |
| `stress__store` | 4369 s, 73 min von 125 min Zwischenstand | Quellstand änderte sich während des Laufs. Das Ergebnis ist laut Harness "nicht dem Stand zuordenbar". |
| Ältere Ordner `micro-*`, `scale-*` | Commit `6dce125f4`, 4.12. | Keine Leistungszahlen für die Audit-Aussagen: Die 6 `micro`-Läufe haben 0–1 Schritt (der letzte endete mit `SignalAbort`). `scale-tiny` liefert nur Vektor-ANN, Qualität `INVALID` (100,5 °C, 1188 Swap-Seiten). |

**Konsequenz:** Die Leistungszahlen des Audits (11 ms Fusion, 800 µs gefiltert, 0,5 ms Hyperkante, redb ±3–7 %) sind durch die vorhandenen Ordner nicht belegt. Nach dem Ende des laufenden Benchmarks sind sie gegen die neuen Ergebnisse zu prüfen. Bis dahin stehen sie als ungeprüft.

## 1. Verifizierte Befunde (neu oder im Audit nur beschrieben)

| # | Datei:Zeile | Schwere | Befund | Beleg |
|---|---|---|---|---|
| F1 | `crates/contextra-mcp/src/tools_crud.rs:150` | **kritisch** | `contextra_delete` löscht nur den Basisschlüssel. Insert legt Chunks als `{id}:chunk:{i}` an (`server_tools.rs:276`). Die Antwort meldet trotzdem `"deleted": true`. Die Chunks bleiben auffindbar. Der Audit-Befund ist bestätigt. Die irreführende Erfolgsmeldung ist neu. | `col.delete(id).await` |
| F2 | `server_tools.rs:272–322` | **kritisch** | Mehrteiliger Insert läuft als Schleife aus einzelnen `col.insert`-Aufrufen. Das ist nicht atomar. Bricht Embedding oder Insert bei Chunk *i* ab, bleibt ein halbes Dokument zurück. Kein Rollback. | `for (i, chunk) in chunks.iter().enumerate()` |
| F3 | `tools_crud.rs:~139` | hoch | `_tenant_id` wird nur auf Vorhandensein geprüft und nie für Scoping genutzt. Mandantentrennung findet in diesem Pfad nicht statt. Das widerspricht der Enterprise-Positionierung. | `let _tenant_id = self.tenant_id.ok_or_else(...)` |
| F4 | `contextra-store/src/lsm/ops/compaction.rs:238–242` | **hoch (Logikfehler)** | Prune-Grenze des SSI-Registers: `min_read_snapshot().unwrap_or(u64::MAX).min(min_active_seqno())`. `min_active_seqno()` liefert `u64::MAX`, wenn kein Snapshot aktiv ist (`snapshot.rs:410–418`). `prune_through(u64::MAX)` gibt laut `ssi.rs:399–403` sofort `0` zurück. **Ein ruhendes System bereinigt das Register nie.** Es schrumpft nur durch Coarsening bei 80 %. Das erzeugt zunehmend grobe Präfixe und damit Schein-Konflikte. Am harten Limit (`ssi.rs:726`) werden alle Transaktionen mit ReadSet abgewiesen. `snapshot.rs:427` enthält die richtige Lösung (`min_for_compaction(current_seq)`) und wird hier nicht benutzt. **Statisch hergeleitet, nicht reproduziert.** | `seq_val.prune_through(prune_bound)` |
| F5 | `ssi.rs:726–733` | hoch | Die Kapazitätsprüfung steht vor der Konfliktprüfung und weist auch disjunkte Transaktionen ab. Das ist die dokumentierte M-7. Der Test dazu ist `#[ignore = "rot bis WP-03 Phase C (M-7)"]`. Das Stress-Skript führt ignorierte Tests mit aus. Der "FAIL" von `stress__mvcc` ist genau dieser bekannte Test und kein neuer Regress. | `ssi.rs:1054–1068` |
| F6 | `ssi.rs:762` | mittel | `validate_and_record` ist `#[deprecated]` und ruft kein Coarsening auf. Es ist toter Pfad mit abweichendem Verhalten. Entfernen. | |
| F7 | `fusion/types.rs:258–260`, `fusion/normalized.rs:191,202`, `engine/src/fusion.rs:21` | mittel | Das 1/3-Default steht an **vier Stellen**. Wer nur eine ändert, ändert das Verhalten nur teilweise. Das ist genau die Ursache der Audit-Aussage "Hybrid schlechter als Vektor". Auf eine Stelle zusammenführen: `FusionWeights::default()`. | `None => (1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0)` |

## 2. Fehler im Messsystem

| # | Befund | Beleg | Maßnahme |
|---|---|---|---|
| M1 | `chaos_power_cut` ist in allen 7 Läufen **rot**: "Could not locate chaos_writer binary". Der Test baut per `cargo build --example` im Standardprofil und sucht das Binary relativ zu `current_exe()` (`chaos_power_cut.rs:34–60`). Das scheitert bei abweichendem Profil oder Target-Dir. **Der wichtigste Crash-Recovery-Test liefert damit keine Evidenz.** | `data/flake__stress__store.json` | Im selben Profil bauen oder `CARGO_BIN_EXE_*` nutzen. Fehlt das Binary, ist das ein harter Fehler im Harness und kein Testfehler. |
| M2 | `group_commit_stress.rs:149` verlangt P50 eines Einzel-Writers mit echtem fsync unter 10 ms. Die eigene Probe in `env.txt` misst fsync-Median **13,1 ms**. Der Test ist auf dieser Hardware physikalisch nicht erfüllbar. | `env.txt: fsync_probe` | Schwelle aus der fsync-Probe ableiten, z. B. `p50 < k · fsync_median`, und nicht fest verdrahten. |
| M3 | Weitere Zeit-Assertions sind hardwareabhängig: `wal_observer.rs:162` (<50 ms), `campaign_stress_store.rs:329`, `wal_recovery_runtime_stall.rs:132` (50 % der Baseline). Bei 7 Läufen fallen sie "flaky" aus. | `flake__stress__store.json` | Funktionale Korrektheit und Timing trennen. Timing nur in Benchmarks prüfen, nicht in Gates. |
| M4 | 5 Tests laufen in `TIMEOUT` (`test_compaction_stress_and_gc`, `sstable_audit::...all_byte_positions`, zwei Proptests, ...). Auf 8 Kernen laufen 7 parallele Durchläufe mit Last. Ein Timeout belegt keinen Fehler, verdeckt aber echte Hänger. | dito | Timeout je Test nach Last skalieren. Proptest-Fälle über `PROPTEST_CASES` begrenzen. Einen Hänger separat melden. |
| M5 | Während des Laufs wurde der Quellstand geändert (`Quellstand seit Laufbeginn geändert`), der Lauf ging weiter. Das ist der Grund, warum die Stress-Zahlen nicht zuordenbar sind. | `summary.md` | Lauf auf einem eingefrorenen Worktree (`git worktree add`) statt im Arbeitsbaum, in dem entwickelt wird. |
| M6 | Der neuere Harness bewertet Qualität (`CLEAN`/`DEGRADED`/`INVALID`). Der Audit-Vorwurf (nur Exit-Code) gilt für `scale-tiny` nicht mehr. Offen: `harness_ann_synthetisch` steht bei Qualität `INVALID` weiter auf Status **PASS** (`scale-…/summary.md`). Ein ungültiger Lauf darf kein PASS sein. | `scale-20261204-6dce125f4/summary.md` | Status = FAIL, sobald Qualität `INVALID`. Negativtest mit künstlichem Swap-Delta. |

## 3. Ungeprüfte Audit-Aussagen (nicht übernehmen, bis gemessen)

HNSW-Reparatur verschlechtert Recall nach Löschungen. Schreibsperre in der Vektorsuche. Lineare SSI-Historie. Hyperkanten kopieren Tabellen. RRF-Allokation pro Treffer (11 ms bei 2×10k). 800 µs bei 1 % Filter. Alle Vergleiche mit redb. Teilweise ist die Struktur im Code sichtbar (`hnsw/arena.rs` hält vier getrennte `RwLock`s). Ein Beleg ersetzt das nicht.

## 4. Testkonzept (paranoid, ausgehend von den Befunden)

Tests prüfen **Invarianten**, nicht den vorhandenen Code.

1. **Lösch-Invariante (F1/F2):** Property-Test mit Modell. Zufällige Folge aus `insert(doc, n Chunks)`, `delete(doc)`, `erase(doc)`, Neustart. Nach jedem Schritt gilt: Kein Suchpfad (Vektor, Text, Graph, hybrid, Scan) liefert einen Chunk eines gelöschten Dokuments. `delete` auf ein Dokument mit n Chunks lässt n Chunks verschwinden. `"deleted": true` nur bei tatsächlichem Entfernen.
2. **Crash-Injection im Insert (F2):** Fehlerpunkt nach jedem k-ten Chunk (Embedding-Fehler, Insert-Fehler, Prozessende). Erwartung: entweder alle oder keine Chunks sichtbar, auch nach Recovery.
3. **SSI-Register (F4/F5):** (a) Test: Register füllen, flushen, ohne aktive Snapshots, danach `len()` muss sinken. (b) Test: Register an der Kapazität, disjunkte Transaktion muss durchgehen. (c) Differential-Test gegen ein naives Referenzmodell (volle Historie, O(n)).
4. **Mandantentrennung (F3):** Zwei Tenants, gleiche Dokument-IDs. Zugriff, Löschen, Suche dürfen nie über die Grenze wirken.
5. **Fusion (F7):** Ein Test, der prüft, dass alle Einstiegspunkte dieselben Default-Gewichte verwenden. Dazu Golden-Fälle: starker Vektortreffer darf durch schwachen Stichworttreffer nicht von Platz 1 fallen.
6. **Harness-Tests:** Ignorierte Tests getrennt führen und als "bekannt rot" ausweisen. Ein Lauf mit geändertem Quellstand ist ungültig. Fehlendes Hilfsbinary ist ein Harness-Fehler.

## 5. Benchmarks (was gemessen werden muss)

* **Laufenden Lauf abwarten**, dann Zahlen neu bewerten. Stress und Benchmarks getrennt planen, denn Stress hat im Zwischenstand 73 min belegt.
* **Einziger Messwert bisher:** `scale-tiny` zeigt `recall_at_10` 0,22 bei ef=10 und 0,53 bei ef=50, max. 0,947 (`INVALID`, daher nur Hinweis). Auf einem gültigen Lauf prüfen, ob ef=50 wirklich nur 0,53 erreicht. Das wäre für Produktion zu niedrig.
* **End-to-End mit echten Embeddings:** `ingest → Hybrid-Suche → Kontext-Paket` bei 10k, 100k Chunks. Auszugeben: P50/P95/P99, Recall@k gegen exakten Flat-Scan, RSS. Die Evidenz sagt selbst, Recall und Hybrid-gegen-Einzelsignal seien "nicht gemessen".
* **Qualität vor Tempo:** Hybrid muss das beste Einzelsignal auf einem deutschen Testkorpus schlagen (nDCG@10). Das ist ein Gate.
* **Gültigkeit:** Lauf ist FAIL bei Swap-Aktivität, Thermik-Drosselung, dirty Worktree, `MEMLOCK` zu klein für mlock-Profile (steht als Warnung in der Evidenz).
* **Hardware-Zielprofil:** 4 Kerne, 8 GiB, SATA/NVMe-SSD. Die Messmaschine hat 8 Threads und 9 GiB. Ein Lauf mit `taskset`/cgroup auf 4 Kerne und 8 GiB ist nötig.

## 6. Architektur und Code-Reduktion

1. **Ein Dokument-Manifest** (`doc_id → [chunk_ids]`) in derselben WriteBatch wie die Chunks. Löschen, Erase, Update lesen das Manifest. Das schließt F1 und F2 gemeinsam und ist die Grundlage der vertikalen Integration.
2. **Eine Sequenznummer pro Anfrage**, aus der eine Bitmap erlaubter Chunks entsteht (Rechte, Löschstatus, Taint). Sie geht an alle Suchpfade. Das ist der echte Vorteil der Eigenbauten gegenüber einem zusammengeklebten Stack. Er entsteht erst, wenn Manifest und Mandantenprüfung (F3) stehen.
3. **Löschen:** Tote Pfade entfernen: `validate_and_record` (F6), die vierfache Default-Gewichtung (F7). Beide ändern kein Verhalten und senken die Fehlerfläche.
4. **Namen:** `validate_and_record` und `validate_and_register` unterscheiden sich in einem Wort, aber nicht im Namen nach Zweck. Nach dem Entfernen bleibt `register` mit `Registration`-Guard.
5. **Reihenfolge laut Audit bleibt richtig:** Speicher einfrieren, Manifest, dann Ingest und Kontext-Packer. Ich ergänze: **erst Harness reparieren (M1–M5)**, sonst fehlt der Beleg für jede weitere Änderung.

## 7. Prioritäten

| Prio | Aufgabe | Aufwand | Abschlusskriterium |
|---|---|---|---|
| P0 | Harness: M1, M5, ignorierte Tests trennen | klein | Ein vollständiger, gültiger Lauf mit Benchmarks |
| P0 | F1/F2 Manifest plus Tests §4.1/4.2 | mittel | Lösch-Invariante grün über Neustart |
| P0 | F4 Prune-Grenze (`min_for_compaction`) plus Test §4.3a | klein | Register schrumpft ohne aktive Snapshots |
| P1 | F3 Tenant-Scoping plus Test §4.4 | mittel | Kein Zugriff über Tenant-Grenzen |
| P1 | F5 M-7 beheben, `#[ignore]` entfernen | mittel | Test grün |
| P1 | F7 Gewichte vereinheitlichen, Hybrid-Qualitätsgate | klein | nDCG-Gate grün |
| P2 | Audit-Performance-Aussagen messen, dann erst optimieren | offen | Zahlen aus gültigem Lauf |

## 8. Prüfumfang und Grenzen

* **Gelesen:** `ssi.rs`, `snapshot.rs`, `compaction.rs` (Flush-Teil), `tools_crud.rs`, `tools_erase.rs`, `server_tools.rs` (Insert), Fusion-Defaults, Teile von `chaos_power_cut.rs`, `group_commit_stress.rs`, Evidenz-Dateien (`summary.md`, `env.txt`, `flake__*.json`).
* **Nicht geprüft:** Alle Benchmarks, Vektor-/HNSW-Interna, Text-Engine, Graph, Crypto, `contextra-engine`-Suchpfade, GUI, Infer-HTTP, Windows/macOS-CI.
* **Hinweis:** Statisch, nicht kompiliert, nicht getestet. F4 ist eine Herleitung aus dem Code. Vor einer Korrektur mit einem Test nachweisen.
