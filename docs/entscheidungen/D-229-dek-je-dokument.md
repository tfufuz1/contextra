# D-229 — Ein DEK je Dokument im Schreibpfad (`AP3`)

**Status:** Angenommen 2026-12-24. Umgesetzt sind die Teilschritte 1 bis 8 (2 und 3 mit den Abweichungen unten, 8 mit Stand unten; 4 bis 7 sind nicht einzeln abgenommen). Die Reichweite von `crypto_erased` (Abschnitt „Offen für den Besitzer“) ist nicht bestätigt; bis dahin gilt die enge Fassung aus Nr. 2. · **Ergänzt:** `D-203`, `D-215`, `D-216`, `D-222`, `D-225` · **SPEC:** §9.1, §9.2, §9.2.1 (`L-7`) · **Backlog:** `AP3`, `B-304`, `B-308`, `B-573`, `B-596`

Ist-Angaben sind am Stand `7bd7f0cd1` statisch geprüft, ohne Testlauf. Pfade ohne Präfix liegen unter `crates/`.

## Kontext

`L-7` verlangt, dass ein Widerruf Nutzdaten unlesbar macht. Heute gibt es im Schreibpfad nur den Store-DEK.

### Was `contextra-crypto` bietet (Ist)

- `SubjectKeyStore` (`contextra-crypto/src/subject_keys.rs`): Wurzel `keys/subjects.kdb` und Blätter, `ensure_key` (`:897`), `revoke` mit Epochenwechsel (`:951`), `with_cipher` (`:1049`, höchstens 1.024 Instanzen), `store_key_manager` (`:1036`), Löschnachweis. Arten `Subject`, `Document`, `Hold` (`KeyKind`).
- `RecordCipher` (`src/record_crypto.rs`): Umschlag mit 81 Byte Mehrlänge, AAD aus `store_id`, 16-Byte-Kennung, Record-Art und ortsunabhängigem Schlüssel.
- **Kein Aufrufer außerhalb des Crates.** Der Store nutzt `keys.hdr` v1 über `KeyManager::unlock`/`create` (`contextra-store/src/lsm/recovery.rs:62`, `:73`), die Engine `KeyManager::change_passphrase` (`contextra-engine/src/engine.rs:531`).
- `MANIFEST` v3 hat das Feld `epoch_kek_id`; niemand setzt es (`contextra-store/src/manifest/v3.rs:760`).
- Die API kennt keine Subjektzuordnung: `DocumentWrite` hat kein Subjektfeld.

## Verworfen

- **Verschlüsselung im Store statt in der Engine:** Der Store liest Chunk-Records nicht (er dekodiert nur Manifeste, `lsm/actor.rs:1129`) und kennt beim `PutChunk` keinen Dokumentschlüssel. Versiegelt die Engine, bleiben WAL, MemTable, Verdichtung und Cutover unverändert.
- **Ganzes Manifest unter dem Dokument-DEK:** Katalog, Replay und Bereinigung brauchen Slots und Version auch nach dem Widerruf.
- **Indexstrukturen je Dokument verschlüsseln oder Store-DEK je Löschung rotieren:** widerspricht `D-203` beziehungsweise schreibt je Löschung den ganzen Store neu.
- **Plaintext-Dokumente je Manifest als „alt“ markieren:** Frühere Fassungen einer Quelle können ohne lebendes Manifest übrig sein (Grabstein, Sicherung). Die Aussage gilt deshalb je Store (Nr. 6).

## Festlegung

### 1. Ein `KIND_DOCUMENT`-DEK je Dokument

- Je `(tenant, col, doc_key)` genau ein DEK. Kennung: `BLAKE3("CTX-DOC-DEK-V1" ‖ store_id ‖ tenant ‖ col ‖ doc_key)`, auf 16 Byte gekürzt.
- Upsert, Retire und Wiedereinfügen ohne `erase` behalten den DEK. Nach einem Widerruf entsteht ein neuer.
- `KIND_SUBJECT` wird erst benutzt, wenn die API eine Subjektzuordnung bekommt. Vorher entsteht kein Subjekt-DEK.
- Eigentümer der Registratur ist der Store (er führt `MANIFEST`-Epoche und Löschautomat). Die Engine bekommt eine Fassade zum Anlegen, Versiegeln und Öffnen. Schlüssel-I/O läuft nicht auf dem Executor, kein `.await` unter der Registratursperre (`R-5`).
- Ohne Verschlüsselung gibt es keinen DEK und nie `crypto_erased` (`CapabilityUnsupported`).

