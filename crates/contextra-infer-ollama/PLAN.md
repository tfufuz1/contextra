# PLAN.md — `contextra-infer-ollama`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-02 · Basis-HEAD: `b792f7f32` (Detail-Analyse `7c4f50b80`) · Normative Basis: `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 `D-32`, §4 `R-6`/`R-7`, §7.6, §8.3, §9 `F0.2`).
> Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2): `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`B-05`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`P-07`, `WP-11/12`).
> Entscheidungsregister: `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`..`D-37`) · Interne Entscheidungen `DEC-xx`: `SPEC.md` §1 · Live-Board: `STATUS.md`.

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-infer-ollama` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `B-05` · Audit `P-07`, `WP-11/12` · `SPEC` §3.1, §3.2 `D-32`, §4 `R-7` | Verwaistes Crate in Root-`Cargo.toml` (`members`, exkl. `default-members`) & `capabilities.toml` (Ring 2/A) aufnehmen; `futures-util`-Workspace-Dep ergänzen; `tokio` minimal | `WP-01` | `F0.2` |
| `SPEC` §4 `R-6`, `DEC-03`/`DEC-04` | `src/error.rs` an `ContextraError` (`Box<str>`, `<= 24 B`) angleichen; einheitliches `EndpointPolicy`-Struct | `WP-02`, `WP-03` | `F1.3` / `F0.2` |
| `SPEC` §7.6, §8.3 | `embedding.rs` (`ports-compat` Compile-Defekte & doppelte `impl Embedder` bereinigen, `concurrency` in `embed_batch` aktivieren) für `contextra-mcp` & `contextra-dev` | `WP-04` | `F0.2` |

---

## 1. Baseline & Evidenz (HEAD `b792f7f32`, Basis-Analyse `7c4f50b80`)

- **Workspace-Status (`B-05`):** `contextra-infer-ollama` fehlt am HEAD `7c4f50b80` in Root-`Cargo.toml` (`members` Zeilen 3–24, `[workspace.dependencies]` Zeilen 91–110) sowie in `capabilities.toml` (nur lokales `crates/contextra-infer-ollama/capabilities.fragment.toml:1-4` vorhanden). Dadurch ist das Crate von Workspace-CI (`cargo clippy --workspace`, `cargo test --workspace --locked`, `tests/arch`) abgekoppelt.
- **Dependency- & Feature-Stand (`crates/contextra-infer-ollama/Cargo.toml:16-38`):**
  - `default = []`, `client = ["dep:reqwest", "dep:tokio", "dep:futures", "dep:futures-util"]`, `http = ["client"]`, `ports-compat = ["dep:contextra-ports", "dep:contextra-types"]`, `types-compat = ["ports-compat"]`.
  - `futures-util = { version = "0.3", optional = true }` (`Cargo.toml:37`) hat keinen `[workspace.dependencies]`-Eintrag im Root-`Cargo.toml` (`B-05`); `tokio = { workspace = true, optional = true }` (`Cargo.toml:35`) muss bei Umstellung von Root-`tokio` auf `default-features = false` (`R-7`) explizit seine minimal benötigten Features (`sync`, `time`, `rt`) für `client` aktivieren.
