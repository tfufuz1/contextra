# Neuentwurf Speicherkern für Physical AI und Agenten

## 1 Kurzfazit

Empfohlen wird ein Wertlog mit einem LSM-Index, der nur Zeiger hält (K2). Im gewichteten Vergleich erreicht er 3,87 von 5 Punkten. Das Fremdsystem fjall kommt auf 3,05, der Ist-Stand auf 2,32.

- Jeder Wert wird einmal geschrieben. Der Index hält Zeiger, Verdichtung schreibt nur Indexeinträge. Die Rechnung ergibt eine Schreibverstärkung von 1,6 bis 1,7 (ADR-01, Abschnitt 10).
- Retention ist der Abwurf ganzer Segmente, Löschen läuft über Schlüssel und Neuschreiben. Tombstones mit unbegrenzter Löschzeit entfallen (ADR-05).
- Ein Schreiber, eine Prüfkette, ein Veröffentlichungspfad. Damit sind die Befunde F20, F23 und F30 an der Wurzel adressiert (ADR-02, ADR-03, ADR-07).
- Abgeleitete Zustände sind Cache über dem Log. Ein fehlerhafter Index verhindert den Start nicht (ADR-07).
- Feste Speicherkonten und Profile als Typ. Jeder Zustand hat eine Obergrenze, die Summe bleibt unter 88 % des Budgets (ADR-06).

Von 31 Befunden sind 18 bestätigt und 9 teilweise; zehn neue kommen hinzu (Abschnitt 2). Die drei schwersten sind das vollständige Kopieren der Vektoren beim Öffnen (N01), das verweigerte Öffnen bei fehlenden abgeleiteten Dateien (N05) und ein Löschen, das vor dem nächsten Snapshot nicht dauerhaft wirkt (F23). Der Entwurf beseitigt alle drei an der Wurzel.

Die größte Unsicherheit liegt am Gerät. Fsync und Sektorverhalten sind nicht gemessen. Die Wahl kippt zu fjall erst, wenn Einfachheit mehr als 38 % des Gewichts trägt (Abschnitt 3). E1 und E2 prüfen die Annahmen auf R0 und R2 (Abschnitt 15). Das Rot-Team fand fünf Fehler im eigenen Entwurf (C1 bis C5), sie stehen im Rot-Team-Abschnitt.

## Vorbemerkung: Methodik und Quellenlage

Die Analyse ist statisch. Nichts wurde kompiliert oder ausgeführt. Aussagen über Laufzeit und Latenz sind Hypothesen, bis Abschnitt 12 sie misst.

Jede Aussage trägt eine der vier Kennzeichnungen:

| Kennzeichnung | Bedeutung |
| --- | --- |
| Beleg | wörtlich im Code- oder Dokumentauszug, mit Datei und Zeile |
| Quelle | Primär- oder Herstellerquelle aus der Web-Recherche, im Verzeichnis (Abschnitt 16) |
| Ableitung | Rechnung oder Schluss aus Belegen, Rechenweg angegeben |
| Hypothese | plausibel, ungemessen, mit Prüfverfahren |

Nicht im Kontext: Messungen auf Zielhardware, das Laufzeitverhalten, der Körper von `manifest/state.rs` (nur Signaturen) und die Git-Historie außer den Ankern aus Datei 02. Wo ein Befund darauf beruht, steht es dort.

Stand der Web-Quellen: 2026-12-17.

## 2 Befundprüfung F01–F31 und neue Befunde

Von 31 Befunden sind 18 bestätigt, 9 teilweise, 2 Hypothesen, 1 offen und 1 widersprüchlich. Zehn neue Befunde (N01–N10) kommen hinzu. F16 sinkt auf S2, F30 steigt auf S2.

Schweregrade wie im Befundregister: S1 Datenverlust oder Sicherheit, S2 Verfügbarkeit, Latenz, Budget, S3 Wartbarkeit.

| ID | Schwere | Urteil | Begründung (Beleg oder Ableitung) | Lösung im Neuentwurf |
| --- | --- | --- | --- | --- |
| F01 | S2 | bestätigt | `actor.rs:1990` kodiert den ganzen Zeitindex je Flush; 100 Commits/s ergeben etwa 138 MB je Tag (Ableitung) | Zeitindex als versiegelte Blöcke je Segment, kein Vollschrieb |
| F02 | S2 | bestätigt | `actor.rs:1577` serialisiert den gesamten Katalog je Flush | Katalog als Logsätze, Checkpoint nach Bytes |
| F03 | S2 | bestätigt | Eine FIFO; der Schreiber wartet je Batch auf den Write (`actor.rs:1765`) | Vier Eingangsklassen; P0 wartet nie auf Hintergrundarbeit (Abschn. 8) |
| F04 | S2 | teilweise | Poll 5 ms belegt (`actor.rs:46`); die Frist von 2 s liegt außerhalb des Auszugs | Admission über Kreditzähler statt Schleife |
| F05 | S2 | bestätigt | `encode_frame` läuft im Aktor-Task (`actor.rs:1731`) | Kodierung beim Produzenten, Aktor schreibt Bytes |
| F06 | S2 | bestätigt | `get_at` führt synchrones `pread` im async-Kontext aus (`reader.rs:979–1018`) | I/O nur auf dem Blockierpool, Lesen mit Frist |
| F07 | S2 | teilweise | Lineare Schleife (`read.rs:113`) und Kopie (`read.rs:133`) belegt; das Klonen des `Vec<Arc>` kostet wenig | Segment-Index mit Zeitfenster-Pruning, Werte als `Bytes`-Verweis |
| F08 | S2 | bestätigt | Lesesignaturen ohne Frist oder Abbruch (`read.rs:55`, `scan.rs`) | Frist ist Pflichtparameter jeder Leseoperation (Abschn. 9) |
| F09 | S2 | teilweise | `advise_random` und `advise_sequential_read` (madvise) existieren; `posix_fadvise` und `O_DIRECT` fehlen | `O_DIRECT` für Segmente, `FADV_DONTNEED` nach dem Versiegeln |
| F10 | S2 | teilweise | `MemTable::iter()` materialisiert eine Vec; `key_map` kopiert Metadaten. Die Nutzlast wird per `Bytes`-Refcount geteilt, verdoppelt ist nur die Metadaten-Ebene | Flush als Strom über das Segment |
| F11 | S1 | bestätigt | Defaults `erase_reserve_bytes: 0`, `reject_cow_fs: false` (`config.rs:116–118`) | Profil ist Pflichtparameter im Typ, kein Default |
| F12 | S1 | teilweise | `DEFAULT_MAX_REWRITE_FILE_BYTES` (64 MiB, `segments.rs:8`) existiert; beim Schreiben nicht durchgesetzt | Grenze im Schreibpfad, Test mit kleiner Grenze |
| F13 | S2 | bestätigt | `MAX_VALUE_SIZE` = 15 MiB (`limits.rs:15`) statt Profilgrenzen 256 KiB, 1 und 4 MiB | Profilgrenze; große Werte als Blob-Verweis |
| F14 | S2 | bestätigt | Ledger erfasst nur Schreib-, Cache-, Posting- und Vektoranteil (`budget.rs:16–27`); Compaction-Peak 256 MiB (`config.rs:92`) | Ein Speicherkonto mit festen Pools für alle Zustände |
| F15 | S2 | Hypothese | Schreibverstärkung nicht gemessen; korrekt als Hypothese markiert | WA-Zähler je Datenstrom (Abschn. 12) |
| F16 | S2 | teilweise | Sequenz steckt im Payload (`limits.rs:27`); Segment-ID, Offset und Epoche fehlen in der CRC (`mfw5.rs:511`) | Prüfkette über Frames; Epoche und Offset in der Prüfsumme |
| F17 | S2 | bestätigt | Folgeframe-Suche bei AEAD nur über Sync und Endmarke (`mfw5.rs:841`) | Verifikation ohne Heuristik, Folgeprüfung über die Kette |
| F18 | S1 | bestätigt | Code-Default `Quarantine` (`config.rs:114`); SPEC §5.2 nennt `Fail` als Standard | Mehrdeutiges Ende verweigert den Start; Reparatur nur explizit |
| F19 | S2 | Hypothese | `recover_from_poison` und `prepare_shutdown` fehlen per Textsuche; im Auszug nicht enthalten | Nach Poison nur Cold-Reload (Abschn. 7) |
| F20 | S1 | offen (Projekt) | B-511, P0, nicht reproduziert; zwei Ursachenwege geschlossen | Datei ohne Manifest-Verweis wird nie veröffentlicht (Abschn. 7) |
| F21 | S1 | bestätigt | Fehlgerät-Fälle nicht getestet (D-183, Grenzen) | Fehlermodell mit Fault-Matrix; Hardware-Test als Abnahme (Abschn. 12) |
| F22 | S1 | bestätigt | Zeit wird mit `max(now, last)` geklemmt (`actor.rs:1025–1027`); ein Sprung nach vorn friert die Zeitachse ein | Ordnung nur über Seq; Zeit als Attribut mit Qualitätsstufe |
| F23 | S1 | bestätigt | `Purged` wird erst mit dem nächsten Snapshot dauerhaft (Projekt-Backlog) | Löschen ist ein Logsatz, wirksam mit dem Commit |
| F24 | S1 | teilweise | D-197 entschieden (ältere Generationen scannen), Umsetzung offen (B-24) | Keine Generationen; Neuschreiben von Segmenten ersetzt sie |
| F25 | S1 | widersprüchlich | Handoff H-6 (2026-12-01) nennt `contextra-crypto/src/deletion_proof/creation.rs`; der Befund sagt „fehlt“. Subject-DEK-Register im Kontext nicht enthalten | Am HEAD prüfen; Entwurf nimmt an, dass das Register fehlt |
| F26 | S2 | Ableitung | Keine Primitive für Ereignisse, TTL oder Zeitfenster; alles über Schlüsselkonvention | Primitive im Format: Zeitfenster-Segmente, Retention (Abschn. 5, 6) |
| F27 | S3 | bestätigt | `TxBuffer` im Engine-Feld (`engine.rs:49`), Konstruktion in `recovery.rs:1110` | Entfällt mit dem Einzelschreiber-Pfad |
| F28 | S3 | teilweise | WASM-Fuel in `config.rs:76–79` belegt; `mod.rs:41` und `API.md` nicht im Kontext | Doku aus Typen und Tests erzeugen |
| F29 | S3 | bestätigt | `actor.rs` 2844, `mfw5.rs` 2387, `journal.rs` 2024 Zeilen (Datei 02) | Ziel: keine Datei über 800 Zeilen |
| F30 | S2 | bestätigt; S3 → S2 | Applier-Fehler vergiftet den Store (`actor.rs:2055`); der Replay bricht ab (`recovery.rs:784–787`) | Abgeleitete Zustände nie im Startpfad; Rebuild statt Abbruch |
| F31 | S2 | teilweise | Restore plus WAL-Rest existiert (`recovery.rs:700–716`); wann er greift, bestimmt `restorable_views_seq` (nicht im Auszug) | Kaltstart = Checkpoint plus Tail, Indizes lazy (Abschn. 7) |
| N01 | S2 | neu | `FrozenCollectionView` hält je Vektor ein `Vec<f32>`; `freeze_at` (`commit_applier.rs:375`) und `load_frozen_views` (`csg2.rs:1113`) kopieren den ganzen Bestand | Sichten als Verweise auf Segmentblöcke; Budget erfasst sie |
| N02 | S2 | neu | Synchrones `sync_all` und `sync_dir` im Aktor bei Rotation (`actor.rs:1059–1075`); `remove_file` in `discard_unwritten_segment` (`actor.rs:1114–1126`) | Dateiarbeit nur auf dem Blockierpool |
| N03 | S2 | neu | Versionskette je Schlüssel in der MemTable (`memtable.rs:248–271`); alte Snapshots halten alle Versionen | Latest-Value-Register für Zustände; Alter des Snapshots durch Budget begrenzt |
| N04 | S2 | neu | `read_all_payload` (`csg2.rs:460`) und `decode_csg2_vector` (`csg2.rs:649`) laden ganze Segmente | Blockweises Lesen; Merge als Strom |
| N05 | S2 | neu | Fehlende SST oder fehlendes Segment verhindert das Öffnen (`recovery.rs:546–553`; `?` in `load_frozen_views`); kein Notbetrieb | Lesemodus mit Bericht; Start hängt nur am Log |
| N06 | S2 | neu | Sperrordnung nur mit `debug_assertions` geprüft (`lock_order.rs:60–161`) | Rang statisch im Typ oder Release-Zähler |
| N07 | S2 | neu | `scan_prefix` liefert `Vec<KvPair>` mit Kopien (`storage.rs:203`); Messung 3,15× redb (2026-12-01, historisch) | Iterator mit `Bytes`-Verweisen (Abschn. 9) |
| N08 | S3 | neu | `LsmConfig::default()` setzt 64 MiB Memtable (`config.rs:104`); Profil Standard nennt 128 MiB (Datei 01) | Profile als einzige Quelle der Werte |
| N09 | S2 | neu, historisch | Testlauf 2026-12-01: `shard_for` nicht monoton, Test rot | Am HEAD prüfen; der Entwurf hat kein Sharding |
| N10 | S1 | bekannt (Projekt) | ENOSPC beim Überschreiben auf CoW-Dateisystemen vergiftet trotz Reserve (Backlog zu D-176) | CoW-Systeme fail-closed (Abschn. 10) |

