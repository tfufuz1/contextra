# TASKS.md — `contextra-gui`

## `G.1` Lesen (Gate: `GUI-A1`, `GUI-A2`)
- [ ] `E7` entscheiden: Lizenzen/Advisory erlauben, anderes Framework oder zurückstellen (Nutzerentscheidung).
- [ ] `FacadeBackend::{search, document}`; `source` aus Metadaten; Test mit echter Datenbank.
- [ ] Ansichten Suche, Dokument, Statusleiste (Herkunft, Zeit über `Clock`).
- [ ] `GUI-A1`, `GUI-A2` zuerst rot sehen (R-12), dann grün.
- [ ] CI: Feature-Läufe aus `AGENTS.md` auf drei OS; `cargo deny --all-features`.
- [ ] Benchmark mit Schwelle (`docs/SPEC.md` §3.3, Ausnahme `E-47`).

## `G.2` Löschen (Gate: `GUI-A3`, `GUI-A4`)
- [ ] Engine liefert die Dokumentzahl im Löschplan (V11), eigenes PR im Engine-Scope.
- [ ] `FacadeBackend::{erase_plan, erase, erase_status}`, `DropCollection`-Command mit Namenseingabe.
- [ ] Status im Hintergrund pollen.
- [ ] Nach `F0.3`: `SINGLE_DOCUMENT_DELETION_ENABLED` aufheben, Bestätigungsdialog, Test „gechunktes Dokument löschen, Suche leer“.
