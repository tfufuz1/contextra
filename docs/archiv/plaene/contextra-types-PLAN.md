<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-types`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-types` (`crates/contextra-types`) |
| Ring/Klasse | 0 / B (Fundament mit Typvertrag) |
| Disposition | umbauen (`D-126`) |
| Stand | 13.12.2026, `HEAD 84b1f1294` (Revision 3, ersetzt Revision 2 vom 11.12.2026) |
| Reifegrad | beta. Build und Tests grün, aber Defekte `TY-01`…`TY-11` offen (§3.3) |
| Entscheidungen | D-110, D-126, D-77, D-86, D-87, D-92, D-93, D-94, D-111, D-155; neu: `T-01`…`T-14` (§9) |
| SPEC | §3.1, §4 R-1, R-3, R-6, R-9, R-12, §5.1 |
| Prüfmethode | Rust 1.89.0 (conda-forge), `--locked`; Markierung **[B]** ausgeführt, **[C]** am Code gelesen |

`T-xx` sind Entscheidungen dieses Plans, `TY-xx` Befunde. Beides sind lokale Kennungen. Was einen Eintrag im Register oder in der SPEC braucht, steht als Rückfrage in §13.1.

## 2. Zweck und Abgrenzung

Gemeinsame Grundtypen aller Crates: Kennungen, `ContextraError` mit `ErrorClass`, Löschketten-Typen (`erasure.rs`), `FilterExpr`, Such- und Budgetstrukturen, `ProvenanceRecord`, Binär-Codec.

**Nicht Aufgabe:** I/O, `tokio`, `unsafe`, Uhr und Zufall, Plattenformate (nur der Codec-Baukasten), Berechnung von Modell-Fingerabdrücken.

**Leitsatz für diese Revision:** Ein Typ, der eine Regel zusagt, setzt sie auf **jedem** Konstruktionsweg durch, also auch beim Deserialisieren.

## 3. Ist-Stand

### 3.1 Messwerte [B]

| Prüfung | Ergebnis |
| --- | --- |
| `cargo fmt -p contextra-types -- --check` | grün |
| `cargo clippy -p contextra-types --all-targets -- -D warnings` | grün |
| Zero-Panic-Clippy (`--lib`, `-F unwrap_used …`) | grün (deckt Überlauf-Panics nicht ab, siehe `TY-06`) |
| `cargo test -p contextra-types` | 210 grün (118 Unit, 90 `integration`, 2 `error_class_suite`), 0 Doctests |
| `cargo test -p contextra-arch-tests` | **rot:** `r3_osrng_nur_in_allowlist` (`contextra-crypto`, nicht dieses Crate) |
| Zeilenabdeckung (`cargo llvm-cov`) | 84,16 % gesamt; Funktionen 78,04 % |
| Umfang | 8 942 Zeilen in `src/` (mit Inline-Tests), 147 `pub fn` (Limit 150) |

Schwächste Dateien nach Zeilen: `ids.rs` 22 %, `durability.rs` 60 %, `misc.rs` 72 %, `domain/ids.rs` 80 %, `error_dto.rs` 83 %, `budget.rs` 85 %, `provenance.rs` 85 %.

**Nicht ausgeführt:** Fuzz (braucht Nightly), Bench, `cargo deny`, Loom, Mutation, Windows/macOS, Branch-Abdeckung.

### 3.2 Nutzung durch andere Crates [C]

Textsuche über `crates/`, `tests/`, `benchmarks/` (Namenstreffer, keine Aufrufgraph-Analyse).

| Befund | Typen |
| --- | --- |
| Breit genutzt | `TenantId`, `DocId`, `TxId`, `CommitSeq`, `ChunkSlot`, Lösch-Typen, `DistanceMetric`, `Embedding`, `Edge`, `Entity` |
| Ohne Produktionsnutzer außerhalb des Crates | `HybridQuery`, `HybridQueryBuilder`, `FilterExpr`, `FusionWeights`, `ImportanceScore`, `MemoryImportance`, `DecayFunction`, `ContextraErrorDto`, `ByteWriter`, `seal_crc`, `open_crc` |
| Ohne jeden Nutzer außerhalb des Crates | `StepId`, `CacheDirective`, `ManifestSchemaVersion`, `DocRef` |

