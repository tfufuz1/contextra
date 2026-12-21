# D-207 — Speicherkern: ein Log, ein Schlüsselindex, ein Publikationspunkt

**Status:** Zielentwurf Format 9S (bedingter Fallback `O2`), **revidiert 2026-12-21 durch [`D-211`](D-211-single-truth-8r-architekturentscheid.md):** Verbindliche 1.0-Zielarchitektur ist **`O7 — Single-Truth-8R`** ([`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md)); Format 9S (Abschnitt 3) wird ausschließlich bei Eintritt einer Umkehrbedingung aus Abschnitt 1.5 gebaut · **Store-Status (`C-01`):** Der Store-Kern (Format 8) ist gegen Prozessabsturz und Fehlerinjektion geprüft; Stromausfall-Festigkeit auf Blockgeräten und Dauerhaftigkeit bei 100.000 Dokumenten sind noch nicht nachgewiesen (Abnahme `B-539`). · **Ersetzt bei Neubau (`O2`):** `D-182`, `D-184` (Stufen 3 und 4) · **Ändert:** `D-183`, `D-187`, `D-188`, `D-192`, `D-193`, `D-195`, `D-196`, `D-197`, `D-199`, `D-200`, `D-201`, `D-202`, `D-203` · **SPEC:** §2.5, §4, §5, §9, §10, Anhang A

**Kurzfassung.** Dieses Dokument legt fest, wie ein neuer Kern von `contextra-store` aussähe und wann er gebaut wird. Der heutige Kern wurde nach dem letzten großen Messlauf in 100 Commits umgebaut und in dieser Form nie vollständig geprüft. Deshalb entsteht vor der Abnahme kein neuer Kerncode. Der Zielentwurf: ein anfügendes Wert-Log als einzige Wahrheit, darüber ein kleiner Schlüsselindex mit Zeigern ins Log und genau ein Publikationspunkt (Superblock). Textindex, Vektorindex und Metadaten werden zu Cache-Dateien, die aus dem Log neu entstehen können. Damit entfallen doppelte Speicherung, doppelte Verdichtung und doppelte Löschung. Bei einem Neubau bleibt der heutige Kern bis zur Umschaltung in Welle 3 im Produkt; es gibt keinen Code in diesem Dokument, nur Verträge.

**Evidenz-Kennzeichen an Zahlen:** `[V]` am HEAD, in `evidence/` oder `target/` verifiziert · `[P]` im Repository prüfbar, hier nicht nachgerechnet, oder begründeter Startwert · `[R]` These aus einer Recherche · `[H]` eigene Schätzung. Jede Festlegung, die auf `[R]` oder `[H]` ruht, hat eine Kippbedingung.

---

## 0. Grundlage

### 0.1 Annahmen

| Nr. | Annahme | Kippt, wenn |
| --- | --- | --- |
| A1 | Version 0.1.0, keine Bestände im Feld. Ein Formatbruch ist zulässig; Format-8-Bestände werden abgelehnt, nicht migriert. | Ein Pilot betreibt Format 8 mit nicht wiederbeschaffbaren Daten. Dann kommt ein Exportwerkzeug im alten Kern vor Welle 3. |
| A2 | Harte RAM-Grenzen: `Micro` 128 MiB, `Edge` 512 MiB, `Standard` und `Regulated` 4 GiB, Summe aller Teilbudgets ≤ 0,88 · `max_ram_mb`. Überlauf heißt Rückstau oder Fehler, nie Abbruch durch das Betriebssystem. | – |
| A3 | Tier 1 ist Linux mit `ext4` oder `XFS` auf NVMe oder eMMC, dazu Jetson Orin/Thor mit gemeinsamem Speicher. Windows und macOS liegen außerhalb der Gates. | Erster Windows-Pilot (`B-33`). |
| A4 | Ein Prozess je Store-Verzeichnis, ein Mandant je Verzeichnis (`INV-TENANT-2`). | – |
| A5 | Die Umsetzung erfolgt überwiegend durch Agenten. Aufwand steht deshalb als Code-Umfang und Mindest-Messlaufzeit, nicht in Personenwochen. Die in den Recherchen genannten 20 und 52 Wochen [H] für die Verifikationsstufen sind nicht übernommen. | – |

### 0.2 Korrekturen an den Eingangsdaten

Geprüft an `43d8590ab` (**Statisch geprüft**, sofern nicht anders genannt).

| Behauptung | Befund am HEAD |
| --- | --- |
| SPEC §5.4: Lesepfad per `mmap`, Cache `SieveCacheBackend` | Überholt. `use_mmap: false` ist Vorgabe, `S3FifoCacheBackend` ist aktiv. Offen ist nur `O_DIRECT`. |
| SPEC §5.1: Manifest-Magic `MFMN` | Geschrieben wird `CMAN`; `MFMN` ist die lesbare Altform. |
| SPEC §5.2: WAL-Ende-Vorgabe `Fail` | Vorgabe im Code ist `Quarantine`. |
| SPEC §9.1: Argon2id `p = 4` ab `Edge` | `KdfParams::DEFAULT` hat `p_cost: 1`. |
| SPEC §3.1: `DocId` 128 Bit | `u64` (`D-206`). |
| SPEC §6.1: Text 0,65 / Vektor 0,35 | `fusion.rs` setzt Vektor 1,0, Text 0,65, drittes Signal 0,35. Änderung erst nach Recall-Messung (`D-206`). |
| SPEC §5.1: `STORE_FORMAT` bleibt über 1.1 eingefroren | Die Begründung war Bestandsschutz. Nach A1 gibt es keinen Bestand; der Freeze beginnt mit Format 9. |
| „Dateigrößen-Kappe vorhanden“ | `MAX_FILE_BYTES` kommt im Code nicht vor, `erase_reserve_bytes: 0`, `reject_cow_fs: false`. |
| Durchsatzwerte aus „Quelle D“ (25,6 Commits je `fsync`, 45,7 Allokationen, Scan 132,4 µs) | Gemessen auf einer VM mit 2 vCPU an `868a64362`, vor der Umstellung auf `Bytes`. Zählwerte und Verhältnisse tragen, absolute Zeiten nicht. → M3 |
| Evidenzlauf „B4/0“ als 4-MiB-Writes zitiert | Gemessen wurden 4-**KiB**-Writes in eine genullte 4-MiB-Datei. |
| Spalten „@50k“ und „@100k“ im 10k-Vergleich | Derselbe 10k-Korpus. Für 100.000 Dokumente gibt es nur einen Abbruch, keine Messung. |
| `SIGKILL`-Vergleich gegen SQLite: 5 quittierte Schreibvorgänge | Überholt. Nach der Korrektur des Werkzeugs (`c5244a464`, `2f157f8a6`): 30 Zyklen, 3.859 Bestätigungen, 0 verloren, 0 halbe Commits, 0 verweigerte Öffnungen (`target/reports/storebench-acks/r.md`). Der Korpus war klein (200 Abschnitte). Das belegt Prozessabsturz, nicht Stromausfall: `SIGKILL` lässt den Page Cache intakt. |
| 10-Stunden-Lauf vom 07.12. (`audit-20261207T025943Z-357fd4207`) als Ist-Stand | Er misst `357fd4207`. Seitdem änderten 100 Commits `contextra-store/src` um +17.174/−17.832 Zeilen; `CSG2`-Segmente, Öffnen ohne vollen Replay, Hintergrund-Zusammenführung, Vorabnullung und `RESERVE` kamen erst danach. Er taugt als Vergleichspunkt, nicht als Beleg für HEAD. |
| `competitive_kv`, `wal_bench`, `lsm_concurrency_bench` aus diesem Lauf | Liefen auf `tmpfs`, also ohne echtes Sichern: 29,9 µs je Commit, im selben Lauf auf `ext4` 5,2 ms. Betroffen sind „gemischte Last 27,36 gegen 32,13 ms“, „Wiederanlauf 2,82 gegen 0,2 ms“ und die Commit-Raten mit 16 und 32 Schreibern. → `B-1066` |
| „Suche unter Schreiblast“ 24,7 / 61,7 gegen 1.306 / 2.611 ms | Das Werkzeug hält Schreiber und Sucher hinter einer gemeinsamen Sperre. SQLite läuft zudem in eine wachsende Warteschlange: dreifache Anfragezahl, p95 von 2,9 auf 13,4 s. Beide Werte sagen nichts über den Store. → `B-1100` (Werkzeug korrigiert, Neumessung offen) |
| „Speicherspitze 129,5 MiB bei 8,85 MiB Nutzlast“ | 129,5 **MB**, gemessen als Zuwachs eines Testprozesses mit 941 MB Grundlast und parallelen Nachbartests. Seit `88e397d88` läuft der Test allein in einem Kindprozess. Kein Beleg für den Store. → M4 |
| „Abbruch bei 100.000 Dokumenten“ | Am 07.12. Abbruch nach 159 s innerhalb der ersten 10.000 Dokumente, vor den Umbauten. Am 12.12. liefen 30.000 Dokumente (128 d) mit 148 MiB durch. Für HEAD ist 100.000 **ungeprüft**. |
| `open()` 327,7 ms „des Stores“ | Das ist die Öffnungszeit des ganzen Produkts. Nachmessung: Median 325 ms (n = 7). Im Mitschnitt entfallen rund 27 ms auf Manifest, Log und Zustand; der Rest ist das Laden der Text- und Vektorindizes und der Datensatz-Scan der Engine. |
| „9 bis 10 wackelige Store-Tests“ (05./06.12.) | Überwiegend Zeitlimits und Latenzgrenzen unter Last, keine falschen Ergebnisse. Offen bleibt `proof_concurrent_flush_and_truncate_no_panic`; er wird in der Abnahme 20-mal wiederholt. |
| Löschvergleich „0 Treffer bei beiden“ | Der Scan suchte nur Großschreibung. Nachmessung: Bei SQLite bleibt der kleingeschriebene Term nach `DELETE`, `secure_delete` und `VACUUM` im FTS5-Index stehen, bei Contextra 0 Treffer. → `B-1101` (Werkzeug korrigiert, der neue Test bestätigt den Befund) |
| Flash-Schreibverstärkung 1,6–1,7× [R] | Die Rechnung lässt die 4-KiB-Mindestschreibung je `fdatasync` und die Vorabnullung weg. Korrektur in 2.3. |

### 0.3 Namensräume der Befunde

Die Recherchen vergeben Nummern doppelt. Dieses Dokument trennt:

- **`AW`** = W-Liste aus „Entwurf und Spezifikation von contextra-store v2“ (AEGIS-KV), Nummern 01 bis 07.
- **`LW`** = W-Liste aus „Entscheidungsreife Lösungsarchitektur für Contextra“, Nummern 01 bis 09.
- **F01–F31, N01–N10** = Register aus „Neuentwurf Speicherkern für Physical AI und Agenten“.
- **SW-xx** = Register aus „… für die acht ungelösten Kernprobleme“. Die Nummern 04, 06, 08, 09, 10 und 12 sind im Repository nirgends definiert; sie lassen sich nicht zuordnen und gelten hier als leer.
- Die in den Recherchen vorgeschlagenen Kennungen D-206 bis D-214 sind Vorschläge ohne Geltung. Vergeben sind `D-206` (types-Angleichung), dieses Dokument (`D-207`) und `D-208` (Wurzelkorrektur, Hybrid-Entscheidung & Implementierungsspezifikation).

### 0.4 Berührte Entscheidungen

| Kennung | Wirkung | Grund |
| --- | --- | --- |
| `D-180` | bestätigt | Ein Kern für beide Einsatzwelten; D-207 macht ihn kleiner. |
| `D-181` | bestätigt | Einzeldokument je Entscheidung. |
| `D-182` | ersetzt | `staging/`, `flush_mutex` und Manifest entfallen; Publikation nur über den Superblock (E4). |
| `D-183` | geändert | Das Orakel (genau die bestätigten Commits) bleibt; es gilt für das neue Log, dazu Geräte-Ebene (E10). |
| `D-184` | geändert | „Messen zuerst“ und das Taint-Argument bleiben. Stufen 3 und 4 entfallen, weil Indizes Cache-Dateien mit Nachspielen sind (E1). |
| `D-185` | bestätigt | Der Kern nutzt `DetMap`; `ahash` und `rand` verschwinden aus dem Store. |
| `D-186` | bestätigt | Frist und Anytime liegen oberhalb des Kerns. |
| `D-187` | geändert | Warteschlange bleibt in der Fassade; der Leerungs-Task reicht die Stufe an die Schreibspuren des Kerns weiter (E7, E9). |
| `D-188` | geändert | Quelle und Boot-Zeit stehen zusätzlich im Record-Kopf; die `_ctx.`-Felder bleiben Wahrheit für die Suche (E7). |
| `D-189` | bestätigt | `RetentionPin` ist von Lese-Pins getrennt. |
| `D-190` | bestätigt | C-ABI unberührt. |
| `D-191` | bestätigt | Austauschbare Schlüsselquelle; sie liefert die Wurzel für den Epochen-Schlüssel (E6). |
| `D-192` | geändert | Neue Teilbudgets, kein `mmap`-Schalter, Zeigertabelle statt Wert-MemTable (3.8). |
| `D-193` | geändert | Sicherung = Checkpoint-Satz plus Löschliste; die Wiederherstellungssperre ist Teil des Formats. |
| `D-194` | bestätigt | Dreischritt: ergänzen, umstellen, entfernen. |
| `D-195` | geändert | Gate A fordert den neuen Kern; WAL-Recycling fällt weg. |
| `D-196` | bestätigt, geschärft | `O_DIRECT` + S3-FIFO (128-B-`CachePadded`) bleibt. Neu: `mmap` auch nicht als Schalter; aktives Log `4-KiB`-gepuffert oder `O_DIRECT\|RWF_DSYNC` (`4 KiB`) nach `EXP-1`/`M5` (E3). |
| `D-197` | geändert | Dokumentsperre bleibt. Die Suche nach alten Fassungen läuft über den Schlüsselindex statt über Seitenscans. |
| `D-198` | bestätigt | Der Kern ist synchron und wird vom `ComputePool` gerufen. |
| `D-199` | geändert | Reihenfolge beim Herunterfahren bleibt, Ziel ist ein sauber markierter Superblock. |
| `D-200` | geändert | Naht 1 bindet an Format 9 statt an den Freeze von Format 8. `redb`/`sled` bleiben als Produkt-Backend ausgeschlossen. |
| `D-201` | geändert | Budget, Reserve, Poison-Regel bleiben. WAL-Recycling, CRC-32C-Schalter und `compat_flags` in Format 8 entfallen. |
| `D-202` | geändert | `boot_epoch` liegt im Superblock; `f32` wird aus dem Log-Record gelesen, nicht aus einem zweiten Segment. |
| `D-203` | geändert | Subject-DEK und Nachweis bleiben; neu sind Epochen-Schlüssel, Key-Commitment, Doppel-Checkpoint vor `Purged` und Löschfrist. |
| `D-204` | bestätigt | Nur die Rangliste der Locks wird ersetzt (3.5). |
| `D-205` | bestätigt | `_ctx.relations` bleibt abgeleitete Sicht. |
| `D-206` | bestätigt | – |
| `D-94`, `D-98`, `D-109` | bestätigt | Kein Sequenz-Sentinel, Platzreserve, Sync nur in `contextra-sys`. |
| `D-83`, `D-158` | geändert | Schutz vor Schlüssel-Wiederverwendung über die globale `CommitSeq` statt über einen dauerhaften `doc_key`. |
| `D-174` | bestätigt | `pread` mit Block-Cache. |
| `D-175` | geändert | Formatbruch auf 9, danach Migrationspflicht ab 1.0. |
| `D-176` | bestätigt | `ReadOnlyDegraded` statt Vergiftung bei vollem Datenträger. |

---

## 1. Grundentscheidung E0

### 1.1 Votum (revidiert 2026-12-21 durch [`D-211`](D-211-single-truth-8r-architekturentscheid.md))

**Gewählte 1.0-Zielarchitektur: `O7 — Single-Truth-8R` mit VoI-gegatetem Stufenpfad (`D-211`, [`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md)).** Statt der früheren binären Alternative „unreduziertes Format 8 mit `CSG2` härten vs. sofortiger Vollneubau Format 9S“ wird Format 8 gezielt auf `MFW5`-WAL + `SSTable V5` + atomares `MANIFEST` v3 als alleinige Wahrheit reduziert (`CSG2`/`ACT7`/`use_mmap` entfernt, `0 tokio` im Store) und anschließend nach Abschnitt 1.5 abgenommen. Der nachfolgende Zielentwurf Format 9S (Abschnitt 3) bleibt als **bedingter Fallback `O2`** vollständig spezifiziert, falls eine Umkehrbedingung aus Abschnitt 1.5 eintritt.

