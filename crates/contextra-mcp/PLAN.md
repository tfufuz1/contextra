# PLAN.md — `contextra-mcp` (Implementierungs- & Stabilisierungsplan)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-02 · Basis-HEAD: `b792f7f32` (Detail-Analyse `7c4f50b80`) · Normbasis: `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`…`D-37`), `capabilities.toml` · Details: `SPEC.md`, `API.md` · Live: `STATUS.md`.
> Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2): `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`P-09`, `G-03`, `G-04`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`G-03`, `G-04`).
> Regel: Strikte Umsetzung entlang `TASKS.md` (`F0.5`–`F0.4`); ein `WP` = ein PR; bei Bugs zuerst roter Reproduktionstest; disjunkter Dateibesitz (§4).

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-mcp` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `P-09`, `G-03`, `M-07` · `SPEC` §3.2 `D-31`/`D-33`, §4 `R-7` | `scc` (`RUSTSEC-2026-0205`), `plugin_registry`, `DeploymentTier`, `contextra_forget` entfernen; `campaign_j42_mcp_audit.rs` bereinigen | `WP-01` | `F1.1` |
| Fehlerinventar `M-07` · `SPEC` §3.1, §4 `R-9`, §5 `D-34` Rev. 6 (`E-34`) | `contextra-crypto` (`VolatileToolResult`) ablösen (`capabilities.toml` sync), `tools_erase.rs` härten, 9 Tests per `autotests = false` auf `≤ 4` Binaries bündeln | `WP-02` | `F1.2`, `F0.5` |
| Fehlerinventar `P-09`, `G-04` · `SPEC` §7.1 `D-37`, §7.6 | `contextra_upsert` → `col.upsert()`, `contextra_compact`, `contextra_explain` mit echtem `ProvenanceRecord`, einheitliches `tenant_id: TenantId` (`DEFAULT = 1`), `tools/list` aus `TOOL_REGISTRY`, `10` `unwrap` abbauen (`R-1`), Features `ollama`/`onnx` | `WP-03`, `WP-04` | `F0.4` |

---

## 1. Baseline & Evidenz (HEAD `b792f7f32`, Detail-Analyse `7c4f50b80`)