Folge: `HybridQuery::validate()` (Schritt 3 aus Revision 2) schützt heute **keinen** Produktpfad. Die Engine nutzt nur `MAX_SEARCH_K`. Die Angabe „Engine nutzt `validate()`“ aus Revision 2 ist falsch.

### 3.3 Befunde

Belege `TY-01` bis `TY-07` sind ausgeführte Proben [B]; die Proben wurden danach entfernt, das Repository blieb unverändert.

| ID | Schwere | Befund | Beleg |
| --- | --- | --- | --- |
| `TY-01` | **P0** | `ErasureState::Failed` liefert `gate_active() == false`. `store` lädt Gates beim Öffnen nur für `gate_active()`-Jobs (`store/src/erasure/mod.rs:465`). Ein nach `Purging` fehlgeschlagener Job **verliert nach Neustart seine Sperre**. | §3.4 |
| `TY-02` | P0 | Die Übergangsmatrix erlaubt `Requested/Planned → Failed → Purging` und umgeht damit `Gated`. | [C] `can_transition_to` |
| `TY-03` | P1 | `Deserialize` umgeht alle Konstruktorprüfungen: `CollectionName("a/../b ")`, leerer `DocKey`, `Guarantee{gated:false,purged:true}`, `Cursor` mit 1000 Byte, `FusionWeights{vector:-5,…}`, `ImportanceScore(42.0)` werden angenommen. | [B] |
| `TY-04` | P1 | `From<ErasureError>` verliert die Fehlerklasse: `NotFound`, `TenantViolation`, `Busy`, `IdempotencyConflict` werden alle `Internal`. Verstößt gegen den Zweck von `D-110` (CLI-Exit-Code, „nächster Schritt“). | [B] |
| `TY-05` | P1 | `CollectionName::try_new("_x")` gelingt. `D-87` verlangt „kein führendes `_` für Nutzernamen“; `mcp/src/store_access.rs:30` nutzt genau diesen Konstruktor. | [B] + [C] |
| `TY-06` | P1 | `TokenBudget::with_reserved(usize::MAX, 1)` panict (`+` unter `overflow-checks`). Verstoß gegen R-1. | [B] |
| `TY-07` | P2 | `FilterExpr`: `2^53+1 > 2^53` ergibt `false` (f64-Vergleich). `Eq(1)` trifft `1.0` nicht, `Gte(1)` trifft es. | [B] |
| `TY-08` | P2 | `Entity.attributes` ist `AHashMap`; zwei gleiche Entitäten serialisieren zu verschiedenem JSON. Verstoß gegen R-3. | [B] |
| `TY-09` | P2 | `HybridQuery::build()` akzeptiert Filtertiefe 41 (Grenze 16) und `NaN` im Anfragevektor. | [B] |
| `TY-10` | P2 | `CommitSeq` leitet `Deserialize` ab, die Doku sagt „ausschließlich über `from_wire`“. Das `D-94`-Gate sieht den abgeleiteten Weg nicht. `engine` (`EraseStage`) braucht die Ableitung. | [B] + [C] |
| `TY-11` | P3 | `EntityId::from("7")` ergibt `7`, `EntityId::from_key("7")` einen Hash. | [B] |
| `TY-12` | P3 | Kommentare und Begleitdoku sind veraltet oder falsch (§11.3). | [C] |

### 3.4 Nachweis `TY-01` [B]

Temporärer Test in `store/tests/core/erasure_kernel_e2e.rs`: Daten schreiben → `accept` → `publish_gate` → Purge → optional `fail` → Store neu öffnen → in den gelöschten Mandanten schreiben.

| Fall | Sperre nach Neustart | `commit` in gelöschten Scope | `get` danach |
| --- | --- | --- | --- |
| Gegenprobe ohne `fail` | `blocked = true` | abgelehnt | `None` |
| mit `fail` aus `Purging` | `blocked = false` | **erfolgreich** | **Daten lesbar** |

