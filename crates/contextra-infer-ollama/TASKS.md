# TASKS.md — contextra-infer-ollama (Ring 2, **nicht** im Workspace)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §3/§4/§7.6/§8/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
- Crate liegt unter `crates/contextra-infer-ollama/`, ist aber **nicht** in `Cargo.toml` `members` und nicht in `capabilities.toml` (`rg ollama capabilities.toml` = 0) ⇒ wird von keinem Gate (`clippy`, `test`, `deny`) erfasst.
- `[dependencies]` enthält **kein** `futures-util`, obwohl `client`-Streaming (`features = ["json","rustls-tls","stream"]`) es braucht (Inventar `B-07`: Kompilierfehler); `tokio` nur in `dev-dependencies` geprüft.
- Module: `client`, `embedding`, `context_prefixer`, `importance`, `query_rewriter`, `model_info`, `xml_escape`.
- Rotfall-Bezug (`P-01`/Szenario A): `context_prefixer` (LLM-Kontext-Präfix) senkt R@1 von 100 % → 75 % (−25 pp) bei 63 857 ms für 4 Chunks.

## §2 Offene Arbeitspakete
- [ ] **`WP-01` (`F0.2`) — Workspace-Integration & Compile-Fix**
  - **Spezifikation:** (1) `futures-util` (workspace, `default-features = false`) und `tokio` als reguläre Abhängigkeiten ergänzen; `cargo check -p contextra-infer-ollama --all-features` grün **bevor** Aufnahme. (2) Aufnahme in `Cargo.toml` `members` **und** `capabilities.toml` (Ring 2, `may_depend_on = [contextra-types, contextra-ports]`) **und** `docs/SPEC.md` §3.1 + Anhang A (Regel 2: drei synchrone Änderungen; `cargo tree` auf Zyklenfreiheit); `tests/arch` `RING_TABLE`. (3) `autotests=false`, Lizenzdateien vorhanden (`LICENSE-*`), `deny.toml`-konform.
  - **Gate:** `./scripts/verify.sh -p contextra-infer-ollama`; `tests/arch` grün.
- [ ] **`WP-02` (`F1.3`) — `ContextraError`-Sync (`R-6`)** · **Depends on:** `types` `WP-03`.
- [ ] **`WP-03` — `EndpointPolicy` ohne `client`-Feature:** Loopback-Beschränkung (`127.0.0.1`/`::1`/Unix-Socket) als Standard; Test: Nicht-Loopback-URL ⇒ `Err(EndpointNotAllowed)`, auch wenn `client` deaktiviert ist.
- [ ] **`WP-04` (`F0.2`) — `OllamaEmbedder` `ports-compat` & Concurrency:** `embed_batch` mit begrenzter Parallelität (`Semaphore`, Default 4), Timeout über `Clock`, Retry nur für idempotente Fehler, deterministische Reihenfolge der Ausgabe (Index-erhaltend). Kontext-Präfix (`context_prefixer`) standardmäßig **aus**, bis Eval (`contextra-rank` `NEU-RK-1`) R@1 ≥ Baseline belegt.
  - **Gate:** `cargo test -p contextra-infer-ollama` mit Mock-HTTP-Server (kein echtes Ollama in CI).

## §3 Handoffs
- **Liefert an:** `contextra-mcp` (`WP-04`, Feature `ollama`), `contextra-bench` (Szenario A).
