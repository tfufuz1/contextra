<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-infer-http`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-infer-http` (`crates/contextra-infer-http`) |
| Ring/Klasse | 2 / A |
| Disposition | umbauen (`D-138`) |
| Stand | 11.12.2026, `HEAD 25d4e2b` |
| Messbasis | Rust 1.97.0 statt des gepinnten 1.89.0 (Download im Prüfumfeld gesperrt): 93 Tests grün, 1 ignoriert; Zero-Panic-Clippy (lib) grün. Befunde IH-1, IH-3, IH-4, IH-5 mit einem Wegwerf-Programm gegen lokale Stub-Server nachgestellt (nicht eingecheckt). |
| Reifegrad | Embedding funktionsfähig; Egress-Regel über Proxy umgehbar (IH-1); Fabrik ohne Aufrufer |
| Entscheidungen | D-138, D-48, D-125, D-124 |
| Befunde | `W-50`, `AU-S03`, `AU-S04`, IH-1…IH-9 |
| SPEC | §7.1, §8.2 Nr. 5 |

## 2. Zweck und Abgrenzung

HTTP-Anbindung an Embedding-Dienste (Ollama, OpenAI-kompatibel) und hinter dem Feature `rerank` an einen Cross-Encoder; Provider-Fabrik, Fingerprint, Egress-Regel (Egress = ausgehender Netzverkehr).

**Nicht Aufgabe dieses Crates:**

- LLM-Textgenerierung, Query-Rewriting, Wichtigkeitsbewertung, Kontextpräfixe
- In-Process-Inferenz (ONNX entfernt, `E-52`)
- Zustand „pending“ und Nachholen von Embeddings (Engine); die Fabrik meldet nur, ob ein Fehler wiederholbar ist

## 3. Ist-Stand

23 Rust-Dateien, 5 505 Zeilen unter `src/`, 60 `pub fn`. `client/core.rs` (1 338 Zeilen) trägt HTTP, Wiederholung, Embedding und die restliche Textgenerierung.

