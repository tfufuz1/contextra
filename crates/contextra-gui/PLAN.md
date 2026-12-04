# PLAN.md — `contextra-gui`

Abgeleitet aus der GUI-Spezifikation vom 2026-12-03, korrigiert gegen den Code. Norm: `docs/SPEC.md` §8.10.

## 1. Schichten
| Modul | Aufgabe | Stand |
| --- | --- | --- |
| `api` | Commands, Events, Ansichtstypen | Grundlage fertig |
| `state` | `UiState`, `DbState`, veraltete Suchantworten verwerfen | Grundlage fertig |
| `actions` | Klick → Command, Sperren, `k` 1…50 | Grundlage fertig |
| `worker` | Thread, Laufzeit, Kanäle 32/256, Plan-Bindung, Schließen 10 s | Grundlage fertig |
| `backend::facade` | Fassade | `open`, `health`, `collections`, `close` echt; Rest `NotImplemented` |
| `backend::mock` | Demo-Daten (Feature `mock`) | fertig |
| `app`, `views` | eframe (Feature `window`) | Platzhalter |

## 2. Ansichten
Kopfleiste (Verzeichnis, Zustand, Suchmodus), Seitenleiste (Collections; Anzahl nur wenn bekannt), Statusleiste (Hinweis; später letzte Aktion mit Herkunft „Nutzerklick“), Reiter Suche, Dokument (G.1), Löschen (G.2), Diagnose (nur lesend). Treffer: ID, Collection, Score (2 Stellen), Signale, Quelle aus `metadata.source` oder „keine Quelle gespeichert“, Aktion „Dokument öffnen“.

## 3. Aktionen
| Aktion | Engine-Aufruf | Bestätigung | Paket |
| --- | --- | --- | --- |
| Collections | `list_collections_for_tenant` (nicht `list_collections`) | – | umgesetzt |
| Zustand | `stats()` (zählt nur Collection `default`) | – | umgesetzt |
| Suche | `Collection::search_text`; Hybrid nur mit Embedder | – | G.1 |
| Dokument öffnen | Snapshot-Lesen, nie `Collection::get` (`u64::MAX`) | – | G.1 |
| Dokument löschen | gesperrt bis `D-49` | Dialog | G.2 |
| Löschplan | `erase_dry_run` | – | G.2 |
| Löschen | `erase(.., EraseOptions)`; Default `AwaitLevel::Gated` | Dialog mit Plan | G.2 |
| Löschstatus | `erase_status`, im Hintergrund pollen, G1 und G3 getrennt | – | G.2 |
| Collection löschen | `drop_collection` (delegiert an `drop_collection_with_erasure`, gleichwertig) | Namen eintippen | G.2 |
| Text einfügen | `insert`, optional | – | G.2 |

`collection_for_tenant` legt fehlende Collections an: nur Namen aus der Liste verwenden.

## 4. Fehler
`error.rs::GuiError::from_engine` ist die Tabelle. Sperre nur per Textpräfix, bis `AlreadyLocked` existiert (V3). `InvalidInput` bedeutet **nicht** „kein Embedder“: Der Suchmodus folgt aus der Konfiguration. Nach einem Fehler keine automatische Folgeaktion; der Löschplan bleibt.

## 5. Löschdialog
Text in `text.rs::erase_dialog`, durch Test gegen verbotene Aussagen geschützt („sicher gelöscht“, „unwiederherstellbar“, „DSGVO“, SSD, Swap, Backups als Zusage).

## 6. Vorbedingungen (Stand 2026-12-03)
| Nr. | Inhalt | Stand |
| --- | --- | --- |
| V1 | `eframe` unter 1.89.0 | **belegt** (0.33.3, `glow`) |
| V2 | `cargo deny` mit `eframe` | **rot** mit `--all-features`: `BSL-1.0` (`clipboard-win`, `error-code`), `OFL-1.1`/`Ubuntu-font-1.0` (`epaint_default_fonts`), `RUSTSEC-2026-0192` (`ttf-parser`) |
| V3 | typisierter Lock-Fehler | offen; Textvergleich durch `tests/facade.rs` belegt |
| V4/V5 | Embedder; Verhalten ohne | `hybrid_search` verlangt einen Vektor, kein automatischer Rückfall; GUI wählt `search_text` |
| V6 | Mandant | `TenantId(1)`, wie MCP und `D-37`; im Code ist `TenantId::DEFAULT` noch `0` (`F3.1`) |
| V7 | `erase` auf Dokumentebene erfasst Chunks | **nicht erfüllt** (`erasure/api.rs:93-133`): nur Basisschlüssel |
| V8 | Default `AwaitLevel` | **belegt**: `Gated` |
| V9 | Metadatenvertrag Quellen | offen (`D-50`) |
| V10 | atomares Dokumentmodell | offen (`F0.3`) |
| V11 | Dokumentzahl im Löschplan | **neu**: `ErasePlanSummary::docs` ist bei Collection-Zielen 0; ohne echte Zahl erkennt die Plan-Bindung neue Dokumente nicht und `GUI-A4` ist unerfüllbar |

## 7. Stufe 3 (gesperrt)
Agent-Intents erst nach `E1`/`E2`. Rahmen, falls beschlossen: flache Komponentenliste mit ID-Verweisen, fail-closed-Validierung (letzte gültige Oberfläche bleibt), Klartext, geschlossene Aktionsliste, kein `PlanToken`. Der Intent-Kanal braucht entweder einen MCP-Modus ohne Datenbank oder ein Sidecar, das die Sperre hält.

## 8. Plattform
Linux zuerst (X11/Wayland, `xkbcommon` zur Laufzeit). Windows: `/STACK:8388608` über `build.rs` (nur `msvc`) im CLI vor Auslieferung. macOS: Signierung erst mit Installer. Keine Plattform ist mit Fenster getestet.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- Nicht in der Evidenz (Crate neuer als der Lauf).
- Umfang: ≈1 425 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): nicht belegt (Abhängigkeit zur Engine).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testabdeckung

- Abdeckung der UI-Zustandslogik ohne Fenster; `GUI-A1`…`A4`.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 71,8 %.