### 2. Schutzart je Persistenzstelle

`D` = Dokument-DEK (innen) und Store-DEK (außen). `S` = nur Store-DEK; gelöscht wird durch physische Bereinigung. `K` = Schlüsselmedium. `O` = keine Daten einer Quelle. Was hier fehlt, ist ein Fehler: Eine neue Persistenz trägt sich in diese Tabelle und in `erasure/inventory.rs` ein.

| Stelle | Inhalt | Ist | Soll |
| --- | --- | --- | --- |
| WAL `wal_N.wal`: `PutRecord` | Chunk (Text, Metadaten, `doc_key`, Relationen) | Frame unter Store-DEK (`contextra-store/src/wal/mfw5.rs:700`) | `D` |
| WAL: `PutVector` | Embedding als `f32` | Store-DEK (`lsm/actor.rs:1088`) | `D` |
| WAL: `PutManifest` | URI, MIME, ACL, Inhalts-Hash, Slots | Store-DEK | URI und MIME `D`, Rest `S`; Hash geschlüsselt (s. u.) |
| WAL: `KvPut` der Löschkette | `erase-intent:` mit `doc_key` im Schlüssel (`contextra-engine/src/erasure/driver.rs:172`), Marken und Belege unter gehashtem Schlüssel (`:287`, `:451`) | Store-DEK | `S` (nach dem Widerruf nötig) |
| SSTable-Datenblöcke | alle KV-Werte und Schlüssel | Store-Dateischlüssel, AAD seit Format 6 (`sstable/block_codec.rs:17`, geschrieben wird 7) | Records und Vektoren `D` (Chiffrat unverändert übernommen), Rest `S` |
| SSTable-Index und -Bloom | Schlüssel, also auch `doc_key` | Store-DEK (`sstable/builder.rs:522`, `:530`) | `S` |
| SSTable-Trailer | Sequenz- und Offsetzahlen | Klartext | `O` |
| Katalogzeilen (KV) | Collection-Name; Quellenzeile mit `doc_key` im Schlüssel (`catalog_key.rs`, `lsm/catalog_kv.rs:104`) | Store-DEK | `S` |
| `MANIFEST` v3 | Dateinamen, Digests, Uhr, Epoche | Klartext mit MAC (`manifest/v3.rs:18`) | `O` |
| CSG2 Vektorsegmente | **Kopie der Embeddings** | Store-DEK (`lsm/ops/compaction.rs:425`) | `S`; entfällt mit `D-225` F-1 |
| CSG2 Textsegmente | **Terme** je Slot, Längen | Store-DEK (`:436`, `csg2.rs:274`), Kopf Klartext | `S`; entfällt mit F-1 |
| CSG2 Sichtbarkeit | Slot, Sequenzen | Store-DEK (`compaction.rs:449`) | `S` |
| `hnsw-*.bin` | Bytes des Appliers, mit Vektoren | **Klartext** (`compaction.rs:233`, `B-596`); heute liefert kein Produkt-Applier einen Snapshot | `S`, Verschlüsselung Pflicht |
| `IndexCache` | ableitbare Indizes | nicht angeschlossen; die Hülle (`contextra-ports/src/index_cache_format.rs:87`) verschlüsselt nicht | `S`, Verschlüsselung Pflicht vor dem Anschluss (`B-536`) |
| Vektor-, Text-, Metadaten-, Relationsindex (Engine) | abgeleitet aus Records | nur RAM, Aufbau beim Öffnen (`contextra-engine/src/engine.rs:972`–`:1032`) | nicht persistent |
| Ableitungen (Zusammenfassungen) | eigene Dokumente | wie Dokumente | eigener DEK; Löschung widerruft auch ihn. `DerivedPolicy::Keep` ist eine Ausnahme im Beleg |
| Relationen (`_ctx.relations`, `derived_from`) | im Chunk-Record; nennt fremde `doc_key` | wie Records | `D` des tragenden Dokuments |
| `erasure/journal.log`, `journal.new` | Plan mit Manifestschlüsseln, also `doc_key` (`erasure/journal.rs:306`, `:565`) | **Klartext, auch im verschlüsselten Store** | `S`: unter Store-DEK versiegeln |
| `erasure/pending-delete.list`, `ledger.log` (Alt) | Dateinamen | Klartext | `O` |
| `quarantine/`, `wal.quarantine/`, `orphan/` | unveränderte Kopien beschädigter Dateien | Schutz der Quelldatei (`erasure/quarantine.rs:27`) | erbt; Bereinigung wie bisher |
| `staging/`, `.name.pid.n.tmp` | Vorstufen einer Zieldatei | Schutz der Zieldatei | erbt; Temp einer Klartextdatei darf es im verschlüsselten Store nicht geben |
| `segment-loss/` | leere Vermerke | — | `O` |
| `time_index.bin`, `PINS`, `quarantine.seen`, `LOCK`, `.dirlock`, `RESERVE` | Zeiten, Sequenzen, Dateinamen, Füllbytes | Klartext | `O` |
| `keys.hdr`, `keys/subjects*.kdb`, `install.key` | Schlüssel und DEK-Kennungen | v1; `kdb` unbenutzt | `K` |

