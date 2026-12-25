# Betriebsanleitung Löschung

> Beschreibend (Rang 6). Verbindlich sind [`SPEC §9.2`](SPEC.md) und `§9.2.1`; offene Arbeit steht in [`BACKLOG.md`](../BACKLOG.md). Diese Anleitung ist keine Rechtsberatung und sagt **keine DSGVO-Konformität** zu. Ein externes Audit liegt nicht vor.
>
> **Stand 2026-12-24, vor 1.0.** Die Löschkriterien `L-1` bis `L-9` sind nicht vollständig nachgewiesen. „Ist“ heißt: am Code nachgelesen (Datei:Zeile), nicht in jedem Fall ausgeführt. Zeilennummern gelten für diesen Stand.

## 1. Was eine Löschung heute tut (Ist)

| Aufruf | Wirkung | Beleg |
| --- | --- | --- |
| `contextra erase <QUELLE>` (`--stage purged`, Standard), `Contextra::delete_source`, `Contextra::erase_batch`, MCP `contextra_erase` | Entfernt die Quelle aus den aktiven Dateien im `data_dir` und durchsucht bei Klartextspeicher stichprobenartig nach ihr | `crates/contextra/src/erase.rs:1-8` |
| `contextra delete <QUELLE>` | 0.x-Schreibweise: entfernt ebenfalls physisch | `crates/contextra-cli/src/commands.rs:120-134` |
| `erase --stage retired`, MCP `contextra_delete` | Nur Ausblenden; die Bytes bleiben bis zu einem Löschlauf oder `purge` | `crates/contextra/src/erase.rs:65-66` |
| `contextra purge`, `Contextra::purge` | Entfernt alle zurückgezogenen Quellen und überschriebenen Fassungen | `crates/contextra/src/lib.rs:381-386`, `crates/contextra-cli/src/commands.rs:259` |
| `erase --resume`, `Contextra::resume_erasures` | Setzt angenommene, offene Löschungen fort; ein geöffneter Prozess tut das auch selbst | `crates/contextra-engine/src/engine.rs:379` |
| `contextra verify-erased <QUELLE>` | Prüft Löschbeleg und Bestand: Exit `0` belegt, `3` unbekannt, `7` vorhanden oder offen | `crates/contextra-cli/src/commands.rs:322-326` |

Die MCP-Löschwerkzeuge sind nur in `contextra mcp --allow-write --allow-erase` einschaltbar (`crates/contextra-cli/src/mcp.rs:49`), nicht im Binary `contextra-mcp-server`.

**Was ein Nachweis sagt:**

- `basis=content_scan`: Siegel des Löschkerns und Stichprobe auf der Platte. `disk_check=sample_clean` heißt nur: Fenster von höchstens 64 Byte aus Anfang, Mitte und Ende wurden nicht gefunden (`crates/contextra/src/erase.rs:40-55`, `B-760`).
- `basis=seal`: nur das Siegel. Das ist im verschlüsselten Store der Regelfall, ebenso nach einem Abbruch vor der Bytesuche (`D-226`).
- `verify-erased --bytes <FOLGE>` (`scan_bytes`) ist eine reine Bytesuche und **kein** Löschnachweis.
- `exceptions` nennt, was das Siegel nicht abdeckt, etwa gepinnte Lese-Snapshots oder Hardlinks. „unbekannt“ heißt nicht „keine“.

## 2. Was sie nicht tut (Ist)

- **Keine Kryptolöschung.** `--stage crypto_erased` wird abgelehnt (`crates/contextra-cli/src/commands.rs:181-187`). Neue verschlüsselte Stores führen zwar eine Schlüsselregistratur, aber nur für den Store-Schlüssel; Schlüssel je Dokument werden nicht angelegt und nichts wird widerrufen (`crates/contextra-store/src/lsm/keys.rs:1-10`, `B-573`, `D-229`).
- **Kein signierter Löschbeleg im Produkt.** `DeletionProofV4` existiert nur in `contextra-crypto`; Store, Engine, Fassade und CLI erzeugen und prüfen keinen (`rg sign_deletion_proof crates`).
- **Kein Legal Hold.** Es gibt den Status `Restricted` als Typ, aber keinen Aufruf, der eine Sperre setzt. Wer aufbewahren muss, darf nicht löschen lassen; auch der Fristlauf kennt keine Ausnahme.
- **Keine Löschung einer Collection.** MCP `contextra_drop_collection` meldet „nicht unterstützt“ (`crates/contextra-mcp/src/tools_crud.rs:95-99`).
- **Keine Suche nach Personen** (Abschnitt 4.2) und kein Export.
- **Nicht durchgehend absturzgeprüft.** Offene Aufträge werden fortgesetzt, aber die Abnahme gegen das Release-Binary mit `SIGKILL` ist noch nicht vollständig grün (`B-1003`, `B-1004`).