**Fähigkeiten** (`D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Ollama/OpenAI-Embedding | ✔ | ✔ | ◐ | ✗ | `client/`, `embedding.rs` |
| Provider-Fabrik | ✔ | ✔ | ✔ | – | `factory.rs`; kein Aufrufer außerhalb der Tests (IH-6) |
| Fingerprint BLAKE3 | ✔ | ✔ | ✔ | – | `ProviderFingerprint` mit Längenpräfixen |
| Loopback-Regel | ✔ | ◐ | ◐ | – | prüft nur die URL, nicht den Weg (IH-1) |
| keine System-Proxies | ✔ | ✗ | ✗ | – | `D-138`; IH-1 |
| Rerank hinter Feature | ✔ | ✗ | ✗ | ✗ | `E-R1` |
| ohne LLM-Module | ✔ | ◐ | – | – | drei Module entfernt; Generierung im Client noch da (IH-7) |

**Befunde** (Sev: P1 Sicherheit/Datenverlust, P2 falsches Verhalten, P3 Wartbarkeit):

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| IH-1 | P1 | Beide `reqwest`-Builder setzen kein `no_proxy()`. Mit `HTTP_PROXY` ging eine Anfrage an `http://127.0.0.1` samt Dokumenttext an den Proxy; der Loopback-Dienst erhielt nichts. Verletzt `D-138`, `D-125`, I-INF-1. | `client/core.rs` `with_config`, `try_with_config`; Probe |
| IH-2 | P2 | `with_config` fällt bei einem Baufehler auf `reqwest::Client::default()` zurück (ohne Zeitlimits, mit Redirects und Proxy) und verlässt sich darauf, dass jeder Pfad `client_build_error` prüft. | `client/core.rs` |
| IH-3 | P2 | `max_retries` zählt Versuche, nicht Wiederholungen: Wert 2 ergibt eine Wiederholung; Wert 0 sendet nichts und meldet „retries exhausted“. | `for attempt in 0..max_retries`; Probe |
| IH-4 | P2 | Der HTTP-Status wird zu `Internal(String)`; wiederholt wird per Textsuche nach `503`. 429 wird nicht wiederholt (ein Test schreibt das fest). Die Fabrik stuft `Internal` als nicht wiederholbar ein, ein 503 beim Start also auch. | `client/errors.rs`, `factory.rs`; Probe |
| IH-5 | P2 | `embed_batch` fällt bei **jedem** Batch-Fehler auf Einzelanfragen zurück (Zeitlimit, 503, Egress, offener Schutzschalter): bis zu 512 Anfragen mal Versuche mal Zeitlimit gegen einen kranken Dienst. | `client/core.rs` `embed_batch`; Probe |
| IH-6 | P2 | `contextra-cli` baut den Client selbst (`NoopEgressAuditSink`, eigenes Fingerprint-Format `provider:model:dim`). Ein späterer Wechsel auf die Fabrik ändert gespeicherte Fingerprints und löst `ModelMismatch` aus. Die Freigabe entfernter Endpunkte ist über die CLI nicht erreichbar. | `crates/contextra-cli/src/mcp.rs` |
| IH-7 | P3 | Rest-LLM-Code gegen `D-138`/`W-50`: `generate*`, `chat_with_rag_streaming` (ruft das Payload-Gate nicht auf), RAG-Prompt-Bau, `TextGenerator`, Chat-Wire-Typen. Außerdem `xml_escape.rs` ohne `mod`-Eintrag, `regex` und `futures` ungenutzt (Wurzelplan RP-1, RP-2). | `client/core.rs`, `traits.rs` |
| IH-8 | P3 | Eigene Traits `LocalClock`/`LocalRng` neben den Ports `Clock`/`Rng`; zwei Embedder-Traits (`traits.rs` und Port). | `traits.rs`, `client/` |
| IH-9 | P3 | Fehlerabbildung auf den Port verliert die Klasse (Egress, Zeitlimit → `ComputationFailed`); im Halboffen-Zustand lässt der Schutzschalter beliebig viele Proben zu; neue Gewichte unter gleichem Modellnamen ändern den Fingerprint nicht. | `embedding.rs`, `client/circuit_breaker.rs` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `ports`, `types` (je über Compat-Feature) | `ports`, `types` fest | Fabrik braucht beide immer |
| Nutzer | `contextra` ruft die Fabrik (seit 11.12.2026) | `contextra` ruft die Fabrik | `D-141` |

**Extern:** `reqwest` 0.12 (`rustls`), `serde_json`, `tokio`, `blake3`. Entfallen: `regex`, `futures`.

## 5. Zielarchitektur

```
src/
  factory.rs   einziger Eingang: build(ProviderConfig, EgressAuditSink) -> Box<dyn EmbeddingProvider>
  http.rs      ein Client-Builder, eine send_with_retry-Funktion, Egress-Prüfung
  policy.rs    Loopback-Regel
  ollama.rs, openai.rs   nur Anfrage-/Antwortformat
  rerank.rs    Feature `rerank`
```

Regeln:

1. **Ein Builder.** `fn http_client(cfg, policy) -> Result<reqwest::Client>`: Zeitlimits, keine Redirects, `no_proxy()`. Ein Proxy wird nur gesetzt, wenn er in `ProviderConfig` steht **und** `allow_remote_endpoint` gilt. Baufehler ist ein Fehler, kein Ersatzclient.
2. **Typisierte Fehler.** `HttpStatus { status, retry_after }`, `Timeout`, `Connect`, `Egress`, `Protocol`. Wiederholbar sind genau `Connect`, `Timeout`, 429 und 503; Entscheidung per `match`, nie per Textsuche.
3. **Eine Wiederholungsfunktion** für alle Anfragen; `max_retries` = Wiederholungen nach dem ersten Versuch.
4. **Batch-Rückfall nur**, wenn der Endpunkt fehlt (404/405 auf `/api/embed`); das Ergebnis wird je Client gemerkt. Alle anderen Fehler gehen unverändert nach oben.

## 6. Datenformate und Persistenz

Keine eigenen Dateien. Der Fingerprint wird im Katalog gespeichert und ist damit faktisch ein Plattenformat: Sein Aufbau (Dialekt, Modell, Dimension, Normalisierung, `D-138`) wird mit einem Fest-Wert-Test eingefroren, **bevor** die CLI auf die Fabrik umstellt. Bestände mit dem CLI-Format brauchen `reembed` (`D-48`); eine stille Umschreibung gibt es nicht (`D-92`: keine Migration vor 1.0).

## 7. Fehlerverhalten

| Fall | Verhalten | Test |
| --- | --- | --- |
| Dienst nicht erreichbar, Zeitlimit, 429, 503 | wiederholbarer Fehler nach begrenzten Versuchen | `retry_only_transient_status` |
| anderer 4xx/5xx | sofortiger Fehler, nicht wiederholbar | `client_error_not_retried` |
| Batch-Endpunkt fehlt | Einzelanfragen | `batch_fallback_only_on_missing_endpoint` |
| Entfernter Endpunkt ohne Freigabe | Fehler beim Bauen | `remote_endpoint_requires_opt_in` (vorhanden) |
| Proxy-Variablen gesetzt | werden ignoriert | `loopback_ignores_env_proxy` |
| Dimension weicht ab | `ModelMismatch`, nichts geschrieben | vorhanden |
| Antwort zu groß oder kein gültiges JSON | `Protocol` | vorhandene Größenprüfung, Test ergänzen |
| Abbruch der Anfrage | keine Seiteneffekte; der Schutzschalter bleibt benutzbar | `cancel_keeps_breaker_usable` |

## 8. Invarianten und Garantiegrenzen

1. **I-INF-1** Ohne `allow_remote_endpoint` geht kein Byte an eine andere Adresse als Loopback – weder per URL, Redirect noch Proxy. Am HEAD verletzt (IH-1).
2. **I-INF-2** Logs und Fehlertexte enthalten weder Dokumenttext noch Vektoren noch API-Schlüssel (`D-125`). Antwortkörper werden vor dem Einbetten in Fehler gekürzt oder weggelassen.
3. **I-INF-3** Gleiche Konfiguration ⇒ gleicher Fingerprint.
4. **I-INF-4** Anzahl Anfragen je Aufruf ist beschränkt: höchstens `Batches × (1 + max_retries)`.

**Garantiegrenzen:** Ein freigegebener entfernter Dienst erhält die Dokumenttexte. Der Fingerprint erkennt keine ausgetauschten Gewichte unter gleichem Modellnamen. Ein bösartiger lokaler Prozess auf dem Embedder-Port erhält ebenfalls die Texte.

## 9. Öffentliche API

```rust
pub struct ProviderConfig { /* dialect, base_url, model, timeouts, max_retries,
                              allow_remote_endpoint, proxy: Option<Url> */ }
pub fn build(cfg: &ProviderConfig, audit: Arc<dyn EgressAuditSink>)
    -> Result<BuiltProvider, FactoryError>;   // Provider + Fingerprint
```

`OllamaClient` wird `pub(crate)`, sobald die CLI die Fabrik nutzt. Ziel höchstens 30 `pub fn` (HEAD 60).

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 0.** Rerank (Schritt 4) ruht.
- **Phase 6.** `D-161`: Embedding bleibt optional; nicht lokale Endpunkte ohne Freigabe sind ein Startfehler. Hybrid nur nach Messgewinn (PS §6.6).

Ein Schritt = ein Commit, Test zuerst. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen.

Erledigt: 1 Fabrik, 2 Loopback-Default (ohne Proxy-Fall, siehe 5), 3 LLM-Module entfernt (Eintrag in der Entfernungsliste von `tests/arch` fehlt).

| Nr. | Wurzel | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 5 | vor allem anderen | IH-1, IH-2: gemeinsamer Builder mit `no_proxy()`, kein Ersatzclient | `loopback_ignores_env_proxy` in eigenem Testprozess: Proxy-Stub und Ziel-Stub, `HTTP_PROXY` nur am Kindprozess gesetzt (rot: Proxy erhält den Text) | Ziel erhält die Anfrage, Proxy nichts | S |
| 6 | – | IH-3, IH-4: typisierter Status, eine Wiederholungsfunktion, 429 mit Backoff | `retry_only_transient_status` (rot: 429 nicht wiederholt); den alten Test für 429 anpassen, Begründung `D-138`-Plan §5 | `is_transient_error` ohne Textsuche | M |
| 7 | – | IH-5: Batch-Rückfall nur bei 404/405 | Stub zählt Anfragen bei 503 (rot: Einzelanfragen) | I-INF-4 getestet | S |
| 8 | RP-1, RP-2 | IH-7: Generierung, `xml_escape.rs`, `regex`, `futures` löschen; Entfernungsliste ergänzen | Arch-Entfernungsliste (rot: Symbole vorhanden) | Workspace baut; Rückbau netto | M |
| 9 | `F0.2` | IH-6: Fingerprint einfrieren; CLI über `contextra` auf die Fabrik | `fingerprint_golden_value` (rot: kein Fest-Wert) und `E2E-2` | CLI ohne eigenen Client | M |
| 10 | – | IH-8, IH-9: Ports `Clock`/`Rng`, ein Embedder-Trait, Fehlerklassen durchreichen, eine Probe im Halboffen-Zustand | `half_open_allows_single_probe` (rot) | `Local*` weg | M |
| 4 | `F3.3` | `rerank.rs` hinter Feature `rerank`, Port `Reranker` | `rerank_disabled_by_default` (rot: fehlt) | `E-R1` gemessen | M |

Reihenfolge: 5, 6, 7, 8, 9, 10, 4. Schritt 5 hängt von nichts ab.

## 11. Teststrategie

- Lokale Stub-Server (vorhanden in `tests/`), die Anfragen zählen und Status vorgeben.
- Umgebungsvariablen nur am Kindprozess setzen, nie im laufenden Testprozess.
- Property-Test für den Backoff (vorhanden: `property_backoff`).
- Abnahme `E2E-2` (degradierter Start) gegen das Release-Binary.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Tests | `cargo test -p contextra-infer-http --locked` | grün | 93/0 (1.97.0) |
| Zero-Panic | Clippy mit `-F` laut CLAUDE.md | 0 Treffer | grün (1.97.0) |
| Proxy-Regel | Schritt 5, einmal ohne `no_proxy()` rot laufen lassen (R-12) | grün | fehlt |
| `E2E-2` | Release-Binary | grün | nicht ausgeführt |
| Rerank-Latenz | `E-R1` | p50 ≤ 100 ms bei 50 Paaren | Ziel |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Nutzer brauchen einen Firmen-Proxy zu einem entfernten Dienst | Verbindung scheitert nach Schritt 5 | `proxy` in `ProviderConfig` zusammen mit `allow_remote_endpoint` |
| Fingerprint-Wechsel (IH-6) | `ModelMismatch` bei Altbeständen | `reembed`; Fehlermeldung nennt den Befehl |
| OpenAI-Dialekte weichen ab | Fehler bei Fremddiensten | Tests mit aufgezeichneten Antworten |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra` | ruft die Fabrik auf und liefert den Audit-Sink (Schritt 9) | `crates/contextra/PLAN.md` §14 |
| `contextra-types` | Typ `ModelFingerprint`; Fest-Wert-Test (Schritt 9) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-e2e` | degradierter Modus (`E2E-2`) | `tests/e2e/PLAN.md` §14 |
| `contextra-ports` | `EmbeddingProvider`, `Reranker`, `Clock`, `Rng`; Fehlerklassen (Schritte 4, 10) | `crates/contextra-ports/PLAN.md` §14 |

Die CLI hängt heute direkt am Client; die Umstellung läuft über `contextra` (Zeile oben).

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 11.12.2026 | `25d4e2b` | Implementierungsspezifikation neu gefasst: Befunde IH-1…IH-9, Schritte 5…10; kein Code geändert | D-138, D-125 |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-138 |
| 10.12.2026 | `787b54087` | Schritte 1 und 2: `factory.rs` (Fabrik, Fingerprint, Fehlerklassen `is_retryable`), Loopback-Default; Tests `tests/factory.rs` | D-138, D-125 |
| 10.12.2026 | `2d1f30338` | Schritt 3: LLM-Module samt Tests, Bench-Fall und `Local*`-Hilfstypen entfernt; Arch-Entfernungsliste (`tests/arch`) steht aus (fremdes Eigentum) | D-138, W-50 |
| 11.12.2026 | `HEAD` | Gegenstück ports Schritt 5 (`F1.5`): `generate_stream` ohne `ConfigFingerprint`-Parameter, Test angepasst | RP-4 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
