# AGENTS.md — `contextra-cli`

> Ergänzt `/AGENTS.md`. Binary `contextra` (`D-48`). Verbindlich: [PLAN.md](PLAN.md).

Ring 4 / C / alpha, `forbid(unsafe_code)`. Interne Abhängigkeit bisher nur `contextra-gui` (optional).
Verifikation: `./scripts/verify.sh -p contextra-cli`; zusätzlich `cargo clippy -p contextra-cli --features gui-demo --all-targets -- -D warnings`.