## 3. Garantiegrenze (`SPEC §9.2` Nr. 7)

Die Byte-Prüfung gilt **ausschließlich für aktive Dateien im `data_dir`**. Nicht erfasst sind Dateisystem-Journale, Copy-on-Write-Snapshots, SSD-/eMMC-Reserveblöcke (Wear-Leveling/FTL), Swap, Core-Dumps, Prozessspeicher bis zur Freigabe, externe Sicherungen und Checkpoints sowie Caches externer Inferenzdienste. Auch im `data_dir` ist die Prüfung eine Stichprobe (Abschnitt 1).

## 4. Pflichten des Betreibers

### 4.1 Fristlauf einplanen

Die Bibliothek hat keinen eigenen Takt für zurückgezogene Quellen. Die Frist (7 Tage, `PurgeDeadline::Regulated` 24 h) hält sie nur ein, wenn `PurgeSchedule::run_if_due` mindestens im Abstand der halben Frist aufgerufen wird; die Uhr muss die des Stores sein (`crates/contextra/src/purge_schedule.rs:1-11`, `B-761`).

- Eigene Anwendung: Scheduler mit `PurgeSchedule` betreiben.
- `contextra mcp` und `contextra-mcp-server` rufen ihn selbst, solange sie laufen (`crates/contextra-mcp/src/server.rs:112-122`).
- CLI: nur `ingest`, `search`, `delete` und `erase` prüfen die Frist beiläufig (`crates/contextra-cli/src/commands.rs:47,90,110,134,224`). Ohne Dauerprozess `contextra purge` zeitgesteuert starten, mit Abstand zur Frist.
- CLI und MCP rechnen fest mit 7 Tagen; 24 h sind dort nicht wählbar (`B-812`).
- Läuft kein Prozess, gibt es keine Zusage; der nächste Aufruf holt nach.

Unabhängig davon verdichtet ein geöffneter Store eigene Grabsteine und Altfassungen zur Frist. Das ersetzt den Fristlauf nicht; bekannte Reste: `B-599`, `B-761`.

### 4.2 Zuordnung Person → Quelle

Gelöscht wird nach Quelle oder Dokumentschlüssel. Welche Quellen eine Person betreffen, auch beiläufig erwähnt, muss die Host-Anwendung selbst führen (`B-766`). Ein Dokument mit eigenem Schlüssel findet `verify-erased` nur über diesen Schlüssel, nicht über die Quelle (`B-763`). Die Originaldateien außerhalb des `data_dir` löscht Contextra nicht.

### 4.3 Sicherungen, Schlüssel, Wiederherstellung

- `keys.hdr` und `keys/subjects.kdb` liegen **im** `data_dir`. Eine Kopie des Verzeichnisses enthält sie mit; wer die Passphrase oder Schlüsseldatei hat, liest auch später gelöschte Daten aus der Kopie.
- Schlüsseldatei oder Passphrase getrennt von den Sicherungen aufbewahren. Eine Schlüsseldatei im `data_dir` wird abgelehnt; dasselbe Gerät löst in CLI und MCP nur eine Warnung aus (`crates/contextra-crypto/src/provider.rs:180-194`, `crates/contextra-mcp/src/key_source.rs:83-86`). Ohne Schlüsselquelle speichert Contextra im Klartext.
- Weil es keine Kryptolöschung gibt, macht die Trennung eine alte Sicherung **nicht** unlesbar. Eine Aufbewahrungs- und Löschregel für Sicherungen ist nötig.
- **Nach jeder Wiederherstellung** sind spätere Löschungen rückgängig. Einen automatischen Nachlauf gibt es nicht (das in `SPEC §9.2` genannte `ErasureLedger` ist Soll). Der Betreiber führt außerhalb des `data_dir` eine Liste gelöschter Quellen, löscht sie vor der Freigabe erneut und prüft mit `verify-erased`.
- Für die Sicherung der Schlüsselregistratur gibt es noch keinen festgelegten Weg (`D-229`).