| Für den Neubau | Gegen den Neubau |
| --- | --- |
| Jeder Inhalt liegt doppelt auf der Platte (SSTable und `CSG2`). Daraus folgen zwei Verdichter, zwei Löschwege und eine Publikation über mehrere Dateien [V]. | Nach den Korrekturen bis 17.12. kein Verlust und kein verweigertes Öffnen bei 50× `SIGKILL` / 4.788 Bestätigungen [V]. |
| `B-511` gehört in diese Fehlerklasse. Zwei Wege sind geschlossen, vollständig reproduziert ist der Fehler nicht. | Ersetzt würden rund 41.400 Zeilen, in die bereits viele Korrekturen geflossen sind. Ein neuer Kern beginnt die Fehlersuche von vorn. |
| Schreibverstärkung 5,5 bis 10× bei 10.000 Dokumenten [V, n = 3]; Ziel ≤ 3,5× [P]. | SQLite liegt beim selben Test bei rund 30×. Sammeln mehrerer Dokumente je Commit dürfte einen Teil der Differenz zum Ziel ohne neues Format schließen [H]. |
| Das Byte-Layout löst auch Löschfrist, Boot-Epoche und Key-Commitment. | Kaltstart und RAM hängen überwiegend an den Indizes. Der Neubau verbessert sie nicht von selbst. |

**Was nicht als Argument zählt:** Geschwindigkeit gegen `redb` (auf `ext4` gleichauf beim sequenziellen Schreiben, sonst je nach Last vor oder hinter `redb`), die Fehler im Mandanten-Decoder, in Zählergrenzen und im Längenfeld des Löschjournals. Diese sind behoben und wären in jedem Kern möglich.

### 1.2 Andere Wege

| Weg | Warum nicht | Wann doch |
| --- | --- | --- |
| **Pfad A: Härten** (Manifest atomar, `DurableFileWitness`, Teilstart, Blocked Bloom, Stop-Loss) | Nicht verworfen. Schließt die Einzelbefunde, behält aber Doppelspeicherung, Doppelverdichtung und Doppel-Löschung; jede Änderung am Löschweg kostet weiter zweimal. | Wenn die Abnahme nach 1.5 besteht. |
| **`redb`-Hybrid** | Copy-on-Write-B+Baum mit 44–60× Schreibverstärkung [R] auf zufälligen kleinen Werten; freie Seiten behalten alte Inhalte bis `compact()`, das widerspricht der Löschzusage; kein `O_DIRECT`. | Fallback F2, nur für den Schlüsselindex. |
| **SQLite + FTS5 + `sqlite-vec`** | Suche mit 8 Threads p95 260–295 ms gegen 17–18 ms [V, n = 3]; Schreibverstärkung rund 30× [V]; gelöschte Terme bleiben in der geprüften Konfiguration im FTS5-Index lesbar [V]. Ehrlich dagegen: Öffnen 1 ms und 9 MiB RAM sprechen für SQLite. Die FTS5-Option `secure-delete` ist nicht geprüft. **Offen benannt:** Die vorab festgelegte Regel von `storebench` ergibt „Wechsel“ (0 von 4 Kriterien, nach der Korrektur des Löschscans 1 von 4, nötig sind 2). Wir folgen ihr nicht, weil sie das ganze Produkt statt des Kerns misst (RAM und Kaltstart hängen an den Indizes) und weder Suchlatenz unter Parallelität noch Schreibverstärkung wertet. | Der heutige Kern scheitert in der Abnahme **und** ein Neubau scheitert an Welle 1, oder SQLite besteht AB-6 mit FTS5-`secure-delete` und erreicht die Suchziele aus 5.1. |
| **Reines Bitcask** (alle Schlüssel im RAM) | Einfachster Entwurf, aber Beobachtungsdaten wachsen über die RAM-Grenze, und 1.2 bräuchte einen zweiten Formatwechsel. | Der gewählte Index verhält sich bei kleinen Beständen genauso, weil alle Blöcke in den Cache passen. |

### 1.3 Was der neue Kern ist

```
            CommitTicket                          Leser (ComputePool, synchron)
                 ▲                                        │
 P0 P1 P2 P3     │                                        ▼
 ──────────► Commit-Thread ──► aktives Log ──► StoreView (Arc) ──► S3-FIFO ──► O_DIRECT
                 │                  │              ▲
                 ▼                  ▼              │ Tausch unter VIEW
            Zeigertabelle ──► Wartungs-Thread ─────┘
                              │  Schlüssellauf · Umlagerung · Index-Cache
                              ▼
                        ckpt-<id>.cckp ──► store.sb (Platz A/B)   ← einziger Publikationspunkt
```

**Wahrheit:** Log-Segmente, Löschsperren und Zähler im Checkpoint, Schlüssel unter `keys/`. **Ableitbar:** Schlüssel-Läufe, Text-, Vektor-, Metadaten- und Sichtbarkeitsdateien.

### 1.4 Code-Bilanz je Modul

„Behalten“ heißt übernommen mit Anpassungen. Bestand `[V]`, Neubau `[H]` ± 25 %.

| Bestand in `crates/contextra-store/src` | LoC | Behalten | Abgelöst | Nachfolger | Neu [H] |
| --- | ---: | ---: | ---: | --- | ---: |
| `lsm/` | 12.577 | 0 | 12.577 | Commit-Thread, Schreibspuren, OCC, Sichten, Cursor, Öffnen | 3.800 |
| `erasure/` | 6.654 | 832 | 5.822 | `gate.rs`, `filter.rs` bleiben; Journal und beide Purge-Wege werden ein Löschlauf | 1.000 |
| `sstable/` | 4.371 | 590 | 3.781 | `block_cache.rs` bleibt; Schlüssel-Läufe ohne Bloom | 1.400 |
| `compaction/` | 4.050 | 0 | 4.050 | Umlagerung und Lauf-Zusammenführung | 1.000 |
| `manifest/` | 3.888 | 0 | 3.888 | Superblock und Checkpoint | 1.300 |
| `txn/` | 3.422 | 0 | 3.422 | Lese-Pins mit Ablaufzeit | 300 |
| `wal/` | 2.671 | 0 | 2.671 | Log-Segment und Frame-Kette | 1.800 |
| `csg2.rs`, `segments.rs`, `vis_table.rs`, `time_index.rs` | 1.634 | 0 | 1.634 | Index-Cache-Container | 300 |
| `memtable.rs` | 1.156 | 0 | 1.156 | Zeigertabelle (ein Schreiber, keine Shards) | 300 |
| `record.rs`, `tenant_codec.rs` | 1.817 | 0 | 1.817 | Record-Codec | 600 |
| `io_seam*`, `budget.rs`, `io_budget.rs`, `system_pressure.rs` | 1.879 | 1.879 | 0 | unverändert, erweitert um `O_DIRECT` | 0 |
| `file_lease.rs`, `key_source.rs`, `loom_api.rs`, `limits.rs`, `util.rs`, `sealed_blob.rs`, `sync.rs` | 899 | 899 | 0 | unverändert | 0 |
| `lib.rs`, `engine/`, `sstable.rs`, `compaction.rs` | 604 | 0 | 604 | Crate-Wurzel, Konfiguration, Latest-Value-Register | 600 |
| **Summe** | **45.622** | **4.200** | **41.422** | | **12.400** |

Ergebnis rund 16.600 LoC statt 45.622 [H], also etwa 64 % weniger. In den 45.622 stecken 7.003 LoC in Testverzeichnissen [V].

**Wirkung auf andere Crates:**

| Crate | Bestand | Wirkung |
| --- | ---: | --- |
| `contextra-ports` | 5.033 | `StorageEngine` (25 Methoden mit Boxed Futures) wird durch zwei schmale synchrone Traits ersetzt; Index-Cache-Port neu (3.2). |
| `contextra-vector` | 12.623 | Keine `f32` in eigenen Segmenten, Graph hält nur Topologie; eigener Dateischreibweg entfällt (E2). |
| `contextra-text` | 11.976 | Segment liefert Bytes an den Index-Cache-Port; Postings blockweise lesbar. |
| `contextra-engine` | 9.957 | `EngineApplier` arbeitet auf geliehenen Scheiben; `FrozenViews`-Kopien entfallen; Löschkette ruft einen Löschlauf. |
| `contextra-graph` | – | Nutzt heute `StorageEngine`; wird beim Entfernen des Traits auf `KvRead` umgestellt. |

**Übernommen aus dem Bestand:** OS-Insel `contextra-sys`, `S3FifoCacheBackend`, dreiwertiges `CommitOutcome`, Erkenntnis der Vorabnullung (2,11 ms statt 5,46 ms [V]), Lints, 10 Fuzzer, Loom-Gerüst, Differenztests gegen `redb`, Löschmatrix mit Markerdaten.
**Gestrichen:** `txn/buffer.rs` und alle SSI-Methoden, `FrozenCollectionView` mit `Vec<f32>`, Scan-Rückgabe als Vektor, parallele Verdichtung von SSTables und `CSG2`, fester Bloom-Filter, `u64::MAX`-Sentinels, unsichere Vorgaben, direkte Abhängigkeiten `ahash`, `rand` und `tokio`.

### 1.5 Dreistufige Abnahme und Entscheidungsregel (revidiert durch `D-211`)

**Vorbedingung (Phase 0 VoI):** Vor Abnahme oder Formatwechsel liegen valide, swap-freie (`MemorySwapMax=0`, `n ≥ 5`, sauberer Commit) Messungen für `M4`, `M7`, `EXP-1`/`EXP-2` (über `/sys/block/*/stat`, cgroup v2 `io.stat`, NVMe SMART / eMMC `EXT_CSD`) und `EXP-3` vor. Läufe mit Status `INVALID` sind für jede Entscheidung gesperrt.

