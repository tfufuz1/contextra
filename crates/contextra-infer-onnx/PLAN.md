# PLAN.md — `contextra-infer-onnx`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-02 · Basis-HEAD: `b792f7f32` (Detail-Analyse `7c4f50b80`) · Normative Basis: `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 `D-32`, §4 `R-7`, §7.6, §8.3, §9 `F0.2`).
> Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2): `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`B-05`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`P-07`, `WP-11/12`).
> Entscheidungsregister: `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`..`D-37`) · Interne Entscheidungen `DEC-xx`: `SPEC.md` §1 · Live-Board: `STATUS.md`.

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-infer-onnx` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `B-05` · Audit `P-07`, `WP-11/12` · `SPEC` §3.1, §3.2 `D-32`, §4 `R-7` | Verwaistes Crate in Root-`Cargo.toml` (`members`, exkl. `default-members`) & `capabilities.toml` (Ring 2/A) aufnehmen; `default = []`; `ort` von `download-binaries` auf `load-dynamic` umstellen; tote Features/`reqwest` raus; `ports-compat` (`EmbeddingProvider`) | `WP-01` | `F0.2` |
| `SPEC` §7.6, `DEC-03`/`DEC-04` | `verify_path_safety` gegen externe absolute Pfade härten; Batch-`seq_len` auf `max` korrigieren + `spawn_blocking`-Vertrag für `contextra-mcp` | `WP-02`, `WP-03` | `F0.2` |

---

## 1. Baseline & Evidenz (HEAD `b792f7f32`, Basis-Analyse `7c4f50b80`)

- **Workspace-Status (`B-05`):** `contextra-infer-onnx` fehlt am HEAD `7c4f50b80` in Root-`Cargo.toml` (`members` Zeilen 3–24, `[workspace.dependencies]` Zeilen 91–110) sowie in `capabilities.toml` (nur lokales `crates/contextra-infer-onnx/capabilities.fragment.toml:1-5` vorhanden). Damit läuft das Crate nicht in der Workspace-CI (`cargo test --workspace --locked`, `tests/arch`).
- **Dependency- & Feature-Stand (`crates/contextra-infer-onnx/Cargo.toml:16-55`):**
  - `default = []` (`Cargo.toml:17`) kompiliert vollständig Pure-Rust ohne C/C++-Runtime (`FakeEmbedder`/`FakeReranker` lauffähig; `OnnxEmbedder`/`OnnxReranker` liefern `Error::Unsupported`).
  - `[dependencies.ort]` (`Cargo.toml:42-46`) aktiviert `features = ["std", "download-binaries", "tls-rustls"]` — ein Verstoß gegen `docs/SPEC.md` §3.1, §9 (`F0.2`) und `D-32`, da `download-binaries` im CI-Build Netzwerkzugriffe/Binär-Downloads auslöst statt `load-dynamic`.
  - Tote Features (`Cargo.toml:21-23, 36-40`): `inspect = []`, `experimental = []`, `download = ["dep:reqwest"]` sowie `[dependencies.reqwest]` haben **0** Referenzen in `src/` (`R-7` Supply-Chain-Hygiene).
  - `ports-compat` (`["dep:contextra-ports", "dep:contextra-types"]`) und `impl EmbeddingProvider for OnnxEmbedder` fehlen für die optionale Anbindung an `contextra-mcp` (`F0.2`).
- **Code-Audit am HEAD `7c4f50b80`:**
  - `src/config.rs:71-88`: `verify_path_safety(base, user_path)` prüft nur `Component::ParentDir` (`..`, Zeilen 72–79); falls `user_path.is_absolute()` (`Zeilen 81-82`), wird der Pfad ungeprüft zurückgegeben — externe absolute Pfade wie `/etc/passwd` außerhalb `base` werden akzeptiert.
  - `src/embedder.rs:109-112` & `src/reranker/mod.rs:88-91`: Batch-`seq_len` wird jeweils nur aus `encodings.first()` berechnet (`encodings.first().map_or(0, |enc| enc.get_ids().len()).min(...)`) statt `max` über alle Encodings im Batch. Folgt auf einen kurzen ersten Text ein längerer Text, wird dieser still abgeschnitten.
  - `src/embedder.rs:27` & `src/reranker/mod.rs:24`: Jeweils ein `Arc<parking_lot::Mutex<Session>>` serialisiert parallele Aufrufer synchron (kein `tokio` in `[dependencies]`, `spawn_blocking`-Vertrag für Async-Konsumenten).
