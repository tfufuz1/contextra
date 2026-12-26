# Backlog: `contextra-infer-http`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-infer-http --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-infer-http`).
- **Änderungen wirken auf:** Fassade.
- **Neue Kennungen:** `B-650` bis `B-699`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-652` | P3 | Unix-Domain-Sockets ansprechen: `EndpointPolicy` gibt `unix://`-Ziele frei (`SPEC`, `INV-EGRESS-1`), der Transport lehnt sie bis dahin benannt ab (`client/transport.rs:Transport::admit`). Dazu `reqwest::ClientBuilder::unix_socket` und die Trennung von Socket-Pfad und API-Pfad in Basis-URL und Freigabeliste; heute vergleicht `EndpointPolicy::decide` den ganzen URL-Pfad samt `/api/…` mit `allowed_unix_sockets`. | — | `D-200` | Verifiziert |

## Wissen für Änderungen

- `test_generate_text_returns_string` läuft gegen einen Testserver (kein `#[ignore]` mehr); Tests dürfen keinen laufenden Ollama-Dienst voraussetzen, weil der Stresslauf `--include-ignored` fährt.

- **Egress (`B-650`, erledigt).** `client/transport.rs` besitzt den einzigen `reqwest::Client` (`.no_proxy()`, keine Weiterleitungen, Adressprüfung in `client/dns_guard.rs`, begrenzte Antworten); `tests/egress_single_path.rs` verhindert einen zweiten Weg. Ablehnungen sind `OllamaError::EgressViolation`, ohne Wiederholung, Rückfall oder Breaker-Zählung; eine gescheiterte Auflösung ist `Network`. Fehler und Audit nennen nur Schema, Host und Port.
- **Regel des Resolvers.** `localhost` nur auf Loopback. Freigegebene entfernte Namen: private und öffentliche Adressen, nie Loopback, link-lokal, `fd00:ec2::254`, unspezifiziert, Multicast, Broadcast. Ein freigegebener Name, der auf Loopback zeigt, wird abgelehnt.
- **Restrisiko NAT64.** Nur das bekannte Präfix `64:ff9b::/96` wird auf eingebettete IPv4-Adressen geprüft, netzspezifische Präfixe nicht.
- **Fristen und Versuche** (5 s Verbinden, 30 s Anfrage, höchstens 3) prüfen `client/egress_tests.rs` und `client/tests.rs` (`8de025ff1`).
- Nutzt `contextra_ports::{Clock, Rng, SeededRng, SystemClock}`; Standard-Jitter-Seed ist fest (`DEFAULT_JITTER_SEED`).
- Der Leerungs-Task von `try_observe` darf diesen Client **niemals** aufrufen (`D-187`).

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-infer-http` (`cfe553722`, Worktree `../contextra-wt/prod-infer-http`), **nicht in `main`**. Code für B-652 bis B-660 geschrieben (nur rustfmt).

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-653` | P1 | Abbruch in `generate_text_stream` verdoppelt das letzte Token: `break` vor `line_buffer.clear()`, die Restzeile wird erneut ausgewertet, `on_token` nach dem Abbruch nochmals gerufen (`client/core.rs`). Trifft auch `generate_stream`. | — | `D-200` | Statisch geprüft |
| `B-654` | P1 | Abgeschnittener Strom gilt als Erfolg: Ohne Zeile mit `done: true` liefern beide Streaming-Funktionen `Ok(Teilantwort)`; eine Zeile `{"error": …}` mit HTTP 200 wird verschluckt (`client/core.rs`, `client/wire.rs:ChatStreamChunk`). | — | `D-200` | Statisch geprüft |
| `B-655` | P1 | HTTP 5xx der Ollama-Routen wird `OllamaError::Internal`, damit `EmbeddingError::ComputationFailed` und `FactoryError::InvalidProbe` (dauerhaft) statt vorübergehend (`B-09`); 429 ebenso. `is_transient_error` sucht dafür Ziffern auch in `Internal`-Texten (`client/core.rs`, `client/errors.rs`). | — | `D-200` | Statisch geprüft |
| `B-656` | P2 | `has_model` ignoriert ein ausdrückliches Tag: `llama3:8b` gilt als vorhanden, wenn nur `llama3:70b` geladen ist (`client/core.rs`). | — | `D-200` | Statisch geprüft |
| `B-657` | P2 | `generate_stream` ruft `tokio::spawn` in einer synchronen Funktion und bricht ohne Laufzeit mit Panik ab (`client/trait_impls.rs`, `SPEC §4`). | — | `D-200` | Statisch geprüft |
| `B-658` | P3 | Ein Fehler beim Lesen des Antwortkörpers (hängender Server nach den Kopfzeilen) zählt nicht für den Circuit-Breaker (`client/transport.rs:BoundedResponse`). | — | `D-200` | Statisch geprüft |
| `B-659` | P3 | Basis-URL mit Schrägstrich am Ende ergibt `//api/…` (`client/core.rs`, `model_info.rs`). | — | `D-200` | Statisch geprüft |
| `B-660` | P3 | Falsche Angaben: `ProviderConfig::new` nennt zwei Wiederholungen (es sind zwei Versuche), `BreakerStatus::HalfOpen` eine begrenzte Probezahl (unbegrenzt), README `default = []`; `OllamaEmbedder::with_concurrency` wirkt nicht (Feld nie gelesen). | — | `D-200` | Verifiziert |
| `B-661` | P3 | Dialekt `OpenAi`: `list_models`, `ensure_model_available`, `show_model` und die Textgenerierung sprechen weiter Ollama-Routen. | — | `D-200` | Statisch geprüft |
| `B-662` | P3 | `validate_model_name` lehnt `/` ab (`hf.co/…`, `BAAI/bge-m3`) und meldet das als `EgressViolation`, obwohl der Name nur im JSON-Körper steht. Lockerung ändert Verhalten einer öffentlichen Funktion. | — | `D-200` | Verifiziert |
| `B-663` | P3 | Messlücke: Das Lesen und Prüfen großer Embedding-Antworten (`wire::parse_json`, `validate_embeddings`) hat kein Bench-Ziel; `benches/ollama_bench.rs` misst nur den Prompt-Bau. | — | `D-200` | Verifiziert |
| `B-664` | P3 | `synthesize_segment` setzt Erinnerungstexte ohne Trennung von den Anweisungen in den Prompt (Prompt-Injection; `client/trait_impls.rs`). | — | `D-200` | Statisch geprüft |
