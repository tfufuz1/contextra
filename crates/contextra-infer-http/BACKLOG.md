# Backlog: `contextra-infer-http`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-infer-http --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-infer-http`).
- **Änderungen wirken auf:** Fassade.
- **Neue Kennungen:** `B-650` bis `B-699`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-651` | P4 | Ungenutzte Abhängigkeiten `regex`, `futures` und Dev-Abhängigkeit `tracing-test` entfernen; Feature-Listen in `Cargo.toml` und `Cargo.lock` mitziehen, `cargo deny --locked check`, Karte neu erzeugen. | — | — | Statisch geprüft |
| `B-652` | P3 | Unix-Domain-Sockets ansprechen: `EndpointPolicy` gibt `unix://`-Ziele frei (`SPEC`, `INV-EGRESS-1`), der Transport lehnt sie bis dahin benannt ab (`client/transport.rs:Transport::admit`). Dazu `reqwest::ClientBuilder::unix_socket` und die Trennung von Socket-Pfad und API-Pfad in Basis-URL und Freigabeliste; heute vergleicht `EndpointPolicy::decide` den ganzen URL-Pfad samt `/api/…` mit `allowed_unix_sockets`. | — | `D-200` | Verifiziert |

## Spezifikationen

### Toter Code (noch ohne Commit)

- **Entfernt.** `AsyncEmbedder`, der lokale `TextGenerator` (ohne Implementierung) und die Alias-Features `http`, `types-compat`.
- **Offen.** Die Abhängigkeiten `regex`, `futures` (samt `dep:futures` in `client`) und `tracing-test` sind unbenutzt. Streichen nur zusammen mit `Cargo.lock`, sonst scheitert jeder `--locked`-Lauf.

## Wissen für Änderungen

- **Egress (`B-650`, erledigt).** `client/transport.rs` besitzt den einzigen `reqwest::Client` (`.no_proxy()`, keine Weiterleitungen, Adressprüfung in `client/dns_guard.rs`, begrenzte Antworten); `tests/egress_single_path.rs` verhindert einen zweiten Weg. Ablehnungen sind `OllamaError::EgressViolation`, ohne Wiederholung, Rückfall oder Breaker-Zählung; eine gescheiterte Auflösung ist `Network`. Fehler und Audit nennen nur Schema, Host und Port.
- **Regel des Resolvers.** `localhost` nur auf Loopback. Freigegebene entfernte Namen: private und öffentliche Adressen, nie Loopback, link-lokal, `fd00:ec2::254`, unspezifiziert, Multicast, Broadcast. Ein freigegebener Name, der auf Loopback zeigt, wird abgelehnt.
- **Restrisiko NAT64.** Nur das bekannte Präfix `64:ff9b::/96` wird auf eingebettete IPv4-Adressen geprüft, netzspezifische Präfixe nicht.
- **Fristen und Versuche** (5 s Verbinden, 30 s Anfrage, höchstens 3) prüfen `client/egress_tests.rs` und `client/tests.rs` (`8de025ff1`).

- Nutzt `contextra_ports::{Clock, Rng, SeededRng, SystemClock}`; Standard-Jitter-Seed ist fest (`DEFAULT_JITTER_SEED`).
- Der Leerungs-Task von `try_observe` darf diesen Client **niemals** aufrufen (`D-187`).