**Bindung des Umschlags.** AAD: DEK-Kennung aus der `kdb`, Record-Art, `tenant ‖ col`. Generation, Slot und Datei fehlen, damit Verdichtung und Cutover (`lsm/ops/cutover.rs:190`–`:219`) das Chiffrat bytegleich mit demselben DEK kopieren. Nach dem Öffnen eines Chunks muss die aus `record.doc_key` berechnete Kennung die des DEK sein; bei Vektoren und URI muss `dek_id` die des Dokuments sein. Vertauschungen innerhalb eines Dokuments erkennt der Umschlag nicht; das leisten Frame- und Block-AAD.

**Inhalts-Hash.** `content_hash` ist heute ein ungeschlüsselter BLAKE3 über den Klartext (`contextra-engine/src/commit/prepare.rs:109`) und steht nur unter dem Store-DEK. Er wird mit dem Dokument-DEK geschlüsselt, sonst bleibt er nach dem Widerruf ein Orakel für vermutete Inhalte.

**Reichweite.** Ein Widerruf macht Text, Chunk-Metadaten, Relationen, URI, MIME und die primären Vektor-Records unlesbar, auch in alten Kopien der Datendateien. **Nicht** erfasst sind alle `S`-Stellen: `doc_key`, ACL-Labels, Zeiten, Terme und Vektorkopien in CSG2, HNSW und `IndexCache`. Für sie gilt nur die Bereinigung aktiver Dateien (`Purged`).

**`doc_key` darf die URI nicht sein.** Die Fassade nimmt heute die URI selbst als Schlüssel (`contextra/src/ingest.rs:384`); damit stünde sie trotz versiegeltem Manifest unter `S`. In Stores mit `SEALED_SINCE_GENESIS` bildet die Fassade den `doc_key` deshalb als MAC der URI mit dem Installationsschlüssel. Bestandsstores behalten ihre Schlüssel. Ein vom Aufrufer selbst gewählter `doc_key` bleibt lesbar; das nennt die API-Doku. `crypto_erased`, Beleg und Produkttexte nennen genau diesen Umfang.

**Wiederaufnahme.** Vor `revoke` steht dauerhaft fest, was die Bereinigung braucht: Manifestschlüssel, Slots, Ableitungskaskade (aus `derived_from`, nach dem Widerruf nicht mehr lesbar) und die DEK-Menge. Klartext-Marken werden nie gespeichert; nach einem Abbruch hinter dem Widerruf gilt `basis=seal` (`D-226`). Ein nicht öffenbarer Record wird beim Öffnen nur übersprungen, wenn er gegated ist; sonst ist er ein Fehler.

### 3. Reihenfolge, verwaiste DEKs, Sammelanlage, Obergrenze