| Bereich | Verifizierter IST-Zustand (`HEAD 7c4f50b80`) | Normative Soll-Abweichung |
|---|---|---|
| **Transport & Grenzen** | `src/server.rs:95-160` (`run_stdio`), `src/io.rs` (`MAX_RPC_BYTES = 4 MiB`), `src/protocol.rs` (`MAX_JSON_DEPTH = 32`, `MAX_BATCH_SIZE = 100`). Kein HTTP/Axum. | Konform zu ADR-010 (`docs/SPEC.md` §3.1, §7.6). |
| **Cargo-Dependencies & Features** | `Cargo.toml:13-38`: `default = []`, `test-utils = []`; enthält ungenutztes `scc = "2"` (`:26`, 0 Treffer in `src/`/`tests/`) und `contextra-crypto` (`:22`). Features `ollama` und `onnx` fehlen. | `scc` entfernen (`F1.1`, `G-03`, `D-33`); `contextra-crypto` nach Entfernen des toten `VolatileToolResult`-Pfads ablösen (`docs/SPEC.md` §3.1); Features `ollama`/`onnx` ergänzen (`F0.4`). |
| **`capabilities.toml` vs. `SPEC.md` §3.1** | `capabilities.toml:113` erlaubt `['contextra', 'contextra-crypto', 'contextra-ports', 'contextra-rank', 'contextra-types']`. In `src/sandbox.rs:257-319, 427-462` nutzt ausschließlich `VolatileToolResult` / `McpSandbox::session_key` noch `contextra_crypto::CryptoKey` (0 Produktionsaufrufer für `store_volatile`/`get_volatile`). | `docs/SPEC.md` §3.1 Soll: `['contextra', 'infer-ollama' (opt), 'infer-onnx' (opt), 'ports', 'rank', 'types']` ohne `contextra-crypto`. Zudem importiert `tests/campaign_j42_mcp_audit.rs:4` das in `F1.1` gelöschte `contextra_crypto::AuditChain`. |
| **Plugin- & Erasure-Surface** | `src/server.rs:18, 60, 82-88` hält `plugin_registry: Option<Arc<PluginRegistry>>` (immer `None`). `contextra_forget` steht in `src/lib.rs:16`, `src/sandbox.rs:46, 96-107`, `src/server_dispatch.rs:192-202, 338`, `src/server_tools.rs:360`. `src/tools_erase.rs:1-111` (`contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run`) ist aktiv und via `allow_erase` + `confirm: true` geschützt. | `plugin_registry` (`D-31`) und `contextra_forget` (`§3.2`, `§7.6`) entfallen; `tools_erase.rs` **bleibt** (`D-34` Rev. 6 / `E-34`). |
| **Collection-Erstellung (`DeploymentTier`)** | `src/tools_crud.rs:35-87` und `src/sandbox.rs:47, 160-170` sowie `src/server_dispatch.rs:251-262` nutzen `contextra::collection_profile::{DeploymentTier, AutoExtractionMode}` und geben `kv_delete_mode` zurück. | `CollectionProfile`/`DeploymentTier` entfallen in `F1.1`/`F1.2` (`D-31`); `handle_create_collection` darf in `F1.1` nicht mit `contextra` brechen. |
| **Tool-Korrektheit (`§7.6`)** | (1) `src/server_tools.rs:101, 216, 289`: `"contextra_insert" \| "contextra_upsert"` ruft in beiden Zweigen `col.insert(...)` auf statt `col.upsert(...)`. (2) `contextra_compact` fehlt in `TOOL_REGISTRY`, `tools/list`, `server_dispatch.rs`, `server_tools.rs` (und als Methode in `contextra-engine`). (3) `src/explain.rs:81-99` liest nur `doc.metadata.get("provenance")` statt echter Hybrid-`ProvenanceRecord`-Daten. (4) `src/server_dispatch.rs:151-290` dupliziert Tool-Schemas statt Generierung aus `TOOL_REGISTRY`. | `col.upsert()` für `contextra_upsert`, `contextra_compact` verdrahten, echte `ProvenanceRecord`-Ausgabe in `contextra_explain`, `tools/list` aus `TOOL_REGISTRY` speisen. |
| **Mandanten-Konsistenz (`D-37`)** | `src/server.rs:19, 54, 66`: `tenant_id: Option<TenantId>` (`TenantId::try_new(1).ok()`). `tools_crud.rs:120-125` (`drop_collection`) und `tools_erase.rs:29-31` nutzen `self.tenant_id`, während `server_tools.rs` und `tools_crud.rs:179` `self.db.collection(col_name)` (`TenantId(0)` vor `D-37`) aufrufen. | Einheitlicher `tenant_id: TenantId` (Default `TenantId::DEFAULT == TenantId(1)`) über alle Tool-Handler (`§7.1`, `D-37`). |
| **Test-Landschaft (`R-9`)** | `crates/contextra-mcp/tests/` umfasst **9** Integrations-Testdateien (`> 5`-Schwelle); `campaign_j42_mcp_audit.rs` prüft veraltet auf `TOOL_REGISTRY.len() == 10`, `AuditChain`, `DeploymentTier` und `contextra_forget`. `src/sandbox.rs:15, 299` nutzt `std::collections::HashMap`. | Konsolidierung via `autotests = false` auf ≤ 4 Test-Binaries (`R-9`); `HashMap` → `BTreeMap` (`R-3`). |

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle (verifiziert) | SOLL-Maßnahme & Trade-off | Prio | Norm-Ref | WP |
|---|---|---|---|---|---|---|
| **M-01** | `Cargo.toml:26`, `src/server.rs:18,60,82`, `src/sandbox.rs:96`, `src/server_dispatch.rs:192,338`, `src/server_tools.rs:360`, `src/lib.rs:16` | Ungenutztes `scc = "2"` (`RUSTSEC-2026-0205`), totes `plugin_registry`-Feld (immer `None`), veralteter Alias `contextra_forget` | `scc` aus `Cargo.toml`, `plugin_registry` aus `McpServer` und `contextra_forget` aus Registry/Dispatch entfernen; `tools_erase.rs` bleibt unverändert erhalten | **P0** | §3.2, §4 `R-7`, `D-31`, `D-33`, `E-34` | `WP-01` |
| **M-02** | `src/tools_crud.rs:34-87`, `src/sandbox.rs:160-170`, `src/server_dispatch.rs:251-262`, `tests/campaign_j42_mcp_audit.rs` | Harte Abhängigkeit auf `contextra::collection_profile::{DeploymentTier, AutoExtractionMode}` und `contextra_crypto::AuditChain` (entfallen in `F1.1`) | `contextra_create_collection` von `DeploymentTier` entkoppeln (schlanke Collection-Anlage + optional `auto_extraction`); `campaign_j42_mcp_audit.rs` bereinigen | **P0** | §3.2, `D-29`, `D-31` | `WP-01` |
| **M-03** | `Cargo.toml:22`, `src/sandbox.rs:257-319, 427-462` | `McpSandbox` hält `session_key: CryptoKey` + `HashMap<String, VolatileToolResult>` ohne einzigen Produktionsaufrufer; blockiert Abbau von `contextra-crypto` gemäß `docs/SPEC.md` §3.1 | `VolatileToolResult`/`CryptoKey`-Abhängigkeit aus `sandbox.rs` entfernen (oder bei Bedarf auf `Zeroizing<Vec<u8>>` + `BTreeMap` reduzieren), `contextra-crypto` aus `Cargo.toml` + `capabilities.toml` streichen | **P1** | §3.1, §4 `R-3` | `WP-02` |
| **M-04** | `src/tools_erase.rs:86,95`, `tests/confirm_required_semantics.rs` | `tools_erase.rs` nutzt `EraseOptions.policy: None`; `confirm_required_semantics.rs` testet nur `drop_collection`, nicht `contextra_erase` | `tools_erase.rs` mit `F1.2`-`EraseOptions` synchronisieren (`allow_erase` + `confirm: true` bleiben zwingend); Confirm- und Fail-Closed-Tests auf `contextra_erase` erweitern | **P0** | §5, §7.6, `D-34` Rev. 6 | `WP-02` |
| **M-05** | `Cargo.toml`, `tests/*.rs` (9 Dateien) | 9 Integrations-Testbinäre (`> 5`-Grenze nach `R-9`); `confirm_required_semantics.rs` ohne `erase`-Matrix | `autotests = false` + Konsolidierung auf 3–4 Test-Binaries (`R-9`) | **P2** | §4 `R-9` | `WP-02` |
| **M-06** | `src/server_tools.rs:101-303`, `src/sandbox.rs:52-212`, `src/server_dispatch.rs:148-292`, `src/explain.rs:81-110` | `contextra_upsert` ruft `col.insert()` auf; `contextra_compact` fehlt; `contextra_explain` liest nur statisches Metadatenfeld; `tools/list` dupliziert `TOOL_REGISTRY` | `contextra_upsert` → `col.upsert()`; `contextra_compact` in `TOOL_REGISTRY` + Dispatch; `contextra_explain` an echten `ProvenanceRecord` anbinden; `tools/list` aus `TOOL_REGISTRY` generieren | **P1** | §7.6 (`F0.4`) | `WP-03` |
| **M-07** | `src/server.rs:19,54,66`, `src/server_tools.rs:68,202,342,363`, `src/tools_crud.rs:79,120,175`, `src/explain.rs:81` | `tenant_id: Option<TenantId>` gemischt mit ungescopetem `self.db.collection(...)` vs. `drop_collection_with_erasure` | Einheitliches `tenant_id: TenantId` (Default `TenantId::DEFAULT = TenantId(1)`) über alle Tool-Handler inkl. `collection_for_tenant` | **P1** | §7.1, §7.6, `D-37` | `WP-03` |
| **M-08** | `Cargo.toml:13-15`, `src/config.rs:17-67,226-321`, `src/bin/contextra-mcp-server.rs:27-46` | Nur `mock`-Provider unter `cfg(any(test, feature = "test-utils"))`; fehlende Features `ollama`/`onnx` | Optionale Features `ollama` (`contextra-infer-ollama`) & `onnx` (`contextra-infer-onnx`) mit `default = []`, CLI/Env-Auswahl `ollama`/`onnx`/`mock` (nur Test) | **P1** | §3.1, §7.6 (`F0.4`) | `WP-04` |

