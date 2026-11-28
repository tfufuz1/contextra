# WP 0.1 – Baseline

**Befund:** Es gab keine belegte Baseline (PA-19 „▷“, `docs/ENTSCHEIDUNGEN.md` §2).

**Roter Test vorher / Ergebnis:** siehe [`docs/BASELINE.md`](../BASELINE.md) (wörtliche Ausgaben).

**Änderung:** nur Dokumentation (der Commit, der diese Datei anlegt). Kein Produktcode.

## Offene Punkte

- Abnahme „grün“ ist **nicht** erreicht: `clippy`, `deny`, `test` sind am Ausgangsstand rot. Das Beheben ist keinem der beauftragten Pakete zugeordnet; die Folgepakete werden deshalb an gezielten Tests abgenommen, nicht am Workspace-Gesamtlauf. Abweichung von SPEC §10.2 (DoD).
- Der in SPEC §9 (0.1) genannte CI-Job für Build/Test/Clippy/Deny wurde nicht angelegt: Er wäre sofort dauerhaft rot.
- Vier Test-Binaries ohne Ergebnis (abgebrochen).
- PA-01 rot ⇒ WP S1 (ENTSCHEIDUNGEN §2).
- PA-19: Feature-Matrix des Stores (SPEC §6.5) nicht ausgeführt.
