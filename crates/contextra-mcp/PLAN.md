# PLAN — `contextra-mcp`

> Rev. 10 · Stand 2026-12-07 · HEAD `55e121e26` · Ring 4/C · nur Stdio (ADR-010, Regel 7)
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