**Einordnung:** `ErasureKernel::fail` hat heute keinen Produktionsaufrufer (nur `testkit`). Der Defekt ist also latent und wird wirksam, sobald ein Lösch-Worker Fehler meldet. Nicht gezeigt wurde, dass noch nicht bereinigte Altdaten wieder lesbar werden; in der Probe hatte der Store-Purge bereits alles entfernt. Für Vektor- und Textschicht ist das zu erwarten, aber ungeprüft.

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A2 CollectionName (6) | ✔ | ✗ | ✗ | – |
| A2 CommitSeq, TenantId (13, 14) | – (wartet auf Entscheidung) | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Stand | Ziel |
| --- | --- | --- |
| intern | keine | keine (I-TYP-4) |
| extern | `thiserror`, `serde`, `serde_json`, `ahash`, `blake3`, `crc32fast` | unverändert, keine neue Abhängigkeit |
| dev | `proptest`, `criterion` | unverändert |

## 5. Zielarchitektur

Die Modulstruktur bleibt. Keine Zusammenlegung von `ids.rs` und `types/domain/ids.rs` (reine Umstellung ohne Nutzen für das Verhalten).

```
lib.rs              nur Module und Re-Exports
error.rs            ContextraError, ErrorClass           (Varianten unverändert)
error_dto.rs        Draht-Darstellung
erasure.rs          Löschkette: fail-closed Gate, geprüfte Deserialisierung, Fehlerklassen
ids.rs              Store-/Lösch-Kennungen, CollectionName (try_new, try_new_user)
types/domain/…      DocId, TenantId, TxId, EntityId, Entity (BTreeMap)
types/filter.rs     exakter Zahlvergleich
types/saos.rs       HybridQuery::validate() vollständig
codec.rs            unverändert
```

**Vertikale Verschmelzung:** Jeder Schritt in §10 ändert Typ **und** Verbraucher im selben PR und wird durch einen Test auf der Verbraucherseite belegt. Ein neuer Typ oder eine neue Prüfung ohne Aufrufer gilt als nicht erledigt.

## 6. Datenformate und Persistenz

Keine eigenen Plattenformate. **Keine** Entscheidung dieses Plans ändert geschriebene Bytes; `store_format` bleibt unverändert.

- Geprüfte Deserialisierung (`T-03`) verengt nur, was **gelesen** wird. Vor der Umsetzung entsteht je Typ ein Golden aus dem heutigen Code, das danach bytegleich bleibt.
- Vor `T-03` ist je Typ zu klären, ob er persistiert wird (Journal, Katalog, Manifest). Kann ein Altbestand einen jetzt abgelehnten Wert enthalten, wird der Schritt angehalten (Rückfrage).
- `CommitSeq`, `ChunkSlot`, `GenerationId`: Breite und Kodierung unverändert.
- `EraseTarget::canonical_bytes` bleibt unverändert (fließt in `target_hash`). Golden je Variante ergänzen.

## 7. Fehlerverhalten

| Fall | Verhalten (Ziel) |
| --- | --- |
| Neue Fehlervariante | nur am Ende; `class()` ohne Wildcard. Dieser Plan braucht **keine** neue Variante. |
| Ungültige Daten beim Deserialisieren | `serde`-Fehler, nie Panic, nie stilles Kappen |
| Löschjob `Failed` | Gate bleibt aktiv (fail-closed) |
| `HybridQuery` außerhalb der Grenzen | `InvalidInput` |
| Überlauf in Budgetrechnung | sättigend |

Zuordnung `From<ErasureError>` (`T-04`):

| `ErasureError` | Ziel | Klasse |
| --- | --- | --- |
| `NotFound` | `NotFound` | NotFound |
| `TenantViolation` | `PolicyViolation` | Input |
| `IdempotencyConflict` | `Conflict` | Conflict |
| `Busy` | `Overloaded { retry_after_ms: 1000 }` (Startwert, ungemessen) | Overloaded |
| `JournalPoisoned` | `Poisoned { cause: WriteFailed }` | Integrity |
| `InvalidTarget`, `InvalidCursor` | `InvalidInput` (wie heute) | Input |
| `Io`, `InsufficientSpace` | `Storage`, mit Ursachentext (laut Typvertrag ohne Pfad und Schlüssel) | Internal |
| `ScopeAmbiguous`, `InvalidTransition`, `Layer`, `Cancelled` | `Internal` (wie heute) | Internal |

