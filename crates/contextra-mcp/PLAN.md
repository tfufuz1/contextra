# PLAN — `contextra-mcp`

> Rev. 10 · Stand 2026-12-07 · HEAD `c1bde2859` (Rückbau `WP-01`/`WP-02b`, siehe „Stand“) · Rev. 9 Basis `ad9f3cd99` · Ring 4/C · nur Stdio (ADR-010, Regel 7)
> Norm: `docs/SPEC.md` §8.8, §8.9; `D-48`, `D-52`, `D-71`, `D-74`, `D-77`, `D-85`.
> Alte Fassung (`WP-01`…`WP-05`, Datei-Ownership): `git show ad9f3cd99:crates/contextra-mcp/PLAN.md`.

## Auftrag

Das MCP-Protokoll und die Tools als Bibliothek. Das Binary stellt `contextra-cli` (`contextra mcp`). Das Crate ist dünn: Es validiert, bündelt und ruft die Fassade.

## Invarianten

- **MC-1** Kein Netzwerk-Listener; Logs nur auf stderr; jede Antwortzeile wird geflusht.
- **MC-2** Ingest bündelt bis 64 Dokumente oder 4 MiB zu **einem** Commit; ein Dokument ist eine Transaktion, nie ein Chunk (`server_tools.rs:306`, `D-74`).
- **MC-3** Der Injection-Wächter läuft beim Ingest und setzt das Taint-Bit. Die Suche setzt `exclude_tainted` aus dem Modus: `privileged` ⇒ ausschließen, `research` ⇒ sichtbar und markiert (`D-71`). Den Wächter nach der Suche (`server_tools.rs:91,388`) gibt es nicht.
- **MC-4** Der Mandant kommt aus der Konfiguration (`TenantId::DEFAULT`), nicht aus einer Konstante.
- **MC-5** Zeile > `max_rpc_bytes` ⇒ bis `\n` verwerfen (konstanter Puffer), Fehler `-32700`/`-32600` mit `id: null`, weiterlaufen.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `WP-02a` | Stdio-Transport: 4 rote Tests nach Ursache trennen, Drain, Flush, Slowloris-Timeout über `Clock` | `stress__mcp` 3× 0 rot; `fuzz_jsonrpc_parsing` 60 s |
| `V3-MC` | Ingest-Bündel; `{id}:chunk:{i}` entfällt mit dem Dokumentmodell; `contextra_upsert` idempotent | Ingest ≥ 2000 Chunks/s ohne Embedding |
| `WP-03` | `contextra_compact`, `contextra_explain` (`ProvenanceRecord` aus `types`, `D-77`), Tenant | `cargo test -p contextra-mcp` |
| `WP-04` | Feature `http` (kein `onnx`, `E-52`/`D-85`), Provider-Fabrik aus `F0.2`, Nachholen bei Provider-Rückkehr in Sitzung (`D-86`) | Start ohne Provider ⇒ degradierter Modus, kein Exit 1 |
| `F2.3-MC` | Tool `contextra_recall` (Packer, Quittung) | T-19 |
| `F2.4-MC` | Wächter beim Ingest → Taint-Bitmap; Modus je Sitzung | T-20 |
| `WP-01`/`WP-02b` | Clippy 23 → 0 (`-F`-Clippy-Gate, `D-85`), Fuzz-Manifest; `plugin_registry`, `scc`, `contextra-crypto`, `contextra_forget`, `DeploymentTier` raus; `std::env` → `Env`-Port | Clippy, `-F`-Gate |
| `WP-05` | Stdio-Overhead `contextra_search` | p50 ≤ 0,5 ms, p99 ≤ 2 ms |

## Stand (2026-12-07, Basis `c1bde2859`)

Gemessen am Ausgangsstand: `clippy -D warnings` 0 Warnungen, `nextest` 167/167 grün, `panic_flaeche` für `mcp` 0 (`evidence/bench-20261206T073813Z-492100b77`).

**Erledigt (`WP-01`/`WP-02b`, Rückbau):**
- Volatile-Subsystem (`VolatileToolResult`, `store_volatile`, `get_volatile`, Sitzungsschlüssel, Zufallsmaterial) entfernt: ohne Aufrufer im Workspace.
- Abhängigkeiten `contextra-crypto`, `zeroize`, `rand`, `parking_lot` sowie die ungenutzten `tokio-util`, `futures-util` entfernt; `capabilities.toml` (`may_depend_on`) angepasst. `McpSandbox::new` ist infallibel; `McpServer::new`/`with_write_permission` behalten `Result` (stabile API für `contextra-cli`) bis `F0.4`.
- Bereits vorher erledigt (belegt am Code): `plugin_registry`, `scc`, `contextra_forget`, `DeploymentTier`, Umgebung über `EnvSource`, Drain/Flush/Idle-Timeout (`WP-02a`, `stress__mcp` 3× 0 rot).

**Blockiert (Vorgänger außerhalb dieses Crates; hier bewusst nicht nachgebaut, Regel 10):**
- `V3-MC` (Ingest-Bündel, Wegfall `{id}:chunk:{i}` in `server_tools.rs`): braucht Dokument-Manifest und Batch-Commit in `engine`/`store` (`V3`). Die Fassade bietet kein `upsert_batch`.
- `WP-03` `contextra_compact`: die Fassade `contextra` exponiert kein `compact`; `store` hat nur `compact_all`/`compact_range`. Erst Fassade, dann Tool.
- `F2.3-MC` `contextra_recall`: Packer (`engine/src/recall/`, `TokenCounter`) fehlt (`F2.3`).
- `F2.4-MC` Taint beim Ingest: `exclude_tainted`/Taint-Bitmap in `engine`/`types` fehlen (`V1`, `F2.4`); der Wächter selbst ist vorhanden.
- `WP-04` Features `http`/`onnx`, Provider-Fabrik: hängt an `F0.2`.
- `WP-05` Overhead-Messung: braucht `V3` und das Bench-Gerüst (`F3.3`); bisher keine Messung.