**DEK vor Chiffrat.** `ensure_keys` kehrt erst zurück, wenn Blatt und Wurzel dauerhaft sind; erst danach wird versiegelt und der Commit eingereicht. Bei offener Rotation wartet der Schreiber oder erhält `Overloaded`.

**Verwaiste DEKs** (angelegt, Commit gescheitert oder abgebrochen) sammelt das Öffnen nach dem Replay, vor dem ersten Schreiber, mit einer gemeinsamen Rotation: jeder `KIND_DOCUMENT`-Eintrag ohne Quellenzeile, Record, Manifest, Absicht und offenen Auftrag. Fail-safe: Bei Quarantäne-, `orphan/`- oder `segment-loss/`-Inhalt, nicht sauberem `Health` oder nicht vollständig lesbarem Katalog wird nichts entfernt, weil sonst wiederherstellbare Daten verloren gingen.

**Kosten heute** (aus `subject_keys.rs:897`–`:948` abgeleitet, nicht gemessen), je neuem DEK:

| Ziel | Sync-Aufrufe | geschrieben |
| --- | --- | --- |
| Wurzel (die ersten 510) | 2 `fdatasync` (Wurzelplatz, alten Platz nullen) | 2 × 64 KiB |
| vorhandenes Blatt | 4 `fdatasync` (Blatt, Wurzel, beide alten Plätze nullen) | 4 × 64 KiB |
| neues Blatt | Datei- und Verzeichnis-Sync, 2 `fdatasync` der Wurzel | 128 KiB + 2 × 64 KiB |

Dazu kommen Rückleseprüfungen der ganzen 128-KiB-Dateien. `keys.hdr` wird nur bei Rotation geschrieben. Für 100.000 Dokumente einzeln: rund 399.000 Sync-Aufrufe und 24 GiB Schlüsselschreiblast.

**`ensure_keys(kind, &[id])`:** je betroffener Datei ein neuer Platz, eine Wurzel, dann alle alten Plätze nullen: `2k + 2` Sync-Aufrufe für `k` vorhandene Blätter. Bei `upsert_batch` (64 Dokumente) in der Regel 4 statt bis zu 256. Messung vorher und nachher gehört zu `B-308`. `revoke_many` mit einer Rotation gehört zu `AP5`.

**Lesen.** `load_cipher` liest je nicht gecachtem DEK eine ganze Blattdatei (`subject_keys.rs:1074`). Beim Aufbau der Indizes für 100.000 Dokumente wären das im ungünstigen Fall über 12 GiB. Nötig ist ein Sammelöffnen, das je Blatt einmal liest und entschlüsselt.

**Obergrenze** (`contextra-crypto/src/kdb.rs:20`–`:24`, `src/leaves.rs:110`): Wurzel 512 Einträge, davon Store-DEK und Signatur-Seed, also 510 DEKs; 509 Blätter je 1.021. Zusammen **520.199 DEKs** für Dokumente, Holds und Subjekte. Davon bleiben 1.021 für `Hold` reserviert, sodass **höchstens 519.178 Dokumente** je Store möglich sind. Das reicht für 100.000+ Dokumente mit rund fünffacher Reserve (bei 100.000: 98 Blätter, beim Öffnen 12,25 MiB Schlüsseldateien und 98 `fdatasync`; voll 64 MiB und 509). Für Bestände über rund 519.000 Dokumente reicht es **nicht**. Zurückgezogene, nicht gelöschte Dokumente zählen mit.

Vor der Grenze liefert `ensure_keys` `ContextraError::LimitExceeded` (bestehende Variante), ganz oder gar nicht, bevor etwas geschrieben ist. Heute ist es `InvalidInput` (`leaves.rs:113`).

### 4. Format und Altdaten