- **Code-Audit am HEAD `7c4f50b80`:**
  - `src/error.rs:49-93`: `From<OllamaError> for contextra_types::ContextraError` (Zeilen 50–72) und `From<contextra_types::ContextraError> for OllamaError` (Zeilen 75–93) konstruieren bzw. matchen `String`-Payloads statt `Box<str>`, was bei `F1.3` (`docs/SPEC.md` §4 `R-6`, `size_of::<ContextraError>() <= 24`) bricht.
  - `src/embedding.rs:11-12, 148-210, 280-439, 443-485`: Unter `--features client,ports-compat` bestehen Compile-Defekte — Zeile 12 importiert `BoxFuture, EmbeddingError, EmbeddingProvider`, während Zeilen 157/167/186/200/280–439 nicht importierte Aliase `PortsBoxFuture`, `PortsEmbeddingError`, `PortsEmbeddingProvider` referenzieren; Zeilen 170/204 nutzen `?` auf `OllamaError` statt Mapping nach `EmbeddingError`; Zeilen 443–485 enthalten eine doppelte `impl crate::traits::Embedder for OllamaEmbedder` mit nicht existenter Variante `OllamaError::DimensionMismatch` und falscher Trait-Signatur.
  - `src/embedding.rs:22, 40, 52, 66-69, 133-145, 183-209` & `src/client/core.rs:305-348`: `OllamaEmbedder::concurrency` wird gespeichert (`with_concurrency`), aber bei `embed_batch` nicht zur Parallelitätsbegrenzung/Chunk-Steuerung genutzt (`OllamaClient::embed_batch` splittet nur sequentiell nach `MAX_BATCH_SIZE = 512` in `client/core.rs:315-322` und fällt sequentiell auf `self.embed` zurück in `343-347`).
  - `src/client/config.rs:3-7` vs. `src/client/policy.rs:48-56`: Ohne `client`-Feature definiert `client/config.rs:3-7` ein reduziertes `EndpointPolicy { pub allow_remote: bool }` ohne `allowed_remote_hosts` und `allowed_unix_sockets`.
- **Retrieval- & Performance-Evidenz (`benchmarks/results/local_llm_contextra_bench.md:11-25`, `docs/SPEC.md` §10.2):**
  - Lokale Vulkan-Messung (`http://127.0.0.1:11435`, HEAD `ae531a7ba`): `nomic-embed-text:latest` (768d) `43,1 ms` einzeln / `47,9 ms` pro Dok (Batch-8); `qwen3-embedding:0.6b` (1024d) `143,9 ms` einzeln / `141,1 ms` pro Dok (Batch-8). Im Hybrid-Retrieval mit `contextra-store`/`text`/`vector`/`rank`: `R@5 = 100,0 %`, `MRR = 0,906–0,938`, Suchlatenz p50 `43–52 µs`.
- **Verifikationsgrenze:** Statische Prüfung am HEAD `7c4f50b80`; noch kein Cargo-Workspace-Lauf am Root, da das Crate noch nicht in Root-`Cargo.toml` `members` steht.

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle (verifiziert am `7c4f50b80`) | Konkrete Maßnahme & Trade-off | Prio | MSA-Ref | WP |
| --- | --- | --- | --- | --- | --- | --- |
| **OLL-01** | `Cargo.toml` (Crate:18,35,37 & Root:3–24,91–110), `capabilities.toml` | Crate fehlt in Root-`members` und `capabilities.toml` (`B-05`); `futures-util` fehlt in `[workspace.dependencies]`; `tokio` ohne explizite Minimal-Features für `R-7` | Aufnahme in Root-`members` (**exkl.** `default-members` für schnelle Offline-CI) & `capabilities.toml` (Ring 2 / Klasse A); `futures-util` workspace-weit fixieren; `tokio`-Features minimal halten | **P0** | §3.1, §3.2 `D-32`, §4 `R-7`, §9 `F0.2` | `WP-01` |
| **OLL-02** | `src/error.rs:49-93` | `From<OllamaError> for ContextraError` & Gegenrichtung nutzen `String`-Payloads (`InvalidInput(msg)`, `Internal("...".to_string())`) | Auf `Box<str>` (`into()` / `as_ref()`) umstellen nach Landung von `F1.3` in `contextra-types` (`size_of::<ContextraError>() <= 24`) | **P0** | §4 `R-6`, §9 `F1.3` | `WP-02` |
| **OLL-03** | `src/client/config.rs:3-7`, `src/client/policy.rs:48-56` | `EndpointPolicy` ohne `client`-Feature besitzt nur `allow_remote` (ohne `allowed_remote_hosts`, `allowed_unix_sockets`) | Einheitliches `EndpointPolicy`-Struct unabhängig vom `client`-Feature definieren (nur `check_endpoint` bleibt hinter `client`/`reqwest::Url`) | **P2** | `SPEC.md` `DEC-03` | `WP-03` |
| **OLL-04** | `src/embedding.rs:11-12, 133-210, 280-485` | `--features client,ports-compat` bricht an fehlenden `Ports*`-Aliasen, fehlendem `OllamaError -> EmbeddingError`-Mapping (`170,204`) und doppelter `impl Embedder` (`443-485` mit `DimensionMismatch`); `concurrency` in `embed_batch` ungenutzt | `ports-compat`-Impls & Tests auf `BoxFuture`/`EmbeddingError`/`EmbeddingProvider` bereinigen, tote/doppelte `impl Embedder` (`443-485`) entfernen, Batch-Splitting & begrenzte `concurrency` in `embed_batch` + Mock-HTTP-Tests absichern | **P0** | §3.1, §7.6, §9 `F0.2` | `WP-04` |

