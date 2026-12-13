<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-types`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-types` (`crates/contextra-types`) |
| Ring/Klasse | 0 / B (Fundament mit Typvertrag) |
| Disposition | umbauen (`D-126`) |
| Stand | 11.12.2026, `HEAD dd639cc` (Revision 2, ersetzt die Fassung vom 08.12.2026) |
| Reifegrad | stabil im Kern; alle Schritte aus §10 erledigt; Codec-Umstellung der Leser liegt bei `store`/`graph` |
| Entscheidungen | D-126, D-110, D-111, D-77, D-94, D-151 (offen, RF-1) |
| Befunde | `W-53`, `W-76`, `AU-S02`, Wurzel-Plan `B-8` (Überlauf `candidate_k`), `RP-1`, `RP-5`, `RP-7` |
| SPEC | §3.1, §4 R-1, R-6, R-9, §5.1 |

## 2. Zweck und Abgrenzung

Gemeinsame Grundtypen aller Crates: Kennungen (`CommitSeq`, `ChunkSlot`, `GenerationId`, `CollectionName`, `TenantId`, `DocId`, Referenztypen), Fehler (`ContextraError` ≤ 24 B, `ErrorClass`), `ModelFingerprint`, `ProvenanceRecord`, Filterausdruck `FilterExpr`, Suchstrukturen (`HybridQuery`, Budgets), Löschkette-Typen (`erasure.rs`). Besitzer jeder Kennung, die über Crate-Grenzen geht. **Neu in dieser Revision:** Besitzer des gemeinsamen Binär-Codecs (`ByteReader`/`ByteWriter`, RP-7) und der Eingabeprüfung `HybridQuery::validate()` gegen `MAX_SEARCH_K` (RP-5).

**Nicht Aufgabe dieses Crates:**

- I/O, `tokio`, `unsafe` (`#![forbid(unsafe_code)]`)
- Serialisierung auf die Platte (macht der Besitzer des Formats; hier nur der **Codec-Baukasten**)
- Berechnung von Fingerprints (macht `infer-http`)
- Hashing von Konfigurationen für LLM-Aufrufe (`ConfigFingerprint` entfällt, siehe Schritt 3)

## 3. Ist-Stand

Zählung am HEAD `dd639cc` (`find`, `wc -l`, `grep`): **28** Dateien unter `src/`, **9 299** Zeilen `src`, **2 360** Zeilen `tests/` (13 Testdateien, 1 Bench, kein Fuzz), **203** `pub fn` (Ziel ≤ 150). Eingehende Kanten: 188 Quelldateien anderer Crates nennen `contextra_types`.

**Größte Module:** `error.rs` (1 429), `types/saos.rs` (922), `types/budget.rs` (715), `erasure.rs` (715), `error_dto.rs` (682), `types/domain/misc.rs` (602), `types/domain/ids.rs` (533), `ids.rs` (453), `types/filter.rs` (427).

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `CommitSeq`, `ChunkSlot`, `GenerationId`, `CollectionName` | ✔ | ✔ | ✔ | – | `ids.rs` |
| `ContextraError` ≤ 24 B | ✔ | ✔ | ✔ | – | `const assert` `error.rs:606` |
| `ErrorClass` + `class()` + `retryable()` | ✔ | ✔ | ✔ | – | `error.rs:612…655`, Test `error_class_suite` |
| ohne `bincode` | ✔ | ✔ | ✔ | – | Abhängigkeit entfernt (Fassung 10.12.); `text` und `graph` führen eigenes `bincode` (P7.6) |
| `ProvenanceRecord` hier | ✔ | ✔ | ◐ | – | `provenance.rs` (300 Zeilen), Re-Export in `lib.rs`; Roundtrip-Test nicht gefunden |
| ohne `sha2` | ✔ | ✔ | ✔ | – | `ConfigFingerprint` und `sha2` entfernt (Schritt 6); `cargo tree -p contextra-types -e normal \| rg sha2` leer |
| `DocId` fest `u64` | ✔ | ✔ | ✔ | – | Feature `docid-128` entfernt (Schritt 5), auch in `text`, `store`, `graph`; `DocIdWidth::current()` fest `Bit64`, `Bit128` bleibt nur zum Lesen alter Schemata |
| Feature `auto-extraction-opt-out` entfernt | ✔ | ✔ | ✔ | – | entfernt (Schritt 5); Engine-Tests ohne `cfg!`-Zweige |
| ohne `bytes` | ✔ | ✔ | ✔ | – | entfernt (Schritt 4); Probe `RUSTFLAGS="-D unused_crate_dependencies" cargo check -p contextra-types --lib` grün |
| Eingabegrenze `k` | ✔ | ✔ | ✔ | – | `HybridQuery::validate()` gegen das vorhandene `MAX_SEARCH_K` (1 000, `misc.rs`), `build()` ruft es auf; Test `hybrid_query_limits_suite` (Schritt 3) |
| Binär-Codec (`ByteReader`/`ByteWriter`, `seal_crc`/`open_crc`) | ✔ | ✔ | ✔ | – | `src/codec.rs`; Umstellung der fünf handgebauten Leser in `store`/`graph` liegt bei deren Plänen (Golden-Fixtures zuerst) |

