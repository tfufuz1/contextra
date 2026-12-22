# Backlog: `contextra-infer-http`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-infer-http --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-infer-http`).
- **Änderungen wirken auf:** Fassade.
- **Neue Kennungen:** `B-650` bis `B-699`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-650` | P2 | `INV-EGRESS-1`-Härtung: Endpunkt-Validierung im Robotik-/Offline-Profil strikt auf `localhost` (`127.0.0.1`, `::1`) und Unix-Domain-Sockets begrenzen; Timeouts (`5 s` Connect, `30 s` Request, max. 3 Retries) sowie Modellfingerabdruck-Prüfung als CI-Tests absichern. | — | `D-200`, `D-203` | Statisch geprüft |
| `B-651` | P4 | Ungenutzte Abhängigkeiten `regex`, `futures` und Dev-Abhängigkeit `tracing-test` entfernen; Feature-Listen in `Cargo.toml` und `Cargo.lock` mitziehen, `cargo deny --locked check`, Karte neu erzeugen. | — | — | Statisch geprüft |

## Spezifikationen

### `B-650`: `INV-EGRESS-1`-Härtung

- **Erledigt (DR2-16, noch ohne Commit).** `client/transport.rs` besitzt den einzigen `reqwest::Client` (`.no_proxy()`, keine Weiterleitungen, Adressprüfung in `client/dns_guard.rs`, begrenzte Antworten); `tests/egress_single_path.rs` verhindert einen zweiten Weg. Ablehnungen sind `OllamaError::EgressViolation`, ohne Wiederholung, Rückfall oder Breaker-Zählung; eine gescheiterte Auflösung ist dagegen `Network`. Fehler und Audit nennen nur Schema, Host und Port.
- **Regel des Resolvers.** `localhost` nur auf Loopback. Freigegebene entfernte Namen: private und öffentliche Adressen, nie Loopback, link-lokal, `fd00:ec2::254`, unspezifiziert, Multicast, Broadcast. Eine unzulässige Adresse verwirft die ganze Antwort. Andere Namen werden nicht aufgelöst. IP-Literale prüft `EndpointPolicy::approve`.
- **Folge.** Ein freigegebener entfernter Name, der auf Loopback zeigt (eigener Rechnername in `/etc/hosts`), wird abgelehnt.
- **Schnittstellen.** `read_response_bytes` und `read_response_text` sind nicht mehr öffentlich; `ensure_model_available` reicht Netz- und Egress-Fehler durch, statt `ModelNotFound` zu melden.
- **Offen.** Die Timeout- und Wiederholungswerte (`5 s`/`30 s`/3) und die Modellfingerabdruck-Prüfung haben keinen eigenen CI-Test. Nur das bekannte NAT64-Präfix `64:ff9b::/96` wird auf eingebettete IPv4-Adressen geprüft; netzspezifische NAT64-Präfixe bleiben Restrisiko. Unix-Sockets sind freigebbar, der HTTP-Client kann sie nicht ansprechen.

### Toter Code (noch ohne Commit)

- **Entfernt.** `AsyncEmbedder`, der lokale `TextGenerator` (ohne Implementierung) und die Alias-Features `http`, `types-compat`.
- **Offen.** Die Abhängigkeiten `regex`, `futures` (samt `dep:futures` in `client`) und `tracing-test` sind unbenutzt. Streichen nur zusammen mit `Cargo.lock`, sonst scheitert jeder `--locked`-Lauf.

## Wissen für Änderungen

- Nutzt `contextra_ports::{Clock, Rng, SeededRng, SystemClock}`; Standard-Jitter-Seed ist fest (`DEFAULT_JITTER_SEED`).
- Der Leerungs-Task von `try_observe` darf diesen Client **niemals** aufrufen (`D-187`).
