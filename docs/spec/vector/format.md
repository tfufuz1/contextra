---
title: "Vector-Dateiformat v3"
kind: spec
status: normativ
source: MSA v2.0 §7.4
---

### 7.4 Dateiformat v3 (WP-VEC-03)

```text
[Header 128 B] magic u32 | version u16 | min_reader_version u16 | flags u32 | required_flags u32
   dimension u32 | m u16 | metric u8 | quant u8 | node_count u64 | entry_point i64 | last_tx_id u64
   section_count u16 | section_table[offset,len,kind,hash16] (≤ 8) | header_crc u32 (CRC-32 IEEE)
[NODES] [VECTORS 64-B-aligned] [CONNECTIONS mit Layer-Offset-Tabelle u32×(layers+1)] [CALIBRATION]
[Trailer 48 B] commit_magic u64 | file_len u64 | blake3_full[32]
```

`flags`: bit0 quantized, bit1 docid128, bit2 has_sq8_bias; unbekannte `required_flags` ⇒ `UnsupportedFlags`. Writer schreibt nur v3; Reader liest v1/v2 über getrennte Parser mit festen Größen (bis 0.3, mit `warn`). `Verify::Header` (O(1), Default mmap) prüft Magic, Version, Header-CRC, Commit-Magic, `file_len`, Section-Table (Bounds, Überlappung, Alignment), DocId-Breite. `Verify::Full` (gestreamt, Default beim RAM-Laden, `repair()`, Inspect) prüft zusätzlich `blake3_full`, Section-Hashes, `id < node_count`. Goldene Fixtures v1/v2/v3 (quantisiert/unquantisiert, 64/128-Bit-DocId) unter `tests/fixtures/`.
