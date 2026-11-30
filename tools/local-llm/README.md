# `tools/local-llm` — Lokales Vulkan-LLM-, Contextra-Dogfooding- & Benchmark-Toolkit

Dieses Verzeichnis enthält die lokale KI-Infrastruktur für die **Entwicklung und das Benchmarking von Contextra** auf Basis der integrierten **AMD Radeon Vega 8 (Vulkan)** und Contextras eigenen Ring-0/1-Crates (`contextra-store`, `contextra-text`, `contextra-vector`, `contextra-rank`, `contextra-ports`).

Die ausführliche Betriebs- und Befunddokumentation liegt unter [`docs/lokales-llm-setup.md`](../../docs/lokales-llm-setup.md).

---

## Verzeichnisstruktur

| Pfad | Zweck |
| --- | --- |
| `ctx-llm` | Komfort-Wrapper für Suche, RAG-Fragen, Chat, Indizierung und Benchmarks |
| `contextra-dev/` | Eigenständiges Rust-Binary (`#![forbid(unsafe_code)]`, `LsmStorage` + `Bm25Scorer` + `HnswIndex` + `rrf_fuse` + stdio-MCP + `ThermalGuard`) |
| `setup_models.sh` | Lädt die 5 Basismodelle auf `127.0.0.1:11435` und baut die 3 Contextra-Profile |
| `modelfiles/` | `Modelfile.contextra-coder`, `Modelfile.contextra-architect`, `Modelfile.contextra-fast` |
| `systemd/` | `ollama-vulkan.service` (User-Service) & optionales System-Drop-in `system-ollama-vulkan.conf` |
| `thermal/` & `thermal_protect.sh` | TLP-Profil (`ondemand`, Boost=0, 2,1 GHz), ASUS-Lüfter-Overboost & `ryzenadj`-Unterstützung |

---

## Schnellstart (Contextra-Entwicklung & Benchmarks)

```bash
# 1. Status von Contextra-Index, Vulkan-Ollama und Temperatursensoren prüfen
./tools/local-llm/ctx-llm status
./tools/local-llm/thermal_protect.sh status

# 2. Hybride Contextra-Suche (BM25 + HNSW + RRF) über SPEC.md, AGENTS.md & Rust-Code
./tools/local-llm/ctx-llm search "Lock-Rangordnung Store"

# 3. Lokale Architektur- oder Rust-Frage mit Quellenangaben beantworten
./tools/local-llm/ctx-llm ask "Wie funktioniert das Durable-Write-Protokoll R-8?" --model contextra-coder

# 4. Interaktiver Coding-Chat im Terminal
./tools/local-llm/ctx-llm chat contextra-coder

# 5. Thermisch geschützten End-to-End-Benchmark ausführen
./tools/local-llm/ctx-llm bench --soft-temp-c 78 --resume-temp-c 68 --abort-temp-c 95
```

> **Hinweis zum MCP-Lock:** Solange Antigravity den MCP-Server `contextra-local-dev` (registriert in `~/.gemini/config/mcp_config.json`) aktiv hält, schützt `LsmStorage` das Standard-Datenverzeichnis `target/local-llm/contextra-repo-db` exklusiv per `DirLock`. In Antigravity stehen direkt die MCP-Tools `contextra_dev_search`, `contextra_dev_ask`, `contextra_dev_reindex` und `contextra_dev_status` bereit.

---

## Thermoschutz (einmalig mit `sudo` empfohlen)

Um den fehlerhaften ASUS-ACPI-Trip-Point (`critical = 103 °C`, `passive = 110 °C`) dauerhaft zu entschärfen und die APU 15–20 °C kühler laufen zu lassen:

```bash
sudo ./tools/local-llm/thermal_protect.sh install
sudo apt update && sudo apt install -y ryzenadj
sudo ./tools/local-llm/thermal_protect.sh llm-mode
```

Für reine CPU-Kompilierläufe kann jederzeit mit `sudo ./tools/local-llm/thermal_protect.sh turbo-mode` umgeschaltet werden.
