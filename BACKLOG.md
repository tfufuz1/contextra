# Contextra – Backlog

Offene Arbeit steht genau einmal (`D-194`): in der `BACKLOG.md` des Crates, das geändert wird. Diese Datei enthält nur Regeln, Verträge über mehrere Crates und Arbeit ohne Crate.

Überblick über alles, was jetzt begonnen werden kann: `python3 tools/backlog.py` (ein Crate: `python3 tools/backlog.py contextra-store`).

## Regeln

1. **Auswahl:** höchste Priorität zuerst, nur Einträge ohne offene Einträge unter „Wartet auf“. Eine Kennung, die in keinem Backlog mehr steht, ist erledigt.
2. **Prioritäten:** **Zuerst die Löschkette** (Abschnitt unten, `D-224`), vor allen anderen P0- und P1-Arbeiten. Danach P0 Datenverlust oder Sicherheitslücke, P1 Fehler und Nachweise am vorhandenen Kern, P2 Pflicht für 1.0, P3 zurückgestellt ohne Zusage (früher Release 1.1), P4 Pflege ohne Termin.
3. **Vor der Arbeit** den Befund am Code prüfen. Ist er schon behoben, Zeile entfernen und enden.
4. **Erledigt:** Zeile im selben Commit entfernen, Commit-Nachricht nennt die Kennung. Teilweise erledigt: Zeile auf den Rest kürzen.
5. **Neuer Befund:** in die Datei des Crates eintragen, in dem die Ursache liegt, mit Datei, rotem Test und Evidenzklasse. Kennung: nächste freie aus dem Bereich dieses Crates.
6. **Evidenz:** **Verifiziert**, **Statisch geprüft**, **Soll** oder **Ungeprüft**. Nicht Prüfbares (Windows, macOS, R1) bleibt **Ungeprüft**.

## Löschkette (oberste Priorität, `D-224`)

Release-Gate ist `SPEC §10` A-9 mit den Kriterien `L-1` bis `L-9` aus `SPEC §9.2.1`: keine Reste, verschlüsselt und unverschlüsselt, auch nach Absturz, und nie Erfolg ohne Nachweis. Reihenfolge nach dem Audit am Stand `a183a5d01`; die Arbeit selbst steht im Backlog des Crates.

| Befund | Inhalt | Stand | Kriterium |
| --- | --- | --- | --- |
| F1 | **Kritisch:** `Purged` scheitert im verschlüsselten Store. | Löschlauf erledigt (`d19d4ec53`), Beleg verschlüsselt und nach Abbruch erreichbar (`D-226`, `basis=seal`); Rest `B-762` | `L-1`, `L-2` |
| F2 | Löschfrist (`INV-DELETE-5`). | Frist ab Retire-Commit über Neustarts mit simulierter Uhr belegt (`D-227`); Reste `B-761`, `B-812`, Grabsteine `B-593` | `L-4` |
| F3 | Crypto-Shred und `DeletionProof` v4 am Store anschließen. | Kern + Engine + Fassade + CLI `verify-proof` umgesetzt (`AP5`, `B-573`); `AP4`-Hold-Kopplung & `--stage crypto-erased`-Durchreichung offen | `L-7` |
| F4 | Verschlüsselung in CLI und MCP. | geschrieben, **Ungeprüft** | `L-6` |
| F5 | Reste in `segment-loss/`. | erledigt (`65995cb71`) | `L-3` |
| F6 | Plattenprüfung ist nur eine Stichprobe. | offen (`B-760`) | `L-3`, `L-5` |
| F7 | `LegalHold` und `drop_collection`. | `drop_collection` & `erase_tenant` in Store/Engine umgesetzt (`AP6`); `LegalHold` (`AP4`) & Fassade/CLI/MCP-Anbindung offen | `L-8` |

Zum Abschluss: E2E-Abnahme `B-1003` gegen das Release-Binary (`L-9`).

