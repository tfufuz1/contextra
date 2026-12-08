---
name: loeschkette
description: Verwenden bei Änderungen an delete, erase, Tombstones, Quarantäne, Lösch-Scannern oder neuen persistierten Dateiarten.
---

# Löschkette

1. `docs/SPEC.md` §5 lesen; §5.5 definiert die Garantiegrenze.
2. `delete` ist ein Retire über Tombstone; physisches Entfernen leistet `erase(…, AwaitLevel::Purged)`.
3. Jede neue persistierte Datei in Purge, Scanner und Quarantäne-Behandlung aufnehmen (`crates/contextra-store/src/erasure/`).
4. Nachweise prüfen Schlüssel- und Wertbytes und haben eine Positivkontrolle, die real gefunden werden muss.
5. `python3 tools/erasure_gates.py --self-test && python3 tools/erasure_gates.py`; die Baseline darf nur schrumpfen.