### 4.4 System

- **Swap, Core-Dumps, Ruhezustand:** abschalten oder verschlüsseln. Besonders geschützt sind nur Seiten des Schlüsseltresors (`crates/contextra-sys/src/vault.rs:4`), nicht Klartexte und Indizes im Prozessspeicher.
- **Copy-on-Write (btrfs, ZFS u. a.):** Die Fassade öffnet solche Dateisysteme; die Ablehnung ist abgeschaltet (`crates/contextra-store/src/lsm/config.rs:128`, `recovery.rs:354`). Snapshots selbst verwalten oder ein anderes Dateisystem wählen.
- **Festplattenverschlüsselung (FDE)** für Daten-, Swap- und Sicherungsträger. Sie schützt gegen Verlust des Geräts, entfernt aber nichts.
- **Hardlinks:** keine Hardlink-Sicherungen (etwa `cp -al`) des `data_dir`. Entfernt wird nur der eigene Name; das steht als Ausnahme im Beleg (`crates/contextra-store/src/erasure/mod.rs:1479-1484`). `erase`, `delete`, `purge`, `erase --resume` und `verify-erased` enden dann mit `7` (`D-230`); `verify-erased` bleibt für diese Quelle bei `7`.

### 4.5 Externe Inferenzdienste

Ist ein Embedder konfiguriert, erhält er Textabschnitte und Suchanfragen. Contextra löscht dort nichts: Logs und Caches des Dienstes sind gesondert zu regeln. Entfernte Endpunkte brauchen in der CLI `CONTEXTRA_ALLOW_REMOTE_ENDPOINT`.

### 4.6 Abgeleitete Dokumente (`DerivedPolicy`)

Vorgabe ist `Reject`: Die Löschung wird abgewiesen, solange Ableitungen bestehen. `Cascade` (`--cascade`) löscht sie mit, `Keep` (`--keep-derived`) behält sie, ohne gesonderte Bestätigung (`B-765`). `Keep` nur, wenn die Ableitung keinen Personenbezug trägt oder eine eigene Rechtsgrundlage hat; das prüft der Betreiber. Erkannt werden nur Ableitungen, die als solche (`derived_from`) eingetragen sind (`crates/contextra-engine/src/collection/relations.rs:469`). Eine ohne diesen Eintrag gespeicherte Zusammenfassung bleibt liegen.

## 5. Alarme

| Signal | Bedeutung und Reaktion |
| --- | --- |
| Exit `7` von `erase`, `purge`, `verify-erased` | Reste, offen oder nicht belegt: Löschung **nicht** als erledigt melden |
| `stage` `purging` trotz `occurrences` 0, `disk_check` `not_possible:…` (Klartextspeicher) | Nach einer Quelle konnte nicht gesucht werden (Text geteilt, zu kurz oder unbestätigt). Nicht als erledigt melden; `verify-erased` je Quelle zeigt den Beleg (`B-862`) |
| `stage` nicht `purged` (auch leer), `disk_check` nicht `sample_clean`, `basis=seal` | Ergebnis und Grundlage prüfen und mit festhalten |
| `contextra doctor`: `open_erasures`, `pending_documents`, `outstanding_files`, `stuck_documents` ungleich 0 | Offene Löschung; `erase --resume`. `stuck_documents` braucht Eingriff |
| `contextra doctor`: `oldest_retired_at_ms` älter als die Frist, `retired_age_unknown` über 0 | Fristlauf fehlt. `doctor` endet dann mit `7` (`D-230`, `crates/contextra-cli/src/commands.rs`, `doctor_exit`) |
| MCP `contextra_erase_status`: `purge_error` | Fristlauf des Servers gescheitert |
| Log „Löschfrist überschritten: …“ (CLI), „Löschfrist: Bereinigung gescheitert“ (MCP) | wie oben |

`contextra doctor` öffnet den Store und kann nicht neben einem laufenden Server arbeiten (Verzeichnissperre, Exit `4`).

## 6. Soll (nicht zugesagt, nicht verfügbar)

Kryptolöschung je Dokument, signierter und extern prüfbarer Löschbeleg, Legal Hold, Löschung ganzer Collections, Profilwahl für 24 h, konfigurierbare Aufbewahrung der Löschbelege (`B-764`) und Löschnachlauf nach Wiederherstellung. Stand: [`BACKLOG.md`](../BACKLOG.md), Abschnitt „Löschkette“.
