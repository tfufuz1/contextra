# PLAN — `contextra-bench`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Tooling
> Norm: `docs/SPEC.md` §10.2; Regel 6 (Baselines geschützt); `D-38`, `D-70`, `D-76`. Alte Fassung (`WP-B-01`…`06`, `N9-BENCH-1`): `git show ad9f3cd99:benchmarks/contextra-bench/PLAN.md`.

## Auftrag

Reproduzierbare Messung der Gates aus §10.2 auf schwacher Mittelstands-Hardware: 2–4 Kerne, 8–16 GB RAM, SATA-SSD oder NVMe. Eine Messung zählt nur mit Angabe von Dateisystem, HEAD, Frequenz und Temperatur sowie MAD/Median.

## Messregeln

- **BE-1** Gemessen wird nur die benannte Operation. Setup läuft per `iter_batched`, der Zustand bleibt über Iterationen konstant.
- **BE-2** Gedrosselte Läufe werden verworfen und begrenzt wiederholt; die Zahl der verworfenen Läufe steht im Bericht (`N9-BENCH-1`).
- **BE-3** `SETUP_DOMINIERT`, Einzellauf und `INVALID` ⇒ `FAIL`.
- **BE-4** Kein `tmpfs` für Durability-Messungen (`D-03`).

## Rev.-9-Gates (neu)

| Gate | Messung | Schwelle |
| --- | --- | --- |
| B-1 | `fsync` je Commit (`strace -c`, Insert/Upsert/Delete) | ≤ 1 |
| B-8 | Flat 20k×384 SQ8 | p50 ≤ 1 ms; 1 %-Filter ≤ 150 µs |
| B-7 | Kaltstart 100k Chunks bis erste Antwort | ≤ 1 s |
| B-2 | Suche nach 10⁶ Retires vs. frisch | ≤ 1,2× |
| B-3 | Allokationen je Query (zählender Allocator) | nicht proportional zur Indexgröße |
| B-4 | Bytes je Chunk auf Platte (384-dim) | Bericht, Ziel in §10.2 |
| Insert-p99 | 10k vs. 100k | ≤ 1,5× |
| Ingest | Markdown ohne Embedding, R1, `Synced` | ≥ 2000 Chunks/s |

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `N9-BENCH-1` | Frequenz/Temperatur je Lauf (`bench_lib/hardware.py`), MAD/Median, CV nur informativ | `python3 -m pytest tools/tests -q` |
| `V0-BE` | Messung ohne Gate: `fsync`/Insert, Open-Zeit und RSS-Spitze bei 10k/100k, Intent-Keys nach N Inserts | Evidenzordner |
| `V1…V4-BE` | Benches für die Rev.-9-Gates oben | Schwellen |
| `WP-B-03` | erledigt (`E-51`, `E-52`) | – |
| `WP-B-01` | `sled` raus | `cargo deny check` |
| `WP-B-02` | Root-Dateien einbinden oder löschen; keine Panics in Benches | Clippy |
| `WP-B-04` | Szenario B real; ≥ 60-Query-Eval statt Fixture `2026-09-03` (`F2.5`) | `R@5`, `MRR` ≥ bestes Einzelsignal |
| `WP-B-06` | Runner-Regeln BE-1…BE-3, Pflicht-Benches | Re-Parse alter Evidenz ⇒ `FAIL` wo nötig |
| `WP-B-05` | Gesamtnachweis auf Zielhost (`F4.1`) | 0 `FAIL`/`ABGEBROCHEN`/`INVALID` |

## Entfällt

`mvcc` `ssi_validation_by_history_len` entfällt endgültig (`PA-24` entschieden, SSI wird in `V3` gelöscht, `D-83`).
