---
name: contextra-local-llm
description: >-
  Use this skill when searching or querying Contextra's architecture and source code locally via Contextra's own hybrid RAG engine, using the local Vulkan-accelerated Ollama models (`contextra-coder`, `contextra-architect`, `contextra-fast`), or running reproducible local LLM and retrieval benchmarks on this machine.
---

# Contextra Lokales LLM-, Dogfooding- & Benchmark-Setup

Dieses Endgerät (AMD Ryzen 5 3500U, Radeon Vega 8 Vulkan iGPU, 6,8 GiB Grafikspeicher) betreibt eine lokal gehärtete, Vulkan-beschleunigte Ollama-Instanz samt eingebetteter **Contextra-Dogfooding-Engine** (`LsmStorage` + `Bm25Scorer` + `HnswIndex` + `rrf_fuse`).

## 1. Laufzeit & Modelle (`127.0.0.1:11435`)

- **Systemd-User-Service:** `systemctl --user status ollama-vulkan.service` (`OLLAMA_VULKAN=1`, `OLLAMA_IGPU_ENABLE=1`, `OLLAMA_FLASH_ATTENTION=1`, `OLLAMA_KV_CACHE_TYPE=q8_0`, `OLLAMA_NO_CLOUD=1`).
- **Installierte Profile:**
  - `contextra-coder` (`qwen2.5-coder:3b-instruct-q4_K_M`, 8K Kontext, Zero-Panic-/P28-Systemregeln)
  - `contextra-architect` (`qwen3:4b`, 8K Kontext, Ring-Hierarchie, Löschkette G0–G3 & Lock-Ordnung)
  - `contextra-fast` (`qwen3:1.7b`, 4K Kontext, Query-Rewriting & Contextual-Retrieval-Präfixe)
  - `nomic-embed-text:latest` (768d, Standard-Dogfooding-Embedding)
  - `qwen3-embedding:0.6b` (1024d, DE/EN + Rust-Code Benchmark-Embedding)

## 2. MCP-Tools (in `~/.gemini/config/mcp_config.json` registriert)

Über den stdio-MCP-Server `contextra-local-dev` stehen in Antigravity bereit:
- `contextra_dev_search`: Hybride Contextra-Suche (`BM25 + HNSW + RRF`) mit `Datei:Start-Ende`-Provenienz.
- `contextra_dev_ask`: Lokale RAG-Antworten über `contextra-coder` / `contextra-architect`.
- `contextra_dev_reindex`: Inkrementelles Update des Repository-Index per BLAKE3-Datei-Hash.
- `contextra_dev_status`: Zustand von LSM-Store, HNSW-Vektoren und geladenen Vulkan-Modellen.

## 3. CLI-Schnellbefehle (`tools/local-llm/ctx-llm`)

```bash
# Index aktualisieren (inkrementell)
./tools/local-llm/ctx-llm index

# Hybride Contextra-Suche über SPEC & Rust-Code
./tools/local-llm/ctx-llm search "ReadGate fail-closed"

# Lokale Architektur-/Code-Frage stellen
./tools/local-llm/ctx-llm ask "Wie lautet die Lock-Rangordnung im Store?" --model contextra-architect

# Interaktiver Chat im Terminal
./tools/local-llm/ctx-llm chat contextra-coder

# Vollständiger End-to-End Contextra + Local-LLM Benchmarklauf
./tools/local-llm/ctx-llm bench
```

## 4. Validierung

- Prüfe den Dienst: `OLLAMA_HOST=127.0.0.1:11435 ollama list`
- Prüfe den Index- & Laufzeitstatus: `./tools/local-llm/ctx-llm status`
- Benchmark-Berichte liegen unter `benchmarks/results/local_llm_contextra_bench.{json,md}` (bestehende Regressions-Baselines `baseline_metrics.json` und `baseline_recall.json` bleiben unangetastet).
