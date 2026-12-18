# Backlog: `contextra-infer-http`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-infer-http --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-infer-http`).
- **Änderungen wirken auf:** Fassade.
- **Neue Kennungen:** `B-650` bis `B-699`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-650` | P2 | `INV-EGRESS-1`-Härtung: Endpunkt-Validierung im Robotik-/Offline-Profil strikt auf `localhost` (`127.0.0.1`, `::1`) und Unix-Domain-Sockets begrenzen; Timeouts (`5 s` Connect, `30 s` Request, max. 3 Retries) sowie Modellfingerabdruck-Prüfung als CI-Tests absichern. | — | `D-200`, `D-203` | Statisch geprüft |
| `B-53i` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Spezifikationen

### `B-650`: `INV-EGRESS-1`-Gate

- **Zieldateien:** `src/config.rs`, `src/client.rs`, `tests/egress_policy.rs` (neu).
- **Umsetzung:** `EndpointPolicy::loopback_only` lehnt jede nicht-lokale IP/Domain (inkl. DNS-Auflösung auf externe Adressen und Redirects) fail-closed mit `EgressViolation` ab.
- **Tests:** Test mit externer URL (`https://example.com`) und Redirect auf externe IP wird vor Verbindungsaufbau abgelehnt.

### `B-650`: `INV-EGRESS-1`-Härtung

- **Befund (geprüft).** `src/factory.rs:22` setzt `DEFAULT_OPENAI_BASE_URL = "http://127.0.0.1:8080/v1"` — der Standard ist also bereits lokal. Offen ist die **Durchsetzung**: Ein abweichender Endpunkt wird heute nicht gegen das Profil geprüft.
- **Umsetzung.** Im Robotik-/Offline-Profil ist allein `localhost` zulässig (`127.0.0.1`, `::1`). Die Prüfung erfolgt auf der **aufgelösten** Adresse, nicht auf dem Hostnamen: Ein Name wie `localhost.angreifer.example` oder ein DNS-Eintrag, der auf eine externe Adresse zeigt, darf nicht durchkommen. Umleitungen werden nicht verfolgt, sonst umgeht ein `302` die Prüfung.
- **Fail-closed.** Lässt sich die Adresse nicht auflösen oder nicht eindeutig bewerten, wird abgelehnt — nicht versucht. Eine Fehlermeldung nennt den abgelehnten Endpunkt, aber keine Nutzdaten.
- **Roter Test zuerst.** Je ein Negativtest für einen externen Namen, eine externe IP und einen Namen, der auf eine externe Adresse auflöst; plus ein Positivtest für `127.0.0.1`. Die Tests binden auf `127.0.0.1:0` (wie `src/model_info.rs:141,221` es bereits tut) und brauchen kein Netz.
- **Abgrenzung.** `contextra-infer-http` ist kein `default-member`; die Tests laufen nur mit `-p contextra-infer-http` oder `--workspace`.

### `B-53i`: `API.md`

- Entfernen nach dem zentralen Vertrag `B-53` in der Wurzel-[`BACKLOG.md`](../../BACKLOG.md).

## Wissen für Änderungen

- Nutzt `contextra_ports::{Clock, Rng, SeededRng, SystemClock}`; Standard-Jitter-Seed ist fest (`DEFAULT_JITTER_SEED`).
- Der Leerungs-Task von `try_observe` darf diesen Client **niemals** aufrufen (`D-187`).
