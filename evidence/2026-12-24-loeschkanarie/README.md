# Löschkanarien-Versuch: eigener Store gegen SQLite als KV (`D-225`)

## Stand und Umgebung

- **Gemessener Commit:** `99dc2cab4d7f1e2458af0a82c06d7720638956bf` (enthält `d19d4ec53`/`B-594` und `8d20f00f7`/`B-595`), Abzug per `git archive`. Das Werkzeug (`tools/storebench/src/canary.rs`) kam aus dem Arbeitsbaum; nach der Messung wurden nur Clippy-Befunde ohne Verhaltensänderung behoben.
- **Hardware:** AMD Ryzen 5 3500U (8 Threads), rund 10 GiB RAM, ext4 auf NVMe, Linux 7.3.3-1-liquorix-amd64.
- **Software:** Rust 1.89.0, Profil `release`, SQLite 3.54.1 (`libsqlite3-sys` 0.39.1, gebündelt), strace 6.13.

## Befehle

```sh
git archive 99dc2cab4 | tar -x -C target/canary/src
cd target/canary/src
CARGO_TARGET_DIR=../t tools/cc/iso.sh cargo build --release --locked --manifest-path tools/storebench/Cargo.toml
tools/cc/iso.sh ../t/release/storebench canary-run ../run/voll 5000 120
```

(Gestartet wurde das Binary über ein kleines Skript, damit `iso.sh` den Lauf nicht als Zeitmessung allein stellt.)

## Aufbau

- 10.000 Hintergrunddokumente (je rund 1,3 KB Text, Vektor mit 16 Werten), dazwischen die Kanarie und später ihre Überschreibung, dazu eine nie gelöschte Kontrolle.
- Marken: Text und Metadatum beider Fassungen, ihre Analyzer-Terme, Schlüssel, URI, Vektor in Fenstern zu vier Werten.
- **Eigener Store:** Fassade, `delete_source`; nach dem Abbruch `resume_erasures`, `verify_erased`, Beleg nach Schlüssel und, ohne `Purged`-Beleg, erneutes Löschen.
- **SQLite:** eine Tabelle `kv(key, value) WITHOUT ROWID`, `WAL`, `synchronous=FULL`, `secure_delete=ON`, `temp_store=MEMORY`; alle Fassungen samt Term- und URI-Schlüsseln in einer Transaktion mit Merker, `wal_checkpoint(TRUNCATE)`, Merker entfernen. Kein FTS5. Verschlüsselt: Werte mit einem ChaCha-Schlüsselstrom (Stellvertreter ohne Echtheitsschutz), Schlüssel im Klartext.
- **Abbruch:** eigener Löschprozess, `strace -e inject=<Syscall>:signal=SIGKILL:when=n -P <Datei>`, in einem eigenen PID-Namensraum, damit Temp-Namen gleich bleiben. Danach Neustart und Bytesuche über alle Dateien des Falls samt `TMPDIR`.

## Ergebnis

| Variante | Abbruchfälle (getötet) | Abdeckung | Läufe mit Treffern | falsches `Purged` | ohne jede `Purged`-Meldung |
| --- | --- | --- | --- | --- | --- |
| SQLite, Klartext | 52 (52) | alle 52 Punkte, 11 von 11 Stellen | 0 | 0 | 0 (siehe Grenze 3) |
| SQLite, verschlüsselt | 52 (52) | alle 52 Punkte, 11 von 11 Stellen | 0 | 0 | 0 (siehe Grenze 3) |
| eigener Store, Klartext | 120 (120) | 120 von 5.839 Punkten, 33 von 33 Stellen | 0 | 0 | 105 |
| eigener Store, verschlüsselt | 120 (119) | 120 von 5.843 Punkten, 33 von 33 Stellen | 0 | 0 | 110 |

Die Zeilen in `summary.txt` zählen zusätzlich den Lauf ohne Abbruch (`faelle`, `getoetet`, `punkte`). Keine Fehler beim Neustart, die Kontrolle war in jedem Fall vorhanden.

