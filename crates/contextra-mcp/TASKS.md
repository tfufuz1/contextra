# TASKS.md — contextra-mcp (Ring 3 / Stdio-exklusiv, ADR-010)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §3/§4/§7.6/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §4/§5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| 4 rote Stdio-Tests (`stress__mcp`, 4/142, beide Läufe) | **OFFEN:** `test_e2e_stdio_demo_flow` (`EOF while parsing a value`), `test_max_rpc_bytes_overflow_and_line_draining_stdio` (`Broken pipe`, `mcp_test.rs:~1101`), `test_slowloris_stdio_attack_simulation` (`Broken pipe`, `:~1178`), `test_stdio_transport_stability` (`response line present`, `:~932`) | `tests/mcp_test.rs:890,952,1070,1150` |
| `contextra_upsert` | **OFFEN:** `"contextra_insert" \| "contextra_upsert"` teilen einen Zweig ⇒ Upsert ruft **kein** `col.upsert()` | `src/server_tools.rs:101` |
| `contextra_explain` | ohne echten `ProvenanceRecord` | `src/explain.rs` |
| `plugin_registry` | immer `None` (toter Pfad; `D-31` ⇒ entfernen) | `PLAN.md` `WP-01` |
| `ollama`/`onnx` | nicht angebunden (Crates nicht im Workspace) | `Cargo.toml` |
| Tenant | `server.tenant_id: Option<TenantId>` mit `ok_or_else(invalid_params)` an mehreren Stellen ⇒ inkonsistent | `tools_crud.rs:87,143`, `tools_erase.rs:32` |
| Fuzz-Manifest | **DEFEKT** (`fuzz_jsonrpc_parsing`, `fuzz_prompt_injection_guard`) | `fuzz/Cargo.toml:1-10` |
| Clippy | 23 Fehler: `std::env::var` 10×, `HashMap` 3×, `rand::thread_rng` 2× (P28: Port `Env`/`Rng`) | `clippy_by_crate.csv` |
| Panic-Fläche | 10 `unwrap` | `logs/037` |

## §2 Offene Arbeitspakete

- [ ] **`WP-02a` (`F0.4`) — Stdio-Transport korrekt (4 rote Tests)**
  - **Scope:** `src/{io,server,protocol}.rs`, `tests/mcp_test.rs`
  - **Spezifikation:**
    1. **Ursache je Test trennen** (Server- vs. Testfehler): `Broken pipe` beim `write_all` des Tests heißt, dass der Server-Prozess **stdin geschlossen/beendet** hat, während der Test noch schrieb — also entweder Server beendet sich bei zu großer Zeile (Fehler) oder Test schreibt synchron > Pipe-Puffer, ohne parallel zu lesen (Deadlock/EPIPE).
    2. **Server-Vertrag:** Zeile > `max_rpc_bytes` ⇒ Zeile **verwerfen bis `\n`** (Streaming-Drain mit konstantem Puffer, **keine** Allokation der Gesamtzeile), danach JSON-RPC-Fehler `-32700` bzw. `-32600` mit `id: null` und **Weiterbetrieb**; nächste gültige Anfrage (`ping`) wird beantwortet. EOF auf stdin ⇒ sauberes Herunterfahren (Exit 0), nie Panic.
    3. **Flush:** jede Antwortzeile wird nach dem Schreiben `flush()`ed (stdout-`BufWriter`); Antworten und Logs strikt getrennt (Logs nur stderr, Regel 7/ADR-010 — nie auf stdout).
    4. **Slowloris:** Lese-Timeout je Zeile (konfigurierbar, über `Clock`-Port), Gesamtspeicher begrenzt; Test über `tokio::time::pause`, nicht Wanduhr.
    5. **Tests:** Schreiber und Leser als getrennte Tasks (`tokio::join!`), Timeouts über Latches; `expect()` in Tests ersetzen durch `?` mit `Result`-Rückgabe (Clippy), `EOF while parsing` ⇒ Antwort-Framing prüfen (genau eine JSON-Zeile je Request, kein Partial-Flush).
  - **Gate:** `stress__mcp` 3× 0 rot; `fuzz_jsonrpc_parsing` 60-s-Smoke.

- [ ] **`WP-03` (`F0.4`) — Tool-Verdrahtung & einheitlicher Tenant**
  - **Depends on:** `engine` `WP-06` (`TenantId::DEFAULT`) · **Spezifikation:** (1) `contextra_upsert` → eigener Zweig ⇒ `col.upsert(id, vec, meta)` (idempotent per Key; Test: zweimal mit gleicher `id` ⇒ 1 Dokument, neuer Inhalt, alte Vektor-/Text-Einträge tombstoned); `contextra_insert` bei vorhandener `id` ⇒ Fehler `AlreadyExists`. (2) `contextra_explain` liefert echten `ProvenanceRecord` aus `contextra-rank` (`fusion/provenance.rs`): je Treffer Signal-Ränge, Gewichte, RRF-Beitrag. (3) `tools/list` aus `TOOL_REGISTRY` generiert (kein Doppelpflegen), `contextra_compact` anbieten. (4) `server.tenant_id: TenantId` (nicht `Option`), Default `TenantId::DEFAULT`; alle Tools nutzen denselben Wert.
  - **Gate:** `cargo test -p contextra-mcp`.

- [ ] **`WP-04` (`F0.4`) — Features `ollama`/`onnx`** · **Depends on:** `infer-ollama` `WP-01`, `infer-onnx` `WP-01` · **Spezifikation:** `[features] ollama = ["dep:contextra-infer-ollama"]`, `onnx = [...]` (Default **aus**); `config.rs` Auswahl Embedder/Reranker; Binary startet ohne Features ohne Netzwerk (ADR-010: kein HTTP-**Listener**; ausgehender HTTP-Client zu lokalem Ollama ist zulässig, **muss** per `EndpointPolicy` auf Loopback beschränkt sein). **Gate:** `cargo check -p contextra-mcp --features ollama,onnx`.

- [ ] **`WP-01`/`WP-02b` (`F1.1`/`F1.2`) — Clippy 23 → 0, Panic 10 → 0, Fuzz-Manifest, `plugin_registry`/`scc`/`contextra-crypto` Rückbau** · **Spezifikation:** `std::env::var` → `Env`-Port (`contextra-ports/src/env.rs`), `rand::thread_rng` → `Rng`-Port, `HashMap` → `BTreeMap`; Fuzz-Manifest wie `crypto` `WP-03`; `tools_erase.rs` an Erasure-Kern (SPEC §5) angleichen. **Gate:** `clippy -p contextra-mcp --all-targets -- -D warnings`.

- [ ] **`WP-05` (`F0.4`, `D-44`, `E-43`) — Stdio-Overhead-Budget `contextra_search`**
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-05`.
  - **Gate:** MCP-Overhead p50 ≤ 0,5 ms · p99 ≤ 2 ms (R1).

## §3 Handoffs
- **Wartet auf:** `engine`/`contextra`, `rank` (Provenance), `infer-*`. **Liefert an:** Dogfooding (`tools/local-llm/contextra-dev`).