- Neue `incompat_flags` im `MANIFEST` v3: `DOC_DEK` (Records können versiegelt sein) und `SEALED_SINCE_GENESIS` (Store wurde damit angelegt). Unbekannte Bits lehnt der heutige Leser ab (`manifest/v3.rs:560`); `keys.hdr` v2 lehnt der v1-Weg ebenfalls ab. Beides ist mit Test zu belegen.
- Versiegelte Records und Vektoren bekommen das Versionsbyte `0x81`, Manifeste mit versiegelter URI und MIME `0x82`: `0x81` ist in `StagedOp::PutManifest` schon das vorbereitete Manifest, der Aktor unterscheidet dort am ersten Byte. Der Umschlag beginnt selbst mit 1 und wäre ohne eigenes Byte nicht von `CHUNK_RECORD_VERSION = 1` zu unterscheiden.
- In einem Store mit `SEALED_SINCE_GENESIS` ist ein unversiegelter Record ein Integritätsfehler, kein Rückfall.
- Bestandsstores werden nur ausdrücklich über `migrate_v1` übernommen (Abweichung aus Teilschritt 2, unten): Der alte DEK wird Store-DEK. Alte Records bleiben lesbar; neue Schreibvorgänge versiegeln. Ein solcher Store meldet **nie** `crypto_erased`, auch nicht für neue Dokumente. Wer die Zusage braucht, liest die Quellen in einen neuen Store ein.
- Die Flags werden erst gesetzt, wenn alle `D`-Stellen versiegelt werden (Teilschritt 8). Vorher darf kein Produktweg versiegeln.
- `B-304`, SSTable-Block-AAD: **bereits erledigt** (Format 6, Test `swapped_blocks_are_detected_since_v6`). Offen aus `B-304` bleibt im Formatschritt die Domänentrennung des WAL-Schlüssels (WAL nutzt den DEK unmittelbar); Rollback ganzer Dateien bleibt außerhalb dieses Schritts.

## Umsetzung

Je Teilschritt ein Auftrag. Alle zahlen auf `L-7` ein; kein Schritt allein erfüllt es (Widerruf und Proof: `AP5`). Prüfbefehl jeweils `tools/cc/iso.sh cargo test -p <crate> --locked <filter>` und beide `clippy`-Läufe für das Crate.

| # | Inhalt und Dateien | Roter Test zuerst | Rot-Probe | Kriterium, Prüfziel |
| --- | --- | --- | --- | --- |
| 1 | `ensure_keys`, `LimitExceeded`, Hold-Reserve, Einträge je Art aufzählen, Sammelöffnen. `contextra-crypto/src/{subject_keys,leaves}.rs` | Sync-Zählung für 64 DEKs; Grenze ohne Schreibzugriff; Absturz an jeder I/O | Wurzel vor den Blättern schreiben | `L-7`, `L-2`; `-p contextra-crypto subject_keys` |
| 2 | Store auf `SubjectKeyStore`: `keys.hdr` v2, `store_id` und `epoch_kek_id` im `MANIFEST`, offene Rotation verankern, `migrate_v1`, Passphrasenwechsel. `contextra-store/src/{lsm/recovery.rs,manifest/v3.rs}`, `contextra-engine/src/engine.rs`, `contextra/src/erase.rs` (erster Teil von `B-573`) | Bestand mit v1 öffnet nach Migration; Absturz je Schritt; alter Leser lehnt ab | Nullen vor dem `MANIFEST`-Schreiben | `L-7`, `L-2`, `L-6`; `-p contextra-store keys` |
| 3 | Versionsbytes, Codecs, Store-Fassade zum Versiegeln und Öffnen; noch ohne Schreiber. `contextra-store/src/record.rs`, neues Modul unter `lsm/` | Alter Dekodierer lehnt `0x81` ab; falscher DEK, fremde Collection, fremdes Dokument scheitern | Kennungsvergleich entfernen | `L-7`; `-p contextra-store record` |
| 4 | Alle Leser öffnen versiegelte Records: `apply/mod.rs`, `engine.rs`, `search/hydrate.rs`, `collection/{mod,purge,relations}.rs` | Versiegelter Bestand: `get`, Suche, Neustart, Replay, Cutover | Einen Leser auf `ChunkRecord::decode` zurücksetzen | `L-1`; `-p contextra-engine sealed` |
| 5 | Schreiber versiegeln Chunk, Vektor (neue `StagedOp`/`WalOp`-Variante), URI, MIME, geschlüsselten Hash; nur intern aktivierbar. `commit/prepare.rs`, `collection/mod.rs`, `ports`, `wal/mfw5.rs`, `lsm/actor.rs` | Nach dem Entfernen des DEK ist aus einer vorher gezogenen Datenkopie mit Store-DEK weder Kanarie-Text noch Vektor oder URI lesbar; Positivkontrolle mit DEK | Vektor unversiegelt schreiben | `L-7`, `L-1`, `L-3`; `-p contextra-engine sealed`, `-p contextra-store --features fault-injection --test fault` |
| 6 | `journal.log` und HNSW-Snapshot unter Store-DEK, WAL-Domänentrennung (`B-596`, `B-304`). `erasure/journal.rs`, `lsm/ops/compaction.rs`, `wal/mfw5.rs` | `encrypted_index_snapshot_is_not_stored_in_plaintext` aktivieren; Bytesuche nach `doc_key` im Journal | Versiegelung abschalten | `L-3`; `-p contextra-store --features fault-injection --test fault` |
| 7 | Verwaiste DEKs einsammeln. `lsm/recovery.rs` | Absturz zwischen `ensure_keys` und Commit, danach Anzahl wie vorher; mit Quarantäne bleibt alles | Sammeln vor dem Replay | `L-7`, `L-2`; `-p contextra-store orphan` |
| 8 | Aktivierung: Flags setzen, neue Stores versiegeln, `CryptoErased` bleibt bis `AP5` `CapabilityUnsupported`. `lsm/recovery.rs`, `manifest/v3.rs`, `contextra/src/{builder,ingest,erase}.rs` (`doc_key` als MAC, `verify_erased` leitet ihn gleich ab) | Neuer Store trägt beide Flags, migrierter nur `DOC_DEK`; unversiegelter Record im neuen Store ist ein Fehler; die URI-Kanarie steht in keinem Schlüssel; Ingest-Messung | `SEALED_SINCE_GENESIS` auch beim Migrieren setzen | `L-7`; Workspace-Gate |