## 8. Invarianten und Garantiegrenzen

1. **I-TYP-1** `size_of::<ContextraError>() <= 24` (`const assert`).
2. **I-TYP-2** `class()` hat keinen Wildcard-Arm.
3. **I-TYP-3** `DocId` ist `u64`.
4. **I-TYP-4** Keine Abhängigkeit auf ein anderes Contextra-Crate.
5. **I-TYP-5** Jede `HybridQuery` aus `build()` erfüllt `1 ≤ k ≤ MAX_SEARCH_K`, Filtergrenzen und endliche Vektorwerte.
6. **I-TYP-6** `ByteReader`/`ByteWriter` ohne `[]` und ohne ungeprüfte Arithmetik.
7. **I-TYP-7** Der Codec ändert keine Plattenbytes.
8. **I-TYP-8 (neu)** Für jeden geprüften Newtype gilt: `deserialize(x).is_ok()` ⇒ `try_new(x).is_ok()`.
9. **I-TYP-9 (neu)** Jeder nicht-terminale Löschzustand ab Gate-Aufbau, einschließlich `Failed`, hält das Gate aktiv.
10. **I-TYP-10 (neu)** Serialisierung öffentlicher Typen ist deterministisch.

**Grenze:** Typen sichern keine Berechtigung. Öffentliche Felder (`TenantId(pub u64)`, `HybridQuery`) bleiben umgehbar; `TenantId(0)` ist deserialisierbar, weil `SYSTEM` ein gültiger Wert ist. Die Mandantenprüfung liegt bei `engine`/`mcp`.

SPEC-HO: I-TYP-8 (Schritte 6, 13; Wächter Property aus Schritt 6), I-TYP-7 (Golden-Roundtrip) und `INV-TENANT-1` (Schritt 14; Wächter `default_principal_is_not_system`).

## 9. Öffentliche API

### Entscheidungen, die die API prägen

| ID | Entscheidung | Verworfen, weil | Behebt |
| --- | --- | --- | --- |
| `T-01` | `ErasureState::Failed { .. }.gate_active()` wird `true`. `reached()` bleibt `NONE` (untere Schranke). | Nur `store` ändern (auf `gated_seq` prüfen): der Typ bliebe fail-open, der nächste Aufrufer macht denselben Fehler. Folge: auch vor dem Gate gescheiterte Jobs sperren, das ist gewollt, die Löschung wurde angefordert. | `TY-01` |
| `T-02` | `TY-02` wird nicht über die Matrix gelöst, sondern durch `T-01`: Das Gate ist in `Failed` aktiv, egal woher der Job kam. `store` muss beim Verlassen von `Failed` ohne `gated_seq` erst das Gate publizieren. | Übergänge streichen: vorhandene Journale wären beim Replay ungültig. | `TY-02` |
| `T-03` | Geprüfte Deserialisierung über `#[serde(try_from = …)]` für `CollectionName`, die fünf Referenz-Newtypes, `Cursor`, `Guarantee`, `FusionWeights`, `ImportanceScore`. Serialisierte Form bleibt gleich. | Prüfung beim Aufrufer: wird vergessen (siehe `TY-05`). | `TY-03` |
| `T-04` | Fehlerzuordnung nach Tabelle §7. Keine neue Variante. | `ErasureError` in `ContextraError` einbetten: sprengt 24 B nicht zwingend, ändert aber die Variantenliste ohne Bedarf. | `TY-04` |
| `T-05` | `CollectionName::try_new_user` (lehnt führendes `_` ab) neben `try_new`; `mcp` und Fassade nutzen die Nutzervariante. | `try_new` verschärfen: interne Namen und Katalog-Dekodierung nutzen ihn. | `TY-05` |
| `T-06` | `with_reserved` rechnet sättigend. | `Result`: bricht die Builder-Signatur ohne Nutzen. | `TY-06` |
| `T-07` | Ganzzahlen werden in `FilterExpr` exakt verglichen (`i128`), gemischt mit Float über einen verlustfreien Vergleich. `Eq`, `Ne`, `In`, `NotIn` nutzen dieselbe Zahlsemantik (`1 == 1.0`). | Status quo dokumentieren: `Eq` und `Gte` widersprechen sich. | `TY-07` |
| `T-08` | `Entity.attributes` wird `BTreeMap`. | Sortieren beim Serialisieren: zweite Stelle, die man pflegen muss. | `TY-08` |
| `T-09` | `validate()` prüft zusätzlich `FilterExpr::validate_bounds` und endliche Vektorwerte. | Nur in der Engine prüfen: die Grenze gehört an den Typ (`RP-5`). | `TY-09` |
| `T-10` | `CommitSeq` behält `Deserialize`; die Doku wird korrigiert. Das Arch-Gate prüft zusätzlich die Liste der Strukturen, die `CommitSeq` deserialisieren. | Ableitung entfernen: `EraseStage` bräuchte eigenes Dekodieren ohne Sicherheitsgewinn. | `TY-10` |
| `T-11` | `EntityId`-Verhalten bleibt (persistierte Graph-Kennungen). Unterschied dokumentieren und per Test festschreiben. | Vereinheitlichen: ändert vorhandene Kennungen. | `TY-11` |
| `T-12` | Löschen: `StepId`, `CacheDirective`, `ManifestSchemaVersion` samt Selbsttests. `HnswDeletionError` bleibt (Variante `GraphRepairFailed`), `DocIdWidth` bleibt (`vector`), `DocRef` bleibt bis Rückfrage `RF-T3`. | Behalten: toter Code vergrößert Testfläche und `pub fn`-Zahl. | Hygiene |
| `T-13` | `HybridQuery`, `FilterExpr`, Importance-Typen **bleiben vorerst**. Entscheidung Nutzen oder Löschen fällt mit dem Engine-Paket `V3E` (`RF-T1`). | Jetzt löschen: greift in den Abfragevertrag der Engine ein. Jetzt ausbauen: Code ohne Aufrufer. | §3.2 |
| `T-14` | `ModelFingerprint` behält seine drei Felder. Doku sagt „32-Byte-Digest, Verfahren legt der Erzeuger fest“ statt „SHA-256“. | Umbau auf die in Revision 2 skizzierten Felder: nirgends verlangt, nur `ports` nutzt den Typ optional. | `TY-12` |

