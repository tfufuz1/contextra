<!-- Teil von docs/ENTSCHEIDUNGEN.md (Rev. 13). Index: docs/ENTSCHEIDUNGEN.md. Nur diesen Teil lesen. -->
# Register Teil 9: Soll-Diff für `capabilities.toml` (Rev. 13)

*Stand 08.12.2026 · Basis `HEAD ec076072c` · **Nicht angewendet.** `capabilities.toml` ist geschützt (Rückfrage nach `.claude/settings.json`). Übernahme in WP `F0.5` (`D-108`), bzw. im WP, das die Kante im Code ändert. Bis dahin gilt die Datei am HEAD.*

**Regel.** Eine Kante wird in `capabilities.toml` im selben PR entfernt, in dem sie aus `Cargo.toml` verschwindet, und im selben PR ergänzt, in dem sie entsteht (SPEC §3.3 (1)). Dieser Diff ist die Zielliste; `tools/docs_consistency.py` prüft, dass jede Crate in SPEC §3.1 hier oder unverändert in `capabilities.toml` steht.

## 1. Kanten (`may_depend_on`)

| Crate | Ist (`capabilities.toml`) | Ist (`Cargo.toml` `[dependencies]`) | Soll | WP | Entscheidung |
| --- | --- | --- | --- | --- | --- |
| `contextra` | `engine`, `ports`, `types` | `engine`, `ports`, `types` | `engine`, `ports`, `types`, `infer-http` (opt.), `ingest` (opt.) | `F0.2`, `F0.4` | `D-141` |
| `contextra-bench` | `engine`, `ports`, `store`, `sys`, `text`, `types`, `vector` | `engine`, `ports`, `rank`, `store`, `text`, `types`, `vector` (+ dev `sys`) | bis `V1`: zusätzlich `rank` (Übergang); ab `V1`: ohne `rank` | `F0.5`, `V1` | `D-148` |
| `contextra-checkpoint` | `ports`, `types` | `ports`, `types` | `ports`, `sys`, `types` | `F1.5` | `D-137` |
| `contextra-cli` | `contextra`, `gui`, `infer-http`, `mcp`, `ports` | `contextra`, `gui` (opt.), `infer-http`, `mcp`, `ports` | `contextra`, `mcp` | `F0.2`, `F1.9` | `D-141`, `D-143`, `D-144` |
| `contextra-crypto` | `ports`, `types` | `ports`, `types` | unverändert | – | `D-131` |
| `contextra-e2e` | – | – | unverändert | – | `D-147` |
| `contextra-engine` | `checkpoint`, `crypto`, `graph`, `ports`, `rank`, `store`, `sys`, `text`, `types`, `vector` | `checkpoint`, `graph`, `ports`, `rank`, `store`, `text`, `types`, `vector` | `checkpoint`, `crypto` (Marker-Schlüssel, `D-123`), `graph` (opt.), `ports`, `store`, `text`, `types`, `vector`; `sys` entfällt; `rank` entfällt ab `V1` | `V1`, `V5`, `F2.3` | `D-140` |
| `contextra-graph` | `ports`, `types` | `ports` (opt.), `types` (opt.) | unverändert | – | `D-134` |
| `contextra-gui` | `contextra`, `types` | `contextra`, `types` | Eintrag bleibt mit `status = "zurückgestellt"`; kein Member (`exclude`) | `F1.9` | `D-144` |
| `contextra-infer-http` | `ports`, `types` | `ports` (opt.), `types` (opt.) | `ports`, `types` (nicht optional; Provider-Fabrik braucht beide) | `F0.2` | `D-138` |
| `contextra-ingest` | `types` | – (kein Member, baut nicht) | `types` | `F0.6` | `D-139` |
| `contextra-mcp` | `contextra`, `ports`, `rank`, `types` | `contextra`, `ports`, `rank`, `types` | `contextra`, `types`; `rank` ab `V1` entfällt, `ports` ab `F1.8` | `V1`, `F1.8` | `D-142` |
| `contextra-ports` | `types` | `types` | unverändert | – | `D-127` |
| `contextra-rank` | `ports`, `types` | `ports` (opt.), `types` (opt.) | Eintrag entfällt in `V1` | `V1` | `D-135` |
| `contextra-simd` | `types` | `types` (opt.) | unverändert | – | `D-130` |
| `contextra-store` | `crypto`, `ports`, `sync`, `sys`, `types` | `crypto`, `ports`, `sync`, `sys`, `types` | `crypto`, `ports`, `sys`, `types` | `V3R` | `D-128`, `D-136` |
| `contextra-sync` | – | – | Eintrag entfällt in `V3R` | `V3R` | `D-128` |
| `contextra-sys` | – | – | unverändert | – | `D-129` |
| `contextra-testkit` | `ports`, `types` | `ports`, `types` | unverändert | – | `D-145` |
| `contextra-text` | `ports`, `types` | `ports` (opt.), `types` (opt.) | unverändert | – | `D-133` |
| `contextra-types` | – | – | unverändert | – | `D-126` |
| `contextra-vector` | `ports`, `simd`, `sys`, `types` | `ports` (opt.), `simd`, `sys` (opt.), `types` (opt.) | unverändert | – | `D-132` |
| `tests/arch` (`contextra-arch-tests`) | **fehlt** | – | neuer Eintrag, `ring = 'Tooling'`, `may_depend_on = []` | `F0.5` | `D-146` |

