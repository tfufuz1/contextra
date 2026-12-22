# D-222 — Vertrag der Löschkette über alle Crates

**Status:** Angenommen 2026-12-22 · **Ergänzt:** `D-197`, `D-203`, `D-211`, `D-215`, `D-216`, `D-219`, `D-221` · **Ersetzt:** in `B-554` den Ansatz „gesalzener Hash je gelöschter Quelle und eigener WAL-Satz“ · **SPEC:** §9.2, §9.3

## Kontext

`Purged` stützt sich heute auf fünf Scanner (WAL, MemTable, SSTables, Text- und Vektorsegmente). Sie lesen nur Dateien, die das `MANIFEST` nennt, und den Quellenkatalog gar nicht. Dokumentschlüssel bleiben deshalb in `actor_state-*.bin`, und Altdateien können unbemerkt liegen bleiben. Außerdem melden Fassade, CLI und MCP an einzelnen Stellen mehr, als belegt ist.

## Verworfen

- **Gesalzener Hash je gelöschter Quelle im Katalog:** Dokumentschlüssel haben wenig Entropie, und das Salz läge im selben Verzeichnis. Der Hash dient nur dem Schutz vor wiederverwendeten Versionen; dafür genügt eine Zahl je Collection.
- **`Purged` bei Hardlinks verweigern:** Ein zweiter Name außerhalb des Datenverzeichnisses ist von uns nicht entfernbar. Der Auftrag bliebe für immer offen.
- **Auf Single-Truth-8R warten:** Die Lücken betreffen den ausgelieferten Kern. Nur was am neuen Format hängt, wartet.

## Festlegung

1. **Bedeutung von `Purged`.** Zur gelöschten Quelle gibt es in keiner aktiven Datei im `data_dir` mehr Text, Metadaten, Vektoren, Terme, URI oder Dokumentschlüssel, auch nicht als ungeschlüsselten Hash. Was der Store nicht entfernen kann, steht als Ausnahme im Beleg.
2. **Katalog.** Der WAL-Schnitt des Löschlaufs entfernt jede ausgeblendete Quelle, deren Manifestschlüssel im Auftrag liegt, ganz aus dem Katalog. Je Collection bleibt `version_floor`, die höchste Version entfernter Quellen; neue Dokumente beginnen darüber. Snapshot (`ACT8`) und WAL-Checkpoint wechseln im selben `MANIFEST`-Satz. `ACT7` bleibt lesbar; seine `Purged`-Einträge gehen in `version_floor` auf.
3. **Inventar.** Vor dem Siegel gehört jede Datei im `data_dir` zum `MANIFEST` oder zu einer festen Positivliste im Store. Überzählige Store-Dateien werden über `pending-delete.list` entfernt. Bleibt eine übrig, gibt es kein Siegel. Unbekannte fremde Dateien werden nicht gelöscht, sondern verhindern das Siegel mit einer Meldung, die den Dateinamen nennt.
4. **Entfernen.** Jede Datei, die gelöschte Inhalte tragen kann, wird nur über `pending-delete.list` entfernt, auch beim Öffnen. Ein gescheitertes `unlink` oder `sync_dir` ist nie nur eine Warnung.
5. **Zeugen.** Zu den fünf Schichten kommen Katalog und Inventar. Jede Schicht hat eine Positivkontrolle. Eine fehlende Schicht verhindert das Siegel.
6. **Hardlinks.** Hat eine zu entfernende Datei mehr als einen Namen, wird sie entfernt und die Ausnahme `ExternalHardlink { files }` eingetragen. Das präzisiert „`st_nlink == 1` prüfen“ in `SPEC §9.2` Nr. 3; der Text dort wird mit `B-571` angepasst.
7. **Beleg.** Er entsteht erst nach `Completed`, im selben Commit für alle Dokumente des Auftrags, und trägt Auftragskennung, Zeit, Ausnahmen und die Zahl behaltener Ableitungen. Danach erst wird der Plan im Journal vergessen. Alte Belege ohne Ausnahmenliste gelten als „Ausnahmen unbekannt“.
8. **Kennungen.** Auftragskennung und `subject_hash` sind geschlüsselt (`install.key`, eigene Domäne je Zweck), nie ein bloßer Hash. Berichte ohne Klartext nennen Quellen nach Position und Auftragskennung.
9. **Gemeldete Stufe.** Keine Schnittstelle meldet `Purged`, wenn eine eigene Prüfung einen Rest findet; dann ist die Stufe `Purging`. Nach der Annahme heißt jeder Abbruch „offen“ (`DurabilityOutcomeUnknown`), nie „nicht geschehen“.
10. **Wiederaufnahme.** Ein nicht lesbarer Datensatz oder eine nicht lesbare Absicht hält nur das eigene Dokument auf, nie andere Löschungen. Er bleibt im Rückstand sichtbar.
11. **Schlüssel.** Reihenfolge: `Gated` dauerhaft → Schlüssel widerrufen (`KeysDestroying`, `D-215`) → Dateien bereinigen → Siegel → `Completed` → `DeletionProof` v4 → Beleg. Ein gescheiterter Widerruf hält den Auftrag in `KeysDestroying`. Schlüsselwiderruf allein ergibt nie `Purged`.
12. **`LegalHold`.** Bis zur Umschlüsselung auf den `Hold-DEK` gibt es keine Schnittstelle, die einen Hold setzt. Ein Auftrag mit `holds > 0` erhält kein `Purged`-Siegel; er endet später in `Restricted`.
13. **Freigabestand.** Nr. 1 bis 10 gelten für den heutigen Kern und sind sofort zu bauen. Nr. 11 und 12 folgen erst nach `B-307` und mit Single-Truth-8R (Go nach `B-1060`). Bis dahin bleibt `CryptoErased` überall `CapabilityUnsupported`.

## Grenzen der Zusage

- Wie `SPEC §9.2` Nr. 7: nur aktive Dateien im `data_dir`; Prozessspeicher, Swap, Sicherungen und Flash-Reste sind ausgenommen.
- `install.key` liegt im Datenverzeichnis. Wer es samt Schlüssel besitzt, kann geratene Dokumentschlüssel gegen Belege prüfen.
- Bis Nr. 11 umgesetzt ist, bleiben alte Sicherungen nach einer Löschung mit der damaligen Passphrase lesbar.
- Collection-Namen sind Konfiguration und werden durch das Löschen eines Dokuments nicht entfernt.

## Abnahme

`B-1003`: Kanarien-Bytes in Text, Metadaten, URI, Dokumentschlüssel und Abschnittskennung; Löschung über Fassade, CLI und MCP; Bytesuche mit Positivkontrolle in allen Dateien, vor und nach Neustart; Absturz an jeder Schreib- und Entfernungsstelle ergibt nach dem Öffnen `Purged` ohne Rest oder einen sichtbar offenen Auftrag. Rote Tests je Teil stehen bei den Einträgen `B-554`, `B-571`, `B-731`, `B-732`, `B-756`, `B-804` und `B-854`.