---

## 3. Kapselung & Invarianten

- **Architekturposition (`docs/SPEC.md` §3.1, `capabilities.toml` Soll):**
  - **Ring / Klasse:** Ring 2 / Klasse A (`unsafe_island = false`, `#![forbid(unsafe_code)]`, `#![deny(dead_code)]` in `src/lib.rs:1-2`).
  - **Erlaubte interne Abhängigkeiten:** Ausschließlich optional hinter `feature = "ports-compat"`: `contextra-ports`, `contextra-types`. Im Default-Build (`--no-default-features`) **0** interne Workspace-Abhängigkeiten (`DEC-01`).
  - **Verbotene Abhängigkeiten:** Keine Imports aus Ring 1 (`contextra-store`, `contextra-checkpoint`), Ring 3 (`contextra-engine`) oder Ring 4 (`contextra`, `contextra-mcp`). Kein `unwrap`/`expect`/`panic!`/`[]` im Produktionscode (`Cargo.toml` `[workspace.lints]`, `R-1`).
- **Egress- & Prompt-Sicherheit (`DEC-03`):**
  - Jeder HTTP-Aufruf läuft über `OllamaClient` → `EndpointPolicy::check_endpoint` (Loopback `127.0.0.0/8`, `::1`, `localhost` Default; Userinfo verboten; Remote nur mit `allow_remote = true` + `allowed_remote_hosts` + non-noop `EgressAuditSink`) → `PayloadGate::check_payload` → `CircuitBreaker::check` (Fail-Closed `CircuitBreakerOpen`).
  - `4xx`-Antworten werden niemals retried; untrusted Prompt-Text wird via `xml_escape` isoliert; Antwortgrößen werden über `max_response_bytes` gestreamt begrenzt (`read_response_bytes`).
- **Concurrency & Determinismus (`R-3`, `R-5`):**
  - Zwei kurze `parking_lot::Mutex`-Blatt-Locks (`CircuitBreaker::state`, `OllamaEmbedder::observed_dimension`), niemals über `.await` gehalten (`await_holding_lock = "deny"`).
  - Zeit über `LocalClock`, Jitter über `LocalRng` (`LocalSeededRng` mit `AtomicU64`).
  - `OllamaEmbedder` friert beim ersten erfolgreichen Embedding-Call `observed_dimension` irreversibel ein; spätere Abweichungen liefern `OllamaError::Internal` (`DEC-04`).
- **Offline-Testbarkeit:** Alle Unit-/Contract-Tests nutzen lokale TCP-Loopback-Mocks (`tokio::net::TcpListener::bind("127.0.0.1:0")`) und setzen weder laufenden Ollama-Daemon noch Internetzugriff voraus.

---

## 4. Abhängigkeitsgraph (DAG) & Cross-Crate-Schnittstellen

```text
F1.3 (contextra-types: ContextraError Box<str>, R-6) ─────────────────────────┐
                                                                              ▼
WP-01 (Workspace, capabilities.toml, futures-util, tokio min.) ──┬──► WP-02 (src/error.rs R-6 Sync)
                                                                 ├──► WP-03 (EndpointPolicy-Parität)
                                                                 └──► WP-04 (embedding.rs ports-compat & Batch/Concurrency)
                                                                              │
                                                                              ▼
                                                            F0.2: contextra-mcp (ollama-Feature) & contextra-dev Dogfooding (§7.6, §8.3)
```

