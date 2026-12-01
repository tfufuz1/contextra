# SPEC.md — `contextra-ingest` (interne Architektur & Entscheidungen)

> **STATUS: DEPRECATED / ZUM RÜCKBAU VORGESEHEN (`D-32`, `WP R0.3`).**
> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.2 Nr. 1, `D-32`, HEAD `a4dfa1e79`).
> Externe Grenze: `API.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Regeln: `AGENTS.md`.

## 1. Architekturentscheidungen (`DEC-xx`)
- **DEC-01 Vollständiger Rückbau statt Reparatur (`docs/SPEC.md` §3.2, `D-32`, `WP R0.3`).** `crates/contextra-ingest/` umfasst 21.039 LOC, kompiliert aufgrund von 12 fehlenden schweren Parser-Dependencies (`lopdf`, `cfb`, `html5ever`, `calamine`, `mail-parser` u. a.) nicht und hat 0 Workspace-Konsumenten. Es wird vollständig per `git rm -r crates/contextra-ingest/` entfernt.
- **DEC-02 Ersatz-Architektur in `contextra` (`D-32`).** Statt eines externen Ring-4-Formatparser-Crates erhält `crates/contextra` direkt einen schlanken, deterministischen UTF-8/Markdown/Code-Chunker (`<= 300 LOC`).
- **DEC-03 Keine Ring-0–3-Abhängigkeiten.** Das Crate bleibt bis zur Löschung vollständig isoliert (0 Workspace-Dependencies, `#![forbid(unsafe_code)]`).

## 2. Modul- & Abhängigkeitsgraph (IST am HEAD)
| Modul (`src/`) | Verantwortung | Interne Importe | Interne Exporte |
|---|---|---|---|
| `lib.rs` | Root-Fassade & Re-Exports | `chunking::types`, `error` | `DocId`, `ContextChunk`, `ContextChunkLink`, `IngestError`, `LimitKind` |
| `error.rs` | Typisierte Fehler & Limit-Kategorien | `format::FormatId` | `IngestError`, `LimitKind` |
| `limits.rs`, `safe/` | Größen-, Tiefen-, Zip-Bomb- und XML-Limits | `error`, `format` | Guard-Typen für Extraktoren |
| `format.rs`, `detect/`, `ir.rs`, `canonical.rs` | Formaterkennung, Zwischenrepräsentation, kanonischer Hash | `error`, `limits` | IR-Typen für Pipeline |
| `formats/`, `extractor.rs`, `registry.rs`, `pipeline.rs` | Format-Extraktoren & Pipeline | `error`, `format`, `ir`, `limits`, `safe` | Extraktions-Pipeline |
| `chunking/` (`types.rs`, `prose`, `tabular`, `paged`, `email`, `structured`, `fallback`) | Chunk-Typen & Chunking-Strategien | `error`, `ir` | `ContextChunk`, `ContextChunkLink`, `DocId` |
| `fuzz_support.rs` | `#[doc(hidden)]` Fuzz-Harness-Einstieg | `pipeline`, `limits` | Fuzz-Wrapper |

**Verbotene Abhängigkeiten:** Keine Abhängigkeiten auf `contextra-engine`, `contextra-store`, `contextra-ports` oder Netzwerk-/FS-I/O; kein `unsafe`.

## 3. Daten-Ownership & Zustandsmaschinen
- Zustandslose Byte-Slice-/Stream-Verarbeitung (`&[u8]` → `IR` → `Vec<ContextChunk>`).
- Alle Ressourcenlimits (`DocumentBytes`, `DecompressedBytes`, `CompressionRatio`, `ArchiveEntries`, `NestingDepth`, `XmlDepth`, `XmlEvents`, `TextBytes`, `Pages`, `TableCells`, `Chunks`, `PathLength`) fail-closed über `IngestError::LimitExceeded`.
- Keine Persistenz, kein WAL, keine Zustandsmaschine über Aufrufe hinweg.

## 4. Concurrency-, Lock- & Durability-Modell
- **Concurrency:** Rein synchron, keine Locks (`Mutex`/`RwLock`), keine Atomics, kein `tokio`. Parallelisierung liegt beim Aufrufer.
- **Durability / Tenant-Isolation:** Nicht anwendbar (reiner In-Memory-Transformator ohne Storage-Zugriff).

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Schnittstelle / Signatur | Invarianten | Aufrufer |
|---|---|---|---|---|
| Fehler-Typ | `src/error.rs` | `pub enum IngestError`, `pub enum LimitKind` | Zero-Panic, `#[non_exhaustive]` | `formats/`, `safe/`, `pipeline.rs`, `chunking/` |
| Chunk-Typen | `src/chunking/types.rs` | `DocId`, `ContextChunk`, `ContextChunkLink` | Deterministische `serde`-Typen | `chunking/`, `pipeline.rs`, `lib.rs` |
