# contextra-checkpoint

Ring 1. Ziel: Sicherung (`backup`) und Wiederherstellung (`restore`) eines Stores als Kopie der unveränderlichen Dateien plus WAL-Präfix bis zu einer `CommitSeq` (SPEC §6.7, `D-137`). Normativ ist [`PLAN.md`](PLAN.md).

## Stand (11.12.2026)

- Das logische Zurückrollen ist entfernt (CK-1: auf dem append-only `MFW5`-WAL nicht umsetzbar; Entscheidung RF-5 „behalten, umbauen“).
- Übergangsweise exportiert: `CheckpointManifest`, `CheckpointMeta` (BLAKE3-Manifest) und der Hardlink-Klon `DefaultHardlinkCloner`. Der Klon erzeugt **keinen** öffnbaren Store (CK-4) und wird in PLAN-Schritt 5 durch `backup`/`restore` ersetzt.
- Kein Aufrufer außerhalb des Crates.

## Tests

```sh
cargo test -p contextra-checkpoint --locked
```
