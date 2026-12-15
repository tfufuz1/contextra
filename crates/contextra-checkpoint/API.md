# API.md — `contextra-checkpoint`

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Stand 11.12.2026 nach PLAN-Schritt 3. Übergangs-API bis Schritt 5; Ziel-API siehe PLAN §9 (`backup`, `restore`, `BackupReport`, `BackupManifest`).

| Element | Art | Zweck | Schicksal |
| --- | --- | --- | --- |
| `CheckpointMeta` | struct | Name, Collection, `seq_no`, `TxId`, Metadaten; `to_workflow_state` | ersetzt durch `BackupManifest` (Schritt 5) |
| `CheckpointManifest` | struct | `new`, `verify` (BLAKE3-Prüfsumme über Metadaten und Komponenten) | ersetzt durch `BackupManifest` (Schritt 5) |
| `SnapshotPinner` | trait | Pin einer Sequenz während des Klons | ersetzt durch Port `BackupSource` (Schritt 4) |
| `CheckpointHardlinkCloner`, `DefaultHardlinkCloner`, `HardlinkCloneResult` | trait/struct | SST-Klon per Hardlink, kein öffnbarer Store (CK-4) | gelöscht in Schritt 5 |

Entfernt in Schritt 3: `PersistentCheckpointStore`, `CheckpointRegistry`, `CheckpointGuard`, `PinGuard`, `StateCheckpoint` und die gesamte Orphan-API (`OrphanRegistry`, `InstanceOrphanRegistry`, `register_orphaned_checkpoint` …).