**API-Änderungen:** neu `CollectionName::try_new_user`; entfernt `StepId`, `CacheDirective`, `ManifestSchemaVersion`. Erwartet ≤ 147 `pub fn`, Gate `pub_fn_count_within_budget` bleibt bei 150.

## 10. Umsetzungsschritte

Ein Schritt = ein Commit bzw. PR direkt auf `main`. Test zuerst, rot aus dem genannten Grund. Größe: S ≤ 200, M ≤ 600 Zeilen. Reihenfolge ist verbindlich.

| Nr. | Schritt | Test zuerst (rot, weil …) | Mitgeänderte Crates | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 1 | `T-01` Gate fail-closed | `types`: `gate_active_covers_failed`. `store`: `failed_job_keeps_gate_after_reopen` (Ablauf §3.4) | `store` (Test) | beide grün, Gegenprobe enthalten | S |
| 2 | `T-02` Verlassen von `Failed` ohne Gate | `store`: `failed_before_gate_publishes_gate_before_purge` | `store` | Purge ohne `gated_seq` unmöglich; `loom_gate` grün | S |
| 3 | `T-06` Sättigung | `token_budget_reserved_saturates` (Panic) | – | grün | S |
| 4 | `T-04` Fehlerklassen | `erasure_error_keeps_class`, je Variante | `store`/`engine`, falls Texte verglichen werden (Suche am HEAD: keine) | grün; CLI-Exit-Code-Test für „unbekannte Lösch-ID“ = 3 | S |
| 5 | Golden für §6 | Golden JSON für alle Typen aus Schritt 6 und `canonical_bytes` | – | gegen **heutigen** Code grün | S |
| 6 | `T-03` geprüfte Deserialisierung — SPEC-HO A2: `CollectionName` über `#[serde(try_from = "String", into = "String")]`; Golden-Roundtrip unverändert. | `deserialize_rejects_invalid_*`, Property I-TYP-8 ; `collection_name_rejects_path_chars_on_deserialize` (`"../x y:\0"`; rot: wird angenommen) | `store` (Journal-/Katalog-Leser prüfen) | neu grün, Golden aus 5 unverändert | M |
| 7 | `T-05` Nutzernamen | `user_name_rejects_underscore`; `mcp`: Tool-Aufruf mit `_x` → `InvalidInput` | `mcp`, `contextra` | grün | S |
| 8 | `T-07`, `T-09` Filter und Anfrage | Proptest Vergleich gegen `i128`-Orakel; `build_rejects_deep_filter`, `build_rejects_nan_vector` | – | grün | M |
| 9 | `T-08` Determinismus | `entity_json_is_stable` | `graph`, `ingest`, `testkit` (Typwechsel) | Workspace baut, grün | S |
| 10 | `T-12` toter Code | Compiler (`cargo check --workspace --all-targets`) | – | Zählgate grün | S |
| 11 | `T-10`, `T-11`, `T-14`, Kommentare (§11.3) | `entity_id_from_and_from_key_differ` (pinnt Verhalten) | `tests/arch` (Liste `CommitSeq`) | §11.3 erfüllt, Rot-Probe Arch-Gate | M |
| 12 | Testabdeckung schließen (§11.2) | je Lücke ein Test | – | Gates §12 erfüllt | M |
| 13 | SPEC-HO A2: **wartet auf Entscheidung**: `CommitSeq` ohne `derive(Deserialize)` (von Hand über `from_wire`) oder Doku anpassen. `engine` (`EraseStage`) braucht die Ableitung (`TY-10`) | `commit_seq_deserialize_matches_contract`; Golden-Roundtrip | `engine` | `cargo test -p contextra-types -p contextra-engine --locked` | S |
| 14 | SPEC-HO A2: **wartet auf Entscheidung**: `impl Default for TenantId` entfernen (Alternative: `INV-TENANT-1` und Doku anpassen). Heute liefert `Default` `SYSTEM`, `Principal::default()` ist damit System. Kein `try_from` für `TenantId` (persistiert) | `default_principal_is_not_system` (rot) | `engine`, `mcp`, `contextra` | `cargo check --workspace --all-targets --locked` | M |

