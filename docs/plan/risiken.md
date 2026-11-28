---
title: "Risiken und Gegenmaßnahmen"
kind: plan
status: informativ
---

# Risiken

### 10.4 Risiken

| Risiko | Gegenmaßnahme |
| --- | --- |
| Manifest-Formatwechsel verliert Daten | Migrationstest, `MANIFEST.v1.bak`, Fixture |
| `#![deny(dead_code)]` im Store bricht Teilauslieferung | Pakete so schneiden, dass jedes verdrahtet ist |
| Erase-Compaction erzeugt hohe I/O-Last | `IoBudget`, Koaleszenz, Fortschritt im Journal |
| Gate-Tabelle wächst, Lesepfad wird langsamer | Gate-Ende nach Witness 0 (I-9), Intervalle |
| Vektor-Rewrite senkt Recall | Recall-Guard, Teil-Rebuild |
| Altbestand ohne Provenienz | Ausweis als Ausnahme im `SealReceipt` |
| Tests als Root ausgeführt (Berechtigungstests) | CI als Nicht-Root (CHK-01) |
| Löschzusage wirkt höher als belegt (FND-ERA-48) | `required_layers`, I-6 erzwingen |

---


| Schritt | Inhalt | Risiko / Gegenmaßnahme |
| --- | --- | --- |
| 1 | WP-STO-01 (Port) und WP-STO-08-Grundgerüst (CrashVfs für WAL/Manifest) | Verhalten unverändert; die Crash-Matrix wird zuerst **rot** und zeigt FND-STO-01/FND-STO-04/FND-STO-05 reproduzierbar. Erst dann Fixes. |
| 2 | WP-STO-02 + WP-STO-03 als ein PR-Paar | Formatwechsel ⇒ Migrationstest, `MANIFEST.v1.bak`, Release-Note „kein Downgrade“. |
| 3 | WP-STO-04 | Neuer Lock-Rang ⇒ Loom-Modell vor dem Merge. |
| 4 | WP-STO-05, S6, S7 | Mechanisch; je Paket kompilierbar und `dead_code`-frei. |

**Hotfix-Option vor dem großen Umbau (klein, sofort):** in `compaction/engine.rs` den Rollover-Aufruf temporär entfernen oder per Konfiguration deaktivieren (FND-STO-01/FND-STO-02 verschwinden, Manifest wächst nur), und in `recovery.rs` den Orphan-Zweig von „skipping“ auf Quarantäne umstellen (FND-STO-07). Beides ist ohne Formatänderung möglich.


| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Pipeline verliert Daten über die Rotation (INV-W4) | **P0** | Drain-Barriere, Loom M3, Fault-Test; Feature-Flag `commit_pipeline`, Default aus bis 20 Nachtläufe grün |
| Abbruch nach Einreihen reißt Lücke in die HMAC-Kette (INV-W5) | **P0** | detachter Commit-Task; Test mit Drop des Aufrufers an jeder `await`-Stelle (Fault-Hook) |
| Sichtbarkeit: `publish_visibility` bildet das Maximum über `TxId`, Ticket-Reihenfolge kann abweichen | Snapshot-Anomalien **\[?\]** | `ops/read.rs` lesen und Modell M3 erweitern, **vor** WP-STO-11 |
| Fenster wird zur reinen Obergrenze | Latenzverhalten für Nutzer ändert sich | Release-Note, `config.rs`-Doku, alte Baselines verwerfen (WP-STO-09.5) |
| Loom-Zustandsexplosion | Läufe terminieren nicht | ≤ 3 Threads, kleine Kerne, Preemption-Bound, Modell je Invariante |
| Messhost verrauscht (Swap, CV > 30 %) | Fehlentscheidung | Entscheidungen nur auf validiertem Medium, Median und MAD (Plan WP-C5/C7) |


- Format-v3-Umstellung berührt Header, Offsets und Reader; Fixtures und Fuzzing vor dem Merge sind Pflicht.
- RCU-Reader erhöhen Speicherbedarf während Rebuild (zwei Cores gleichzeitig). Bestehende `ram_reduction`-Tests als Gate nutzen.
- Befunde mit **\[zu verifizieren\]** sind vor Beginn des jeweiligen WP durch einen Build/Test-Lauf zu bestätigen; die Toolchain (laut `CLAUDE.md` über conda-forge, Rust 1.89) stand in dieser Sitzung nicht zur Verfügung.
