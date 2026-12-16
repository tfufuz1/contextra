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

## Wissen für Änderungen

- Nutzt `contextra_ports::{Clock, Rng, SeededRng, SystemClock}`; Standard-Jitter-Seed ist fest (`DEFAULT_JITTER_SEED`).
- Der Leerungs-Task von `try_observe` darf diesen Client **niemals** aufrufen (`D-187`).
