# HANDOFF `contextra-text` (Stand 2026-12-14)

Schrittstand und Befunde stehen in `PLAN.md` (§3, §10) und `docs/fehlerinventar.md`. Hier nur, was man dort nicht sieht.

## Stand

Die Engine nutzt `analyze`, `TextTail` und `search`. `SyncTextIndex` hat noch keinen Produktaufrufer. Der Altpfad liegt noch im Crate.

## Als Nächstes

1. **TX-7** (Zerleger verfehlt 64 % der Golden-Komposita): braucht eine lizenzklare Wortquelle. Nicht die Golden-Liste ins Wörterbuch kopieren.
2. Offene Nachweise: Zählallokator-Gate (S4b), Fuzz-Ziel `from_decoded` (S5), Hybrid-p50, geschriebene Bytes, Neustartzeit (S4d), Schnellpfad-Messung (S4c).
3. S7 Altpfad löschen (vorher R-9 und Testeinordnung, PLAN §11).

## Offen beim Eigentümer

ET-1: Analyzer-Version im Collection-Katalog (Formatänderung, braucht Freigabe).

## Fallstricke

- Parallele Sitzungen im selben Verzeichnis: nur eigene Pfade committen.
- Der Fingerprint-Pin in `tests/analyzer_golden.rs` ändert sich nur zusammen mit `ANALYZER_VERSION`, sobald Terme persistiert sind.
- Vorbestehend rot, nicht aus diesem Crate: Arch-Gate D-109 (`store/src/lsm/actor.rs`), Clippy in `engine` (`CX-01`, `commit/prepare.rs`), `cargo test -p contextra-text --no-default-features` (TX-2, aus diesem Crate, fällt mit S7).
- Grenzen des Analyzers: `ue` und `ü` fallen zusammen; die IBAN-Erkennung kann eine folgende kurze Zahl mitnehmen.
