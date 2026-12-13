# Contextra – Entscheidungsregister Rev. 14 (synchronisiert mit MSA v6.0)

> **Aufgeteilt (2026-12-08).** Diese Datei ist nur der Index. Der Inhalt steht in den Teilen unter `docs/entscheidungen/`. Verweise wie „`docs/ENTSCHEIDUNGEN.md` `D-34`“ bleiben gültig. Kennung suchen: `tools/cc/lookup.sh D-34`.

| Datei | Inhalt |
| --- | --- |
| [`docs/entscheidungen/01-d01-d26.md`](entscheidungen/01-d01-d26.md) | Verifikationsgrenze, Legende, §1 = `D-01`…`D-26` |
| [`docs/entscheidungen/02-d27-d65.md`](entscheidungen/02-d27-d65.md) | §1b `D-27`…`D-37`, §1c `D-38`…`D-45`, §1d `D-46`…`D-65` |
| [`docs/entscheidungen/03-d66-d87.md`](entscheidungen/03-d66-d87.md) | §1f `D-66`…`D-78`, §1g `D-79`…`D-87` (jeweils mit Herleitung) |
| [`docs/entscheidungen/04-d88-d104.md`](entscheidungen/04-d88-d104.md) | §1h `D-88`…`D-97`, §1i `D-98`…`D-103`, §1j `D-104`, `D-105` |
| [`docs/entscheidungen/05-errata-pa-plan.md`](entscheidungen/05-errata-pa-plan.md) | §1e Errata `E-xx` (Wortlaut), §2 Prüfaufträge `PA-xx`, §3 Korrekturen, §4 Umsetzungsplan (historisch) |
| [`docs/entscheidungen/06-rev13-entscheidungen.md`](entscheidungen/06-rev13-entscheidungen.md) | **Rev. 13:** §1k globale Entscheidungen `D-106`…`D-125`, §1l je Crate `D-126`…`D-148`, Nachträge `D-149` (`compact` Phase A/B), `D-150` (Graph-Sichtbarkeit über Scope), `D-152` (Schlüsselzufall nur aus `OsRng`), §1m Supersede-Liste |
| [`docs/entscheidungen/07-rev13-widerspruchsregister.md`](entscheidungen/07-rev13-widerspruchsregister.md) | **Rev. 13:** Widersprüche `W-39`…, Rot-Team-Befunde, Auftragshypothesen `AS-01`…`AS-16` |
| [`docs/entscheidungen/08-rev13-abdeckung-und-bericht.md`](entscheidungen/08-rev13-abdeckung-und-bericht.md) | **Rev. 13:** Abdeckungsmatrix, Zustands-, Fehler- und Besitzmatrix, Statusübertrag, Änderungsprotokoll der SPEC, Abschlussbericht |
| [`docs/entscheidungen/09-capabilities-diff.md`](entscheidungen/09-capabilities-diff.md) | **Rev. 13:** Soll-Änderungen an `capabilities.toml` (nicht angewendet; Übernahme in `F0.5`) |
| [`docs/entscheidungen/10-produktentscheidungen.md`](entscheidungen/10-produktentscheidungen.md) | **Rev. 14:** `D-153`…`D-170` aus `docs/PRODUKTSPEZIFIKATION.md`, §1o Supersede-Liste |

**Namensraum.** `D-xx` bezeichnet ausschließlich Einträge dieses Registers; es ist **nicht** das `D-06` aus einer Konzeptquelle und nicht `V-D6` des Vectors. `W-xx` sind Widersprüche (`W-1`…`W-38` in Teil 5 §3, ab `W-39` in Teil 7). `AS-xx` sind die Hypothesen des Auftrags vom 2026-12-08 (im Auftrag `S-01`…`S-16` genannt; umbenannt, weil `S-xx` im Fehlerinventar schon vergeben ist).

**Supersede-Regel.** Ersetzte Einträge bleiben stehen; ihre Überschrift trägt den Hinweis „Rev. 13: ersetzt/präzisiert durch `D-1xx`“. IDs werden nie wiederverwendet.

**Status (`D-107`).** Ab `D-106` trägt jeder Eintrag die Marker `E` entschieden · `C` im Code · `T` durch Test belegt · `M` durch Messung belegt. Ältere Marker (`◆`, `✔ Code`, `✔ Lauf`, `✔ Evidenz`) sind in Teil 8 §4 übertragen.
