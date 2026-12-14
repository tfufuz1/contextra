<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra` (`crates/contextra`) |
| Ring/Klasse | 4 / C |
| Disposition | umbauen; Composition Root (`D-141`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Fassade vorhanden, Fremdmodule |
| Entscheidungen | D-141, D-17, D-114 |
| Befunde | `W-52`, `W-132` |
| SPEC | §1, §3.1 |

## 2. Zweck und Abgrenzung

Öffentliche Rust-Bibliothek: `ContextraBuilder` baut Store, Engine, Provider (über `contextra-infer-http`) und optional Ingest; `Contextra` bietet höchstens 20 Methoden, Verwaltung über `admin()`.

**Nicht Aufgabe dieses Crates:**

- LLM-Query-Rewriting (`query_rewriter.rs` entfällt)
- Pfad-Raten (macht `cli`, SPEC §9.3)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub (async )?fn '`): **10** Rust-Dateien, **2381** Zeilen gesamt, davon **1575** unter `src/`, **24** `pub fn` (davon 10 auf `Contextra`, 2 freie Funktionen `builder`/`open`). 4 Abnahmetestdateien (`ps_kernfehler`, `ps_speicher`, `ps_ingest`, `ps_loeschen`).

**Module:** `lib.rs`, `builder.rs`, `provider.rs`, `ingest.rs`, `erase.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Builder | ✔ | ✔ | ✔ | – | `builder.rs` über `EngineConfig::at_path`; leere Passphrase vor Provider-Probe |
| Provider-Fabrik aufrufen | ✔ | ✔ | ✔ | – | `provider.rs`, `ContextraBuilder::with_provider`, Feature `http-embeddings` (an); `ProviderStatus` |
| ≤ 20 Methoden auf `Contextra` | ✔ | ✔ | ✔ | – | 10 `pub fn` auf `Contextra`, `Engine` nicht re-exportiert, Gate `tests/arch/tests/fassade.rs` |
| ohne `query_rewriter` | ✔ | ✔ | ✔ | – | `W-132`, entfernt |
| Idempotentes Einlesen (`D-160`) | ✔ | ✔ | ✔ | – | `ingest.rs`, fest über `contextra-ingest` eingebunden |
| Ehrlicher Löschnachweis (`D-158`) | ✔ | ✔ | ✔ | – | `erase.rs`, `DiskCheck`, `ErasureMarks`, `purge_retired_with_marks` |

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A1a DiskCheck (4) | ✔ | ✔ | ✔ | – |
| A3/2, A3/3 (5, 6) | ✔ (`A3/2`: `DocumentWrite.collection` bleibt und wird in `engine` Schritt 25 geprüft) | ✔ (`A3/2`) | ✔ (`A3/2`) | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `engine`, `infer-http` (Feature `http-embeddings`, an), `ingest`, `ports`, `types` | `engine`, `ports`, `types`, `infer-http` (Feature `http-embeddings`, an), `ingest` (`D-160`) | `D-141`, `D-160` |
| Nutzer | `cli`, `mcp` | `cli`, `mcp` | `D-144` |

## 5. Zielarchitektur

```rust
pub struct ContextraBuilder { data_dir: PathBuf, provider: Option<ProviderConfig>, encryption: Option<SecretString>, budget: ResourceBudget, /* … */ }
impl ContextraBuilder { pub fn open(self) -> Result<(Contextra, OpenReport), ContextraError>; }
pub struct Contextra { /* engine, provider */ }
impl Contextra {
    pub fn collection(&self, name: &str) -> Result<Collection, ContextraError>;
    pub fn create_collection(&self, name: &str, opts: CollectionOptions) -> Result<Collection, ContextraError>;
    pub fn ingest(&self, path: &Path, opts: IngestOptions) -> Result<IngestReport, ContextraError>; // Feature ingest
    pub fn admin(&self) -> Admin<'_>;    // doctor, compact, erase_status, backup, restore, wal
    pub fn close(self) -> Result<(), ContextraError>;
}
```
`Collection` trägt `insert/upsert/delete/get/search/recall/explain/erase`.

## 6. Datenformate und Persistenz

Keine eigenen Formate.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| alle Store-/Engine-Fehler | unverändert weitergereicht, Klasse über `class()` | Fassadentests |
| Provider-Konfiguration ungültig | Fehler Klasse `Input` beim `open` | Schritt 1 |

## 8. Invarianten und Garantiegrenzen

1. **I-FAS-1** `cli`, `mcp` kommen ohne Kante zu `engine`, `store`, `infer-http` aus (Arch-Gate).
2. **I-FAS-2** `Contextra` hat ≤ 20 öffentliche Methoden (Arch-Gate).

SPEC-HO: Schritt 4 berührt die Garantiegrenze der Löschung (`D-158`): ein nicht möglicher Plattenscan darf nicht wie ein bestandener aussehen. Wächter `ps_loeschen`.

## 9. Öffentliche API

`ContextraBuilder`, `Contextra`, `Collection`, `Admin`, Optionstypen, Re-Exports aus `types`.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 1.** `PS-F18`, `D-163`: `engine()` auf `pub(crate)` oder entfernen; höchstens 20 `pub fn`. **Erledigt 13.12.2026.**
- **Phase 1.** `PS-F04`, `PS-F06`, `PS-F14`: Fassadentests über die öffentliche API (fehlender Pfad, Reopen nach `close` mit lebendem Handle, NUL und ungültiges UTF-8 abgelehnt). **Erledigt 13.12.2026.**
- **Phase 3.** `D-160`: `ingest_path`, `search_text`, `delete_source`, `purge` anbieten; `ingest` anbinden; Idempotenz über BLAKE3 je Quelle. **Teilweise 13.12.2026:** `ingest_path` und `search_text` fertig; `delete_source` und `purge` kamen mit Phase 4.
- **Phase 4.** `D-158`: `delete_source` wartet auf `Purged` und liefert den Nachweis; `soft` ist Retire. **Erledigt 13.12.2026.**

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 ◐ | `F0.2` | Builder ruft `contextra_infer_http::build` (Gegenstück `infer-http` Schritt 1); `cli` verliert die Kante | Arch-Gate Fassadenkanten (rot: `cli → infer-http`) | `E2E-2` grün | M | 10 % |
| 2 ✔ | `F0.4` | `ingest_path` fest über `contextra-ingest` eingebunden (`D-160`) | `ps_ingest` | `cargo test -p contextra --test ps_ingest --locked` grün | M | 0 % |
| 3 ✔ | `F1.8` | `query_rewriter.rs` entfernt; `Contextra` ≤ 20 `pub fn` (`Engine`-Re-Export entfernt) | Arch-Gate `pub fn` ≤ 20 (`fassade.rs`) | grün | M | 40 % |
| 4 ✔ | SPEC-HO A1a | `enum DiskCheck { NotPossible(NotCheckable), Clean { files, marks: NonZeroUsize }, Residue { occurrences: NonZeroUsize } }`; `EraseReport` und `VerifyReport` um `disk_check` erweitert; kurze Texte als ganze Marke gesucht, leere Marken `TextTooShort`, verschlüsselter Store (`keys.hdr`) `Encrypted`, leeres Ziel `InvalidInput`; `cli`-Ausgabe angepasst | `ps_loeschen`: `short_text_is_not_reported_clean`, `encrypted_store_is_not_checkable`, `verify_erased_rejects_empty_target` | `cargo test -p contextra --locked` & `contextra-cli` grün | M | 0 % |
| 5 ✔ | SPEC-HO A3/2 | Entschieden (Principal Rust Architect): Feld `DocumentWrite.collection` bleibt als expliziter Invarianten-Check (`engine` Schritt 25 `validate_write` prüft `write.collection == handle.name`). | `write_with_foreign_collection_is_invalid_input` | `cargo test -p contextra-engine --locked` grün | S | 0 % |
| 6 | SPEC-HO A3/3 | **wartet auf Entscheidung**: `chunk_index` aus der Position ableiten (Alternative: `Chunks::try_new`, Lücken zulässig). Erst klären, ob Lücken gewollt sind; `lib.rs:200` setzt heute fest 0, `ingest.rs` den Laufindex | `chunk_index_follows_position` | `cargo test -p contextra --locked` | M | – |
| 7 ✔ | B4, H2–H6 | Robustes Ingest und Öffnen: keine `dim 0`-Neuanlage bei `ProviderStatus::Unreachable` (wiederholbarer Fehler); `embed_batch`-Längenprüfung; Einzelfehler beim Embedding überspringt nur die Datei und lässt Retire weiterlaufen; parallele `ingest_path`-Anlage abfedern; leere Passphrase in `build()` vor Provider-Probe prüfen; `erase.rs`-Scan streaming in 1-MiB-Blöcken statt Voll-RAM und `canonicalize` über `blocking` | `unreachable_provider_does_not_create_dim0_collection`, `mismatched_embed_batch_is_skipped`, `embedding_error_does_not_abort_retire`, `parallel_ingest_creates_collection_once`, `empty_passphrase_checked_before_provider_probe`, `scan_needles_finds_needle_across_block_boundary` | `cargo test -p contextra --locked` grün | M | 0 % |

## 11. Teststrategie

- Fassadentests gegen temporäres Verzeichnis.
- Doc-Beispiele kompilieren (`cargo test --doc`).

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Fassadengröße | `tests/arch/tests/fassade.rs` | ≤ 20 `pub fn` auf `Contextra` | ✔ |
| Fassadenkanten (I-FAS-1) | `tests/arch/tests/fassade.rs` | `cli`, `mcp` ohne `engine`, `store`, `infer-http` | ✔ |
| Test-Features nicht im Release-Baum | CI | 0 | ✔ |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| API-Bruch für frühe Nutzer | Anpassung nötig | vor 1.0 zulässig; Änderungen im Changelog |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | baut die Engine im Builder | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-infer-http` | ruft `build(&ProviderConfig)` (contextra Schritt 1) | `crates/contextra-infer-http/PLAN.md` §14 |
| `contextra-ingest` | Feature `ingest` (contextra Schritt 2) | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-cli` | einziger Kompositionsweg für `cli` | `crates/contextra-cli/PLAN.md` §14 |
| `contextra-mcp` | stellt `Collection`-Methoden bereit | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-arch-tests` | contextra Schritt 1, 3 | `tests/arch/PLAN.md` §14 |
| `contextra-engine` | SPEC-HO: Schritt 4 nach `engine` 26; Schritt 5 nach `engine` 25 | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-cli`, `contextra-e2e` | SPEC-HO A1a: Ausgabe (`cli` 10) und Abnahme (`e2e` 4) nach Schritt 4 | jeweilige `PLAN.md` §14 |
| `contextra-mcp` | SPEC-HO: Schritt 5 zusammen mit `mcp` 11 | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-ingest` | SPEC-HO: Schritt 6 zusammen mit `ingest` 15 | `crates/contextra-ingest/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 13.12.2026 | `HEAD` | `PS-F18`: `engine()` entfernt; Abnahmetests `ps_kernfehler` (`PS-F02`, `F04`…`F07`, `F14`) | D-163, D-164 |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-141 |
| 10.12.2026 | – | Fassade auf V3E-Engine-API neu (Kompilierfehler nach Engine-Umbau); `agent_memory`, `boot`, `query_rewriter` und Alt-Integrationstests entfernt; mcp/cli aus `default-members` (`FA-01`) | D-141, W-132 |
| 11.12.2026 | `50a3ef406` | Alle Nutzer (`mcp`, `cli`, Bench) auf der neuen Fassade; `cli` öffnet nur über `contextra::open`. Offen für die Fassade: Lesezugriff auf den gebundenen Fingerprint durchreichen, sobald die Engine ihn hat (`FA-02`); Provider-Fabrik im Builder (Schritt 1) | D-141, FA-01, FA-02 |
| 11.12.2026 | `9bc4ebacf` | Schritt 1 (Code, Tests; `E2E-2` noch nicht gelaufen): Builder ruft `contextra_infer_http::factory::build` (`with_provider`, `ProviderStatus`); Konfigurationsfehler → `InvalidInput`, vorübergehend unerreichbar → degradiert. Fingerprint ist jetzt der `D-138`-Digest statt `anbieter:modell:dim`. `cli` ohne Kanten `infer-http`, `ports`; Gate Fassade (I-FAS-1, I-FAS-2). Totes Feature `embedded` entfernt | D-141, D-138 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 13.12.2026 | `HEAD` | `PS-F01`, `PS-F03`: Abnahmen `ps_speicher` und `f03_deutsche_suche_findet_varianten`; Memtable der Fassade 8 MiB statt 64 MiB | D-156, D-157 |
- 2026-12-13: `D-160` erster Teil: Kante `contextra → contextra-ingest`, `ingest_path` (idempotent je Quelle, fehlende Dateien → Retire, Vektoren nur bei Collection mit Dimension) und `search_text`; Tests `ps_ingest`, `ingest::tests`. PDF und DOCX sind angebunden, aber nicht mit echten Dateien abgenommen. Ein Providerwechsel liest unveränderte Quellen nicht neu ein.
- 2026-12-13: `D-158` `delete_source` (weich oder physisch) und `purge` mit Plattenscan als Nachweis (`EraseReport`); Abnahme `ps_loeschen`.
- 14.12.2026: Einarbeitung SPEC-HO (nur Plan, kein Code): neue Schritte 4–6, §3, §8, §14.
- 14.12.2026: `src/erase.rs` auf opake `ErasureMarks` (`erase_with_marks`, `erasure_marks`, `scan_dir`) aus `contextra-engine` Schritt 26/27 umgestellt (`erasable_texts` entfernt); `BulkOutcome` übernimmt `ContextraError` (`engine` Schritt 28). Entscheidung A3/2: `DocumentWrite.collection` bleibt und wird in `engine` Schritt 25 validiert.
- 14.12.2026: P0–P6 umgesetzt (`contextra` Schritte 2, 3, 4, 7 ✔): `OSRNG_ALLOWLIST` auf `zufall.rs` bereinigt; `DiskCheck` & `NotCheckable` auf `EraseReport`/`VerifyReport` inkl. Verschlüsselungs- und Leerziel-Prüfung sowie `contextra-cli`-Ausgabe; `purge_retired_with_marks` (H1); B4 & H2–H6 (`Overloaded` statt `dim 0` bei unerreichbarem Provider, `embed_batch`-Längenprüfung, Einzelfehler-Skip, paralleles `create_collection`, Passphrase-Prüfung vor Probe, 1-MiB-Streaming-Scan in `erase.rs`); `Engine`-Re-Export entfernt; `API.md`, `README.md`, `PLAN.md` abgeglichen.