- **Verifikationsgrenze:** Statische Prüfung am HEAD `7c4f50b80`; noch kein Cargo-Workspace-Lauf am Root, da das Crate noch nicht in Root-`Cargo.toml` `members` steht und `--features onnx` eine lokale/dynamisch geladene ONNX-Runtime (`load-dynamic`) benötigt.

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle (verifiziert am `7c4f50b80`) | Konkrete Maßnahme & Trade-off | Prio | MSA-Ref | WP |
| --- | --- | --- | --- | --- | --- | --- |
| **INF-01** | `Cargo.toml` (Crate:17–55 & Root:3–24,91–110), `capabilities.toml` | Crate fehlt in Root-`members` und `capabilities.toml` (`B-05`); `ort` nutzt `download-binaries` (`Cargo.toml:45`) statt `load-dynamic`; `ports-compat` (`EmbeddingProvider`) fehlt | Aufnahme in Root-`members` (**exkl.** `default-members` für Offline-CI) & `capabilities.toml` (Ring 2 / Klasse A); `default = []` halten; `ort` auf `load-dynamic` ohne `download-binaries` umstellen; `ports-compat` mit `impl EmbeddingProvider for OnnxEmbedder` ergänzen | **P0** | §3.1, §3.2 `D-32`, §7.6, §9 `F0.2` | `WP-01` |
| **INF-02** | `Cargo.toml:21-23, 36-40` | Tote Features `inspect`, `experimental`, `download = ["dep:reqwest"]` ohne Nutzung in `src/` | Ungenutzte Features und `[dependencies.reqwest]` vollständig entfernen (minimiert Dependency-/Advisory-Fläche nach `R-7`) | **P1** | §4 `R-7`, `DEC-05` | `WP-01` |
| **INF-03** | `src/config.rs:71-88`, `tests/model_security.rs:9-23` | `verify_path_safety` prüft nur `..`, akzeptiert beliebige externe absolute Pfade (`/etc/passwd`) | Lexikalische Pfad-Normalisierung + `starts_with(&normalized_base)`-Prüfung (und Abwehr von Präfix-Verwechslungen wie `/tmp/models_evil`); Security-Unit-Tests ergänzen | **P0** | `SPEC.md` `DEC-04` | `WP-02` |
| **INF-04** | `src/embedder.rs:27, 109-131`, `src/reranker/mod.rs:24, 88-110` | `seq_len` nutzt `encodings.first()` statt `max` über alle Encodings (stille Truncation im Batch); einzelner `Mutex<Session>` blockiert aufrufenden Thread | `seq_len` auf `max` über alle Encodings korrigieren + Padding-/Masken-Tests für heterogene Batch-Längen; synchrones Session-Modell mit `spawn_blocking`-Vertrag für Async-Aufrufer (`contextra-mcp`) absichern | **P1** | §7.6, `DEC-03` | `WP-03` |

---

## 3. Kapselung & Invarianten

- **Architekturposition (`docs/SPEC.md` §3.1, `capabilities.toml` Soll):**
  - **Ring / Klasse:** Ring 2 / Klasse A (`unsafe_island = false`, `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]` in `src/lib.rs:6-7`).
  - **Erlaubte interne Abhängigkeiten:** Ausschließlich optional hinter `feature = "ports-compat"`: `contextra-ports`, `contextra-types`. Im Default-Build (`default = []`) **0** interne Workspace-Abhängigkeiten und **0** C/C++-FFI (`ort`).
  - **Verbotene Abhängigkeiten:** Keine Imports aus Ring 1 (`contextra-store`, `contextra-checkpoint`), Ring 3 (`contextra-engine`) oder Ring 4 (`contextra`, `contextra-mcp`); **kein `tokio` in `[dependencies]`** (nur `[dev-dependencies]`); kein `unwrap`/`expect`/`panic!`/`[]` im Produktionscode (`Cargo.toml` `[workspace.lints]`, `R-1`).
- **Offline- & CI-Sicherheit (`D-32`, `R-7`):**
  - `default = []` aktiviert niemals `ort` oder native Bibliotheken.
  - `ort` unter `feature = "onnx"` nutzt ausschließlich `load-dynamic` (keine `download-binaries` im CI-Build).
