# D-193 — Löschgarantie und Sicherungen

**Status:** Angenommen, revidiert 2026-12-17 (`D-207`), Umsetzung `B-51` · **Ergänzt:** `D-101` · **SPEC:** §9.2

## Kontext
Die Löschgarantie gilt für aktive Dateien im `data_dir`, nicht für Sicherungen. Begriffe: Eine **Sicherung** ist eine Kopie außerhalb des `data_dir`. Ein **Store-Checkpoint** (`ckpt-<id>.cckp`, `D-207`) ist dagegen eine aktive Datei und fällt unter die Löschgarantie. `contextra-checkpoint` klont `*.sst` bevorzugt per Hardlink (`crates/contextra-checkpoint/src/hardlink_cloner.rs`). `erase` schreibt Dateien neu und entfernt den alten Namen. Der Inhalt bleibt damit über den zweiten Link erhalten. Das folgt aus der Semantik von Hardlinks (**Statisch geprüft**, ohne Test). Das Crate ruht und hängt nicht am Produkt.

## Entscheidung
1. 1.0 liefert **keine** Sicherungsfunktion. Eine Sicherung ist eine Kopie des `data_dir` nach `close()`.
2. Sicherungen auf Basis von Store-Checkpoints werden erst freigegeben, wenn es eine Löschliste gibt: Jede Sicherung kennt ihren Stand, und eine Wiederherstellung wendet alle späteren Löschungen an, **bevor** gelesen werden kann.
3. Im Profil `Regulated` sind Hardlink-Klone unzulässig.
4. Löschbericht und Doku nennen Sicherungen ausdrücklich als nicht erfasst.
5. Innerhalb des `data_dir` hält der neue Kern zwei Store-Checkpoints. Vor `Purged` werden deshalb zwei neue veröffentlicht, sodass keiner mehr auf gelöschte Daten zeigt (`INV-DELETE-4`).
6. `verify-erased` meldet, wenn eine geprüfte Datei mehr als einen Hardlink hat.

## Abnahme
Test: Hardlink auf ein Segment, `erase`, Inhalt im Klon noch vorhanden und von `verify-erased` gemeldet. Vor jeder Freigabe von Sicherungen: Wiederherstellung eines alten Stands zeigt gelöschte Dokumente nie.