**Fertig je Schritt:** `fmt`, beide `clippy`-Läufe, `cargo test --workspace --locked`, danach §3 und §15 aktualisieren.

## 11. Teststrategie

### 11.1 Ebenen

| Ebene | Inhalt | Ort |
| --- | --- | --- |
| Unit | Grenzen je Konstruktor (0, Max, Max+1) | `src/…` bzw. `tests/` |
| Property | `class()` total; I-TYP-8; `HybridQuery::build` mit beliebigem `k`; `FilterExpr` gegen Orakel; `ByteReader` gegen beliebige Bytes; `ErasureState` gegen Übergangsmatrix (alle Paare) | `tests/` |
| Golden | JSON und `canonical_bytes`, ID-Wire-Werte, `ErrorDto` | `tests/golden_bytes_suite.rs`, `wire_contract_suite.rs` |
| Fuzz | `fuzz_byte_reader` (vorhanden); neu `fuzz_checked_deser` (beliebiges JSON in die Typen aus `T-03`, I-TYP-8) | `fuzz/` |
| Verbraucher | Gate nach Neustart (`store`), Nutzername (`mcp`), Exit-Code (`cli`) | jeweiliges Crate |

### 11.2 Lücken aus der Abdeckungsmessung

| Datei | Zu testen |
| --- | --- |
| `ids.rs` | Referenz-Newtypes (leer, 256, 257, Debug ohne Inhalt), 16-Byte-IDs (`Debug`, `Display`, `u128`-Roundtrip), `ChunkSlot`/`GenerationId`/`CatalogColId::next` am Max, `ChunkSlot`-Big-Endian-Ordnung |
| `durability.rs` | `Display` und Serde je Variante |
| `misc.rs` | `Entity`/`Edge::try_new`-Ablehnungen, `MemoryType`-Zweige, `WorkflowState`-Hex (Länge, ungültige Zeichen, Nicht-ASCII) |
| `domain/ids.rs` | `TryFrom`, `Display`, `is_system`, `from_key("")` |
| `error_dto.rs` | DTO für **jede** Variante (heute fehlen u. a. `Closed`, `ModelMismatch`, `Overloaded`, `SegmentCorrupt`); Test erzeugt die Liste so, dass eine neue Variante ihn bricht |
| `budget.rs` | Fehlerweg `reserve(0)` bei leerem Budget, Serde-Roundtrip `TokenBudget` |
| `erasure.rs` | vollständige Matrix, `Guarantee::new` alle 8 Kombinationen, `canonical_bytes` injektiv |

