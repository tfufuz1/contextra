# Löschen und Nachweis im heutigen Kern (Format 8)

Stand: 2026-12-22, geprüft gegen `1f4b97f63` samt nicht committeter Änderungen im Arbeitsbaum. Alle Code-Aussagen sind **statisch** belegt (gelesen, nicht ausgeführt). Zeilennummern verschieben sich, deshalb steht der Funktionsname dabei. Kürzel der Quellen erklärt [`HERKUNFT.md`](HERKUNFT.md), Schlüsselvernichtung steht in [`schluessel-und-verschluesselung.md`](schluessel-und-verschluesselung.md).

Pfade ohne Präfix liegen unter `crates/contextra-store/src/`, mit `engine/` unter `crates/contextra-engine/src/`.

## 1. Vier Dinge, die nicht verwechselt werden dürfen

| Stufe | Bedeutung | Was danach noch auf der Platte liegt | Heute |
|---|---|---|---|
| **Ausblenden** (`Retired`, `Gated`) | Suche und Lesen liefern das Dokument nicht mehr | alles | Umgesetzt. `delete` und `erase(…, Accepted/Gated)` |
| **Physisch entfernen** (`Purged`) | Dateien ohne die Daten neu geschrieben, alte per `unlink` und `sync_dir` entfernt | Flash-Reste, Dateisystem-Journal, Sicherungen | Umgesetzt, mit den Lücken in Abschnitt 3 |
| **Schlüssel vernichten** (`CryptoShred`) | Chiffretext, auch in Kopien, ist ohne Schlüssel wertlos | Chiffretext | Offen, im Code nicht vorhanden (`B-300`, `B-303`) |
| **Nachweisen** (`verify-erased`, Zeugen, `DeletionProof`) | Belegt, was geprüft wurde und was nicht | entfällt | Teilweise: Zeugen und Byte-Scan ja, Signatur nein (`B-301`) |