Befunde aus der CI zu `2b8b1bdb8` (Lauf `51743666288`, 2026-12-25), die in die Löschkette gehören und noch nicht behoben sind:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-769` | P1 | **Windows: `erase` und `verify-erased` bei geöffneter Datenbank: behoben 2026-12-25 (`4c34c5d51`).** Die Byte-Scans öffnen leere Sperrdateien (`.dirlock`, `LOCK`) nicht mehr. Offen: Windows-CI-Lauf; `contextra-cli/tests/erase_batch.rs` schreibt Text nach `.dirlock` und wird dort voraussichtlich mit Exit 1 statt 7 scheitern. | — | CI zu `2b8b1bdb8` | Verifiziert |
| `B-770` | P1 | **Flatternder Store-Differentialtest und HNSW-Tests (`edaf5554d`, `bd609eff3`):** Testfehler behoben, Differentialtest 10/10 grün. Offen: die Ursache des einmaligen `No such file or directory` aus der CI ist nicht nachgestellt. | — | CI zu `2b8b1bdb8` | Ungeprüft |
| `B-771` | P2 | **Weitere rote Tests auf Windows: behoben 2026-12-25 (bis `d2015065d`)**, u. a. erkannte `CrashVfs` Windows-Wurzeln nicht. Offen: Windows-CI-Lauf; Miri an `parking_lot_core 0.9.12`. | — | CI zu `2b8b1bdb8` | Statisch geprüft |
| `B-772` | P0 | **Bau von `main` (`e2119e242`) repariert und die abgebrochene Aktivierung (`AP3` Teilschritt 8) fertiggestellt, 2026-12-25:** `B-599` verdrahtet; `fmt` und `wal_altsegment_0x01_…` behoben (fester Commit-Zeitstempel von 2023 machte die eingespielte MemTable überfällig); die Fassade bildet `doc_key` wieder wie der Store (MAC); Tests, die auf Store-Ebene Klartext schreiben, laufen auf einem übernommenen Bestand (`tests/support/bestand.rs`), weil ein neuer verschlüsselter Store sie nach `D-229` ablehnt. Verifiziert lokal unter Linux: `contextra-store` (`fault-injection`: `lib`, `core`, `fault`, `differential`, `sync_facade`, `txn`), `contextra-engine`, `contextra`, `clippy -D warnings` workspaceweit, Zero-Panic-Gate. Offen: CI ungeprüft; nur macOS rot `proc_resource_leaks` und `hnsw_build_runs_without_tokio_runtime`; Ingest-Messung zu Teilschritt 8 nicht gemacht; `AP7` wurde in der abgebrochenen Sitzung nicht begonnen. Offen: CI-Lauf; verschlüsselte Store-Tests laufen auf einem übernommenen Bestand und decken den strengen neuen Store nicht ab (Umstellung auf versiegeltes Schreiben). | — | CI zu `e2119e242` | Verifiziert |

## Abgebrochene Prüfwelle 2026-12-26 (Produktionsreife je Crate): hier weitermachen

Auf Wunsch des Besitzers wurden alle Agenten gestoppt. Vorgabe für die Fortsetzung: Jeder Agent schließt seine Aufgaben vollständig ab; jeder Befund steht im Crate-Backlog erledigt (Hash, Test) oder offen mit Grund.

**In `main` integriert und je Crate geprüft:** `contextra-text` (`d4d351dfe`), `contextra-types` (`08df506ad`), `contextra-sys` (`04c042990`). Ein Workspace-Abschluss-Gate über den Gesamtstand lief nicht.

**Nicht in `main`** (Worktrees `../contextra-wt/prod-<name>`; der letzte Commit `WIP …` ist ungeprüft):

| Zweig | Spitze | Stand |
| --- | --- | --- |
| `wt/prod-crypto` | `30d4400bd` | B-311, B-315 bis B-318 und B-320 samt Benches und Tests sind committet. Der Prüflauf wurde abgebrochen, ein Abschlussbericht fehlt: als ungeprüft behandeln. Vor dem Merge alle Läufe einschließlich store und engine wiederholen. |
| `wt/prod-simd` | `bc46df5e2` | Code für B-255 bis B-261 geschrieben (nur rustfmt). |
| `wt/prod-vector` | `7f2a1403e` | Code für B-376 bis B-380 geschrieben (nur rustfmt). |
| `wt/prod-testkit` | `bd9520850` | Code für B-906 bis B-912 geschrieben (nur rustfmt). FaultVfs/CrashVfs werden strenger: store, engine, crypto mitprüfen. |
| `wt/prod-ingest` | `469a2a368` | Code für B-615 bis B-625, B-628 geschrieben (nur rustfmt). Nur zusammen mit CHUNKER_VERSION 4 (Zweig wt/prod-contextra) integrieren. |
| `wt/prod-mcp` | `dce872d59` | Code für B-815 bis B-822 und Teile von B-825 geschrieben (nur rustfmt; Python-Launcher-Tests 11/11). B-822 nutzt keyed BLAKE3 statt HMAC. |
| `wt/prod-infer-http` | `cfe553722` | Code für B-652 bis B-660 geschrieben (nur rustfmt). |
| `wt/prod-store` | `a2bdbc532` | Mitten in der Arbeit abgebrochen (actor.rs, Fault-Test drop_collection_replay, wal_systematic_crash.rs). Kann halbfertig sein. B-914 und die Textsegmentkette nach Analyzer-Wechsel sind offen. |
| `wt/prod-engine` | `3ba3b1804` | Mitten in der Arbeit abgebrochen (collection/drop.rs u. a.). Kann halbfertig sein und nicht übersetzen. Offen: source_keys ohne ACL-Filter, Byte-Scan für den DropCollection-Absichtswert, B-381, B-105. |
| `wt/prod-contextra` | `3111ed103` | Code geschrieben (nur rustfmt), darunter Löschen aller Dokumente je Quelle statt nur eines (dort als B-770 geführt). Die Kennungen B-770 bis B-772 des Zweigs sind schon im Wurzel-Backlog vergeben: vor dem Merge umnummerieren. |
| `wt/prod-cli` | `fa03af04f` | Mitten in der Arbeit abgebrochen. Kann halbfertig sein. Die run_stdio_until-Anbindung braucht wt/prod-mcp. |
| `wt/prod-ports` | `5d9539dc1` | Code für B-155 bis B-160 geschrieben (nur rustfmt). |
| `wt/prod-bench` | `a67a88906` | Mitten in der Arbeit abgebrochen (contextra-bench und storebench). |
| `wt/prod-e2e` | `3673bca65` | Code für tests/e2e und tests/arch geschrieben (nur rustfmt). L-4, L-8, L-9 sind unbelegt. |

Reihenfolge beim Fortsetzen: `types`/`ports` vor `store` vor `engine` vor `contextra` vor `cli`/`mcp`; `ingest` mit `contextra`. Cargo immer nur in einem Agenten, gemeinsames Target `../contextra-wt/target-prod`.

## Aufträge des Besitzers: Stand und offene Arbeit (2026-12-25)

**Hier beginnt jede neue Sitzung.** Diese Liste fasst alle Aufträge zusammen; Einzelheiten stehen im genannten Abschnitt oder Crate-Backlog. Sie wird mit jeder erledigten Aufgabe nachgeführt, erledigte Zeilen entfallen.

### Die Aufträge

| Nr. | Auftrag | Maßgeblich | Stand |
| --- | --- | --- | --- |
| 1 | Contextra 1.0 produktionsreif: Wellen 0 bis 6 mit Sonnet-Implementierern, Haiku-Zuarbeit, Review-Gate. Priorität Löschkette → Dauerhaftigkeit → Retrieval → Altlasten | „Wellen-Protokoll“ | Welle 1 läuft |
| 2 | Vollständige Löschkette (Gate A-9): `AP0` bis `AP8`, `L-1` bis `L-9`, je mit Rot-Probe | „Auftrag Löschkette“, `SPEC §9.2.1` | `AP3` Teilschritt 8 aktiviert (`B-772`); Abnahme der Teilschritte 4 bis 7 und Ingest-Messung offen |
| 3 | Löschung nach dem Prüfbericht sauber dokumentieren und implementieren | „Maßnahmen aus dem Prüfbericht“, `docs/kontext/pruefbericht-2026-12-24.md` (nur lokal, im Repository nicht vorhanden) | offen, s. u. |
| 4 | Google Colab einbinden, System vollständig test- und messbar machen | [`tools/bench/README.md`](tools/bench/README.md) „Google Colab“, `B-49` | Verbindung steht, noch kein Lauf nachgewiesen |
| 5 | Push nach erledigten Aufgaben ohne Rückfrage | `D-228` (Nachtrag) | gilt |

Vorgaben, die für alles gelten: Implementierung läuft ohne Rückfragen weiter; Testläufe sind dem Besitzer zu langsam (granular prüfen, Workspace-Läufe nur als Wellenabschluss); Erfolg nie ohne Nachweis; Berichte trennen Verifiziert, Statisch geprüft, Soll, Ungeprüft.

**Messwerkzeug (2026-12-25, Zweig `wt/fix-messwerkzeug`):** Messfehler der Kette behoben. Als Messwert zählt nur eine Zeile mit `belastbar` ungleich `nein`; rote, alte oder leere Ergebnisse und `smoke` sind nie belastbar, ein roter Build steht als **BUILD ROT** oben; Vergleiche verschiedener Maschinen, Compiler oder Profile enden mit Exit 2; Nachtlauf, `micro`, `scale` und `verify` enden bei Befunden, Lücken oder Abbruch nicht mehr mit 0; das Colab-Notebook fährt `--profil max --teile kompat,bench`. Verifiziert: `python3 -m unittest discover -s tools/tests`, betroffene Rust-Tests. Ungeprüft: kein Messlauf, kein Colab-Lauf. Offene Reste: `B-1075`.

**Messwerkzeug, Nachtrag aus dem Colab-Lauf `8d43c9118` (2026-12-25, Zweig `wt/fix-messwerkzeug2`):** Nur im `ign`-Lauf rote Tests zählen; Testausgabe vor `ok` ist kein „flaky“ mehr; nicht lesbare Messbedingungen heißen `UNGEPRUEFT` mit wahrem Grund (belastbar höchstens `eingeschraenkt`); der Feature-Rückfall meldet die erste Ursache; `features-einzeln` ohne `--no-dev-deps`; absichtlich rote Tests (`#[ignore]` plus Name `v0_red_…` oder Begründung „offen“) stehen als `absicht-rot` im Flake-Bericht. Produktfehler dabei behoben: Cloud-Sync-Ordner auf `overlayfs`/`tmpfs` wurden nicht erkannt (`contextra-sys`); `SameDevicePolicy::Reject` griff auf `overlayfs` nicht (`contextra-crypto`). Ungeprüft: kein Mess- oder Colab-Lauf.

### Nächste Sitzung: zuerst das (Stand Sitzungsende 2026-12-25)

**Ziel des Besitzers:** `tools/bench/bench_all.py` läuft in Colab, um das System maximal zu messen und zu testen (`B-49`). Dafür wird alles Nötige fertiggestellt.

**A. Fristfix (`B-593`, `L-4`/`L-5`):** **Erledigt und auf `main` integriert (2026-12-25).** `run_deadline_maintenance` und `close` melden nur `Ok`, wenn keine vorgemerkte Datei und keine Tabelle mit überfälliger Löschung stehen bleiben; `contextra-cli` meldet Exit 7 mit Ursache (Befunde `B-859`, `B-806` eingetragen). Verifiziert: `fmt`, `ctx.py checks` (6/6), `contextra-cli` (47/47), `contextra --test ps_loeschen` (23/23), `contextra-engine --test erase_recovery l01_neustart_setzt_ohne_aufruf_fort` (1/1), `contextra-store` (`b511_*` 1/1 + 12/12 Frist-/Pending-Fault-Tests), beide Clippy-Gates (inkl. Zero-Panic `-F`), Rot-Probe auf `ensure_no_remnants` (`close_meldet_nicht_entfernbare_datei` rot).

**B. Rechner vorbereiten.** Claude Code neu gestartet haben (der Colab-Server erbte sonst `BROWSER=chromium`; Browser ist nur Firefox). Besitzer, mit Passwort: `BROWSER=firefox` in `/etc/environment` und `update-alternatives` für `x-www-browser`/`gnome-www-browser` auf `/usr/bin/firefox`.

**C. Colab-Lauf.**
1. `open_colab_browser_connection` (öffnet den Tab).
2. Besitzer im Browser: **Laufzeit verbinden** (CPU, möglichst viele Kerne und viel RAM; GPU ungenutzt) und in einer Zelle `from google.colab import drive; drive.mount('/content/drive')` zustimmen.
3. Erst `!echo ok` in einer Zelle. Am 2026-12-25 antwortete zweimal keine Zelle (nach 600 s abgebrochen); Ursache ungeklärt (Laufzeit nicht verbunden oder blockierende Startzelle). Ohne Antwort nichts starten.
4. Läuft schon ein Lauf (`!pgrep -af colab_bench`, `!python3 /content/colab_bench.py status`), keinen zweiten starten.
5. Sonst:
   ```sh
   !curl -sSfL https://raw.githubusercontent.com/tfufuz1/contextra/main/tools/bench/colab_bench.py -o /content/colab_bench.py
   !python3 /content/colab_bench.py start --teile kompat,bench --profil max
   !python3 /content/colab_bench.py warten    # wiederholen, je höchstens 9 Minuten
   !python3 /content/colab_bench.py paket
   ```
   Gemessen wird nur, was auf GitHub liegt. Funktionstest vorab: `-- --profil smoke`. Abbruch: `start --fortsetzen`.
