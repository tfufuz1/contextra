#!/usr/bin/env bash
# PostToolUse: formatiert nur die gerade geänderte Rust-Datei (statt cargo fmt --all).
set -euo pipefail
f=$(jq -r '.tool_input.file_path // empty')
case "$f" in
  *.rs) [ -f "$f" ] && rustfmt --edition 2021 "$f" 2>&1 | head -20 || true ;;
esac
exit 0
