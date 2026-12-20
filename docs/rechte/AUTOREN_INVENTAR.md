# Autoren-Inventar (`WP-G`, Rechtekette)

**Stand:** 2026-12-20 · **Basis:** `git log` auf `main` (**7.044 Commits** inkl. WP-F `444e9f3de`, WP-J `cd056802e`, WP-B/E2 `66c75aa88`; 7.041 Commits am Ausgangs-HEAD `f503794eb`).
Eingang für [`ANWALTSAUFTRAG.md`](ANWALTSAUFTRAG.md).

## Zusammenfassung

- **Repository-Eigner (`tfufuz1`):** 5.592 Commits (79,4 %); menschlicher Anteil ist aus der Git-Historie **nicht bestimmbar (`U`)**.
- **`google-labs-jules[bot]`:** 1.260 Commits (17,9 %).
- **`Claude` (über 4 E-Mail-Adressen):** 127 Commits (1,8 %).
- **`github-actions[bot]`:** 35 Commits (0,5 %).
- **Weitere Agenten- und Fremdidentitäten (`*-agent`, `me11ns`):** 30 Commits (0,4 %).

> **Hinweis:** Im `git shortlog -sn --all -e` (über alle Refs/Tags) können höhere Summen durch historische nicht-`main`-Refs auftreten; die Tabelle unten basiert exakt auf der aktuellen `main`-Historie (`git log --format=...`).

## Vollständige Tabelle aller Commit-Identitäten (`main`)

| Autor `<E-Mail>` | Commits | Zeitraum | Hauptpfade (Anzahl Dateiänderungen) | Einordnung |
| --- | ---: | --- | --- | --- |
| `tfufuz1 <tfufuz@gmail.com>` | 5.592 | 2026-05-05 – 2026-12-20 | `evidence/bench-20261128T032417Z-ff2c2a41c` (9772), `crates/contextra-store` (5611), `acta/archive` (3915) | Mensch / gemischt (**U**) |
| `google-labs-jules[bot] <161369871+google-labs-jules[bot]@users.noreply.github.com>` | 1.260 | 2026-05-05 – 2026-11-12 | `crates/contextra-store` (2605), `crates/contextra-vector` (970), `crates/contextra-engine` (817) | Agent/Bot (Google Jules) |
| `Claude <noreply@anthropic.com>` | 95 | 2026-11-16 – 2026-12-11 | `crates/contextra-store` (220), `crates/contextra-engine` (173), `crates/contextra-vector` (154) | Agent (Anthropic Claude) |
| `github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>` | 35 | 2026-10-02 – 2026-10-25 | `docs/unwrap_baseline_history.jsonl` (34), `.github/unwrap_baseline.txt` (3), `docs/mutation_score_history.jsonl` (1) | CI-Bot (GitHub Actions) |
| `Claude <claude@anthropic.invalid>` | 19 | 2026-11-21 – 2026-11-22 | `crates/contextra-vector` (188), `crates/contextra-graph` (126), `crates/contextra-store` (69) | Agent (Anthropic Claude) |
| `Claude <claude@users.noreply.invalid>` | 11 | 2026-12-05 – 2026-12-07 | `crates/contextra-mcp` (16), `crates/contextra-graph` (13), `PROGRESS.log` (11) | Agent (Anthropic Claude) |
| `trulli-agent <trulli@agents.local>` | 10 | 2026-11-10 – 2026-11-18 | `crates/contextra-store` (33), `docs/diagnostics` (14), `crates/contextra-vector` (8) | Agent (lokale Identität, **U**) |
| `kaiser-agent <kaiser@agents.local>` | 6 | 2026-12-07 – 2026-12-07 | `crates/contextra-checkpoint` (6), `PROGRESS.log` (1) | Agent (lokale Identität, **U**) |
| `me11ns <tfufuz@gmail.com>` | 4 | 2026-12-02 – 2026-12-09 | Merge-/Leere Diff-Einträge | Alias / Eigner (**U**) |
| `Claude <claude@anthropic.com>` | 2 | 2026-11-19 – 2026-11-19 | `crates/contextra-ids` (11), `docs/diagnostics` (7), `crates/contextra-types` (2) | Agent (Anthropic Claude) |
| `fseng-agent <fseng@agents.local>` | 2 | 2026-11-18 – 2026-11-18 | `docs/crates` (23), `crates/contextra-engine` (7), `crates/contextra-mcp` (5) | Agent (lokale Identität, **U**) |
| `franz-agent <franz@agents.local>` | 2 | 2026-10-06 – 2026-11-15 | `crates/contextra-db` (2), `crates/contextra-kvcache` (1) | Agent (lokale Identität, **U**) |
| `seng-agent <seng@agents.local>` | 2 | 2026-11-12 – 2026-11-12 | `crates/contextra-mvcc` (3), `crates/contextra-types` (2), `crates/contextra-ids` (2) | Agent (lokale Identität, **U**) |
| `sefre-agent <sefre@agents.local>` | 1 | 2026-11-18 – 2026-11-18 | `crates/contextra-erasure` (1) | Agent (lokale Identität, **U**) |
| `tfufu-agent <tfufu@agents.local>` | 1 | 2026-11-18 – 2026-11-18 | `docs/crates` (2), `docs/REFACTORING.md` (1), `docs/SPEC.md` (1) | Agent (lokale Identität, **U**) |
| `postler-agent <postler@agents.local>` | 1 | 2026-11-10 – 2026-11-10 | `crates/contextra-router` (9) | Agent (lokale Identität, **U**) |
| `tfufu-agent <tfufuz@gmail.com>` | 1 | 2026-10-26 – 2026-10-26 | `docs/spec` (1) | Agent (lokale Identität, **U**) |

## Reproduzierbarer Befehl

```sh
git log --format='%x1e%an <%ae>|%ad' --date=short --name-only
```
