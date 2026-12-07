# PLAN — `contextra-checkpoint` (aufgelöst)

> Rev. 9 · `D-77` · Stand 2026-12-05 · HEAD `ad9f3cd99`

Dieses Crate geht in `contextra-store` auf (Paket `V4`). Der verbindliche Plan steht in `crates/contextra-store/PLAN.md` §Aufgenommen (`checkpoint/`).

- **Was wandert:** Checkpoint = Hardlink-Klon der Dateien eines Manifest-Eintrags + Metadaten; `hardlink_cloner`, `guard`, `orphan`, `meta` ziehen um; `CheckpointTxAllocator`, eigene Schlüsselregeln und der Index-Rebuild-Vertrag entfallen.
- **Bis zum Umzug:** nur Fehlerbehebungen mit rotem Test; keine neuen Funktionen, keine Optimierung.
- **Beim Umzug (ein PR):** Code und Tests verhaltensgleich verschieben, Workspace-Member, `capabilities.toml`, `docs/SPEC.md` §3.1 und diesen Ordner entfernen.
- **Alte Fassung (Befunde, Messhistorie):** `git show ad9f3cd99:crates/contextra-checkpoint/PLAN.md`

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `D-08` | Hardlink-Cloner: nur fertige `*.sst`, Staging + `fsync` + `sync_dir` + `rename`, `wal_tail_offset` entfernt (nicht ermittelbar). Offen bis `V4`: Manifest als Quelle für `seq_no`, Klon von `MANIFEST`/Segmenten, Aufräumen verwaister `.<ziel>.partial-*` | `verify.sh -p contextra-checkpoint --fault`, Crash-Matrix `CrashVfs` |
