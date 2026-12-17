# EPAG Phase 1: Analyse (Stand HEAD 36ff84297, 2026-12-17)

Nur gelesen und gesucht, nichts in `crates/` geändert. Jede Aussage ist als **V** (am Code/Lauf verifiziert), **S** (statisch geprüft) oder **U** (ungeprüft) markiert.

## 1. Baseline des HEAD

| Prüfung | Ergebnis |
| --- | --- |
| `rustc --version` | V: 1.89.0 (29483883e), wie gepinnt |
| `tools/cc/gate.sh fast` | V: **rot (rc=1)**. Ursache: `cargo fmt --check`-Diff in `crates/contextra-store/src/lsm/actor.rs:1059` (`sync_dir(...).err().map(...)` ist nicht rustfmt-konform). Die Datei ist nicht Teil der lokalen Änderungen, der Fehler liegt also schon am HEAD. |
| Tests, clippy, arch | U: nicht gelaufen. `fast` bricht am fmt-Gate ab, die Tests des Crates sind unbekannt. |
| Arbeitsbaum | V: fremde Änderung `crates/contextra-engine/src/search/signals.rs` sowie untracked `capture/`, `inbox/`, `investigation.cany/`, `*.json`, `build-activity.log` und ein Dokument in `docs/`. Nichts davon gehört zu dieser Arbeit. |
| `restore/` | V: **nicht getrackt** (`git ls-files restore` leer, `git log -- restore` leer). Der Extraktionscommit liegt nicht in der Historie. Die Quarantäne existiert nur im Arbeitsbaum. |

Vor Phase 2 muss der fmt-Fehler in `actor.rs` behoben werden. Das ist Store-Code, also gehört er nicht in einen EPAG-Commit. Ich schlage einen eigenen Commit vor.

## 2. Gate A am Code

Die SPEC (Zeilen 74 und 409 ff.) nennt die Blocker; das Gate-A-Kriterium steht in Spalte 3 der Tabelle. Die Rückbelege am Code sind unvollständig.

| Blocker | SPEC-Kriterium | Beleg am Code |
| --- | --- | --- |
| B-706 | A-3: 100 Runden `upsert`/`erase` ohne Verlust | S: SPEC Zeile 376 nennt ihn selbst als "Ist, Verifiziert, offen". Am Code **nicht erneut geprüft** (U). |
| B-501 | A-4: kein `mmap` im Default, `O_DIRECT` | S: SPEC Zeile 252 nennt `SstableReader` per `mmap`. `contextra-sys/src/mmap.rs` existiert (V). Default-Pfad nicht geprüft (U). |
| B-704 | A-6: `ComputePool` | U: nicht geprüft. |
| B-44 | A-2: `DetMap` statt `ahash` | S: Der Backlog-Eintrag steht in `BACKLOG.md:62`. Ob `CsrGraph` noch `ahash` nutzt, ist nicht geprüft (U). `crates/contextra-graph/src/csr.rs` hat nur 22 Zeilen (V). |
| B-42 | A-1: Byte-Offset-Crashmatrix | S: `D-183` ist "umgesetzt bis auf die Release-Pipeline (`B-42`)". |
| B-43 | A-5: Kaltstart, RSS | S: `BACKLOG.md:61` beschreibt den blockweisen Scan. Messung fehlt (U). |

**Folgerung:** Gate A ist nach Dokumentenlage offen. Ich habe das hier nicht am Code widerlegt oder bestätigt. Die Rangfolge aus `CLAUDE.md` gilt, aber die Prüfung an Tests und Messläufen steht aus.

## 3. Befund am HEAD je Gruppe

Symbolsuche per `rg -il` über `crates/**/*.rs`. Treffer, die nur der Teilstring in anderen Wörtern waren (zum Beispiel `Platt` in "Plattform"), sind ausgeschlossen.

