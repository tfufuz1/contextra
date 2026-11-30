#!/usr/bin/env bash
# Zieht die lokalen Basis- und Embedding-Modelle in die Vulkan-beschleunigte Ollama-Instanz
# und baut die drei Contextra-Spezialprofile.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export OLLAMA_HOST="${OLLAMA_HOST:-127.0.0.1:11435}"

echo "=== Verwende Ollama-Endpunkt: http://${OLLAMA_HOST} ==="

MODELS=(
  "nomic-embed-text:latest"
  "qwen3-embedding:0.6b"
  "qwen3:1.7b"
  "qwen2.5-coder:3b-instruct-q4_K_M"
  "qwen3:4b"
)

for model in "${MODELS[@]}"; do
  echo ""
  echo ">>> Ziehe Basismodell: ${model}"
  ollama pull "${model}"
done

echo ""
echo ">>> Erzeuge maßgeschneiderte Contextra-Profile..."
ollama create contextra-coder -f "${SCRIPT_DIR}/modelfiles/Modelfile.contextra-coder"
ollama create contextra-architect -f "${SCRIPT_DIR}/modelfiles/Modelfile.contextra-architect"
ollama create contextra-fast -f "${SCRIPT_DIR}/modelfiles/Modelfile.contextra-fast"

echo ""
echo "=== Installierte Modelle auf ${OLLAMA_HOST} ==="
ollama list
