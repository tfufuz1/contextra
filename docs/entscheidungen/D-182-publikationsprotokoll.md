# D-182 — Publikation und Aufräumen von Segmentdateien

**Status:** Gilt bis Abschluss von Phase 3 (`Single-Truth-8R`, [`D-211`](D-211-single-truth-8r-architekturentscheid.md)); wird in Phase 3 (`WS-4` `C4.1`–`C4.3`) durch atomares `MANIFEST` v3 + `DurableFileWitness` (ohne `CSG2`/`segment_merge`/`staging/`) abgelöst · **SPEC:** §5.1, §5.8

**Was sich ändert (`D-211` / `D-207`):** In **`Single-Truth-8R`** (`D-211`) entfallen `CSG2`-Segmente, `segment_merge` und `staging/` ersatzlos; SSTables werden über `DurableFileWitness` (`fdatasync` + `sync_dir`) und atomares `MANIFEST` v3 (`MANIFEST.{gen:016x}.tmp -> pwrite -> fdatasync -> rename -> sync_dir`) veröffentlicht. Im bedingten Fallback `O2` (`Format 9S`, `D-207`) entfällt auch das Manifest zugunsten von `store.sb`. Das Aufräumen nach Option B (Verzeichnis minus Referenzen) bleibt als Grundprinzip erhalten.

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