6. Ergebnisse: `/content/colab-bench/evidence/lauf-*/` (Matrix `kompat/kompat.md`). Jeden roten Schritt als Befund mit Kennung ins Crate-Backlog, beheben, neu messen, bis alles grün oder begründet offen ist. Danach Laufzeit trennen und löschen.

**Parallel ohne Colab:** `B-1004` (roter E2E-Test) mit aktuellem Release-Binary neu laufen lassen.

### Danach: nächste Schritte in dieser Reihenfolge

1. **Frage an den Besitzer:** Soll der Wortlaut des Prüfberichts (`docs/kontext/pruefbericht-2026-12-24.md`, im Repository nicht vorhanden) ins öffentliche Repository? Bis dahin nicht committen.
2. **`AP3` Abnahme** (`D-229`, „Teilschritt 8: Stand“): Teilschritte 4 bis 7 (`ab587d2fd`) gegen ihre Abnahmezeilen mit Rot-Probe prüfen, Ingest-Messung (`B-308`).
3. **`AP4`** LegalHold vor jedem Widerruf (`Restricted`, Rust-API, CLI, MCP).
4. **`AP5`** Widerruf und `DeletionProof` v4, `verify-proof`; darin Algorithmus-Kennung `B-313` **vor** dem Einfrieren des Formats und Negativprobe `B-314`.
5. **`AP6`** `drop_collection` und Mandant über denselben Journalautomaten; `DerivedPolicy::Keep` absichern (`B-765`).
6. **`AP7`** Schnittstellen: `Regulated` wählbar (`B-598`, `B-812`), neue Felder in MCP (`B-813`), `B-810`, `B-811`, `B-851`, Frist-Reste (`B-761`), Beleg-Frist (`B-764`).
7. **`AP8`** Abnahme: Testplan `T-01` bis `T-12` automatisiert (`B-1005`), `SIGKILL`-Matrix (`B-1003`), roter E2E-Test (`B-1004`, neuer Lauf mit aktuellem Binary steht aus), `AB-6` messen (`B-590`).
8. **Welle 1 abschließen:** Workspace-Gate, `fault`, Loom, `deny`, E2E; Rot-Proben der alten `DR`-Commits (Rest von Welle 0).
9. **Wellen 2 bis 6** laut Wellen-Protokoll.

Weitere offene Löschpunkte außerhalb dieser Reihe: `B-748` (Engine-Reste), `B-760` (Plattenscan bleibt Stichprobe), `B-766` (keine Personensuche, in der Betriebsanleitung benennen).

### Aus dem Prüfbericht, über die `AP` hinaus

- **Hersteller, empfohlen:** optionaler Wartungs-Worker für die Fristen; Umbau auf `Single-Truth-8R` (Welle 2 und später); hybride Signaturen nach `B-313`.
- **Hersteller, optional:** Traversal-Audit für HNSW und PII-Filter vor dem Embedding (nicht eingeplant, nach 1.0); signiertes Abgleich-Manifest gegen Wiederherstellungen (heute macht eine zurückgespielte Sicherung Löschungen rückgängig).
- **Werbeaussagen (Abschnitt 7):** `README.md` und Produkttexte vor jeder Freigabe dagegen prüfen; „DSGVO-konform“, „zertifiziert“, „rückstandsfrei“ und „automatische Fristen“ sind unzulässig.

### Nur der Besitzer kann das

- **Entscheiden (`D-229`, vor `AP5`):** Reichweite von `crypto_erased`; Sicherungs- und Wiederherstellweg für `keys/subjects*.kdb`; reichen 519.178 Dokumente je Store?
- **Beauftragen:** externes Code- und Kryptografie-Audit; die acht Rechtsfragen aus Abschnitt 8 des Berichts an eine Fachanwaltschaft.
- **Betrieb (Abschnitt 5 A, Nr. 6 bis 9):** Zuordnung Person → Dokumente, externer Fristen-Scheduler mit Alarm, Schlüssel und Sicherungen trennen, OS härten, DSFA und Löschkonzept.
- **Prüfen:** 713 uncommittete Löschungen unter `evidence/` im Hauptarbeitsbaum, nicht von den Agenten; Agenten fassen sie nicht an.
- **Colab:** Laufzeit im Browser verbinden und Drive freigeben (beides kann der MCP-Server nicht).

## Parallel arbeiten

1. Jeder Auftrag läuft in einem eigenen Worktree (`D-228`, `tools/cc/worktree.sh`). Ein Agent bearbeitet genau ein Crate und ändert nur dessen Verzeichnis. Braucht er etwas aus einem anderen Crate, trägt er dort eine Zeile ein und nimmt sich den nächsten Eintrag.
2. Die Verträge unten legen Schnittstellen vorab fest. Wer davon abweichen muss, ändert zuerst den Vertrag hier.
3. Öffentliche Schnittstellen in drei Schritten ändern: Neues ergänzen, Aufrufer umstellen, Altes entfernen. `main` übersetzt nach jedem Commit.
4. Wurzeldateien (`Cargo.toml`, `capabilities.toml`, `clippy.toml`, `docs/`, diese Datei) nur kurz anfassen und sofort committen.
5. Cargo nur über `tools/cc/iso.sh`: Das Werkzeug lässt je nach freiem Speicher bis zu drei Läufe zugleich zu, weitere warten. Wartet ein Lauf lange, ist das kein Hänger.
6. Committen mit `git commit -m … -- <eigene Pfade>`, neue Dateien vorher mit `git add <Pfad>`. Nie `git add -A` oder `-u`, kein Stash, kein Pull oder Rebase im Hauptarbeitsbaum, solange dort fremde Änderungen liegen. Push ist nach erledigten Aufgaben erlaubt (`D-228`, Nachtrag); Implementierungsagenten pushen nicht, das tut der Orchestrator. Der Bericht nennt den Commit-Hash.

## Wellen-Protokoll (Produktionsreife 1.0)

Ein Orchestrator plant die Wellen, Sonnet-Agenten setzen um, Haiku-Agenten messen und pflegen Doku. Klassen: **V** verifiziert (Befehl und Ausgabe), **S** statisch geprüft, **U** ungeprüft.

| Welle | Inhalt | Voraussetzung | Stand |
| --- | --- | --- | --- |
| 0 | Baseline, Re-Verifikation (inkl. `AP0`), Spec-Addendum, `D-228`, Wellenplan (seriell) | — | bis auf Rot-Proben der alten Commits erledigt; E2E mit einem roten Test (`B-1004`); Welle 1 auf Weisung vorgezogen |
| 1 | **Löschkette** `AP1` bis `AP8` (Abschnitt „Auftrag Löschkette“); darin `DR1-12` (Rest), `DR1-13` (Fristverdichtung), Anschluss `DR1-08`/`-09` | Welle 0 | läuft (`AP3`) |
| 2 | Synchroner Speicherkern: `DR1-11` (Rest), `-14` bis `-17`, `DR1-13` (Rest) | Welle 1 | offen |
| 3 | `DR2-01`/`-02` (Reste), `B-536` im Store (`DR1-M2`) | Welle 2 | offen |
| 4 | Vektor, SIMD, Engine-Suche: `DR2-05` bis `-11` | Welle 3, `DR1-M2` | offen |
| 5 | `DR1-18`, `-19` (`DR1-M3`), dann `DR2-12` bis `-19` | Welle 4 | offen |
| 6 | Verifikation und Abnahme: `DR1-20` bis `-22`, `DR2-20` | alle vorherigen | offen |

**Abweichungen vom Vorschlag, gegen die Spalte „Vorgänger“ der Specs geprüft:**

- Welle 1 ist die Löschkette nach `D-224`, nicht eine Liste von `DR1`-Commits. Die Vorgänger `DR1-05`/`-06`, die erst für Welle 2 vorgesehen waren, sind schon umgesetzt.
- `DR1-18`/`-19` rücken von Welle 3 nach Welle 5: Sie löschen `CSG2`, und dafür muss die Engine den `IndexCache` nutzen (`DR2-09`, Welle 4; `B-536`, `B-713`). `DR2-13` setzt wiederum `DR1-M3` voraus.
- `DR1-M1` (`B-545`, `B-203`) ist erreicht (**S**).

### Baseline vom 2026-12-24 (Rust-Stand `c0fc0cff2`; `ee6071576` ändert nur `.claude/`, `tools/`)

