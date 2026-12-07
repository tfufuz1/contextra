# PLAN — `contextra-text`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 0/A
> Norm: `docs/SPEC.md` §8.4 (Segmentmodell), §6.9; `D-68`, `D-69`, `D-72`.
> Alte Fassung (Befunde `N-01`…`N-18`, `A-01`…`A-11`, Key-Layout `TFV2`, `AD-1`…`AD-10`): `git show ad9f3cd99:crates/contextra-text/PLAN.md`.

## Auftrag

BM25/WAND über `ChunkSlot` in unveränderlichen Posting-Segmenten und einem RAM-Tail-Segment, mit deutschem Analyzer. Das Crate schreibt nicht in den LSM und kennt keine Transaktion. Löschung und Snapshot laufen nur über `&QueryScope` und die Sichtbarkeitstabelle.

## Soll-Struktur

| Modul | Verantwortung | Paket |
| --- | --- | --- |
| `analyzer/` | Tokenizer, Morphologie, `compound_splitter` | bestehend |
| `tail.rs` | RAM-Tail-Segment: Postings neuer Slots, gefüllt beim Anwenden des Batches | `V2`/`V3` |
| `segment/` | Lexikon, delta-kodierte Slots, TF, Längen; `mmap`; Hintergrund-Merge; Flush schreibt das Tail als Segment | `V4` |
| `wand.rs` | WAND/BlockMax über Segmente + Tail; prüft `scope.allowed` und Sichtbarkeit je Kandidat | `V1`/`V2` |
| `stats.rs` | `idf`/`avgdl` je Collection, aus Segment-Kopf + Tail, unter `scope.seq` stabil | `V2` |
| `cache.rs` | SIEVE für Segmentblöcke mit Byte-Budget (`D-55`) | `V4` |

## Invarianten

- **TX-1** 0 LSM-Zugriffe je Query.
- **TX-2** Gleiche Anfrage am gleichen `seq` ⇒ gleiche Scores und Ränge, auch nach späteren Commits (löst `N-10`).
- **TX-3** Gleichstand: Tie-Break Slot ↑, kein Kandidat mit Score == Schwelle wird verworfen (`N-13`); kein Überlauf am Slot-Ende (`N-12`).
- **TX-4** Dekodierfehler ⇒ typisierter Fehler mit Schlüsselklasse, nie `.ok()` oder Fallback (`N-05`, `N9-TEXT-1`).
- **TX-5** Analyzer-Kennung steht im Segment-Kopf; Abweichung beim Öffnen ⇒ Fehler, kein stiller Wechsel (`N-15`).
- **TX-6** Ring 0: kein `tokio`, kein `block_on` (`scanner.rs:78-83`), kein `spawn_blocking` (`erasure.rs:406`).
- **TX-7** Kein `tracing::instrument` mit Text- oder Dokumentargumenten (PII, `A-08`).

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `WP-12` | Test-Infrastruktur zuerst: Zähler `storage_gets`, `cache_*`, `tail_postings` | Zähler im Test sichtbar |
| `V2-TX` | Postings über Slots; Tail statt `pl:`/`plb:`/`dl:`/`fw:`/`tbs:`; Löschung nur über Sichtbarkeit | T-1, T-11 |
| `V3-TX` | Kein `storage.commit` im Index (`index_struct.rs:768-771`); Anwendung nach dem Append | B-1, T-7a |
| `N9-TEXT-1` | Dekodierfehler werden zu fehlenden Treffern → Fehler | roter Test zuerst |
| `WP-06r` | WAND-Fixes `N-12`, `N-13` | Differentialtest mit Gleichständen |
| `WP-04r` | Modulzyklus `domain ⇄ morphology` (`A-04`), `min_component_len` (`A-05`), ≥ 500 Komposita-Golden | Golden grün |
| `V4-TX` | Segmentformat, Merge, SIEVE-Cache, Byte-Budget (`A-01`) | Golden je Format, Crash je Flush-Schritt, T-13 |
| `WP-09` | BM25-Latenz, allokationsarmer Analyzer, Query- und Skalierungs-Benches (`A-06`) | `text_bench` mit Schwelle (`D-45`) |
| `WP-01` | Clippy 0, Fuzz-Manifest (`A-10`), tote Features (`A-09`) | `cargo fuzz build` |
| `WP-P0` | Clippy 0 + `-F`-Clippy-Integritätsgate (`D-85`) | `cargo clippy --lib --bins -- -F ...` |
| `V5-TX` | `TextIndex` synchron | Arch-Gate |

## Entfällt durch Rev. 9

Key-Layout `TFV2` (`AD-2`, `AD-3`), Staging und `TxOverlay` (`AD-5`), `TombstoneSet` (`AD-6`), `DeltaPostingBuffer`, Cross-Tx-Leak, Lost Update, Statistik vor Commit und Rollback-Leeren (`N-02`, `N-03`, `N-04`, `N-06`, `N-07`), `'0'`-Präfix-Bug und `u64::MAX`-Fallback (`N-08`, `N-09`, `N-11`), Namespace-Mehrdeutigkeit (`N-14`), `N-16`, `docid-128` (`N-01`), `inverted/purge.rs` und `TextScanner` (`WP-02`: die Löschung physisch erledigt der Segment-Merge).

## Nicht-Ziele

Keine Phrasen- oder Positionssuche vor dem Pilot; keine zweite Sprache ohne Goldset.
