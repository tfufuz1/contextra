# Backlog: `storebench`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p storebench --locked`, danach `cargo clippy` nur für dieses Crate (`-p storebench`).
- **Änderungen wirken auf:** niemandem.
- **Neue Kennungen:** `B-1100` bis `B-1149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1105` | P1 | Großer Lauf (50k/100k, `n=5`, ohne `iso.sh`-Drosselung, ohne Swap) für Suche, Recall, Kaltstart, `memory.current` und Absturztest; `sqlite-vec` fehlt weiter. | — | `F-07`, `F-15` | Ungeprüft |

## Wissen für Änderungen

- Absturztest: je Zyklus werden mindestens `--crash-min-acks` Quittungen abgewartet; sonst ist der Lauf `INVALID`.
- Kaltstart verwirft den Seitencache standardmäßig (`--warm-cache` schaltet ab). `memory.current` braucht `systemd-run --user --scope -p MemorySwapMax=0` je Worker, sonst steht „nicht gemessen“ im Bericht. `drop_caches` greift nur als Root; ohne Rechte reicht `DONTNEED`, ein Schreibfehler bricht den Lauf ab (`9bf0e7c51`).
- Vergleichswerkzeug für Speicher-Backends. Nicht Teil des Produkts, Ergebnisse nur nach `target/reports/`.
