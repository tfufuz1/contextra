# D-193 — Löschgarantie und Sicherungen

**Status:** Angenommen, Umsetzung `B-51` · **Ergänzt:** `D-101` · **SPEC:** §5.2, §8.6

## Kontext
Die Löschgarantie gilt für aktive Dateien im `data_dir`, nicht für Checkpoints. `contextra-checkpoint` klont `*.sst` bevorzugt per Hardlink (`crates/contextra-checkpoint/src/hardlink_cloner.rs`). `erase` schreibt Dateien neu und entfernt den alten Namen. Der Inhalt bleibt damit über den zweiten Link erhalten. Das folgt aus der Semantik von Hardlinks (**Statisch geprüft**, ohne Test). Das Crate ruht und hängt nicht am Produkt.

## Entscheidung
1. 1.0 liefert **keine** Checkpoint-Funktion. Eine Sicherung ist eine Kopie des `data_dir` nach `close()`.
2. Checkpoints werden erst freigegeben, wenn es eine Löschliste gibt: Jede Sicherung kennt ihren Stand, und eine Wiederherstellung wendet alle späteren Löschungen an, **bevor** gelesen werden kann.
3. Im Profil `Regulated` sind Hardlink-Klone unzulässig.
4. Löschbericht und Doku nennen Sicherungen ausdrücklich als nicht erfasst.
5. `verify-erased` meldet, wenn eine geprüfte Datei mehr als einen Hardlink hat.

## Abnahme
Test: Hardlink auf ein Segment, `erase`, Inhalt im Klon noch vorhanden und von `verify-erased` gemeldet. Vor jeder Freigabe von Checkpoints: Wiederherstellung eines alten Stands zeigt gelöschte Dokumente nie.