- **Strikte Dateidisjunktheit:**
  - `WP-01`: `crates/contextra-infer-ollama/Cargo.toml`, Root-`Cargo.toml`, `capabilities.toml`, `crates/contextra-infer-ollama/capabilities.fragment.toml`.
  - `WP-02`: `crates/contextra-infer-ollama/src/error.rs`.
  - `WP-03`: `crates/contextra-infer-ollama/src/client/config.rs`, `crates/contextra-infer-ollama/src/client/policy.rs`.
  - `WP-04`: `crates/contextra-infer-ollama/src/embedding.rs`.
- **Cross-Crate-Schnittstellen (`F0.2`):**
  - **`contextra-types`:** `ContextraError` (`Box<str>` nach `F1.3` / `R-6`), `QueryRewriteOutput`, `ImportanceScore`, `ConfigFingerprint`, `Result`.
  - **`contextra-ports`:** `EmbeddingProvider`, `EmbeddingError`, `QueryRewriter`, `LlmTextGenerator`, `LlmTextGeneratorStreaming`, `SegmentSynthesizer`, `BoxFuture`, `BoxStream`, `Clock`, `SeededRng`.
  - **`contextra-mcp` (`crates/contextra-mcp/PLAN.md` `WP-03`):** Bindet `contextra-infer-ollama` optional über `feature = "ollama"` ein (`--embedder ollama`, §7.6) und nutzt `OllamaEmbedder` über `contextra_ports::EmbeddingProvider`.
  - **`contextra-dev` (Dogfooding, §7.6 & §8.3):** Nutzt lokale Ollama-Modelle über `contextra-mcp` / `contextra`-Fassade für die ≥ 60-Query-Retrieval-Eval-Suite über 100 % Repo-Korpus (Hybrid-MRR & R@5 ≥ bester Einzel-Retriever, p50-Query < 10 ms exkl. Inferenz).

---

## 5. Disjunkte Arbeitspakete (`WP-xx`)

### `WP-01` — Workspace-, `capabilities.toml`-Integration & `futures-util`/`tokio`-Fix (`F0.2`)
1. **Ziel & Referenz:** Aufnahme von `contextra-infer-ollama` in den Workspace und die Architektur-Gates gemäß `docs/SPEC.md` §3.1, §3.2 (`D-32`), §4 (`R-7`), §9 (`F0.2`) sowie `DEC-02`.
2. **Scope:**
   - **Modify:** `crates/contextra-infer-ollama/Cargo.toml:18,35,37`, Root-`Cargo.toml:3-24,91-110`, `capabilities.toml`, `crates/contextra-infer-ollama/capabilities.fragment.toml:1-4`.
   - **Out-of-Scope:** `src/error.rs`, `src/embedding.rs`, `src/client/*`, `crates/contextra-mcp/*` (eigenes `WP-03` in `contextra-mcp`).
3. **Abhängigkeiten:** Depends on: `F3.1/F3.3` (bzw. Workspace-Basis) · Unblocks: `WP-02`, `WP-03`, `WP-04`, `contextra-mcp` (`F0.2`).
4. **Implementierungsschritte:**
   - `futures-util = "0.3"` in Root-`Cargo.toml` `[workspace.dependencies]` aufnehmen (oder `contextra-mcp/Cargo.toml:37` + `contextra-infer-ollama/Cargo.toml:37` einheitlich auf `futures-util = { workspace = true, optional = true }` ziehen).
   - `tokio` in `crates/contextra-infer-ollama/Cargo.toml:35` für `client` explizit auf minimal benötigte Features (`sync`, `time`, optional `rt`) prüfen (`R-7`: Root-`tokio` mit `default-features = false`).
   - `"crates/contextra-infer-ollama"` in Root-`Cargo.toml` `members` (Zeilen 3–24) und `[workspace.dependencies]` (Zeilen 91–110) eintragen; **nicht** in `default-members` (Zeilen 25–45) aufnehmen, damit schnelle Offline-Default-Läufe schlank bleiben (`docs/SPEC.md` §3.1).
   - `[crates.contextra-infer-ollama]` in `capabilities.toml` registrieren (`klasse = 'A'`, `ring = 'Ring 2'`, `path = "crates/contextra-infer-ollama"`, `unsafe_island = false`, `may_depend_on = ['contextra-ports', 'contextra-types']`); `capabilities.fragment.toml` als synchronisierte Kopie aktualisieren.
