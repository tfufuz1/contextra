<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-infer-http`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-infer-http` (`crates/contextra-infer-http`) |
| Ring/Klasse | 2 / A |
| Disposition | umbauen (`D-138`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Embedding funktionsfähig; LLM-Module ohne Platz |
| Entscheidungen | D-138, D-48, D-125, D-124 |
| Befunde | `W-50`, `AU-S03`, `AU-S04` |
| SPEC | §7.1, §8.2 Nr. 5 |

## 2. Zweck und Abgrenzung

HTTP-Anbindung an Embedding-Dienste (Ollama, OpenAI-kompatibel) und optional an einen Cross-Encoder; Provider-Fabrik, Fingerprint, degradierter Modus, Egress-Regel.

**Nicht Aufgabe dieses Crates:**

- LLM-Textgenerierung, Query-Rewriting, Wichtigkeitsbewertung, Kontextpräfixe
- In-Process-Inferenz (ONNX entfernt, `E-52`)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **25** Rust-Dateien, **7299** Zeilen gesamt, davon **6795** unter `src/`, **82** `pub fn`. 5 Testdateien, 1 Bench.

**Module:** `client/` (4 011 Zeilen, `client/policy.rs` Egress-Liste), `query_rewriter.rs`, `importance.rs`, `context_prefixer.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Ollama/OpenAI-Embedding | ✔ | ✔ | ◐ | ✗ | `client/` |
| Provider-Fabrik | ✔ | ✔ | ✔ | – | `src/factory.rs` (`build`, `ProviderConfig::from_env`); `cli` nutzt sie noch nicht (Fassade gebrochen, Anfrage P3→P1 in `docs/fehlerinventar.md` §5) |
| Fingerprint BLAKE3 | ✔ | ✔ | ✔ | – | `ProviderFingerprint` mit Längenpräfixen; Typ in `types/model_fingerprint.rs` |
| Loopback-Regel | ✔ | ✔ | ✔ | – | `client/policy.rs`; Fabrik-Default, Test `remote_endpoint_requires_opt_in` |
| Rerank hinter Feature | ✔ | ✗ | ✗ | ✗ | `E-R1` |
| ohne LLM-Module | ✔ | ✔ | – | – | `query_rewriter`, `importance`, `context_prefixer` entfernt; `client::generate_text*` bleibt bis zum Arch-Gate offen; `W-50` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `ports`, `types` (opt.) | `ports`, `types` | Fabrik braucht beide |
| Nutzer | `cli` | `contextra` | `D-141` |

**Externe Abhängigkeiten:** `reqwest` (Feature `http`, `rustls`), `serde_json`, `tokio` (Ring 2).

## 5. Zielarchitektur

```
contextra-infer-http/src/
  client/       HTTP mit Zeitlimits, Wiederholung nur bei 429/503 mit Backoff, Egress-Prüfung (policy.rs)
  ollama.rs, openai.rs   Dialekte (Embedding)
  rerank.rs     Feature `rerank`
  factory.rs    pub fn build(cfg: &ProviderConfig) -> Result<Box<dyn EmbeddingProvider>, ContextraError>
  fingerprint.rs  fingerprint(dialect, model, dim, normalized) -> ModelFingerprint
```
Degradiert: Fabrik liefert einen Provider, dessen Aufrufe `Degraded` melden; die Engine schreibt Chunks als `pending` und sucht BM25-only.

## 6. Datenformate und Persistenz

Keine Plattenformate. Fingerprint wird von der Engine im Katalog gespeichert (Teil von `store_format` 6 über den Katalog).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| Dienst nicht erreichbar | `Degraded`; Ingest läuft weiter mit `pending` | `E2E-2` |
| Entfernter Endpunkt ohne Freigabe | Fehler Klasse `Input` beim Bauen | Schritt 2 |
| Abbruch der Anfrage | keine Seiteneffekte (zustandslos) | Unit-Test |
| Dimension weicht ab | `ModelMismatch` | Unit-Test |

## 8. Invarianten und Garantiegrenzen

1. **I-INF-1** Ohne `allow_remote_endpoint` verbindet sich der Client nur mit Loopback.
2. **I-INF-2** Logs enthalten weder Dokumenttext noch Vektoren (`D-125`).
3. **I-INF-3** Gleicher Provider-Zustand ⇒ gleicher Fingerprint.

**Garantiegrenze:** Ein freigegebener entfernter Dienst erhält Dokumenttexte; `doctor` meldet ihn.

## 9. Öffentliche API

`build`, `ProviderConfig`, `fingerprint`, Dialekt-Typen. Ziel ≤ 30 `pub fn` (HEAD 82).

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F0.2` | `factory.rs` mit `build(&ProviderConfig)`; `cli` nutzt sie nicht mehr direkt (Gegenstück `contextra` Schritt 1) | `factory_builds_ollama_and_openai` (rot: fehlt) | `E2E-2` grün | M | 0 % |
| 2 | `F0.2` | Loopback-Regel als Default | `remote_endpoint_requires_opt_in` (rot) | grün | S | 0 % |
| 3 | `F1.8` | `query_rewriter.rs`, `importance.rs`, `context_prefixer.rs` und ihre Tests entfernen | `tests/arch` Entfernungsliste (rot) | Workspace baut | M | 100 % |
| 4 | `F3.3` | `rerank.rs` hinter Feature `rerank`, `Reranker`-Port | `rerank_disabled_by_default` (rot) | `E-R1` gemessen | M | 0 % |

## 11. Teststrategie

- HTTP-Stub-Tests (lokaler Server wie `FakeOllama` in `tests/e2e`).
- Fehlerpfade 429/503/Zeitlimit.
- `E2E-2`.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| `E2E-2` | Release-Binary | grün | rot bis `F0.2` |
| Rerank-Latenz | `E-R1` R1 | p50 ≤ 100 ms bei 50 Paaren | Ziel |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| OpenAI-Dialekte weichen ab | Fehler bei Fremddiensten | Dialekt-Tests mit aufgezeichneten Antworten |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra` | Provider-Fabrik (infer-http Schritt 1) | `crates/contextra/PLAN.md` §14 |
| `contextra-types` | berechnet den Fingerprint | `crates/contextra-types/PLAN.md` §14 |
| `contextra-e2e` | degradierter Modus (infer-http Schritt 1) | `tests/e2e/PLAN.md` §14 |
| `contextra-ports` | implementiert `EmbeddingProvider`, `Reranker` | `crates/contextra-ports/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-138 |
| 10.12.2026 | `787b54087` | Schritte 1 und 2: `factory.rs` (Fabrik, Fingerprint, Fehlerklassen `is_retryable`), Loopback-Default; Tests `tests/factory.rs` | D-138, D-125 |
| 10.12.2026 | `2d1f30338` | Schritt 3: LLM-Module samt Tests, Bench-Fall und `Local*`-Hilfstypen entfernt; Arch-Entfernungsliste (`tests/arch`) steht aus (fremdes Eigentum) | D-138, W-50 |
