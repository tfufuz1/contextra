<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-types`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-types` (`crates/contextra-types`) |
| Ring/Klasse | 0 / B (Fundament mit Typvertrag) |
| Disposition | umbauen (`D-126`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | stabil im Kern; Altlasten (`bincode`, `sha2`, `docid-128`) |
| Entscheidungen | D-126, D-110, D-111, D-77 |
| Befunde | `W-53`, `W-76`, `AU-S02` |
| SPEC | §3.1, §4 R-6, §5.1 |

## 2. Zweck und Abgrenzung

Gemeinsame Grundtypen aller Crates: Kennungen (`CommitSeq`, `ChunkSlot`, `GenerationId`, `CollectionId`, `CollectionName`, `TenantId`, `DocId`), Fehler (`ContextraError` ≤ 24 B, `ErrorClass`), Modell-Fingerprint-Typ, `ProvenanceRecord` (ab `V1`). Besitzer jeder Kennung, die über Crate-Grenzen geht.

**Nicht Aufgabe dieses Crates:**

- Hashing von Konfigurationen für LLM-Aufrufe (`ConfigFingerprint` entfällt)
- Serialisierung auf die Platte (macht der Besitzer des Formats, meist `store`)
- Berechnung von Fingerprints (macht `infer-http`)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **42** Rust-Dateien, **11255** Zeilen gesamt, davon **8880** unter `src/`, **198** `pub fn`. 13 Testdateien, 1 Bench, kein Fuzz.

**Module:** `error.rs` (`ContextraError` ab Zeile 286, 76 Varianten-Zeilen), `error_dto.rs`, `model_fingerprint.rs`, `types/domain/{ids,misc,…}.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `CommitSeq`, `ChunkSlot`, `GenerationId`, `CollectionName` | ✔ | ✔ | ✔ | – | `types/domain/ids.rs` |
| `ContextraError` ≤ 24 B | ✔ | ✔ | ✔ | – | `const assert` in `error.rs` |
| `ErrorClass` + `class()` | ✔ | ✔ | ✔ | – | `error.rs`, Test `error_class_suite`; Arch-Gate (kein `_ =>`) folgt mit `tests/arch` Schritt 5 |
| ohne `bincode`/`sha2` | ✔ | ✗ | ✗ | – | `error.rs`, `error_dto.rs`, `lib.rs`; `misc.rs:533` (`Sha256` in `ConfigFingerprint::new`) |
| `DocId` fest `u64` | ✔ | ◐ | ✔ | – | Feature `docid-128` in `ids.rs:165`ff. noch vorhanden |
| `ProvenanceRecord` hier | ✔ | ✗ | ✗ | – | liegt in `contextra-rank` |

**Bekannte Defekte und Abweichungen:**

- `ConfigFingerprint` (`types/domain/misc.rs:525`) nutzt SHA-256; einzige Nutzer sind `rank`-Kalibrierung und OpenIE-Test, beide entfallen (`D-135`, `D-140`).
- Feature `docid-128` beruft sich auf „ADR-082“, das kein Registereintrag ist (`W-76`).
- `lib.rs:18` nennt `bincode` und `sha2` als Basis.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | – | Ring 0, Wurzel |
| extern | `serde`, `serde_json`, `bincode`, `ahash`, `blake3`, `sha2`, `bytes`, `thiserror` | ohne `bincode`, `sha2` | R-7, R-8 |

## 5. Zielarchitektur

```
contextra-types/src/
  lib.rs            Re-Exports, keine Logik
  error.rs          ContextraError (Varianten nur am Ende anhängen), ErrorClass, class()
  error_dto.rs      Draht-Darstellung über serde_json (kein bincode)
  ids.rs            CommitSeq, ChunkSlot, GenerationId, CollectionId, TenantId, DocId(u64)
  model_fingerprint.rs  ModelFingerprint { dialect, model, dim, normalized, blake3: [u8; 32] }
  provenance.rs     ProvenanceRecord (aus contextra-rank, V1)
```

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorClass { Input, NotFound, Conflict, Overloaded, Degraded, Expired, Integrity, OutcomeUnknown, Internal }
impl ContextraError {
    /// Vollständiges match ohne `_`; neue Varianten erzwingen eine Einordnung.
    pub fn class(&self) -> ErrorClass { match self { /* … */ } }
    pub fn retryable(&self) -> bool { matches!(self.class(), ErrorClass::Overloaded) }
}
```
Keine Nebenläufigkeit, keine Locks.

## 6. Datenformate und Persistenz

Keine eigenen Plattenformate. Die Bytes von `CommitSeq` (u64 LE/BE je Schlüssel), `ChunkSlot` (u32 BE im Schlüssel) und `GenerationId` (u64 LE) sind Teil von `store_format` 6 (SPEC §5.1, `D-111`); eine Änderung der Breite ist eine Formatänderung.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO, ENOSPC, Abbruch, Poison | nicht anwendbar (kein I/O, keine Locks) | – |
| Neue Fehlervariante | nur am Ende anhängen; `class()` muss sie einordnen (Compilerfehler sonst) | Arch-Gate `D-110` |
| `D-93` | keine `let _ =`-Ausnahmen | `tests/arch` `d93_expect_kategorien_gelten` |

## 8. Invarianten und Garantiegrenzen

1. **I-TYP-1** `size_of::<ContextraError>() <= 24` (`const assert`).
2. **I-TYP-2** `class()` hat keinen Wildcard-Arm.
3. **I-TYP-3** `DocId` ist `u64`; kein Feature ändert die Breite.
4. **I-TYP-4** Keine Abhängigkeit auf ein anderes Contextra-Crate.

## 9. Öffentliche API

Öffentlich: die Kennungstypen, `ContextraError`, `ErrorClass`, `ModelFingerprint`, `ProvenanceRecord`. Ziel: ≤ 150 `pub fn` (HEAD 198). `API.md` ist generiert (Rang 6).

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F1.3` | `ErrorClass` und `class()` in `error.rs`; Zuordnung nach `D-110` (`Conflict(Box<str>)` Zeile 337 → `Conflict`) | `error_class_covers_all_variants` (rot: Funktion fehlt) | Test grün, Arch-Gate kein `_ =>` | S | 0 % |
| 2 | `V1` | `ProvenanceRecord` aus `contextra-rank` übernehmen | `provenance_roundtrip` in `types/tests` (rot: Typ fehlt) | `rank` re-exportiert nur noch | S | 0 % |
| 3 | `F1.5` | `ConfigFingerprint` und `sha2` entfernen (nach `F1.8`/`V1`, wenn Nutzer weg sind) | `cargo tree -p contextra-types -e normal | rg sha2` leer (rot: vorhanden) | keine `sha2`-Kante | S | 90 % |
| 4 | `F1.5` | ✔ `bincode` aus `error.rs`, `error_dto.rs` durch `serde_json` ersetzen | Roundtrip-Test `error_dto` mit `serde_json` (rot: API fehlt) | `cargo deny` ohne `bincode` | S | 50 % |
| 5 | `F1.5` | Feature `docid-128` und `auto-extraction-opt-out` entfernen | Build mit `--all-features` ohne `u128`-Zweig (rot: Feature existiert) | Feature-Liste leer | S | 100 % |

## 11. Teststrategie

- Unit-Tests je Kennung (Ordnung, Grenzen, `from_wire`-Allowlist `D-94`).
- Property-Test: `class()` total (alle Varianten aus einer Liste erzeugt).
- Größen-Test `ContextraError`.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Fehlergröße | `const assert` | ≤ 24 B | ✔ |
| `ErrorClass` total | `tests/arch` | kein `_ =>` | neu |
| Abhängigkeiten | `cargo tree -p contextra-types -e normal` | ohne `bincode`, `sha2` | rot bis `F1.5` |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Fehlerklasse falsch zugeordnet | MCP meldet falschen nächsten Schritt | Tabelle in `D-110` ist Referenz; Test je Variante |
| Entfernen von `docid-128` bricht Tests anderer Crates | Build rot | Feature zuerst in allen Crates entfernen, dann hier |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-mcp` | `ErrorClass` (types Schritt 1) | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-rank` | übernimmt `ProvenanceRecord` (types Schritt 2) | `crates/contextra-rank/PLAN.md` §14 |
| `contextra-infer-http` | Typ `ModelFingerprint` | `crates/contextra-infer-http/PLAN.md` §14 |
| `contextra-arch-tests` | types Schritt 1 | `tests/arch/PLAN.md` §14 |
| `contextra-ingest` | keine Änderung nötig | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-graph` | ✔ `GraphTraversalStrategy::PathRag` entfernt (graph `G2`) | `crates/contextra-graph/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-126 |
| 09.12.2026 | `84f79ae2f` | Schritt 1: `ErrorClass` und `class()` (ohne Wildcard), `retryable()` nur `Overloaded`; Test `error_class_suite` | D-110 |
| 10.12.2026 | `HEAD` | Schritt 4: Variante `ContextraError::Bincode` und Abhängigkeit `bincode` entfernt (auch aus Tests); Golden-Tests der Kennungen auf JSON; Arch-Gate `f15_types_ohne_bincode` (rot vorher). `text` behält eigenes `bincode` bis `text` `F1.5` | D-126 |
