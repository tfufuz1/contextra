# Backlog: `contextra-infer-http`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-infer-http --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-infer-http`).
- **Änderungen wirken auf:** Fassade.
- **Neue Kennungen:** `B-650` bis `B-699`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-652` | P3 | Unix-Domain-Sockets ansprechen (`reqwest::ClientBuilder::unix_socket`, Trennung Socket-/API-Pfad in `client/transport.rs`, `client/policy.rs`, `tests/egress_policy.rs`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-653` | P1 | Abbruch in `generate_text_stream` / `generate_stream` ohne Token-Verdopplung (`client/core.rs:read_chat_stream`, `tests/stream_und_status.rs`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-654` | P1 | Abgeschnittener Strom ohne `done: true` und `{"error": …}`-Zeile im Strom als `OllamaError::Server` (`client/core.rs`, `client/wire.rs`, `tests/stream_und_status.rs`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-655` | P1 | HTTP 5xx (außer 501/505), 408 und 429 als `OllamaError::Server` (`status_error`, `is_transient_error` nur auf `Server`, `tests/stream_und_status.rs`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-656` | P2 | `has_model` prüft ausdrückliches Tag exakt (`client/core.rs`, `tests/stream_und_status.rs`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-657` | P2 | `generate_stream` nutzt `Handle::try_current()` statt Panik ohne Tokio-Laufzeit (`client/trait_impls.rs`, `tests/stream_und_status.rs`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-658` | P3 | Lesefehler im Antwortkörper zählen für den Circuit-Breaker (`client/transport.rs:BoundedResponse`, `tests/stream_und_status.rs`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-659` | P3 | Basis-URL mit Schrägstrich am Ende wird über `api_url` normalisiert (`client/core.rs`, `model_info.rs`, `tests/stream_und_status.rs`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-660` | P3 | Doku-Korrekturen (`ProviderConfig::new`, `BreakerStatus::HalfOpen`, `README.md`, `OllamaEmbedder::with_concurrency`). Code aus `wt/prod-infer-http` (`cfe553722`) übernommen; wartet auf zentrale `cargo test`/`clippy`-Prüfung. | — | `D-200` | Statisch geprüft |
| `B-661` | P3 | Dialekt `OpenAi`: `list_models`, `ensure_model_available`, `show_model` und die Textgenerierung sprechen weiter Ollama-Routen. | — | `D-200` | Statisch geprüft |
| `B-662` | P3 | `validate_model_name` lehnt `/` ab (`hf.co/…`, `BAAI/bge-m3`) und meldet das als `EgressViolation`, obwohl der Name nur im JSON-Körper steht. Lockerung ändert Verhalten einer öffentlichen Funktion. | — | `D-200` | Verifiziert |
| `B-663` | P3 | Messlücke: Das Lesen und Prüfen großer Embedding-Antworten (`wire::parse_json`, `validate_embeddings`) hat kein Bench-Ziel; `benches/ollama_bench.rs` misst nur den Prompt-Bau. | — | `D-200` | Verifiziert |
| `B-664` | P3 | `synthesize_segment` setzt Erinnerungstexte ohne Trennung von den Anweisungen in den Prompt (Prompt-Injection; `client/trait_impls.rs`). | — | `D-200` | Statisch geprüft |

## Wissen für Änderungen

- `test_generate_text_returns_string` läuft gegen einen Testserver (kein `#[ignore]` mehr); Tests dürfen keinen laufenden Ollama-Dienst voraussetzen, weil der Stresslauf `--include-ignored` fährt.

- **Egress (`B-650`, erledigt).** `client/transport.rs` besitzt den einzigen `reqwest::Client` (`.no_proxy()`, keine Weiterleitungen, Adressprüfung in `client/dns_guard.rs`, begrenzte Antworten); `tests/egress_single_path.rs` verhindert einen zweiten Weg. Ablehnungen sind `OllamaError::EgressViolation`, ohne Wiederholung, Rückfall oder Breaker-Zählung; eine gescheiterte Auflösung ist `Network`. Fehler und Audit nennen nur Schema, Host und Port.
- **Regel des Resolvers.** `localhost` nur auf Loopback. Freigegebene entfernte Namen: private und öffentliche Adressen, nie Loopback, link-lokal, `fd00:ec2::254`, unspezifiziert, Multicast, Broadcast. Ein freigegebener Name, der auf Loopback zeigt, wird abgelehnt.
- **Restrisiko NAT64.** Nur das bekannte Präfix `64:ff9b::/96` wird auf eingebettete IPv4-Adressen geprüft, netzspezifische Präfixe nicht.
- **Fristen und Versuche** (5 s Verbinden, 30 s Anfrage, höchstens 3) prüfen `client/egress_tests.rs` und `client/tests.rs` (`8de025ff1`).
- Nutzt `contextra_ports::{Clock, Rng, SeededRng, SystemClock}`; Standard-Jitter-Seed ist fest (`DEFAULT_JITTER_SEED`).
- Der Leerungs-Task von `try_observe` darf diesen Client **niemals** aufrufen (`D-187`).