Befehle: `target/reports/welle/messung.sh` (jeder Cargo-Lauf über `tools/cc/iso.sh`), Logs daneben.

| Prüfung | Ergebnis | Klasse |
| --- | --- | --- |
| `fmt --check`, Clippy `--all-targets -D warnings`, Zero-Panic-Clippy `-F` (`--workspace`) | grün | V |
| `cargo test --workspace --locked --no-fail-fast` (inkl. `tests/arch`) | 2912 grün, 0 rot, 30 ignoriert | V |
| Store `--test fault` (`fault-injection`) | 84 grün | V |
| Loom `loom_gate` | 3 grün | V |
| `cargo deny check`, `ctx.py checks` (6/6), Workspace-Karte, Git-Hygiene, Release ohne Fault-Code | grün | V |
| Release-Build | grün | V |
| E2E gegen das Release-Binary (Stand vor `AP1`) | 11 von 12 grün; `b1003_cli_erase_survives_sigkill` rot ohne Löschrest (nur 3 von 10 `SIGKILL` trafen, `B-1004`); 19.655 s | V |
| `ctx.py ringe` / `unsafe` | 0 Ringverstöße; 0 `unsafe` außerhalb der Inseln, 0 ohne `SAFETY` | V |
| `ctx.py panics` (Heuristik, verbindlich bleibt `clippy -F`) | 22 Meldungen im Produktionscode, noch nicht gesichtet | U |
| Kern-LoC `contextra-store` / `-engine` | 52.448 / 18.927 (Ziel Store `<= 30.000` Prod-LoC) | V |
| `tokio::` / `csg2` in `contextra-store/src` | 363 / 157 Zeilen | V |

### Auftrag Löschkette (`AP0` bis `AP8`, Vorgabe des Besitzers vom 2026-12-24)

**Fertig, wenn:** jedes Kriterium `L-1` bis `L-9` (`SPEC §9.2.1`) einen automatisierten Test **mit belegter Rot-Probe** hat, E2E gegen das Release-Binary grün ist (`B-1003`), kein Weg `Purged` oder `CryptoErased` ohne Nachweis meldet und Code, SPEC, Entscheidung und Backlog je Commit übereinstimmen. „Rest“ = Text, Metadaten, URI, Dokumentschlüssel, Terme oder Vektorbytes, auch als ungeschlüsselter Hash, in einer aktiven Datei im `data_dir`; Garantiegrenze `SPEC §9.2` Nr. 7. **Nicht im Umfang:** der `Single-Truth-8R`-Umbau (`CSG2`-Abbau, 0 `tokio`, Lethe/FADE als Ersatz von `purge_segments.rs`), außer ein `L`-Kriterium ist sonst nachweislich unerfüllbar; keine neue Abhängigkeit auf `CSG2`/`ACT7`. `SPEC-LOESCHKETTE.md` lag nicht vor.

Normativ zusätzlich: `D-203`, `D-215`, `D-216`, `D-221`, `D-222`, `D-225`, `D-226`, `D-227`. Für Arbeitsbäume gilt `D-228`. Der Agent `impl` arbeitet nicht an `store`, WAL, Locks, Loom oder Krypto. Unfertiges bleibt fail-closed (`CapabilityUnsupported`). Je Auftrag ein `AP` (bei `AP3`/`AP5` ein Teilschritt); Ablauf: Befund am Code, Baseline, roter Test, kleinster Fix, Gates, Backlog, Commit mit Kennung. Gefragt wird nur, wenn Bestandsdaten unwiederbringlich gefährdet wären oder ein Kriterium ohne geänderte Garantiezusage unerfüllbar ist.

**Invarianten für jede Änderung:**

- Reihenfolge: `Gated` dauerhaft → Hold-Prüfung → `revoke` → `MANIFEST`-Epoche → alten Schlüsselplatz überschreiben → physisch bereinigen → Siegel → `Completed` → Proof → Beleg (`D-222` Nr. 11).
- Der Widerruf ist unumkehrbar: Was die Bereinigung danach braucht (Slots, Herkunft, Schlüsselmenge), ist vorher dauerhaft oder ohne Entschlüsselung der Nutzdaten ableitbar. Klartext-Marken werden nie gespeichert.
- Widerruf allein ergibt nie `Purged`; ein gescheiterter Widerruf hält den Auftrag in `KeysDestroying`.
- Gate fail-closed in jedem Zustand außer `Requested`, `Planned`, `Completed`. Abbruch nach Annahme: `DurabilityOutcomeUnknown`.
- `unlink` ohne erfolgreiches `sync_dir` verhindert `Completed`. Jede neue Dateiart steht in `erasure/inventory.rs`; jede neue Persistenz hat Löschweg, Crash-Test und Bytesuche.
- Sperren: Dokumentsperren → `ErasureDriver::run`; kein `.await` unter synchronem Lock.

| `AP` | Inhalt | Kriterien, Kennungen | Stand |
| --- | --- | --- | --- |
| `AP0` | Realitätsabgleich: Lösch-Tests aller Crates, E2E, `erasure_gates.py`; Matrix `L-x → Test → Status`; je `AP` Dateien, Testweg, Risiken | alle | Engine- und Store-Teil erfasst (s. u.) |
| `AP1` | Nachweis-Harness: {Klartext, verschlüsselt} × {selber Prozess, Neustart, Abbruch an jeder mutierenden I/O und `SIGKILL`}, Kanarie je Schicht mit Positivkontrolle (auch `IndexCache`, HNSW, Vektoren, Ableitungen, Temp, Quarantäne, `orphan/`). Verschlüsselt zählt keine Bytesuche, sondern entschlüsselnde Strukturscanner plus Schlüssel-/Metadatenprüfung. Vorhandenes erweitern (`store/tests/fault/loeschkette_reste.rs`, `engine/tests/erase_recovery.rs`); die Matrix wächst mit jedem `AP` | `L-1`, `L-2`, `L-3` | erledigt ohne `SIGKILL` (`03e4b75d8`, `450b2b4da`); wächst mit jedem `AP` |
| `AP2` | Reste und Frist: Grabsteine und Altfassungen stempeln und fristgerecht verdichten, auch ruhend und über Neustarts; `Regulated` = 24 h wählbar; simulierte Uhr, Rücksprung verschiebt die Frist nicht unbegrenzt. Altbestand `ACT7`, Ausnahmen über Abbruch, `verify_erased` für eigene `DocKey`s. `B-760`: Vollabdeckung mit begrenztem RAM (Streaming-Scan) prüfen, sonst heißt das Ergebnis überall `sample_clean` und die Grenze steht in der SPEC | `L-3`, `L-4`, `L-5`; `B-593`, `B-761`, `B-812`, `B-575`, `B-742`, `B-762`, `B-763`, `B-760` | integriert, Reste offen (`475a9ce07`, s. unten) |
| `AP3` | **DEK je Dokument im Schreibpfad**, Voraussetzung für `L-7`. Zuerst Entscheidungsdatei: `KIND_DOCUMENT` je Dokument (Subjekt-DEK nur mit Subjektzuordnung in der API); jede Persistenzstelle kanonischer Nutzdaten mit Schutzart gelistet, unklassifiziert ist ein Fehler, geteilte Indizes bleiben Store-DEK plus Bereinigung (`D-203`); DEK dauerhaft vor dem ersten Chiffrat, verwaiste einsammeln; Sammelanlage `ensure_keys` mit Messung vorher/nachher; typisierter Fehler vor der Obergrenze aus `MAX_SLOT_ENTRIES`/`MAX_ROOT_ENTRIES`/`MAX_LEAVES`; Format-Flag, alte Leser fail-closed, Altdaten ohne DEK nie `crypto_erased`; Upsert, Verdichtung und Cutover kopieren das Chiffrat mit demselben DEK. `B-304` (SSTable-AAD) im selben Formatschritt | `L-7`; `B-308`, `B-304` | läuft: `D-229` (`ef8d3f245`), Teilschritte 1–7 erledigt (1 `ensure_keys`, 2 Registratur, 3 Codecs, 4 Chunk-Leser, 5 versiegelte Schreiber + Vektor-/Manifest-Leser `B-734`, 6 `journal.log` v2 + `hnsw-*.bin` `B-596` + WAL `Domain::Wal` `B-304`, 7 verwaiste DEKs nach Replay); weiter mit Teilschritt 8 Aktivierung. Vorher `B-767`, `B-564`, `B-746` |
| `AP4` | LegalHold, **vor** Freischaltung des Widerrufs: setzen/aufheben über Sub-Handle `compliance()` (`I-FAS-2`), atomare Umschlüsselung auf `Hold-DEK`, Absturz in jeder Phase lässt die Daten für den Hold lesbar und regulär gesperrt; Ergebnis `Restricted`, nie `Purged`; Race `set_hold`/`erase` unter Loom oder Shuttle | `L-8`; `D-222` Nr. 12 | offen |
| `AP5` | Crypto-Shred und `DeletionProof` v4: `revoke` → `manifest_written` → `overwrite_previous`, idempotent ab jedem Zwischenstand samt offener Rotation; Dokument- und Mehr-Subjekt-DEKs explizit widerrufen; unverschlüsselt `CapabilityUnsupported`; Proof erst nach `Purged`/`Restricted` und `pending_graph_ops == 0`, Signierschlüssel `KIND_SIGNING_SEED`, nach Absturz genau reproduzierbar; vorher kopierte Datendateien sind mit dem aktuellen Schlüsselmedium nicht entschlüsselbar | `L-7`; `B-573` | Store/Engine/Fassade/CLI `verify-proof` umgesetzt & verifiziert (mit Rot-Probe); Rest: `AP4`-Hold-Kopplung & `--stage crypto-erased`-Durchreichung |
| `AP6` | Alle Löschwege: `drop_collection` (und `EraseTarget::Tenant`, falls öffentlich) über denselben Journalautomaten, seitenweise, `KeyScope`-Grenzen (4096 Regeln / 1 MiB) teilen; offener Teilauftrag → nie `Purged`; paralleles `insert`/`upsert` definiert und getestet; Ableitungen nach `DerivedPolicy` | `L-8` | Store/Engine (`drop_collection`, `erase_tenant`, `B-737`) umgesetzt & verifiziert (mit Rot-Probe); Rest: Fassade/CLI/MCP-Anbindung + `B-765` |
| `AP7` | Schnittstellen: Fassade, CLI, MCP melden gleiche Stufen, Grundlage (`basis`), Ausnahmen und `Unscanned`; CLI `--stage crypto-erased`, `verify-proof <datei> --pubkey <datei>`, Exit-Codes nach `SPEC §9.3`; MCP `contextra_erase` mit `scope`, `drop_collection`, `B-810` entscheiden, `B-811`; `--allow-erase` mit `confirm: true` bleibt; Verschlüsselung in CLI und MCP per E2E | `L-5`, `L-6`; `B-851`, `B-810`, `B-811` | weitgehend erledigt (`B-598`, `B-812`, `B-813`, `B-811`, `B-764`, `B-851` inkl. `verify-proof`); Rest: `drop_collection`/Tenant in CLI/MCP, `B-810`, `B-765`, `--stage crypto-erased`-Durchreichung |
| `AP8` | Abnahme: Release-Binary ohne Testfeatures, E2E mit `--test-threads=1`, Matrix aus `AP1` über CLI und MCP samt Vektoren, Ableitungen, Hold, Drop, Proof; alle Gates aus `CLAUDE.md`; `B-590` (`AB-6`) messen und berichten, Korrektheit vor Tempo | `L-9`; `B-1002`, `B-1003`, `B-590` | `B-1004`-Fix & `B-1005` (`acceptance_t01_t12.rs`) angelegt & clippy-grün; Release-Binary-E2E-Lauf ausstehend |

