# Evidence: WP-14B, Schritt 0 (Konkurrenz-Baseline), keine Implementierung

- **HEAD (Referenz):** `868a64362`.
- **Paket:** `contextra-vector`, neuer Bench `benches/contention_bench.rs`, Registrierung in `crates/contextra-vector/Cargo.toml` (`[[bench]]`, `harness = false`).
- **Messumgebung:** wie `evidence/2026-12-01-wp14-distance-validation/README.md`. **2 vCPUs**, 12 Threads (4 Reader, 1, 4 oder 8 Writer). Die Ergebnisse sind **orientierend** und durch CPU-Überbelegung dominiert.

## Ausführung

Befehl: `cargo bench -p contextra-vector --locked --bench contention_bench`
Dauer je Konfiguration: 3 s. Frischer Index mit 2000 Vorbelegungsdokumenten je Konfiguration.

| Writer | Suchen (Anzahl) | p50 | p99 | Write-Ops | p99-Verhältnis zu 1 Writer |
| --- | --- | --- | --- | --- | --- |
| 1 | 36 056 | 102,6 µs | 4,88 ms | 3 603 | 1,00 |
| 4 | 39 146 | 100,5 µs | 4,55 ms | 3 396 | 0,93 |
| 8 | 36 317 | 104,6 µs | 4,72 ms | 3 302 | 0,97 |

Klasse: **orientierend**. Die p99-Verhältnisse liegen alle bei etwa 1, also deutlich unter der Abnahmegrenze 1,5x.

## Interpretation (wichtig)

1. Auf dieser 2-vCPU-VM sind 12 Threads aktiv. Die Latenzverteilung (p50 ≈ 0,1 ms gegenüber p99 ≈ 4,8 ms) ist vermutlich
   Scheduler-Verzögerung und nicht Sperrkonkurrenz. Die Messung kann die Konkurrenz zwischen `RwLock`-Schreibern und Lesern nicht isolieren.
2. Die Abnahme des Auftrags (p99 höchstens 1,5x) wäre damit auf dieser Hardware bereits erfüllt, **bevor** irgendein Umbau erfolgt. Ein Nachweis, dass
   der RCU-Umbau Konkurrenz senkt, ist hier nicht möglich.
3. Die Designstoppstelle in `hnsw/types.rs` (RCU-Entwurf, Zeilen ab etwa 131) nennt einen Konflikt mit INV-VEC-ZEROIZE-1, nicht einen gemessenen Engpass.

## Status von WP-14B

- **Schritt 0 (Baseline): erledigt**, mit den oben genannten Einschränkungen.
- **Umbau (Topologie/Payload-Trennung, Seitenarena, Epoch-Drain, Loom-Modell, Slot-Generationen): NICHT umgesetzt.**
  Gründe:
  - Der Auftrag verlangt einen menschlichen Entscheid über den Epoch-Drain (Option a). Der Umbau ist deshalb nur als Vorschlag zu verstehen.
  - Ohne Engpass auf dieser Hardware gibt es keine Messung, die den Umbau rechtfertigt. Ein Umbau ohne Nachweis wäre eine Schein-Abnahme.
  - Der Umfang (Index-Snapshot, Arena, Generationen, Loom-Modell) übersteigt diesen PR.

## Empfehlung für die Fortsetzung

- Messung auf einer Maschine mit mindestens 8 dedizierten Kernen und einem echten Blockgerät wiederholen.
- Prüfen, ob die p99-Latenz der Reader mit der Writer-Anzahl wächst. Wenn nicht, ist der RCU-Umbau nicht begründet.
- Falls ja: Entscheid des Menschen zum Epoch-Drain einholen, danach Umbau hinter einem Feature-Flag.

## Ausgeführt / nicht ausgeführt

- Ausgeführt: Release-Build und Lauf des Benches (Exit 0), `cargo clippy` für die Bench-Datei im Rahmen von `--all-targets` (siehe Hinweis unten).
- Nicht ausgeführt: Stresstests, Loom-Modell, RAM-Messung (`tests/ram_reduction.rs`) und Fixture-Vergleich, weil kein Umbau erfolgte.

Hinweis: Die Bench-Datei verwendet `unwrap` und `expect` (Bench-Ausnahme, wie `distance_bench`).
