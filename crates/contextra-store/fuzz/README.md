# Fuzzing infrastructure for `contextra-store`

Dieses Verzeichnis enthält die 12 `cargo-fuzz`-Targets für `contextra-store` (`WP-B`, `AB-1`).

## Targets

| Target | Zweck |
| --- | --- |
| `wal_roundtrip` | Raw-Byte-Streams gegen `replay_segment_streaming` (`MFW5`-WAL) |
| `wal_mutation_chaos` | Mutierte WAL-Sequenzen und Chaos-Wiedergabe |
| `fuzz_sstable_binary_search` | Binärsuche über beliebige SSTable-Eingaben |
| `fuzz_manifest_load` | Dekodierung und Validierung von Manifest-Dateien (`CMAN`/`MFMN`) |
| `fuzz_wal_replay` | Vollständiger WAL-Replay über beliebige Segmente |
| `fuzz_memtable_concurrent` | Nebenläufige MemTable-Schreib- und Leseoperationen |
| `fuzz_compaction_interleave` | Verschränkte Compaction- und Flush-Abfolgen |
| `fuzz_recovery_arbitrary_state` | Wiederherstellung aus beliebigen Verzeichnis-/Dateizuständen |
| `fuzz_sstable_block_footer` | Dekodierung von SSTable-Block-Footern |
| `fuzz_tenant_codec` | Mandantenpräfix-Kodierung/-Dekodierung |
| `fuzz_csg2_decode` | Dekodierung von `CSG2`-Segmenten |
| `fuzz_inspect_frame_slice` | Inspektion beliebiger `MFW5`-Frame-Slices |

## Seed-Korpora

Beim CI-Lauf werden Seed-Eingaben aus `crates/contextra-store/tests/fixtures/*.sst` und
`crates/contextra-store/tests/fixtures/golden/*` in den jeweiligen Korpus kopiert und per
`actions/cache` gesichert.

## CI-Workflows

- **Nächtlich (600 s je Target):** `.github/workflows/fuzz.yml` (mit `selftest=true` für Rotlauf-Positivkontrolle über `--features selftest-panic`, `R-12`).
- **Abnahme (`AB-1`, 3600 s je Target):** `.github/workflows/fuzz-acceptance.yml` (`workflow_dispatch` mit optionalem `commit_sha`).

## Lokal ausführen

```bash
cargo +nightly-2026-12-01 fuzz run wal_roundtrip -- -max_total_time=60 -rss_limit_mb=2048 -timeout=30
```