**`AP3`, Entwurf (2026-12-24, `D-229`, kein Code).** Acht Teilschritte: (1) `ensure_keys` und Grenze, (2) Store auf `keys.hdr` v2, (3) Codecs, (4) Leser, (5) Schreiber, (6) Journal/Snapshot/WAL-Schlüssel, (7) verwaiste DEKs, (8) Aktivierung. Höchstens 519.178 Dokumente je Store. Offen beim Besitzer (`D-229`, letzter Abschnitt): `crypto_erased` erfasst keine `doc_key`, Terme und Vektorkopien in geteilten Indizes, die Zeile `AP5` („vorher kopierte Datendateien …“) ist so nicht erfüllbar; Sicherungsweg fehlt.

**`AP0`/`AP1`, Engine-Teil (`03e4b75d8`, 2026-12-24).** Harness `engine/tests/support/loeschmatrix.rs`, Tests `matrix_*` in `tests/erase_recovery.rs` (rund 5 min; jeder Abbruchpunkt mit `CONTEXTRA_MATRIX_SCHRITT=1` beim Übersetzen, im Regellauf nur Klartext/`DropUnsynced` lückenlos). Behoben: `B-729` (beendeter Auftrag ohne Beleg meldete „leer“). V: Engine-Suite 257 grün, 4 ignoriert; `ps_loeschen` und `erase_batch` 21 grün.

| Kriterium | Stand auf Engine- und Fassadenebene | Rot-Probe |
| --- | --- | --- |
| `L-1` | `matrix_{klartext,verschluesselt}_*` (V); `erase*.rs` nur Klartext | ja |
| `L-2` | `matrix_*_abbruch_*`, `l01_*`, `purge_tests` (V, ohne `SIGKILL`); Absturz während der Wiederaufnahme fehlt | ja |
| `L-3` | `matrix_*_untergeschobene_reste_*`, `wp1_*`, `wp2_*` (V) | ja |
| `L-4` | Fassade `frist_*`, `fristlauf_*`; in der Engine kein Test | nein |
| `L-5` | `purge_tests`, `ps_loeschen` (V); CLI/MCP U | nein |
| `L-6` | `matrix_verschluesselt_*`, nur Bibliothek | nein |
| `L-7` | fehlt | — |
| `L-8` | nur Ableitungen (`relations.rs`); Hold und `drop_collection` fehlen | — |
| `L-9` | E2E, Ergebnis offen | — |

Ohne eigene Datei geprüft: HNSW (nur im RAM) und `IndexCache` (noch nicht angeschlossen).

**`AP1`, Store-Teil (`450b2b4da`).** Harness `store/tests/fault/loeschkette_reste.rs`; `--test fault` 95 grün, 1 ignoriert, rund 11 min (V, Agentenlauf). Behoben: `B-597` (Temp-Reste in `erasure/`, `keys/` überlebten `Purged`). Neu: `B-596` (P2, Index-Snapshot im verschlüsselten Store im Klartext; vor `B-536` zu entscheiden). `L-1` bis `L-3` auf Store-Ebene belegt und mit Rot-Probe; die Tabelle oben gilt für Engine und Fassade. Nach dem Rebase geprüft: `cargo check --workspace --all-targets` und `erase_recovery` (19/19) grün (V).

**`AP2` (`475a9ce07`, 2026-12-24).** Store: Grabsteine und Altfassungen verfallen nach 7 Tagen, mit `Regulated` nach 24 h, auch ruhend und über Neustarts (`B-593`); `B-575` geschlossen. Engine und Fassade: Ausnahmen überstehen einen Abbruch, die Wiederaufnahme prüft die Platte, `verify_erased` sagt, was es nicht prüfen kann (`B-742`, `B-762`, `B-763`); `B-760` bleibt Stichprobe (`sample_clean`, `SPEC §9.2` Nr. 4). V auf dem rebasierten Stand: `cargo check --workspace --all-targets`, Tests von `store`, `engine`, `contextra` (54 Testziele); CLI-Tests grün vor dem Store-Rebase (`fd31ccb7c`). U: volle `fault`-Suite, Loom, Workspace-Lauf, E2E, Schreibkosten (`AB-5`).

Damit `AP2` nicht erfüllt: `Regulated` ist in CLI und MCP nicht wählbar (`B-598`, `B-812`, in `AP7`), MCP zeigt die neuen Felder nicht (`B-813`; CLI erledigt mit `6ac74e690`), Fristreste `B-761`, Engine-Reste `B-748`.

**`AP3`, Fragen an den Besitzer (`D-229`, vor `AP5`).** (1) Reichweite von `crypto_erased`: Die `AP5`-Zusage für vorher kopierte Datendateien ist nur für die Inhalte unter dem Dokument-DEK erfüllbar. (2) Sicherungs- und Wiederherstellweg für `keys/subjects*.kdb`. (3) Reichen 519.178 Dokumente je Store? Bis (2) entschieden ist, wird kein Bestandsstore beim Öffnen automatisch auf `keys.hdr` v2 migriert.

**`AP3` Teilschritt 2 (`91d262c2b`).** Neue verschlüsselte Stores führen `keys.hdr` v2 und `keys/subjects.kdb`; v1-Bestände öffnen unverändert, `migrate_keys_v1` ruft kein Produktweg auf. V: Store `lib`/`core` grün auf dem rebasierten Stand; `fault` 99 grün, `loom_gate` 3 (Agentenlauf vor dem Rebase). Offen: Die Reihenfolge „`MANIFEST` vor dem Nullen“ (`D-215`) belegt kein Test (Rot-Probe blieb grün); `store_id` und Epoche werden beim Öffnen vor der MAC-Prüfung gelesen; höchstens rund 60 offene verschlüsselte Stores je Prozess (Speichertresor); Öffnungszeit ungemessen.

