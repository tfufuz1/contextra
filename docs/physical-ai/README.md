# `docs/physical-ai/` — Status & Konsolidierung

> **Veraltet (Stand 2026-12-20):** Überholt/ungeprüft — Zahlen (u. a. 1.064 MiB aus Commit 6e6cd1f) gelten nicht als aktueller Stand; maßgeblich sind `docs/CLAIMS.md` und `D-207`.

> **Hinweis (Stand 2026-12-16):** Die drei Dokumente in diesem Verzeichnis sind **abgeschlossene Analyse-, Audit- und Entwurfsvorlagen** (SPEC-Rang 7, informativ). Alle verbindlichen Architekturentscheidungen, Korrekturen und verifizierten Git-Archäologie-Befunde wurden vollständig in die **normative Master-Spezifikation [`docs/SPEC.md`](../SPEC.md)** sowie die Entscheidungen [`D-180`](../entscheidungen/D-180-physical-ai.md), [`D-192`](../entscheidungen/D-192-einsatzprofile.md), [`D-195`](../entscheidungen/D-195-freigabe-in-zwei-stufen.md), [`D-196`](../entscheidungen/D-196-sstable-lesepfad.md) und [`D-200`](../entscheidungen/D-200-dual-purpose-epag-wiederherstellung.md)–[`D-204`](../entscheidungen/D-204-adaptive-regelung-und-ffi-haertung.md) überführt.

## Übersicht der Quellen in diesem Ordner

| Datei | Rolle | Status |
| --- | --- | --- |
| `CONTEXTRA_SOLL_SPEZIFIKATION_v9.md` | Ursprünglicher Robotik-Soll-Entwurf v9.0 (enthält u. a. die 7 P0-Audit-Blocker) | Überholt durch `docs/SPEC.md` |
| `Technisches Audit und Korrektur-Spezifikation Contextra Soll-Spezifikation v9.0 für Physical AI und EU-Compliance.md` | System-, Mathematik-, Linux-I/O- und EU-Compliance-Audit (v9.1-Korrekturen) | Vollständig in `docs/SPEC.md` & `D-201`–`D-204` eingearbeitet |
| `Architekturlösung zur sauberen Wiederherstellung historischer Contextra-Algorithmen für DSGVO-RAG und langlebige Robotik.md` | EPAG-Verfahren, 4 Erweiterungsnähte & Git-Archäologie (23/23 Cat.-B-Commits und 16/17 Cat.-C-Algorithmen am 2026-12-16 gegen Git verifiziert; einzig `habituation` ist Clean-Room) | Vollständig in `docs/SPEC.md` & `D-200` eingearbeitet |

Die Store-Teile dieser Vorlagen (Format 8, `MFW5`, WAL-Recycling, Manifest) sind durch [`D-207`](../entscheidungen/D-207-store-kern.md) überholt.