---

## 3. Kapselung & Verbindliche Invarianten

1. **Stdio-exklusiver Transport (ADR-010, `AGENTS.md` Regel 7):**
   - Ausschließlich JSON-RPC 2.0 über `stdin`/`stdout` (`src/server.rs:95-160`, `src/io.rs`).
   - Harte Eingabegrenzen: `MAX_RPC_BYTES = 4 MiB`, `MAX_SEARCH_QUERY_BYTES = 64 KiB`, `MAX_JSON_DEPTH = 32`, `MAX_BATCH_SIZE = 100`.
   - **Strikt verboten:** HTTP-, TCP- oder Axum-Listener im Transportpfad (HTTP-Client existiert ausschließlich gekapselt in `contextra-infer-ollama` hinter optionalem Feature `ollama`).
2. **Sicherheits- & Fail-Closed-Grenzen:**
   - `#![forbid(unsafe_code)]` und `#![deny(dead_code)]` in `src/lib.rs:1-2`.
   - `McpSandbox::validate_tool_call` lehnt unbekannte oder nicht freigegebene Tools fail-closed ab; Schreib-Tools erfordern `allow_db_writes` (`CONTEXTRA_MCP_ALLOW_WRITE=true` bzw. `--allow-write`).
   - `tools_erase.rs` (`contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run`) erfordert explizites Opt-in `McpServer::allow_erase == true` **und** `confirm: true`; `contextra_drop_collection` erfordert `confirm: true`.
   - `PromptInjectionGuard` normalisiert Unicode (NFKC, Zero-Width-Strip, Homoglyph-Skeleton) mit `MAX_RECURSION_DEPTH = 2` und kennzeichnet Ausgaben als `"content_provenance": "retrieved_untrusted_data"`.
   - `Stderr`-only Logging im Binary (`src/bin/contextra-mcp-server.rs:15-17`); `stdout` bleibt rein für JSON-RPC.