### Teilschritt 2: Stand und Abweichung (2026-12-24)

**Umgesetzt** (`contextra-store/src/lsm/keys.rs`): Ein neuer verschlüsselter Store legt `keys.hdr` v2 und `keys/subjects.kdb` an, sein Store-DEK verschlüsselt Dateien und WAL. Das `MANIFEST` v3 trägt `store_id` und `epoch_kek_id`; eine offene Rotation wird beim Öffnen und im Passphrasenwechsel zuerst dort verankert, erst dann wird der alte Platz genullt. Die KDF-Kosten folgen dem Profil. Es gibt keine neuen `MANIFEST`-Flags: Ältere Programmstände lehnen den Store an `keys.hdr` ab (Test `alter_leser_und_oeffnen_ohne_passphrase_lehnen_ab`).

**Abweichung:** Bestandsstores mit `keys.hdr` v1 werden beim Öffnen **nicht** migriert. Sie öffnen unverändert, auch der Passphrasenwechsel bleibt v1. `migrate_v1` ist nur an `LsmStorage::migrate_keys_v1` angebunden, das kein Produktweg aufruft. Grund: Die Übernahme ist nicht umkehrbar (ältere Programmstände öffnen den Store danach nicht mehr, und `keys/subjects.kdb` wird zum neuen Totalverlustpfad), und der Sicherungs- und Wiederherstellweg ist nicht entschieden („Offen für den Besitzer“ Nr. 3). Ein `keys.hdr` v1 neben einem `MANIFEST` mit Epoche wird als zurückgespielt abgelehnt. Folge für Teilschritt 8: Ein nicht übernommener Bestand hat keine Registratur, kann also weder `DOC_DEK` tragen noch Dokumente versiegeln.

### Teilschritt 3: Stand (2026-12-24)

**Umgesetzt**, ohne produktiven Schreiber oder Leser: Codecs in `contextra-store/src/record.rs` (`decode_sealed_value`, `SealedDocumentManifest`), Fassade in `src/lsm/doc_keys.rs` (`LsmStorage::ensure_document_keys`, `with_document_crypto` mit `DocumentCrypto`). In `contextra-crypto` neu: `SubjectKeyStore::id_of` (Kennung zur `dek_id` des Umschlagkopfs, ohne I/O) und `store_id`.