| Symbol | Treffer am HEAD (V) |
| --- | --- |
| `persist_hyperedge`, `relate_n_ary`, `leiden`, `catoni`, `cusum`, `replicator`, `tau_abstain`, `GaussianMixture`, `LockedRegions`, `apply_hebbian_update`, `DeletionProof`, `RevocationLog`, `AuditChain`, `ScopeDek`, `LinUcb`, `conformal`, `ClmScratchpad` | **0** |
| `PathRag` | 4 Dateien: `engine/src/relations/path.rs` (119 Zeilen), `engine/src/collection/relations.rs`, `engine/tests/relations.rs`. **PathRAG ist am HEAD in der Engine vorhanden.** |
| `hyperedge` | nur in `contextra-graph/{lib,error}.rs` und `contextra-types/.../misc.rs` (Typ `Edge`, Parameter `max_hyperedge_sort_size`). Keine Persistenz. |
| `prev_tag` | in `contextra-store/src/wal/mfw5.rs` vorhanden (AAD aus `seg_id`, `frame_offset`, `prev_tag`, `build_frame_aad`). **WAL-Chaining existiert also schon**, Gruppe 03 hat nur Rest-Überschneidung. |
| `mlock` | nur in `contextra-sys/tests/integration_tests.rs`, kein Produktionssymbol. |
| `abstention`, `OpenIe`, `isotonic` | je 1 Datei (`ports/lifecycle.rs`, `types/.../misc.rs`, `types/.../document.rs`), nur Typen oder Namen. |
| `DiskAnn`, `RaBitQ`, `percolation` | nur Erwähnungen in Kommentaren. |
| `Lyapunov` | 1 Treffer in `ports/observability.rs`. |

Größe der vorhandenen Crates: `contextra-crypto` hat `aead.rs` 191, `crypto.rs` 874, `keys_file.rs` 223, `provider.rs` 284 Zeilen (V). `contextra-graph` hat `erasure.rs` 592 und `codec.rs` 208 Zeilen (V). Im Graph-Crate gibt es also Löschlogik und einen Codec, aber keine Hyperkanten- oder Community-Module.

## 4. Tabelle je Gruppe

Aufwand und Risiko sind **Schätzungen auf Basis von `PURIFY_REPORT.md`** (U). Ich habe die Quarantänedateien nicht kompiliert.

| Gr. | Inhalt | Status am HEAD | Fehlende Abhängigkeiten | Port / Clean-Room | Aufwand | Risiko Gate A |
| --- | --- | --- | --- | --- | --- | --- |
| 01 | Hyperkanten | `Edge`-Typ in types, keine Persistenz. Graph-Crate hat `erasure.rs`/`codec.rs`. | Alt-API von `graph_write.rs`/`inner.rs`. Persistenz muss über `CommitApplier`, `ErasureLayer`, `LayerScanner`. | Clean-Room auf Basis des Altcodes, weil die Schreibseite auf die Alt-Engine zielt. | M | mittel (Löschpfad, `GraphErasure` c1–c7) |
| 02 | DeletionProof v3/v4, TLV, Revocation-Log, Audit-Chain | 0 Symbole am HEAD. | `contextra-crypto` darf nur `ports` und `types` nutzen (`capabilities.toml`). Ed25519 muss geprüft werden (U). | Port mit Neufassung der Schreibpfade. 31 Dateien, 9195 Zeilen sind zu groß für einen Commit, in Teile schneiden. | L | **hoch**, berührt A-7 (Gate-A-Pflicht) |
| 03 | WAL-HMAC | `prev_tag`-Chaining existiert (V). | `crypto.rs` im Altcode hat 1161 Zeilen und 76 `unwrap` (zum Teil Tests, U). | Clean-Room, WAL darf nicht verändert werden (MFW5 fest). | M | hoch, weil MFW5 unveränderlich ist |
| 04 | SSTable-v5 Scope-DEK, mlock/Vault | kein Produktions-`mlock`. | `unsafe` nur in `contextra-sys`. | Clean-Room, CSG2 fest. | M | hoch, berührt CSG2 und `keys/subjects.kdb` |
| 05 | Maintenance/Decay | nicht vorhanden. | Alt-Namen, Wanduhr, `tokio`. | Clean-Room mit `Clock`/`BootClock`. | M | niedrig bis mittel |
| 06 | `synaptic.rs`, `immune.rs` | nicht vorhanden. | Namen sind biologisch, `apply_hebbian_update` fehlt am HEAD. | Port (kleine Dateien). | S | niedrig, solange Feature default aus |
| 07 | PID, LinUCB, FC-TS, Lyapunov, Homöostat, Replay | nicht vorhanden. Crate `contextra-adapt` fehlt (V). | Neues Crate, Ring 3, Release 1.2, `capabilities.toml`, RING_TABLE. | Clean-Room, Schattenpflicht (`INV-ROB-8`). | L | niedrig für Gate A, hoch für Gate C |
| 08 | `ClmScratchpad`, `graph.rs`, `session_dag` | nicht vorhanden. | Alt-API, Graph-Kante. | Clean-Room. | M | niedrig |
| 09 | Platt, Conformal, DiBuD, isotonic, Transitivity, Cognition | nur Typnamen. | viele `StorageEngine`/`tokio`-Treffer im Altcode. | Teilweise Port (reine Numerik), Rest Clean-Room. | M | niedrig |
| 10 | Perkolation, DiskANN, RaBitQ | nur Kommentare. | `diskann.rs` hat 3339 Zeilen, 79 `unwrap`. | Clean-Room (DiskANN), Port nur für RaBitQ/Perkolation (U). | L | niedrig für Gate A, hoch für Gate C |