**Prüfling:** Abgenommen wird der auf **`Single-Truth-8R`** (`D-211`, [`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md)) reduzierte Speicherkern (`MFW5`-WAL + `SSTable V5` als alleinige Wahrheit, `CSG2`/`ACT7` und `use_mmap` entfernt, `IndexCache` mit `Z-9`-Trennung, `0 tokio` im Store, `keys/subjects.kdb` + Lethe/FADE-SST-Compaction).

| Nr. | Prüfung | Bestanden, wenn |
| --- | --- | --- |
| AB-1 | Alle Store-Tests, Fault-Injection, Loom/Shuttle, `p6_full_*`; nebenläufige Tests 20-mal; jeder Fuzzer 1 h | 0 rot. Reine Latenzgrenzen zählen nicht als Korrektheit und wandern in die Benchmarks. |
| AB-2 | ThreadSanitizer, AddressSanitizer und Miri für `contextra-store` (**target-weise sequenziell** mit cgroup v2 `MemoryMax=6G` und `MemorySwapMax=0`, nie `ulimit -v`; ASan `quarantine_size_mb=16:detect_leaks=1` ohne RSS-Assertion; TSan `history_size=4:halt_on_error=1`; Miri ausschließlich auf `InMemoryVfs`-Partition `B-542`, `< 180 s`) | 0 Befunde |
| AB-3 | `SIGKILL` bei mindestens 10.000 Dokumenten während Flush und Compaction, danach LazyFS (`≥ 300` Zyklen) sowie `dm-log-writes` (`--check fua`) und `dm-flakey` (`EIO` / `fsyncgate`) | je `≥ 3.500` Bestätigungen, 0 verloren, 0 halbe Commits, 0 verweigerte Öffnungen, `Poisoned` nach `EIO` |
| AB-4 | 10 × 100.000 Dokumente (384 d): laden, hart beenden, öffnen, `doctor` | 10 von 10 ohne Befund |
| AB-5 | Schreibverstärkung M1 (`EXP-1`/`EXP-2`) auf NVMe und eMMC über `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD (nie `/proc/self/io`), `grp = 1` (2–3 KiB); `grp = 16` zur Information | `< 6,0×` ohne Sammeln (Ziel `≤ 3,5×`) |
| AB-6 | Physisches Löschen (100 Erases @30k und @100k) inkl. 100 % vollem Loopback-`ext4` mit `RESERVE 20/72/264 MiB` | `0` Restbytes (2-stufiges `verify-erased` mit Positivkontrolle), 100 Erases @30k `≤ 5 s`, geschriebene Bytes `≤ 3×` Zielformat |

**Zählregel (struktureller Defekt):** Ein struktureller Defekt ist ein bestätigter Datenverlust, ein verweigertes Öffnen oder ein `verify-erased`-Restfund aus dem Zusammenspiel von WAL, SSTable, Manifest und Dateilöschung **während** der eingefrorenen Abnahme `AB-1` bis `AB-4` (Vorab-Fixes vor dem Einfrieren zählen prozessual nicht mit; die architektonische Konsequenz aus den historischen `B-511`-`CSG2`-Defekten wird vorab durch Entfernung von `CSG2` vollzogen).

| Ergebnis | Entscheidung |
| --- | --- |
| `AB-1` bis `AB-4` bestanden (max. ein einmalig behobener struktureller Defekt), `AB-5` (`< 6,0×`) **und** `AB-6` bestanden | **`Single-Truth-8R` für Release 1.0 freigeben.** Abschnitt 3 (`Format 9S`) bleibt bedingter Entwurf. |
| `AB-1` bis `AB-4` und `AB-6` bestanden, jedoch `AB-5` verfehlt (`Block-WA ≥ 6,0×` bei `grp = 1`) | **Inkrementelle Value-Separation (`Blob-V6`):** Auslagerung von Werten `≥ 1.024 B` in `.ctxb`-Blob-Segmente ohne Format-9S-Neubau (`docs/SPEC-IMPL-8R.md §11.2`, Stop-Loss `≤ 9 PW`). |
| Ein **zweiter** struktureller Defekt in `AB-1` bis `AB-4` am eingefrorenen `Single-Truth-8R`-Prüfling **oder** gemeinsames Scheitern von `AB-5` **und** `AB-6` **oder** Überschreiten des Phase-3-Aufwandsbudgets (`> 10 PW`) | **Bedingter Fallback `O2` (`Format 9S` / `kern9`):** Neubau nach Abschnitt 3 in Wellen 0–3. |

- **F2 (Notfall-Fallback):** Bleibt ausschließlich schlafender Notfall-Fallback, falls sowohl `O7` als auch der `O2`-Schlüsselindex scheitern (`D-208 §2.1`). Hinweis `K-01`: `redb 5.0.1` erfordert MSRV `1.90` — bei etwaiger Aktivierung von `F2` entweder `redb 2.6.x` (Rust-`1.89.0`-kompatibel) pinnen oder Toolchain-Upgrade `≥ 1.90.0` explizit beschließen.
- **Stop-Loss (`O2` Welle 1):** Endet ohne Verlängerung bei `> 9.000` neuen **Produktions**-LoC (ohne Tests/Harness) oder rotem Verifikations-Gate nach drei Korrekturrunden.

---

## 2. Entscheidungsmatrix

### 2.1 Achsen E1 bis E10

| Achse | Wahl | Begründung | Verworfen, weil | Beseitigt | Kippt, wenn |
| --- | --- | --- | --- | --- | --- |
| **E2** Skalierung | SQ8 und Graphtopologie im RAM, `f32` nur im Log-Record. `Micro` ≤ 50.000, `Edge` ≤ 100.000, `Standard` ≤ 500.000 Vektoren zu 384 d. | 100.000 × 384 d sind 38,1 MiB SQ8 + ~18,4 MiB HNSW-Topologie = **56,5 MiB real** statt 146,5 MiB `f32` [V, korrigiert in `D-208`]. Text und `f32` liegen im selben Record, ein Lesevorgang bedient Nachbewertung und Anzeige. | Disk-IVF mit RaBitQ: lohnt ab etwa 500.000 Vektoren [R], Recall bei d = 384 fraglich [R], Randduplikate erschweren das Löschen. Kommt in 1.2 hinter G3. | A2, N01, Z2 | Recall@10 mit SQ8 und Nachbewertung < 0,95 auf dem Referenzkorpus. |
| **E1** Index-Persistenz | Index-Dateien sind ein Cache. Fehlt eine oder passt ihr Digest nicht, öffnet der Store trotzdem; die Schicht wird aus dem Log neu gebaut. | Ein defekter Sekundärindex darf keinen Zugriff auf intakte Daten verhindern. Nachspielen ab dem Stand der Datei ersetzt die Alles-oder-nichts-Bedingung `artifacts_seq == applied_seq`. | Gemeinsame Wurzel über alle Dateien: genau dieses Muster erzeugt heute C1 und `B-511`. | A3, `B-43d`, `B-511`, `B-517`, F30, F31, N04, N05 | M7 zeigt: Neuaufbau bei 100.000 Chunks > 30 s auf R2. Dann wird der Textindex zusätzlich im vorletzten Stand gehalten. |
| **E4** Publikation | `store.sb` mit zwei 4-KiB-Plätzen, zeigt auf `ckpt-<id>.cckp`. Kein Manifest, kein `rename`. | Dateien tragen einmalige Namen und sind unsichtbar, bis der Superblock auf sie zeigt. Ein Schreibvorgang von 4 KiB schaltet den gesamten Stand um. | `SBK2` mit Manifest-Log: ein zweites Log mit eigener Tail-Frage. | C1, F16, F17, F20, SW-01, SW-02, N05 | M2 findet einen Verlust, der auf den Platzwechsel zurückgeht. Dann drei Plätze. |
| **E5** Log-Format | Variable Frames mit BLAKE3-128-Kette, ein Frame je Commit, Gruppe endet an einer 4-KiB-Grenze. Segmente 2/8/32 MiB, vorab genullt, **nie wiederverwendet**. Werte ≤ 128 Byte ohne Personenbezug liegen direkt im Schlüsselindex. | Bestätigte Seiten werden nie überschrieben. Die Kette deckt Abriss und fremde Segmente mit einem Verfahren ab. Wiederverwendung spart genau das Nullen, das die Byteprüfung nach einer Löschung ohnehin verlangt. | Feste 4-KiB-Verschlüsselungsblöcke: große Records zerfallen in Teile, kleine zahlen den vollen Block doppelt. Recycling: alte Bytes überleben eine Löschung. | C1, F16, F17, F18, `B-515`, SW-11 | M1: Vorabnullung kostet > 40 % der Gesamtschreibmenge und `fallocate` ist ≤ 1,5× langsamer. Dann Vorabnullung nur in `Standard`. |
| **E3** Lesen und Schreiben | Versiegelte Dateien per `O_DIRECT` über S3-FIFO (128-B-`CachePadded`-Shards) + Laufzeit-`KernelCapabilities::probe` (Linux ≥ 6.14 `RWF_DONTCACHE`, sonst `POSIX_FADV_DONTNEED` für JetPack 6.x Linux 5.15 / 7.x Linux 6.8; `ext4 data=journal` fail-closed). Aktives Log strikt `4-KiB`-ausgerichtet (`INV-LOG-1`): gepuffert (`pwrite` + `fdatasync`, `POSIX_FADV_DONTNEED` nach Versiegelung) oder `O_DIRECT | pwritev2(RWF_DSYNC)` — entschieden durch `EXP-1`/`EXP-2`/`M5` (`D-208`, `D-211`). `mmap` gibt es nicht, auch nicht als Schalter. | Auf dem Jetson verdrängt der Page Cache GPU-Speicher (53–55 GiB beobachtet [R]). Das aktive Log belegt höchstens eine Segmentgröße. | Gepuffert mit Hinweis `fadvise` als Standard: wirkt nur nachträglich und zählt in cgroup v2 mit. | F07, F09, LW-01, AW-07 | M5/`EXP-3`: `O_DIRECT` Kalt-p99 > 1,3× gepuffert auf NVMe **und** eMMC → formatneutraler Rückfall auf `BufferedNoCache` (`POSIX_FADV_DONTNEED` `< 6.14` / `RWF_DONTCACHE` `≥ 6.14`). |
| **E8** Fehlerzustand | Nach Sync-Fehler: offene Commits `DurabilityOutcomeUnknown`, Schreiben zu, Lesen nur bis zum letzten bestätigten Stand. Wieder schreibbar erst nach vollständigem kaltem Neuladen mit `O_DIRECT`. Copy-on-Write-Dateisysteme werden abgelehnt. | Linux meldet einen Schreibfehler einmal und markiert die Seite als sauber; ein zweiter `fsync` lügt. Der bestätigte Stand war vor dem Fehler dauerhaft, Lesen bleibt also richtig. | Nur „vergiftet, lesend“: hinterlässt keinen Weg zurück ohne Prozessneustart. | C2, C3, F19, `B-513`, `B-514`, N08, N10, AW-05 | – |
| **E6** Verschlüsselung | AES-256-GCM-SIV je Record mit BLAKE3-Key-Commitment. Pflicht in `Regulated`, Vorgabe an in `Standard`, wählbar in `Micro` und `Edge`. Die Frame-Kette mit `store_id` gilt immer. Wurzel → Epochen-Schlüssel → Subject-DEK, dazu Ed25519-Nachweis. | Verschlüsselung je Record erlaubt Einzellesen, Umlagern ohne Entschlüsseln und Löschen über den Subject-DEK. Das Primitiv ist vorhanden, geprüft und erreicht im 10-h-Audit 899 MiB/s Encrypt / 879 MiB/s Decrypt [V]; das Commitment schließt die bekannte Lücke von GCM-SIV. | Immer XChaCha20 mit Schlüssel-Ratsche: neues Primitiv ohne Gewinn, weil der Nonce-Raum je Segmentschlüssel reicht; Ratsche je Segment bindet Löschen an Segmentgrenzen. | C4, F24, F25, F26, SW-03, AW-04 | Wycheproof-Vektoren oder externes Review finden einen Fehler in `aes-gcm-siv` 0.11. Dann XChaCha20-Poly1305 hinter derselben `cipher_id`. |
| **E7** Kernumfang | Minimaler Kern: Schlüssel, Werte, Snapshots, Schreibspuren P0–P3, Latest-Value-Register. Subjekt, Quelle und Boot-Zeit stehen im Record-Kopf. Bitemporalität, Vertrauen und Relationen bleiben `_ctx.`-Felder der Engine. | Der Kern braucht nur, was er selbst auswertet: Subjekt zum Löschen, Quelle für `erase_source`, Boot-Epoche für Fristen. Alles andere im Kopf wäre ein Formatbruch je Fachänderung. | Fachfelder im 64-Byte-Kopf: koppelt Format an Domäne und verdoppelt die Wahrheit aus `D-188`. Verzweigungen (Branches) sind nicht nötig und entfallen. | F01, F02 | Ein Robotik-Pilot braucht Zeitbereichsscans ohne Engine. |
| **E9** Programmierschnittstelle | Synchroner Kern mit eigenem Commit- und Wartungs-Thread. `commit()` liefert ein `CommitTicket`, das `Future` ist und blockierend gewartet werden kann. Idempotenztabelle, Lock-Ränge zur Übersetzungszeit, `Store<P>`, `CLOCK_BOOTTIME` mit Boot-Epoche. | Kein Datei-I/O kann auf einem Tokio-Worker landen, weil der Store Tokio nicht kennt. Das erledigt zugleich die befristete Ausnahme für `tokio` in `deny.toml` (Frist 2027-04-30). | Durchgehend asynchrone Methoden: 2,2 KiB Heap je Commit [V] und blockierende Systemaufrufe hinter `async`. | B1, B2, B3, B4, B5, C5, `B-518`, F03–F06, F08, F22, N02, N06, N09, SW-07, SW-13 | – |
| **E10** Offline-Frist und Nachweis | `Regulated`: 0 Tage, ohne bestätigte Uhr werden Daten mit Höchstfrist gesperrt statt gezeigt. Sonst 7 Tage Boot-Zeit. Nachweis: Byte-Enumeration, deterministische Simulation, Loom, Miri, LazyFS, `dm-log-writes`; harte Stromtrennung vor der Feldfreigabe. | Gesperrt ist umkehrbar, gelöscht nicht; das schützt vor Uhrsprüngen. Die Testpyramide prüft den echten Code. | Formales Modell als Pflicht: prüft ein Abbild, nicht die Implementierung. Es bleibt freiwillig für Publikation und Löschreihenfolge. | F15, F21, `B-40`, `B-42` | Aufsichtsbehörde oder Auditor verlangt für andere Profile ebenfalls 0 Tage. |

**Warum die Zahl 65.536 bei der Idempotenz:** Sie deckt bei 25 Commits/s rund 44 Minuten Wiederholungsfenster und kostet 24 Byte je Eintrag, also 1,5 MiB. `Micro` nutzt 16.384 [P]. Die Prüfung findet **ausschließlich im Commit-Thread** statt (kein TOCTOU zwischen Aufrufer-Check und Eintrag).

**Warum vorerst kein Bloom-Filter:** Bis zu vier Läufe und eine Basis mit 48 Byte je Eintrag passen in den Profilen in den Cache; beim physischen Löschen werden Schlüsselläufe ohnehin neu geschrieben. Auf großen `Standard`-Beständen (≥ 500.000 Schlüssel) können Negativ-Lookups sonst alle 5 Läufe treffen → kippt, wenn M3 bei 1 Mio. Schlüsseln > 10 µs p50 für fehlende Schlüssel zeigt; der Blocktyp für einen dynamischen Blocked-Bloom-Filter ist reserviert.

### 2.2 Kohärenz

| Wahl | erzwingt | erfüllt durch |
| --- | --- | --- |
| E3 `O_DIRECT` | 4-KiB-Ausrichtung aller versiegelten Dateien | E5: Gruppen und Blöcke enden auf 4 KiB; aktives Log nie per `O_DIRECT` lesen |
| E3 `O_DIRECT` | löst kaltes Neuladen (E8) und gemeinsamen Speicher | ein Lesepfad für beides |
| E1 Cache | Persistenz der Indizes außerhalb des Kerns | Port `IndexCache` (3.2) |
| E1 Cache | Sichtbarkeit, Rechte und Löschsperren sind **kein** Cache | Sperren im Checkpoint, Sichtbarkeit notfalls aus dem Schlüsselindex |
| E2 `f32` im Log | Nachbewertung liest Records statt Index-Dateien | E5: Zeiger auf einzelne Records, E6: Verschlüsselung je Record |
| E5 ohne Recycling | Nullen kostet Schreibmenge | M1 misst getrennt, Kippbedingung in E5 |
| E6 wählbar | Schutz vor fremden Segmenten auch ohne Schlüssel | `store_id`, `segment_id` und Offset gehen in Prüfsumme und Kette ein |
| E6 Subject-DEK | Werte im Schlüsselindex wären am DEK vorbei gespeichert | nur Werte mit `subject_id == 0` liegen direkt im Index |
| E4 zwei Checkpoints | der ältere Stand könnte Gelöschtes zurückholen | Löschlauf publiziert **zweimal**, erst danach `unlink` und `Purged` (3.7.5) |
| E9 synchron | Kern braucht eigene Threads | genau zwei: Commit und Wartung |
| E10 0 Tage | verlässliche Uhr | E9: `WallTrust` aus RTC/NTS plus Boot-Zeit |
| E8 Lesen bei Poison | `visible_seq` nie vor dem bestätigten Stand | Reihenfolge `fdatasync` → `confirmed_seq` → `visible_seq` |

### 2.3 Schreibverstärkung ehrlich gerechnet

Jedes `fdatasync` schreibt mindestens eine 4-KiB-Seite. Mit Nutzlast `N`, Kopfkosten ~168 Byte je Commit (64 B Frame + 104 B Record-Kopf, unverschlüsselt) und `n` Commits je Gruppe gilt für den Log-Anteil: `WA_log = z · 4096 · ⌈n(N+168)/4096⌉ / (nN)`, mit `z = 2` bei Vorabnullung und `z = 1` bei `fallocate`.

| Last | ohne Nullung | mit Nullung |
| --- | ---: | ---: |
| 200 B einzeln | 20,5× | 41,0× |
| 200 B, 16 je Gruppe | 2,6× | 5,1× |
| 3 KiB einzeln | 1,3× | 2,7× |
| 3 KiB, 16 je Gruppe | 1,1× | 2,2× |

Dazu kommen Schlüsselindex 0,05–0,45×, Index-Cache 0,4–0,9× und Umlagerung (nur bei Überschreiben) [H]. Das Ziel für Dokumentlast ist deshalb **≤ 3,5×** und nicht 1,6×. **Folge:** P1 bis P3 werden gesammelt (höchstens `GROUP_WINDOW_US_MAX = 250` Mikrosekunden oder 16 Einträge, `D-187`, korrigiert durch `D-209`: Der frühere Wert in Millisekunden war mit dem Latenzziel „Einzel-Commit `≤ 1,2×` Roh-`fdatasync`“ unvereinbar); P0 schreibt sofort oder mit konfigurierbarem Coalescing-Fenster (`p0_coalesce_us`, Standard 0, für `Latest-Value-Register` Überschreibung im P0-Ring vor `fdatasync`). `Latest-Value-Register` ohne `commit().wait()` ist best-effort im RAM + Checkpoint, nicht je Einzel-Update `fdatasync`-gesichert.

### 2.4 Rückverfolgung aller Befunde

Klassen: **T** Typ/Übersetzungszeit · **F** Format · **P** Protokoll · **L** Laufzeit · **G** Test oder Gate · **N** nicht erzwingbar · **X** außerhalb des Stores.

| Befund | Klasse | Mechanismus | Nachweis in |
| --- | --- | --- | --- |
| A1 Doppelspeicher, -verdichtung, -löschung | F, P | Log als einzige Wahrheit, ein Wartungs-Thread | Welle 2 |
| A2 dreifache Vektoren | F, T | `f32` nur im Record; Graph ohne Vektorfeld | Welle 3 |
| A3 doppelter Vollscan beim Öffnen | F, P | Index-Cache mit `covered_seq` + Nachspielen | Welle 3, M7 |
| A4 Kopien, feste Größen | T | geliehene Scheiben, kein `TxBuffer`, kein Bloom, Versionen an Pins gebunden | Welle 1 |
| B1 blockierendes I/O auf Tokio | T | Store ohne `tokio`; Gate in `tests/arch` | Welle 1, 3 |
| B2 Sperre und Kopie je Lesen | T, L | `StoreView` als `Arc`, Sperre nur für den Klon des Zeigers | Welle 1 |
| B3 eine FIFO, Vollserialisierung | P | vier Schreibspuren; Katalog als Schlüssel statt als Block | Welle 1 |
| B4 16 Hash-Shards | T | eine Zeigertabelle mit genau einem Schreiber | Welle 1 |
| B5 Lock-Disziplin nur im Debug-Build | T, L | Rang als Typparameter (3.5) | Welle 1 |
| C1 Publikation über mehrere Dateien | F, P | Superblock, `DurableFileWitness` | Welle 0, 1 |
| C2 kein kaltes Neuladen | P | 3.7.4 | Welle 1 |
| C3 Dateigröße, Reserve, Vorgaben | T, L | Profilkonstanten in `Profile`; `build()` lehnt ab | Welle 2 |
| C4 Löschdefekte | F, P | feste Namen, Löschsatz im Log, Schlüssel-Hash, Commitment | Welle 2 |
| C5 Zeitklemme; Ingest-OOM; Egress | P; X | rohe Wanduhr plus `WallTrust`; `B-600`; `B-650` | Welle 1; Ingest; HTTP |
| `B-40` Dauerlauf | G | Soak auf neuem Kern | Welle 3 |
| `B-43d` Segmente mit Log-Rest | P | Index-Cache | Welle 3 |
| `B-500` Klartext-`doc_key` im Katalog | F | `key = BLAKE3-128(index_key, doc_key)`; Klartext nur im verschlüsselten Record | Welle 2 |
| `B-501` `O_DIRECT` | L | 3.7.2 | Welle 1 |
| `B-511` referenzierte Datei fehlt | T, P | Zeugnis vor Referenz, Löschen nur nach Umschaltung | Welle 1 |
| `B-512` `TxBuffer` | T | entfällt | Welle 3 |
| `B-513` Dateigrenze, Reserve | L | Profilkonstanten | Welle 2 |
| `B-514` Poison, Herunterfahren | P | 3.7.4 | Welle 1 |
| `B-515` Recycling, CRC-32C, Tag-Kette | F | Kette übernimmt beides; Recycling gestrichen | Welle 0 |
| `B-516` Verdichtungsbudget, Governor | L | `BudgetLedger` mit Reservierungstyp | Welle 2 |
| `B-517` Fingerabdruck, Metadaten-Dateien | F | Feld `fingerprint` im Index-Cache | Welle 3 |
| `B-518` Lock-Ränge, `verify-erased` | T, G | 3.5; 3.7.5 | Welle 1, 2 |
| `B-522` Kaltstart-Teilaufbau | P | wie `B-43d` | Welle 3 |
| `B-706` Dokumentsperre | T | erledigt am HEAD; Streifensperre erhält Rang 5 | Welle 1 |
| F01 `TimeIndex`-Vollschrieb | F | Teil des Index-Cache, nur bei Checkpoint | Welle 3 |
| F02 Katalog-Vollschrieb | F | Katalogeinträge sind Schlüssel | Welle 1 |
| F03 eine FIFO | P | Schreibspuren | Welle 1 |
| F04 Abfrageschleife 5 ms | P | Wecken statt Abfragen | Welle 1 |
| F05 Kodieren im Aktor | P | Records werden beim Aufrufer kodiert | Welle 1 |
| F06 `pread` hinter `async` | T | synchrone Lese-API | Welle 1 |
| F07 lineare Schleife, Kopie | T | Binärsuche im Block, geliehene Scheiben | Welle 1 |
| F08 Lesen ohne Frist | T | `should_stop` im Cursor | Welle 1 |
| F09 kein `O_DIRECT`/`fadvise` | L | 3.7.2 | Welle 1 |
| F10 Flush materialisiert alles | T | Schlüssellauf wird gestreamt | Welle 1 |
| F11 unsichere Vorgaben | T | kein `Default` für `StoreConfig`, nur Profile | Welle 1 |
| F12 Dateigrenze nicht durchgesetzt | L | Schreiber teilt bei `MAX_FILE_BYTES` | Welle 2 |
| F13 Wertgrenze 15 MiB | T | `P::MAX_RECORD_BYTES` | Welle 1 |
| F14 unvollständiges Budget | T, L | Speicher nur gegen `Reservation` | Welle 2 |
| F15 Schreibverstärkung ungemessen | G | M1 und Zähler `physical_bytes_total` | Welle 0 |
| F16 Prüfsumme ohne Kontext | F | Kette über `store_id ‖ segment_id ‖ offset` | Welle 0 |
| F17 Folgeframe-Heuristik | F | Feld `durable_seq` | Welle 0 |
| F18 Vorgabe bei Log-Ende | P | keine Vorgabe mehr, feste Regel (3.7.4) | Welle 1 |
| F19 Poison, Herunterfahren | P | 3.7.4 | Welle 1 |
| F20 = `B-511` | P | s. o. | Welle 1 |
| F21 Fehlgeräte ungetestet | G, N | LazyFS, `dm-log-writes`, Stromtrennung; lügende Geräte bleiben Nicht-Garantie | Welle 0, 3 |
| F22 Zeitklemme | P | Wanduhr ordnet und klemmt nie | Welle 1 |
| F23 `Purged` nicht sofort dauerhaft | P | Abschluss-Satz im Log vor der Meldung | Welle 2 |
| F24 alte Generationen | F | alle Fassungen im Schlüsselindex | Welle 2 |
| F25 Subject-DEK-Register | F | `keys/subjects.kdb` mit zwei Plätzen | Welle 2 |
| F26 fehlende Primitive | F | Ed25519 und HPKE in `contextra-crypto`; XChaCha20 nicht nötig | Welle 2 |
| F27 `TxBuffer` | T | entfällt | Welle 3 |
| F28 veraltete Doku | G | mit diesem Stand überarbeitet | jetzt |
| F29 Riesendateien | L | wie F12 | Welle 2 |
| F30 Applier-Fehler verhindert Start | P | Index-Schicht wird neu gebaut | Welle 3 |
| F31 Kaltstart | P | wie A3 | Welle 3 |
| N01 Vektorkopien | T | wie A2 | Welle 3 |
| N02 synchrones I/O bei Rotation | P | nächstes Segment liegt vorbereitet bereit | Welle 1 |
| N03 Versionsketten | L | nur Fassungen ab dem ältesten Pin | Welle 1 |
| N04 ganze Segmente laden | L | blockweises Lesen | Welle 1 |
| N05 fehlende Datei verhindert Öffnen | P | nur bei Log-Segmenten, sonst Neuaufbau | Welle 1 |
| N06 Lock-Prüfung nur Debug | T | wie B5 | Welle 1 |
| N07 Scan als Vektor | T | Cursor | Welle 1 |
| N08 Vorgabe gegen Profil | T | wie F11 | Welle 1 |
| N09 Shard-Zuordnung nicht monoton | T | keine Shards | Welle 1 |
| N10 CoW-Dateisystem bei vollem Datenträger | L | Ablehnung per `statfs` | Welle 2 |
| SW-01 stilles Kürzen am Manifest | F | kein Manifest-Log | Welle 0 |
| SW-02 Dateidigest | F | BLAKE3-256 je Datei im Checkpoint | Welle 0 |
| SW-03 AAD fehlt | F | AAD in 3.6.4 | Welle 0 |
| SW-05 Bloom, Skalierung, Kaltstart | F, T | kein Bloom; Cursor ohne Sammelgrenze | Welle 1 |
| SW-07 blockierendes I/O, Fristen | T | wie B1, F08 | Welle 1 |
| SW-11 Prüfsumme, Recycling, Endprüfung | F | Kette über den ganzen Frame | Welle 0 |
| SW-13 Nebenläufigkeit | P | Schreibspuren, Wecken | Welle 1 |
| SW-04, 06, 08, 09, 10, 12 | – | ohne Definition im Repository (0.3) | – |
| AW-01 Repository-Zugriff, AW-02 doppeltes `[V]` | G | Kap. 0 trennt Evidenz | jetzt |
| AW-03 10 Mio. Vektoren im RAM | X | nicht zugesagt, 1.2 | – |
| AW-04 nur kryptografisches Löschen | P | zusätzlich physisch mit Frist | Welle 2 |
| AW-05 Poison gegen Panic | P | E8, kein Prozessabbruch | Welle 1 |
| AW-06 Determinismus gegen Fremd-Engines | T | kein Fremd-Store | – |
| AW-07 gemeinsamer Speicher | L | `O_DIRECT` | Welle 1 |
| LW-01 Cache | – | am HEAD erledigt | – |
| LW-02 `p_cost` | T | `B-302` | Welle 2 |
| LW-03 = Z1 Fusionsgewichte | X | `D-206`, `B-102` | – |
| LW-04 `DocId` | – | `D-206` | – |
| LW-05 fehlende Konstanten | T | `B-100` | Welle 1 |
| LW-06 Manifest-Magic, Textformat | F | entfällt mit dem Manifest | Welle 3 |
| LW-07 Fusion, LW-08 ACORN | X | `D-202` | – |
| LW-09 `vdotq_u32` | T | `vmull_u8` + `vpadalq_u16` (`B-250`) | – |
| Z2 Locks und Klartext im HNSW | T | Graph hält nur Slots; zwei Ränge `40`/`45` (3.5) | Welle 3 |
| Z3 PDF-Speicher, Weiterleitung | X | `B-600`, `B-650` | – |
| Port-Schäden | T | 3.2 | Welle 1, 3 |

---

## 3. Architektur

### 3.1 Crate- und Ringgrenzen

- `contextra-store` bleibt Ring 1 und behält `may_depend_on = [crypto, ports, sys, types]`. Keine neue Kante.
- `contextra-vector` verliert in Welle 3 die Kante zu `contextra-sys`: Dateien schreibt nur noch der Store.
- Der neue Kern entsteht neben dem alten im selben Crate unter einem privaten Modul und dem Feature `kern9` (Vorgabe aus). Welle 3 schaltet um und löscht den alten Kern mitsamt dem Feature (`D-194`-Dreischritt).
- **`unsafe`-Oberfläche:** unverändert null im Store. `contextra-sys` bekommt `AlignedBuf`, `open_direct_readonly`, `fadvise`, `preallocate` und `statfs`-Klassen (`B-201`). Sonst kein neuer `unsafe`-Block.
- **Determinismus:** Zeit, Zufall, Dateien und Threads kommen über Ports. `contextra-store` verliert `ahash`, `rand` und `tokio`. Reihenfolge entsteht allein aus `CommitSeq`. Zwei Läufe mit gleichem Seed und gleicher Eingabe erzeugen bytegleiche Log-Segmente; Nonces kommen dabei aus `Rng`.

**Folgeänderung an `capabilities.toml` (Welle 3, nicht Teil dieses Dokuments):**

| Crate | Feld | Heute | Danach |
| --- | --- | --- | --- |
| `contextra-store` | `capabilities` | `mfw5-wal`, `lsm-compaction`, `crash-consistency`, `segments` | `value-log`, `pointer-index`, `superblock-checkpoint`, `crash-consistency`, `index-cache` |
| `contextra-store` | `description` | LSM-Tree, WAL, Compaction | Wert-Log, Schlüsselindex, Checkpoints |
| `contextra-vector` | `may_depend_on` | mit `contextra-sys` | ohne `contextra-sys` |
| `contextra-sys` | `capabilities` | `mmap-io`, `direct-file-access` | `direct-file-access`, `preallocation`, `fs-classification` |

### 3.2 Port-Delta (`contextra-ports`)

| Trait oder Typ | Wirkung | Inhalt |
| --- | --- | --- |
| `StorageEngine` | **ersetzt** | durch `KvRead` (synchron: `seq`, `get`, `cursor`), `KvCursor` (`advance`, `seek`) und `CommitSink` (`submit_opaque(lane, ops) -> Box<dyn CommitHandle>`, nicht-blockierend; blockierende Bequemlichkeitsform nur für Verwaltungs-/CLI-Pfade, `D-209`). `get_tracked`, `supports_ssi_tracking`, `put(tx_id)`, `rollback_to_tx`, `pin_checkpoint` entfallen. |
| `KvPair`, `MAX_SCAN_MERGE_ACCUMULATOR` | **gelöscht** | Cursor hat keine Sammelgrenze. |
| `CommitApplier` | **geändert** | `apply(&self, view: &DurableView<'_>)` mit geliehenen Werten und `&[f32]`. `freeze_at`, `freeze_delta` und `restore` entfallen. |
| `FrozenViews`, `FrozenCollectionView` | **gelöscht** | – |
| `CommitRequest` | **erweitert** | `SubmitBatch` trägt `IdempotencyKey` und `Lane`. |
| `CommitOutcome` | **erweitert** | weiter dreiwertig; `Committed` trägt `deduplicated: bool`. |
| `DurableBatch` | **ersetzt** | durch `DurableView<'_>`; `commit_unix_ms` wird `wall_ms: Option<i64>` ohne Klemmung. |
| `IndexCache` | **neu** | `load(kind) -> Option<CacheReader>`, `store(kind, covered_seq, fingerprint, &mut dyn BlockSource)`. |
| `Vfs`, `VfsFile` | **erweitert** | `open_direct`, `preallocate`, `advise_dontneed`, `fs_class`. |
| `BootClock` | **unverändert** | liefert bereits `(boot_id, mono_ns)`. |
| `WallTrust` (neu in `contextra-types`) | **neu** | `Untrusted`, `Rtc`, `Synced`. |
| `ErasureKernel` | **geändert** | `purge_store` und `seal` werden ein Schritt; Aufträge tragen `SubjectId`, Quelle oder Dokumentmenge. |
| `ErasureLayer`, `LayerScanner`, `ReadGate`, `IoBudget`, `Cancel` | **unverändert** | Conformance `c1` bis `c7` gilt weiter. |
| `BlockCache` | **geändert** | Schlüssel `(segment_id, block)`, Wert ausgerichteter Puffer statt `Bytes`-Kopie. |
| `BackupSource` | **geändert** | Satz = Checkpoint plus referenzierte Dateien plus Löschliste. |
| `Checkpoint`, `CheckpointCoordinator` | **unverändert** | beschreiben Arbeitszustände der Kognition, nicht die Store-Checkpoints dieses Dokuments. |

### 3.3 Öffentliche Signaturen des Kerns

```rust
pub trait Profile: sealed::Sealed + Send + Sync + 'static {
    const MAX_FILE_BYTES: u64;
    const LOG_SEGMENT_BYTES: u64;
    const MAX_RECORD_BYTES: u32;
    const ERASE_RESERVE_BYTES: u64;
    const MAX_RAM_BYTES: u64;
    const ENCRYPTION: EncryptionPolicy;      // Optional | Default | Required
    const OFFLINE_PII_GRACE_DAYS: u8;        // 0 in Regulated, sonst 7
}

pub struct Store<P: Profile> { /* privat */ }

impl<P: Profile> Store<P> {
    pub fn open(dir: &Path, env: StoreEnv, keys: KeySource) -> Result<(Self, OpenReport)>;
    pub fn commit(&self, lane: Lane, batch: CommitBatch<'_>) -> Result<CommitTicket, CommitRefused>;
    pub fn snapshot(&self) -> Result<Snapshot<'_>>;
    pub fn latest(&self, register: RegisterId) -> Option<LatestValue>;
    pub fn erase(&self, scope: EraseScope, until: EraseStage) -> Result<EraseTicket>;
    pub fn health(&self) -> Health;          // Running | ReadOnlyDegraded | Poisoned | Closed
    pub fn reload_cold(&mut self) -> Result<OpenReport>;
    pub fn prepare_shutdown(&self, budget: Duration) -> Result<ShutdownReport>;
}

#[must_use]
pub struct CommitTicket { /* privat */ }
impl Future for CommitTicket { type Output = CommitOutcome; }
impl CommitTicket { pub fn wait(self, deadline: MonoDeadline) -> CommitOutcome; }

pub struct IdempotencyKey { pub id: [u8; 16], pub issued_at: CommitSeq }

pub enum CommitOutcome {
    Committed { seq: CommitSeq, deduplicated: bool },
    Rejected(RejectReason),                  // sicher nicht geschrieben
    DurabilityOutcomeUnknown,                // Wiederholung nur mit demselben Schlüssel
}
```

**Profil zur Laufzeit.** Die Fassade wählt die Variante über ein Enum mit vier Fällen; der Kern selbst ist je Profil übersetzt. Überschreibungen dürfen Grenzen nur verschärfen.

**Idempotenz.** Die Tabelle hält die letzten 65.536 Schlüssel (`Micro` 16.384) und wird aus Checkpoint und Log wiederhergestellt. Liegt `issued_at` vor dem ältesten Eintrag, antwortet der Store mit `Rejected(IdempotencyExpired)` statt doppelt zu schreiben. Ohne Schlüssel gilt die Versionsprüfung `ExpectedVersion`.

```rust
pub struct Snapshot<'s> { /* hält StoreView und Lese-Pin */ }
impl Snapshot<'_> {
    pub fn seq(&self) -> CommitSeq;
    pub fn get(&self, key: &[u8]) -> Result<Option<RecordRef>>;
    pub fn cursor(&self, range: KeyRange<'_>, stop: &dyn Fn() -> bool) -> Result<Cursor<'_>>;
    pub fn log_scan(&self, filter: RecordFilter, stop: &dyn Fn() -> bool) -> Result<LogScan<'_>>;
}

impl Cursor<'_> {
    pub fn next(&mut self) -> Result<Option<EntryRef<'_>>>;   // leiht, sammelt nicht
}
impl EntryRef<'_> {
    pub fn key(&self) -> &[u8];
    pub fn value(&self) -> Result<RecordRef>;                 // erst hier wird gelesen
}
pub enum RecordRef {
    /// Ein einzelner ausgerichteter Block aus dem S3-FIFO-Cache oder Active-Log-Puffer.
    Single { /* Arc<AlignedBuf>, Range<usize>, origin */ },
    /// Selten bei Records > 4 KiB über Blockgrenzen: aus dem Budget-Pool zusammengesetzt.
    Assembled { /* AlignedBuf, origin */ },
}
impl RecordRef {
    pub fn bytes(&self) -> &[u8];
    pub fn origin(&self) -> RecordOrigin;                     // subject, source, boot_epoch, boottime_ns
}
```

`cursor` läuft in Schlüsselreihenfolge. `log_scan` läuft in Plattenreihenfolge und ist der einzige Weg für Neuaufbau und Byteprüfung, weil er sequenziell liest. Ein Snapshot lebt höchstens `SNAPSHOT_LEASE = 30 s` [P]; danach liefert jeder Zugriff `SnapshotExpired`. So kann kein vergessener Leser eine Löschung aufhalten.

### 3.4 Budget als Typ

```rust
pub struct BudgetLedger { /* feste Teilbudgets je Pool */ }
#[must_use]
pub struct Reservation<'l> { /* gibt beim Drop zurück */ }

impl BudgetLedger {
    pub fn try_reserve(&self, pool: Pool, bytes: u64) -> Result<Reservation<'_>, BudgetExhausted>;
    pub fn reserve_until(&self, pool: Pool, bytes: u64, deadline: MonoDeadline)
        -> Result<Reservation<'_>, BudgetExhausted>;
}

impl AlignedPool { pub fn take(&self, r: Reservation<'_>, len: usize) -> AlignedBuf; }
```

Große Puffer gibt es nur gegen eine `Reservation`. Ein Record > 64 KiB umgeht den Cache und wird direkt in den Puffer des Aufrufers gelesen. Das ersetzt die heutige Spitze von 129,5 MiB für 8,85 MiB Nutzlast [V].

### 3.5 Lock-Ränge zur Übersetzungszeit

```rust
pub struct LockScope<const HELD: u16> { _not_send: PhantomData<*const ()> }
pub struct RankedMutex<T, const RANK: u16> { /* parking_lot */ }

impl<T, const RANK: u16> RankedMutex<T, RANK> {
    // const { assert!(RANK > HELD) } im Rumpf: falsche Reihenfolge übersetzt nicht
    pub fn lock<'g, const HELD: u16>(&'g self, held: &'g mut LockScope<HELD>)
        -> RankedGuard<'g, T, RANK>;
}
impl<T, const RANK: u16> RankedGuard<'_, T, RANK> {
    pub fn split(&mut self) -> (&mut T, &mut LockScope<RANK>);
}
```

| Rang | Name | Schützt | Datei-I/O darunter |
| ---: | --- | --- | --- |
| 5 | `DOC_STRIPES` | Dokumentsperren der Engine, Streifen aufsteigend und ohne Duplikate (nur bis `Gated`) | ja |
| 10 | `LANES` | Schreibspuren P0–P3 & Idempotenztabelle | nein |
| 20 | `PUBLISH` | Checkpoint und Superblock | **ja, einzige Stelle im Kern** |
| 30 | `VIEW` | Tausch des `Arc<StoreView>` — **in Produktion lockfrei** über `ArcSwap` hinter einer `ViewCell`-Fassade, Rang 30 greift nur unter Loom/Shuttle (`D-209`; im Entwurf als Widerspruch Nr. 3 geführt) | nein |
| 40 | `INDEX_BUILD` | Aufbau von HNSW und Textsegmenten | nein |
| 45 | `INDEX_GRAPH` | HNSW-Graph-Topologie-Swap | nein |
| 50 | `KEYS` | Schlüsselregister | nur beim Widerruf |
| 60 | `PINS` | Lese-Pins | nein |
| 70 | `BLOCK_CACHE` | ein Cache-Shard, nie zwei zugleich | nein |

`LockScope` ist nicht `Send` und kann deshalb in keinem `Send`-Future über ein `await` gehalten werden. **Restlücke:** Ein Thread kann zwei Wurzeln `LockScope<0>` anlegen. Wurzeln entstehen nur in einer Funktion je Thread-Eintritt; `tests/arch` zählt die Aufrufer, die Laufzeitprüfung bleibt in Debug-Builds an.

### 3.6 Byte-Formate (Format 9)

Alle Zahlen Little Endian. Reservierte Bytes sind null und werden beim Lesen geprüft. Datei: `data_dir` enthält `store.sb`, `ckpt-<id>.cckp`, `log-<id>.cseg`, `idx-<id>.cseg`, `RESERVE`, `.dirlock` (`INV-LOCK-2`, einheitlich statt `LOCK`). `<id>` ist 16-stellig hexadezimal und wird nie wiederverwendet; damit sind Namen immer gleich lang (beseitigt den Absturz nach 13 Löschungen).

#### 3.6.1 Superblock `store.sb` (8.192 Byte, zwei Plätze zu 4.096)

| Offset | Größe | Feld | Schutz |
| ---: | ---: | --- | --- |
| 0 | 8 | Magic `CTXSB009` | H, M |
| 8 | 4 | Format (9) | H, M |
| 12 | 4 | Profil | H, M |
| 16 | 8 | Generation (Platz = Generation mod 2) | H, M |
| 24 | 16 | `store_id` (Zufall beim Anlegen) | H, M |
| 40 | 4 | `incompat_flags` (unbekanntes Bit: Öffnen scheitert) | H, M |
| 44 | 4 | `compat_flags` | H, M |
| 48 | 8 | `ckpt_id` | H, M |
| 56 | 8 | `ckpt_seq` | H, M |
| 64 | 32 | BLAKE3-256 des Checkpoints | H, M |
| 96 | 8 | Länge des Checkpoints | H, M |
| 104 | 8 | `boot_epoch` | H, M |
| 112 | 16 | letzte Boot-Kennung des Kernels | H, M |
| 128 | 8 | `epoch_kek_id` | H, M |
| 136 | 8 | `erased_through` | H, M |
| 144 | 1 | Zustand (0 laufend, 1 sauber geschlossen) | H, M |
| 145 | 7 | reserviert | H, M |
| 152 | 8 | Log-Ende: Segment (nur bei Zustand 1) | H, M |
| 160 | 8 | Log-Ende: Offset (nur bei Zustand 1) | H, M |
| 168 | 16 | Log-Ende: Kette (nur bei Zustand 1) | H, M |
| 184 | 32 | **M**: BLAKE3-keyed mit Schlüssel aus dem Store-DEK über 0–183, ohne Verschlüsselung null | H |
| 216 | 3.848 | reserviert | H |
| 4.064 | 32 | **H**: BLAKE3-256 über 0–4.063 | – |

H ohne Schlüssel trennt Bitfehler von falschem Schlüssel: H falsch heißt Platz defekt, H richtig und M falsch heißt falscher Schlüssel oder Manipulation. Gültig ist der Platz mit der höchsten Generation.

#### 3.6.2 Segmentkopf (4.096 Byte, erste Seite jeder `.cseg`-Datei)

| Offset | Größe | Feld | Schutz |
| ---: | ---: | --- | --- |
| 0 | 8 | Magic `CTXSG009` | H |
| 8 | 4 | Format (9) | H |
| 12 | 2 | Art: 1 Log, 2 umgelagert, 3 Schlüssellauf, 4 Index-Cache | H |
| 14 | 2 | Schalter | H |
| 16 | 16 | `store_id` | H |
| 32 | 8 | `segment_id` | H |
| 40 | 8 | erste `CommitSeq` | H |
| 48 | 8 | `boot_epoch` | H |
| 56 | 16 | Kette des Vorgängersegments (nur Art 1) | H |
| 72 | 4 | `cipher_id` (0 ohne, 1 AES-256-GCM-SIV) | H |
| 76 | 4 | Index-Art (nur Art 4: Text, Vektor, Graph, Metadaten, Sichtbarkeit) | H |
| 80 | 16 | `fingerprint` (nur Art 4) | H |
| 96 | 8 | `covered_seq` (nur Art 4) | H |
| 104 | 3.960 | reserviert | H |
| 4.064 | 32 | **H**: BLAKE3-256 über 0–4.063 | – |

#### 3.6.3 Frame (ein Commit)

| Offset | Größe | Feld | Schutz |
| ---: | ---: | --- | --- |
| 0 | 4 | Magic `CFR9` | C, K |
| 4 | 4 | Länge der Nutzdaten | C, K |
| 8 | 8 | `CommitSeq` | C, K |
| 16 | 8 | `durable_seq`: höchste beim Schreiben bereits bestätigte `CommitSeq` | C, K |
| 24 | 16 | Idempotenzschlüssel, null wenn keiner | C, K |
| 40 | 4 | Zahl der Records | C, K |
| 44 | 2 | Schalter: Bit 0 Gruppenanfang, Bit 1 Gruppenende, Bit 2 System | C, K |
| 46 | 2 | reserviert | C, K |
| 48 | 8 | Wanduhr in ms, `i64::MIN` = unbekannt | C, K |
| 56 | 4 | reserviert | C, K |
| 60 | 4 | **C**: CRC-32 über 0–59, `store_id`, `segment_id`, Offset | K |
| 64 | n | Records | K |
| 64+n | 16 | **K**: BLAKE3-128 über `K_vor ‖ store_id ‖ segment_id ‖ Offset ‖ Bytes 0…63` sowie die **X**-Werte der enthaltenen Records (`X_1 ‖ … ‖ X_r`), mit Store-DEK als keyed BLAKE3. Geändert durch `D-209`: nicht mehr über die Rumpfbytes, weil der Ein-Schreiber `ctx-commit` sonst die Durchsatzdecke ist (BLAKE3 ~1 GB/s Einzelkern gegen NVMe-Schreibpfad ~500 MB/s). Aufwand je Frame `O(64 + 8·r)` statt `O(n)`; Reihenfolge, Vollständigkeit und Adressbindung bleiben, den Rumpfschutz leisten AEAD-Tag + `CMT-4` (verschlüsselt) bzw. **X** als Korruptionsschutz (unverschlüsselt). | – |

Nach dem letzten Frame einer Gruppe folgen Nullen bis zur nächsten 4-KiB-Grenze. Eine bestätigte Seite wird nie wieder beschrieben; ein abgerissener 512-Byte-Sektor kann deshalb nur unbestätigte Daten treffen. CRC-32 in der vorhandenen Variante genügt für 60 Byte; eine neue CRC-32C-Abhängigkeit entfällt.

#### 3.6.4 Record (Einheit des Lesens und Verschlüsselns, 104-Byte-Kopf)

| Offset | Größe | Feld | Schutz |
| ---: | ---: | --- | --- |
| 0 | 4 | Gesamtlänge | A, X |
| 4 | 1 | Art: 1 Wert, 2 Tilgung, 3 Katalog, 4 Löschsatz, 5 Löschabschluss, 6 Zeitanker | A, X |
| 5 | 1 | Schalter: Bit 0 verschlüsselt | A, X |
| 6 | 2 | Schlüssellänge | A, X |
| 8 | 8 | `CommitSeq` (bleibt beim Umlagern erhalten) | X, K / M_rec |
| 16 | 4 | Collection | A, X |
| 20 | 4 | Generation | A, X |
| 24 | 8 | `subject_id`, 0 = kein Personenbezug | A, X |
| 32 | 4 | Quelle | A, X |
| 36 | 4 | `dek_id` | A, X |
| 40 | 8 | `boot_epoch` (einheitlich `u64` wie Superblock & Segmentkopf) | A, X |
| 48 | 8 | Boot-Zeit in ns | A, X |
| 56 | 1 | Schreibspur | A, X |
| 57 | 1 | Aufbewahrungsklasse | A, X |
| 58 | 6 | reserviert | A, X |
| 64 | 16 | `index_key_hash`: `BLAKE3-128(index_key, key)` (0 bei System-Record ohne Key) | A, X, M_rec |
| 80 | 8 | **X**: XXH3-64 über alle übrigen Record-Bytes, Seed aus `store_id` und `segment_id` (**ohne Offset**, geändert durch `D-209`): nur so berechnet der Aufrufer-Thread **X** beim Kodieren vorab — den Offset vergibt erst `ctx-commit` — und die FADE-Umlagerung überträgt **X** unverändert, statt es je Record neu zu rechnen. Fehladressierung innerhalb eines Segments fängt weiterhin **K** (bindet den Offset) und `M_rec`. | – |
| 88 | 16 | **`M_rec`**: in Art 1 null (durch Kette K geschützt); in Art 2 `BLAKE3-128(Store-DEK, store_id ‖ segment_id ‖ Offset ‖ Bytes 0..87)` | – |
| 104 | 48 | nur verschlüsselt: Nonce 12, Commitment 32, reserviert 4 | A, X |
| … | m | Schlüssel ‖ Wert, gegebenenfalls als Chiffrat mit 16-Byte-Tag; aufgefüllt auf 8 Byte | A, X |

- **AAD (A)** = Kopf `0..80` mit genullter `CommitSeq` (`8..16`) ‖ `store_id`. Die `CommitSeq` fehlt in `A`, weil der Aufrufer verschlüsselt, bevor sie vergeben ist; sie wird in Art 1 durch Kette `K`, in Art 2 durch `M_rec` und überall zusätzlich durch den Schlüsselindex kryptografisch gebunden. Der Ort fehlt, damit Umlagern das Chiffrat unverändert kopieren kann und **keinen `Subject-DEK`** braucht. Dank `index_key_hash` im Kopf kann der Wartungs-Thread beim Umlagern im Schlüsselindex prüfen, ob der Record lebt, und den neuen Ort eintragen; `X` und `M_rec` werden am Zielort neu berechnet.
- **Commitment (CMT-4)** = volle **32 Byte** `BLAKE3-keyed(DEK, "CTX-COMMIT-V1" ‖ Nonce ‖ AAD ‖ aead_tag)` (128-Bit-Kollisionssicherheit). Der Schlüssel wird über `dek_id` aus einem authentifizierten Register gewählt, nie durch Probieren.
- **Schlüssel für Nutzdaten:** `HKDF(DEK, store_id ‖ dek_id ‖ boot_epoch)`. Vor 2^30 Nachrichten je Schlüssel wechselt die `dek_id`.
- **PII-Freiheit von Löschsätzen:** Records der Art 4 (`Löschsatz`) und 5 (`Löschabschluss`) enthalten ausschließlich opake `subject_id`, `index_key_hash` und Zähler — niemals Klartext-`doc_key` oder Personendaten.

#### 3.6.5 Schlüssellauf

Seite 0 ist der Segmentkopf. Danach folgen 4-KiB-Blöcke mit sortierten Einträgen und am Ende ein Fence-Block (erster Schlüssel je Block) mit Fußzeile.

| Feld je Eintrag | Größe | Inhalt |
| --- | ---: | --- |
| Schlüssel | variabel | präfixkomprimiert; Dokumentschlüssel nur als `BLAKE3-128(index_key, doc_key)` |
| `CommitSeq` | 8 | absteigend je Schlüssel |
| Ort | 16 | `segment_id` 8, Offset 4 (in 8-Byte-Schritten), Länge 4 |
| Schalter | 1 | Tilgung, direkt gespeicherter Wert |
| direkter Wert | ≤ 128 | nur bei `subject_id == 0` |

Jeder Block trägt eine Prüfsumme: verschlüsselt AES-256-GCM-SIV mit Store-DEK und AAD `store_id ‖ segment_id ‖ Blocknummer`, sonst XXH3-64 mit demselben Kontext. Höchstens vier Delta-Läufe und eine in `MAX_FILE_BYTES`-Stücke geteilte Basis. Bei gleichem Schlüssel und gleicher `CommitSeq` gewinnt der jüngere Lauf; so ersetzt eine Umlagerung den alten Ort.

#### 3.6.6 Checkpoint `ckpt-<id>.cckp`

| Offset | Größe | Feld | Schutz |
| ---: | ---: | --- | --- |
| 0 | 8 | Magic `CTXCK009` | D |
| 8 | 4 | Format (9) | D |
| 12 | 4 | Schalter (Bit 0: Rumpf versiegelt) | D |
| 16 | 16 | `store_id` | D |
| 32 | 8 | `ckpt_id` | D |
| 40 | 8 | `ckpt_seq` | D |
| 48 | 8 | Rumpflänge | D |
| 56 | 8 | vorheriger Checkpoint | D |
| 64 | n | Rumpf (oder versiegelt: Nonce 12 ‖ Commitment 32 ‖ Chiffrat n ‖ AEAD-Tag 16): Folge aus `Typ u16 ‖ Schalter u16 ‖ Länge u32 ‖ Daten` | D |
| 64+n | 32 | **D**: BLAKE3-256 über alles davor; derselbe Wert steht im Superblock | – |

| Typ | Pflicht | Inhalt |
| ---: | --- | --- |
| 1 | ja | Dateiliste: `segment_id`, Art, gültige Länge, lebende Bytes, erste und letzte `CommitSeq`, BLAKE3-256, frühester Löschtermin |
| 2 | ja | Nachspielpunkt: Segment, Offset, Kette |
| 3 | ja | Zähler: nächste `segment_id`, `subject_id`, `dek_id`, Slot, Collection |
| 4 | ja | Collections mit Modell- und Analyse-Fingerabdruck |
| 5 | ja | Löschsperren, offene Löschaufträge (`subject_id` / `index_key_hash`, PII-frei; abgeschlossene Aufträge nach Schritt 8 entfernt), `erased_through` |
| 6 | ja | Idempotenztabelle |
| 7 | ja | Zuordnung `boot_epoch` → Wanduhr mit `WallTrust` |
| 8 | nein | Liste der Index-Cache-Dateien |
| 9 | nein | Latest-Value-Register |

Unbekannter Pflichttyp: Öffnen scheitert mit `UnsupportedStoreVersion`. Katalogeinträge sind **nicht** enthalten; sie stehen als Schlüssel im Index. Das beendet das vollständige Neuschreiben von Katalog und Zeitindex bei jeder Rotation.

### 3.7 Datenflüsse

#### 3.7.1 Schreiben

1. Aufrufer holt Slots aus einem atomaren Zähler (Lücken nach Ablehnung sind zulässig), tokenisiert/quantisiert (SQ8) und kodiert/verschlüsselt seine Records in einen Puffer aus dem Budget (kein Lock, kein I/O).
2. `commit()` prüft Zustand und Größe, stellt den Auftrag in seine Spur und gibt das Ticket zurück. Volle Spur: sofort `CommitRefused`, nie Warten.
3. Der Commit-Thread sammelt: P0 sofort (oder optionales `p0_coalesce_us`), P1 bis P3 bis 500 ms oder 16 Einträge. Je Gruppe ist ein Achtel der Plätze für niedrigere Spuren reserviert [P], damit P0-Last sie nicht aushungert.
4. Er prüft den `IdempotencyKey` (einzige Prüfstelle — keine TOCTOU-Race) und `ExpectedVersion` gegen die Zeigertabelle (bei Treffer 0 Disk-I/O; nur bei Cache-Miss auf ältere Läufe kurzer `O_DIRECT`-Lookup außerhalb von P0), vergibt `CommitSeq`, trägt sie samt `X` in die Records ein, setzt die Frames zusammen und füllt auf 4 KiB auf (Records ≤ 4 KiB kreuzen keine 4-KiB-Grenze).
5. `pwrite`, dann **ein** `fdatasync` je Gruppe.
6. Reihenfolge danach: `confirmed_seq` → Zeigertabelle → `visible_seq` → Tickets. Das schwere `CommitApplier::apply` (HNSW-Insert, Text-Postings) läuft **entkoppelt** auf dem `ComputePool` über einen begrenzten Apply-Kanal (oder `StoreView`-Delta), sodass kein P2-Batch den nächsten `fdatasync` oder P0 stallt.

| | Ist | Soll |
| --- | --- | --- |
| Kopien der Nutzdaten im Prozess | 4 bis 5 (`TxBuffer`, WAL-Puffer, MemTable, Flush, Sicht) [P] | 1 (Records in Gruppenpuffer) |
| Allokationen je Commit | 45,7 [V] | ≤ 6 [P] |
| Heap je Commit | 7,98 KiB [V] | ≤ 1 KiB ohne Nutzdaten [P] |

**Async-Grenze:** nur das Ticket. **Ränge:** 10, danach 30. **Fehler:** Kurzschreiben oder `EIO` → E8. Volles Gerät → `RESERVE` freigeben, `Rejected(ReadOnlyDegraded)`. Schlägt `apply` fehl, ist der Commit trotzdem dauerhaft: Die betroffene Index-Schicht wird als veraltet markiert und neu gebaut, der Store bleibt offen.

#### 3.7.2 Lesen

1. `snapshot()` lädt **ohne Lock** ein `Arc<StoreView>` (Zeigertabelle, Läufe, Datei-Handles) und setzt einen Pin (`D-209`: `ViewCell::load_full()`, 0 Locks, 0 Retries; Rang 30 nur unter Loom/Shuttle). Die Sicht ist vollständig im Sinne von `INV-VIEW-2`, die Zeigertabelle strukturteilend — sonst erkauft der lockfreie Lesepfad eine lineare Commit-Latenz.
2. Suche: Zeigertabelle → Delta-Läufe neu nach alt → Basis. Je Lauf eine Binärsuche im Fence-Block und eine im Block.
3. Der Zeiger führt zum Record. Aktive unversiegelte Log-Segmente werden **niemals** per `O_DIRECT` gelesen (sie liegen im Kernel-Page-Cache bzw. Commit-Puffer). Auf versiegelten Segmenten gilt: Cache-Treffer → Bereich aus dem gemeinsamen Puffer; Fehltreffer → ausgerichteter `O_DIRECT`-Lesevorgang, Prüfung `X` (und in Art 2 `M_rec`), dann Commitment und Tag.
4. Löschsperre und Sichtbarkeit werden **vor** der Rückgabe geprüft.
5. Hybridsuche: Filter → Text und SQ8 → Fusion → Records der Top-`3·k` in Plattenreihenfolge lesen → `f32`-Nachbewertung und Anzeigetext aus **demselben** Puffer.

| | Ist | Soll |
| --- | --- | --- |
| Kopien bei Cache-Treffer, unverschlüsselt | 1 bis 2 (`copy_from_slice`) [V] | 0 |
| Kopien bei Cache-Treffer, verschlüsselt | 1 bis 2 | 1 (Entschlüsselung) |
| Bereichsscan | alles in einen Vektor, Abbruch bei 100.001 [V] | Cursor, begrenzt durch einen Block je Lauf |
| Sperren je `get` | asynchrone Lesesperre und Vektorklon [V] | ein Zeigerklon |

Der Cache hält Blöcke **wie auf der Platte**, also verschlüsselt. Nach einem Widerruf des Subject-DEK ist damit auch der Cache unlesbar. **Grenze:** Bereichsscans mit Werten sind bei einem Wert-Log langsamer als in einem B-Baum, weil Nachbarn verstreut liegen. Deshalb nutzt jeder Vollscan `log_scan`.

#### 3.7.3 Versiegeln, Umlagern, Aufbewahrung, voller Datenträger

- **Checkpoint-Anlass:** vier volle Log-Segmente, 5 Minuten mit Änderungen [P], Löschlauf oder Herunterfahren. Damit sind höchstens 8 / 32 / 128 MiB nachzuspielen.
- **Ablauf:** Zeigertabelle einfrieren → Schlüssellauf schreiben → bei mehr als vier Läufen zusammenführen → Index-Cache anfordern → `fsync` je Datei → `sync_dir` → `ckpt` schreiben und sichern → Superblock-Platz schreiben → `fdatasync` → Sicht tauschen (Rang 30) → alte Dateien entfernen. Entfernt wird nur, was **keiner** der beiden Plätze referenziert und was hinter dem Nachspielpunkt des älteren Platzes keinen Frame enthält; so bleibt der ältere Stand öffnungsfähig.
- `DurableFileWitness` sichert die Reihenfolge im Typ:

```rust
pub struct DurableFileWitness { /* segment_id, len, blake3; kein öffentlicher Konstruktor */ }
impl StagedFile { pub fn finish(self) -> Result<DurableFileWitness>; }   // fsync + sync_dir
impl Publisher<'_> {
    pub fn publish(self, files: Vec<DurableFileWitness>, state: CheckpointState)
        -> Result<PublishedCheckpoint>;
}
impl PublishedCheckpoint { pub fn remove_obsolete(self) -> Result<RemovalReport>; }
```

- **Umlagern:** Ein Segment wird umgeschrieben, wenn ≥ 50 % seiner Bytes tot sind [P] **oder** sein frühester Löschtermin erreicht ist. Lebende Records wandern unverändert in ein Segment der Art 2.
- **Löschfrist:** Zurückgezogene Daten sind spätestens nach 24 Stunden (`Regulated`) oder 7 Tagen (sonst) physisch entfernt [P]. Eine Tilgung fällt erst weg, wenn keine ältere Fassung mehr existiert.
- **Kein zweiter Verdichter:** Umlagern und Zusammenführen laufen im Wartungs-Thread hinter einer I/O-Grenze und brechen an jeder Blockgrenze ab.
- **Voller Datenträger:** `RESERVE` ist beim Öffnen angelegt und deckt die Umlagerung eines Segments, einen Lauf und zwei Checkpoints. Korrigierte Formel (`B-8`, `SPEC Anh. A`): `≥ ⌈1,33 · ⌈1,15 · (2 · MAX_FILE_BYTES + LOG_SEGMENT_BYTES + 2 · C_max)⌉⌉`, also **`20 / 72 / 264 MiB`**. Gelöscht wird damit auch bei 100 % Füllstand. Auf Copy-on-Write-Dateisystemen gilt das nicht: Sie werden in allen Profilen abgelehnt. Nur `Standard` kennt die ausdrückliche Ausnahme `allow_cow_fs`; dann entfällt die Zusage `INV-ENOSPC-1`, und `doctor` meldet es.

#### 3.7.4 Öffnen, Abriss, kaltes Neuladen

1. `LOCK`, Dateisystemklasse, Profil, `incompat_flags`.
2. Superblock-Platz wählen, Checkpoint lesen und prüfen. Ist der neueste Checkpoint defekt, gilt der andere Platz, sofern dessen Dateien vollständig sind; der Vorgang steht im `OpenReport`.
3. Ab dem Nachspielpunkt die gesamte **Log-Kette** (`log-<id>.cseg`) auflösen und Frames prüfen (`C`, dann `K`) sowie anwenden; eine Lücke in der Kette hinter dem letzten Checkpoint (`S+1` da, `S+2` fehlt, `S+3` da) scheitert mit `MissingSegment`. Fehlt ein **Schlüssellauf**, entsteht er aus dem Log. Fehlt eine **Cache-Datei**, öffnet der Store und baut nach.
4. Erst **nach** Auflösung der Log-Kette das Verzeichnis gegen Checkpoint + nachgespielte Log-Kette abgleichen: Überzählige Dateien sind unveröffentlicht und werden entfernt. Fehlt ein vom Checkpoint referenziertes **Log-Segment**, scheitert das Öffnen mit `MissingSegment` und Dateinamen.
5. Löschsperren und Zähler laden. **Vor diesem Punkt gibt es keinen Lesezugriff.**
6. `fdatasync` auf das letzte Segment, erst dann `visible_seq` setzen. Sonst könnte ein nach Prozessabsturz gelesener Frame beim nächsten Stromausfall fehlen.
7. Vor dem ersten neuen Commit einen Superblock-Platz mit Zustand 0 schreiben und sichern. Sonst gälte nach einem Absturz ein altes Log-Ende als sauber geschlossen, und neue Commits gingen verloren.

**Regel für das Log-Ende.** Scheitert die Prüfung an Offset `o` bei erwarteter `CommitSeq = s`:

| Befund | Urteil | Verhalten |
| --- | --- | --- |
| Nächstes Segment nennt genau die Kette vor `o` | Segment wurde früher an `o` geschlossen | weiter im nächsten Segment |
| Das nächste Segment ist aktiviert (H gültig), nennt aber eine andere Kette | es wurde erst nach der Bestätigung des Vorgängers aktiviert, dort fehlen also bestätigte Daten | `LogCorruption`, kein Öffnen |
| Irgendein späterer Frame an einer 4-KiB-Grenze hat gültiges C und `durable_seq ≥ s` | bestätigte Daten sind beschädigt | `LogCorruption`, kein Öffnen |
| Nichts davon | abgerissener, nie bestätigter Schwanz | bei `o` schließen, neues Segment beginnen, im Bericht zählen |

**Segmentwechsel.** Das nächste Segment wird vorab angelegt, genullt und im Verzeichnis gesichert, aber ohne Kopf. Erst wenn die letzte Gruppe des alten Segments bestätigt ist, wird der Kopf mit deren Kette geschrieben und gesichert. Ein Segment gilt **nur dann** als nicht aktiviert, wenn Seite 0 (`0..4096`) sowie die erste Datenseite komplett `0x00` sind und kein Folgesegment existiert; ein non-zero-Segmentkopf mit ungültigem `H` scheitert hart mit `LogCorruption` (kein stilles Verwerfen bei 1-Bit-Flip).

Damit entfallen `WalTailPolicy`, Quarantäne-Kopien und die Suche nach Folgeframes. **Grenze:** Ein Bitfehler genau in der letzten bestätigten Gruppe ist nach einem Absturz nicht von einem Abriss zu unterscheiden. Nach sauberem Schließen schon, weil der Superblock das Ende nennt.

**Nach einem Sync-Fehler:** Zustand `Poisoned`; alle offenen Tickets melden `DurabilityOutcomeUnknown`; Lesen bis `confirmed_seq` bleibt erlaubt. `reload_cold()` schließt alle Handles, verwirft RAM und Cache, ruft `fadvise(DONTNEED)`, liest Superblock, Checkpoint und Log-Schwanz mit `O_DIRECT` und beginnt ein neues Segment. Kein zweiter `fdatasync` auf einen alten Handle. Gelingt `O_DIRECT` nicht, bleibt der Store lesend.

**Herunterfahren:** Wartung abbrechen → Spuren schließen, P0 zuerst leeren → letzte Gruppe sichern → Checkpoint, falls das Budget reicht → Superblock mit Zustand 1. Reicht es nicht, fehlt nur der saubere Schluss; das nächste Öffnen spielt nach.

#### 3.7.5 Löschen nach Art. 17

| Schritt | Wirkung | dauerhaft durch |
| ---: | --- | --- |
| 1 | Umfang auflösen: alle Fassungen aus dem Schlüsselindex, Ableitungen über `derived_from` | – |
| 2 | Löschsatz schreiben, Sperre setzen → Stufe `Gated` | Commit |
| 3 | Subject-DEK verwerfen, Register unter neuem Epochen-Schlüssel (`KEK_{e+1}`) in den anderen Platz von `subjects.kdb` schreiben + `fsync`, **danach** `KEK_e → KEK_{e+1}` atomar in TPM-NV/KMS umschalten, **erst danach** alten Platz überschreiben + `fsync` | `fsync` + TPM/KMS |
| 4 | aktives Segment schließen, betroffene Log-Segmente umlagern, Schlüssel-Läufe und Index-Dateien ohne die Daten neu schreiben | `fsync` |
| 5 | Checkpoint **N** und direkt danach **N+1** veröffentlichen; beide Superblock-Plätze kennen die alten Dateien nicht mehr | Superblock |
| 6 | alte Dateien entfernen, `sync_dir` | Verzeichnis |
| 7 | `verify-erased` Stufe 1 (entschlüsselt) und Stufe 2 (Rohbytes) über `log_scan` | – |
| 8 | Löschabschluss schreiben → Stufe `Purged` | Commit |
| 9 | `DeletionProofV4` mit Zeugnissen aller Schichten, signiert mit Ed25519; Eintrag im PII-freien Audit-Log (Hash-Kette, Merkle-Wurzel nach RFC 9162) | Commit |

- **Absturz an beliebiger Stelle:** Vor Schritt 8 ist der Auftrag offen und läuft beim nächsten Öffnen weiter; die Sperre gilt ab Schritt 2. Nach Schritt 8 existiert kein Platz mehr, der auf alte Dateien zeigt. Ein Rückfall auf den gelöschten Stand ist damit ausgeschlossen.
- **Laufende Leser:** Schritt 6 wartet höchstens `SNAPSHOT_LEASE`.
- **Teilmengen:** Löschen eines Dokuments lässt den Subject-DEK bestehen und überspringt Schritt 3. Dokumente mit mehreren Betroffenen und gesetzliche Aufbewahrung bleiben wie in `D-203` (Dokument-DEK, `Hold-DEK`, `Restricted`).
- **Kein Überschreiben von Datendateien:** Flash verteilt Schreibvorgänge um; 79–87 % der Überschreibungen lassen Reste [R]. Wirksam sind Schlüsselvernichtung **und** fristgebundenes Umlagern zusammen (EDPB 02/2025, NIST SP 800-88 Rev. 2).
- **Schlüsselkette:** Wurzel (Passphrase, TPM, KMS) → Epochen-Schlüssel (zufällig je Widerruf) → Store-DEK und Subject-DEK in `keys/subjects.kdb` mit zwei Plätzen. Nur mit Wurzel im TPM-NV oder externem KMS ist auch ein Flash-Rest des alten Platzes wertlos. Der Nachweis trägt deshalb das Feld `hardware_root_backed`.
- **Keine Wiederverwendung:** `subject_id` und `dek_id` zählen nur aufwärts, der Stand liegt im Checkpoint. Meldet sich eine gelöschte Person erneut, bekommt sie eine neue Kennung und einen neuen Schlüssel.

**Ränge:** `5 DOC_STRIPES` **nur für Schritte 1–2** (`Gated`-Setzung), vor Schritt 4 freigeben; `20 PUBLISH` in Schritt 5 und 6; `50 KEYS` in Schritt 3. **Kopien:** Umlagern kopiert Chiffrat unverändert (ohne `Subject-DEK`) einmal durch einen Puffer der Größe 1 MiB.

### 3.8 RAM-Teilbudgets je Profil

Werte in MiB, Startwerte [P], zu bestätigen durch M4. Vergleichsgröße: 100.000 × **384 d** in `Edge` (`38,1 MiB` SQ8 + `~18,4 MiB` HNSW-Topologie `M = 16` = **56,5 MiB real**, `D-208`). Für andere Dimensionen `dim` skaliert die Vektorkapazität umgekehrt proportional (`N_max ≈ Pool_Bytes / (dim + 184)` bei `M = 16`, bestehend aus Layer-0 `2M × 4 B = 128 B` + obere Ebenen + `16 B` `Sq8Params`): bei `768 d` sinkt die Vektorzahl auf rund 60 % je Profil.

| Pool | `Micro` | `Edge` | `Standard` / `Regulated` |
| --- | ---: | ---: | ---: |
| Commit- und Log-Puffer | 2 | 4 | 16 |
| Zeigertabelle (aktiv + eingefroren) | 2 | 8 | 64 |
| S3-FIFO-Cache | 16 | 64 | 512 |
| Checkpoint-Zustand, Idempotenz, Katalog | 2 | 8 | 32 |
| Sichtbarkeit und Metadaten | 3 | 8 | 64 |
| SQ8 und Graphtopologie | 28 | 72 | 512 |
| Text im RAM | 0 (blockweise) | 48 | 512 |
| Beobachtungs-Warteschlange | 8 | 8 | 8 |
| Umlagern, Zusammenführen, Indexbau | 8 | 32 | 128 |
| Suche (Arbeitspuffer) | 4 | 16 | 128 |
| Laufzeit, Allokator, Binary | 24 | 64 | 256 |
| **Summe** | **97** | **332** | **2.232** |
| Grenze 0,88 · `max_ram_mb` | 112 | 450 | 3.604 |

Die MemTable hielt bisher ganze Werte und belegte in `Edge` 64 MiB; die Zeigertabelle braucht ein Achtel.

---

## 4. Angriffe und Invarianten

### 4.1 Red-Team-Tabelle

| ID | Angriff | Konstruktive Abwehr | Test, der sie belegt |
| --- | --- | --- | --- |
| RT-01 | `fsync` meldet `EIO`, der nächste Aufruf meldet Erfolg | Kein zweiter Versuch auf demselben Handle; `Poisoned`; Rückkehr nur über `reload_cold` mit `O_DIRECT`. | `EIO` an jedem Sync-Punkt (simuliert und mit `dm-flakey`), danach Vergleich mit den bestätigten Commits. |
| RT-02 | Sektor reißt bei 512 Byte; Frame > 4 KiB teilweise oder umgeordnet geschrieben | Bestätigte Seiten werden nie überschrieben; Kette über den ganzen Frame; zwei Superblock-Plätze mit eigenem Digest. | Byte-Enumeration über Log und Superblock, dazu jede Teilmenge der Sektoren einer Gruppe bis 8 Sektoren. |
| RT-03 | Datenträger voll, Löschen braucht Platz; btrfs verweigert `unlink` | `RESERVE` deckt den größten Löschschritt; CoW-Dateisysteme abgelehnt. | `erase` bis `Purged` bei 100 % Füllstand auf echtem kleinem `ext4`; `btrfs`-Abbild wird abgelehnt. |
| RT-04 | Fremdes, unverschlüsseltes Segment wird untergeschoben | `store_id`, `segment_id` und Offset in C, K und X; Digest im Checkpoint. | Tausch ganzer Dateien, einzelner Blöcke und einzelner Records zwischen zwei Stores. |
| RT-05 | Wiederholung nach `DurabilityOutcomeUnknown` schreibt doppelt | Idempotenzschlüssel im Frame; Tabelle aus Checkpoint und Log. | Abbruch zwischen `fdatasync` und Antwort, kaltes Neuladen, Wiederholung: genau ein Commit. Dazu: Wiederholung nach Ablauf des Fensters wird abgelehnt. |
| RT-06 | Gelöschte Person kehrt zurück, alte Kennung entschlüsselt alte Reste | `subject_id` und `dek_id` nur aufwärts; Widerruf vor Neuanlage dauerhaft. | Löschen, neu anlegen, Rohabbild des alten Segments mit neuem Schlüssel öffnen: muss scheitern. |
| RT-07 | Uhr springt fünf Jahre vor und zurück | Reihenfolge nur über `CommitSeq`; keine Klemmung; Fristen laufen nur bei `WallTrust ≥ Rtc`, und wenn Wanduhr und Boot-Zeit um ≤ 1 h auseinanderlaufen [P]. | Simulierte Sprünge ±5 Jahre: keine automatische Löschung, keine Umordnung, Warnung im Bericht. |
| RT-08 | Jetson: Page Cache verdrängt GPU-Speicher | `O_DIRECT` zum Lesen; aktives Log ≤ ein Segment im Page Cache; `fadvise` beim Versiegeln. | 30 min Mischlast, `memory.stat` `file` ≤ 2 · `LOG_SEGMENT_BYTES` + 16 MiB. |
| RT-09 | Absturz zwischen den Dateien einer Publikation | Neue Dateien sind unsichtbar, bis ein 4-KiB-Platz umschaltet. | Abbruch nach jedem Systemaufruf eines Checkpoints: alter oder neuer Stand, nie gemischt. |
| RT-10 | Stromausfall 1 ms nach `Purged`, danach Rohabbild | Zwei Checkpoints und `sync_dir` **vor** der Meldung; Schlüssel vorher verworfen. | Abbruch nach jedem Schritt aus 3.7.5; Markerdaten in `data_dir` null Treffer; im Geräteabbild nur unlesbares Chiffrat. |
| RT-11 | `fsync` hängt 500 ms, Leser und Tokio hängen mit | Leser brauchen nur Rang 30 für einen Zeigerklon; Store hat eigene Threads; Dokumentstreifen dedupliziert aufsteigend. | 500-ms-Verzögerung je `fdatasync`: Such-p99 ≤ +15 %, Timer-Abweichung ≤ 2 ms, `try_observe` p99,9 ≤ 50 µs (R1/R2) / ≤ 100 µs (R0). |
| RT-12 | 100.001 Dokumente, zehn Werte zu 1 MiB, kaputter Textindex | Cursor ohne Sammelgrenze; große Werte direkt in den Zielpuffer; Index ist Cache. | Öffnen und Scan mit 250.000 Schlüsseln; RSS-Spitze bei 10 × 1 MiB ≤ 16 MiB zusätzlich; Textindex mit Bitfehler: Store öffnet, Suche meldet `degraded`, Aufbau schließt ab. |

### 4.2 Invarianten

**Stufe A — falscher Code übersetzt nicht**

| Kennung | Invariante | Mittel |
| --- | --- | --- |
| `INV-PUB-1` | Keine Datei wird referenziert, bevor Inhalt und Verzeichniseintrag gesichert sind. | `DurableFileWitness` ohne öffentlichen Konstruktor |
| `INV-PUB-2` | Alte Dateien verschwinden erst nach der Umschaltung. | `PublishedCheckpoint::remove_obsolete` verbraucht das Ergebnis der Publikation |
| `INV-LOCK-1` | Locks werden nur mit steigendem Rang genommen. | `RankedMutex`, `LockScope` (Restlücke 3.5) |
| `INV-ASYNC-1` | Der Store enthält keinen asynchronen Datei-Zugriff. | keine `tokio`-Abhängigkeit |
| `INV-CFG-2` | Es gibt keine Konfiguration ohne Profil. | `Store<P: Profile>`, kein `Default` |
| `INV-MEM-1` | Große Puffer existieren nur gegen eine Reservierung. | `Reservation`, `AlignedPool::take` |

**Stufe B — Format, Protokoll, Laufzeit, Test**

| Kennung | Invariante | Prüfung |
| --- | --- | --- |
| `INV-LOG-1` | Bestätigte Seiten werden nie überschrieben. | Schreibbeobachter im Test-Dateisystem |
| `INV-LOG-2` | Ein beschädigter bestätigter Frame wird nie still gekürzt. | Byte-Enumeration mit `durable_seq` |
| `INV-LOG-3` | `visible_seq ≤ confirmed_seq`. | Loom, Simulation |
| `INV-CACHE-1` | Jede Index-Datei kann fehlen, ohne dass eine Antwort falsch wird. | Löschen jeder Teilmenge der Cache-Dateien, Ergebnisvergleich |
| `INV-CACHE-2` | Ohne vollständige Sichtbarkeit, Rechte und Löschsperren gibt es keine Treffer, sondern `degraded`. | Test mit angehaltenem Aufbau |
| `INV-IDEM-1` | Gleicher Schlüssel, höchstens ein Commit; außerhalb des Fensters Ablehnung. | RT-05 |
| `INV-DELETE-4` | Nach `Purged` kennt kein Superblock-Platz eine Datei mit gelöschten Daten. | RT-10 |
| `INV-DELETE-5` | Zurückgezogene Daten sind spätestens zur Löschfrist physisch entfernt. | Simulierte Uhr, 30 Tage Last |
| `INV-ID-1` | `segment_id`, `subject_id`, `dek_id` und `CommitSeq` werden nie wiederverwendet. | Eigenschaftstest über Neustarts |
| `INV-INLINE-1` | Daten mit Personenbezug stehen nie als direkter Wert im Schlüsselindex. | Prüfung beim Schreiben, Markertest |
| `INV-ENOSPC-1` | Löschen gelingt bei 100 % Füllstand. | RT-03 |

### 4.3 Nicht-Garantien

| Nicht-Garantie | Bedingung | Mitigation | Restrisiko |
| --- | --- | --- | --- |
| Dauerhaftigkeit auf lügenden Geräten | Gerät bestätigt `FLUSH`, ohne zu schreiben | `doctor` misst `fsync`-Latenz (< 20 µs warnt) und prüft FUA | Verlust bestätigter Commits bei Stromausfall |
| Erkennen eines Bitfehlers in der letzten Gruppe | Absturz ohne sauberes Schließen | Zähler im `OpenReport` | letzte Gruppe gilt als Abriss |
| Löschung auf Flash-Ebene | Reste in Reserveblöcken | Schlüsselvernichtung, Löschfrist | ohne `hardware_root_backed` lesbar, wenn Wurzel **und** Chip-Abbild vorliegen |
| Schutz vor gezielter Fälschung | Betrieb ohne Verschlüsselung | Kette mit `store_id` erkennt Verwechslung | wer Dateien schreibt, kann Prüfsummen neu rechnen |
| Zurücksetzen auf ein altes Gesamtabbild | Angreifer kopiert `data_dir` und `keys/` zurück | Zähler im TPM, wo vorhanden | ohne TPM unbemerkt |
| Harte Echtzeit | Standard-Linux | getrennte Threads, Fristen | einzelne Ausreißer über der Frist |
| Schnelle Bereichsscans mit Werten | verstreute Records | `log_scan`, Plattenreihenfolge | langsamer als ein B-Baum |
| Mehrere Prozesse | – | `LOCK` | wirkt nur gegen kooperierende Prozesse |
| Sicherungen und Dateisystem-Journale | Kopien außerhalb von `data_dir` | Löschliste bei Wiederherstellung | alte Kopien behalten Chiffrat |

---

## 5. Zahlen und Messungen

### 5.1 Zielwerte

Alle Zielwerte [P]; Ist-Werte aus `target/reports` und `evidence/`, 10.000 Dokumente sofern nicht anders genannt. RocksDB-Werte liegen nur als Recherche vor und sind deshalb nicht als Vergleich für ein Gate zugelassen.

| Metrik | Ist | SQLite | `redb` | RocksDB | `Micro` / `Edge` / `Standard` | Messmethode | Gate |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Suche, 1 Thread (bis 100k) / 8 Threads (@10k), p50 / p95 / p99 | 1T: 3,22 / 4,48 / 4,75 ms; 8T: 11,90 / 16,62 / 18,56 ms [V, 17.12., DEGRADED] | 1T: 24,87 ms; 8T: 37,88 / 45,26 / 48,06 ms [V] | – | – | 1T p50 ≤ 1,5 ms (bis 100k); 8T @10k ≤ 12 / 18 / 22 ms (`Edge`) | `storebench` / `scale` | keine Verschlechterung > 5 % |
| Suche unter Schreiblast, p50 / p95 / p99.9 | p99.9 7,02 ms, 0 > 30 ms [V, 17.12.] | überlastet (max 78,4 s) [V] | – | – | – / ≤ 25 / 60 ms / ≤ 15 / 35 ms | `storebench` (`n ≥ 5`, `B-1071`) | vor Release 1.0 |
| Dauerhafte Schreibvorgänge, einzeln | 347–404 Dok./s [V] | 146–187 Dok./s [V] | – | – | ≥ 60 / ≥ 400 / ≥ 800 Dok./s | `storebench`, Ziel mit Stapel 16 | Welle 1 |
| Commits je `fsync`, 32 Schreiber | 25,6 [V, VM] | – | – | – | ≥ 8 / ≥ 16 / ≥ 25 | Zählwerk | Welle 1 |
| Einzelner Commit, Mittel | 2,5–2,9 ms je Dokument [V]; 5,2 ms vor der Vorabnullung [V, 07.12.] | 5,3–6,8 ms [V] | – | – | Gerät + ≤ 0,3 ms | gegen reines `fdatasync` | Welle 1 |
| Punktlesen, warm: 5.000 / 1 Mio. Schlüssel | 0,76 / 1,75 µs [V, 07.12.] | – | 1,11 / 1,31 µs [V, 07.12.] | – | ≤ 3 / ≤ 1,5 / ≤ 0,8 µs | `criterion` | ≤ 1,1× `redb` |
| Scan 500 / 10.000 | 119,1 µs (`redb_comparative`, 17.12., kopiert Werte) | – | 80,0 µs geliehen / 162,0 µs kopiert [V, 17.12.] | – | nur Schlüssel ≤ 1,0× `redb` (`≤ 80 µs`, 0 Allocs) | M3 (`B-549` / `B-530`) | Phase 2 / Welle 1 |
| Scan 500 / 10.000 mit Werten, warm | – | – | wie oben | – | ≤ 2,5× `redb` | M3 | Welle 1 |
| Gemischte Last, ein Schreibvorgang je Commit | 41,27 ms [V, 17.12., `redb_comparative_bench`] | – | 41,84 ms [V, 17.12.] | – | ≤ 1,1× `redb` | `redb_comparative_bench` auf `ext4` | M3 (`B-1061`) |
| RSS bei 10.000 Dokumenten, ganzes Produkt | 97–105 MiB [V] | 9 MiB [V] | – | – | ≤ 40 / ≤ 60 / ≤ 90 MiB | `smaps_rollup` | Index-Arbeit (M4) |
| RSS bei Vollausbau | 131,4 MiB bei 30.000 × 128 d [V, 17.12.]; 100.000 ungeprüft | – | – | – | ≤ 112 (50.000) / ≤ 220 Ziel (≤ 250 Hard-Gate, 100.000) / ≤ 2.304 MiB (500.000) | cgroup v2 `memory.current` | AB-4, M4, `D-208` |
| Zusatzspitze 10 × 1 MiB | nicht belastbar gemessen (0.2) | – | – | – | ≤ 4 / ≤ 16 / ≤ 16 MiB | DHAT | Welle 1 |
| `open()` nur Speicherkern, 10.000 Dokumente | 15,0 ms (`lsm_open_close`, 17.12.) [V] | – | – | – | `Micro` ≤ 100 / `Edge` ≤ 15 / `Standard` ≤ 15 ms | Spans, kalter Cache | M7 |
| bis zur ersten Suche, ganzes Produkt | 301,2 ms Clean / 2.758,1 ms WAL-Rest (10k, 17.12.) [V] | Median 10,2 ms [V] | – | – | Clean Open `≤ 300 ms` (`Micro`) / `≤ 50 ms` (`Edge`/`Standard`, Kern ≤ 15 + Index ≤ 35 ms), Crash-Open (10k) `≤ 500 ms` (`D-208`) | `r1-measure`, kalter Cache | Index-Arbeit (M7) |
| Wiederanlauf mit 1 Mio. Schlüsseln | 4,5 ms Clean / 43,7 ms WAL-Rest (`competitive_kv` 17.12., INVALID wegen Swap) | – | 4,8 ms (INVALID) | – | – / ≤ 50 / ≤ 20 ms (bei WAL-Rest ≤ 2.000 Frames) | M3, nach `SIGKILL` | Welle 1 |
| Schreibverstärkung, Dokumentlast (2–3 KiB, einzeln) | 38,8× `/proc/self/io` (Large-Folio-Artefakt, 17.12.); real Format 8 ~6,0–6,1× [H] | rund 30× [V] | 44–60× [R] | 15–25× [R] | ≤ 4 / ≤ 3,5 / ≤ 3,5 | M1 (`EXP-1`/`EXP-2`, `/sys/block`) | AB-5 |
| Allokationen je Commit | 45,7 [V, VM] | – | – | – | ≤ 6 | DHAT | Welle 1 |
| Beruhigung nach 30.000 Dokumenten | 105,86 s [V, 17.12., `scale__30000`] | – | – | – | ≤ 10 s | `quiesce` | Index-Arbeit (`B-359`) |
| Bestätigte, verlorene Commits | 0 von 4.788 bei 50× `SIGKILL` [V, 17.12., `storebench`]; Stromausfall ungeprüft | 0 von 4.740 [V] | – | – | 0 von ≥ 3.500 | AB-3, M2 | AB-3 |

### 5.2 Pflichtmessungen

Einzeln über `tools/cc/iso.sh`, `MemorySwapMax=0` (0 Swap-Seiten zwingend), `no_turbo=1`, fester Governor, Start `< 75 °C`, Pause `≥ 85 °C`, `INVALID ≥ 88 °C`, `n ≥ 5` (Vergleichsläufe `n ≥ 10`), `POSIX_FADV_DONTNEED`-Kaltcache, `HdrHistogram` mit Coordinated-Omission-Korrektur, `cgroup memory.current` (`D-208` / `B-1071`). Rohdaten nach `evidence/`, Berichte nach `target/reports/`. **Termin:** M1 (`EXP-1`/`EXP-2`) und M2 (LazyFS) gehören zur Abnahme nach 1.5. M3, M4, M5 (`EXP-3`) und M7 laufen parallel, M6 und `dm-log-writes` später.

| Nr. | Frage | Aufbau | Schwelle | Folge |
| --- | --- | --- | --- | --- |
| M1 | Wie viel schreibt der heutige Kern wirklich? | `/sys/block/*/stat`, cgroup v2 `io.stat` und SMART/EXT_CSD; Last: 100.000 × 3 KiB, 100.000 × 200 B, 20 % Überschreiben, einzeln und 16 je Commit; heutiger Kern, `redb`, Schreibmuster des neuen Formats als Testprogramm mit und ohne Nullung (`EXP-1`/`EXP-2`) | heutiger Kern < 6× ohne Sammeln, auf NVMe und eMMC | AB-5 in 1.5 |
| | | | Nullung > 40 % und `fallocate` ≤ 1,5× langsamer | `Micro` und `Edge` ohne Nullung |
| M2 | Überlebt jeder bestätigte Commit? | LazyFS ≥ 300 Zyklen mit ≥ 3.500 Bestätigungen; `dm-log-writes` an jedem `FLUSH`/`FUA` | > 0 Verluste | Welle hält an, Fehler zuerst |
| M3 | Wo steht HEAD gegen `redb`? | Punktlesen, Scan 500/10.000, Wiederanlauf 1 Mio. auf R1 | Abstand beim Scan < 1,5× | Scan-Ziel in 5.1 wird auf ≤ 1,5× mit Werten verschärft |
| M4 | Wohin geht der RAM? | Pool-Bilanz bei 10.000/50.000/100.000, `smaps_rollup`, DHAT | größter Posten zuerst | Reihenfolge der Index-Arbeit, nicht der Kern |
| M5 | `O_DIRECT` oder gepuffert mit `fadvise`? | Punktlesen, Nachbewertung (30 Records), Log-Anhängen; NVMe, eMMC, Jetson mit GPU-Last | siehe E3 | Lesepfad oder Anhängen wechselt, Format bleibt |
| M6 | Welcher Allokator? | `glibc`, `glibc` mit zwei Arenen, `mimalloc`; 3 × 30 min | RSS ≤ −20 % und p99 ≤ +10 % | `mimalloc` als Vorgabe im CLI-Binary, nie in der Bibliothek |
| M7 | Wie verteilt sich die Öffnungszeit von 325 ms? | Spans bei 10.000/30.000/100.000, mit und ohne Log-Rest, getrennt nach Kern, Index-Laden und Datensatz-Scan | größter Posten zuerst | Reihenfolge der Index-Arbeit, nicht der Kern |

---

## 6. Umsetzung

### 6.0 Reihenfolge (fortgeschrieben durch [`D-211`](D-211-single-truth-8r-architekturentscheid.md))

Die aktive 1.0-Umsetzung folgt dem VoI-gegateten Fünf-Phasen-Pfad für **`O7 — Single-Truth-8R`** in [`D-211`](D-211-single-truth-8r-architekturentscheid.md) und [`docs/SPEC-IMPL-8R.md`](../SPEC-IMPL-8R.md) (Phase 0 Messhygiene & VoI → Phase 1 Spur A Indizes & SIMD → Phase 2 Compliance → Phase 3 `Single-Truth-8R` Store-Reduktion & `0 tokio` → Phase 4 revidierte Abnahme `B-539`).

Die nachfolgenden Wellen 0–3 (§6.1) gelten **ausschließlich** für den bedingten Fallback **`O2` (`Format 9S` / `kern9`)**, falls eine Umkehrbedingung aus Abschnitt 1.5 eintritt. Vor Eintritt einer Umkehrbedingung entsteht kein Code für Format 9S.

### 6.1 Wellen (nur bei Neubau)

Je Welle gilt `D-194`: ergänzen, umstellen, entfernen. `main` übersetzt nach jedem Commit. Umfang [H], Messlaufzeiten sind Untergrenzen aus Zyklenzahl und Zyklusdauer [H].

| Welle | Umfang | LoC neu | Gate | Abbruch, wenn | Rückfall | Mindest-Messlaufzeit |
| --- | --- | ---: | --- | --- | --- | --- |
| **0 Fundament** | Codecs für 3.6 ohne I/O, Golden-Dateien, Fuzzer; Absturz-Testrahmen aus S0 um Superblock und Segmentkopf erweitern; `contextra-sys`-Erweiterungen. Messungen liegen aus S1 vor. | 2.600 | Byte-Enumeration über alle Formate; Fuzz je 1 h ohne Absturz; fünf Messberichte liegen vor; jedes neue Gate einmal rot (`R-12`) | Byte-Enumeration findet eine Lücke im Formatentwurf, die Abschnitt 3.6 nicht schließen kann | F1 | ≈ 24 h |
| **1 Senkrechter Schnitt** | Commit-Thread, Spuren, Idempotenz, Zeigertabelle, Schlüssel-Läufe, Checkpoint, Sicht, Cursor, Öffnen, kaltes Neuladen, Lock-Ränge | 6.200 | Differenztest gegen alten Kern und `redb` über 10^6 Operationen; Byte-Enumeration; Loom; RT-01, 02, 04, 05, 07, 09, 11; LazyFS ≥ 3.500 Bestätigungen; Zielwerte „Welle 1“ | > 9.000 LoC oder Gate nach drei Korrekturrunden rot | F2 für den Index, sonst F1 | ≈ 30 h |
| **2 Raum und Löschen** | Umlagern, Zusammenführen, `RESERVE`, Budget, Löschlauf, Epochen-Schlüssel, Löschfrist, Nachweis, `verify-erased` | 2.700 | RT-03, 06, 10; Löschmatrix `c1` bis `c7`; Schreibverstärkung ≤ Ziel; voller Datenträger auf echtem `ext4` | RT-10 nach zwei Entwurfsänderungen rot | Löschen ohne Frist, nur ausdrücklich und sofort; `Regulated` bleibt gesperrt | ≈ 24 h |
| **3 Umschalten** | Port `IndexCache`, Engine, Text, Vektor; alter Kern, `StorageEngine` und Altabhängigkeiten entfernen; Latest-Value-Register | 900, dazu −41.400 | RT-08, 12; Dauerlauf 10 × 100.000 Dokumente mit `doctor`; `dm-log-writes`; E2E-0 bis E2E-3; RSS- und Öffnungsziele; 1.000 harte Stromtrennungen | Recall@10 fällt > 0,01 oder Such-p95 steigt > 10 % | Umschaltung zurück auf den alten Kern (Feature), Ursache beheben | ≈ 100 h, davon 35 h Stromtrennung |

Summe neu 12.400 LoC. **Feldfreigabe** (nicht Release 1.0) verlangt zusätzlich die 1.000 Stromtrennungen auf R0 und R2.

### 6.2 Regeln während der Umsetzung

1. Der alte Kern bekommt keine neuen Funktionen und keine Formatänderung. Zulässig sind Korrekturen für jeden Befund der Abnahme. `B-511` wird in AB-4 aktiv gesucht, nicht zurückgestellt.
2. Keine zwei Kerne im Release. Das Feature `kern9` steht auf der Liste verbotener Release-Features, bis Welle 3 es entfernt.
3. Benchmarks vergleichen nur Läufe vom selben Gerät und Tag.
4. Ein Formatfeld ändert sich nach Ende von Welle 1 nur noch mit neuer Formatnummer.

### 6.3 Abnahme dieser Entscheidung

Erfüllt, wenn die revidierte Abnahme `B-539` (Abschnitt 1.5) am eingefrorenen `Single-Truth-8R`-Prüfling bestanden ist (`D-211`) — bzw. im bedingten Eskalationsfall nach Abschluss von `Blob-V6` oder `O2`-Welle 3. Bis zum Eintritt einer Umkehrbedingung ist `Single-Truth-8R` (`STORE_FORMAT = 8`, `MANIFEST` v3) der aktive 1.0-Pfad und Format 9S bedingter Fallback.

---

## Anhang: Doku- und Gate-Änderungen

Mit diesem Dokument geändert (nur Dokumentation, kein Code):

| Datei | Änderung |
| --- | --- |
| `docs/SPEC.md` | Version 10.0: §5 neu, §2.5, §3, §4, §9, §10 und Anhang A angepasst, Ist und Soll getrennt |
| `docs/ENTSCHEIDUNGEN.md` | Rev. 20, Zeile `D-207`, nächste freie Kennung D-208 |
| berührte Entscheidungen aus 0.4 | auf den geltenden Stand umgeschrieben |
| `BACKLOG.md` und Backlogs von `store`, `ports`, `types`, `sys`, `crypto`, `vector`, `text`, `engine`, `graph`, `checkpoint`, `testkit`, `bench`, `arch`, Fassade | Wellen und Messungen eingetragen, abgelöste Einträge entfernt |
| `README.md`, `CLAUDE.md`, READMEs der berührten Crates | Verweise, Ist-/Soll-Stand |
| `docs/research/INDEX.md` | angelegt, weil SPEC und `CLAUDE.md` darauf verweisen |

Folgt mit der jeweiligen Welle (Code, Konfiguration, Gates):

| Datei | Änderung | Welle |
| --- | --- | --- |
| `crates/contextra-store/src/manifest/core.rs` | Formatkonstante 8 entfällt, neue Konstante im Kern | 3 |
| `tools/checks/docs_consistency.py` | K8 liest den Formatwert aus dem neuen Kern | 3 |
| `capabilities.toml` | Tabelle in 3.1 | 3 |
| `deny.toml` | Ausnahme „TRANSITION E29“ für `tokio` streichen; `ahash` und `rand` im Store verbieten | 3 |
| `tools/checks/erasure_gates.py` | Schichtenliste: Log, Schlüssellauf, Index-Cache, Checkpoint, Schlüssel | 2 |
| `tools/checks/check_release_without_fault_code.sh` | `kern9` als verbotenes Release-Feature | 1, entfällt in 3 |
| `tests/arch/tests/arch.rs` | Regeln für Lock-Wurzeln, `tokio`, `ahash`, `rand`; `D-94`-Prüfung ohne Ausnahme | 1 und 3 |