Format: Kennung `BLAKE3("CTX-DOC-DEK-V1" ‖ store_id ‖ tenant:u64le ‖ col:u32le ‖ doc_key)[..16]`; in der AAD ist sie das Feld der Subjektkennung, der logische Schlüssel ist `tenant:u64le ‖ col:u32le`, die Record-Art 1 = Chunk, 2 = Vektor, 3 = URI und MIME (`len:u16 ‖ uri ‖ len:u16 ‖ mime`). `pages` bleibt unversiegelt.

**Offen für Teilschritt 5:** Das vorbereitete Manifest mit versiegelter Quelle braucht ein drittes Versionsbyte samt Auflösung im Aktor; der geschlüsselte `content_hash` ist noch nicht gebaut. **Für Teilschritt 4:** `DocumentCrypto` öffnet je Record einzeln; der Indexaufbau über mehr Dokumente, als der Cipher-Cache fasst (1.024), braucht Sammelöffnen je Blatt (`with_ciphers`).

### Teilschritt 8: Stand (2026-12-25, `B-772`)

Neue verschlüsselte Stores tragen `DOC_DEK` und `SEALED_SINCE_GENESIS`, übernommene nur `DOC_DEK`; ein neuer Store lehnt unversiegelte Schreibvorgänge ab (`record_versiegelt.rs`). Die Fassade leitet `doc_key` aus der URI über `CollectionHandle::derive_uri_doc_key` ab (MAC); vom Aufrufer gewählte Schlüssel bleiben (`B-763`), `erase` und `verify_erased` suchen beide Formen (`ps_loeschen.rs`). **Offen:** Ingest-Messung; die Rot-Probe „Flag auch beim Migrieren“ wurde nicht gefahren.

## Offene Risiken

- **Neuer Totalverlustpfad.** Heute genügen `keys.hdr` und Passphrase. Danach vernichtet der Verlust von `keys/subjects.kdb` den Store, der Verlust eines Blatts alle 1.021 Dokumente darin, und das Öffnen scheitert ganz. Schlüsseldateien haben zwei Plätze, aber keine zweite Datei.
- **Sicherungen.** `check_anchor` (`subject_keys.rs:387`) verlangt, dass `keys.hdr` dem `MANIFEST` höchstens um eins voraus ist. Nach zwei Widerrufen öffnet eine ältere Datensicherung mit den aktuellen Schlüsseln nicht mehr. Eine Sicherung samt `keys/` und Passphrase hebt umgekehrt jeden späteren Widerruf für sie auf. Vor `AP5` braucht es einen beschriebenen Sicherungs- und Wiederherstellweg.
- Aufruf von `ensure_keys` während einer offenen Rotation staut den Ingest.
- Leselatenz und Öffnungszeit mit vielen Blättern sind ungemessen (`L-9`, `AB-6`).
- Der Speichertresor ist je Prozess auf 512 KiB begrenzt; die Sammelanlage darf nie mehr als zwei Blatttabellen zugleich halten.
- 81 Byte je Umschlag zählen gegen `MAX_RECORD_BYTES`.

## Offen für den Besitzer

1. **Reichweite der Kryptolöschung.** Die Fassung „vorher kopierte Datendateien sind mit dem aktuellen Schlüsselmedium nicht entschlüsselbar“ (`BACKLOG.md`, `AP5`) ist mit `D-203` (geteilte Indizes unter Store-DEK) **nicht erfüllbar**: `doc_key`, Terme und Vektorkopien bleiben in alten Kopien lesbar. Empfohlen: die enge Zusage aus Nr. 2 („Reichweite“). `L-7` selbst bleibt damit erfüllbar.
2. **Bestandsstores** erhalten nie `crypto_erased`. Empfohlen: annehmen.
3. **Sicherung und Wiederherstellung** (Risiken oben). Ohne Festlegung sind Bestandsdaten nach `AP5` bei einer Wiederherstellung gefährdet.
4. Reichen 519.178 Dokumente je Store für 1.0? Mehr braucht ein neues Schlüsselformat.

## Abnahme

Die Tests der Teilschritte mit belegter Rot-Probe; Messung der Sync-Aufrufe und der Ingest-Zeit vorher und nachher (`B-308`); Bytesuche und Entschlüsselungsversuch an einer vor dem Widerruf kopierten Datenmenge mit Positivkontrolle (`AP5`).
