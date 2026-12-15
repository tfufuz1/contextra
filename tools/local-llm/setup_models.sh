#!/usr/bin/env bash
# Lädt das einzige Modell von contextra-dev: ein kleines Embedding-Modell (rund 260 MiB).
set -euo pipefail

export OLLAMA_HOST="${OLLAMA_HOST:-127.0.0.1:11435}"
ollama pull nomic-embed-text:latest
