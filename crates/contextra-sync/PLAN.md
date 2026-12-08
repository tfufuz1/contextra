<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-sync`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-sync` (`crates/contextra-sync`) |
| Ring/Klasse | 0 / A |
| Disposition | verschmelzen in `contextra-store` (`D-128`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | stabil, klein |
| Entscheidungen | D-128, D-82, D-109 |
| Befunde | – |
| SPEC | §3.1, §3.2 |

## 2. Zweck und Abgrenzung

Fassade über `parking_lot` (Normalbau) und `loom` (`cfg(contextra_loom)`), damit Loom-Tests dieselben Lock-Typen sehen.

**Nicht Aufgabe dieses Crates:**

- Eigene Lock-Algorithmen
- Rangprüfung (liegt in `store/src/lsm/lock_order.rs`)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **3** Rust-Dateien, **149** Zeilen gesamt, davon **103** unter `src/`, **8** `pub fn`. 2 Testdateien.

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Loom-Fassade | ✔ | ✔ | ✔ | – | `src/lib.rs` |
| als Modul `store/src/sync.rs` | ✔ | ✗ | ✗ | – | `V3R` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | entfällt | – |
| Nutzer | `store` | – | einziger Nutzer |

## 5. Zielarchitektur

Nach `V3R` existiert das Crate nicht mehr. Inhalt: `crates/contextra-store/src/sync.rs` mit identischen Typnamen; `use contextra_sync::…` wird `use crate::sync::…`.

## 6. Datenformate und Persistenz

Keine.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Poison | `parking_lot` kennt kein Poisoning; Loom-Typen spiegeln das | Loom-Tests `store` |
| EIO, ENOSPC, Abbruch | nicht anwendbar | – |

## 8. Invarianten und Garantiegrenzen

1. **I-SYNC-1** Normalbau und Loom-Bau exportieren dieselben Namen.
2. **I-SYNC-2** Kein `unsafe`.

## 9. Öffentliche API

8 `pub fn` (Konstruktoren der Lock-Typen); nach `V3R` crate-intern in `store`.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V3R` | Datei nach `store/src/sync.rs`, Imports umstellen, Crate, Workspace-Eintrag und `capabilities`-Eintrag entfernen (Register Teil 9) | `tests/arch`: `contextra-sync` in der Liste entfernter Crates (rot: existiert) | Loom `loom_gate`, `loom_txn` grün | S | 100 % |

## 11. Teststrategie

- Bestehende Loom-Tests des Stores laufen unverändert: `RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-store --release --test loom_gate` und `--test loom_txn`.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Loom L1–L3 | s. Teststrategie | grün | ✔ (vor Umzug) |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `cfg`-Name geht beim Umzug verloren | Loom-Tests testen Normalbau | Gate prüft `cfg(contextra_loom)` in `store/src/sync.rs` |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | geht in `store` auf (sync Schritt 1) | `crates/contextra-store/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-128 |