- **Kontrollprobe (Klartext):** Vor dem Löschen wurden bei beiden Seiten Text, Metadatum, Vektor beider Fassungen, Schlüssel und URI gefunden. Nicht gefunden (und damit ohne Aussage) wurden die kleingeschriebenen Formen von Metadatum, Schlüssel und URI.
- **Ohne Beleg (eigener Store):** Nach einem Abbruch zwischen Löschlauf und Plattenscan bleibt der Beleg `Unscanned` (`verify_erased` sagt nie `Purged`). Erneutes `delete_source` meldet `NotFound`; `erase(key)` meldet meist `Purged`, der Beleg bleibt `Unscanned`. Verschlüsselt ist ein `Purged`-Beleg bauartbedingt nicht erreichbar, während `delete_source` `stage=Purged` meldet (`B-762`). Die Spalte zählt Fälle, in denen weder ein Löschbericht noch ein Beleg `Purged` sagte; verschlüsselt gibt es in keinem Fall einen Beleg.
- **`verify_erased` nach Quelle:** meldet nach dem Löschen `Unknown`, wenn der Dokumentschlüssel nicht aus der URI abgeleitet ist (`B-763`).

### Kosten einer Einzellöschung (Lauf ohne Abbruch, ein Wert je Variante)

| Variante | geschriebene Bytes (`/proc/self/io`) | Bestand | Dauer |
| --- | --- | --- | --- |
| SQLite, Klartext / verschlüsselt | 0,61 / 0,48 MB | 88 MB | 53 / 46 ms |
| eigener Store, Klartext / verschlüsselt | 44 / 51 MB | 28 MB | 4,9 / 4,5 s |

Die Dauern sind nur Anhaltswerte (CPU-Quote 200 %, `nice`, fremde Läufe parallel, unter `strace`).

## Urteil nach dem Abbruchkriterium aus `D-225`

Keine Variante hatte einen Treffer nach dem Fortsetzen oder ein falsches `Purged`. **Beide bestehen; damit entscheidet der Aufwand, und der eigene Kern bleibt.** `D-211` wird nicht neu entschieden. Der eigene Store ist dabei nicht „besser“: Er liefert nach den meisten Abbrüchen keinen Beleg und schreibt je Löschung ein Vielfaches.

## Grenzen (ungeprüft)

1. Eigener Store verschlüsselt: Die Bytesuche fand vor dem Löschen nichts. Sie zeigt nur, dass kein Klartext entsteht, nicht, dass der Chiffretext entfernt ist. Bei SQLite verschlüsselt galt die Probe nur für die Schlüssel (Terme, URI, Dokumentschlüssel); Chiffretext der Werte wurde nicht gesucht.
2. Eigener Store: nur 120 der rund 5.840 Abbruchpunkte. `strace` zählt je Thread, ein Abbruch kann ein anderes Vorkommen derselben Stelle treffen.
3. SQLite hat keine eigene Belegschicht; „`Purged`“ heißt dort nur: Commit und Checkpoint sind durch. Belege, Fristen, Schlüssel je Subjekt und Textindex wären in beiden Fällen eigene Arbeit.
4. `SIGKILL` ist kein Stromausfall. Freie Blöcke des Dateisystems, FTL und Snapshots sind nicht geprüft (`SPEC §9.2` Nr. 7).
5. `get_at_seq` ist im SQLite-Adapter nicht gebaut; der KV-Zuschnitt umfasst rund 130 Zeilen (`impl KvStore`) ohne die Verträge der `StorageEngine`.
6. Eine Löschung, ein Korpus, kein Vektor- oder Textindex auf SQLite-Seite, keine nebenläufigen Schreiber oder Leser.

## Vorläufer

Ein Lauf am Stand `d19d4ec53` mit denselben Parametern hatte ebenfalls in keiner Variante Treffer (`summary-d19d4ec53.txt`; dort 37 Schreibstellen, noch mit Vektorsegmenten).

## Dateien

- `summary.txt`: Zählwerte je Variante.
- `{kv,own}-{false,true}.json`: je Fall Abbruchpunkt, Zustände und Treffer (`false` Klartext, `true` verschlüsselt).