5. **Tests & Verifikations-Gate:**
   - `cargo check -p contextra-infer-ollama --no-default-features --locked`
   - `cargo test -p contextra-infer-ollama --no-default-features --locked`
   - `cargo test -p arch` (Layering- & `capabilities.toml`-Gate gegen §3.1)

### `WP-02` — `ContextraError` `Box<str>`-Sync (`F1.3` / `R-6`)
1. **Ziel & Referenz:** Anpassung der Fehler-Mappings an `size_of::<ContextraError>() <= 24` gemäß `docs/SPEC.md` §4 (`R-6`), §9 (`F1.3`) und `DEC-05`.
2. **Scope:**
   - **Modify:** `crates/contextra-infer-ollama/src/error.rs:49-93`.
   - **Out-of-Scope:** `OllamaError` selbst (bleibt `#[non_exhaustive]` Lokal-Enum für Klasse-A-Autarkie), `src/embedding.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01`, `F1.3` (`contextra-types` `Box<str>`-Umstellung) · Unblocks: `--all-features`-Workspace-Build nach `F1.3`.
4. **Implementierungsschritte:**
   - `From<OllamaError> for contextra_types::ContextraError` (`src/error.rs:50-72`): alle String-Payloads via `.into()` (`Box<str>`) übergeben (z. B. `InvalidInput(msg.into())`, `NotFound(msg.into())`, `Storage(msg.into())`, `PolicyViolation(msg.into())`, `Internal("circuit breaker open".into())`).
   - `From<contextra_types::ContextraError> for OllamaError` (`src/error.rs:75-93`): gematchte `Box<str>`-Payloads via `.into()` / `into_string()` sauber in `OllamaError(String)` überführen.
   - Unit-Tests für `OllamaError <-> ContextraError` Roundtrip-Varianten (inkl. `CircuitBreakerOpen`, `EgressViolation`, `Timeout`, `Network`) in `src/error.rs` ergänzen.
5. **Tests & Verifikations-Gate:**
   - `cargo test -p contextra-infer-ollama --features ports-compat --locked`
   - `cargo clippy -p contextra-infer-ollama --all-targets --all-features -- -D warnings`

### `WP-03` — `EndpointPolicy`-Feature-Parität ohne `client`-Feature
1. **Ziel & Referenz:** Identisches Konfigurations- und Serialisierungs-Layout für `OllamaConfig` / `EndpointPolicy` unabhängig vom `client`-Feature (`SPEC.md` `DEC-03`).
2. **Scope:**
   - **Modify:** `crates/contextra-infer-ollama/src/client/config.rs:3-7`, `crates/contextra-infer-ollama/src/client/policy.rs:48-56` (bzw. Re-Export in `src/client.rs:16,38`).
   - **Out-of-Scope:** `check_endpoint` HTTP-/URL-Logik (bleibt hinter `feature = "client"` / `reqwest::Url`).
3. **Abhängigkeiten:** Depends on: `WP-01` · Unblocks: Feature-konsistente Config-Deserialisierung.
4. **Implementierungsschritte:**
   - `EndpointPolicy` (`allow_remote: bool`, `allowed_remote_hosts: Vec<String>`, `allowed_unix_sockets: Vec<PathBuf>`) + `EndpointPolicy::loopback_only()` einheitlich in `client/config.rs` (oder `client/policy.rs` ohne `#[cfg(feature = "client")]` auf der Struct-Definition) bereitstellen; nur `check_endpoint` und `reqwest::Url`-Imports bleiben hinter `#[cfg(feature = "client")]`.
   - Unit-Test in `client/config.rs` für identische JSON-Serde-Roundtrips von `OllamaConfig` unter `--no-default-features` und `--features client`.
5. **Tests & Verifikations-Gate:**
   - `cargo test -p contextra-infer-ollama --no-default-features --locked`
   - `cargo test -p contextra-infer-ollama --features client --locked`