**Bekannte Defekte und Abweichungen:**

- `ConfigFingerprint` (`misc.rs:525`, SHA-256) hat außerhalb von `types` nur noch den Testnutzer `engine/tests/openie_determinism_and_provenance.rs`; `ports` und `infer-http` sind gelöst (ports Schritt 5). Die Annahme der Fassung vom 08.12., alle Nutzer entfielen mit `D-135`/`D-140`, stimmt nicht. Entfernung ist deshalb ein Kantenschritt über drei Crates.
- Zwei Kennungsmodule: `ids.rs` (Seq, Slot, Referenzen) und `types/domain/ids.rs` (`DocId`, `TenantId`, `CollectionId`). Das ist historisch, nicht entschieden. Zusammenlegung nur mit eigenem Beleg (kein Format betroffen).
- `lib.rs` trägt mehrere `#[allow(deprecated)]`.
- Überlauf-Risiko stromabwärts: Die Engine nutzt eigenen Builder und prüft `k` noch selbst (Engine-PLAN Schritt 4, `saturating_*`); `types` liefert Grenze und `validate()`.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | – | Ring 0, Wurzel (I-TYP-4) |
| extern | `thiserror`, `serde`, `serde_json`, `ahash`, `blake3` | erreicht | R-7, R-8, Wurzel `RP-1` |
| dev | `proptest`, `criterion` | wie heute | Codec-Proptests, Bench |

`ahash` ist im Ziel erlaubt (kein `std::HashMap` in Entscheidungslogik, R-3).

## 5. Zielarchitektur

```
contextra-types/src/
  lib.rs              Re-Exports, keine Logik
  error.rs            ContextraError (Varianten nur am Ende anhängen), ErrorClass, class()
  error_dto.rs        Draht-Darstellung über serde_json
  ids.rs / types/domain/ids.rs   Kennungen (DocId = u64)
  model_fingerprint.rs  ModelFingerprint { dialect, model, dim, normalized, blake3: [u8; 32] }
  provenance.rs       ProvenanceRecord
  types/saos.rs       HybridQuery mit validate() gegen MAX_SEARCH_K (types/domain/misc.rs)
  codec.rs  (neu)     ByteReader, ByteWriter, seal_crc, open_crc, CodecFault   (RP-7)
```

