<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-gui`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-gui` (`crates/contextra-gui`) |
| Ring/Klasse | 4 / C |
| Disposition | zurückstellen nach 1.0 (`D-144`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Alpha-Grundgerüst |
| Entscheidungen | D-144, D-65, D-85 |
| Befunde | `W-51` |
| SPEC | §8.10 |

## 2. Zweck und Abgrenzung

Lokale Oberfläche für IT-Verantwortliche: Suche, Diagnose, Löschung. Nach 1.0.

**Nicht Aufgabe dieses Crates:**

- Teil von 1.0
- Ingest, Netzwerk, Steuerung durch Agenten

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **17** Rust-Dateien, **2307** Zeilen gesamt, davon **2070** unter `src/`, **15** `pub fn`. 1 Testdatei.

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Grundgerüst `G.0` | ✔ | ✔ | ◐ | – | Feature `window`/`mock` |
| außerhalb des Workspace | ✔ | ✗ | – | – | `F1.9` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `contextra`, `types` | unverändert (bei Wiederaufnahme) | – |
| Nutzer | `cli` (Feature `gui`) | – | `D-144` |

## 5. Zielarchitektur

Unverändert nach SPEC §8.10, sobald wieder aufgenommen. Bis dahin: Verzeichnis bleibt, `[workspace] exclude` enthält es.

## 6. Datenformate und Persistenz

Keine.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| alle | nicht anwendbar bis zur Wiederaufnahme | – |

## 8. Invarianten und Garantiegrenzen

1. **I-GUI-1** `cargo deny check` des Workspace sieht `eframe` nicht.

## 9. Öffentliche API

Keine im 1.0-Umfang.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 0.** `D-165`: aus dem Repository auslagern (statt nur aus `members`); Löschen von Dateien erst nach Sicherung bzw. Freigabe. Schritt 2 entfällt.

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F1.9` | Aus `members`/`default-members` in `exclude`; Gegenstück `cli` Schritt 4 | `cargo metadata` listet `contextra-gui` nicht (rot) | `cargo deny` ohne `eframe`-Ausnahme | S | 0 % |
| 2 | nach 1.0 | Wiederaufnahme nach §3.3 mit Advisory-freiem `eframe` | `GUI-A1`…`A4` | Kriterien §3.3 erfüllt | L | 0 % |

## 11. Teststrategie

- Bei Wiederaufnahme `GUI-A1`…`GUI-A4` (SPEC §10.4).

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Advisory-frei | `cargo deny check` | keine Ausnahme | rot bis `F1.9` |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Code veraltet außerhalb des Workspace | Aufwand bei Wiederaufnahme | akzeptiert; Funktionsumfang klein |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-cli` | verlässt den Workspace (gui Schritt 1) | `crates/contextra-cli/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-144 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
