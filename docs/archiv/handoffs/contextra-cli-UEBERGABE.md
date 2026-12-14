# Übergabe `contextra-cli` (Stand 11.12.2026)

Für die nächsten Bearbeiter. Maßgeblich bleiben `PLAN.md` (§10 Schritte, §14 Partner, §15 Protokoll) und `CLAUDE.md`. Dieses Dokument ersetzt sie nicht. Es fasst zusammen, wo der Crate steht und was man vor dem Weitermachen wissen muss.

## 1. Erledigt

| Was | Ergebnis | Beleg |
| --- | --- | --- |
| `FA-01` cli-Teil | `src/mcp.rs` auf die neue Fassade portiert. Geöffnet wird nur noch über `contextra::open`; `ContextraConfig`, `EmbeddingFingerprint`, `open_text_only` und `open_with_config` gibt es nicht mehr. | `50a3ef406` |
| Fingerprint | Bytes `anbieter:modell:dim` (z. B. `ollama:nomic:768`), übergeben per `McpServer::with_embedding_fingerprint`. Die Engine bindet sie beim Anlegen einer Collection. | Test `mcp::tests::fingerprint_distinguishes_provider_model_and_dimension` |
| Release-Build | `cargo build --release --locked -p contextra-cli` grün, Binary `target/release/contextra` | 11.12.2026 |

Geprüft wurden: `cargo fmt`, das Zero-Panic-Clippy für `-p contextra-cli`, `clippy -D warnings` mit `--no-deps` und `cargo test -p contextra-cli` (3/3).

## 2. Bewusste Lücke (nicht übersehen)

Den **Start-Abgleich gegen gebundene Fingerprints** (früher `verify_stored`) gibt es nicht mehr. Die Engine legt den gebundenen Fingerprint nicht offen (`FA-02`). Folgen:

- Ein Modellwechsel fällt erst auf, wenn eine *neue* Collection angelegt wird (`ModelMismatch` aus `Engine::create_collection`).
- Bestehende Collections öffnet `Engine::collection` ohne Prüfung. Vektoren eines anderen Modells können dann in eine bestehende Collection gelangen.

Wenn die Engine `CollectionHandle::bound_fingerprint()` (o. ä.) anbietet, den Abgleich wieder einbauen, am besten über `McpServer::check_fingerprints` (heute `CapabilityUnsupported`). Den Test zuerst schreiben: Daten mit Modell A anlegen, mit Modell B starten, dann `ModelMismatch` erwarten.

## 3. Nächste Schritte

1. **E2E einmal laufen lassen** (`cargo test -p contextra-e2e --features acceptance --locked`) und die echten Rotursachen in `tests/e2e/PLAN.md` §12 eintragen. Erwartet werden:
   - `E2E-0`/`E2E-3`: Die Befehle `ingest`, `search --json` und `delete` fehlen (`BX-01`, cli Schritt 2).
   - `E2E-1`: MCP schreibt nur einen Chunk je Dokument (`FA-03`), der Test verlangt mindestens 3.
   - `E2E-2`: `backfill_pending` meldet mit Embedder `CapabilityUnsupported` (`FA-04`). Das CLI protokolliert das nur als `warn!`.
2. **PLAN §10 Schritt 1** (`F0.2`): Provider über `ContextraBuilder` statt direkt über `contextra-infer-http`. Die Kante `cli → infer-http` besteht noch.
3. **PLAN §10 Schritt 2** (`F0.4`): `ingest`, `search --json`, `delete`, `doctor`.

## 4. Offene Punkte außerhalb des Crates

- `mcp`/`cli` stehen noch nicht in `default-members` (Wurzel-`Cargo.toml`). Grund: `cargo test -p contextra-mcp` ist 102/103 grün, rot ist nur der Wanduhr-Test `FA-05`. Erst wieder aufnehmen, wenn `FA-05` gelöst ist (Grenze nicht anheben).
- `cargo clippy --workspace --all-targets -- -D warnings` ist rot wegen 16 Vorbefunden in `contextra-engine`, Einzelheiten im Änderungsprotokoll der Engine-`PLAN.md`. Für das CLI deshalb vorerst `--no-deps` verwenden.
- Die Sandbox der Agenten darf `.git` nicht schreiben. Commit und Push brauchen die Freigabe durch den Nutzer. In `git stash list` liegt ein fremder, älterer Eintrag `stash@{0}`; nicht anfassen.