```rust
// Obergrenze: das vorhandene `MAX_SEARCH_K = 1_000` (RF-8, Startwert; Messung ersetzt per
// Register, D-117). Kein zweites `MAX_QUERY_K` (Engine-PLAN §14). Ein Kandidatenfaktor
// entsteht erst mit einem Verbraucher in der Engine.

impl HybridQuery {
    /// `Err(InvalidInput)` für k == 0 oder k > MAX_SEARCH_K; wird von `build()` aufgerufen.
    pub fn validate(&self) -> Result<()>;
}

/// Kleines Fehlersignal; jede Crate bildet es per `map_err` auf den eigenen Fehler ab.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodecFault { Truncated { need: usize, have: usize }, CrcMismatch, Overflow, InvalidUtf8 } // InvalidUtf8: Abweichung, für str_u16 nötig

pub struct ByteReader<'a> { /* Slice + Position, nur `get(..)`, kein `[]` */ }
impl<'a> ByteReader<'a> {
    pub fn new(buf: &'a [u8]) -> Self;
    pub fn u8(&mut self) -> Result<u8, CodecFault>;
    pub fn u16_le(&mut self) -> Result<u16, CodecFault>;
    pub fn u32_le(&mut self) -> Result<u32, CodecFault>;
    pub fn u64_le(&mut self) -> Result<u64, CodecFault>;
    pub fn bytes(&mut self, n: usize) -> Result<&'a [u8], CodecFault>;
    pub fn str_u16(&mut self) -> Result<&'a str, CodecFault>;    // Längenpräfix u16
    pub fn bytes_u32(&mut self) -> Result<&'a [u8], CodecFault>; // Längenpräfix u32
    pub fn remaining(&self) -> usize;
}
pub struct ByteWriter { /* Vec<u8>; str_u16/bytes_u32 prüfen die Länge */ }
pub fn seal_crc(body: &[u8]) -> Vec<u8>;                          // body ‖ crc32
pub fn open_crc(framed: &[u8]) -> Result<&[u8], CodecFault>;
```

`CodecFault` ist **kein** Teil von `ContextraError` (R-6: `size_of ≤ 24`, Varianten nur am Ende). Keine Nebenläufigkeit, keine Locks, keine Allokation in `ByteReader`.

## 6. Datenformate und Persistenz

Keine eigenen Plattenformate. Die Bytes von `CommitSeq` (u64 LE/BE je Schlüssel), `ChunkSlot` (u32 BE im Schlüssel) und `GenerationId` (u64 LE) sind Teil von `store_format` (SPEC §5.1, `D-111`). Der Code steht auf **7**, `spec/02` und `spec/03` sagen 6: Widerspruch offen (Wurzel RF-1, `D-151`). Eine Änderung der Breite ist eine Formatänderung und braucht Rückfrage.

**Codec (neu):** `ByteReader`/`ByteWriter` ändern **keine** Bytes (I-21). Sie sind Werkzeug. Jede Umstellung eines Formats in `store`/`graph` hat vorher Golden-Fixtures aus dem alten Code (siehe `store`-PLAN).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO, ENOSPC, Abbruch, Poison | nicht anwendbar (kein I/O, keine Locks) | – |
| Neue Fehlervariante | nur am Ende anhängen; `class()` muss sie einordnen (Compilerfehler sonst) | Arch-Gate `D-110` |
| `k = 0` oder `k > MAX_SEARCH_K` | `Err(InvalidInput)` aus `validate()`, nie Panic | `hybrid_query_rejects_huge_k` (Proptest über `k ∈ [0, usize::MAX]`) |
| Abgeschnittene oder überlange Bytes im Codec | `CodecFault::Truncated`/`Overflow`, kein Panic, keine Indexierung | `byte_reader_never_panics` (Proptest), Fuzz-Target `fuzz_byte_reader` |
| CRC-Fehler | `CodecFault::CrcMismatch` | `open_crc_detects_bitflip` |
| `D-93` | keine `let _ =`-Ausnahmen | `tests/arch` `d93_expect_kategorien_gelten` |

## 8. Invarianten und Garantiegrenzen

1. **I-TYP-1** `size_of::<ContextraError>() <= 24` (`const assert`).
2. **I-TYP-2** `class()` hat keinen Wildcard-Arm.
3. **I-TYP-3** `DocId` ist `u64`; kein Feature ändert die Breite.
4. **I-TYP-4** Keine Abhängigkeit auf ein anderes Contextra-Crate.
5. **I-TYP-5** Jede `HybridQuery` aus `build()` erfüllt `1 ≤ k ≤ MAX_SEARCH_K` (I-25 der Wurzel).
6. **I-TYP-6** `ByteReader` und `ByteWriter` enthalten weder `[]`-Indexierung noch ungeprüfte Arithmetik (R-1, R-9).
7. **I-TYP-7** Der Codec ändert keine Plattenbytes (I-21).

