# Backlog: `contextra-infer-http`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-infer-http --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-infer-http`).
- **Änderungen wirken auf:** Fassade.
- **Neue Kennungen:** `B-650` bis `B-699`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-53i` | P3 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- **Ports statt Eigenbau:** `LocalClock`/`LocalRng`/`LocalSeededRng`/lokales `SystemClock` sind entfernt; der Crate nutzt `contextra_ports::{Clock, Rng, SeededRng, SystemClock}` (re-exportiert in `lib.rs`). `with_ports_rng` heißt `with_rng`. `contextra-ports` ist jetzt **nicht optional**; `ports-compat` zieht nur noch `contextra-types`. Standard-Jitter-Seed ist fest (`DEFAULT_JITTER_SEED`), kein Entropie-Zugriff.
- **Fehlerklassen (eine zentrale `From<OllamaError> for EmbeddingError`, `error.rs`):** `Network`, `Timeout`, `Server`, `CircuitBreakerOpen`, `ModelNotFound`, `InvalidInput` → `Unavailable`; alles andere (`Deserialization`, `EgressViolation`, `Internal`) → `ComputationFailed`. Vorher war es für die vorübergehenden Fälle umgekehrt (toter Port = `ComputationFailed`). Neue `OllamaError`-Varianten müssen dort bewusst eingeordnet werden.
- **Retry:** `max_retries` zählt **Gesamtversuche**; `0` führte vorher zu null Versuchen („retries exhausted with no error captured“), jetzt mindestens ein Versuch (`core.rs`, 3 Stellen). Der Backoff wartet über `tokio::time::sleep` und folgt **nicht** der injizierten Uhr; nur der Circuit-Breaker nutzt `Clock`. Tests mit Breaker-Reset brauchen eine von Hand vorrückende Uhr (`with_clock`, Muster in `tests/recovery.rs`).
- **Wiederkehr:** Breaker öffnet nach `failure_threshold` Fehlern in Folge, bleibt bis `circuit_reset_timeout` fail-closed, lässt dann einen Probe-Request zu; Erfolg schließt ihn. Der Client meldet sich ohne Zutun der Engine wieder (`tests/recovery.rs`, nur Loopback, kein echtes Netz).
- **Ungeprüft:** 20×-Wiederholung der Recovery-Tests; Loom/Nightly; `e2e_2` gegen die neue Klassifikation (`B-36`); Verhalten gegen echtes Ollama (manueller `#[ignore]`-Test).