Zusätzlich: Das README-Beispiel als Doctest ausführen (heute 0 Doctests; es nutzt nicht vorhandene Funktionen wie `DocId::from_u64`).

### 11.3 Kommentar- und Doku-Hygiene

Regeln:
1. Deutsch. Ein Kommentar erklärt **Warum** oder eine Zusage, nicht was die Zeile tut.
2. Keine Sitzungs- oder Zeitstempel. Die 10 `FILE-CONTEXT`-Blöcke entfallen.
3. Die 122 `ANCHOR[…]`-Zeilen entfallen, inklusive Doppelungen (`tools/` und `.claude/` lesen sie nicht, am HEAD geprüft).
4. Je Datei ein Modulkommentar (`budget.rs`, `importance.rs`, `witness.rs`, `domain/mod.rs`, `model_fingerprint.rs` haben heute zwei).
5. Verweise nur auf Vorhandenes (`SPEC`, `D-xx`). Entfallen: `rules/tag_taxonomy.md`, `DECISIONS.md`, `contextra_rank`, `contextra-candle`, „SESSION“.
6. `#[allow(deprecated)]` nur an Stellen mit `#[deprecated]`-Nutzung, als `#[expect(…, reason)]`.

Sachlich falsche Aussagen, die zu korrigieren sind:

| Stelle | Falsch | Richtig |
| --- | --- | --- |
| `budget.rs` Modulkopf | Fehler bei > 95 % | Fehler erst über dem Limit; 95 % steuert nur `has_memory_capacity` |
| `lib.rs` | Doku „Audit-Trails …“ hängt am Modul `erasure` | zu `witness` verschieben |
| `lib.rs` Abhängigkeitsliste | ohne `crc32fast`, veraltete Nutzerliste | Liste streichen (steht in `capabilities.toml`) |
| `model_fingerprint.rs` | SHA-256 | `T-14` |
| `saos.rs` | „reiner Verweis“ auf `contextra_rank::…::Signal` | streichen |
| `saos.rs` `DEFAULT_RRF_WEIGHTS` | Doku von `RRF_K` und Gewichten steht vertauscht übereinander | trennen |
| `README.md` | `bincode`, `sha2`, `bytes`, Features `docid-128`/`auto-extraction-opt-out`, „`erasure.rs` wurde entfernt“ | Ist-Stand |
| `API.md` | dieselben Features und Varianten | neu erzeugen |

## 12. Gates und Messungen

| Gate | Schwelle | Heute |
| --- | --- | --- |
| `const assert` Fehlergröße | ≤ 24 B | grün |
| `pub_fn_count_within_budget` | ≤ 150 | 147 |
| `cargo tree -e normal` | ohne `bincode`, `sha2`, `bytes` | grün laut Revision 2, nicht erneut geprüft |
| Zero-Panic-Clippy | grün | grün |
| `-W clippy::arithmetic_side_effects` auf `--lib` | jede Meldung bewertet (einmalig, kein Dauer-Gate) | offen |
| Zeilenabdeckung `cargo llvm-cov -p contextra-types` | ≥ 92 % gesamt, keine Datei < 85 % (Ziel dieses Plans, kein CI-Gate ohne Rückfrage) | 84,16 % / 22 % |
| Mutationstest `erasure.rs`, `filter.rs` | keine überlebenden Mutanten in `gate_active`, `can_transition_to`, `compare` | nicht gemessen |
| Fuzz | je Target ≥ 10 Min. ohne Panic | `byte_reader` laut Revision 2; hier nicht wiederholt |

