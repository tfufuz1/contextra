# contextra-mcp

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Model Context Protocol (MCP) Server über stdio/JSON-RPC 2.0 für Contextra.

## Rolle & Zweck
`contextra-mcp` stellt einen gehärteten, zustandslosen Model Context Protocol (MCP) Server bereit, der über `stdio` mittels JSON-RPC 2.0 mit KI-Hostumgebungen (Claude Desktop, AI-Agenten, IDE-Erweiterungen) kommuniziert.

- **Sicherheits-Invarianten:** `#![forbid(unsafe_code)]` strikt erzwungen; keine unwrap/expect/panic im Produktionspfad; Fail-Closed-Sicherheitsgates für Prompt-Injection und Cloud-Egress.
- **Deterministische Puffergrenzen:** Bounded RPC Message Size (`MAX_RPC_BYTES`).

## Features
- `test-utils`: Hilfsmittel für Tests

## Verfügbare Tools (15 Tools in drei Rechte-Stufen)
- **Lesen (Standard):**
  - `contextra_search`: Hybride semantische Suche (Vektor + Text)
  - `contextra_recall`: Kontext-Packer mit Belegrahmen
  - `contextra_get`: Dokument anhand der ID abrufen
  - `contextra_collections`: Kollektionen auflisten
  - `contextra_explain`: Erklärung und Provenienz für Suchergebnisse ausgeben
  - `contextra_erase_status`: Status einer Löschung abfragen
  - `contextra_erase_dry_run`: Vorschau einer physischen Löschung
- **Schreiben (`--allow-write`):**
  - `contextra_insert`: Neues Dokument indizieren
  - `contextra_upsert`: Dokument idempotent einfügen oder aktualisieren
  - `contextra_delete`: Dokument logisch ausblenden (`Retired`; die Bytes bleiben liegen, auch nach einer Verdichtung, bis `contextra_erase` mit `await=purged` sie entfernt)
  - `contextra_compact`: Zurückgezogene Einträge verdichten
  - `contextra_create_collection`: Neue Kollektion anlegen (`auto_extraction: "enabled"` wird abgewiesen)
  - `contextra_drop_collection`: Gesamte Kollektion (außer `default`) physisch entfernen (`confirm: true`, bei `derived: "keep"` zusätzlich `confirm_keep_derived: true`)
- **Physisches Löschen (`--allow-erase` + `confirm: true`):**
  - `contextra_erase`: Physische Bereinigung aktiver Dateien im `data_dir` (`scope: document|collection|tenant`; `await`: `purged` als Standard, `crypto_erased` für Kryptolöschung in verschlüsselten Stores, `accepted|gated` für Ausblenden). `state` ist `null`, sobald ein Dokument scheitert; `derived` (`reject`/`cascade`/`keep`, bei `keep` mit `confirm_keep_derived: true`) entscheidet über abgeleitete Dokumente, `exceptions` nennt die Ausnahmen aus dem Siegel. Grenzen: [`docs/BETRIEB-LOESCHUNG.md`](../../docs/BETRIEB-LOESCHUNG.md). Einschaltbar über `--allow-write --allow-erase` (in `contextra mcp` und `contextra-mcp-server`)
  - `contextra_purge`: Physische Bereinigung aller zuvor logisch gelöschten Dokumente, überschriebenen Fassungen und abgelaufenen Löschbelege über alle Kollektionen (`--allow-write --allow-erase` + `confirm: true`, `B-810`)

(`contextra_forget` wurde entfernt; vgl. `test_contextra_forget_removed_and_rejected`.)

