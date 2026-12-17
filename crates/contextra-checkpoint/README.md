# contextra-checkpoint

Ring 1. Ziel: Sicherung (`backup`) und Wiederherstellung (`restore`) eines Stores als Kopie der unveränderlichen Dateien plus WAL-Präfix bis zu einer `CommitSeq` (`D-137`). Ruht bis `B-35`.

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

**Begriff:** Hier geht es um Sicherungen außerhalb des `data_dir`. Die Store-Checkpoints (`ckpt-<id>.cckp`) des neuen Kerns gehören zu `contextra-store` (`D-207`, `D-193`). Eine Sicherung besteht dort aus einem Store-Checkpoint, den referenzierten Dateien und der Löschliste.

## Stand (11.12.2026)

- Das logische Zurückrollen ist entfernt (CK-1: auf dem append-only `MFW5`-WAL nicht umsetzbar; Entscheidung RF-5 „behalten, umbauen“).
- Übergangsweise exportiert: `CheckpointManifest`, `CheckpointMeta` (BLAKE3-Manifest) und der Hardlink-Klon `DefaultHardlinkCloner`. Der Klon erzeugt **keinen** öffnbaren Store (CK-4) und wird mit `B-35` durch `backup`/`restore` ersetzt.
- Kein Aufrufer außerhalb des Crates.

## Tests

```sh
cargo test -p contextra-checkpoint --locked
```
