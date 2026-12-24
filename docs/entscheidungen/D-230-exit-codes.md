# D-230 — Exit-Codes folgen der Fehlerklasse; Erfolg nur bei erreichter Löschstufe

**Status:** Angenommen 2026-12-24 · **Ändert:** `SPEC §9.3` (`B-861`)

## Befund

`SPEC §9.3` nannte `3` Config, `4` I/O, `5` Corruption, `6` Capacity. `contextra-cli` und die E2E-Abnahme (`D-110`) verwenden `3` nicht gefunden, `4` Konflikt, `5` überlastet, `6` degradiert, `1` intern. Die SPEC-Fassung hatte keinen Code für „nicht gefunden“ und „intern“ und belegte `3` doppelt. Außerdem endete `erase`/`delete` mit `0`, wenn ein früher gefundener Rest die Stufe bei `Purging` hielt und der Lauf selbst nichts fand (Test `rest_meldet_nie_purged_und_bericht_ohne_quelle`), und bei gescheiterter Ableitung ohne gescheiterte Quelle (Stufe `None`, am Code gelesen). Eine Policy-Verletzung je Quelle ergab `2` statt `10`. `erase` und `verify-erased` endeten mit `0`, obwohl entfernte Dateien unter einem zweiten Namen fortbestanden (Test `hardlink_ist_kein_erfolg`), `erase --resume` dagegen mit `7`. `doctor` endete mit `0`, obwohl Zurückgezogenes die Löschfrist überschritten hatte.

## Festlegung

1. Es gilt die Tabelle des Codes (`SPEC §9.3`, `contextra-cli/README.md`).
2. `erase` und `delete` enden nur mit `0`, wenn die Zielstufe (`Purged` bzw. `Retired`) erreicht ist, sonst mit `7` oder dem Code der gescheiterten Quelle.
3. In einem Stapel hat `7` Vorrang vor den Codes anderer Quellen; `10` gilt auch je Quelle.
4. `erase`, `delete`, `purge` und `verify-erased` enden mit `7` bei der Ausnahme `ExternalHardlink`, `verify-erased` auch bei Dateien mit mehr als einem Namen im Datenverzeichnis. Die Stufe bleibt `Purged` (`D-222` Nr. 6); der Exit-Code sagt, dass außerhalb Handlungsbedarf besteht. Für diese Quelle bleibt es bei `7`, weil der Beleg die Ausnahme behält.
5. `doctor` endet mit `7`, wenn Zurückgezogenes die Frist des Profils `Base` erreicht hat, sein Alter unbekannt ist oder sein Retire nach der jetzigen Wanduhr liegt.

## Verworfen

Den Code an die alte SPEC anzugleichen: Er hätte die Bedeutung bestehender Codes für Skripte verschoben, ohne eine Fehlerklasse besser von Erfolg zu trennen.

## Grenzen

Ein nicht möglicher Plattenscan im Klartextspeicher (`disk_check=not_possible:…`) lässt `erase` weiter mit `0` enden, während `verify-erased` `unscanned` und `7` meldet. Das ist nicht Teil dieser Entscheidung (`B-862`).