- **Pfad- & Modell-Integrität (`DEC-04`):**
  - `EmbedderConfig::validate` / `RerankerConfig::validate` prüfen vor dem Laden optionale `ModelHash::{Blake3, Sha256}`-Prüfsummen.
  - `verify_path_safety(base, user_path)` verhindert sowohl `..`-Traversal als auch externe absolute Pfade außerhalb `base`.
- **Synchrones Session-Modell (`DEC-03`, `R-5`):**
  - `OnnxEmbedder` und `OnnxReranker` halten je genau ein `Arc<parking_lot::Mutex<ort::Session>>` ohne geschachtelte Locks und ohne `.await`.
  - Async-Konsumenten (`contextra-mcp`, `contextra-engine`) dürfen `EmbeddingProvider::embed` / `embed_batch` / `Reranker::score` niemals direkt auf einem Tokio-Worker-Thread blockieren lassen, sondern dispatchen über `tokio::task::spawn_blocking`.

---

## 4. Abhängigkeitsgraph (DAG) & Cross-Crate-Schnittstellen

```text
WP-01 (Workspace, capabilities.toml, ort load-dynamic, Cleanup, ports-compat)
   ├──► WP-02 (src/config.rs verify_path_safety Härtung + tests/model_security.rs)
   └──► WP-03 (embedder.rs & reranker/mod.rs Batch-seq_len max + Padding-Tests)
           │
           ▼
   F0.2: contextra-mcp (onnx-Feature mit spawn_blocking) & contextra-dev Dogfooding (§7.6, §8.3)
```

- **Strikte Dateidisjunktheit:**
  - `WP-01`: `crates/contextra-infer-onnx/Cargo.toml`, Root-`Cargo.toml`, `capabilities.toml`, `crates/contextra-infer-onnx/capabilities.fragment.toml`, `crates/contextra-infer-onnx/src/lib.rs`, `crates/contextra-infer-onnx/src/ports_compat.rs` (neu).
  - `WP-02`: `crates/contextra-infer-onnx/src/config.rs`, `crates/contextra-infer-onnx/tests/model_security.rs`.
  - `WP-03`: `crates/contextra-infer-onnx/src/embedder.rs`, `crates/contextra-infer-onnx/src/reranker/mod.rs`, `crates/contextra-infer-onnx/tests/batch_equiv.rs`.
- **Cross-Crate-Schnittstellen (`F0.2`):**
  - **`contextra-ports` / `contextra-types` (opt. `ports-compat`):** `EmbeddingProvider`, `EmbeddingError`, `BoxFuture`; Mapping `crate::error::Error -> contextra_ports::EmbeddingError` (und `ContextraError`, falls im Adapter benötigt).
  - **`contextra-mcp` (`crates/contextra-mcp/PLAN.md` `WP-03`):** Bindet `contextra-infer-onnx` optional über `feature = "onnx"` ein (`--embedder onnx`, §7.6) und kapselt die synchronen `OnnxEmbedder`/`OnnxReranker`-Aufrufe in `tokio::task::spawn_blocking` (alternativ nutzt `ports-compat` in `src/ports_compat.rs` bewusst keine eigene `tokio`-Dependency, sondern dokumentiert die `spawn_blocking`-Pflicht des Async-Servers).
  - **`contextra-dev` (Dogfooding, §7.6 & §8.3):** Kann alternativ zu Ollama lokale ONNX-Modelle via `contextra-mcp` für die ≥ 60-Query-Retrieval-Eval-Suite über 100 % Repo-Korpus speisen.

---

## 5. Disjunkte Arbeitspakete (`WP-xx`)

### `WP-01` — Workspace-, `capabilities.toml`-Integration, `ort` `load-dynamic`, Cleanup & `ports-compat` (`F0.2`)
1. **Ziel & Referenz:** Aufnahme von `contextra-infer-onnx` in den Workspace ohne CI-Binary-Download und mit optionalem `EmbeddingProvider`-Adapter gemäß `docs/SPEC.md` §3.1, §3.2 (`D-32`), §4 (`R-7`), §7.6, §9 (`F0.2`) sowie `DEC-01`, `DEC-02`, `DEC-05`.
2. **Scope:**
   - **Modify:** `crates/contextra-infer-onnx/Cargo.toml:16-55`, Root-`Cargo.toml:3-24,91-110`, `capabilities.toml`, `crates/contextra-infer-onnx/capabilities.fragment.toml:1-5`, `crates/contextra-infer-onnx/src/lib.rs:9-25`.
   - **Create:** `crates/contextra-infer-onnx/src/ports_compat.rs`.
   - **Out-of-Scope:** `src/config.rs`, `src/embedder.rs`, `src/reranker/mod.rs`, `crates/contextra-mcp/*`.
