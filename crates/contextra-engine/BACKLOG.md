# Backlog: `contextra-engine`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-engine --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-engine`).
- **Änderungen wirken auf:** Fassade, `bench`.
- **Neue Kennungen:** `B-700` bis `B-749`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-24` | P1 | `erase` markiert die Quelle nie als `Purged`: `LsmStorage::mark_source_purged` hat keinen Aufrufer in `src/`. Nach dem physischen Löschen aufrufen und `source_record` zur Slot-Suche nutzen. Dazu Test „erase mit weniger als 64 toten Einträgen hinterlässt keine `CSG2`-Reste nach Flush“, `tests/erase_residue.rs` laufen lassen und Reste im Vektorindex (`VectorState::retire`) prüfen. | — | `D-34`, `D-158` | Statisch geprüft |
| `B-700` | P1 | `OpenReport` des Stores (gekürzte WAL-Enden, Verlusthinweis) wird verworfen. `Engine` muss ihn herausgeben, sonst erfährt kein Produkt von verworfenen Schreibresten. | — | `D-183` | Statisch geprüft |
| `B-703` | P1 | Jedes `erase` lädt alle Datensätze der Collection samt Text (`document_records` → `stored_records`, `src/collection/purge.rs`): Zeit und RAM wachsen mit dem Bestand. Nur die Slots des Dokuments lesen, auch zurückgezogene und ältere Generationen. Test: Zahl gelesener Datensätze hängt nicht vom Bestand ab. Zusammen mit `B-24` lösen. | — | `D-188` | Statisch geprüft |
| `B-704` | P1 | `CollectionHandle::search` (`src/collection/mod.rs`) baut den Scope vor `spawn_blocking` und rechnet damit auf dem Tokio-Executor: in den Blocking-Task verlegen, andere Aufrufer von `build_scope` prüfen. Laufende Suchen per Semaphore begrenzen, die Erlaubnis gehört dem Blocking-Task. | — | `D-186` | Statisch geprüft |
| `B-702` | P2 | Präfix `_ctx.` auf allen allgemeinen Schreibwegen mit `InvalidInput` ablehnen. | `B-100` | `D-195` | Soll |
| `B-705` | P2 | `SearchResponse`, `RecallContext` und `EraseOutcome` als `#[non_exhaustive]` kennzeichnen. | — | `D-195` | Soll |
| `B-36` | P1 | Nachholen nach Ausfall des Embedders: `Unavailable` heißt später erneut versuchen, `ComputationFailed` ist endgültig. Kein enger Wiederholungstakt gegen einen offenen Breaker (Reset nach 30 s). Referenz: `crates/contextra-infer-http/tests/recovery.rs`. Roter Test fehlt. | `B-23` | `D-178` | Statisch geprüft |
| `B-43c` | P1 | `load_records` (`src/engine.rs`) auf den blockweisen Scan umstellen, Rohpaare nicht mehr sammeln. | `B-43b` | `D-184` | Soll |
| `B-37a` | P2 | Erzwungenes Verdichten: öffentliche Methode neben `CollectionHandle::compact_if_due`, die die Schwelle `compact_retired_ratio` übergeht. | — | `D-95` | Statisch geprüft |
| `B-45e` | P3 | Frist in Suche und `recall`: ab Aufruf, in der Vorphase je Filterknoten, vor jeder Phase und zwischen Hydrationen prüfen, 20 % der Frist für Fusion und Hydration reservieren, `deadline_hit` und `degraded_signals` melden. ACL- und Sichtbarkeitsprüfung entfallen nie. | `B-45a`, `B-45b`, `B-45c`, `B-45d`, `B-704` | `D-186` | Soll |
| `B-47d` | P3 | Beobachtungen schreiben, Zeitindex `(clock_id, mono_ns)` und Weltzeit mit exaktem Fenster vor dem Score, Rückfall auf die Prozessuhr, Warnung ab 10.000 Werten je Feld, `RetentionPin`, Löschen nach Quelle als ein Auftrag mit `erased_through`. | `B-47a`, `B-702`, `B-703` | `D-188`, `D-189` | Soll |
| `B-49b` | P2 | `KeyProvider` durchreichen und Passphrasenwechsel anbieten. | `B-49a` | `D-191` | Soll |
| `B-50b` | P3 | Eigener, begrenzter Suchpool statt des globalen Rayon-Pools. Nutzen von `rayon::join` auf vier Kernen messen: unter 10 % bei p95 läuft `Edge` sequenziell. | — | `D-192` | Soll |
| `B-43e` | P2 | Text- und Vektorindex aus Segmenten mit WAL-Rest aufbauen. | `B-43d` | `D-184` | Soll |
| `B-26` | P2 | Wechsel des Embedding-Modells: `reembed_bind_fingerprint` (`src/collection/mod.rs`) lehnt heute mit `ModelMismatch` ab. Ablauf zum Neu-Einbetten als eigene Entscheidung festlegen, dann umsetzen. | — | `D-179` | Statisch geprüft |
| `B-701` | P4 | `src/metrics_names.rs` ist toter Code (`expect(dead_code)`, `EN-MET-1`): an `MetricsSink` anschließen oder entfernen. | — | `D-179` | Statisch geprüft |

## Wissen für Änderungen

- Einziger Schreibweg ist `LsmStorage::submit_commit`.
- Ein laufender `spawn_blocking`-Task lässt sich nicht von außen abbrechen, deshalb die kooperative Frist (`D-186`).
- Kein Hintergrund-Rebuild mit vorläufigen Treffern, solange Taint fehlt (`D-184`).