## 9. Öffentliche API

Öffentlich: Kennungstypen, `ContextraError`, `ErrorClass`, `ModelFingerprint`, `ProvenanceRecord`, `FilterExpr`, `HybridQuery`, `MAX_SEARCH_K`, `ByteReader`, `ByteWriter`, `seal_crc`, `open_crc`, `CodecFault`. Ziel: ≤ 150 `pub fn` (HEAD 203). Die Absenkung gelingt über Entfernen von `ConfigFingerprint`, Features und totem Code (Wurzel `RP-4`), nicht durch Verstecken. `API.md` ist generiert (Rang 6).

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Offen ist, was nicht als erledigt markiert ist.

- **Phase 0.** `PS-F12`: eine `pub fn` entfernen oder auf `pub(crate)` setzen; das Limit 150 bleibt. Test: Zählgate grün. **Erledigt 13.12.2026.**
- **Phase 0.** Offene Schritte 7–9 (Codec, toter Code, Golden) ruhen, soweit keine Phase sie braucht.
- **Phase 1.** `PS-F06`: Fehlervariante `Closed` am Ende von `ContextraError` anhängen (SPEC §4), mit `ErrorClass` und Exit-Code-Zuordnung. `ModelMismatch` ist vorhanden; Klasse „Eingabe“ per Test belegen. **Erledigt 13.12.2026.**

