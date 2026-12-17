# D-182 — Publikation und Aufräumen von Segmentdateien

**Status:** Gilt für den heutigen Kern (Format 8). Wird nur ersetzt, wenn die Abnahme nach `D-207` Abschnitt 1.5 zum Neubau führt · **SPEC:** §5.1

**Was sich ändert:** Im neuen Kern gibt es kein Manifest, kein `staging/` und kein `flush_mutex`. Dateien mit einmaligen Namen werden gesichert und erst durch den Superblock sichtbar (`D-207` Abschnitt 3.7.3). Das Aufräumen nach Option B (Verzeichnis minus Referenzen) bleibt als Idee erhalten.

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
5. Fehlgeschlagenes Aufräumen wird gezählt (`cleanup_failed_total`) und von `doctor` gemeldet. Heute wird es nur teilweise geloggt, in `crates/contextra-store/src/lsm/recovery.rs` an mehreren Stellen gar nicht (für den neuen Kern **Soll**, `B-532`).

## Abnahme
- Regressionstests oben bleiben grün.
- Der Soak mit 100.000 Dokumenten (`B-40`) läuft in der Abnahme auf diesem Kern (`B-539`, AB-4).
