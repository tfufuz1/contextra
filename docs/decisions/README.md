---
id: DEC-INDEX
title: Entscheidungsregister
kind: meta
status: normativ
area: meta
---

# Entscheidungsregister

Eine Datei je Entscheidung, Status `accepted`. Entscheidungen werden nicht gelöscht; eine überholte Entscheidung erhält `status: superseded` und `superseded_by`. Der Text einer Entscheidung ist stets der **aktuell gültige** Stand (Rev.-Vermerke im Text); die Historie liegt in Git. Alte Kennungen (`D-xx`, `E-xx`, `ADR A–G`, `V-D1…`) stehen im Feld `aliases` und in [MIGRATION](../MIGRATION.md).

| ID | Titel | Bereich |
| --- | --- | --- |
| [DEC-001](DEC-001.md) | Löschsemantik: `delete` ist Retire, physisches Entfernen nur über `erase` | erasure |
| [DEC-002](DEC-002.md) | Ort der Sync-Fassade: eigene Crate `contextra-sync` | quality |
| [DEC-003](DEC-003.md) | Zielmedium und Entscheidungsregel für Durability-Messungen | bench |
| [DEC-004](DEC-004.md) | Keine Leerlauf-Wartezeiten im Commit | store |
| [DEC-005](DEC-005.md) | Folgen der Hypothesen aus dem Verifikationsplan | quality |
| [DEC-006](DEC-006.md) | Collection-Namen erst nach `Completed` wiederverwendbar | erasure |
| [DEC-007](DEC-007.md) | Sichtbarkeitsmodell des Stores: Sequenznummer | store |
| [DEC-008](DEC-008.md) | `wal_bench` und `spawn_blocking`-Hops | store |
| [DEC-009](DEC-009.md) | Prüfsumme: CRC-32 IEEE über `crc32fast` | architecture |
| [DEC-010](DEC-010.md) | Windows ist Tier 2 | architecture |
| [DEC-011](DEC-011.md) | Manifest-Generationen werden nicht aufbewahrt | store |
| [DEC-012](DEC-012.md) | Eine Durable-Write-Primitive je Crate, kein Adapter auf `contextra-durable-fs` | architecture |
| [DEC-013](DEC-013.md) | Fehlertyp des Vectors bleibt eigenständig | vector |
| [DEC-014](DEC-014.md) | DocId-Breite als Compile-Zeit-Feature | vector |
| [DEC-015](DEC-015.md) | Reader-Strategie im Vector: RCU | vector |
| [DEC-016](DEC-016.md) | Erasure-Profile: kein Profil `Embedded` | erasure |
| [DEC-017](DEC-017.md) | Facade-Invariante gilt für die Wurzelfläche | architecture |
| [DEC-018](DEC-018.md) | `CheckpointMeta.metadata` bleibt | erasure |
| [DEC-019](DEC-019.md) | `Purger`/`ScanTarget`/`ScanSession` migrieren nach `ResolvedScope` | erasure |
| [DEC-020](DEC-020.md) | Intent-Dateien beim Start | store |
| [DEC-021](DEC-021.md) | ENOSPC und FD-Erschöpfung | store |
| [DEC-022](DEC-022.md) | Zeit und Zufall im Store laufen über Ports | architecture |
| [DEC-023](DEC-023.md) | `delete` bleibt Retire; Erase ist ein eigener Pfad | erasure |
| [DEC-024](DEC-024.md) | Scrubbing nicht Teil von Purged im Default | erasure |
| [DEC-025](DEC-025.md) | Gate-Zeiger als `RwLock<Arc<_>>`, kein neues Crate | erasure |
| [DEC-026](DEC-026.md) | Standard-SLA 24 h, Koaleszenzfenster 5 min | erasure |
| [DEC-027](DEC-027.md) | Subjekt-Erase nicht im Default | erasure |
| [DEC-028](DEC-028.md) | `delete` löst nicht automatisch `erase(Document)` aus | erasure |
| [DEC-029](DEC-029.md) | Schlüsselableitung: `PerDocument` im Default | erasure |
| [DEC-030](DEC-030.md) | Engine ist Ring 3, Ring 2 bleibt leer | architecture |
| [DEC-031](DEC-031.md) | Das Layering-Gate heißt L1 | quality |
| [DEC-033](DEC-033.md) | Vector: Feature `simd` standardmäßig aus | vector |
| [DEC-034](DEC-034.md) | Temp-Dateiname nach einem Muster | architecture |
| [DEC-035](DEC-035.md) | `capabilities.toml` folgt der Crate-Karte | architecture |
| [DEC-036](DEC-036.md) | Erasure-Gates G-1…G-9 mit nur schrumpfender Ratsche | quality |
| [DEC-037](DEC-037.md) | Architektur-Gates laufen als Test eines Workspace-Mitglieds | quality |
| [DEC-038](DEC-038.md) | Root-`clippy.toml` ist die einzige Lint-Quelle | architecture |
| [DEC-039](DEC-039.md) | KV-Cache-Subsystem entfernt, Stufe 2 bleibt Entwurf | erasure |
| [DEC-040](DEC-040.md) | Quarantäneschwelle liegt allein im Kernel | erasure |
| [DEC-041](DEC-041.md) | Dokumentationswahrheit wird maschinell geprüft | quality |
| [DEC-042](DEC-042.md) | Autoritätsordnung der Dokumente | meta |
| [DEC-043](DEC-043.md) | Status ist von der Norm getrennt | meta |
| [DEC-044](DEC-044.md) | ID-Namensräume; Legacy-IDs sind eingefroren | meta |
| [DEC-045](DEC-045.md) | Miri-Umfang: `sys` und `simd` | quality |
| [DEC-046](DEC-046.md) | `contextra-sync` ist ein Blatt ohne Abhängigkeiten; Autarkie präzisiert | architecture |
| [DEC-047](DEC-047.md) | Windows: `sync_dir` meldet `DirSyncUnavailable`, Profil entscheidet | architecture |
| [DEC-048](DEC-048.md) | Plan-Blob im Journal vs. Klartextverbot | erasure |
| [DEC-049](DEC-049.md) | Flusher-Fenster im LSM-Pfad ist 0 | store |
| [DEC-050](DEC-050.md) | ENOSPC: Degraded nur nach bewiesener Rücknahme | store |
| [DEC-051](DEC-051.md) | Eine Schweregrad-Skala P0–P3 | meta |
| [DEC-052](DEC-052.md) | Graph: Publikation entkoppeln, Skalierung als Gate | graph |
| [DEC-053](DEC-053.md) | `arc-swap` nur im Graph, über `[workspace.dependencies]` | architecture |