### `WP-04` — `OllamaEmbedder` `ports-compat`-Reparatur & `embed_batch`-Concurrency (`F0.2`)
1. **Ziel & Referenz:** Produktionsreife Verdrahtung von `OllamaEmbedder` (`contextra_ports::EmbeddingProvider`) und abgesichertes Batch-Splitting / Concurrency für `contextra-mcp` (`docs/SPEC.md` §3.1, §7.6, §9 `F0.2`).
2. **Scope:**
   - **Modify:** `crates/contextra-infer-ollama/src/embedding.rs:11-12, 133-210, 280-485`.
   - **Out-of-Scope:** `src/error.rs` (`WP-02`), `src/client/core.rs` (außer gezieltem Aufruf aus `embedding.rs`).
3. **Abhängigkeiten:** Depends on: `WP-01` (und `WP-02` für `--all-features` nach `F1.3`) · Unblocks: `contextra-mcp` (`ollama`-Feature in `F0.2`).
4. **Implementierungsschritte:**
   - Compile-Drift in `src/embedding.rs` beheben: `PortsBoxFuture`, `PortsEmbeddingError`, `PortsEmbeddingProvider` konsistent auf `BoxFuture`, `EmbeddingError`, `EmbeddingProvider` umstellen (oder sauber per `as`-Import binden); `self.check_and_lock_dimension(vec.len()).map_err(EmbeddingError::from)?;` in `impl EmbeddingProvider` (`Zeilen 170, 204`) korrigieren; doppelte/defekte `impl crate::traits::Embedder for OllamaEmbedder` (`Zeilen 443–485` mit nicht existenter `OllamaError::DimensionMismatch`) entfernen.
   - `OllamaEmbedder::embed_batch` (`Zeilen 133–145, 183–209`) sauber auf `MAX_BATCH_SIZE`-Chunking und konfigurierte `self.concurrency` (`futures::stream::iter(...).buffered(self.concurrency)` unter Beibehaltung der Eingabe-Reihenfolge!) umstellen, wenn mehrere Sub-Batches oder Sequenz-Fallbacks laufen.
   - Mock-HTTP-Tests in `src/embedding.rs` ergänzen: Multi-Chunk-Batch (`> MAX_BATCH_SIZE`), Parallelitätsbegrenzung (`<= concurrency` gleichzeitige In-Flight-Requests), Fehlerabbruch und Dimensions-Mismatch im Batch.
5. **Tests & Verifikations-Gate:**
   - `./scripts/verify.sh -p contextra-infer-ollama`
   - `cargo test -p contextra-infer-ollama --features client,ports-compat --locked`
   - `cargo test -p contextra-infer-ollama --all-features --locked`
   - `cargo clippy -p contextra-infer-ollama --all-targets --all-features -- -D warnings`

---

## 6. Definition of Done (DoD)

1. `contextra-infer-ollama` ist in Root-`Cargo.toml` (`members`, `[workspace.dependencies]`; exkl. `default-members`) und `capabilities.toml` (`Ring 2 / Klasse A`, `may_depend_on = ['contextra-ports', 'contextra-types']`, `unsafe_island = false`) registriert; `cargo test -p arch` ist grün.
2. Alle 4 WPs (`WP-01`..`WP-04`) sind umgesetzt; `--no-default-features`, `--features client`, `--features ports-compat` und `--all-features` kompilieren und bestehen sämtliche Tests deterministisch offline.
3. `./scripts/verify.sh -p contextra-infer-ollama` endet mit Exit-Code `0` (`fmt`, `clippy --all-targets --all-features -- -D warnings`, Tests, `cargo deny` ohne neue Ausnahmen).
4. Integration in `contextra-mcp` (`--features ollama`) und Dogfooding-Eval (`docs/SPEC.md` §8.8, §8.3) sind über `F0.2` verifiziert; `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` sind 1:1 synchronisiert.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- Kein Workspace-Member: **keine** Messung, kein Gate.
- Umfang: ≈3 033 Zeilen; `client/core.rs` 1111.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): nicht geprüft (kein Member).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Messwerkzeuge

- Mit `F0.2` Member werden, erst dann messbar.

### Struktur und Altlasten

- `client/core.rs` beim Umzug zu `contextra-infer-http` teilen.