3. **Tool-Registry-Synchronität (`AGENTS.md` & `crates/contextra-mcp/AGENTS.md`):**
   - `TOOL_REGISTRY` (`src/sandbox.rs`), Tool-Tabelle in `src/lib.rs`, `tools/list` (`src/server_dispatch.rs`) und `call_tool` (`src/server_tools.rs`) müssen 1:1 übereinstimmen — abgesichert durch `tool_registry_classification` und `test_inv_mcp_classify_1_*`.
   - Ziel-Tool-Menge (13 Tools ab `F0.4`): `contextra_search`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`, `contextra_compact`, `contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run`. (Entfernt: `contextra_forget`.)
4. **Ring-4-Abhängigkeits- & Determinismus-Grenzen (`docs/SPEC.md` §3.1, `R-1`, `R-3`):**
   - Erlaubte interne Deps (Soll nach `WP-02` / `WP-04`): `contextra`, `contextra-ports`, `contextra-rank`, `contextra-types`, optional `contextra-infer-ollama` (`ollama`) und `contextra-infer-onnx` (`onnx`). Keine direkten Abhängigkeiten auf `store`, `mvcc`, `sys`, `vector`, `text`, `graph` oder (nach `WP-02`) `crypto`.
   - Keine Produktions-`unwrap`/`expect`/`panic!`/Slice-Indexierung `[]`, kein `std::collections::HashMap`/`HashSet` (`BTreeMap`/`BTreeSet` nutzen), keine Sync-Locks über `.await`.
   - Einheitlicher Mandant (`D-37`): `tenant_id: TenantId` (Default `TenantId::DEFAULT == TenantId(1)`) über alle Tools.

---

## 4. Abhängigkeitsgraph (DAG), Datei-Ownership & Cross-Crate-Schnittstellen

### 4.1 Datei-Ownership-Matrix (Disjunktheit je `WP`)

Pfade relativ zu `crates/contextra-mcp/`, außer `ext:`.

| WP | Globale Phase (`TASKS.md`) | Create | Modify | Delete | Out-of-Scope | Depends on |
|---|---|---|---|---|---|---|
| **WP-01** | `F1.1` | – | `Cargo.toml` (`scc` raus), `src/lib.rs`, `src/server.rs`, `src/server_dispatch.rs`, `src/server_tools.rs`, `src/tools_crud.rs`, `src/sandbox.rs` (`TOOL_REGISTRY`), `src/tests.rs`, `tests/dispatch_direct_tests.rs`, `tests/campaign_j27_mcp_test.rs`, `tests/server_lifecycle_tests.rs`, `tests/tools_crud_direct_tests.rs` | `tests/campaign_j42_mcp_audit.rs` (oder Migration der 10-Tool-Prüfung) | `tools_erase.rs`, `explain.rs`, `config.rs`, `prompt_injection/*` | `contextra` `F1.1` (`collection_profile` raus), `contextra-ports` `F1.1` (`plugin` raus) |
| **WP-02** | `F1.2` / `F0.5` (`R-9`) | `tests/mcp_suite.rs` (oder ≤ 4 konsolidierte Binaries) | `Cargo.toml` (`autotests = false`, `contextra-crypto` raus), `src/sandbox.rs` (`VolatileToolResult` / `BTreeMap`), `src/tools_erase.rs` (`EraseOptions`-Sync), `tests/confirm_required_semantics.rs`, `ext:capabilities.toml` | überzählige Einzel-Testbinäre nach Konsolidierung | `explain.rs`, `config.rs`, `bin/contextra-mcp-server.rs` | `WP-01`, `contextra-types`/`contextra` `F1.2` |
| **WP-03** | `F0.4` (`§7.1`, `§7.6`) | – | `src/server.rs` (`tenant_id: TenantId`), `src/server_dispatch.rs` (`tools/list` aus `TOOL_REGISTRY`, `contextra_compact`), `src/server_tools.rs` (`col.upsert()`, `contextra_compact`, Tenant-Scope), `src/tools_crud.rs` (Tenant-Scope), `src/sandbox.rs` (`contextra_compact`), `src/lib.rs` (Tabelle), `src/explain.rs` (echter `ProvenanceRecord`), `tests/` | – | `config.rs`, `bin/contextra-mcp-server.rs`, `prompt_injection/*` | `WP-02`, `F3.1/F3.3` (`contextra-engine` `TenantId::DEFAULT`, `compact()`, `ProvenanceRecord`) |
| **WP-04** | `F0.4` (`§3.1`, `§7.6`) | – | `Cargo.toml` (Features `ollama`, `onnx`), `src/config.rs`, `src/bin/contextra-mcp-server.rs`, `ext:capabilities.toml` (`infer-ollama`, `infer-onnx` opt.) | – | `sandbox.rs`, `tools_crud.rs`, `tools_erase.rs`, `explain.rs` | `WP-02`, `F0.4` (`contextra-infer-ollama` & `contextra-infer-onnx` im Workspace) |

### 4.2 DAG
```
[extern: F1.1 ports/contextra] ──► WP-01 (F1.1: scc/plugin/forget/DeploymentTier raus)
                                       │
[extern: F1.2 types/engine]  ─────────┼──► WP-02 (F1.2/R-9: crypto raus, tools_erase-Sync, Tests konsolidieren)
                                                │
           ┌────────────────────────────────────┴────────────────────────────────────┐
           ▼ (benötigt F3.1/F3.3: engine/contextra TenantId=1, compact, Provenance)       ▼ (benötigt F0.4: infer-ollama/onnx)
         WP-03 (F0.4: upsert, compact, explain, TenantId::DEFAULT, tools/list)     WP-04 (F0.4: Features ollama/onnx + CLI/Env)
```

### 4.3 Cross-Crate-Schnittstellen & Blocker
- **Zu `contextra` (`F1.1`, `F3.1/F3.3`):** `server_tools.rs:238-240` nutzt `contextra::chunker::{MarkdownChunker, ChunkerConfig}` — diese Signatur muss beim Umbau auf den internen Chunker in `contextra/src/chunker.rs` (`D-32`) kompatibel bleiben (oder in `WP-03` gemeinsam angepasst werden). `tools_crud.rs:35-65` nutzt aktuell `contextra::collection_profile::{DeploymentTier, AutoExtractionMode}` und bricht mit `F1.1`, bis `WP-01` dies abklemmt.
- **Zu `contextra-engine` (`F1.2`, `F3.1/F3.3`):** `Contextra::compact()` / `Collection::compact()` existiert am `HEAD 7c4f50b80` noch nicht (`docs/SPEC.md` §5.4) — blockiert `contextra_compact` in `WP-03`. Ebenso blockiert die fehlende direkte Rückgabe eines `ProvenanceRecord` bei `explain` (`collection.explain(...)` bzw. Hybrid-Query-Pfad) die echte Provenance-Anbindung in `explain.rs`.
- **Zu `contextra-types` (`F1.2`, `F1.3`, `F3.1/F3.3`):** `EraseOptions` (`tools_erase.rs:86`), `CapabilityUnsupported` (`config.rs:47`, ab `F1.3` `Box<CapabilityUnsupportedDetail>`), `TenantId::DEFAULT = TenantId(1)` (`F3.1/F3.3`).
- **Zu `contextra-crypto` & `capabilities.toml`:** `capabilities.toml:113` enthält noch `contextra-crypto`, `docs/SPEC.md` §3.1 nicht mehr; `WP-02` löst diesen Konflikt durch Abbau von `VolatileToolResult` (`sandbox.rs:257-319`, 0 Produktionsaufrufer).
- **Zu `contextra-infer-ollama` & `contextra-infer-onnx` (`F0.4`):** Aufnahme in Root-`Cargo.toml` + `capabilities.toml` (`futures-util`-Fix bzw. `load-dynamic` ohne `download-binaries`) blockiert `WP-04`.

---

## 5. Detail-Arbeitspakete (`WP-xx`)

### `WP-01` — Rückbau `scc`, `plugin_registry`, `contextra_forget` & `DeploymentTier` (`F1.1`)
- **Ziel & Norm-Ref:** Bereinigt Supply Chain (`scc` `RUSTSEC-2026-0205`), tote Plugin-Reste (`D-31`), den redundanten Alias `contextra_forget` (`§3.2`, `§7.6`) sowie die Kopplung an das entfernte `contextra::collection_profile` (`D-31`), während `tools_erase.rs` unverändert erhalten bleibt (`D-34` Rev. 6 / `E-34`).
- **Betroffene Stellen (`Datei:Zeile`):**
  - `Cargo.toml:26` (`scc = "2"` entfernen)
  - `src/server.rs:18, 60, 82-88` (`plugin_registry` + `with_plugin_registry` entfernen)
  - `src/lib.rs:16-17` (Tool-Tabelle aktualisieren)
  - `src/sandbox.rs:46-47, 96-107, 160-170, 530, 559` (`contextra_forget` entfernen; `contextra_create_collection` ohne `DeploymentTier`)
  - `src/server_dispatch.rs:192-202, 251-262, 338` (`contextra_forget` entfernen, `contextra_create_collection`-Schema ohne `deployment_tier` bzw. kompatibel bereinigen)
  - `src/server_tools.rs:360` (`"contextra_forget" |` entfernen)
  - `src/tools_crud.rs:7-88` (`DeploymentTier` / `CollectionProfile` / `kv_delete_mode` entfernen; Collection via `self.db.collection(...)` anlegen, optional `auto_extraction` als einfaches String-Flag validieren oder an `CollectionConfig` übergeben)
  - `src/tests.rs:96, 170, 232-265`, `tests/campaign_j27_mcp_test.rs:110`, `tests/dispatch_direct_tests.rs:139`, `tests/server_lifecycle_tests.rs:97`, `tests/tools_crud_direct_tests.rs:179`, `tests/campaign_j42_mcp_audit.rs` (löschen bzw. migrieren).
- **Tests (Test-first):**
  1. Negativ-Test: `try_classify_method("contextra_forget")` und Dispatch auf `"contextra_forget"` liefern `unknown tool` / `-32601` (`tools/call` bzw. Direktaufruf).
  2. `test_inv_mcp_classify_1_tools_list_classification_completeness_and_mapping` (`src/tests.rs:162`) ohne `contextra_forget` (12 aktive Tools vor `contextra_compact`).
  3. `handle_create_collection` funktioniert ohne `DeploymentTier` und weist ungültiges `auto_extraction` fail-closed zurück.
- **Gate:** `./scripts/verify.sh -p contextra-mcp` und `cargo deny check` (ohne `scc`-Advisory).

### `WP-02` — `contextra-crypto`-Abbau, `tools_erase`-Sync & Test-Konsolidierung (`F1.2`, `R-9`)
- **Ziel & Norm-Ref:** Synchronisiert `contextra-mcp` auf `docs/SPEC.md` §3.1 (ohne `contextra-crypto`), zieht `tools_erase.rs` auf die entschlackten `EraseOptions` (`D-34` Rev. 6) und reduziert die 9 Integrations-Testbinäre auf ≤ 4 (`R-9`).
- **Betroffene Stellen (`Datei:Zeile`):**
  - `Cargo.toml:22` (`contextra-crypto` entfernen) + `[lib]`/`autotests = false` + `[[test]]`-Deklarationen (`≤ 4` Binaries)
  - `src/sandbox.rs:15, 257-320, 427-491` (`VolatileToolResult`/`CryptoKey` entfernen oder auf plain `Zeroizing<Vec<u8>>` + `BTreeMap` ohne `CryptoKey` umstellen; `HashMap` → `BTreeMap` per `R-3`; Tests in `sandbox.rs:568-670, 778-790` anpassen)
  - `src/tools_erase.rs:86-97` (Aufruf von `db.erase(target, EraseOptions { reason, await_level })` ohne entferntes `policy`-Feld prüfen; Confirm-/Opt-in-Schutz `allow_erase` + `confirm: true` unverändert wahren)
  - `tests/confirm_required_semantics.rs` (um Testfälle für `contextra_erase` mit `confirm: false`/`true`/`allow_erase: false` erweitern)
  - `tests/*.rs` (9 Dateien auf `tool_registry_classification`, `confirm_required_semantics` und `mcp_integration_suite` bündeln)
  - `ext:capabilities.toml:113` (`contextra-crypto` aus `may_depend_on` entfernen).
- **Tests (Test-first):**
  1. `confirm_required_semantics` für `contextra_drop_collection` **und** `contextra_erase` (`allow_erase = false` → Err, `confirm != true` → Err, `confirm = true` + `allow_erase = true` → Ok).
  2. `cargo tree -p contextra-mcp` enthält kein `contextra-crypto` mehr als direkte Edge (`tests/arch` grün).
- **Gate:** `./scripts/verify.sh -p contextra-mcp --nextest` + `cargo test -p tests-arch` (falls aktiv) / `cargo clippy -p contextra-mcp --all-targets -- -D warnings`.

### `WP-03` — `contextra_upsert`, `contextra_compact`, `contextra_explain` & einheitlicher Tenant (`F0.4`)
- **Ziel & Norm-Ref:** Behebt die funktionalen Lücken aus `docs/SPEC.md` §8.1 & §7.6 (`D-37`, `M-06`, `M-07`) und beseitigt Schema-Duplikate zwischen `TOOL_REGISTRY` und `tools/list`.
- **Betroffene Stellen (`Datei:Zeile`):**
  - `src/server.rs:19, 54, 66-69`: `tenant_id: TenantId` (Default `TenantId::DEFAULT == TenantId(1)`); `with_tenant_id(mut self, tenant_id: TenantId)` (oder kompatibel validiert gegen `TenantId::SYSTEM`).
  - `src/server_tools.rs:68, 101-303, 342, 362-371`:
    - `contextra_upsert` vom `"contextra_insert"`-Arm trennen und auf `col.upsert(...)` / `col.upsert_text_only(...)` umstellen (inkl. Chunk-Handling mit Bereinigung alter Chunks bei abweichender Chunk-Anzahl bzw. atomarem Upsert).
    - `contextra_compact` ergänzen (ruft `col.compact()` bzw. `self.db.compact()` auf).
    - Alle Collection-Zugriffe einheitlich über `self.db.collection_for_tenant(col_name, self.tenant_id)` statt `self.db.collection(...)` (`server_tools.rs:68, 202, 342`, `tools_crud.rs:79, 179`, `explain.rs:81`) sowie tenant-gescopte Collection-Auflistung.
  - `src/sandbox.rs:52-212`, `src/lib.rs:7-19`, `src/server_dispatch.rs:148-292, 335-346`:
    - `contextra_compact` als `ToolCategory::DatabaseWrite` aufnehmen (13 Tools gesamt).
    - `tools/list` in `server_dispatch.rs` direkt aus `TOOL_REGISTRY` serialisieren (0 Schema-Drift).
  - `src/explain.rs:9-111`:
    - `ExplainRequest` um optionales `query: Option<String>` erweitern (oder echte Retrieval-Provenienz aus `col.query()` / `ProvenanceRecord` erzeugen), sodass `ExplainResponse.provenance: Option<ProvenanceRecord>` bei Abfragen echte `SignalContribution`s und Fusionsscores liefert.
- **Tests (Test-first):**
  1. Roter Repro-Test vor Fix: `contextra_upsert` zweimal mit derselben `id` und geändertem `text`/`vector` liefert aktualisierten Inhalt statt Duplikat/Fehler (`col.upsert()`).
  2. Roter Repro-Test vor Fix: `contextra_explain` auf ein gefundenes Dokument liefert `provenance.is_some()` mit echten Signal-Beiträgen (`ProvenanceRecord`).
  3. Roter Repro-Test: Dokument unter `McpServer` (`TenantId::DEFAULT = TenantId(1)`) mit `contextra_insert` einfügen → über `contextra_search`, `contextra_get`, `contextra_delete`, `contextra_erase` und `contextra_drop_collection` konsistent sichtbar/löschbar.
  4. `contextra_compact` in `tools/list`, `TOOL_REGISTRY` (`DatabaseWrite`, bei Read-Only gesperrt) und nach `delete` ausführbar.
- **Gate:** `./scripts/verify.sh -p contextra-mcp --nextest` (inkl. `tool_registry_classification` mit 13 Tools).

### `WP-04` — Optionale Features `ollama` & `onnx` in `config.rs` & Binary (`F0.4`)
- **Ziel & Norm-Ref:** Verdrahtet produktive lokale Embedding-/LLM-Backends hinter optionalen Cargo-Features ohne Default-Overhead (`docs/SPEC.md` §3.1, §7.6, `D-32`).
- **Betroffene Stellen (`Datei:Zeile`):**
  - `Cargo.toml:13-38`: Optionale Deps `contextra-infer-ollama = { workspace = true, optional = true }` und `contextra-infer-onnx = { workspace = true, optional = true }`; Features `default = []`, `ollama = ["dep:contextra-infer-ollama"]`, `onnx = ["dep:contextra-infer-onnx"]`.
  - `src/config.rs:17-67, 165-321`: `available_compiled_providers()`, `create_embedding_provider()`, `create_llm_text_generator()` für `"ollama"` (`#[cfg(feature = "ollama")]`) und `"onnx"` (`#[cfg(feature = "onnx")]`) verdrahten; nicht einkompilierte Provider liefern typisiertes `ContextraError::CapabilityUnsupported` (≤ 24 B `Box<...Detail>` aus `F1.3`); `"mock"` bleibt strikt auf `#[cfg(any(test, feature = "test-utils"))]` begrenzt.
  - `src/bin/contextra-mcp-server.rs:19-52`: CLI-Flags (`--provider`, `--db-path`, `--allow-write`, `--read-only`, optional `--allow-erase` / Modell-Optionen) + Env-Fallbacks sauber dokumentieren und prüfen.
  - `ext:capabilities.toml:113`: Optionale Edges `contextra-infer-ollama`, `contextra-infer-onnx` synchronisieren.
- **Tests (Test-first):**
  1. `available_compiled_providers()` & `create_embedding_provider(Some("ollama"))` / `Some("onnx")`: Ohne Feature → `CapabilityUnsupported`; mit Feature → deterministische Validierung/Konstruktion.
  2. Default-Build (`--no-default-features`) bleibt frei von `ort`/`reqwest` und `mock` ist im Release-Binary ohne `test-utils` abgewiesen.
- **Gate:**
  - `./scripts/verify.sh -p contextra-mcp`
  - `cargo check -p contextra-mcp --no-default-features --locked`
  - `cargo check -p contextra-mcp --features ollama --locked`
  - `cargo check -p contextra-mcp --features onnx --locked`
  - `cargo check -p contextra-mcp --features ollama,onnx --locked`

---

### `WP-05` — Stdio-Overhead-Budget für `contextra_search` (`F0.4`, `D-44`, Erratum `E-43`)
- **Zweck:** Der MCP-Pfad darf das Engine-Budget (`engine` `WP-15`) nicht zunichtemachen.
- **Maßnahmen:** Bench `mcp_search_roundtrip` (In-Process-Stdio-Pipe, Mock-Embedder mit fester Latenz 0, 10k Docs): misst JSON-RPC-Parse → Tool-Dispatch → Engine → Serialisierung; Antwort-Serialisierung direkt in einen wiederverwendeten `Vec<u8>` (`serde_json::to_writer`), keine Zwischen-`Value`-Bäume für Trefferlisten; Zeilen-Flush genau einmal je Antwort.
- **Gate (R1):** MCP-Overhead (Roundtrip minus Engine-Zeit) p50 ≤ **0,5 ms**, p99 ≤ **2 ms**; die 4 Stdio-Stresstests (`P-09`) grün.

## 6. Definition of Done (DoD — Crate-Ebene)

1. Alle Pakete `WP-01`…`WP-04` stehen in `STATUS.md` auf `DONE` ohne offene `BLOCKED`-Einträge.
2. **Kein** HTTP-/Axum-/TCP-Listener (ADR-010); `scc`, `plugin_registry`, `contextra_forget` und `contextra-crypto` sind aus `contextra-mcp` entfernt; `tools_erase.rs` (`allow_erase` + `confirm: true`) ist aktiv und getestet (`D-34` Rev. 6).
3. `TOOL_REGISTRY` (`src/sandbox.rs`), `src/lib.rs`-Tabelle, `tools/list` und `server_dispatch.rs`/`server_tools.rs` sind 1:1 synchron (13 Tools inkl. `contextra_compact`); `contextra_upsert` ruft `col.upsert()` auf; `contextra_explain` liefert echte `ProvenanceRecord`-Daten; alle Tools nutzen einheitlich `TenantId::DEFAULT` (`TenantId(1)`).
4. Optionale Features `ollama` und `onnx` bauen mit `default = []` fehlerfrei; `mock` ist nicht im Produktionspfad aktiviert.
5. `crates/contextra-mcp/tests/` ist auf ≤ 4 Test-Binaries konsolidiert (`R-9`); `src/` hält `0` Produktions-Panics (`R-1`) und nutzt `BTreeMap`/`BTreeSet` (`R-3`).
6. Gates grün: `./scripts/verify.sh -p contextra-mcp --nextest`, Feature-Matrix (`--no-default-features`, `ollama`, `onnx`, `ollama,onnx`), `cargo deny check` (`0` Advisories), Python-Launcher-Tests (`python3 -m pytest crates/contextra-mcp/python/tests/`), sowie 1:1 synchronisierte `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `clippy` damals rot (23); zwei Fuzz-Manifeste nicht parsebar; `stress__mcp` ohne Testzählung.
- Umfang: ≈3 108 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): nicht geprüft (hängt am roten `contextra-engine`).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Messwerkzeuge

- Stdio-Overhead-Bench gegen das Release-Binary (`WP-05`, p50 ≤ 0,5 ms).

### Testabdeckung

- E2E gegen das Binary (`F0.1`); B1/B2 aus `TASKS.md` §0 zuerst rot.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: 4 rot (`mcp_test`: E2E-Demo, Max-RPC-Bytes, Slowloris, Stdio-Stabilität). Abdeckung Zeilen 73,8 %. Das Stdio-Verhalten ist damit ungeprüft, bevor `F0.4` greift.