Jedes neue Gate wird einmal absichtlich rot gefahren (R-12).

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `T-01` sperrt einen Scope dauerhaft, wenn ein Job in `Failed` hängt | Daten bleiben unlesbar | Gewollt (fail-closed). `status` zeigt den Job; Wiederholung führt nach `Purging` |
| `T-03` lehnt Altbestand ab | Store öffnet nicht | Golden und Persistenzprüfung vor Umsetzung; sonst Schritt anhalten |
| `T-07` ändert Treffermengen | anderes Suchergebnis | heute kein Produktionsaufrufer |
| `T-08` bricht Verbraucher, die `AHashMap` benennen | Build rot | im selben PR anpassen |
| Fehlerklassen (`T-04`) ändern CLI-Exit-Codes | Skripte reagieren anders | vor Release 1.0 zulässig; im PR benennen |

### 13.1 Rückfragen (brauchen eine Entscheidung des Auftraggebers)

| ID | Frage | Empfehlung | Blockiert |
| --- | --- | --- | --- |
| `RF-T1` | `HybridQuery`/`FilterExpr`/Importance: nutzt die Engine sie in `V3E`, oder werden sie gelöscht? | löschen, wenn `V3E` eigene Typen behält; zwei Abfragemodelle widersprechen der Verschmelzung | nichts |
| `RF-T2` | SPEC §5.1 nennt `DocKey` „≤ 256 Byte UTF-8“, der Typ nimmt beliebige Bytes; `EraseTarget` erlaubt Schlüssel bis 4096 Byte und Collections bis 255. Welche Grenze gilt? | SPEC-Werte im Typ, nach Prüfung der Aufrufer | nichts |
| `RF-T3` | `DocRef` (Subjekt als Teil der Identität, `D-70`) hat keinen Nutzer: behalten? | behalten bis zur Betroffenen-Löschung | nichts |
| `RF-T4` | Sollen `T-01` und `T-02` als Registereintrag festgehalten werden (Löschgarantie)? | ja | nichts |
| `RF-T5` | Abdeckungsschwelle als CI-Gate? | erst nach Schritt 12 | nichts |

## 14. Offene Abhängigkeiten zu anderen Crates

### 14.1 Andere Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | Schritte 1, 2, 6. `store` ist laut Rev. 14 eingefroren (nur Fehlerbehebung); `TY-01` ist eine Fehlerbehebung. Codec-Umstellung der Leser bleibt dort | `crates/contextra-store/PLAN.md` §14 |
| `contextra-mcp` | Schritt 7; `ErrorClass`, `MAX_SEARCH_K` | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-graph` | Schritt 9; Codec-Umstellung | `crates/contextra-graph/PLAN.md` §14 |
| `contextra-ingest` | Schritt 9; `ContextraError`, Kennungen | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-engine` | `RF-T1`; `EraseStage` (`T-10`) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-ports` | Re-Exports; `ModelFingerprint` (`T-14`) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-infer-http` | Berechnet Fingerabdrücke; `ModelFingerprint` (`T-14`) | `crates/contextra-infer-http/PLAN.md` §14 |
| `contextra-text` | nutzt `DocId`, `ChunkSlot`, `MAX_SEARCH_K`; kein Schritt dieses Plans | `crates/contextra-text/PLAN.md` §14 |
| `contextra-arch-tests` | Schritt 11. Unabhängig davon ist `r3_osrng_nur_in_allowlist` rot (`contextra-crypto`) | `tests/arch/PLAN.md` §14 |
| `contextra-ports` | SPEC-HO A2: `KeyScope` (`ports` 16) unabhängig von Schritt 6 | `crates/contextra-ports/PLAN.md` §14 |

`contextra` (Fassade) und `contextra-testkit` sind von Schritt 7 bzw. 9 berührt.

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
| 13.12.2026 | `84b1f1294` | Revision 3: Analyse mit Build, Tests, Abdeckung und Proben; Befunde `TY-01`…`TY-12`, Entscheidungen `T-01`…`T-14`, neue Schritte 1–12. Nur Planänderung, kein Code. | `T-01`…`T-14` |
| 14.12.2026 | `707c2a3ab` | Einarbeitung SPEC-HO (nur Plan, kein Code): Schritt 6 erweitert, neue Schritte 13, 14, §3, §8, §14. | – |
