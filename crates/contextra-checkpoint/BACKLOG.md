# Backlog: `contextra-checkpoint`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-checkpoint --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-checkpoint`).
- **Änderungen wirken auf:** `store`, `engine` (erst ab Release 1.1 über Feature `checkpoint`, Default aus).
- **Neue Kennungen:** `B-550` bis `B-599`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-35` | P3 | Freigabe ab Release 1.1 (`E-9`, Gate B-6, Feature `checkpoint` Default aus) erst nach: (1) Tombstone-Manifest-Restore-Sperre (verhindert Wiederbelebung gelöschter Daten), (2) `WitnessLayer::Checkpoints`-Scanner (`c1`–`c7`), (3) RAII-`CheckpointGuard` ohne blockierendes I/O bei Drop, (4) Verbot von Hardlink-Checkpoints im Profil `Regulated`. | `B-300` | `D-193`, `D-200`, `D-207` | Soll |

## Spezifikationen

### `B-35`: Sichere Checkpoints ohne Art.-17-Wiederbelebung (`E-9`)

- **Ist-Stand (`Statisch geprüft`):** `DefaultHardlinkCloner`, `CheckpointManifest` (BLAKE3), `CheckpointMeta` existieren (1.335 LOC).
- **Pflicht vor Aktivierung:**
  1. Vor jedem Restore prüft `CheckpointManager` das Tombstone-Manifest und löscht/sperrt alle als `Retired`/`Purged`/`Restricted` markierten `DocId`s, bevor der Store lesbar wird.
  2. `CheckpointGuard::drop` markiert unbestätigte Checkpoints ohne blockierendes I/O als verwaist; der Start räumt Waisen auf.
  3. In `DeploymentProfile::Regulated` lehnt `ContextraBuilder::build()` Checkpoints im `data_dir` fail-closed ab (`INV-CFG-1`).

## Wissen für Änderungen

- Keine Aktivierung in Release 1.0 (`D-193`).
- Dieses Crate meint **Sicherungen**. Die Store-Checkpoints (`ckpt-<id>.cckp`, `D-207`) gehören `contextra-store`; eine Sicherung kopiert später einen solchen Checkpoint samt referenzierter Dateien und Löschliste.
- Der vorhandene Klon erzeugt ohne vollständige Restore-Sperre keinen konformen Store.