Die Befunde haben drei gemeinsame Wurzeln. Werte und Sichten werden kopiert statt verwiesen (F07, F10, N01, N04, N07). Der Zustand hat keine feste Obergrenze (F01, F02, F14, N03). Die Veröffentlichung läuft über viele Dateien mit eigenen Reihenfolgen (F20, F23, F24, F30, N05). Die Abschnitte 5 bis 7 beheben alle drei an der Wurzel.

## 3 Architekturvergleich

Empfohlen wird K2: ein Wertlog mit einem LSM-Index, der nur Zeiger hält. Im gewichteten Vergleich erreicht K2 3,87 von 5 Punkten, K6 3,05 und der Ist-Stand K1 2,32. Die Bewertung ist meine Ableitung, nicht gemessen.

| Kürzel | Kandidat | Kern der Idee | Beleg |
| --- | --- | --- | --- |
| K1 | Ist-LSM reparieren | Store wie im Kontext, Befunde schließen | Dateien 02 bis 06 |
| K2 | Wertlog mit Zeigerindex | Werte nur im Log, Index hält Zeiger, Retention als Abwurf ganzer Segmente | [WiscKey, FAST 2016](https://www.usenix.org/conference/fast16/technical-sessions/presentation/lu) |
| K3 | Copy-on-Write-B-Baum | Shadow Paging, zwei Superblöcke, Wurzelumschaltung als Commit | [redb 4.6.0](https://docs.rs/crate/redb/4.6.0) |
| K4 | Bitcask-artiger Segmentspeicher | Schlüsselverzeichnis im RAM, Segmente nur anhängen | Eigene Ableitung |
| K5 | Hybrid aus K2 und CoW-Metadaten | Datenstrom im Log, Katalog und Relationen in einem CoW-Baum | Eigene Ableitung |
| K6 | Fremdsystem fjall | LSM mit optionaler Key-Value-Trennung und Snapshots | [fjall, docs.rs](https://docs.rs/crate/fjall/latest) |

Gewichte nach der Rangfolge der Aufgabe, meine Setzung: Korrektheit 0,30, Latenz 0,22, Ressourcen 0,20, Einfachheit 0,13, Durchsatz 0,07, Funktion 0,08.

| Kriterium | Gewicht | K1 | K2 | K3 | K4 | K5 | K6 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| C1 Korrektheit und Datensicherheit | 0,30 | 3 | 4 | 4 | 3 | 4 | 3 |
| C2 Latenz, nicht blockierender Ingest | 0,22 | 2 | 4 | 3 | 4 | 4 | 3 |
| C3 Ressourcen: RAM, Flash-Schreiben, Kaltstart | 0,20 | 2 | 4 | 1 | 1 | 3 | 2 |
| C4 Einfachheit | 0,13 | 1 | 3 | 4 | 4 | 2 | 5 |
| C5 Durchsatz | 0,07 | 3 | 4 | 3 | 4 | 4 | 4 |
| C6 Funktion: Snapshot, Branch, Zeitfenster, Löschen | 0,08 | 3 | 4 | 3 | 2 | 4 | 2 |
| **Gewichtete Summe** | 1,00 | 2,32 | 3,87 | 3,03 | 2,94 | 3,54 | 3,05 |

Skala 1 bis 5, 5 ist am besten. K2 erhält in fünf von sechs Kriterien eine 4; das ist die schwächste Stelle der Matrix. Abschnitt 12 nennt die Messungen, die diese Zahlen ersetzen.

Gründe je Kandidat:

- K1: Die Befunde F01, F02, F05, F06 und F10 folgen aus dem Modell, nicht aus einzelnen Fehlern. Reparatur verschiebt sie nur.
- K2: Ein Wert wird einmal geschrieben. Retention ist ein Abwurf ganzer Segmente, kein Tombstone. Der Index lässt sich aus dem Log neu bauen. Nachteil: Punktlesen braucht zwei Zugriffe, und bei sehr kleinen Werten steigt der Aufwand der Log-Bereinigung ([Survey, arXiv 2205.07975](https://arxiv.org/pdf/2205.07975)).
- K3: Snapshots und Zeitreisen kosten wenig. Das Problem ist Flash. Hypothese: Bei 4-KiB-Seiten und drei Ebenen schreibt eine 200-Byte-Änderung rund 12 KiB, also Schreibverstärkung etwa 60 ohne Sammelcommit.
- K4: Schnell und einfach. Das Schlüsselverzeichnis wächst mit der Zahl der Schlüssel im RAM: Eine Million Schlüssel mit 32 Byte kosten abgeleitet rund 70 MB. Bereichsabfragen fehlen.
- K5: Gute Eigenschaften, aber zwei Engines zu pflegen. Der Gewinn gegenüber K2 liegt nur im Katalog, dessen Größe begrenzt ist.
- K6: Lizenz MIT oder Apache-2.0; das Plattenformat ist laut Projekt seit 1.0 stabil ([GitHub](https://github.com/fjall-rs/fjall)). Gegen den Einsatz sprechen drei Punkte. Die Standard-Durability ist asynchron: Daten werden alle 1000 ms synchronisiert, sofern nicht anders gesetzt ([GitHub](https://github.com/fjall-rs/fjall)). Löschnachweis und Zeitfenster fehlen. Ob sich der Speicher an unsere Budgets binden lässt, ist Hypothese.

redb gilt laut Dokumentation seit Version 4 als stabil und gepflegt ([docs.rs](https://docs.rs/crate/redb/latest)). Sled trägt laut Repository-Beschreibung weiter das Etikett beta; der letzte Push steht im Verzeichnis auf Mai 2025 ([ecosyste.ms](https://awesome.ecosyste.ms/projects/github.com%2Fspacejam%2Fsled)). Ich schließe sled aus.

Eigenbau nur dort, wo die Invarianten liegen: Log-Format, Index-Segmente, Checkpoint, Löschpfad. Kryptografie, Prüfsummen, Hashes, Kompression und Sperrprimitive kommen aus etablierten Crates.

Sensitivität, andere Gewichte eingesetzt:

- K6 schlägt K2 erst, wenn Einfachheit rund 38 % des Gewichts trägt. Heute sind es 13 %.
- K3 schlägt K2 erst, wenn Einfachheit mehr als die Hälfte des Gewichts trägt.
- K5 schlägt K2, sobald K2 bei Ressourcen (C3) unter 3 fällt: dann liegt K2 bei 3,47, K5 bei 3,54.

Die Umkehrbedingungen für K2 stehen in ADR-01 (Abschnitt 4).

## 4 Entscheidungsprotokolle (ADRs)

Neun Entscheidungen tragen den Entwurf. Jede nennt den Kontext, die Entscheidung, die Belege, die Folgen und die Bedingung, unter der sie kippt.

### ADR-01 Wertlog mit Zeigerindex

Heute werden Werte im WAL und danach in der SSTable geschrieben, und bei jeder Verdichtung neu kopiert (F07, F10).

- Entscheidung: Ein Wert wird genau einmal in ein Segment des Wertlogs geschrieben. Ein LSM-Index speichert nur Schlüssel und Position (Segment, Offset, Länge). Verdichtung schreibt nur Indexeinträge.
- Belege: [WiscKey, FAST 2016](https://www.usenix.org/conference/fast16/technical-sessions/presentation/lu) trennt Werte vom sortierten Schlüsselbaum. Eine Übersicht zu Flash-Speichern nennt den steigenden Bereinigungsaufwand bei kleinen Werten ([arXiv 2205.07975](https://arxiv.org/pdf/2205.07975)).
- Folgen: Punktlesen braucht einen Indexzugriff und einen Wertzugriff. Werte bis 128 Byte bleiben im Index, um einen Zugriff zu sparen. Der Preis ist Verdichtungsarbeit für diese kleinen Werte, die gemessen werden muss.
- Umkehr: Lesen p99 über 20 ms bei einer Million Schlüsseln, oder Schreibverstärkung über 4 im Weltzustandsstrom. Dann wird der Hybrid K5 geprüft.

### ADR-02 Einzelschreiber mit Gruppen-Commit

Heute wartet der Schreiber je Batch auf den Schreibvorgang, es gibt eine FIFO ohne Prioritäten (F03), dazu einen Transaktionspuffer mit SSI-Resten (F27).

- Entscheidung: Ein Schreibpfad mit Gruppen-Commit, ein Frame je Gruppe. Kein Transaktionspuffer im Kern. Mehrschlüssel-Atomarität entsteht durch den Commit, nicht durch Sitzungen. Die optimistische Versionsprüfung je Dokument bleibt.
- Belege: Messung vom 2026-12-01 (historisch): ein fsync je Commit im Einzelbetrieb, 25,6 Commits je fsync bei 32 Schreibern; 71 % der Einzel-Commit-Zeit entfallen auf fsync.
- Folgen: Vor dem Schreiber stehen Eingangsklassen. Die Dringlichkeit bestimmt die Reihenfolge der Gruppen, nicht die Ankunft. Ein fsync-Fehler vergiftet den Handle, Wiederherstellung nur per Cold-Reload.
- Umkehr: Gruppen-Commit bringt bei realer Last unter 1,5× gegenüber einzelnen Commits. Dann wird Pipelining geprüft, wie im Entwurf D-26 vorgeschlagen.

### ADR-03 Prüfkette über Frames

Die CRC-32 deckt nur die Nutzlast ab. Segment, Offset und Epoche fehlen (F16), und die Folgeprüfung bei Verschlüsselung ist heuristisch (F17).

- Entscheidung: Jeder Frame trägt Länge, Seq, Epoche und Segment-ID im Kopf. CRC-32C prüft Kopf und Nutzlast gegen abgerissene Schreibvorgänge. Eine BLAKE3-Kette über alle Frames (Hash des Vorgängers, Kopf und Nutzlast, auf 128 Bit gekürzt) erkennt Umordnung, falsche Segmente und recycelte Dateien.
- Belege: [ALICE, OSDI 2014](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai) zeigt, dass Anwendungen von Dateisystem-Eigenschaften abhängen. [Rebello et al., ATC 2020](https://www.usenix.org/conference/atc20/presentation/rebello) zeigt, dass Seiten nach einem fsync-Fehler als sauber markiert werden.
- Folgen: Ein Frame gilt nur, wenn Kette und CRC passen. Der Checkpoint trägt den letzten gültigen Kettenwert.
- Umkehr: Die Hash-Kosten liegen über 5 % CPU bei der Zielrate. Dann wird die Kette auf Blockebene geführt.

### ADR-04 Ordnung nur über Seq

Die Zeit kommt heute aus der Wanduhr und wird nur geklemmt (F22). Auf Robotern ist die Wanduhr unzuverlässig (Datei 10).

- Entscheidung: Die Reihenfolge ist die CommitSeq. Zeit ist ein Attribut mit Quelle und Qualität: Boot-Zeit mit boot\_epoch, optional Wanduhr mit Qualitätsstufe (ungesetzt, NTS, RTC). Zeitfenster-Abfragen laufen über einen Zeitindex, der Seq-Grenzen liefert.
- Belege: Ableitung aus der Definition von CLOCK\_BOOTTIME in `clock_gettime(2)`. Das Verhalten bei Suspend ist für die Zielkerne noch zu prüfen (Hypothese).
- Folgen: Der Zeitindex muss Epochen kennen. Sprünge der Wanduhr verändern die Reihenfolge nicht.
- Umkehr: Eine Rechtsfrist verlangt Wanduhr-Genauigkeit. Dann gilt die Stufe Regulated mit RTC-Pflicht (Datei 01, Abschnitt 2.3).

### ADR-05 Löschen durch Schlüssel und Abwurf, Nachweis extern

Physisches Löschen verlangt heute Umschreiben und Flush. `Purged` wirkt erst mit dem nächsten Snapshot (F23). LSM-Tombstones haben keine obere Grenze für die Löschdauer.

- Entscheidung: Nutzdaten jedes Subjekts sind mit einem eigenen Schlüssel verschlüsselt (Crypto-Shred). Ein Löschsatz im Log wirkt mit dem Commit. Abgeleitete Artefakte wie Vektoren und Postings verschwinden beim nächsten Neuschreiben der Segmente. Retention ist Abwurf ganzer Segmente. Der Nachweis ist eine Ed25519-Signatur über Löschsatz, Schlüssel-ID und Segment-Hashes nach dem Neuschreiben.
- Belege: [Lethe, SIGMOD 2020](https://arxiv.org/abs/2006.04777) beschreibt, dass Tombstones in LSM-Bäumen eine unbegrenzte Persistenzzeit haben. Sekundäre Bereichslöschung gelingt dort durch Abwerfen von Seiten.
- Folgen: Crypto-Shred deckt nur verschlüsselte Nutzdaten ab. Index-Reste bleiben als Bytes liegen, sind ohne Schlüssel aber unlesbar. Die Garantiegrenze aus Datei 07 gilt unverändert.
- Umkehr: Eine Rechtsprüfung verlangt Bytefreiheit in allen Dateien. Dann wird je Löschauftrag neu geschrieben, mit gemessenen Kosten.

### ADR-06 Feste Speicherkonten

Der Compaction-Peak liegt im Default bei 256 MiB (F14). Der Katalog wächst unbegrenzt im RAM (F02). Die Konfigurationsdefaults widersprechen den Profilen (N08).

- Entscheidung: Ein Speicherkonto mit festen Pools je Zustandsklasse: Blockcache, Schreibpuffer, Vektor-RAM, Katalog, Zeitindex, Arbeitspuffer. Jede Allokation kommt aus einem Pool. Ein Überlauf ist ein Fehler, kein Wachstum. Das Profil ist Pflichtparameter des Builders.
- Belege: Die Befunde F11 und F14. Ob Pool-Typen den Heißpfad allokationsfrei halten, ist Ableitung und wird in Abschnitt 12 geprüft.
- Folgen: Mehr Code für die Pools. Kapazitätsfehler sind normale Antworten, die zu Backpressure führen.
- Umkehr: Die Pool-Verwaltung kostet im Messprofil über 3 % CPU. Dann werden die Pools gröber.

### ADR-07 Abgeleitete Zustände sind Cache über dem Log

Ein Applier-Fehler vergiftet den Store und verhindert den Start (F30). Ein fehlendes Segment verhindert das Öffnen (N05).

- Entscheidung: Alles außer Log und Checkpoint ist Cache. Jeder abgeleitete Index trägt eine Version und lässt sich aus dem Log neu bauen. Der Startpfad lädt Checkpoint und Log-Schwanz. Abgeleitete Indizes werden lazy geladen oder im Hintergrund gebaut. Ein Fehler markiert sie als ungültig und verhindert nichts.
- Belege: F30 und N05 aus dem Befundregister. Das Prinzip ist das von Bitcask-artigen Speichern (Ableitung).
- Folgen: Abfragen können kurz langsamer sein, solange ein Index gebaut wird. Jede Antwort trägt ein Qualitätsfeld: vollständig oder degradiert, nie still.
- Umkehr: Der Neubau der Vektor-Indizes dauert auf R0 mehr als 60 s bei 50.000 Vektoren. Dann werden die Indizes im Checkpoint mitgeschrieben.

### ADR-08 Vektoren und Volltext als versiegelte Segmente

Vektoren liegen doppelt im RAM und werden beim Öffnen vollständig geladen (F31, N01, N04). Updates erfordern heute Umbauten.

- Entscheidung: Vektoren und Postings liegen in unveränderlichen Segmenten je Zeitfenster, mit einer Löschmaske. SQ8-Codes bleiben im RAM, f32-Werte liegen blockweise auf Platte und werden per Verweis gelesen. Zusammenführung läuft im Hintergrund in begrenzten Schritten. Kein In-place-Update im Kern.
- Belege: [SPFresh, SOSP 2023](https://arxiv.org/abs/2410.14452) zeigt In-place-Updates mit lokaler Umverteilung. Die Autoren nennen 1 % des DRAM bei 1 % Tagesänderung (Abstract, nicht im Volltext geprüft).
- Folgen: Neue Vektoren sind erst nach dem Versiegeln durchsuchbar. Ein Delta-Segment im RAM schließt diese Lücke, begrenzt auf einen festen Anteil des Budgets.
- Umkehr: Die Änderungsrate der Vektoren liegt über 5 % pro Tag und die Suchqualität fällt. Dann wird eine lokale Umverteilung nachgerüstet.

### ADR-09 Agenten-Primitive: Snapshot und Overlay im Kern

Agentengedächtnis braucht Snapshots, Verzweigungen, zeitliche Gültigkeit und Herkunft.

- Entscheidung: Der Kern kennt Snapshots als Seq-Pin und Overlay-Branches als Delta über einem Snapshot mit RAM-Budget. Bitemporale Gültigkeit, Relationen, Konsolidierung, Vertrauensstufen und Vergessen liegen darüber, in einer eigenen Schicht mit denselben Löschregeln.
- Belege: [Zep/Graphiti, arXiv 2501.13956](https://arxiv.org/abs/2501.13956) führt zwei Zeitachsen, Gültigkeit und Transaktionszeit. [Mem0, arXiv 2504.19413](https://arxiv.org/abs/2504.19413) trennt Extraktion und Aktualisierung als Pipeline über dem Speicher.
- Folgen: Der Kern bleibt klein. Die Schicht darüber ist größer und braucht eigene Tests für Löschung.
- Umkehr: Ein Branch muss Millionen Änderungen tragen. Dann wird der Branch als vollständige Kopie eines Segments geführt.

## 5 Gesamtarchitektur

Der Kern hat drei Speicherschichten, ein Speicherkonto und ein getrenntes I/O. Oberhalb liegt die Domänenschicht; sie greift nur über die öffentliche API zu.

*Diagram: Ein Schreiber schreibt jeden Wert einmal; der Rest läuft daneben (Speicherschichten: ein Schreiber, Hintergrund und I/O getrennt)*

Jeder Wert läuft einmal durch den Schreiber in das Log. Der Index erhält nur den Zeiger. Verdichtung, Löschung und Checkpoint laufen daneben und nie im Schreibpfad.

### Crates und Zeilenbudget

| Crate | Ring | Aufgabe | Ziel in Zeilen | unsafe |
| --- | --- | --- | --- | --- |
| ctx-types | 0 | IDs, Fehler, Profile, Konstanten | 800 | nein |
| ctx-mem | 0 | Speicherkonto mit festen Pools | 400 | nein |
| ctx-io | 0 | Dateien, fsync, Blocklesen, Verzeichnis-Sync | 1.500 | ja, nur hier, für O\_DIRECT und fadvise |
| ctx-crypto | 0 | Aufrufe etablierter Crates: AES-GCM-SIV, HKDF, Argon2id, Ed25519 | 1.000 | nein |
| ctx-simd | 0 | Distanzkerne mit Laufzeit-Auswahl | 1.200 | ja, eigene Insel |
| ctx-log | 1 | Frame-Format, Prüfkette, Gruppen-Commit, Recovery des Logs | 2.000 | nein |
| ctx-index | 1 | LSM-Schlüsselindex mit Zeigern, Bloom, Verdichtung | 2.000 | nein |
| ctx-seg | 1 | Vektor-, Text- und Zeitsegmente | 1.800 | nein |
| ctx-ckpt | 1 | Checkpoint, Katalog, Manifest | 700 | nein |
| ctx-erase | 1 | Löschsätze, Neuschreiben, Nachweis | 1.000 | nein |
| ctx-api | 2 | öffentliche Rust-API, Snapshot, Overlay | 1.000 | nein |
| ctx-ffi | 2 | C-ABI, ab Release 1.1 | 800 | ja, eigene Insel |
| ctx-sim | Werkzeug | Simulation, Fehlerinjektion, Crash-Enumeration | nicht im Ziel | nein |

Ziel: 12.400 Zeilen Produktionscode in Ring 0 und 1, Tests nicht eingerechnet. Wächst der Kern darüber, wird der Vergleich mit K6 aus Abschnitt 3 neu gerechnet.

### Threads und Aufgaben

- Aufrufer: kodieren Frames, lesen Snapshots und warten nie auf Dateiarbeit.
- Schreiber-Aktor: ein Thread. Vergibt Seq, bildet Gruppen, schreibt die Prüfkette und übergibt Bytes an den I/O-Pool.
- I/O-Pool: ein bis zwei Blockierthreads für fdatasync, Blocklesen und Versiegeln. Jede Aufgabe trägt eine Frist.
- Hintergrund: ein Thread für Verdichtung, Löschung und Zusammenführung, gedrosselt auf die Bytes je Sekunde aus dem Profil.
- Suchpool: je Profil ein bis vier Threads für Suchen mit Frist.

Kein Thread hält eine Sperre über I/O. io\_uring ist nicht Teil des Entwurfs: Ein Sysctl-Schalter erlaubt, es systemweit zu sperren (Werte 0, 1, 2). Ein Pflichtpfad darf davon nicht abhängen ([Kernel-Patch-Serie, 2023](https://patchwork.kernel.org/series/760596/mbox)).

## 6 Plattenformat, byte-genau

Der Store besteht aus fünf Dateiarten: Superblock, Log-Segment, Index-Segment, Checkpoint und Schlüsseldatei. Alle Zahlen sind little-endian. Ein Manifest gibt es nicht mehr: Die Segmentliste steht im Checkpoint, der Superblock zeigt auf den Checkpoint.

### Superblock (store.sb, 8192 Byte)

Zwei Slots zu je 4096 Byte, bei Offset 0 und 4096. Gilt der Slot mit gültiger CRC und höchster Generation. Ein Schreibvorgang trifft nie beide Slots.

| Offset | Länge | Feld | Inhalt |
| --- | --- | --- | --- |
| 0 | 8 | magic | ASCII `CTXSB001` |
| 8 | 2 | format | 1 |
| 12 | 4 | profile | 1 Micro, 2 Edge, 3 Standard, 4 Regulated |
| 16 | 8 | generation | steigt bei jeder Veröffentlichung |
| 24 | 8 | store\_id | Zufall bei Anlage |
| 32 | 8 | incompat | unbekannte Bits: Öffnen wird verweigert |
| 40 | 8 | compat | unbekannte Bits: ignoriert |
| 48 | 8 | ckpt\_seq | CommitSeq des gültigen Checkpoints |
| 56 | 8 | ckpt\_id | Nummer der Checkpoint-Datei |
| 64 | 32 | ckpt\_hash | BLAKE3-256 über den Checkpoint-Körper |
| 96 | 8 | boot\_epoch | steigt bei jedem Start |
| 104 | 16 | chain\_tip | Kettenwert zu ckpt\_seq |
| 120 | 3968 | reserviert | Nullen |
| 4092 | 4 | crc32c | über Bytes 0 bis 4092 |

### Log-Segment (log-\<id als 16 Hex-Stellen>.clg)

Kopf 64 Byte, danach Frames. Ein Segment ist unveränderlich, sobald es versiegelt ist.

| Offset | Länge | Feld | Inhalt |
| --- | --- | --- | --- |
| 0 | 8 | magic | ASCII `CTXLG001` |
| 8 | 8 | segment\_id | eindeutig, monoton |
| 16 | 8 | first\_seq | erste CommitSeq im Segment |
| 24 | 8 | boot\_epoch | Epoche bei Anlage |
| 32 | 8 | segment\_epoch | Zähler, wie oft die Datei recycelt wurde |
| 40 | 16 | prev\_chain | Kettenwert vor dem ersten Frame |
| 56 | 4 | crc32c | über Bytes 0 bis 56 |
| 60 | 4 | reserviert | Nullen |

Frame: Kopf 32 Byte, Nutzlast, Kettenwert 16 Byte. Overhead je Frame 48 Byte; die Gruppenbildung verteilt ihn über viele Commits.

| Offset | Länge | Feld | Inhalt |
| --- | --- | --- | --- |
| 0 | 4 | sync | ASCII `CFRM` |
| 4 | 4 | len | Länge der Nutzlast |
| 8 | 8 | seq | CommitSeq der Gruppe, global monoton |
| 16 | 8 | epoch | boot\_epoch beim Schreiben |
| 24 | 4 | flags | Bit 0 Gruppenende, Bit 1 Nutzlast mit Store-DEK verschlüsselt |
| 28 | 4 | crc32c | über Bytes 0 bis 28 und die gespeicherte Nutzlast |
| 32 | len | payload | Records in fester Reihenfolge |
| 32+len | 16 | chain | Kettenwert, siehe Prüfsummen |

Records in der Nutzlast:

| Art | Name | Inhalt |
| --- | --- | --- |
| 1 | Put | Subjekt u64, 0 bei keinem; Schlüssel (len u16 und Bytes); Wert (len u32 und Bytes); Zeitquelle u64 (boot\_ns) |
| 2 | Tilgung | Schlüssel; wirkt mit dem Commit, nicht mit einem Snapshot |
| 3 | Katalog | Collection-Anlage, Fingerprint, Generation |
| 4 | Löschsatz | Subjekt u64, dek\_id u64, Umfang u8 (1 Subjekt, 2 Quelle, 3 Zeitfenster), Umfangsargument 32 Byte |
| 5 | Epochenmarke | boot\_epoch u64, boot\_id 16 Byte |

Wert und Schlüssel eines Subjekts sind zusätzlich mit dem Subjekt-DEK verschlüsselt. Ein Löschsatz ist unverschlüsselt, damit der Nachweis ohne Schlüssel prüfbar bleibt.

### Index-Segment (idx-\<Stufe>-\<seq>.cidx)

Kopf 64 Byte, Blöcke zu je 4096 Byte, Footer. Jeder Block ist in sich sortiert.

| Offset | Länge | Feld | Inhalt |
| --- | --- | --- | --- |
| 0 | 8 | magic | ASCII `CTXIX001` |
| 8 | 1 | level | Verdichtungsstufe |
| 16 | 8 | min\_seq | kleinste CommitSeq |
| 24 | 8 | max\_seq | größte CommitSeq |
| 32 | 8 | key\_count | Anzahl Einträge |
| 40 | 8 | block\_count | Anzahl Blöcke |
| 48 | 8 | footer\_offset | Beginn des Footers |
| 56 | 4 | crc32c | über Bytes 0 bis 56 |

Eintrag im Block: Schlüssellänge u16, Schlüssel, seq u64, flags u8 (Bit 0: Wert inline bis 128 Byte), danach entweder der Zeiger (seg u32, frame\_off u32, pay\_off u32, len u32) oder der Wert. Blockende: Eintragszahl u16, CRC-32C u32 über den Block davor. Der Footer enthält Bloom-Bits, den Blockindex und BLAKE3-256 über alle Blöcke.

### Checkpoint (ckpt-\<id>.cckp)

Kopf 64 Byte: magic ASCII `CTXCK001`, ckpt\_seq u64, boot\_epoch u64, chain\_tip 16 Byte, body\_len u64, reserviert, crc32c über Bytes 0 bis 56. Der Körper ist TLV-kodiert und enthält Kataloge, Quellenstatus, Latest-Value-Register, Branch-Liste, Segmentliste (Name, Länge, BLAKE3-256) und `erased_through` als Seq. Der Körper-Hash steht im Superblock.

### Schlüsseldateien (keys/keys.hdr, keys/subjects.kdb)

`keys.hdr` enthält Argon2id-Parameter, Salt 16 Byte und den verschlüsselten Store-DEK (32 Byte und Tag 16 Byte). `subjects.kdb` enthält je Subjekt die Zuordnung `subject_id` zu einem verschlüsselten DEK, unter einer Epoche des KEK. Das Schlüsselmedium liegt getrennt vom Daten-Backup (Datei 07).

### Prüfsummen und ihre Eingaben

| Ziel | Algorithmus | Eingabe | Erkennt |
| --- | --- | --- | --- |
| Superblock | CRC-32C | Bytes 0 bis 4092 | abgerissene Schreibvorgänge |
| Segmentkopf | CRC-32C | Bytes 0 bis 56 | fremde oder beschädigte Datei |
| Frame | CRC-32C | Kopf 0 bis 28 und gespeicherte Nutzlast | abgerissene Frames |
| Frame-Kette | BLAKE3, Schlüssel aus Store-DEK, Ausgabe 16 Byte | segment\_id, frame\_offset, Vorgängerkette, Frame-Bytes 0 bis 32+len | Umordnung, Verschieben, fremde Frames, Rückspielen |
| Index-Block | CRC-32C | Block ohne Endfeld | Bitfehler |
| Index-Segment | BLAKE3-256 | Blöcke, Bloom, Blockindex | Austausch einzelner Dateien |
| Checkpoint | BLAKE3-256 | Körper | Teilschreiben |

Die Kette bindet jeden Frame an Segment und Position. Ein Frame aus einem anderen Segment oder einem anderen Offset besteht die Prüfung nicht.

### Versionierung und Feature-Flags

| Flag | Bit | Art | Bedeutung |
| --- | --- | --- | --- |
| FRAME\_CHAIN | 0 | incompat | Frames tragen Kette; ältere Leser lehnen ab |
| FRAME\_AEAD | 1 | incompat | Nutzlast mit Store-DEK verschlüsselt |
| SUBJECT\_DEK | 2 | incompat | Records mit Subjekt-Schlüssel |
| INDEX\_INLINE | 3 | incompat | Werte bis 128 Byte im Index |
| STATS | 0 | compat | Zähler im Checkpoint, ignorierbar |

Ein unbekanntes incompat-Bit verweigert das Öffnen. Format 1 ist ein harter Schnitt: Es gibt keine Lesekompatibilität zu `STORE_FORMAT = 8`. Ein einmaliges Werkzeug liest das alte Format nur lesend und schreibt in das neue Log.

### Größen je Profil

| Profil | Segment max | Frame max | Record max |
| --- | --- | --- | --- |
| Micro | 2 MiB | 256 KiB | 128 KiB |
| Edge | 8 MiB | 1 MiB | 256 KiB |
| Standard, Regulated | 32 MiB | 4 MiB | 1 MiB |

Die Record-Grenze liegt unter der SPEC-Konstante (256 KiB, 1 und 4 MiB, Datei 01). Grund: Die Frame-Grenze bestimmt die Latenz des Gruppen-Commits (Abschnitt 8), und ein Record muss in einen Frame passen.

### Verschlüsselung und Nonces

- Records mit Subjekt: AES-256-GCM-SIV mit dem Subjekt-DEK. Nonce: seq (8 Byte) und Record-Index im Frame (4 Byte). Das Paar ist global eindeutig, weil seq monoton ist.
- Frames bei FRAME\_AEAD: AES-256-GCM-SIV mit dem Store-DEK. Nonce: 4 Byte Null und seq. AAD: segment\_id, frame\_offset, Vorgängerkette.
- Rotation nach 2^30 Nachrichten je Schlüssel (SPEC-Konstante `AEAD_MAX_MESSAGES_PER_SUBKEY`).

## 7 Protokolle als Zustandsautomaten

Der Schreiber ist der einzige Ort, an dem Zustand verändert wird. Die Zeichnung zeigt seine Zustände und Übergänge; die Tabelle darunter nennt Auslöser und Aktion.

*Diagram: Ein fsync-Fehler vergiftet den Handle; es gibt keinen zweiten Versuch (Zustände des Schreibers und ihre Übergänge T1 bis T12)*

Ein fsync-Fehler führt nie zu einem zweiten Versuch auf demselben Zustand. Wer ihn nicht übersteht, wird per Cold-Reload aus der Platte neu aufgebaut.

### Übergänge des Schreibers

| Übergang | Von nach | Auslöser | Aktion |
| --- | --- | --- | --- |
| T1 | Bereit nach Gruppe offen | Anfrage kommt an | Validierung beginnt |
| T2 | Gruppe offen nach Kodiert | Gruppe voll oder vorheriger fdatasync fertig | Seq vergeben, Frames gebaut, Kette fortgeschrieben |
| T3 | Gruppe offen nach Abgelehnt | Validierung oder Budget scheitert | Antwort Rejected; nichts geschrieben |
| T4 | Kodiert nach Geschrieben | Puffer an den I/O-Pool übergeben | write, dann fdatasync |
| T5 | Kodiert nach Nur Lesen | ENOSPC vor jeder Zustandsänderung, Reserve frei | Lesen und Löschen bleiben möglich |
| T6 | Geschrieben nach Bestätigt | fdatasync ok, Anwendung ok | Seq sichtbar, Antworten gesendet |
| T7 | Geschrieben nach Ungewiss | fdatasync oder write meldet Fehler | Antwort DurabilityOutcomeUnknown |
| T8 | Geschrieben nach Vergiftet | Anwendung verletzt eine Invariante | Store vergiftet; kein Wert wird sichtbar |
| T9 | Ungewiss nach Vergiftet | Handle wird geschlossen | kein zweiter fsync |
| T10 | Vergiftet nach Bereit | Cold-Reload aus Checkpoint und Log-Schwanz | RAM verworfen, Zustand nur aus Platte |
| T11 | Nur Lesen nach Bereit | Platz frei, Reserve neu angelegt | Schreiben wieder erlaubt |
| T12 | Bestätigt nach Bereit | Antworten gesendet | keine |
| T13 | Abgelehnt nach Bereit | Antwort gesendet | keine; in der Zeichnung als „zurück“ vermerkt |

### Checkpoint-Veröffentlichung

1. Checkpoint-Körper schreiben, fdatasync.
2. Checkpoint-Kopf schreiben, fdatasync.
3. Verzeichnis synchronisieren.
4. Superblock in den inaktiven Slot schreiben, fdatasync. Ab hier gilt der neue Checkpoint.
5. Log-Segmente vor ckpt\_seq erst nach dem nächsten Checkpoint entfernen. So bleibt der vorige Stand lesbar, falls Schritt 4 unvollständig war.

Absturz vor Schritt 4 lässt den alten Stand gelten, Absturz danach den neuen. Eine Zwischenform gibt es nicht.

### Recovery: Entscheidungstabelle

| Befund beim Öffnen | Entscheidung | Ergebnis |
| --- | --- | --- |
| Beide Superblock-Slots ungültig | Öffnen verweigert | Fehler, Reparaturwerkzeug nötig |
| Ein Slot gültig | dieser gilt | normaler Start |
| Unbekanntes incompat-Bit | Öffnen verweigert | Fehler mit der Bitliste |
| Checkpoint-Hash falsch | vorigen Checkpoint laden, längerer Log-Schwanz | Start, Bericht |
| CRC falsch am Ende des letzten Segments | Schwanz abschneiden | nur unbestätigte Commits verloren; Bericht |
| CRC falsch mitten im Log | Öffnen verweigert | keine stille Überspringung |
| Kette bricht im letzten Segment | wie abgerissener Schwanz | Bericht |
| Kette bricht in einem älteren Segment | Öffnen verweigert | Reparatur nur explizit |
| Letztes Segment ohne gültigen Kopf | Datei entfernen | unbegonnenes Segment, Bericht |
| Index-Segment fehlt oder Hash falsch | ungültig markieren, im Hintergrund neu bauen | Start möglich, Antworten degradiert |
| Schlüsseldatei fehlt bei verschlüsseltem Store | Öffnen verweigert | kein Zugriff ohne Schlüssel |
| Subjekt-DEK widerrufen | Records des Subjekts gelten als gelöscht | Löschnachweis prüfbar |
| Boot-Marke jünger als der Log-Stand | boot\_epoch erhöhen, Zeitqualität degradiert | Seq-Ordnung unverändert |

### Löschen

1. Löschsatz für Subjekt, Quelle oder Zeitfenster anhängen; fdatasync; Commit.
2. Ab dem Commit blendet das Lesen die betroffenen Einträge aus.
3. Der Hintergrund schreibt betroffene Segmente ohne die Einträge neu. Das Ergebnis wird erst nach der Veröffentlichung sichtbar.
4. Subjekt-DEK aus `subjects.kdb` entfernen; die Datei atomar in einer neuen KEK-Epoche schreiben.
5. Nachweis erstellen: Ed25519 über Löschsatz-Hash, dek\_id und Hashes der neuen Segmente. Die Datei liegt in `proofs/`.
6. Alte Segmentdateien nach der Veröffentlichung entfernen; der nächste Checkpoint vermerkt das.

Die Schritte 3 bis 5 sind unterbrechbar. Stürzt der Store vor Schritt 4, bleibt das Subjekt verschlüsselt und ausgeblendet. Der Löschsatz im Log setzt den Auftrag beim Start fort.

### Verdichtung

1. Segmente gleicher Stufe wählen; ihre Summe bleibt unter dem Peak des Profils.
2. Einträge in Schlüsselordnung mischen. Versionen unter dem niedrigsten offenen Snapshot fallen weg.
3. Ergebnis in `staging/` schreiben, fdatasync.
4. Veröffentlichen wie ein Checkpoint; die Segmentliste im nächsten Checkpoint nennt das neue Segment.
5. Die Schreibrate der Verdichtung über den Token-Bucket des Profils drosseln.

### Herunterfahren

1. Hintergrund per CancellationToken abbrechen; laufende I/O-Aufgaben abwarten.
2. Schreiber auf Zustand Draining setzen: neue Anfragen werden abgelehnt.
3. Offene Gruppe schreiben, fdatasync.
4. Checkpoint veröffentlichen, wenn der Log-Schwanz den Profilwert überschreitet.
5. Schlüsselmaterial zeroizen, Verzeichnissperre lösen.

### Snapshot und Branch

| Operation | Zustand | Kosten | Grenze |
| --- | --- | --- | --- |
| Snapshot | Seq-Pin im Register | O(1) | Frist nach Profil; danach SnapshotExpired |
| Lesen am Snapshot | nur Einträge mit seq kleiner oder gleich dem Pin | ein Index- und ein Wertzugriff | Frist je Aufruf |
| Branch öffnen | Overlay über einem Snapshot | O(1) | nur auf einem gepinnten Snapshot |
| Branch schreiben | Delta-Map im RAM | proportional zur Änderung | RAM-Budget; Überlauf lehnt den Schreibvorgang ab |
| Branch schließen | Delta freigeben | O(Delta) | keine |
| Zurückrollen | neuer Branch aus altem Snapshot | O(1) | Snapshot muss noch gepinnt sein |

## 8 Nebenläufigkeitsmodell

Jeder veränderliche Zustand hat genau einen Besitzer. Leser teilen unveränderliche Segmente über Referenzen, nicht über Sperren.

### Besitz

| Zustand | Besitzer | Wer liest | Wie gelesen | Wie geändert |
| --- | --- | --- | --- | --- |
| Aktives Log-Segment, Kette, Seq | Schreiber-Aktor | niemand außerhalb | nicht lesbar | nur Schreiber |
| Offene Gruppe | Schreiber-Aktor | niemand | nicht lesbar | nur Schreiber |
| Index-Sicht (Segmentliste) | Veröffentlichungspfad | alle Leser | Arc-Kopie über atomaren Zeiger | Veröffentlichung tauscht den Zeiger |
| Index-Segment | niemand, unveränderlich | Leser, Verdichtung | Referenz | nie; Änderung erzeugt neues Segment |
| Latest-Value-Register | Schreiber-Aktor | Leser | Versionsnummer und Zeiger je Register | nur Schreiber, publiziert mit der Seq |
| Snapshot-Register | Snapshot-Verwaltung | Leser, Verdichtung (Minimum) | Mutex, kurz gehalten | Anlegen und Lösen |
| Branch-Overlay | Besitzer des Branches | Leser des Branches | exklusiv | Besitzer des Branches |
| Block-Cache | Leser | Leser | geshardeter Mutex | Einfügen und Verdrängen |
| Speicherkonto-Pools | ctx-mem | alle | atomare Zähler | Allokation und Freigabe |
| Schlüsselmaterial | Schlüsselhalter | Crypto-Aufrufe | Referenz, kein Clone | Epoche; Nullung beim Drop |

### Invarianten

- I1: Ein Leser sieht nur Stände, deren Frame durch fdatasync bestätigt und angewendet ist.
- I2: Eine Index-Sicht enthält nur versiegelte Segmente.
- I3: Ein Segment wird nie verändert. Löschung entsteht als neues Segment.
- I4: Nur der Veröffentlichungspfad ändert die Segmentliste.

### Sperrordnung

| Rang | Sperre | Zweck |
| --- | --- | --- |
| 10 | PUB | Veröffentlichung der Sicht |
| 20 | SNAP | Snapshot-Register |
| 30 | CACHE | Block-Cache, je Shard |
| 40 | POOL | Speicherkonto |
| 50 | KEYS | Schlüsselregister |

Regeln: Erwerb nur in aufsteigendem Rang. Shards gleichen Rangs nur in Shard-Reihenfolge. Keine Sperre über I/O oder einen Await-Punkt. Der Rang ist ein Typparameter des Guards: Ein Aufruf, der einen niedrigeren Rang erwirbt, kompiliert nicht (Ableitung). Im Test zählt eine Verletzung im Release-Build mit, statt still zu bleiben (N06, Datei 08).

### Eingang und Gruppenbildung

Vier Eingangsklassen P0 bis P3. P0 hat eine eigene Warteschlange mit reservierter Hälfte des Schreibbudgets. Gleiche P0-Ereignisse je Quelle und Code werden zusammengeführt. Bei Sättigung durch verschiedene P0-Ereignisse kommt die Ablehnung sofort, ohne Blockieren.

Eine Gruppe schließt, wenn sie voll ist oder der vorige fdatasync fertig ist. Ein Timer wartet nicht. Die Einreihung wartet auf einen Kredit und wird geweckt, sobald Platz frei wird; sie pollt nicht.

### Abbruch und Frist

| Vorgang | Abbruch oder Frist | Folge |
| --- | --- | --- |
| Commit vor Einreihung | Future fallen gelassen | nichts geschrieben |
| Commit nach Einreihung | Future fallen gelassen | Commit läuft weiter; Ergebnis über Statusabfrage nach Seq |
| Lesen | Frist überschritten | Antwort trägt degradiert-Feld; nie ein stilles Teilergebnis |
| Verdichtung | CancellationToken | Ergebnis verworfen; Staging-Datei beim Start entfernt |
| Löschen nach dem Commit | nicht abbrechbar | Schritte 3 bis 5 sind wiederholbar |
| I/O-Aufgabe | Frist | Ergebnis wird angewendet, sobald es kommt; Aufrufer erhält Zeitüberschreitung |

Lesen prüft die Frist alle 64 Schritte gegen CLOCK\_BOOTTIME (SPEC, `DEADLINE_CHECK_STRIDE`). Eine Veröffentlichung ist nie halb sichtbar: Entweder ist die neue Sicht gesetzt oder die alte bleibt.

### Speicherordnung

Der Schreiber setzt die sichtbare Seq mit Release-Ordnung, erst nach fdatasync und Anwendung. Leser laden sie mit Acquire. Die Index-Sicht wird ebenso mit Release getauscht. Diese Ordnung ist die einzige Synchronisation auf dem Lesepfad.

## 9 Rust-API

Die Oberfläche hat fünf Festlegungen: Profil als Typ, Lesen nur am Snapshot, Werte ohne Kopie, Herkunft und Priorität als Pflichtfelder, Löschen nur über einen Plan mit Bestätigung. Der Rumpf ist weggelassen; es zählen die Signaturen.

```rust
//! ctx-api (Ring 2): öffentliche Oberfläche. Hängt nicht von ctx-log oder ctx-index ab.
#![forbid(unsafe_code)]

use std::marker::PhantomData;
use std::num::NonZeroU64;
use std::path::Path;
use std::time::Duration;

mod sealed {
    pub trait Sealed {}
}

/// Profil als Typ. Es gibt genau vier; keines ist Default.
pub trait Profile: sealed::Sealed + Copy {}
#[derive(Clone, Copy)] pub struct Micro;
#[derive(Clone, Copy)] pub struct Edge;
#[derive(Clone, Copy)] pub struct Standard;
#[derive(Clone, Copy)] pub struct Regulated;
impl sealed::Sealed for Micro {}
impl sealed::Sealed for Edge {}
impl sealed::Sealed for Standard {}
impl sealed::Sealed for Regulated {}
impl Profile for Micro {}
impl Profile for Edge {}
impl Profile for Standard {}
impl Profile for Regulated {}

/// Commit-Reihenfolge. Nie null, nie Default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Seq(NonZeroU64);

/// Subjekt-Kennung. Null ist ungültig.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SubjectId(NonZeroU64);
impl SubjectId {
    pub fn new(raw: u64) -> Option<Self> { NonZeroU64::new(raw).map(Self) }
}

/// Schlüssel mit geprüfter Länge. Leiht die Bytes, kopiert nichts.
#[derive(Clone, Copy, Debug)]
pub struct Key<'a>(&'a [u8]);
impl<'a> Key<'a> {
    pub fn new(bytes: &'a [u8]) -> Result<Self, InputError>;
}

/// Herkunft ist Pflicht und hat keinen Default (INV-ROB-3).
#[derive(Clone, Copy, Debug)]
pub struct Origin { pub source: SourceId, pub kind: SourceKind, pub trust: Trust, pub at: Stamp }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust { Perceived, Verified, HumanProvided }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class { P0, P1, P2, P3 }

pub struct Observation<'a> {
    pub key: Key<'a>,
    pub value: &'a [u8],
    pub subject: Option<SubjectId>,
    pub origin: Origin,
    pub class: Class,
}

/// Dreiwertiges Ergebnis eines Commits (D-89).
#[must_use]
pub enum Outcome {
    Committed(Receipt),
    Rejected(Reject),
    Unknown { reason: Box<str> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Version(NonZeroU64);

/// Erwartung an die Vorversion (optimistische Prüfung je Dokument).
#[derive(Clone, Copy, Debug)]
pub enum Expect { Any, Absent, Exactly(Version) }

pub enum Op<'a> {
    Put { key: Key<'a>, value: &'a [u8], expect: Expect },
    Delete { key: Key<'a>, expect: Expect },
}

/// Ein Commit: mehrere Operationen, eine Seq, ein Frame.
pub struct Batch<'a> { ops: Vec<Op<'a>> }

/// Frist auf der Uhr CLOCK_BOOTTIME. Kein Default.
#[derive(Clone, Copy, Debug)]
pub struct Deadline(u64);
impl Deadline {
    pub fn within(clock: &dyn BootClock, d: Duration) -> Self;
}

/// Der Store ist nicht Clone. Gemeinsame Nutzung über Arc oder Referenzen.
pub struct Store<P: Profile> {
    _profile: PhantomData<P>,
    // privat: Log, Index-Sicht, Speicherkonto, Eingangsklassen
}

impl<P: Profile> Store<P> {
    pub fn open(path: &Path, profile: P, secret: Secret) -> Result<Self, OpenError>;
    pub async fn commit(&self, batch: Batch<'_>) -> Outcome;
    pub fn try_observe(&self, obs: Observation<'_>) -> Result<Ticket, ObserveReject>;
    pub fn status(&self, seq: Seq) -> Status;
    pub fn snapshot(&self) -> Result<Snapshot<'_, P>, PinError>;
    pub fn plan_erase(&self, scope: EraseScope) -> Result<ErasePlan<P>, PlanError>;
    pub async fn execute(&self, plan: ErasePlan<P>, ack: Irreversible) -> Result<EraseReceipt, EraseError>;
    pub fn close(self) -> Result<(), CloseError>;
}

/// Ein gepinnter Stand. Lebt nur, solange der Store lebt.
pub struct Snapshot<'s, P: Profile> {
    store: &'s Store<P>,
    seq: Seq,
}

impl<'s, P: Profile> Snapshot<'s, P> {
    pub fn seq(&self) -> Seq;
    pub fn get<'a>(&'a self, key: Key<'_>, by: Deadline) -> Result<Option<ValueRef<'a>>, ReadError>;
    pub fn scan<'a>(&'a self, range: KeyRange<'_>, by: Deadline) -> Result<Scan<'a>, ReadError>;
    pub fn branch(&self) -> Result<Branch<'_, P>, PinError>;
}

/// Wert im Block, ohne Kopie. Gültig nur, solange der Snapshot lebt.
pub struct ValueRef<'a>(&'a [u8]);
impl ValueRef<'_> {
    pub fn as_bytes(&self) -> &[u8];
}

/// Lending-Iterator: der Eintrag leiht vom Scan, nicht von einem Vec.
pub struct Scan<'a> { _life: PhantomData<&'a [u8]> }
impl<'a> Scan<'a> {
    pub fn next_entry(&mut self) -> Result<Option<Entry<'_>>, ReadError>;
}
pub struct Entry<'e> { pub key: &'e [u8], pub value: &'e [u8], pub seq: Seq }

/// Überlagerung über einem Snapshot. Gelesen wird Overlay vor Basis.
pub struct Branch<'s, P: Profile> {
    base: &'s Snapshot<'s, P>,
    delta: Delta,
}
impl<'s, P: Profile> Branch<'s, P> {
    pub fn put(&mut self, key: Key<'_>, value: &[u8]) -> Result<(), BudgetExceeded>;
    pub fn get<'a>(&'a self, key: Key<'_>, by: Deadline) -> Result<Option<ValueRef<'a>>, ReadError>;
}

pub enum EraseScope { Subject(SubjectId), Source(SourceId), Window(TimeWindow) }

/// Ein Plan kennt Store und Umfang. Ohne ihn lässt sich nichts löschen.
pub struct ErasePlan<P: Profile> {
    store_id: u64,
    scope: EraseScope,
    bytes: u64,
    _profile: PhantomData<P>,
}

/// Nur ein ausdrücklicher Aufruf erzeugt diesen Wert.
pub struct Irreversible(());
impl Irreversible {
    pub fn acknowledge<P: Profile>(plan: &ErasePlan<P>) -> Self;
}

/// Nachweis als Bytes. Prüfung braucht nur den öffentlichen Schlüssel.
pub struct DeletionProof { bytes: Box<[u8]> }
impl DeletionProof {
    pub fn verify(bytes: &[u8], key: &VerifyingKey) -> Result<Self, VerifyError>;
}
```

Nicht kompilierbar sind:

- Ein Wert, der den Snapshot überlebt: Die Lebensdauer ist an `&'a self` gebunden.
- Ein Schließen des Stores bei offenem Snapshot: `close(self)` verlangt den Besitz, der Snapshot leiht ihn.
- Eine Beobachtung ohne Herkunft: `Origin` hat kein Default, jedes Feld ist Pflicht.
- Eine Subjekt-Kennung null: `SubjectId::new` liefert `None`.
- Löschen ohne Plan: `execute` nimmt nur einen `ErasePlan<P>`, und die Bestätigung braucht denselben Plan.
- Ein Store mit anderem Profil: `Store<Micro>` ist kein `Store<Edge>`.

Zur Laufzeit geprüft werden Größen, Budgets, Fristen und Kapazität. Sie lassen sich nicht sinnvoll im Typ ausdrücken. Ein Plan aus einem anderen Store wird über `store_id` abgewiesen.

Die C-ABI (`ctx-ffi`, Release 1.1) bildet die Oberfläche ab: undurchsichtige Handles auf `Store` in einem festen Profil, Strings als Zeiger und Länge, Status als `i32`-Enum. Kein Generic und kein Lebensdauerparameter überschreitet die Grenze. Panics werden an der Grenze gefangen und als Status `Panic` gemeldet, wie in SPEC §8.3.

## 10 Ressourcenmodell und 30-Tage-Rechnung

Jeder Zustand hat eine Obergrenze, die sich aus dem Profil ergibt. Die Beispielraten sind Annahmen aus Datei 10 und nicht gemessen. Die Formeln bleiben gültig, wenn sich die Raten ändern.

### Formeln

```latex
W_{\mathrm{Log}} = 86\,400\; r\; \bar b\; (1 + g)
```

```latex
W_{\mathrm{Idx}} = 86\,400\; r\; \bar k\; L_{\mathrm{eff}}
```

```latex
T_{\mathrm{Open}} \le \frac{S_{\mathrm{Ckpt}} + S_{\mathrm{Tail}}}{v_{\mathrm{IO}}} + \frac{S_{\mathrm{Tail}}}{v_{\mathrm{Hash}}}
```

- r: Commits je Sekunde.
- b: mittlere Bytes je Commit, einschließlich des Frame-Anteils.
- g: Anteil lebender Bytes, die beim Neuschreiben umkopiert werden.
- k: Bytes je Indexeintrag.
- L\_eff: Schichten, durch die ein Eintrag wandert. Bei zeitlich geordneten Schlüsseln ist sie 1, weil Segmente sich nicht überlappen und eine Verdichtung sie ohne Umschreiben verbindet (Ableitung).
- S\_Ckpt, S\_Tail: Größe von Checkpoint und Log-Schwanz. v\_IO: Lesedurchsatz. v\_Hash: BLAKE3-Durchsatz des Zielkerns, ungemessen auf R0.

### Beispielraten

| Größe | Micro (R0) | Edge (R2) | Standard (R1) |
| --- | --- | --- | --- |
| r, Commits je Sekunde | 10 | 100 | 300 |
| Nutzlast je Commit | 200 B | 300 B | 300 B |
| b, mit Frame-Anteil | 224 B | 324 B | 324 B |
| g | 0,3 | 0,3 | 0,3 |
| Logschreiben je Tag | 240 MiB | 3,4 GiB | 10,2 GiB |
| Indexschreiben je Tag, L\_eff = 1 | 41 MiB | 0,4 GiB | 1,2 GiB |
| Physisch geschrieben in 30 Tagen | 8,2 GiB | 114 GiB | 341 GiB |
| WA gesamt, physisch durch Nutzlast | 1,7 | 1,6 | 1,6 |
| Retention in Tagen | 7 | 14 | 30 |
| Platz bei voller Retention | 1,9 GiB | 53 GiB | 341 GiB |
| Verdichtung gedrosselt auf | 8 MiB/s | 32 MiB/s | keine Grenze |

Die Rechnung zeigt: Ein Physical-AI-Strom schreibt bei dieser Rate weniger als das Doppelte der Nutzlast. Das Flash-Problem entsteht durch Index- und Verdichtungsschreiben bei ungeordneten Schlüsseln, nicht durch den Log. Der WA-Alarm bei 4 (Micro) bleibt als Grenze bestehen.

Checkpoints kosten im Micro-Profil etwa 4 MiB je Stück, vier Stück je Tag, also rund 16 MiB je Tag oder etwa 6 % des Logs (Ableitung). Die Checkpoint-Grenze liegt bei 64 MiB Log-Schwanz.

### RAM-Pools

| Pool | Micro (128 MiB) | Edge (512 MiB) | Standard, Regulated (4 GiB) |
| --- | --- | --- | --- |
| Schreibpuffer | 4 MiB | 8 MiB | 32 MiB |
| Index-Cache | 16 MiB | 64 MiB | 256 MiB |
| Vektor-RAM, SQ8 und Graph | 24 MiB | 72 MiB | 512 MiB |
| Katalog und Latest-Value | 2 MiB | 8 MiB | 32 MiB |
| Zeitindex, sparse | 1 MiB | 2 MiB | 8 MiB |
| Arbeitspuffer Verdichtung | 8 MiB | 32 MiB | 128 MiB |
| Branch-Overlay | 2 MiB | 8 MiB | 32 MiB |
| Summe | 57 MiB | 194 MiB | 1000 MiB |
| Anteil am Budget | 45 % | 38 % | 24 % |
| Grenze, 0,88 mal Budget | 112 MiB | 450 MiB | 3604 MiB |

Die Summe bleibt unter der Grenze in jedem Profil. Kein Pool wächst über seine Größe. Überlauf ist ein Fehler oder eine Backpressure-Antwort.

### Kaltstart

Mit den Annahmen aus der Formel ergibt sich: Auf R0 mit S\_Ckpt von 4 MiB, S\_Tail von 64 MiB, v\_IO von 50 MB/s und v\_Hash von 150 MB/s dauert der Start etwa 2 s. Auf R2 mit 16 MiB, 256 MiB, 1 GB/s und 500 MB/s etwa 0,8 s. Beides sind Hypothesen, bis Abschnitt 12 es misst.

### Löschen

Löschen kostet das Neuschreiben der betroffenen Segmente. Bei Zeitfenstern entfällt das weitgehend, weil ganze Segmente wegfallen. Bei einem Subjekt, dessen Daten über viele Segmente verteilt liegen, wächst der Aufwand mit der Zahl dieser Segmente. Der Crypto-Shred bleibt der schnelle Weg; das Neuschreiben ist der Nachweis.

## 11 Invarianten und Fehlermodell

Achtzehn Invarianten tragen den Entwurf. Jede hat ein Prüfverfahren, das in Abschnitt 12 beschrieben ist. Darunter steht, welche Fehler das Design nicht abdeckt.

### Invarianten

| ID | Invariante | Prüfverfahren |
| --- | --- | --- |
| I-01 | Ein Commit ist ein Frame je Gruppe. Replay führt nur ganze Gruppen aus. | Crash-Enumeration an jedem Byte-Offset des beschriebenen Bereichs; Orakel: Gruppe sichtbar gdw. ihr Ende vor dem Offset liegt |
| I-02 | Seq steigt streng monoton und hat im Log keine Lücke. | Property-Test; Replay verweigert eine Lücke |
| I-03 | Committed wird nur nach bestätigtem fdatasync gemeldet. | Fault-Injection: fdatasync schlägt fehl; Kill zwischen Schreiben und Antwort ergibt Unknown |
| I-04 | Nach einem fsync-Fehler gibt es keinen zweiten fsync auf demselben Handle. | Typtest: der Handle ist nicht Clone; Fault-Test |
| I-05 | Jeder akzeptierte Frame hat einen gültigen Vorgänger in der Kette. | Fuzzing mit vertauschten, verschobenen und fremden Frames |
| I-06 | Kein Leser sieht eine Seq ohne bestätigten Frame. | Loom-Modell Schreiber gegen Leser |
| I-07 | Index-Segmente ändern sich nie. Veröffentlichung ist atomar. | Abbruch an jedem Schritt der Veröffentlichung; Loom-Modell Veröffentlichung gegen Leser |
| I-08 | Gelesen wird nur, was im veröffentlichten Checkpoint steht. | Recovery mit zusätzlichen und fehlenden Dateien |
| I-09 | Nach dem Commit eines Löschsatzes liefert kein Lesen die Daten, auch nach Absturz davor. | Crash an jedem Schritt des Löschens; Lesetest danach |
| I-10 | Nach dem Löschen enthält kein Byte im aktiven Datenverzeichnis den Klartext. | Canary-Scan; Ausnahmen wie in Datei 07 |
| I-11 | Jede Allokation kommt aus einem Pool. Die Summe bleibt unter 0,88 mal Budget. | Pool-Zähler im Test; Prüfung im Release-Build |
| I-12 | Keine Sperre wird über I/O oder einen Await-Punkt gehalten. | Lint; Rang-Zähler im Test |
| I-13 | Eine überschrittene Frist liefert degradiert, nie ein stilles Teilergebnis. | Test mit simulierter Verzögerung |
| I-14 | Abgeleitete Zustände verhindern den Start nicht. | Fault-Injection: Index-Datei zerstört; Start gelingt, Antworten sind degradiert |
| I-15 | Die Seq-Reihenfolge hängt nicht von der Uhr ab. | Simulierte Uhrsprünge vorwärts und rückwärts; Seq bleibt gleich |
| I-16 | Ein unbekanntes incompat-Bit verweigert das Öffnen. | Golden-Dateien mit gesetztem Bit |
| I-17 | Der Produktionscode hat keine Panics; Fehler sind Typen. | Lints; Fuzzing |
| I-18 | Gleiche Eingabe, gleicher Seed und gleiche Uhr ergeben gleiche Bytes. | Simulation mit Byte-Vergleich |

### Fehlerklassen

| Fehlerklasse | Annahme | Abgedeckt durch | Lücke |
| --- | --- | --- | --- |
| Abgerissener Schreibvorgang | jeder Byte-Offset kann Grenze sein | CRC-32C, Kette, Abschneiden des Schwanzes | keine bekannte |
| Schreibvorgang an falscher Stelle | Gerät schreibt an eine Nachbaradresse | Kette mit Segment und Offset | Ein Gerät, das einen alten Stand zurückspielt, fällt nur auf, wenn der Vorgänger fehlt |
| fsync-Fehler | EIO beim fsync | Handle vergiftet, Cold-Reload aus der Platte | Linux markiert Seiten nach einem Fehler als sauber ([Rebello et al., 2021](https://www.usenix.org/conference/atc20/presentation/rebello)); Cold-Reload liest deshalb nur die Platte, nie den RAM |
| ENOSPC | Platz fehlt | Reserve, Zustand Nur Lesen | Copy-on-Write-Dateisysteme überschreiben belegte Blöcke; dort gilt fail-closed (N10) |
| Bitfehler im Ruhezustand | selten, aber real | CRC und Hash bei jedem Lesen | Kein Scrub im Entwurf; im Umsetzungsplan ergänzen |
| Uhrsprung | Wanduhr falsch | Seq und Boot-Epoche | Zeitqualität ist ein Attribut, keine Garantie |
| Absturz während der Recovery | zweiter Absturz beim Öffnen | Recovery liest, bis der Schwanz abgeschnitten und per fsync bestätigt ist | auf Geräten ohne echten fsync nicht beweisbar |
| Fehler im abgeleiteten Index | Invariantenbruch im Index | Rebuild aus dem Log | ein Fehler im Logformat selbst wird nicht abgefangen |
| Pool zu klein | Last übersteigt das Budget | Backpressure mit Ablehnung | Die Grenze ist eine Konfigurationsfrage; Profile müssen gemessen werden |
| Schlüsseldatei verloren | Schlüssel weg | Öffnen verweigert | Keine Wiederherstellung ohne Recovery-Slot |

### Was das Design nicht abdeckt

- Geräte, die einen fsync bestätigen, ohne ihn ausgeführt zu haben, und Sektoren, die im Gerät umgeordnet werden. Die Kette erkennt Umordnung im Log, aber nicht ein Gerät, das Schreibvorgänge vortäuscht.
- Ein Angreifer mit dem Store-Schlüssel. Die Kette ist nur so stark wie das Geheimnis. Das Zurückspielen ganzer Dateien auf einen älteren, konsistenten Stand bleibt möglich. Gegenmaßnahme in Regulated: ein externer Monotonie-Zähler im TPM (Hypothese).
- Speicher und Prozessdaten nach dem Löschen, Core-Dumps, Swap sowie Dateisystem-Journale und Snapshots außerhalb des Datenverzeichnisses. Das ist die Garantiegrenze aus Datei 07.
- Mehrprozess-Zugriff. Die Verzeichnissperre gilt für einen Prozess.
- Anwendungsfehler vor dem Commit, etwa ein Aufruf ohne commit oder falsche Schlüssel.
- Fehler in Embeddings und in der Domänenschicht darüber.
- Ein Stromausfall während der Schlüsselrotation. Die atomare Schreibweise ist vorgesehen, aber nicht auf Zielhardware geprüft.

## 12 Verifikations- und Messplan

Jede Invariante aus Abschnitt 11 hat ein Orakel, das von der Implementierung unabhängig ist. Der Ist-Stand liefert Vorlagen: die Byte-Crash-Enumeration (D-183), die Loom-Modelle für Veröffentlichung und Leser sowie das Rang-Register der Sperren. Ein Testlauf vom 2026-12-01 zeigt 17 rote Tests; sie bleiben Teil der Befundliste und werden im Entwurf neu geprüft.

### Testarten

| Art | Werkzeug | Orakel | Umfang |
| --- | --- | --- | --- |
| Crash-Enumeration | eigenes VFS, Schnitt an jedem Byte des beschriebenen Bereichs | Commit-Grenzen (I-01) | jeder Byte-Offset; die Vorabfüllung stichprobenartig |
| Fault-Injection | VFS mit fsync-, write- und ENOSPC-Fehlern | I-03, I-04, I-14 | jede Fehlerart an jeder Operation |
| Deterministische Simulation | Uhr, Zufall und Dateisystem injiziert; Einzelthread-Scheduler | I-18 und Vergleich mit dem Referenzmodell | Tausende Läufe je Nacht, Seeds gespeichert |
| Referenzmodell | Store gegen eine einfache Map | Gleichheit aller Lesezugriffe | jede Operationsfolge der Simulation |
| Loom | Modelle von Veröffentlichung, Lesern und Löschen | I-06, I-07, I-09 | vollständiger Zustandsraum bis Preemption-Grenze 2 |
| Miri | Pointer-, Buffer- und Codec-Tests | I-17 | ctx-io, ctx-simd |
| Fuzzing | cargo-fuzz auf Frame-, Block- und Superblock-Decoder | I-05, I-16, I-17 | Korpus aus Golden-Dateien |
| Stromtrennung | Lastgerät mit Trennrelais auf dem Zielgerät | I-01 und Geräteannahmen | je 1.000 Trennungen auf R0 (eMMC) und R2 (NVMe) |
| Formales Modell (optional) | TLA+ für Veröffentlichung und Löschreihenfolge | I-07, I-09 | Modell, kein Beweis am Code |

Die Simulation folgt dem Vorbild von FoundationDB: Der Code läuft zusammen mit Zufallsläufen und Fehlerinjektion in einem deterministischen Simulator ([FoundationDB, Testing](https://apple.github.io/foundationdb/testing.html), nach eigenen Angaben rund eine Billion CPU-Stunden). Abnahme nach Simulation allein ist nicht genug; die Zielhardware ist Pflicht.

### Benchmarks und Zielwerte

| Messung | Ziel | Vergleich | Hardware | Phase |
| --- | --- | --- | --- | --- |
| Commit, Einzelschreiber, Latenz p50 | höchstens 2 mal fdatasync-Latenz | Ist-Store, 294 µs im Mittel (VM, orientierend) | R0, R1, R2 | 1.0 |
| Gruppenbildung, 32 Schreiber | mindestens 20 Commits je fsync | Ist-Store: 25,6 (VM) | R1 | 1.0 |
| Punktlesen, 10^6 Schlüssel, kalter Cache, p99 | höchstens 20 ms auf R0, 5 ms auf R2 | Ist-Store, redb | R0, R2 | 1.0 |
| Bereichsscan, 500 Einträge | höchstens 1,0 mal redb auf derselben Hardware | Ist-Store: 3,15 mal redb (VM) | R1 | 1.0 |
| Kaltstart mit 64 MiB Log-Schwanz | höchstens 2 s auf R0, 1 s auf R2 | Ist-Store, ungemessen | R0, R2 | 1.0 |
| Schreibverstärkung, 24 Stunden Physical-AI-Strom | höchstens 2 im Micro-Profil, 1,8 im Edge-Profil | fjall mit Key-Value-Trennung, redb | R0, R2 | 1.0 |
| RSS unter Last | höchstens 88 % des Budgets plus 5 % Grundlast | Budget des Profils | R2 | 1.0 |
| Löschen eines Subjekts, 1 % des Bestands | Crypto-Shred unter 10 ms, Neuschreiben unter 60 s bei 1 GB | nicht gemessen | R1 | 1.0 |
| P0-Ingest unter Verdichtung, p99,9 | höchstens 100 µs | SPEC-Ziel | R2 | 1.1 |
| Vektorsuche, 100.000 mal 384, SQ8 | Recall@10 mindestens 0,95 gegen exakt; p99 höchstens 20 ms | exakter Scan | R2 | 1.1 |

Die Vergleichswerte aus dem Ist-Stand stammen aus einer VM mit zwei Kernen und gelten nur als Richtung. Herstellerbenchmarks wie die von redb ([docs.rs](https://docs.rs/crate/redb/latest)) sind auf anderer Hardware gemessen und dienen nicht als Zusage.

### Freigabe-Gates

| Gate | Kriterium | Bei Verfehlen |
| --- | --- | --- |
| G0 | Format eingefroren; Golden-Dateien vorhanden | keine Implementierung vor der Freigabe |
| G1 | Crash-Enumeration, Fault-Injection und Loom grün; Rot-Probe je Gate | Kern wird nicht weitergebaut |
| G2 | Simulation mit 10^6 Schritten ohne Befund; 14 Tage Dauerlauf auf R1 | zurück zu G1 |
| G3 | Zielwerte aus der Tabelle oben auf R0, R1 und R2 erreicht | Profil oder Abschnitt 10 wird überarbeitet |
| G4 | 1.000 Stromtrennungen je Zielgerät ohne Befund | Gerät wird nicht freigegeben |
| G5 | 30 Tage Replay eines Physical-AI-Stroms ohne Regression | Release wird zurückgehalten |

Phase 1.0 umfasst Kern, Lesen, Löschen und Simulation. Phase 1.1 umfasst die Latenz unter Last und den Vektorpfad. Phase 1.1 beginnt erst, wenn G3 für Phase 1.0 erreicht ist. Ein Befund in einem Gate blockiert die Freigabe, nicht die Arbeit am nächsten Schritt.

## 13 Umsetzungsplan

Der Plan hat acht Meilensteine über 52 Wochen. Die Wochen zählen ab Start; Datum und Team fehlen im Kontext.

*Chart: Der Kern steht nach 32 Wochen; Phase 1.1 folgt danach (Zeitplan in Wochen mit den Gates G0 bis G5)*

### Meilensteine und Abnahme

| Meilenstein | Wochen | Abnahmekriterium | Gate |
| --- | --- | --- | --- |
| M0 Format und Orakel | 1 bis 3 | Format-Dokument, Golden-Dateien und Crash-Enumerations-Gerüst laufen | G0 |
| M1 Vertikaler Durchstich | 4 bis 8 | Ein Schreiber, eine Collection, Lesen am Snapshot, Checkpoint und Recovery; Crash-Enumeration grün; ohne Löschen | Teil G1 |
| M2 Kern vollständig | 9 bis 16 | Index-Segmente, Verdichtung und Veröffentlichung; Fault-Injection und Loom grün | G1 |
| M3 Löschen und Schlüssel | 17 bis 22 | I-09 und I-10 grün; Nachweis mit dem öffentlichen Schlüssel prüfbar | nur intern |
| M4 Simulation und Dauerlauf | 17 bis 28 | 10^6 Schritte ohne Befund; 14 Tage Dauerlauf auf R1 | G2 |
| M5 Zielmessung 1.0 | 29 bis 32 | Zielwerte der Phase 1.0 auf R0, R1 und R2; Stromtrennung je 1.000 Zyklen | G3, G4 |
| M6 Phase 1.1 | 33 bis 44 | Vektorsegmente, P0-Lanes unter Verdichtung, Vektorsuche im Ziel | G3 für 1.1 |
| M7 Replay | 45 bis 52 | 30 Tage Physical-AI-Replay ohne Regression | G5 |

### Migration

Der Ist-Store bleibt produktiv, bis G3 erreicht ist. Ein einmaliges Werkzeug liest das alte Format nur lesend und schreibt in das neue Log. Es läuft in M5 gegen Kopien produktiver Stores. Die Abnahme prüft, dass jede Quellzeile im Ziel wiederzufinden ist.

### Erster vertikaler Durchstich

M1 ist der erste Durchstich: Schreiben, Lesen, Checkpoint und Absturztest in einem Stück, ohne Löschung und ohne Vektoren. Er zeigt, ob das Format trägt, bevor der Rest entsteht.

### Abbruchkriterien

- A1: M2 hat nach 16 Wochen nicht alle Crash-Enumerationen grün. Dann wird der Wertlog verworfen und der Hybrid K5 geprüft.
- A2: Punktlesen liegt in M1 auf R0 über 20 ms (p99). Dann wird der Index neu entworfen.
- A3: Schreibverstärkung liegt im 24-Stunden-Lauf über 2,5. Dann greift die Umkehrbedingung aus ADR-01.
- A4: Der Kern in Ring 0 und 1 überschreitet 12.400 Zeilen. Dann wird der Vergleich mit K6 neu gerechnet.
- A5: Auf R0 treten Befunde auf, die sich nicht durch Geräteannahmen erklären lassen. Dann wird das Gerät ausgeschlossen oder das Format angepasst.

## 14 Rot-Team

Der Entwurf wird hier angegriffen. Der Durchgang findet fünf Fehler, die im Entwurf bisher fehlen (C1 bis C5). Sie gelten ab hier als Teil des Entwurfs, auch wenn die Abschnitte 5 und 6 sie noch nicht enthalten.

| Nr. | Szenario | Wirkung im Entwurf | Bessere Lösung oder Korrektur | Restrisiko |
| --- | --- | --- | --- | --- |
| 1 | Stromausfall während der Recovery, beim Abschneiden des Schwanzes | zweiter Start liest denselben Schwanz | Abschneiden erst nach fsync; Recovery ist idempotent | Gerät ohne echten fsync |
| 2 | Stromausfall nach Checkpoint-Schritt 4, vor dem Entfernen alter Segmente | alter Speicher bleibt belegt | Entfernen beim nächsten Start nachholen; der Checkpoint vermerkt es | Speicher bis zum nächsten Start belegt |
| 3 | Volle Platte beim Löschen, der Löschsatz ist schon committed | Neuschreiben scheitert, Löschung hängt | Reserve vor dem Commit prüfen; ohne Reserve Ablehnung mit Grund | Reserve auf CoW-Systemen unwirksam, dort fail-closed |
| 4 | Gekipptes Bit im aktiven Superblock-Slot | der andere Slot gilt, Stand um eine Veröffentlichung älter | funktioniert wie geplant | längerer Schwanz, längerer Kaltstart |
| 5 | Gekipptes Bit im Checkpoint-Körper | Hash weicht ab | vorigen Checkpoint laden; zwei Checkpoints bis zur nächsten Veröffentlichung halten (C5) | Ohne Scrub bleibt der Fehler bis zum Lesen unentdeckt |
| 6 | Uhr springt zehn Jahre vor | Seq unverändert; Zeitindex und Fristen falsch | Retention nur nach Seq oder Boot-Zeit; Wanduhr nur mit Qualitätsmarke | Rechtsfristen ohne RTC |
| 7 | 10.000 verschiedene P0-Ereignisse je Sekunde | Ablehnung, Zähler und Alarm | Koaleszenz nur bei gleicher Quelle und gleichem Code | verlorene P0-Beobachtungen, gezählt |
| 8 | Langer Snapshot einer Analyse | alte Versionen bleiben; der Snapshot läuft ab | Frist je Profil; Ablauf als Fehler, kein stilles Teilergebnis | die Analyse muss neu starten |
| 9 | Alte Schlüsseldatei wird zurückgespielt | widerrufene Subjekte werden wieder lesbar | Epoche im Superblock; Monotonie-Zähler im TPM (C4) | Betreiber spielt Backup mit Schlüsseldatei zurück |
| 10 | Segment eines fremden Stores wird eingesetzt | im unverschlüsselten Micro-Profil erkennt die Kette es nicht | store\_id in Segmentkopf und Kette (C1) | nur mit der Korrektur |
| 11 | Älteres Index-Segment mit gleichem Namen | Hash im Checkpoint weicht ab | Hash-Prüfung beim Laden | keine bekannt |
| 12 | Schlüsseldatei verloren, Store verschlüsselt | nicht wiederherstellbar | Recovery-Slot nach Datei 01 | ohne Slot nicht lösbar |
| 13 | Zwei Prozesse auf demselben Verzeichnis über NFS | die Sperre wird nicht gehalten | NFS und SMB werden beim Öffnen abgelehnt (Datei 04) | Netz-Dateisysteme über lokalen Mount |
| 14 | Vektor-Delta-Segment voll während einer Suche | Vektor-Schreiben wird abgelehnt | Backpressure; die Suche wird degradiert, nicht blockiert | frische Vektoren fehlen kurz |
| 15 | Lock-Rangverletzung nur im Release-Build | Deadlock im Feld | Rang als Typparameter; Release-Zähler | Fehler im unsafe-Code |
| 16 | Aufrufer wiederholt einen Commit nach unbekanntem Ergebnis | doppelter Schreibvorgang | Idempotenzschlüssel je Batch; der Katalog hält die letzten 65.536 (C2) | Schlüssel nach Ablauf des Fensters |
| 17 | Put für ein Subjekt, dessen DEK entfernt ist | Ablehnung, kein Schreiben | Subjekt-ID nie wiederverwenden (C3) | Anwendung vergibt eine ID doppelt |
| 18 | Kette wird auf R0 zu teuer | Commit-Latenz steigt über das Ziel | Kette je Block statt je Frame (Umkehr aus ADR-03) | höherer Aufwand beim Prüfen |
| 19 | Backup von gestern wird zurückgespielt, Schlüsseldatei inklusive | gelöschte Daten sind wieder da | Schlüsseldatei getrennt vom Backup (Datei 07) | Betrieb muss es einhalten |

### Korrekturen aus dem Rot-Team

- C1: store\_id im Segmentkopf und in der Kette. Ohne Schlüssel verhindert die Kette sonst kein Einsetzen fremder Segmente.
- C2: Idempotenzschlüssel je Batch. Der Katalog hält die letzten 65.536 Schlüssel mit ihrer Seq, rund 1,5 MiB bei gehashten 16 Byte.
- C3: Subjekt-IDs werden nie wiederverwendet. Der Katalog führt den Zähler.
- C4: Monotonie-Zähler im TPM für Regulated. Die Hardware ist im Kontext nicht enthalten; das ist eine Hypothese.
- C5: Der vorletzte Checkpoint und seine Segmente bleiben bis zur nächsten Veröffentlichung erhalten. So gibt es immer einen Rückfallstand.

## 15 Risiken, offene Fragen, Experimente

Das größte Risiko ist das Gerät, nicht der Code: Die Annahmen über fsync und Sektorreihenfolge sind nicht gemessen. Die Experimente unten entscheiden darüber, bevor der Kern wächst.

### Risiken

| Risiko | Wahrscheinlichkeit | Wirkung | Gegenmaßnahme |
| --- | --- | --- | --- |
| Hardware hält sich nicht an die Annahmen zu fsync und Sektorreihenfolge | mittel | hoch | Stromtrennung auf dem Zielgerät (G4) |
| Löschen verteilter Subjekte kostet mehr Neuschreiben als angenommen | mittel | mittel | Messung E4; Zeitfenster bevorzugen |
| Der Kern wächst über 12.400 Zeilen | mittel | hoch | Abbruchkriterium A4 |
| Vektorpfad mit Flash-Updates verliert Suchqualität | mittel | mittel | Phase 1.1 mit Recall-Gate |
| Hash-Kette kostet auf R0 zu viel Zeit | niedrig bis mittel | mittel | Kette je Block (ADR-03) |
| Migration zerstört Daten | niedrig | hoch | Werkzeug nur lesend; Abnahme über Quellzeilen |
| Prüfer erkennen den Löschnachweis nicht an | hoch | hoch | Nachweisformat dokumentieren; rechtliche Prüfung extern, Projekt gibt keine Rechtsberatung |
| Ein Team schafft den Kern nicht in 52 Wochen | hoch | hoch | Phase 1.1 streichen, wenn G3 für 1.0 später kommt |

### Offene Fragen

- Welche Wertgrößen tragen die Ströme? Datei 10 nennt Annahmen. Davon hängt die Inline-Grenze von 128 Byte ab.
- Wie hoch ist die Schreibrate des Weltzustandsstroms im Feld? Davon hängt ab, ob L\_eff für diesen Strom 1 bleibt oder der Hybrid K5 nötig wird.
- Ist die Retention eine Mindest- oder eine Höchstfrist? Das entscheidet über die Zeitregeln in Regulated. Rechtliche Fragen liegen außerhalb dieses Entwurfs.
- Welches TBW hat der eMMC der R0? Das Datenblatt ist im Kontext nicht enthalten.
- Gibt es auf den Zielgeräten einen TPM-Monotonie-Zähler (C4)?
- Ein Subjekt-DEK je Subjekt oder je Dokument? Datei 07 nennt beides.
- Welcher Anteil der Vektoren braucht Löschung einzeln statt über ganze Zeitfenster?

### Experimente

| Nr. | Frage | Vorgehen | Abbruchkriterium |
| --- | --- | --- | --- |
| E1 | Wie stabil ist die Gruppenbildung auf R0 und R2? | 10^4 Gruppen mit echtem fdatasync; Verteilung messen | keine stabile Gruppe unter 2 ms Median |
| E2 | Was kostet die Hash-Kette? | BLAKE3 und CRC-32C auf R0 bei Zielrate | über 10 % CPU; dann Kette je Block |
| E3 | Trägt der Lesepfad ohne Cache? | 10^6 Schlüssel, kalter Cache, Punktlesen | p99 über 20 ms auf R0 |
| E4 | Was kostet Löschen verteilter Daten? | Subjekt mit 1, 10 und 50 Prozent verteilt | Neuschreiben über 60 s bei 1 GB |
| E5 | Wie verhält sich ENOSPC auf Copy-on-Write-Dateisystemen? | Testvolumen mit btrfs und ZFS, volle Platte | keine saubere Ablehnung, dann bleibt fail-closed |

E1 und E2 laufen in M0 und M1, weil sie den Ansatz am schnellsten widerlegen können.

## 16 Quellenverzeichnis

Alle externen Quellen wurden über die Websuche am 2026-12-17 gefunden. Titel, Autoren, Jahr und Links stammen aus den Suchergebnissen; die Aussagen stützen sich auf Abstracts und Auszüge. Volltexte wurden nicht vollständig gelesen. Vor einer Freigabe sind Zahlen wie Benchmarks und Durchsätze im Volltext zu prüfen.

### Externe Quellen

1. Lu, Pillai, Arpaci-Dusseau, Arpaci-Dusseau: [WiscKey: Separating Keys from Values in SSD-conscious Storage](https://www.usenix.org/conference/fast16/technical-sessions/presentation/lu). FAST 2016, S. 133 bis 148; ACM TOS 13(1), 2017, Art. 5.
2. Rebello, Patel, Alagappan, Arpaci-Dusseau, Arpaci-Dusseau: [Can Applications Recover from fsync Failures?](https://www.usenix.org/conference/atc20/presentation/rebello). USENIX ATC 2020, S. 753 bis 767; ACM TOS 17(2), 2021, Art. 12, [DOI 10.1145/3450338](https://doi.org/10.1145/3450338).
3. Pillai, Chidambaram, Alagappan, Al-Kiswany, Arpaci-Dusseau, Arpaci-Dusseau: [All File Systems Are Not Created Equal: On the Complexity of Crafting Crash-Consistent Applications](https://www.usenix.org/conference/osdi14/technical-sessions/presentation/pillai). OSDI 2014, S. 433 bis 448.
4. Sarkar, Papon, Staratzis, Athanassoulis: [Lethe: A Tunable Delete-Aware LSM Engine](https://arxiv.org/abs/2006.04777). SIGMOD 2020, S. 893 bis 908, [DOI 10.1145/3318464.3389757](https://doi.org/10.1145/3318464.3389757).
5. Xu, Liang, Li, Xu, Chen, Zhang, Li, Yang, Yang, Yang, Cheng, Yang: [SPFresh: Incremental In-Place Update for Billion-Scale Vector Search](https://arxiv.org/abs/2410.14452). SOSP 2023; arXiv 2410.14452.
6. Rasmussen, Paliychuk, Beauvais, Ryan, Chalef: [Zep: A Temporal Knowledge Graph Architecture for Agent Memory](https://arxiv.org/abs/2501.13956). arXiv 2501.13956, 2025.
7. Chhikara, Khant, Aryan, Singh, Yadav: [Mem0: Building Production-Ready AI Agents with Scalable Long-Term Memory](https://arxiv.org/abs/2504.19413). arXiv 2504.19413, 2025.
8. [FoundationDB: Simulation and Testing](https://apple.github.io/foundationdb/testing.html). Projektseite; Angabe zu rund einer Billion CPU-Stunden.
9. Rizzo et al.: [io\_uring: add a sysctl to disable io\_uring system-wide](https://patchwork.kernel.org/series/760596/mbox). Kernel-Patch-Serie 2023; Werte 0, 1 und 2. Die Kernel-Version, in der es erschien, ist nicht geprüft.
10. Survey: [Key-Value Stores on Flash Storage Devices](https://arxiv.org/pdf/2205.07975). Aussage zu kleinen Werten im Wertlog.
11. [redb, Dokumentation](https://docs.rs/crate/redb/latest) und [redb 4.6.0](https://docs.rs/crate/redb/4.6.0). Status „stable and maintained“ und Herstellerbenchmarks, nicht auf unserer Hardware.
12. [fjall, Repository](https://github.com/fjall-rs/fjall) und [fjall, Dokumentation](https://docs.rs/crate/fjall/latest). Lizenz MIT oder Apache-2.0; Plattenformat stabil ab 1.0.0; Standard-Sync alle 1000 ms.
13. [sled, Repository](https://github.com/spacejam/sled) und [Verzeichnis-Eintrag](https://awesome.ecosyste.ms/projects/github.com%2Fspacejam%2Fsled). Beta-Hinweis; letzter Push laut Verzeichnis im Mai 2025.

### Interne Quellen

Die Dateien 01 bis 10 des Kontexts, die Entscheidungen D-182, D-183, D-197 und D-201, die Befunde des Befundregisters (Datei 08) sowie die Messberichte vom 2026-12-01 und 2026-12-14 (Datei 09).
