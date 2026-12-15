# Backlog: `contextra-ports`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ports --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ports`).
- **Änderungen wirken auf:** `store`, `engine`, `vector`, `text`, `crypto`, `infer-http`, `mcp`, Fassade.
- **Neue Kennungen:** `B-150` bis `B-199`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-23` | P1 | Das Blanket-`TextEmbeddingEngine` (`src/embedding.rs`, `impl<T: EmbeddingProvider>`) bildet jeden `EmbeddingError` auf `ContextraError::Internal` ab, `Unavailable` geht verloren. Roter Test: `Unavailable` bleibt für Aufrufer erkennbar. Blockiert, bis `B-102` (`contextra-types`) die Varianten `EmbeddingUnavailable` und `EmbeddingFailed` liefert; ohne sie ist kein roter Test kompilierbar. | `B-102` (`contextra-types`) | `R-6`, `D-178` | Statisch geprüft |
| `B-11b` | P1 | Ungenutzte async Traits `VectorIndex` (`src/vector_index.rs`) und `TextIndex` (`src/text_index.rs`) samt Re-Exports entfernen. | `B-11a` | `D-178` | Statisch geprüft |
| `B-45b` | P3 | Port `DeadlineTimer::sleep_until_mono_ns`: wartet bis zu einer absoluten Frist auf `Clock::monotonic_nanos`. Testvariante `ManualTimer` auf `ManualClock`. Vertrag: Wurzel, `B-45`. | — | `D-186` | Soll |
| `B-47c` | P3 | Port `BootClock`: liefert `boot_id` und `mono_ns` gemeinsam aus einer Uhr. Vertrag: Wurzel, `B-47`. | — | `D-188` | Soll |
| `B-53b` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt das entfernte Feature `contract-tests`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Das Crate bleibt frei von `tokio`. Die Tokio-Umsetzung eines Ports gehört in die Fassade.
- `SystemClock::monotonic_nanos` zählt ab Prozessstart, nicht ab Boot.

> Stand (Vektor- und Typen-Agent): `B-102` in `contextra-types` (Varianten `EmbeddingUnavailable`, `EmbeddingFailed`) ist eingetragen und umgesetzt, `B-23` ist damit frei. `B-11b` wartet weiterhin auf `B-11a` (in `contextra-vector` offen: Fuzz-Ziele kompilieren nicht) und `B-11c`.