Ein Schritt = ein PR, direkt auf `main` (CLAUDE.md). Der Test wird zuerst geschrieben und ist rot aus dem genannten Grund. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F1.3` | ✔ `ErrorClass` und `class()` in `error.rs` | `error_class_suite` | erledigt (09.12.) | S | 0 % |
| 2 | `V1` | ✔ `ProvenanceRecord` in `types` | – | erledigt; **Rest:** Test `provenance_roundtrip` ergänzen, falls er fehlt | S | 0 % |
| 3 | `RP-5` | ✔ `HybridQuery::validate()` gegen `MAX_SEARCH_K`, `build()` ruft es auf | `hybrid_query_rejects_huge_k` | erledigt (11.12.); Engine-Übernahme im Engine-PLAN Schritt 4 | S | 0 % |
| 4 | `RP-1` | ✔ `bytes` entfernt, Doku `lib.rs:18` korrigiert | Lint-Probe (war rot: `bytes`) | erledigt (11.12.) | S | 0 % |
| 5 | `F1.5` | ✔ `docid-128` und `auto-extraction-opt-out` entfernt; `schema.rs` ohne `cfg!` | `--all-features`-Build ohne `u128`-Zweig | erledigt (11.12.) | S | 100 % der Zweige |
| 6 | `F1.5` | ✔ **Kantenschritt:** `ConfigFingerprint` aus `ports/embedding.rs` (Signatur `158`) und `infer-http` (`trait_impls.rs:21`, Tests `1532…1586`) lösen, danach in `types` löschen, danach `sha2` entfernen | `cargo tree -p contextra-types -e normal \| rg sha2` leer | erledigt (11.12.) | M | 90 % |
| 7 | `RP-7` | `codec.rs`: `ByteReader`, `ByteWriter`, `seal_crc`, `open_crc`, `CodecFault` | Unit- und Proptests, `byte_reader_never_panics`, Fuzz `fuzz_byte_reader` (rot: Modul fehlt) | Fuzz ≥ 10 Min. ohne Panic; Umstellung der Formate erfolgt in `store`/`graph` | M | ✔ 100 % (Fuzz 601 s, 15,4 Mio. Läufe, 0 Panics) |
| 8 | `RP-4` | toter Code in `types` (Compiler-Methode: `pub` verengen, `dead_code` lesen), Zusammenlegung der zwei `ids`-Module nur bei Beleg | `cargo check --workspace --all-targets` zeigt Brüche | `pub fn` ≤ 150 (Zähltest) | M | ✔ 100 % (164 → 150, Gate `pub_fn_count_within_budget`) |
| 9 | `V1` | Test `provenance_roundtrip` und Golden für `ErrorDto`-JSON (Draht stabil) | – | grün | S | ✔ 100 % (`tests/wire_contract_suite.rs`) |

**Reihenfolge:** 7 vor der Codec-Umstellung im `store` (Wurzel `P5`, `RP-7`); 8 zuletzt.

## 11. Teststrategie

- Unit-Tests je Kennung (Ordnung, Grenzen, `from_wire`-Allowlist `D-94`).
- Property-Test: `class()` total; `HybridQuery::build` mit `k ∈ [0, usize::MAX]`; `ByteReader` gegen beliebige Eingaben (kein Panic, Positionsinvariante).
- Golden-Roundtrip: `ContextraErrorDto` JSON, `ModelFingerprint`.
- Größen-Test `ContextraError`.
- Fuzz-Target `fuzz_byte_reader` (neu, eigener Workspace-Ordner wie bei anderen Crates).
- Bench `types_bench` bleibt; der Codec bekommt einen Mikro-Bench (nur zur Messung, kein Gate vor Messung, `D-117`).

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Fehlergröße | `const assert` | ≤ 24 B | ✔ |
| `ErrorClass` total | `tests/arch` | kein `_ =>` | ✔ (Test), Arch-Gate neu |
| Abhängigkeiten | `cargo tree -p contextra-types -e normal` | ohne `bincode`, `sha2`, `bytes` | ✔ |
| Ungenutzte Abhängigkeiten | `tools/cc/unused_deps.sh` (Wurzel `RP-1`) | Liste leer | ✔ (`bytes` entfernt) |
| Eingabegrenze | `hybrid_query_rejects_huge_k` | grün | ✔ |
| `pub fn`-Zähltest | Zähltest | ≤ 150 | 203, rot |
| Codec-Fuzz | `fuzz_byte_reader` | ≥ 10 Min. ohne Panic | neu |
| Rot-Probe | jedes neue Gate einmal absichtlich verletzen (R-12) | Bericht im PR | je Schritt |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Fehlerklasse falsch zugeordnet | MCP meldet falschen nächsten Schritt | Tabelle in `D-110` ist Referenz; Test je Variante |
| Entfernen von `docid-128`/`ConfigFingerprint` bricht andere Crates | Build rot | erst Nutzer lösen (`ports`, `infer-http`), dann hier löschen |
| `MAX_SEARCH_K = 1 000` zu klein für Reranking-Pool | `InvalidInput` im Produktpfad | Wert ist Startwert (RF-8, `D-117`); Messung ersetzt ihn per Registereintrag |
| Codec ändert Bytes unbemerkt | Format bricht (I-21) | Golden aus **altem** Code vor jeder Umstellung (im `store`-PLAN), Umstellung je Format |
| Änderung an `ModelFingerprint` oder Kennungsbreite | Formatänderung | Rückfrage nach CLAUDE.md |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-ports` | ✔ `ConfigFingerprint` aus `generate_stream` gelöst (ports Schritt 5) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-infer-http` | gleiche Ablösung, Typ `ModelFingerprint` bleibt | `crates/contextra-infer-http/PLAN.md` §14 |
| `contextra-engine` | nutzt `MAX_SEARCH_K` und `validate()` (Schritt 3 ✔, Engine Schritt 4) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-store`, `contextra-graph` | Umstellung ihrer Binärleser auf `ByteReader` (Schritt 7) | `crates/contextra-store/PLAN.md` §14, `crates/contextra-graph/PLAN.md` §14 |
| `contextra-mcp` | `ErrorClass`, `MAX_SEARCH_K` für Eingabeprüfung | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-arch-tests` | Arch-Gates `ErrorClass` total, Codec-Regel („keine neue `*Reader`/`*Cursor`-Struktur über Bytes außerhalb `types`“) | `tests/arch/PLAN.md` §14 |
| `contextra-graph` | ✔ `GraphTraversalStrategy::PathRag` entfernt | `crates/contextra-graph/PLAN.md` §14 |
| `contextra-ingest` | `ContextraError`, `ErrorClass`, Kennungen (ingest Schritt 7) | `crates/contextra-ingest/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 13.12.2026 | `HEAD` | `PS-F06`: Variante `ContextraError::Closed` (Klasse `Input`) am Ende, samt DTO-Arm | D-164 |
| 11.12.2026 | `HEAD` | Engine-Schritt 9: `FilterExpr::validate_bounds` mit `MAX_FILTER_DEPTH`/`MAX_FILTER_NODES` aus `contextra-engine/src/filter.rs` übernommen; Test `validate_bounds_limits_depth_and_nodes` | EN-9 |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-126 |
| 09.12.2026 | `84f79ae2f` | Schritt 1: `ErrorClass` und `class()` (ohne Wildcard), `retryable()` nur `Overloaded`; Test `error_class_suite` | D-110 |
| 10.12.2026 | `HEAD` | Schritt 4 (alt): Variante `ContextraError::Bincode` und Abhängigkeit `bincode` entfernt; Golden-Tests der Kennungen auf JSON; Arch-Gate `f15_types_ohne_bincode`. `text` behält eigenes `bincode` bis `text` `F1.5` | D-126 |
| 11.12.2026 | `dd639cc` | **Revision 2:** Ist-Stand neu gezählt; `ProvenanceRecord` als erledigt geführt; Annahme „`ConfigFingerprint` hat keine Nutzer“ korrigiert (`ports`, `infer-http`); neue Schritte `RP-5` (`MAX_QUERY_K`), `RP-1` (`bytes`), `RP-7` (Codec in `types`), `RP-4` (`pub fn` ≤ 150); Schrittnummern neu vergeben, alte 3/4/5 → 6/✔/5 | D-126, Wurzel-PLAN Rev. 2 |
| 11.12.2026 | `566f32ff2` | Schritt 3: `HybridQuery::validate()` gegen vorhandenes `MAX_SEARCH_K`, `build()` prüft (Plan korrigiert: kein zweites `MAX_QUERY_K`, kein `MAX_CANDIDATE_FACTOR` ohne Verbraucher); Schritt 4: `bytes` entfernt | D-126, Engine-PLAN §14 |
| 11.12.2026 | `HEAD` | Gegenstück ports Schritt 5 (`F1.5`): `LlmTextGeneratorStreaming::generate_stream` ohne `ConfigFingerprint` (`ports`, `infer-http`) | RP-4 |
| 11.12.2026 | `HEAD` | Schritt 5: Features `docid-128` und `auto-extraction-opt-out` entfernt (types, text, store, graph, Engine-/Testkit-Tests); toter Test `docid_128_tombstone_resolution` gelöscht; Plattenformate unverändert (graph-Codec schreibt weiter 16 Byte) | D-126, I-TYP-3 |
| 11.12.2026 | `HEAD` | Schritt 6: `ConfigFingerprint` und `sha2` entfernt (letzter Nutzer: ein nicht eingebundener Engine-Test, Befund `EN-ORPHAN-1`) | D-135, D-140 |
| 11.12.2026 | `HEAD` | Schritt 7: `codec.rs` (`ByteReader`, `ByteWriter`, `seal_crc`, `open_crc`, `CodecFault` + Abweichung `InvalidUtf8`), `crc32fast`, `tests/codec_suite.rs`, Fuzz `fuzz_byte_reader` (601 s ohne Panic), Bench `codec_write_seal` 181 ns / `codec_open_read` 103 ns | RP-7, I-TYP-6 |

| 11.12.2026 | `HEAD` | Schritt 8: 14 `pub fn` ohne Aufrufer entfernt (`is_enabled`, `strategy_for_signal`, `synthesized_from`, `explain_human_readable_with_params`, `try_reserve`, `refund`, `for_model`, `compute_u8`, `text_only`, `bytes_len`, `try_from_internal_offset`, drei Fehler-Konstruktoren; Varianten unverändert) samt Selbsttests; Zähltest ≤ 150; `ids`-Zusammenlegung ohne Beleg unterlassen; `HybridQueryBuilder`-Setter bleiben als Abfragevertrag für `V3E` | RP-4 |
| 11.12.2026 | `HEAD` | Schritt 9: `provenance_roundtrip`, `provenance_empty_and_minimal`, `error_dto_json_golden` mit festen Draht-Strings (heutiger Draht als Referenz) | V1 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
