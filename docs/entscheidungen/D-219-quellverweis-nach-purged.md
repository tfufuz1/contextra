# D-219 — `Purged` entfernt den Quellschlüssel aus behaltenen Ableitungen

**Status:** Angenommen 2026-12-22 · **Ergänzt:** `D-202`, `D-203` · **SPEC:** §9 (Ableitungskaskade)

## Kontext

Ein abgeleitetes Dokument nennt seine Quellen in `_ctx.relations` (`derived_from`) mit deren Dokumentschlüssel. Behält der Aufrufer die Ableitung (`DerivedPolicy::Keep`), stand der Schlüssel der gelöschten Quelle nach `Purged` weiter auf der Platte und nach dem Neustart im Ableitungsindex. Dokumentschlüssel sind oft Dateinamen oder Personalnummern, also personenbezogen. Dasselbe galt für `purge` nach einem Ausblenden.

## Verworfen

- **Hash statt Schlüssel:** Dokumentschlüssel haben wenig Entropie, ein Hash ist durch Raten umkehrbar. Ein geschlüsselter Hash hätte keinen Leser, denn die Quelle gibt es nicht mehr.
- **Rest als Ausnahme im Löschbeleg:** Der Beleg meldete dann dauerhaft einen Rest, den wir entfernen können.
- **Verweis ersatzlos streichen:** Aus A entstand B, aus B entstand C. Wird B mit `Keep` gelöscht, fände eine spätere Löschung von A das Dokument C nicht mehr, obwohl es Inhalt von A enthält.

## Festlegung

1. Bevor eine Quelle mit `Keep` bis `Purged` gelöscht wird, schreibt die Engine jede unmittelbare Ableitung neu. An die Stelle des Quellschlüssels treten die eigenen Quellen der gelöschten Quelle; hat sie keine, entfällt der Verweis. Text, Metadaten, ACL, Taint und Vektor bleiben gleich, die Version steigt um eins.
2. Die alten Fassungen der Ableitung, auch in abgelösten Generationen, tragen den Schlüssel noch und werden physisch entfernt. Der Commit der neuen Fassung enthält dafür die Löschabsicht; nach einem Absturz holt der Wiederaufnahme-Worker es nach.
3. Eine nur noch ausgeblendete Ableitung wird ganz entfernt und zählt nicht als behalten.
4. `purge` (`purge_retired`) tut dasselbe für jedes Dokument, das dabei ganz verschwindet.
5. Reihenfolge: erst die Ableitungen, dann die Quelle. Bricht der Lauf ab, steht die Quelle noch und derselbe Aufruf setzt fort.

## Grenzen der Zusage

- Gilt für das Feld `derived_from`. Steht der Schlüssel im Text, in der URI oder im Namen einer Relation der Ableitung, ist das deren Inhalt; dafür gibt es `Cascade`.
- `erase(Document)` und `erase_batch` ohne `EraseOptions` prüfen keine Ableitungen und lassen Verweise stehen. Fassade, MCP und CLI nutzen den Weg mit Optionen.
- Schreibt der Aufrufer eine Ableitung mit dem alten Schlüssel neu, steht er wieder darin.
- Übernimmt ein Chunk so viele Quellen, dass er `MAX_DERIVED_FROM` (256) überschreitet, wird die Löschung mit `InvalidInput` abgewiesen, statt Herkunft still zu verlieren.
- Dokumentschlüssel in `actor_state-*.bin` betreffen den Store (`B-554`).

## Abnahme

`crates/contextra-engine/tests/relations.rs`: `purged_mit_keep_entfernt_den_quellschluessel_aus_der_ableitung` (Bytesuche mit Positivkontrolle, vor und nach Neustart, mit und ohne Verdichtung), `purge_retired_entfernt_den_quellschluessel_aus_der_ableitung`, `reject_und_keep_sehen_ausgeblendete_ableitungen`.
