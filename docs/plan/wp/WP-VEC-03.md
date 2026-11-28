---
title: "WP-VEC-03 Dateiformat v3 mit Integrität (FND-VEC-03)"
kind: wp
status: offen
id: WP-VEC-03
verified_at: null
spec_basis: d9ebd1192
source: Vector-Spez.
---

# WP-VEC-03 — Dateiformat v3 mit Integrität (FND-VEC-03)

**Ziel:** Explizit versioniertes, prüfsummengesichertes, abwärtskompatibel lesbares Format.

**Layout (little-endian, Offsets 64-Byte-aligned für Vektordaten):**

```
[Header 128 B]
   magic u32 | version u16 | min_reader_version u16 | flags u32 | required_flags u32
   dimension u32 | m u16 | metric u8 | quant u8 | node_count u64 | entry_point i64 | last_tx_id u64
   section_count u16 | section_table[offset,len,kind,hash16] (feste Obergrenze, z. B. 8)
   header_crc32c u32 (über alle vorherigen Header-Bytes)
[Section NODES] [Section VECTORS] [Section CONNECTIONS] [Section CALIBRATION]
[Trailer 48 B]  commit_magic u64 | file_len u64 | blake3_full[32]
```

flags: `bit0=quantized`, `bit1=docid128`, `bit2=has_sq8_bias`. Unbekannte Bits in `required_flags` führen zu `VecError::Format(UnsupportedFlags)`.

Regeln:

- **Writer** schreibt immer v3; **Reader** liest v1/v2 über getrennte, explizite Parser (feste Größen pro Version, **keine** Längenraterei wie `76`/`64`).
- `Verify::Header` (O(1)): Magic, Version, Header-CRC, Trailer-Magic und `file_len == tatsächliche Länge`, Section-Table konsistent (Bounds, keine Überlappung, Alignment), DocId-Breite gegen Compile-Feature. Default für mmap.
- `Verify::Full` (O(n), gestreamt): `blake3_full` plus Section-Hashes. Default beim Laden in den RAM, in `repair()` und im CLI/Inspect.
- Neighbor-IDs: `Verify::Full` validiert `id < node_count` und Layer-Zählung. Im Header-Modus wird beim Zugriff validiert (Fehler zählen, Nachbar überspringen, Metrik `corrupt_neighbor_skipped`).
- CONNECTIONS erhält eine **Layer-Offset-Tabelle pro Node** (`u32 × (layers+1)`), damit `get_connections(layer)` O(1) ist und ohne `Vec`-Allokation als Iterator über `&[u8]` arbeitet.
- Goldene Fixtures v1/v2/v3 (je Quantized/Unquantized, 64/128-Bit DocId) unter `tests/fixtures/` sind eingecheckt und werden bei jedem Lauf geladen.

**Akzeptanzkriterien**

- Property-Test: Für jede Fixture-Datei führt **jeder** einzelne Bitflip zu `Err` in `Verify::Full` (stichprobenartig 10k Positionen in CI, vollständig nightly).
- Truncation an jeder Byte-Grenze → `Err(Corrupt::Truncated)`, nie Panic.
- Fuzz-Target `fuzz_hnsw_persistence` mit Fixtures als Seeds, 0 Crashes über 10 Minuten in CI.
