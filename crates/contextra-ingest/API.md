# API.md — `contextra-ingest` (externe Crate-Grenze)

> **STATUS: DEPRECATED / ZUM RÜCKBAU VORGESEHEN (`D-32`, `WP R0.3`).**
> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.2 Nr. 1, §9 `R0.3`, `D-32`, HEAD `a4dfa1e79`).
> Dieses Crate kompiliert am HEAD nicht (12 fehlende schwere Parser-Dependencies wie `lopdf`, `cfb`, `html5ever`, `calamine`, `mail-parser`) und wird in `WP R0.3` per `git rm -r crates/contextra-ingest/` entfernt.

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung (IST — obsolet):** Autarke Format-Extraktion (PDF, DOCX, PPTX, ODF, OLE, E-Mail, Tabellen, Web, Structured, Text) und strukturbewusstes Chunking auf Ring 4.
- **Verantwortung (SOLL — `D-32`):** Vollständige Entfernung des Crates (`21.039 LOC`); Ersatz durch einen schlanken UTF-8/Markdown/Code-Chunker (`<= 300 LOC`) direkt in `crates/contextra`.
- **Non-Goals:** Keine produktive Nutzung im Workspace; keine Aufnahme in `Cargo.toml` `members` oder `capabilities.toml`; keine neuen Format-Parser; kein `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Konsumenten (Workspace)
| Crate | Dep-Art | Genutzte Symbole |
|---|---|---|
| *(keine)* | – | **0 Workspace-Konsumenten** (`contextra-ingest` ist nicht in Root-`Cargo.toml` `members` gelistet). |

## 3. Exporte (Public Surface — IST am HEAD, eingefroren bis Löschung)
Alle Typen sind synchron, zustandslos (`Send + Sync` soweit keine `!Send`-Felder) und rein deterministisch ohne Persistence/Durability.

| Pfad & Signatur | Vor-/Nachbedingungen & Fehlersemantik | Concurrency & Determinismus | Konsumenten |
|---|---|---|---|
| `contextra_ingest::DocId(pub u64)` (`src/chunking/types.rs`) | `new(u64) -> Self`, `as_u64(self) -> u64`, `Display`, `From<u64>`. Keine Fehler. | `Copy + Send + Sync`, deterministisch | keine |
| `contextra_ingest::ContextChunk` / `ContextChunkLink` (`src/chunking/types.rs`) | Chunk-Container (`doc_id`, `content`, `relevance`, `token_count`, `metadata`, `contextual_prefix`, `links`). | `Send + Sync`, `serde`-serialisierbar | keine |
| `contextra_ingest::IngestError` / `LimitKind` (`src/error.rs`) | `#[non_exhaustive]` Fehler-Enum (`UnsupportedFormat`, `Encrypted`, `Corrupt`, `LimitExceeded`, `NoExtractableText`, `ParserPanic`, `Chunking`). | `Send + Sync`, `Clone + PartialEq + Eq` | keine |
| `pub mod {canonical, chunking, detect, error, extractor, format, formats, ir, limits, pipeline, registry, safe}` (`src/lib.rs`) | Submodule für Pipeline, Formaterkennung, Limits und Format-Extraktoren. | `fuzz_support` (`#[doc(hidden)]`) | keine |

**Feature-Flags (`Cargo.toml`, IST — größtenteils unauflösbar):**
`default = ["fmt-text"]`, `fmt-text`, `fmt-web`, `fmt-docx`, `fmt-pptx`, `fmt-odf`, `fmt-sheets`, `fmt-pdf`, `fmt-ole`, `fmt-email`, `fmt-structured`, `zip-container`, `xml`, `all-formats`.

## 4. Importe (Externe Abhängigkeiten)
| Quelle | Importierte Symbole | Zweck & Annahmen |
|---|---|---|
| *(Workspace)* | **keine** | Klasse-A-Restriktion; keine internen Workspace-Dependencies. |
| `serde` / `serde_json` | `Serialize`, `Deserialize`, `Value` | Chunk-/Fehler-Serialisierung und JSON-Metadaten. |
| `thiserror`, `blake3`, `unicode-segmentation` | `Error`, `blake3`, Graphem-/Wort-Segmentierung | Fehlerableitung, kanonische Hashes, Token-/Chunk-Grenzen. |
| Optionale Parser-Crates (`lopdf`, `cfb`, `html5ever`, `calamine`, `mail-parser`, `quick-xml`, `zip`, `encoding_rs`, `yaml-rust2`, `toml`, `csv`, `markup5ever_rcdom`) | Format-spezifische Decoder | **Fehlen im Workspace-`Cargo.toml`** → Buildbruch bei Aktivierung (`D-32`). |

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Eingefroren bis zur Löschung:** Keine neuen Features, keine Bugfixes an Format-Extraktoren, keine Anpassung von `Cargo.toml` zum Reparieren der 12 fehlenden Parser-Dependencies.
- **Breaking Removal (`WP R0.3`):** Das gesamte Crate wird ersatzlos aus dem Repository entfernt (`git rm -r crates/contextra-ingest/`), ohne dass Upstream-Crates brechen (0 Konsumenten).