3. **Abhängigkeiten:** Depends on: `F3.1/F3.3` (bzw. Workspace-Basis) · Unblocks: `WP-02`, `WP-03`, `contextra-mcp` (`F0.2`).
4. **Implementierungsschritte:**
   - In `crates/contextra-infer-onnx/Cargo.toml`:
     - `default = []` unverändert lassen (`Cargo.toml:17`).
     - Tote Features `inspect`, `experimental`, `download` (`Zeilen 21–23`) und `[dependencies.reqwest]` (`Zeilen 36–40`) entfernen (`R-7`).
     - `[dependencies.ort]` (`Zeilen 42–46`) von `features = ["std", "download-binaries", "tls-rustls"]` auf `features = ["std", "load-dynamic"]` (ohne `download-binaries`) umstellen.
     - `ports-compat = ["dep:contextra-ports", "dep:contextra-types"]` sowie optionale Workspace-Deps `contextra-ports = { workspace = true, optional = true }` und `contextra-types = { workspace = true, optional = true }` ergänzen.
   - `"crates/contextra-infer-onnx"` in Root-`Cargo.toml` `members` (Zeilen 3–24) und `[workspace.dependencies]` (Zeilen 91–110) aufnehmen (**exkl.** `default-members` Zeilen 25–45 für schnelle Offline-CI).
   - `[crates.contextra-infer-onnx]` in `capabilities.toml` registrieren (`klasse = 'A'`, `ring = 'Ring 2'`, `path = "crates/contextra-infer-onnx"`, `unsafe_island = false`, `may_depend_on = ['contextra-ports', 'contextra-types']`); `capabilities.fragment.toml` synchronisieren.
   - In `src/ports_compat.rs` (hinter `#[cfg(feature = "ports-compat")]` in `src/lib.rs`): `impl From<crate::Error> for contextra_ports::EmbeddingError` sowie `impl contextra_ports::EmbeddingProvider for OnnxEmbedder` (und optional `FakeEmbedder`) ergänzen — ohne `tokio`-Abhängigkeit im Crate (via `Box::pin(std::future::ready(...))` mit explizitem Doc-Contract, dass Async-Konsumenten `spawn_blocking` aufrufen müssen).
5. **Tests & Verifikations-Gate:**
   - `cargo test -p contextra-infer-onnx --no-default-features --locked`
   - `cargo test -p contextra-infer-onnx --features ports-compat --locked`
   - `cargo check -p contextra-infer-onnx --features onnx,ports-compat --locked`
   - `cargo clippy -p contextra-infer-onnx --all-targets -- -D warnings`
   - `cargo test -p arch` (Layering- & `capabilities.toml`-Gate gegen §3.1)

### `WP-02` — `verify_path_safety` Härtung gegen externe absolute Pfade
1. **Ziel & Referenz:** Schließen der Path-Traversal-Lücke für externe absolute Pfade gemäß `SPEC.md` `DEC-04`.
2. **Scope:**
   - **Modify:** `crates/contextra-infer-onnx/src/config.rs:71-88`, `crates/contextra-infer-onnx/tests/model_security.rs:9-23`.
   - **Out-of-Scope:** `Cargo.toml`, `src/embedder.rs`, `src/reranker/mod.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01` · Unblocks: –.
4. **Implementierungsschritte:**
   - In `verify_path_safety(base: &Path, user_path: &Path)` (`src/config.rs:71-88`):
     - `base` und das Ergebnis (`base.join(user_path)` bzw. `user_path`) lexikalisch normalisieren (Auflösen von `Component::CurDir`, Zurückweisen von `Component::ParentDir` über `Error::SecurityViolation`).
     - Bei `user_path.is_absolute()`: ausschließlich zulassen, wenn der normalisierte Pfad innerhalb des normalisierten `base` liegt (`normalized_target.starts_with(&normalized_base)`); sonst `Err(Error::SecurityViolation(...))`. (Prüfung funktioniert auch für noch nicht auf Disk existierende Pfade).
     - Falls `base` und Ziel existieren, zusätzlich Symlink-Ausbruch über `canonicalize()` ausschließen bzw. dokumentieren.
   - Unit-Tests in `tests/model_security.rs`: relative gültige Pfade, `..`-Traversal, interner absoluter Pfad innerhalb `base` (PASS), externer absoluter Pfad `/etc/passwd` (ERR) sowie Präfix-Kollision `/tmp/models_evil/m.onnx` gegen `/tmp/models` (ERR).