## Konfiguration & Umgebungsvariablen
- `contextra-mcp-server --key-file <PFAD>`, `CONTEXTRA_KEY_FILE` oder `CONTEXTRA_PASSPHRASE`: verschlüsselter Store (Datei nur für den Eigentümer lesbar, außerhalb des Datenverzeichnisses, mindestens 32 Bytes). Ohne Schlüsselquelle wird im Klartext gespeichert.
- Der Server bereinigt zurückgezogene Daten von selbst im Abstand der halben Löschfrist (7 Tage), auch ohne Schreibfreigabe; `contextra_erase_status` nennt unter `purge_error` einen gescheiterten Lauf.
- `contextra_delete` antwortet mit `stage: "retired"`; `contextra_erase` nennt `disk_check` (`sample_clean` = Stichprobe ohne Fund).
- `CONTEXTRA_MCP_ALLOW_WRITE`: Steuert Schreibberechtigungen (`1`, `true`, `yes`). Standardmäßig `false` (Nur-Lese-Modus).
- `CONTEXTRA_MCP_QUARANTINE_POLICY`: `strict` (Standard), `flag_only`, `escalate`; unbekannte Werte gelten als `strict`.
- Audit-Protokoll (`escalate`): Dokument-IDs stehen weder in der Datei noch auf stderr im Klartext, sondern als schlüsselbasierter MAC (`kb3:…`, BLAKE3 keyed). Der Schlüssel (32 Byte, 0600) entsteht neben dem Log als `<log>.key` oder an `CONTEXTRA_MCP_AUDIT_KEY_FILE`; ist er beschädigt, zu offen oder nicht anlegbar, startet der Server nicht. Ohne Log und Schlüsselpfad steht `withheld` statt der ID. Wer Schlüssel und Log liest, kann vermutete IDs nachrechnen (Pseudonymisierung). Erzeugen lässt sich der Schlüssel nur unter Unix. Einträge früherer Versionen bleiben im Klartext; der Start warnt davor.
- `CONTEXTRA_MCP_INJECTION_CONFIG` (JSON), `CONTEXTRA_MCP_PATTERNS_FILE` (JSON-Liste), `CONTEXTRA_MCP_SECURITY_LOG`: Ist eine benannte Datei nicht lesbar oder ungültig, startet der Server nicht.

## Grenzen je Aufruf
- Eingabezeile höchstens 4 MiB, Batch höchstens 100 Anfragen; ab 32 MiB gesammelter Antworten werden weitere Anfragen eines Batches nicht ausgeführt (Fehler `-32000`).
- Das Zeitlimit (5 s) gilt nur für lesende Werkzeuge. Schreib- und Löschaufträge laufen zu Ende, damit ihr Ausgang nie offen bleibt.
- `SIGTERM` und `SIGINT` beenden den Server nach der laufenden Anfrage mit `close()`.
- Unbekannte Argumente von `contextra-mcp-server` und falsch getypte Werkzeugargumente (`collection`, `metadata`, `arguments`) sind Fehler.

## Bekannte Grenzen
- [V] Ein Nur-Lese-Betrieb ist per vorhandener Konfiguration bereits vollständig vorgesehen und aktiv:
  - Über die Umgebungsvariable `CONTEXTRA_MCP_ALLOW_WRITE` (Standardwert: `false`) wird `allow_db_writes` in der `SandboxPolicy` gesteuert.
  - Ohne explizites Setzen von `CONTEXTRA_MCP_ALLOW_WRITE=true` sind alle mutierenden Schreibwerkzeuge (`contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`) fail-closed durch die `McpSandbox` gesperrt.
- [H] Weitere feingranulare Filterung (z. B. lesende Beschränkung auf bestimmte Kollektionen) erfordert derzeit anwendungsspezifische Adapter oder Proxy-Schichten.

## Einbettungsbeispiel
Ein eigenständiges, autarkes Beispiel befindet sich unter `examples/mcp_standalone.rs` und kann ausgeführt werden:

```bash
cargo run --example mcp_standalone -p contextra-mcp
```

```rust
use contextra_mcp::protocol::{JsonRpcRequest, JsonRpcResponse};
use contextra_mcp::sandbox::{McpSandbox, SandboxPolicy};
use serde_json::json;

// 1. Sandbox konfigurieren
let policy = SandboxPolicy {
    allow_db_reads: true,
    allow_db_writes: false,
    allow_code_execution: false,
    allow_cloud_egress: false,
    max_execution_ms: 1000,
};
let sandbox = McpSandbox::new(policy);

// 2. JSON-RPC Request verarbeiten
let ping_req = JsonRpcRequest {
    jsonrpc: "2.0".to_string(),
    id: Some(json!(1)),
    method: "ping".to_string(),
    params: json!({}),
};
let resp = JsonRpcResponse::ok(ping_req.id, json!({}));
```
