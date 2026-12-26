# Backlog: `storebench`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p storebench --locked`, danach `cargo clippy` nur für dieses Crate (`-p storebench`).
- **Änderungen wirken auf:** niemandem.
- **Neue Kennungen:** `B-1100` bis `B-1149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1106` | P2 | Löschkanarie: Für den verschlüsselten eigenen Store fehlt die Positivkontrolle (Chiffretext vor dem Löschen merken oder mit Schlüssel dekodierend suchen); Abbruch nur an 120 von rund 5.840 Punkten, kein Stromausfall. Nach Änderungen an Löschweg oder Format wiederholen. | — | `D-225` | Verifiziert |
| `B-1105` | P1 | Großer Lauf (50k/100k, `n=5`, ohne `iso.sh`-Drosselung, ohne Swap) für Suche, Recall, Kaltstart, `memory.current` und Absturztest; `sqlite-vec` fehlt weiter. | — | `F-07`, `F-15` | Ungeprüft |

## Wissen für Änderungen

- Absturztest: je Zyklus werden mindestens `--crash-min-acks` Quittungen abgewartet; sonst ist der Lauf `INVALID`.
- Kaltstart verwirft den Seitencache standardmäßig (`--warm-cache` schaltet ab). `memory.current` braucht `systemd-run --user --scope -p MemorySwapMax=0` je Worker, sonst steht „nicht gemessen“ im Bericht. `drop_caches` greift nur als Root; ohne Rechte reicht `DONTNEED`, ein Schreibfehler bricht den Lauf ab (`9bf0e7c51`).
- Löschkanarie (`D-225`): `storebench canary-run <Ordner> <Dokumente je Hälfte> <Abbruchpunkte> [own|kv]`, braucht `strace` und `unshare`. Belege und Grenzen: `evidence/2026-12-24-loeschkanarie/`.
- Vergleichswerkzeug für Speicher-Backends. Nicht Teil des Produkts, Ergebnisse nur nach `target/reports/`.

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-bench` (`a67a88906`, Worktree `../contextra-wt/prod-bench`), **nicht in `main`**. Mitten in der Arbeit abgebrochen (contextra-bench und storebench).

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1107` | P1 | Löschkanarie bewertet blind: `canary.rs:variant` zählt jeden Fehlschlag (auch fehlendes `strace`) als „getötet“; `canary::main` endet mit Exit 0 trotz Treffern, falschem `Purged` oder `ABGEBROCHEN`; 0 Abbruchpunkte gelten als bestanden; alte JSON-Dateien überleben einen Abbruch; blinder verschlüsselter Lauf sieht wie bestanden aus. | — | — | Statisch geprüft |
| `B-1108` | P1 | Löschnachweis über den Median (`report.rs:evaluate_rule`): Reste in 2 von 5 Läufen gelten als „GEWONNEN“; `storebench all` endet mit Exit 0 bei Löschresten oder Crash-Verlust. | — | — | Statisch geprüft |
| `B-1109` | P1 | `storebench all` hält gedrosselte (`cpu.max`, `nice`), warme (`--warm-cache`) und zu kurze Läufe (`--crash-cycles 1`) für entscheidungsfähig; unlesbares `/proc/vmstat` zählt als „kein Swap“; fehlendes `VmRSS` wird 0; Kaltstart ohne Treffer und `--repeats 0` ergeben Messwerte. | — | — | Statisch geprüft |
| `B-1110` | P2 | `storebench all` lässt bei Abbruch `results.json`/`ENTSCHEIDUNG.md` des Vorlaufs stehen; mit `--stages` nennt der Bericht eine größere Korpusgröße als gemessen. | — | — | Statisch geprüft |
| `B-1111` | P2 | Löschweg-Lücken: `storebench` und Kanarie fahren weder `drop_collection` noch `erase_tenant` (`491f51434`) noch den Crypto-Shred-Pfad aus `3d49a7e1f`; `worker_erasure` löscht ohne Flush aus rund 22 Dokumenten und belegt nichts über SSTables und Compaction. | — | — | Statisch geprüft |
