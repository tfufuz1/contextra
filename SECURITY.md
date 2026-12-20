# Sicherheitsrichtlinie (`SECURITY.md`)

> **Status (2026-12-20):** Entwurf im Rahmen von `WP-G`.

## Unterstützte Versionen

Contextra befindet sich in der Entwicklung vor Version `1.0` (`0.1.x`). Sicherheitskorrekturen erfolgen ausschließlich auf dem aktuellen `main`-Stand.

| Version | Unterstützt |
| --- | --- |
| `0.1.x` (`main`) | Ja (Best Effort, Pre-1.0) |
| ältere Snapshots | Nein |

## Meldung von Sicherheitslücken

Bitte eröffne **kein** öffentliches GitHub-Issue für Sicherheitslücken.

- **Meldeweg:** GitHub Security Advisories (private vulnerability reporting) im Repository `tfufuz1/contextra` oder direkter Kontakt zum Repository-Eigner (`tfufuz@gmail.com`).
- **Inhalt:** Betroffener Commit-Hash, Reproduktionsschritte, erwartetes vs. tatsächliches Verhalten, ggf. betroffene Crate/Feature-Kombination.
- **Reaktionsfrist (Ziel):**
  - Eingangsbestätigung innerhalb von **5 Werktagen**.
  - Erste Einschätzung / Einordnung innerhalb von **14 Tagen**.
  - Koordinierte Offenlegung nach Bereitstellung einer Korrektur.

## Garantiegrenzen (Löschen & Persistenz)

- **Store-Status (`C-01`):** Der Store-Kern (Format 8) ist gegen Prozessabsturz und Fehlerinjektion geprüft; Stromausfall-Festigkeit auf Blockgeräten und Dauerhaftigkeit bei 100.000 Dokumenten sind noch nicht nachgewiesen (Abnahme `B-539`).
- **Löschgarantie (`docs/SPEC.md` §9.2):** Die Byte-Verifikation (`verify-erased`) gilt ausschließlich für aktive Dateien im `data_dir`. Dateisystem-Journals (`ext4 jbd2`), Copy-on-Write-Snapshots (ZFS, btrfs, APFS, ReFS), SSD-/eMMC-Wear-Leveling, Swap, Core-Dumps, externe Backups und Caches externer Inferenzdienste liegen außerhalb dieser Garantie.
