---
name: contextra-persistence-migration
description: >-
  Use this skill when modifying WAL, SSTable (V4), Manifest (v2), HNSW headers,
  key encodings, atomic file writes, fsync/sync_dir paths, or CrashVfs/FaultVfs
  durability and recovery tests in Contextra.
---

# Contextra Persistenz, Migration & Crash-Recovery

Normative Regeln: `AGENTS.md` Regeln 3 & 4, `docs/SPEC.md` §4 (`R-4`, `R-8`). Detailtabelle der Formate siehe [persistence-invariants.md](./references/persistence-invariants.md).

## 1. Schreib- und Format-Pflichten

1. **Atomares Schreiben (zentral in `contextra-sys`):**
   `.{ziel}.{pid}.{counter}.tmp` (`create_new`) → `write_all` → `sync_all` → `rename` → `sync_dir`.
2. **Irreversibler Poison-State (`INV-FSYNC-1`):** Nach fehlgeschlagenem `fsync` bleibt der Handle vergiftet; Fehler (`DurabilityError::DirSyncUnavailable`, `Poisoned`) niemals verschlucken.
3. **Format-Migration (`AGENTS.md` Regel 3):** Jede Änderung an WAL, SSTable (V4), Manifest (v2), HNSW-Header oder Key-Layout erfordert:
   - explizite Versionsprüfung + Migrationspfad,
   - deterministisches Fixture + Abwärtskompatibilitätstest.

## 2. Crash- & Fault-Injection-Gate (Tier-3 Helper)

Jede Änderung an Schreib- oder Recovery-Pfaden muss mit `CrashVfs`/`FaultVfs` (`--features fault-injection`) und dem Global-Fault-Scanner geprüft werden:

```bash
bash .agents/skills/contextra-persistence-migration/scripts/run_fault_tests.sh [crate]
```

(Ohne Argument wird standardmäßig `contextra-store` geprüft.)

## 3. Maker-Checker-Pflicht

Änderungen an WAL, Flush, Manifest-Commit, Compaction oder Persistenzformaten erfordern vor Abschluss ein `VERDICT: COUNTERSIGNED` über `contextra-adversarial-review`.
