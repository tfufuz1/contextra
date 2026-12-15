# D-182 — Publikation und Aufräumen von Segmentdateien

**Status:** Angenommen, Kern umgesetzt in `e6b927ae6` · **SPEC:** §4 R-4, §5.1

## Kontext
Ein Merge schrieb seine Ausgabe früher direkt ins Datenverzeichnis. Ein gleichzeitiger Flush konnte sie beim Aufräumen löschen, obwohl das Manifest sie danach referenzierte. Nach einem Neustart konnte zudem ein Dateiname erneut vergeben werden. Die Robotik-Analyse führt beides als offen (A-01, A-02). **Am HEAD ist beides behoben:** Merge nach `staging/`, Umbenennen unter `flush_mutex`, gemeinsame Namensvergabe für Flush, Merge und Purge, Leeren von `staging/` beim Öffnen. Die vier Tests in `crates/contextra-store/src/lsm/tests/segment_merge_tests.rs` sind grün (**Verifiziert**).

## Optionen für das Aufräumen
- **A: Nur über eine Liste gelöschter Dateien.** Verworfen: Nach einem Absturz fehlen Einträge, Reste blieben für immer liegen.
- **B: Verzeichnisinhalt minus Manifest-Referenzen, unter `flush_mutex`.** Gewählt: heilt sich selbst und ist korrekt, weil keine unveröffentlichte Datei im Datenverzeichnis liegt.

## Entscheidung
1. Reihenfolge: Schreiben und `fsync` in `staging/` → `flush_mutex` → Fenster erneut prüfen → eindeutigen Namen wählen → `rename` → `sync_dir` → Manifesteintrag → alte Dateien entfernen.
2. Ein Name ist nur frei, wenn er weder im Manifest noch im Verzeichnis noch in `pending-delete.list` steht. `choose_unique_segment_name` ist die einzige Vergabestelle.
3. Jede neue abgeleitete Dateiart, die außerhalb von `flush_mutex` entsteht, geht über `staging/`.
4. Ein Löschen darf nie eine vom Manifest referenzierte Datei treffen. `pending-delete` prüft das zusätzlich.
5. Fehlgeschlagenes Aufräumen wird gezählt (`cleanup_failed_total`) und von `doctor` gemeldet. Heute wird es nur teilweise geloggt, in `crates/contextra-store/src/lsm/recovery.rs` an mehreren Stellen gar nicht (**Soll**, `B-41`).

## Abnahme
- Regressionstests oben bleiben grün.
- Soak mit 100.000 Dokumenten, Öffnen und `doctor` ohne Befund, zehnmal in Folge (**Ungeprüft**, `B-40`).
- Loom-Modell für Merge, Flush und `pending-delete` (**Soll**, `B-40`).
