# Backlog: `contextra-sys`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-sys --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-sys`).
- **Änderungen wirken auf:** `store`, `vector`.
- **Neue Kennungen:** `B-200` bis `B-249`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-47b` | P3 | Kernel-Boot-Kennung und `CLOCK_BOOTTIME` lesen (Linux). Andere Plattformen melden „nicht verfügbar“, nie einen Ersatzwert. | — | `D-188` | Soll |
| `B-200` | P2 | Windows- und macOS-Pfade sind gebaut, aber nie ausgeführt worden. Befunde aus dem CI-Lauf von `B-33` hier beheben. | `B-33` | `R-4` | Ungeprüft |

## Wissen für Änderungen

- Eine von zwei `unsafe`-Inseln: jeder Block mit `// SAFETY:`.
- Einzige Stelle für `sync_all`, `sync_dir` und `rename` mit Dauerhaftigkeit.