**Ausgangsstand (am HEAD `ee6071576`, S):** `record_crypto.rs` und `SubjectKeyStore` haben in `store`, `engine` und Fassade keinen Aufrufer, ein `revoke` allein macht also keine Nutzdaten unlesbar. `MANIFEST` v3 führt `store_id`, `epoch_kek_id`, `clock_hwm_unix_ms`, `oldest_tombstone_unix_ms`; letzteres setzt außerhalb von `manifest/v3.rs` niemand (`B-593`). `Rotation::manifest_written` → `overwrite_previous` steht. `revoke(Subject)` lässt Dokument-DEKs stehen (crypto, „Lücken der Registratur“). `B-573` wartet laut Store-Backlog auf `B-534` und die Hardware-Messung `B-1060`; die Messung blockiert die Umsetzung nicht (`D-223` hat den Bau entschieden).

**Belegfehler (2026-12-25).** `B-767` (`237c010f7`), `B-564` (`2d0eefca6`), `B-746` (`3612b2b39`) und `B-862` (`913661731`) sind erledigt. Der flackernde Fristtest war ein echter Rest nach `L-4` (zwei gleichzeitige Verdichtungen, `close` brach ab) und ist behoben (`store (B-593)`, 2026-12-25; Engine-, Fassaden- und CLI-Tests grün). Als Nächstes: Der Fristlauf meldet noch `Ok`, wenn eine alte Datei nur vorgemerkt ist oder das Löschen scheitert (Store-Backlog); davor beginnt `AP3` Teilschritt 4 nicht.

### Maßnahmen aus dem Prüfbericht vom 2026-12-24

Quelle: [`docs/research/2026-12-24-pruefung-loeschkette.md`](docs/research/2026-12-24-pruefung-loeschkette.md) (informativ). Die Reihenfolge `AP3` → `AP8` bleibt bindend; die Maßnahmen ergänzen die Arbeitspakete. „Konform“ wird nirgends behauptet, solange `L-1` bis `L-9` nicht belegt sind und kein externes Audit vorliegt.

| Maßnahme des Berichts | Kennung | Wo |
| --- | --- | --- |
| A1 Kryptolöschung je Dokument, signierter Beleg | `B-308`, `B-573`, `D-229` | `AP3`, `AP5` |
| A2 Legal Hold in Rust-API, CLI, MCP | `D-222` Nr. 12 | `AP4`, `AP7` |
| A3 Collection-Löschung | — | `AP6`, `AP7` |
| A4 `SIGKILL`, CLI/MCP, Frist, Exit-Codes | `B-1003`, `B-1004`, `B-761`, `B-812`, `B-598`; Exit-Codes erledigt (`e487f0790`, `D-230`); neu `B-862` | `AP7`, `AP8` |
| A5 externes Code- und Kryptografie-Audit | — | Aufgabe des Besitzers, nicht durch Agenten ersetzbar |
| B1 Signaturalgorithmus-Kennung im `DeletionProofV4`, **vor** dem Einfrieren des Formats | `B-313` | `AP5` |
| B2 Verifikation: Scan-Abdeckung, `verify-proof`, Entschlüsselungs-Negativprobe | `B-760`, `B-314` | `AP5`, `AP7` |
| B3 Aufbewahrungsfrist für Löschbelege (Vorschlag 3 Jahre, konfigurierbar) | `B-764` | `AP7` |
| `DerivedPolicy::Keep` für personenbezogene Ableitungen absichern | `B-765` | `AP6` |
| Personenbezogene Suche: Aufgabe des Betreibers, in der Anleitung benennen | `B-766` | Doku |
| Betreiberpflichten `V6` bis `V9`, Garantiegrenze, zulässige Aussagen (Abschnitt 7) | — | neue Betriebsanleitung unter `docs/`, `README.md` |
| Testplan `T-01` bis `T-12` als automatisierte Abnahme | `B-1005` | `AP8` |

## Crates

| Backlog | Neue Kennungen | Änderungen wirken auf |
| --- | --- | --- |
| [`contextra-types`](crates/contextra-types/BACKLOG.md) | `B-100`…`B-149` | allen anderen Crates (öffentliche Typen) |
| [`contextra-ports`](crates/contextra-ports/BACKLOG.md) | `B-150`…`B-199` | `store`, `engine`, `vector`, `text`, `crypto`, `infer-http`, `mcp`, Fassade |
| [`contextra-sys`](crates/contextra-sys/BACKLOG.md) | `B-200`…`B-249` | `store`, `vector` |
| [`contextra-simd`](crates/contextra-simd/BACKLOG.md) | `B-250`…`B-299` | `vector` |
| [`contextra-crypto`](crates/contextra-crypto/BACKLOG.md) | `B-300`…`B-349` | `store`, `engine` |
| [`contextra-vector`](crates/contextra-vector/BACKLOG.md) | `B-350`…`B-399` | `engine` |
| [`contextra-text`](crates/contextra-text/BACKLOG.md) | `B-400`…`B-449` | `engine` |
| [`contextra-store`](crates/contextra-store/BACKLOG.md) | `B-500`…`B-599` | `engine`, Fassade, `bench` |
| [`contextra-ingest`](crates/contextra-ingest/BACKLOG.md) | `B-600`…`B-649` | Fassade |
| [`contextra-infer-http`](crates/contextra-infer-http/BACKLOG.md) | `B-650`…`B-699` | Fassade |
| [`contextra-engine`](crates/contextra-engine/BACKLOG.md) | `B-700`…`B-749` | Fassade, `bench` |
| [`contextra`](crates/contextra/BACKLOG.md) | `B-750`…`B-799` | `cli`, `mcp`, `storebench`, später `contextra-ffi` |
| [`contextra-mcp`](crates/contextra-mcp/BACKLOG.md) | `B-800`…`B-849` | `cli` |
| [`contextra-cli`](crates/contextra-cli/BACKLOG.md) | `B-850`…`B-899` | Endnutzer, `e2e` |
| [`contextra-testkit`](crates/contextra-testkit/BACKLOG.md) | `B-900`…`B-949` | Tests von `store`, `engine` und anderen (nur `dev-dependencies`) |
| [`contextra-arch-tests`](tests/arch/BACKLOG.md) | `B-950`…`B-999` | allen Crates (Gate) |
| [`contextra-e2e`](tests/e2e/BACKLOG.md) | `B-1000`…`B-1049` | der Release-Freigabe |
| [`contextra-bench`](benchmarks/contextra-bench/BACKLOG.md) | `B-1050`…`B-1099` | niemandem |
| [`storebench`](tools/storebench/BACKLOG.md) | `B-1100`…`B-1149` | niemandem |

## Verträge über mehrere Crates

Teilstücke tragen die Kennung mit Buchstaben und stehen im Backlog des jeweiligen Crates. Die Verträge zu `B-45` bis `B-48` gehören zum zurückgestellten Profil (`D-224`): Sie bleiben gültig für vorhandenen Code, neue Arbeit daran ist nicht zugesagt.