## 2. Beschreibungen (`description`) und Fähigkeiten (`capabilities`)

| Crate | Ist | Soll |
| --- | --- | --- |
| `contextra-engine` | „Compute Pool und Asynchrone Storage-Execution Layer (ADR-N02)“; `['bounded-compute-pool', 'ring0-async-wrapper']` | „Collections, Dokumentmodell, Commit über den Store, Hybrid-Suche mit `QueryScope`, Kontext-Packer, Löschkette“; `['document-model', 'hybrid-search', 'context-packer', 'erasure-chain']` |
| `contextra-crypto` | „Kryptographische Vaults, Zeroize, Egress-Verschlüsselung und HMAC“ | „`KeyManager` (Argon2id, HKDF), `MFW5`-AEAD, `ledger_mac`, `install_key`“ |
| `contextra-mcp` | „Model Context Protocol Server & Cloud Egress Gateway“ | „MCP über Stdio mit Rechte-Stufen; kein Netzwerk“ |
| `contextra-store` | Fähigkeit `wal-v3-hmac` | Fähigkeiten `wal-mfw5`, `commit-actor`, `vis-table`, `erasure-kernel` |
| `contextra-graph` | „CSR Graph-Engine, Path Graphing und GraphRAG Community Detection“ | „CSR-Graph und PPR; zurückgestellt nach 1.0“ |
| `contextra-rank` | „…RRF, Isotonische Kalibrierung, Resonance-Bonus“ | entfällt (`V1`) |
| `contextra-checkpoint` | „Persistent Checkpoint Engine und Blake3 Manifest-Verifikation“ | „Sicherung und Wiederherstellung mit Index-Neuaufbau“ |
| `contextra-cli` | „Binary `contextra` (Unterbefehle gui, mcp; weitere in WP F0.4)“ | „Binary `contextra` (CLI und Stdio-MCP)“ |
| `contextra-types` | „…(DocId, TxId, TenantId, Error-Typen)“ | „Grundtypen (`CommitSeq`, `ChunkSlot`, `GenerationId`, `CollectionName`, `DocId`), `ContextraError`, `ErrorClass`“ |

## 3. Workspace (`Cargo.toml`, zur Vollständigkeit; Änderung in den genannten WP)

| Punkt | Ist | Soll | WP |
| --- | --- | --- | --- |
| `members` | ohne `contextra-ingest`, mit `contextra-gui` | mit `contextra-ingest`, ohne `contextra-gui` (`exclude`) | `F0.6`, `F1.9` |
| `default-members` | mit `contextra-graph`, `contextra-gui`, `contextra-rank`, `contextra-sync` | ohne diese vier | `V1`, `V3R`, `V5`, `F1.9` |
| `[workspace.dependencies]` | ohne Ingest-Parser | `lopdf`, `zip`, `quick-xml`, `mail-parser`, `encoding_rs`, `unicode-segmentation`, `csv` | `F0.6`, `F2.1` |