## 5. Neue Historienfunde

Gesucht wurde mit `git log --all -S<Symbol> -- '*.rs'`. Alle Refs enthalten nur `main` und Feature-Branches, die gefundenen Commits liegen alle auf `main` (V, `git branch -a --contains`). Zeilenzahlen sind die Stände vor dem Löschcommit.

| Symbol | Letzter Stand (vor Löschung) | Pfad | Zeilen |
| --- | --- | --- | --- |
| Catoni / CUSUM | `216e9a2f86^` (2026-11-26) | `crates/contextra-adapt/src/drift.rs` | 332 |
| Catoni-Test | dito | `crates/contextra-adapt/tests/catoni_robust_to_outliers.rs` | 115 |
| Leiden | `a620e55588^` (2026-12-10) | `crates/contextra-graph/tests/leiden_reference_validation.rs` | 182 |
| `persist_hyperedge` | `a620e55588^` | `crates/contextra-graph/tests/hyperedge_persistence_survives_restart.rs` | 121 |
| OpenIe | `4f76d283d1^` (2026-12-09) | `crates/contextra-engine/src/extraction/{mod,types}.rs`, `collection/crud/auto_extraction.rs` | 100 / 61 / 326 |
| `LockedRegions` | `cc648ddad4^` (2026-12-05) | `crates/contextra-db/src/volatile_vault.rs` | 598 |
| Replicator (nur Test) | `cc648ddad4^` | `crates/contextra-db/tests/fusion_edge_cases_test.rs` | 658 |
| `apply_hebbian_update` | `a6e8d7f024^` (2026-09-08) | `crates/memfuse-graph/src/synaptic.rs` | 129 |
| GaussianMixture | `29d742723c` (2026-08-24), `beaf0b7d4e` | nur in einem versehentlich eingecheckten Python-venv | n/a |
| `tau_abstain` | nie in der Historie | | |

Hinweise:

- **`contextra-adapt` hat es schon einmal gegeben** (Catoni/CUSUM, bis 2026-11-26). Das ist ein neuer Fund, die README nannte ihn "nicht gefunden". Der Stand `216e9a2f86^` ist der jüngste kompilierfähige Kandidat. Ob er kompiliert, ist U.
- Die frühere Datei `volatile_vault.rs` mit `LockedRegions` (Gruppe 04, mlock) liegt in einem Crate `contextra-db` (Altname).
- Leiden und Hyperkanten existierten bis 2026-12-10 im Graph-Crate. Dort stehen heute nur noch Tests. Die Produktionsmodule sind früher entfernt worden. Die Pfade sind noch nicht ermittelt (U).
- Ein Teil der Treffer in `06bbfacea5` und `91b573c01a` (2026-12-16) betrifft nur generierte Doku unter `docs/crates/`, kein Rust.
- `PathRag` ist seit 2026-12-15 in `contextra-engine` neu geschrieben und nicht mehr Teil der Restaurierung (V).
- Die Suche wurde je Symbol einzeln gemacht, Sonderfälle wie umbenannte Dateien (`--follow`) sind nicht geprüft (U).

## 6. Empfehlung für Phase 2

1. Zuerst den fmt-Fehler in `actor.rs` beheben (eigener Commit, nicht Teil von EPAG).
2. `restore/` ist untracked. Entweder wird es eingecheckt, oder die Quarantäne bleibt lokal. Das bestimmt, ob "restored from restore/quarantine/…" in Commit-Nachrichten nachprüfbar ist.
3. Gruppenreihenfolge: **06** (klein, reine Numerik, geringes Risiko) als Pilot für die Konventionen. Danach **02** in Teilen (Gate-A-relevant, A-7). Gruppe 03 und 04 nur nach Klärung mit dem Store-Eigner, weil MFW5 und CSG2 unveränderlich sind.