| Vorhaben | Reihenfolge | Vertrag | Grundlage |
| --- | --- | --- | --- |
| `B-39` WAL-Reparatur | cli (`Single-Truth-8R`) | Gilt für `MFW5`-WAL (`Single-Truth-8R`, `D-211`) und entfällt nur beim bedingten Fallback `O2` (`Format 9S`). | `D-171`, `D-211` |
| `B-43` Kaltstart | bench (Messung) → engine (Spur A `B-43e`) → `store`/`vector`/`text` (`B-536`) | Zuerst M7 (`B-1063`). Flache `IndexCache`-Dateien (`Kind 4`, `covered_seq` + `fingerprint`, `Z-9`: `MandatorySync` vs. `RankingAsync`) laufen in Phase 1/3 (`B-43e`, `B-536`, Clean Open `≤ 50 ms`). | `D-184`, `D-207`, `D-208`, `D-211` |
| `B-44` deterministisches Hashing | vector → arch | `DetMap<K, V>` und `DetSet<T>` mit festem Seed (in `types` erledigt `B-44a`); Umstellung `B-44c/d`, Gate `tests/arch/tests/zufalls_hasher.rs`. | `D-185` |
| `B-45` Frist | vector → engine → contextra → mcp | `SearchBudget { start_ns, deadline_ns, signal_deadline_ns, cancel }` (`signal_deadline_ns` = 80 %), `DegradedSignal`, `DeadlineTimer::sleep_until_mono_ns`. `text`, `vector` und `relations`/`graph` prüfen kooperativ über `should_stop: &dyn Fn() -> bool` (`DEADLINE_CHECK_STRIDE = 64` [P]). `SearchLimiter` trennt L1- und L2-Permits im `ComputePool`; der Besitzer hält das Permit bis zum echten Ende. | `D-186`, `D-198`, `D-204` |
| `B-46` Beobachtungen & Shutdown | engine → contextra | `ObservationHandle<'_>` über `Contextra::observations()`, `BudgetLedger`-Vorabreservierung (8 MiB), `rtrb`-SPSC-Stripes (gepatchte `rtrb`-Version gegen `RUSTSEC-2026-0274` + `const { assert!(!needs_drop::<P0QueueItem>()) }`) + P0-Coalescing + `CTX_ERR_P0_OVERFLOW` (`INV-ROB-2`/`INV-ROB-9`), `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>` (Hintergrundstopp zuerst, danach `fdatasync` der letzten Gruppe). | `D-187`, `D-199`, `D-201`, `D-204`, `D-208`, `D-211` |
| `B-47` Beobachtungen | types, ports → engine → contextra | `BootClock::now() -> Option<(boot_id: [u8; 16], mono_ns: u64)>` (`CLOCK_BOOTTIME`) + persistierte `(boot_epoch, last_kernel_boot_uuid)` im Superblock (alter Kern: Manifest). Feldnamen `_ctx.*` und `SourceKind`/`Trust`/`ClockKind` nur in `types`. `TimeIndex::remap` in `rekey_view`. | `D-188`, `D-189`, `D-202` |
| `B-48` C-ABI | contextra → contextra-ffi | `CtxHandle`, `struct_size` an allen Eingabe-Structs, `ctx_str`-Slices, 1:1-Statuscodes + `CTX_ERR_P0_OVERFLOW`/`CTX_ERR_PANIC`, `catch_unwind` (`panic = "unwind"`), `ctx_open`, `ctx_create_collection`, `ctx_try_observe` (ohne `deadline_ms`), `ctx_flush`, `ctx_search`, `ctx_recall`, `ctx_erase_source`, `ctx_emergency_wipe`, `ctx_health`, `ctx_prepare_shutdown`, `ctx_close` (`CTX_ERR_BUSY`). | `D-190`, `D-204` |
| Compliance-Krypto (`B-202`, `B-300`–`B-302`, `B-535`) | sys, crypto → store, engine → contextra | `KeyProvider` (inkl. TPM2 Signed PCR + Offline-Recovery), `SubjectKeyRegistry` (`keys/subjects.kdb`, `CryptoShred`), Ed25519-`DeletionProof` v4, 32-B-Key-Commitment (CMT-4), Epochen-Schlüssel, PII-freies Audit-Log, `RetentionClass`/`LegalHold` (`EraseStage::Restricted`), HPKE-Export, selektives `mlock` (`≤ 512 KiB`) in `contextra-sys`. | `D-191`, `D-203`, `D-207`, `D-208` |
| `B-50` Einsatzprofile & ENOSPC | types, engine, store → contextra | `DeploymentProfile` (`Micro`, `Edge`, `Standard`, `Regulated`) in `types`; `BudgetLedger` (`Σ ≤ 0,88 · max_ram_mb`); `INV-ENOSPC-1` + CoW-FS-Ablehnung (`statfs`); `ComputePool` (`B-50b`), `O_DIRECT` + S3-FIFO (`B-546` / `B-531`), SQ8-in-RAM (`B-350`) + ARM64-NEON-`u8` (`B-250`). Gilt auf beiden Store-Pfaden. | `D-192`, `D-196`, `D-201`, `D-207`, `D-208` |
| Store-Kern (`Single-Truth-8R`, `D-211`) | Phase 0 (`B-1071`, `B-1060`, `B-548`) → Phase 1/2 (Spur A + Compliance) → Phase 3 (`B-533`–`B-537`, `B-541`, `0 tokio`, `CSG2`/`ACT7` raus) → Phase 4 (revidierte Abnahme `B-539`) | Finaler 1.0-Architekturentscheid **`O7 — Single-Truth-8R`** ([`docs/SPEC-IMPL-8R.md`](docs/SPEC-IMPL-8R.md)): `MFW5`-WAL + `SSTable V5` + `MANIFEST` v3 als einzige Wahrheit, Lethe/FADE-Compaction, `IndexCache`, `0 tokio` im Store (`<= 30.000 Prod-LoC`). Dreistufige Eskalation (`D-207 §1.5`): Freigabe `8R` → bedingtes `Blob-V6` → bedingter Fallback `O2` (`Format 9S`, `B-527`–`B-532`, vorher 0 Code). | `D-207`, `D-208`, `D-211` |
| `B-57` `EntityId(NonZeroU64)` | erledigt (`types`) | `EntityId(NonZeroU64)` mit `try_new(u64) -> Option<Self>` und `get() -> u64` (*Illegal State Unrepresentable*, `d010522f1`; `contextra-graph` archiviert). | `D-208` |
| `B-58` Cross-ISA-Determinismus | erledigt (`simd`, `vector`) | SQ8-Bulk-Scan mit bit-exakter `i32`-Akkumulation (`u8×i8 -> i32`, `batch_dot_u8_i8_x4`) + feste, FMA-freie `f64`-Reduktion (`canonical_distance_f64`: 8 interleavte `f64`-Akkumulatoren, Rest nach `i % 8`, binärer Endbaum `(((s0+s1)+(s2+s3))+((s4+s5)+(s6+s7)))`, kein `mul_add`) im Top-`3·k`-Rescoring; Tie-Break `(distance.total_cmp, slot)`. Schnelle `f32`-SIMD-Kernel sind nicht Teil der Bitgleichheitszusage (`SPEC §2.1` Produktversprechen 4; umgesetzt in `474b0a63b`, `d8b926e4c`, `ef0f4ab21`). | `D-208` |
| `B-53` veraltete `API.md` | erledigt (bis auf `store`) | **Einheitlich entfernt, nicht neu geschrieben.** Verbindlich ist Rustdoc (`cargo doc`), für Kontext ohne Quellcodezugriff `python3 tools/ctx.py kontext -c <crate> --ebene api`. Ausnahme nur bei stabiler C-ABI (`contextra-ffi` ab 1.1) — dort ist der Header die Quelle. In `contextra-store` verbleibt `B-53h` bis `B-537`. | `D-119` |

## Stand der Arbeitspakete `DR1` und `DR2`

Beschreibung: `docs/SPEC-IMPL-DR1.md` und `docs/SPEC-IMPL-DR2.md`; dort gehen §1.3 (Korrekturen) und §1.4 (Stand) dem übrigen Text vor. **„umgesetzt“** heißt: Code am HEAD vorhanden und Workspace-Tests grün (Baseline). **Die Rot-Probe aus der Spec ist für keinen dieser Commits in dieser Sitzung nachgewiesen**, deshalb steht noch keiner auf „erledigt“.

