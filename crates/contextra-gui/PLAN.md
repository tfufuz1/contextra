# PLAN — `contextra-gui`

> Rev. 10 · Stand 2026-12-07 · HEAD `55e121e26` · Ring 4/C · Alpha, zurückgestellt nach 1.0 (`D-85`)
> Norm: `docs/SPEC.md` §8.10; `D-65`, `D-85`. Alte Fassung (Vorbedingungen `V1`…`V11`, Stufe 3): `git show ad9f3cd99:crates/contextra-gui/PLAN.md`.

## Auftrag

Lokale Oberfläche als Bibliothek. `eframe` liegt nur hinter dem Feature `window`. Die GUI ruft die Fassade über einen Worker-Thread und hat keine eigene Datenlogik.

## Schichten

| Modul | Stand |
| --- | --- |
| `api`, `state`, `actions`, `worker`, `backend::mock` | Grundlage fertig |
| `backend::facade` | echt: `open`, `health`, `collections`, `search`, `document`, `close`; Löschpfad (`G.2`) `NotImplemented` |
| `app`, `views` | Suche, Dokument, Diagnose, Statusleiste fertig; Löschansicht Platzhalter (`G.2`) |

## Regeln

- **GU-1** Dokument lesen nur über einen Snapshot (`CommitSeq`), nie über `Collection::get` mit `u64::MAX`.
- **GU-2** Suche ohne Embedder läuft über `Collection::query().text().k().execute()` (nicht über `Collection::search_text`: deprecated und braucht einen Embedder); es gibt keinen stillen Rückfall von Hybrid auf Text.
- **GU-3** Löschdialog-Text ist per Test gegen verbotene Aussagen geschützt („sicher gelöscht“, „unwiederherstellbar“, „DSGVO“, SSD, Swap, Backups als Zusage).
- **GU-4** Nach einem Fehler folgt keine automatische Folgeaktion. `InvalidInput` bedeutet nicht „kein Embedder“.
- **GU-5** Nur Collection-Namen aus der Liste verwenden (`collection_for_tenant` legt sonst an).

## Arbeit

| ID | Inhalt | Abhängig von | Gate |
| --- | --- | --- | --- |
| `E7` | **Entschieden (`D-85`):** 0 Advisory-Ausnahmen in `deny.toml` (`P5`/`R-7`); `contextra-gui` bleibt hinter Feature `gui` (Default aus) zurückgestellt bis eine Advisory-freie `eframe`-Version vorliegt | – | – |
| `G.1` | Nach 1.0 (`D-85`): `FacadeBackend::{search, document}`; Ansichten Suche, Dokument, Statusleiste (**Code fertig**, `GUI-A1`/`GUI-A2` grün); offen: CI drei OS, Bench | Advisory-freies `eframe`, `F0.5` | `GUI-A1`, `GUI-A2` |
| `G.2` | Nach 1.0: `erase_plan`/`erase`/`erase_status`, `DropCollection` mit Namenseingabe; Status pollen | `G.1`, `V3` (Dokumentmodell), `F1.2`, Engine liefert Dokumentzahl im Löschplan | `GUI-A3`, `GUI-A4`; Test „gechunktes Dokument löschen, Suche leer“ |

Stufe 3 (`G.3`, Agent-Intents) ist endgültig verworfen (`D-85`).