Physisches Entfernen und Schlüsselvernichtung ersetzen einander nicht. Der EDPB behandelt auch verschlüsselte personenbezogene Daten weiter als personenbezogen ([Guidelines 02/2025](https://www.edpb.europa.eu/system/files/2026-07/edpb_guidelines_202502_blockchain_v2_en.pdf)). Umgekehrt erreicht kein `unlink` die Ersatzblöcke einer SSD. **Entschieden** in `D-203` und `D-101`.

## 2. Heutiger Ablauf von `erase(…, Purged)`

1. **Dokumentsperre**, dann Retire-Commit (Tombstones für Datensätze und Manifest). `erase_batch_impl`, `engine/collection/purge.rs:309`.
2. **Zielmenge bilden:** Slots aus dem Quellendatensatz (sie sammeln sich über alle Fassungen an, bis `Purged` erreicht ist, `CatalogState::apply` in `lsm/catalog_state.rs:476`), dazu ein Durchlauf aller älteren Generationen (`scan_generation`).
3. **Auftrag annehmen** (`accept`, `erasure/mod.rs:1022`): Journal `erasure/journal.log`, `fsync`.
4. **Sperre veröffentlichen** (`publish_gate`, `:1145`): Lesewege und Compaction kennen die Schlüssel ab jetzt als gelöscht.
5. **Entfernen** (`purge_store`, `:1259`): MemTable filtern, betroffene SSTables einzeln neu schreiben (`erase_compact_tick`), WAL schneiden (`erase_wal_cut_inner`, `erasure/purge_lsm.rs:471`), betroffene Vektor- und Textsegmente neu schreiben (`erase_segments`, `erasure/purge_segments.rs`).
6. **Messen:** fünf Scanner (MemTable, SSTables, WAL, Vektorsegmente, Textsegmente) mit Positivkontrolle.
7. **Siegeln** (`seal`, `:1375`): verweigert, solange Dateilöschungen ausstehen oder ein Scanner Reste zählt. Räumt vorher Quarantänedateien, die Zieldaten tragen können.
8. **Abschließen** (`complete`, `:1583`), Quelle im Katalog als `Purged` markieren.

Gut gelöst und zu erhalten (**Umgesetzt**, statisch geprüft):

- Jede Datei wird erst nach dauerhaftem Manifestwechsel gelöscht. Die Liste `pending-delete.list` wird vor dem `unlink` atomar geschrieben, ein Fehler bei `sync_dir` lässt den Eintrag stehen (`erasure/pending.rs`).
- Offene Leser halten Dateien über `file_lease.rs`. `seal` wartet darauf.
- Quarantäne, `orphan/` und `wal.quarantine/` werden vor dem Siegel geprüft; Unlesbares wird im Zweifel gelöscht (`dispose_for_purge`, `erasure/quarantine.rs:35`).
- Während ein Auftrag sperrt, werden keine Segmente zusammengeführt, damit gesperrte Bytes nicht in neue Dateien wandern (`merge_windows`, `lsm/ops/segment_merge.rs:115`).
- Textindex und Relationen im RAM werden vor dem Auftrag bereinigt (`purge_text_now`, `engine/apply/views.rs:574`), außer ein älterer Leser braucht sie noch.
- Absturztests für jede Phase: `tests/core/erasure_crash_phases.rs`, `tests/core/wps_erase_segments.rs`.

## 3. Jeder Ort, an dem Inhalte liegen können

„Erfasst“ heißt: Der Löschlauf entfernt die Daten **und** ein Scanner prüft es. „Nur entfernt“ heißt: Es fehlt die Prüfung.

| Ort | Inhalt | Heute | Lücke | Lösung |
|---|---|---|---|---|
| MemTable, auch unveränderliche | Text, Vektor, Metadaten, Schlüssel | Erfasst: `purge_memtables`, Scanner `LsmMemtable` | freigegebener Speicher wird nicht genullt | §4.9 |
| Aktives WAL | dito | Erfasst: Schnitt mit Rotation, `erase_wal_cut_inner` | keine | – |
| **Ältere WAL-Segmente** | dito | **Nicht erfasst**, wenn sie nach Größe rotiert wurden oder vor dem Neustart entstanden | `Purged` trotz Klartext im Datenverzeichnis | §4.1 |
| SSTable-Blöcke | dito | Erfasst: `erase_compact_tick`, Scanner `SsTableAllLevels` | ganze Datei wird neu geschrieben | §5 |
| SSTable-Index und Bloom | Grenzschlüssel, Hashes | Erfasst (Teil derselben Datei); verschlüsselt versiegelt (`SstableBuilder::finish`) | keine | – |
| Vektorsegmente `vec-*.csg` | f32- und SQ8-Vektor | Erfasst | bis 64 MiB je Einzellöschung neu | §5 |
| Textsegmente `txt-*.csg` | Terme, Häufigkeiten | Erfasst | dito | §5 |
| Sichtbarkeitssegmente `vis-*.csg` | Slotnummern | bewusst nicht geprüft | kein Inhalt, nur Slotnummern | – |
| Metadaten und Relationen | Felder, Kanten | liegen in Datensatz und Manifest, damit in SSTable/WAL erfasst; RAM-Sicht bereinigt | keine eigene Datei | – |
| `MANIFEST` | Dateinamen, Mandant, Collection, Slotbereiche | enthält keine Dokumentschlüssel | keine | – |
| **`actor_state-*.bin`** (Katalog) | Dokumentschlüssel, Version | **Schlüssel bleibt absichtlich** (Schutz gegen Wiederverwendung der Version), `mark_purged`, `lsm/catalog_state.rs:271` | oft Dateipfad oder Kundennummer | §4.5 |
| `time_index-*.bin` | Zeit → `CommitSeq` | kein Inhalt, versiegelt bei Verschlüsselung | keine | – |
| **Abgeleitete Dateien eines gescheiterten Flushs** | Vektoren, Terme, Katalog | **Nicht erfasst**: Scanner sieht nur, was im Manifest steht | bis zum nächsten erfolgreichen Flush oder Öffnen | §4.2 |
| **`staging/`** | halbfertige Merge-Segmente | Löschen nach Fehler nur versuchsweise (`remove_best_effort`), sonst beim Öffnen | dito | §4.2 |
| **`*.tmp`-Reste** | SSTable- oder Segmentinhalt | beim Öffnen | dito | §4.2 |
| `quarantine/`, `orphan/`, `wal.quarantine/` | beliebig | Erfasst vor `seal` | Zeitdatei `quarantine.seen` in Arbeit | – |
| `segment-loss/` | Dateinamen, Slotbereiche | kein Inhalt | keine | – |
| **`erasure/journal.log`** | **Dokumentschlüssel im Klartext, auch im verschlüsselten Store** | bleibt nach Abschluss bis zur Verdichtung | Schlüssel des gelöschten Dokuments überlebt | §4.4 |
| Block-Cache | Klartextblöcke | alte Datei wird verdrängt (`evict_file`, `erasure/purge_lsm.rs:115`) | Seiten nicht genullt | §4.9 |
| Seitencache des Kernels | Dateiseiten | SSTables lesen mit `O_DIRECT`, WAL und Segmente gepuffert | Inhalt bleibt im DRAM bis zur Wiederverwendung | §4.9 |
| HNSW-Graph | Kanten, Vektoren | nur RAM, Neuaufbau | würde bei Einführung **unverschlüsselt** geschrieben (§4.8) | §4.8 |
| Offene Snapshots | alte Fassungen | Sperre wirkt je Zugriff; Datei bleibt bis Freigabe | `seal` meldet Fehler statt Erfolg, richtig | – |
| Hardlinks und Kopien des Verzeichnisses | alles | nur gemeldet (`hardlinked_files`) | nicht löschbar | §6 |
| Swap, Core-Dumps, SSD-Reserve, Dateisystem-Journal | Reste | nicht erreichbar | Garantiegrenze | §7 |

## 4. Lücken und Lösungen

### 4.1 Größenrotierte WAL-Segmente überleben `Purged`

**Problem und Ursache (Offen, höchste Priorität).** Erreicht das WAL seine Segmentgröße (gleich `memtable_size_limit`, in der Fassade 8 MiB), rotiert `run_wal_writer_actor` und **verwirft** den Pfad des abgelösten Segments: `drop(ctx.prepare_segment_rotation().await)` in `lsm/actor.rs:2043`. Nur die Rotation durch eine Flush-Barriere (`:1911`) meldet ihn weiter. Der Löschlauf entfernt ausschließlich die gemerkten Pfade (`sealed_wal_paths.drain`, `erasure/purge_lsm.rs:628`), setzt aber den Anker hinter das alte Segment. Der WAL-Scanner überspringt alles vor dem Anker (`seg_id < anchor_seg_id`, `:946`). Beide Fehler ergänzen sich: Die Datei bleibt liegen, und die Messung meldet null Reste.

Dasselbe gilt nach einem Neustart mit mindestens zwei WAL-Segmenten, weil `sealed_wal_paths` leer beginnt (`lsm/recovery.rs:1157`).

**Folge.** Text, Vektor und Metadaten eines als `Purged` gemeldeten Dokuments liegen weiter im Datenverzeichnis, bis der nächste normale Flush (`cleanup_obsolete_artifacts`, `lsm/ops/compaction.rs:782`) oder das nächste Öffnen (`remove_stale_wal_segments`, `lsm/recovery.rs:102`) aufräumt. Bei einem Archiv ohne neue Schreibvorgänge kann das beliebig lange dauern. Kein Datenverlust, aber eine falsche Löschzusage. Im unverschlüsselten Store findet der Byte-Scan der Fassade die Reste nachträglich, im verschlüsselten nicht.

**Lösungswege.**

| Weg | Vorteil | Nachteil | Formatbruch |
|---|---|---|---|
| A: Pfad der Größenrotation ebenfalls merken | zwei Zeilen | Neustart, Fehlerpfade und geleerte Merkliste bleiben Lücken | Nein |
| **B: Verzeichnisdifferenz im Löschlauf** wie im Flush | selbstheilend, deckt auch §4.2 ab, vorhandene Funktion nutzbar | ein `read_dir` je Auftrag | Nein |
| C: Scanner prüft alle vorhandenen WAL-Dateien statt ab Anker | Messung wird unabhängig vom Entfernen | allein nur ein Fehler statt einer Lösung | Nein |

**Empfehlung: B und C zusammen.** B entfernt, C beweist. A kann entfallen, die Merkliste wird dann überflüssig.

**Ablauf im Detail.** Unter `flush_mutex`:

1. WAL-Barriere, neues Segment `n` mit Kopf und Anker.
2. Überlebende Einträge in neue SSTable, `fsync`, `rename`, `sync_dir`.
3. Abgeleitete Dateien schreiben, `fsync`, `sync_dir`.
4. `MANIFEST` anhängen (`Add`, `WalCheckpointV5`, `FusedFlush`), `fdatasync`. **Ab hier gilt der neue Stand.**
5. Verzeichnis lesen. Obsolet sind WAL-Dateien mit `id < min_replay_seg_id` und abgeleitete Dateien, die im **frisch gelesenen** Manifest nicht stehen.
6. Namen atomar in `pending-delete.list` schreiben, dann `unlink` je Datei, dann ein `sync_dir`, dann Liste leeren.
7. Scanner über **alle** Dateien, die dem WAL-Namensschema entsprechen. Trifft er auf ein Segment vor dem Anker, zählt es als Rest, ohne es zu dekodieren.
8. `seal`.

| Störung | Verhalten |
|---|---|
| Absturz nach 1–3 | altes Manifest gilt, neue Dateien sind Waisen, WAL vollständig, Auftrag bleibt offen und gesperrt |
| Absturz nach 4 | neues Manifest gilt; Öffnen entfernt alte WAL-Segmente |
| Absturz nach `unlink`, vor `sync_dir` | Dateiname kann nach Stromausfall wieder auftauchen; Liste und Öffnen räumen erneut |
| Datenträger voll in 2 oder 3 | `InsufficientSpace`, Auftrag bleibt offen (§4.6) |
| E/A-Fehler in 4 | Manifest vergiftet, keine Datei wird gelöscht |
| E/A-Fehler in 6 | Liste behält den Eintrag, `seal` verweigert |
| gleichzeitiges Lesen | alte SSTable bleibt über Lease lesbar, Sperre blendet Inhalte aus, `seal` wartet |
| gleichzeitige Compaction | wartet auf `flush_mutex` |
| Sicherung durch Kopieren im Betrieb | nicht unterstützt (§6) |

**Nachweis.** Test mit kleiner Segmentgröße (`memtable_size_limit = 4 KiB…64 KiB`), Kanarienvogel im ersten Segment, mindestens zwei Größenrotationen, `erase(…, Purged)`, danach roher Verzeichnis-Scan ohne vorheriges Schließen. Zweite Variante mit Neustart vor dem Löschen. Dritte mit Verschlüsselung: Dort Anzahl und kleinste Segmentnummer der `wal_*.wal`-Dateien prüfen, weil ein Byte-Scan nichts findet. Gegenprobe: Schritt 5 abschalten, dann muss Schritt 7 anschlagen und `seal` verweigern.

**Grenzen.** Entfernt den Dateinamen, nicht die Flash-Blöcke.

*Herkunft: eigener Codebefund. Das Prinzip „Mengendifferenz statt Merkliste“ steht in [ACHT] P1/P2 und [LÖSUNG] P1 (`INV-PUB-3`, `INV-PUB-4`).*

### 4.2 Reste gescheiterter Flushs, Merges und Umschreibungen

**Problem und Ursache (Offen).** `write_fused_artifacts` (`lsm/ops/compaction.rs:225`) schreibt Vektor-, Text-, Sichtbarkeits- und Katalogdateien, **bevor** das Manifest sie nennt. Scheitert danach ein Schritt, sind sie unreferenziert. Aufgeräumt wird nur in `FlushCommit::run` nach dem nächsten **erfolgreichen** Flush mit nicht leerer MemTable. `staging/` wird nach einem gescheiterten Merge nur versuchsweise geleert (`remove_best_effort`, `lsm/ops/segment_merge.rs:170`), SSTable-Reste löscht `discard_tmp` (`sstable/builder.rs:504`), dessen Fehler nur protokolliert wird. Alle Scanner sehen nur manifestierte Dateien.

**Folge.** Wie §4.1: `Purged` wird gemeldet, obwohl eine Datei mit den Daten daneben liegt. Voraussetzung ist ein vorheriger E/A- oder Platzfehler ohne Neustart, also seltener.

**Empfehlung.** Derselbe Verzeichnisabgleich aus §4.1, erweitert um vier Regeln: unreferenzierte abgeleitete Dateien, alles in `staging/` (Merge pausiert während der Sperre), `*.tmp` samt altem Namensschema (`is_legacy_temp_name`), nicht referenzierte `*.sst`. Bedingung: `flush_mutex` gehalten und kein laufender SSTable-Bau. Eine laufende Compaction schreibt außerhalb der Sperre, ihre Ausgabedatei darf der Abgleich nicht anfassen. Einfachste Lösung: Ausgabedateien laufender Bauten in einer kleinen Menge im Speicher anmelden (Eintrag beim Anlegen, Austrag bei Veröffentlichung oder Abbruch) und diese ausnehmen. Der Scanner meldet angemeldete Dateien als „nicht gemessen“, `seal` wartet auf ihr Ende.

**Nachweis.** Fehler nach dem Schreiben der abgeleiteten Dateien und vor dem Manifest einspeisen (Muster: `run_purge_flush_crash_case` in `tests/core/wps_erase_segments.rs`), **ohne** Neustart löschen, dann roh scannen. Gegenprobe: gleichzeitige Compaction darf ihre Ausgabe nicht verlieren.

**Formatbruch:** Nein. *Herkunft: eigener Codebefund; [LÖSUNG] P1 `INV-PUB-3`; [REVISION] Tabelle 2.3.1.*

### 4.3 Offene Löschaufträge werden nie wieder aufgenommen

**Problem und Ursache (Offen, hohe Priorität).** Bricht ein Auftrag nach `accept` ab (Absturz, voller Datenträger, E/A-Fehler, abgebrochener Aufruf), bleibt er im Journal offen. `open_jobs()` benutzt nur der Statusbericht (`engine/engine.rs:695`), `fail()` hat keinen produktiven Aufrufer. Eine Wiederaufnahme beim Öffnen gibt es nicht. Vier Folgen:

1. **Stau:** Nach 64 offenen Aufträgen (`DEFAULT_MAX_OPEN_JOBS`, Prüfung in `accept`, `erasure/mod.rs:1048`) lehnt der Kern jede weitere Löschung mit `Busy` ab.
2. **Leistung:** Solange eine Sperre aktiv ist, werden keine Segmente zusammengeführt. Die Kette wächst unbegrenzt.
3. **Wiederholung scheitert:** Die Auftragskennung ist ein Hash aus Mandant, aktueller `CommitSeq` und Schlüsseln (`erasure_id`, `engine/erasure/kernel.rs:73`). Ohne neuen Commit dazwischen ergibt der zweite Versuch dieselbe Kennung. `accept` meldet dann „existiert“, `publish_gate` verlangt aber `Planned` oder `Gating` (`erasure/mod.rs:1156`) und liefert `InvalidTransition`. Mit neuem Commit entsteht ein zweiter Auftrag, der erste bleibt offen.
4. **Neues Dokument unsichtbar:** Die Sperre umfasst auch den Manifestschlüssel. Wird ein Dokument gleichen Namens neu angelegt, während der alte Auftrag noch offen ist, kann `check_version` (`erasure/gate.rs`) das neue Manifest als gelöscht behandeln.

Der vorhandene Test `erase_batch_ist_nach_abbruch_wiederaufnehmbar` (`engine/collection/purge_tests.rs:186`) prüft die Punkte 3 und 4 nicht: Er nutzt eine künstliche Kennung mit `seq 0` und keinen Manifestschlüssel. `tests/core/erasure_crash_phases.rs` zeigt aber, dass der Kern die Wiederaufnahme beherrscht (`resume_to_completion`). Es fehlt der Aufrufer.

**Lösungswege.**

| Weg | Bewertung | Formatbruch |
|---|---|---|
| A: Wiederaufnahme beim Öffnen und danach periodisch in einem Hintergrundarbeiter | schließt alle vier Folgen, nutzt den im Journal gespeicherten Plan | Nein |
| B: Kennung vom Aufrufer, gleiche Kennung mit gleichem Inhalt liefert dasselbe Ergebnis | macht Wiederholungen eindeutig | Nein (Journal kennt Kennung und `plan_hash`) |
| C: Aufträge verwerfen, die nach n Versuchen scheitern | verboten: Die Sperre fiele weg, gelöschte Daten würden wieder sichtbar | – |

**Empfehlung: A, ergänzt um B.** Ablauf:

1. Beim Öffnen: Journal lesen, Sperren setzen (heute schon so), Sichten wiederherstellen, WAL nachspielen.
2. Danach je offenem Auftrag, ältester zuerst: Zustand `Planned`/`Gating` → `publish_gate`; `Gated`/`Purging`/`Verifying` → `purge_store` ab Fortschrittsmarke → Scanner → `seal`; `Sealed` → `complete` und Quelle markieren.
3. Bei Fehler: `fail()` mit Ursache, Wartezeit 100 ms bis 30 s verdoppelnd, höchstens alle 30 s ein Versuch. Nach zehn Fehlversuchen Zustand `Quarantined` und sichtbarer Alarm im Gesundheitsbericht. Die Sperre bleibt.
4. Bei `erase` mit bereits offenem Auftrag für dieselben Schlüssel: denselben Auftrag fortsetzen statt neu anlegen. Dafür `erasure_id` aus Mandant, Schlüsseln und **Retire-Sequenz des Dokuments** bilden, nicht aus der aktuellen Sequenz, und in `purge_job` bei `existing` am vorhandenen Zustand einsteigen.
5. Obergrenze: Wiederaufnahme zählt nicht gegen `max_open_jobs`. Ist die Grenze erreicht, zuerst abarbeiten, dann annehmen.
6. Upsert eines Namens mit offenem Auftrag: warten oder `Busy` melden, bis der Auftrag geschlossen ist. Alternative ist eine versionsgenaue Sperre `version_seq <= up_to`; sie ist im Port bereits beschrieben (`check_version`), muss für nicht gesiegelte Aufträge aber auch so gelten.

**Verhalten bei Störungen.** Absturz in jedem Schritt führt zum selben Einstieg, weil jeder Übergang vor der Wirkung im Journal steht. Voller Datenträger: Auftrag bleibt offen, Reserve wird freigegeben (§4.6). Vergiftetes Journal: keine neuen Aufträge, Sperren bleiben, Bericht zeigt es. Vergifteter Store: Löschabsicht nicht verlieren, sondern dem Aufrufer als Fehler melden; eine eigene Aufnahme auf getrenntem Handle ([SPEC20] §9.5.2) lohnt erst mit externem Löschbuch.

**Nachweis.** (a) Auftrag nach jeder Phase abbrechen, Store neu öffnen, **keinen** Aufruf machen, nur warten: Datei-Scan leer, `open_erasure_jobs == 0`. (b) Abbrechen, ohne Neustart erneut `erase`: Erfolg. (c) 64 Aufträge scheitern lassen, Störung beheben: 65. Löschung gelingt. (d) Abbrechen, gleichnamiges Dokument neu anlegen: neues Dokument sichtbar, altes nicht. Gegenprobe zu (a): Hintergrundarbeiter aus, Test muss rot sein.

*Herkunft: eigener Codebefund; [SPEC20] §9.5, §9.7, §9.8 (`open_tickets`, Kennung plus Digest); [ACTA] §8 (Saga, Wiederaufnahme je Schritt).*

### 4.4 Löschjournal bewahrt den Dokumentschlüssel

**Problem und Ursache (Offen).** `encode_resolved_scope` (`erasure/journal.rs:298`) schreibt die Schlüsselmuster unverschlüsselt, darunter den Manifestschlüssel mit dem `DocKey`. Das geschieht auch im verschlüsselten Store. Verdichtet wird erst ab 1 MiB oder mehr als 64 abgeschlossenen Aufträgen (`erasure/mod.rs:55`, `:1645`). Danach bleibt nur ein HMAC, dessen Schlüssel aber je Prozess neu gewürfelt wird (`OsKeyMaterialSource`, `lsm/recovery.rs:370`); er ist nach einem Neustart für niemanden mehr prüfbar. Außerdem zählt `completed_since_compact` die Zusammenfassungen mit, sodass nach 64 Aufträgen **jeder** Abschluss die Datei neu schreibt.

**Folge.** Der Dateipfad oder die Kundennummer eines gelöschten Dokuments steht im Klartext auf der Platte, ausgerechnet in der Datei, die die Löschung belegt.

**Lösungswege.**

- **A (Empfehlung, kein Formatbruch des Stores, neuer Satztyp im Journal):** Im verschlüsselten Store den Plan mit einem aus dem DEK abgeleiteten Teilschlüssel versiegeln (vorhandene Hülle `sealed_blob`). Im unverschlüsselten Store schützt das nichts, dort zählt B.
- **B (Empfehlung):** Beim Abschluss den Plan sofort entfernen. Dafür jeden Auftragsplan in eine eigene Datei `erasure/plan-<id>.bin` legen, im Journal nur Kennung und BLAKE3-Digest. Reihenfolge: Plan schreiben, `fsync`, `sync_dir`, Annahmesatz ins Journal; bei `complete` erst den Abschlusssatz sichern, dann Plan löschen, `sync_dir`. Ein Absturz dazwischen hinterlässt eine Plandatei zu einem abgeschlossenen Auftrag; das Öffnen löscht sie.
- **C:** Nach jedem Abschluss verdichten. Einfach, kostet je Auftrag ein `write_atomic`. Bei gebündelten Löschungen vertretbar und als Sofortmaßnahme in einer Zeile möglich. Bei sehr vielen Einzelaufträgen quadratisch, wenn Zusammenfassungen nie entfallen.

Für die Zusammenfassungen genügen Kennung, Zeit, Anzahl und Zeugen-Digest. Der HMAC über den Schlüssel sollte entfallen oder einen dauerhaften, im Schlüsselmedium liegenden Schlüssel bekommen. Ein gehashter Schlüssel bleibt ein Pseudonym, solange jemand den Klartext raten kann ([EDPB-Leitlinien 01/2025 zur Pseudonymisierung], Link fehlt in der Quelle).

**Nachweis.** Nach `Purged` das ganze Verzeichnis roh nach dem `DocKey` durchsuchen, in beiden Betriebsarten; Absturz zwischen Abschlusssatz und Plan-`unlink`. *Herkunft: eigener Codebefund, teilweise bekannt (`contextra-store/BACKLOG.md`, `B-500`); [NEU] §7 „Löschen“; [SPEC20] §9.7 (Löschbuch ohne Klartextkennungen).*

### 4.5 Dokumentschlüssel überlebt im Katalog

**Problem (Offen, bekannt als `B-500`/`B-535`).** `mark_purged` behält `DocKey` und Version, damit eine alte Versionsnummer nach Löschen und Neuanlage nicht wieder passt (ABA-Schutz). Beides landet in jedem `actor_state-*.bin`. Zusätzlich lebt der Zustand `Purged` bis zum nächsten Snapshot nur im RAM; ein Absturz davor zeigt die Quelle wieder als `Retired` (harmlos, Wiederholung ist gefahrlos).

**Lösungswege.**

| Weg | Wirkung | Formatbruch |
|---|---|---|
| **A: Version global statt je Dokument.** Neue Dokumente starten mit der `CommitSeq` ihrer letzten Änderung statt mit einem Zähler. Eine alte Version kann dann nie wieder passen, der Eintrag darf ganz verschwinden | vollständig, keine Reste | Nein in der Datei, aber Bedeutung der Versionsnummer an API und CLI ändert sich |
| B: Schlüssel durch HMAC ersetzen | bleibt Pseudonym, Katalog wächst weiter | ja (`ACT7`) |
| C: Höchstwert je Collection merken und beim Neuanlegen dort weiterzählen | eine Zahl statt aller Schlüssel | Nein (freies Feld prüfen), Versionen springen |

**Empfehlung: A**, für die Übergangszeit C. Beide brauchen kein neues Dateiformat. `SPEC` nennt die mutierende `CommitSeq` bereits als Ziel für `KeyVersion` (Historie zu `D-210`).

**Ablauf.** `mark_purged` entfernt den Eintrag aus der Karte; der nächste Flush oder ein Katalog-Snapshot am Ende des Löschlaufs macht es dauerhaft. Damit `Purged` erst danach gemeldet wird, gehört der Katalog-Snapshot in Schritt 3 von §4.1 (dort wird `actor_state` ohnehin geschrieben), also **vor** dem Siegel: Eintrag beim WAL-Schnitt schon auslassen, wenn das Dokument zum laufenden Auftrag gehört. Zusätzlich eine sechste Pflichtschicht „Katalog“ in `default_expected_layers` (`erasure/mod.rs:1008`).

**Nachweis.** Test `version_never_reused_after_delete` (`crates/contextra-engine/tests/erase.rs:250`) muss grün bleiben. Neu: roher Scan nach dem `DocKey` nach `Purged`, mit und ohne Neustart. Gegenprobe: alter Zustand wird vom Scan gefunden. *Herkunft: [LÖSUNG] P2 h; [AUDIT] B-4; eigener Befund zur RAM-Lücke.*

### 4.6 Löschen bei vollem Datenträger

**Problem und Ursache (Offen, hohe Priorität).** Die Datei `RESERVE` soll Löschungen auch bei 100 % Füllstand ermöglichen (`INV-ENOSPC-1`). Freigegeben wird sie nur, wenn das WAL (`ensure_wal_space`, `lsm/actor.rs`) oder ein Flush bzw. Merge auf Platzmangel läuft (`set_read_only_degraded`). Der Löschpfad selbst prüft vorab den freien Platz und bricht mit `InsufficientSpace` ab (`erase_compact_tick`, `erasure/purge_lsm.rs:243`; `erase_segments_inner`, `erasure/purge_segments.rs:290`), **ohne die Reserve freizugeben**. In `erasure/` gibt es keinen Aufruf dafür. Passt der Tombstone noch in den vorgenullten Teil des WAL, bleibt die Reserve liegen und die Löschung scheitert.

Zusätzlich verlangt die SSTable-Prüfung die Summe **aller** betroffenen Dateien, obwohl sie einzeln ersetzt und freigegeben werden. Und SSTables haben keine Größengrenze: Eine Datei über 264 MiB passt in keine Reserve. In der Bibliothek ist die Reserve standardmäßig aus (`erase_reserve_bytes: 0`, `lsm/config.rs:129`), CLI und MCP schalten sie ein.

**Empfehlung (kein Formatbruch).**

1. Bei `InsufficientSpace` im Löschlauf: `ReadOnlyDegraded` setzen und Reserve freigeben (`unlink(RESERVE)`, `sync_dir`), dann einmal wiederholen.
2. Vorabprüfung je Datei: größte Einzeldatei plus Journalreserve, so wie `erase_segments_inner` es schon macht.
3. Größengrenze für SSTables einführen: Compaction teilt die Ausgabe an Schlüsselgrenzen ab 64 MiB. Das Manifest kennt bereits mehrere Dateien.
4. Danach Reserve neu anlegen (vorhanden: `lsm/flush.rs:96`), erst dann wieder schreiben.
5. Reihenfolge im Notfall: zuerst Dateien, die vollständig tot sind (nur `unlink`, kein Platzbedarf), dann die kleinste.

Reservegröße nach `SPEC`: `⌈1,33 · B_min⌉` mit `B_min = ⌈1,15 · (2 · MAX_FILE + LOG_SEGMENT + 2 · C_max)⌉`, das ergibt 20 MiB (Micro), 72 MiB (Edge), 264 MiB (Standard). **Umgesetzt** in `erase_reserve_min_bytes` (`segments.rs:19`). Die frühere Bemessung 16/64/192 MiB lag bei Standard rund 1,2 MiB unter dem Bedarf ([AUDIT] B-8). Auf btrfs, ZFS oder mit Kompression belegt eine Nulldatei nichts, darum dort ablehnen (`reject_cow_fs`, Vorgabe `false`).

**Fehlerklassen.** `ENOSPC` und `EDQUOT`: wie oben. `EROFS` (ext4 nach Journalfehler): Auch Löschen ist unmöglich, typisiert melden, nicht wiederholen. `EIO`: Datei vergiftet, keine Eingabedatei löschen. `EBUSY` beim `unlink`: Wartezeit 100 ms bis 30 s ([REVISION] Dossier 9).

**Nachweis.** Loopback-ext4 mit 256 MiB, füllen bis `ENOSPC`, `erase(…, Purged)` gelingt, danach Schreiben wieder möglich (`B-50c`, **Offen**). Zwei Fälle getrennt: WAL noch mit vorgenulltem Platz, WAL voll. Gegenprobe ohne Reserve: typisierter Fehler, Auftrag offen, Dokument bleibt unsichtbar. *Herkunft: eigener Codebefund; [AUDIT] B-8; [ACHT] P2.*

### 4.7 Beschädigter Datensatz blockiert Löschungen

**Problem und Ursache (Offen, mittel).** `scan_generation` (`engine/collection/purge.rs:640`) bricht beim ersten nicht dekodierbaren Datensatz ab. Da `erase_batch_impl` alle älteren Generationen durchsucht, blockiert **ein** defekter Satz eines **fremden** Dokuments jede Löschung in der Collection. Ist der Satz des Zieldokuments selbst defekt, liefert `current_records` einen Fehler; das Dokument ist ausgeblendet, aber nicht entfernbar.

**Empfehlung.** Für das Löschen wird der Inhalt nicht gebraucht, nur der Schlüssel. Deshalb: (1) Slots und Generation aus dem Schlüssel lesen, `ChunkRecord::decode` nur für die Suchmarken; ein Dekodierfehler dort zählt als „Marke fehlt“ und erscheint im Bericht. (2) In älteren Generationen entscheidet der `DocKey` im Satz über die Zugehörigkeit. Ist er unlesbar, Satz überspringen, zählen und im Bericht als `unbekannt` ausweisen; `Purged` bleibt für bekannte Slots zulässig, der Nachweis trägt die Ausnahme. (3) Ist ein **SSTable-Block** defekt (Prüfsumme), kann die Datei nicht umgeschrieben werden: Auftrag bleibt offen, Fehler mit Datei und Offset, nie „sauber“ melden ([REVISION] Dossier 10). Ausweg für den Betreiber: Datei gezielt verwerfen, mit Liste der betroffenen Schlüsselbereiche aus dem Index.

**Nachweis.** Defekten Satz in alter Generation ablegen, fremdes Dokument löschen: gelingt. Zieldokument mit defektem Satz: physisch entfernt, Bericht nennt die Ausnahme. Defekter Block: kein `Purged`.

### 4.8 Latente Falle: HNSW-Snapshot

`write_fused_artifacts` würde `hnsw_bytes` ohne Verschlüsselung schreiben (`lsm/ops/compaction.rs`, um Zeile 303). Heute liefert die Engine dort immer `None` (`engine/apply/views.rs`, `freeze`), es entsteht keine Datei. Vor jeder Einführung eines gespeicherten Graphen (`B-545`-Umfeld): versiegeln wie `actor_state`, als eigene Löschschicht aufnehmen, Test mit Kanarienvektor. Auch quantisierte Vektoren sind Personenbezug: [„Ghost Vectors“, arXiv 2606.18497](https://arxiv.org/pdf/2606.18497) berichtet laut [ACHT] P4 noch 78–93 % Rekonstruktion aus SQ8/PQ. **Offen (latent).**

### 4.9 Klartext im Arbeitsspeicher

Nach dem Löschen bleiben Reste in freigegebenen Heap-Seiten, im Seitencache des Kernels und im Swap. `unlink` und `fadvise(DONTNEED)` geben Seiten frei, nullen sie aber nicht ([LWN 977486](https://lwn.net/Articles/977486/)). Auf dem Entwicklungsgerät sind rund 750 MiB Swap üblich.

Empfehlung nach Aufwand: (1) Betreiberhinweis: verschlüsselter Swap, Core-Dumps aus. (2) `PR_SET_DUMPABLE=0` im Produktbinary. (3) Cache-Blöcke beim Verdrängen durch einen Löschauftrag nullen. Vollständiges Nullen jeder Allokation lohnt nicht. Schlüssel liegen bereits in `Zeroizing`. **Ungeprüft**, ob das Binary Dumps unterbindet. *Herkunft: [WURZEL] P13; [SPEC20] §9.9.*

### 4.10 Nachweis im verschlüsselten Store

**Problem (Offen, `B-301`, `B-518`).** Die Fassade sucht nach einer Löschung die letzten bis zu 64 Byte jedes Textabschnitts im Datenverzeichnis (`ErasureMarks::scan_dir`). Bei vorhandener `keys.hdr` meldet sie ehrlich `DiskCheck::NotPossible(Encrypted)` (`crates/contextra/src/erase.rs`, `verify`). Vektoren, Terme und Dokumentschlüssel sucht sie auch unverschlüsselt nicht; Texte unter 8 Byte sind nicht prüfbar (`TextTooShort`).

**Lösung in zwei Stufen (Entschieden, `D-203`):**

- **Stufe 1, strukturell:** alle Dateien entschlüsselt durchgehen und nach Schlüssel und Slot suchen. Die fünf Scanner tun das bereits im Löschlauf. Es fehlt ein eigenständiger Aufruf für einen später gestellten Nachweis und die Ausdehnung auf **alle** Dateien des Verzeichnisses. Regel: Jede Datei ist entweder manifestiert und geprüft, bekannt inhaltsfrei oder ein Befund. Unbekannte Dateien sind nie „sauber“.
- **Stufe 2, roh:** Byte-Scan nach Klartextmarken. Im verschlüsselten Store ist er nur ein Leckwächter und sollte so heißen (Vorschlag [ACHT] P2: `PlaintextLeakCheckOnly`).

Marken erweitern: Anfang, Mitte und Ende des Textes, `DocKey`, die ersten 32 Byte des f32-Vektors. Jeder Scan braucht eine Positivkontrolle: Ein lebendes Nachbardokument muss gefunden werden. Kann eine Schicht nicht gemessen werden, heißt das Ergebnis „nicht gemessen“, nie „0 Reste“ (**Umgesetzt** in `seal` über `ScanTechnique::NotMeasured`).

Der signierte `DeletionProof` v4 (Ed25519) kommt erst nach `Purged` (`INV-DELETE-1`) und ist **Entschieden**, nicht gebaut. Transparenzlog nach RFC 9162 und Sparse-Merkle-Baum ([ACHT] P2, [LÖSUNG] P2) belegen nur den Zustand der eigenen Kette, nicht die Abwesenheit fremder Kopien; für eine lokale Bibliothek ohne Prüfinstanz zurückstellen.

## 5. Kosten vieler Löschungen

### 5.1 Ursache

Ein Auftrag schreibt jede betroffene SSTable vollständig neu, erzwingt einen Flush, schreibt jedes betroffene Segment (bis 64 MiB, `DEFAULT_MAX_REWRITE_FILE_BYTES`, `segments.rs:8`) neu und liest danach für die Scanner den gesamten Bestand. Die Kosten hängen von der Größe der Dateien ab, nicht vom Dokument. Gemessen laut [WURZEL] P08: rund 19,4 MB Vektorsegment je Einzellöschung, 100 Löschungen etwa 2 GB. Der Löschlauf ist ungedrosselt und nicht abbrechbar (`Unthrottled`, `NeverCancel` in `engine/erasure/kernel.rs`).

Kleiner Nebenbefund: Je umgeschriebener SSTable protokolliert der Lauf eine Datei `*.erase.tmp`, die nie entsteht, weil der Builder einen anderen Namen benutzt (`erasure/purge_lsm.rs:298`). Das kostet einen unnötigen `fsync` je Datei.

### 5.2 Lösungswege

| Weg | Wirkung | Kosten und Nachteil | Formatbruch | Stand |
|---|---|---|---|---|
| **Bündeln (`erase_batch`)** | je Datei eine Umschreibung für alle Ziele | Aufrufer muss sammeln | Nein | **Umgesetzt**: bis 1024 Dokumente (`MAX_ERASE_BATCH_DOCS`), 4096 Muster je Auftrag, darüber teilt `split_patterns`; Test `erase_1100_keys_rewrites_each_affected_segment_once` |
| **Zeitfenster im Kern** | Einzelaufrufe werden zusammengelegt | Löschung meldet später `Purged` | Nein | **Offen**. Konstante `DEFAULT_ERASE_REWRITE_WINDOW_SECS = 5` (`segments.rs:32`) vorhanden, ohne Verwendung im Löschlauf |
| **Kleinere Segmente (1–8 MiB)** | Kosten sinken linear | mehr Dateien, mehr Deskriptoren, längere Ketten; Merge-Regel muss Stufen kennen | Nein, nur Konstante und Merge-Planung | **Offen** |
| **Dateien mit nur toten Daten sofort löschen** | kein Neuschreiben | nur bei zeitlich gruppierten Daten häufig | Nein | teilweise: leere Ausgabe entfernt die Datei; Vorabprüfung ohne Lesen fehlt |
| **Tombstone-Compaction mit Frist (Lethe/FADE)** | `delete` wird garantiert innerhalb der Frist physisch | +4–25 % Schreibverstärkung laut [Lethe](https://arxiv.org/abs/2006.04777) | Zeitstempel je Datei nötig, siehe unten | **Entschieden** (`B-535`), nicht gebaut |
| **Schlüssel je Betroffenem** | sofort unlesbar, Umschreiben kann warten | Schlüsselverwaltung, Suchindizes bleiben offen | ja, für Datensatzverschlüsselung | [Schlüsselkapitel](schluessel-und-verschluesselung.md) §4 |
| Löcher stanzen (`PUNCH_HOLE`) | ändert nur Metadaten | wirkt nur auf ganze 4-KiB-Blöcke, Prüfsummen und AEAD brechen | ja | **Verworfen** |
| Überschreiben vor `unlink` | keine auf Flash | Verschleiß | Nein | **Verworfen**, Abschnitt 7 |
| Bereichslöschung (`DeleteRange`) | billig für zusammenhängende Schlüssel | Dokumente liegen verstreut | Nein | nur für ganze Collections sinnvoll |

### 5.3 Empfehlung

**Stufe 1, ohne Formatbruch, sofort:**

1. Lücken §4.1 bis §4.3 schließen, sonst beschleunigt man eine unvollständige Löschung.
2. Sammelwarteschlange im Kern: Einzelaufträge sperren sofort (Schritte 1–4 des Ablaufs, ein `fsync` je Gruppe), das Umschreiben läuft gebündelt. Auslöser, was zuerst eintritt: 5 s seit dem ersten Auftrag, 1024 Dokumente, 70 % der Frist verstrichen oder ausdrückliches `flush`. Je Datei höchstens eine Umschreibung je Fenster ([SPEC20] K-36 nennt zusätzlich ≥ 16 Ziele je Datei als Auslöser). `erase(…, Purged)` wartet auf den gemeinsamen Abschluss.
3. Huckepack: Jede ohnehin laufende Compaction oder Zusammenführung lässt gesperrte Schlüssel weg. Bei SSTables schon so (`EraseFilter`). Segment-Merges pausieren dagegen; stattdessen könnten sie die gesperrten Slots auslassen.
4. Ein Scannerlauf je Bündel statt je Auftrag. Für unveränderte Dateien reicht der beim letzten Lauf ermittelte Schlüsselbereich; vollständig lesen nur Dateien, deren Bereich oder Bloom das Ziel zulässt. **Vorsicht:** Bloom-Filter dürfen eine Datei nur ausschließen, wenn sie selbst geprüft sind; der Positivtest bleibt Pflicht.
5. Drosselung: Das `IoBudget` ist im Port vorgesehen, die Engine übergibt eine unbegrenzte Fassung. Interaktive Löschungen ungedrosselt, Fristlöschungen mit Budget.

**Stufe 2, ohne Formatbruch, nach Messung:** Zielgröße der Segmente auf 4 oder 8 MiB senken und mit 1, 8 und 64 MiB vergleichen. Der Merge-Faktor ist 4 (`SEGMENT_MERGE_FACTOR`), kleinere Ziele ergeben bei 100.000 Vektoren zu 384 Dimensionen (rund 190 MB f32 plus SQ8) etwa 24 bis 48 Vektordateien statt 3. Messgrößen: geschriebene Bytes je Löschung über `/sys/block/*/stat`, Öffnungszeit, Such-p99, offene Deskriptoren.

**Stufe 3, Formatänderung, nur bei Bedarf:** Datensätze je Betroffenem verschlüsseln und `subject_bloom` je SSTable.

Zielwerte aus [WURZEL] P08: 100 Löschungen bei 30.000 Dokumenten in höchstens 5 s, gebündelt unter 0,8 s, null Byte-Treffer. Vergleich aus derselben Quelle: Pebble brauchte für reine Löschkompaktierung 79 s statt 484 s ([Pebble #720](https://github.com/cockroachdb/pebble/issues/720)). **Ungeprüft** auf der Referenzmaschine; `scale-100k` misst die Phase, der Lauf bei 100.000 steht aus (`B-712`).

### 5.4 Fristen für `delete` ohne `erase`

**Problem (Offen).** `delete` blendet aus, die Bytes bleiben. Entfernt werden sie zufällig durch Compaction oder durch einen ausdrücklichen Aufruf von `purge` (`purge_retired`, `engine/collection/purge.rs:494`). Ein automatischer Auslöser existiert nicht, obwohl `INV-DELETE-5` eine Frist verlangt (24 h in `Regulated`, sonst 7 Tage, `D-203`). Das gilt ebenso für überschriebene Fassungen.

**Lösung ohne Formatbruch.** Zu jedem Ausblenden steht im `time_index` bereits die Zeit zur `CommitSeq`, und Tombstones tragen ihre Sequenz. Daraus lässt sich das Alter ableiten, ohne ein Feld in der SSTable:

1. Hintergrundarbeiter prüft stündlich und beim Öffnen: ältester nicht entfernter Retire je Collection.
2. Bei 70 % der Frist `purge_retired` als gedrosselter, gebündelter Auftrag.
3. Bei 100 % ungedrosselt, Kennzahl und Warnung im Gesundheitsbericht.
4. Zeitquelle: Wanduhr **und** monotone Zeit führen. Uhr springt vor: nicht vorzeitig löschen, was einer Mindestaufbewahrung unterliegt; Uhr springt zurück: akkumulierte Laufzeit zählt weiter. Grenzwert für die Abweichung 1 h (`INV-CLOCK-1`).
5. `LegalHold` nimmt aus (heute nicht gebaut, `B-47e`).

Damit entsteht die Zusage von FADE (alle Löschungen innerhalb `D_th`) ohne die feinere Dateiauswahl von FADE. Letztere spart Schreibarbeit, braucht aber Alter und Anzahl der Tombstones je Datei. Das passt als optionaler Manifesteintrag ohne neue SSTable-Version, solange ältere Programme den Eintrag nicht lesen müssen; sonst über ein Pflichtmerkmal (`incompat_flags`).

**Tombstones selbst entfernen.** Ein Tombstone darf erst fallen, wenn (a) keine tiefere Datei den Schlüssel enthalten kann, (b) kein älterer Snapshot ihn braucht, (c) kein offener Löschauftrag den Schlüssel nennt. Sonst erscheinen gelöschte Werte wieder. Heute fallen sie nur bei vollständiger Compaction (`should_gc_tombstone`, `compaction/engine.rs:1081`), das ist sicher, aber selten. [RocksDB `CompactOnDeletionCollector`](https://github.com/facebook/rocksdb/blob/main/include/rocksdb/utilities/table_properties_collectors.h) wählt Dateien nach Tombstone-Dichte; ein Auslöser bei 20 % Dichte ist in `B-535` vorgesehen.

**Nachweis.** Simulierte Uhr: `delete`, Frist überschreiten, ohne weiteren Aufruf roher Scan leer. Gegenprobe: Uhr eine Stunde vor Ablauf, Daten noch da. Neustart in der Mitte der Frist verlängert sie nicht.

## 6. Sicherungen und Kopien

**Entschieden (`D-193`):** 1.0 hat keine Sicherungsfunktion. Eine Sicherung ist eine Kopie des Verzeichnisses nach `close()`. Hardlink-Klone behalten den Inhalt gelöschter Dateien; `verify_erased` meldet Dateien mit mehr als einem Link (**Umgesetzt**, `hardlinked_files`).

Bevor Sicherungen freigegeben werden, muss die Wiederherstellung spätere Löschungen kennen:

1. Löschliste **außerhalb** des Datenverzeichnisses: je Löschung zufällige Kennung, Zeit, `CommitSeq`, HMAC des Dokumentschlüssels (Schlüssel im Schlüsselmedium, nicht in der Sicherung).
2. Jede Sicherung trägt Store-Kennung und höchste `CommitSeq`.
3. Wiederherstellen in ein Verzeichnis mit Marke `RESTORING`. Solange sie liegt, verweigert das Öffnen Lesen und Suche.
4. Alle Löschungen mit größerer `CommitSeq` physisch anwenden, `verify-erased`, dann Marke entfernen, `sync_dir`.
5. Fehlt die Löschliste oder ist sie älter als die Sicherung: nicht öffnen.
6. Löschliste mindestens so lange halten wie die älteste Sicherung (Horizont `T_BACKUP`).

Absturz in 3–4 lässt die Marke stehen, der Vorgang beginnt neu. Test: Sicherung ziehen, löschen, wiederherstellen, Dokument darf nie sichtbar sein, auch nicht nach Absturz in Schritt 4. Der EDPB-Durchsetzungsbericht 2025 nennt fehlende Löschprozesse für Sicherungen als häufigen Mangel (laut [ACHT] P2; Link führt nur auf eine [Zusammenfassung eines Anbieters](https://jetico.com/blog/what-the-edpbs-right-to-erasure-report-reveals-about-where-organizations-still-struggle/)). *Herkunft: [ACTA] §14.4–14.5; [AUDIT] B-5; [SPEC20] §10.4.*

## 7. Was keine Lösung hier leistet

- **SSD und eMMC.** Der Controller schreibt um, alte Blöcke bleiben bis zur internen Bereinigung. [Wei u. a., FAST ’11](https://www.usenix.org/event/fast11/tech/full_papers/Wei.pdf): Verfahren zum Löschen einzelner Dateien ließen 4–91 % der Daten zurück, 100-faches Überschreiben laut [ACHT] P2 noch 79–87 %. Deshalb wird vor `unlink` nicht überschrieben. Abhilfe: Schlüsselvernichtung mit Hardware-Anker oder Sanitize des ganzen Geräts.
- **Dateisystem-Journal und Schnappschüsse.** ext4 mit `data=ordered` schreibt keine Nutzdaten ins Journal, wohl aber `data=journal`; btrfs, ZFS und LVM-Snapshots behalten alte Blöcke.
- **Kopien außerhalb des Verzeichnisses:** Sicherungen, Synchronisationsdienste, Protokolle des Aufrufers, Prompt-Verläufe beim Sprachmodell.
- **Hardware-Zugriff im laufenden Betrieb** (Cold Boot, DMA).

Zulässige Produktaussage, gekürzt nach [LÖSUNG] P2 und passend zu `D-101`: *„Contextra entfernt Inhalte und Indexeinträge aus allen aktiven Dateien im Datenverzeichnis und prüft das. Reste in Flash-Reserveblöcken, Dateisystem-Schnappschüssen und Sicherungen sind nicht erfasst.“* Sie gilt erst uneingeschränkt, wenn §4.1, §4.2, §4.4 und §4.5 geschlossen sind.

## 8. Reihenfolge

| Rang | Schritt | Formatbruch | Abhängig von |
|---|---|---|---|
| 1 | Verzeichnisabgleich im Löschlauf, WAL-Scanner über alle Segmente (§4.1, §4.2) | Nein | – |
| 2 | Wiederaufnahme offener Aufträge, stabile Kennung (§4.3) | Nein | – |
| 3 | Reserve im Löschlauf freigeben, Prüfung je Datei (§4.6) | Nein | – |
| 4 | Plan nach Abschluss entfernen (§4.4), Version über `CommitSeq` (§4.5) | Nein | 2 |
| 5 | Löschen trotz defekter Sätze (§4.7) | Nein | – |
| 6 | Sammelwarteschlange, ein Scannerlauf je Bündel (§5.3) | Nein | 1, 2 |
| 7 | Fristlöschung für `delete` (§5.4) | Nein | 2, 6 |
| 8 | Eigenständiger strukturierter Nachweis (§4.10) | Nein | 1 |
| 9 | Kleinere Segmente nach Messung, SSTable-Größengrenze | Nein | 6 |
| 10 | Schlüssel je Betroffenem | neue Datei `subjects.kdb`; Datensatzverschlüsselung ja | 4 |

## 9. Widerlegt oder überholt

- *„Nach 13 Löschungen bricht der Store ab“* ([ACHT] P2, Dossier): **Behoben** in `1bc76992e`, `erase_replacement_name` begrenzt den Namen.
- *„`scanner/purge.rs` löscht mandantenübergreifend“, „Purge schreibt Klartext-SSTables“* ([R10] P0-1 bis P0-4): betrifft Code, den es nicht mehr gibt.
- *„`erase_segments_cost` läuft ohne `flush_mutex`“* ([TIEFEN] P9): **Behoben** laut Statuszeile derselben Quelle (`3c768ac10`).
- *„Ältere Generationen werden nicht mitgelöscht“* (`D-197`-Kontext): **Umgesetzt**, `older_generations`.
- *„Die Quarantänefrist beginnt nach jedem Neustart neu“* ([REVISION] F-02): wird gerade behoben, Zeitdatei `quarantine.seen` im Arbeitsbaum. Preis: Springt die Wanduhr vor, wird die Analysekopie früher gelöscht.