5. **Tests & Verifikations-Gate:**
   - `cargo test -p contextra-infer-onnx --no-default-features --locked --test model_security`
   - `./scripts/verify.sh -p contextra-infer-onnx`

### `WP-03` — Batch-`seq_len`-Fix (`max` statt `first`) & Padding-Absicherung
1. **Ziel & Referenz:** Korrekte Batch-Tokenisierung ohne stille Truncation längerer Eingaben in `OnnxEmbedder` und `OnnxReranker` gemäß `SPEC.md` §3 und `docs/SPEC.md` §8.8.
2. **Scope:**
   - **Modify:** `crates/contextra-infer-onnx/src/embedder.rs:109-131`, `crates/contextra-infer-onnx/src/reranker/mod.rs:88-110`, `crates/contextra-infer-onnx/tests/batch_equiv.rs`.
   - **Out-of-Scope:** `src/config.rs`, `Cargo.toml`, `src/ports_compat.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01` · Unblocks: Produktionsreife Batch-Inferenz unter `--features onnx`.
4. **Implementierungsschritte:**
   - In `OnnxEmbedder::embed_batch` (`src/embedder.rs:109-112`) und `OnnxReranker::score` (`src/reranker/mod.rs:88-91`) einen gemeinsamen oder konsistenten Helper `compute_batch_seq_len(encodings, max_len)` nutzen: `encodings.iter().map(|enc| enc.get_ids().len()).max().unwrap_or(0).min(max_len)` statt `encodings.first()`.
   - Sicherstellen, dass bei `ids.len() < seq_len` in beiden Pfaden (`embedder.rs:125-130`, `reranker/mod.rs:104-109`) `input_ids` und `attention_mask` sauber mit `0` gepaddet werden und Mean-Pooling (`embedder.rs:201-213`) über `mask.get(s).copied().unwrap_or(0) == 1` Pad-Tokens ignoriert.
   - Reproduktionstests in `tests/batch_equiv.rs` (inkl. `#[cfg(feature = "onnx")]`-Test mit `tests/fixtures/{model.onnx, tokenizer.json}`): Batch `[kurz, deutlich_länger]` muss bis auf Floating-Point-Toleranz identische Embeddings/Scores zu Einzelaufrufen liefern (vor dem Fix schlägt `[kurz, lang]` fehl).
5. **Tests & Verifikations-Gate:**
   - `cargo test -p contextra-infer-onnx --no-default-features --locked`
   - `cargo test -p contextra-infer-onnx --features onnx,reranking,ports-compat --locked` (mit verfügbarer dynamischer ONNX-Runtime)
   - `./scripts/verify.sh -p contextra-infer-onnx`

---

## 6. Definition of Done (DoD)

1. `contextra-infer-onnx` ist in Root-`Cargo.toml` (`members`, `[workspace.dependencies]`; exkl. `default-members`) und `capabilities.toml` (`Ring 2 / Klasse A`, `may_depend_on = ['contextra-ports', 'contextra-types']`, `unsafe_island = false`) registriert; `cargo test -p arch` ist grün.
2. `default = []` bleibt frei von `ort`/`tokio`; `ort` nutzt `load-dynamic` ohne `download-binaries`; tote Features (`download`, `inspect`, `experimental`, `reqwest`) sind entfernt (`R-7`).
3. Alle 3 WPs (`WP-01`..`WP-03`) sind abgeschlossen: `ports-compat` (`EmbeddingProvider`), gehärtetes `verify_path_safety` und `seq_len = max(...)` in `embedder.rs`/`reranker/mod.rs` sind mit Tests belegt.
4. `./scripts/verify.sh -p contextra-infer-onnx` endet mit Exit-Code `0`; Integration in `contextra-mcp` (`--features onnx` mit `spawn_blocking`) ist in `F0.2` verifiziert; `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` sind 1:1 synchronisiert.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- Kein Workspace-Member: **keine** Messung, kein Gate.
- Umfang: ≈784 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): nicht geprüft (kein Member).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Messwerkzeuge

- Mit `F0.2` Member werden.