| Commit | Status | Beleg (Hash) | Rest, Voraussetzung |
| --- | --- | --- | --- |
| `DR1-01` | umgesetzt | `Cargo.lock` mit den geforderten Versionen | — |
| `DR1-02` | umgesetzt | `cfd8211e4` | — |
| `DR1-03`, `-04` | umgesetzt | `4037d72f1` | — |
| `DR1-05`, `-06` | umgesetzt | `93efa36e8` | Store wertet nicht aus (`B-204`, `B-202`) |
| `DR1-07` | umgesetzt | `b76f90681` | ohne Aufrufer (`AP3`) |
| `DR1-08`, `-09` | teilweise | `50135808d` ff. | Anschluss an den Store (`B-573`, `AP5`) |
| `DR1-10` | umgesetzt | `78d3f770e` | `B-556` |
| `DR1-11` | teilweise | `78d3f770e` | Backend `shuttle` (`B-553`) |
| `DR1-12` | teilweise | `f121a47bb`, `11e42c202`, `434c595af` | `B-585` Schritt 8, `B-536` |
| `DR1-13` | offen | Patches unter `target/agenten/fade-*` | `B-593` (`AP2`), `B-535` |
| `DR1-14` | teilweise | `use_mmap`, `memmap2`, `ACT7`-Code ohne Treffer | `CSG2`-Schreiber (`B-536`, `B-557`) |
| `DR1-15` | teilweise | `2a218991f` | vorhandene Sperren (`B-581`) |
| `DR1-16` bis `-22` | offen | — | `B-541`, `B-537`, `B-539` |
| `DR2-01`, `-02` | teilweise | Sammelcommits; `B-1071` | Rest `B-1071` |
| `DR2-03`, `-04` | umgesetzt | `ae4990f90` | AVX-512/NEON auf Hardware **U** (`B-250`) |
| `DR2-05` | umgesetzt | `188407eac` | — |
| `DR2-06` | teilweise | `ece2337a3` | `store_raw` steht noch auf `true` (`B-350`) |
| `DR2-07` | umgesetzt | `5c32da4d2`, `7a4a3b9b9` | `B-717` Rest |
| `DR2-08` | teilweise | `afe0582db` | `B-718` |
| `DR2-09` | teilweise | `7ab4dba05` (Codecs) | Engine und Store (`B-43e`, `B-536`) |
| `DR2-10` | umgesetzt | `9128783fd` | — |
| `DR2-11` | teilweise | `9128783fd`, `4a7733f4c` | `B-45f`/`g` (P3, zurückgestellt nach `D-224`) |
| `DR2-12` | umgesetzt | `131872eea` | — |
| `DR2-13` | teilweise | `efdb1a5ce` | Engine auf Sync-Ports (`B-713`), `TRANSITION E29` |
| `DR2-14` | teilweise | `b1bf97d6e`, `3c37875f9` | nur `contextra-vector` |
| `DR2-15` | erledigt | `b3de16a8b`, Gate `zufalls_hasher.rs` | — |
| `DR2-16` | umgesetzt | `213fd0fae` | `B-652` (P3) |
| `DR2-17` | umgesetzt | `cada9670e`, `858bd8268` | `B-613` |
| `DR2-18` | teilweise | `405427397` | `B-26`, `B-851`, `B-852` |
| `DR2-19` | offen | — | `sqlite-vec`, CycloneDX, Otava |
| `DR2-20` | teilweise | `FusionMode` lehnt `ConvexCombination` ab | 1.1-Anker zurückgestellt (`D-224`), `rtrb`-Bann |

### Sammelcommit `66f135b04` („Shell-Commit“, 2026-12-23)

Der Commit enthält Zwischenstände mehrerer Agenten ohne Kennung. Zuordnung am Diff gelesen; „vermutlich“ heißt, dass weder Diff noch Kommentar eine Kennung nennen:

| Crate | Inhalt | Kennung |
| --- | --- | --- |
| store | `manifest/v3.rs`, `lsm/catalog_kv.rs` samt Tests | `B-585` Schritt 1 |
| text, `docs/SPEC.md` | BM25 `k1` 1,2, Gütetest `de_mini_qualitaet` | `B-411` |
| engine | Abnahmetest `vector_durability` | `B-717` |
| crypto | neue Ableitung `KeyManager::derive_subkey` für andere Crates, HKDF-Präfixe als Konstanten | `B-312` |
| vector | Index ohne Rohvektoren, Abdeckung je Segment | vermutlich `B-350`, `B-366` |
| ports, ingest, `tests/arch`, `clippy.toml` | `SeededRng::from_entropy` entfernt (`SPEC` R-3), Zeichenkettenzugriffe ohne Bereichsindex, schärfere Lints | vermutlich `B-950` |

### Stand 2026-12-24 (Abschluss der unterbrochenen Sitzungen)

- **Verifiziert und auf `main` committet:** `DR2-09`/`B-43e` (`7ab4dba05`: IndexCache-Nutzlastformat & Codecs inkl. fehlendem `contextra-text -> contextra-ports`-Eintrag für `--locked`), `B-200` (`22c744737`: Windows-Korrekturen & `hard_link_count` inkl. `WORKSPACE_MAP.md`), `B-758` (`6f72700ed`: Cutover-Replay-Sichtwiederaufbau, `reopen_cutover` 4/4 grün), `B-590`/`B-593` (`a183a5d01`: Doku/Evidenzwert), `B-583` (`65995cb71`: `segment-loss/` nur leere Vermerke, `reopen_cutover` fmt), `B-551`/`B-587`/`B-585` Schritt 5 (`dabd5e481`: `MFW5` v2 mit `durable_to`, `differential` 10/10, `wal_groups` 3/3, Clippy/Zero-Panic grün). `python3 tools/ctx.py checks`: 6/6.
- **Offene Befunde / Reste:**
  - Unangewendete Entwurfspatches unter `target/agenten/`: `fade-1`, `fade-2b`, `step8-entwurf.patch` (`fade-3` und Schritte 5 bis 7 sind eingespielt, `375d921ae`, `11e42c202`).
  - E2E `B-1003`: nach `B-758` (`6f72700ed`) mit neuem Release-Binary noch auszuführen.

### Reihenfolge der nächsten Arbeit

Es gilt der Wellenplan im „Wellen-Protokoll“.

## Arbeit ohne Crate

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-33` | P4 | Tier-2-CI (`D-195`): `clippy`, Tests und Löschgate laufen seit dem 2026-12-23 wieder bei jedem Push und PR auf Linux, macOS und Windows (Repository ist öffentlich, kein Minutenkontingent). Beide Plattformen waren in keinem der ausgewerteten Läufe grün (geprüft: sieben Läufe vom 21./22.12.). Offen: ersten Lauf nach dem nächsten Push auswerten und Befunde beheben (`B-200`), dann `continue-on-error` bei `clippy` und `test` entfernen, Windows zuerst; `E2E-0`…`E2E-3` auch dort. Fuzzing und Sanitizer laufen weiter wöchentlich. | — | `R-11`, `D-195` | Ungeprüft |
| `B-48` | P3 | Zurückgestellt (`D-224`). Neues Crate `contextra-ffi` (C-ABI), Header-Gate, C-Beispiel (`ctx_open`, `ctx_create_collection`, `ctx_try_observe`, `ctx_flush`, `ctx_search`, `ctx_recall`, `ctx_erase_source`, `ctx_prepare_shutdown`, `ctx_close`). Im selben Commit: `Cargo.toml`, `capabilities.toml`, `UNSAFE_ISLANDS` in `tests/arch`, SPEC R-2, Workspace-Karte, eigene `BACKLOG.md` mit Bereich `B-1200`…`B-1249`. | `B-45f`, `B-46`, `B-47e` | `D-190` | Soll |
| `B-49` | P2 | **Vollständige Test- und Messbarkeit über Colab:** `colab_bench.py` (`kompat`: Gates, Features, aarch64/QEMU, musl, stabiler Compiler; `bench`: `bench_all` Profil `max`) einmal vollständig grün, Ergebnisse auf Drive, Befunde in die Crate-Backlogs. Messwerte der VM sind keine Baseline des Entwicklungsrechners; Jetson-Kernel und `AB`-Messungen brauchen echte Hardware (`B-1060`). | — | `tools/bench/README.md` | Ungeprüft |
| `B-38` | P4 | `tools/cc/gate.sh` über `tools/cc/iso.sh` leiten, sobald der Speicherbedarf der Workspace-Läufe gemessen ist. | — | `D-194` | Soll |

## Freigabe 1.0 und 1.2

Es gelten die Kriterien aus SPEC §10 (Gates A und C). Für 1.0 darf kein Backlog einen Eintrag mit P0, P1 oder P2 enthalten, und Gate A-9 (Löschkette) ist zuerst zu bestehen. Release 1.1: zurückgestellt, keine Zusage (`D-224`).

## Gestufte Erweiterungen nach 1.0 (verbindlich nach SPEC §2.4 und `D-195`)

- **Release 1.1 (Physical AI):** Zurückgestellt, keine Zusage (`D-224`). Die Löschlisten-Sperre bei Wiederherstellung (`E-9`) bleibt Voraussetzung jeder Sicherungsfunktion.
- **Release 1.2 (Gate C, `D-204`):** `contextra-adapt` im Schattenmodus (`Velocity-PI`, Homöostat, `JSD-CUSUM` + `Catoni-CUSUM`, `Cholesky-Discounted-LinUCB`, `FC-TS`, `Online-ACI`, `IPS`, `Replicator`), `DiskANN`, `RaBitQ`, Konsolidierung Stufe 2 + `GASP`, `KV-Cache`/`KIVI`, `contextra-py`, optionales Ring-4-`contextra-egress-guard`.
- **Dauerhaft ausgelagert / gestrichen (`D-200`, `D-201`, `D-208`):** `contextra-gui` (ausgelagert), Legacy-2PC / `TxBuffer` / SSI, WASM-Merge-Operator, wählbare Storage-Backends (`redb`/`sled`; `redb`-Hybrid `H1`/`H3` verworfen, `F2` bleibt ausschließlich schlafender Notfall-Fallback in `D-207 §1.5`), WAL-Segment-Recycling und `mmap`-Lesepfad (`D-207`).
