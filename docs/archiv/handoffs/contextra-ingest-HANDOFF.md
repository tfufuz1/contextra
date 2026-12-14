# HANDOFF `contextra-ingest`

Stand: 11.12.2026, 16:12 Uhr · HEAD nach Commit `c4e9c3fdb` (Schritt 6)

## Erledigt in dieser Sitzung

**Schritt 6 (`F0.6`, IG-10, IG-11): Rückbau.** Commit `c4e9c3fdb`, gepusht auf `main`.

- Entfernt: Chunker `Tabular` und `Structured` samt `TabularOptions`/`StructuredOptions`, die Varianten `ChunkStrategy::Tabular`/`Structured`, `chunking/stubs.rs` (mit `#[path]`), `chunking/fallback.rs` (`FallbackChunker`), `SafeZipReader` in `safe/archive.rs`, `tests/ole_support`, `tests/chunk_tabular_tests.rs`, `tests/chunk_structured_tests.rs`, `tests/fixtures/{structured,chunk_structured}`, CSV/JSON-Benches, `MODULE.md`.
- `chunking/mod.rs` bindet `prose`, `paged`, `email` als normale Module ein. Formate ohne eigene Strategie (z. B. `Csv`, `Json`) liefern `ChunkStrategy::Prose`, auch bei E-Mail-Anhängen.
- `contract_tests.rs` Test 7 prüft jetzt: Format ohne Strategie über `draft_document` ergibt dieselben Drafts wie `ProseChunker`.
- Kopfkommentare: Ring 2 statt Ring 4; `lib.rs`-Kopf und `README.md` neu und ehrlich (nur 1.0-Formate).
- Neuer Arch-Test `tests/arch/tests/arch.rs::ig10_ingest_rueckbau_bleibt_absent` (Pfade und Symbole; einmal rot gelaufen).
- Zahlen: `src/` 13 983 → 12 198 Zeilen, `pub fn` 111 → 102, Testdateien 21 → 16.

## Geprüft

- `cargo fmt`, `cargo clippy -p contextra-ingest --features all-formats --all-targets -- -D warnings`: sauber.
- Zero-Panic-Gate (`--lib`, `-F unwrap_used …`): sauber.
- `cargo test -p contextra-ingest --locked --features all-formats`: grün (Baseline vorher ebenfalls grün).
- `cargo test -p contextra-arch-tests`: `ig10…` grün. **Rot, aber fremd:** `vec_wp01_kein_allow_im_produktionscode` (`contextra-vector/src/flat.rs`) und `d94_from_wire_allowlist_gilt` (`contextra-engine` `collection/mod.rs`, `search/scope.rs`) aus nicht committeten Änderungen anderer Sessions.

## Nicht geprüft

- Fuzz-Targets nicht gebaut (eigener Workspace ohne Lockfile, Schritt 5).
- Benchmarks nicht ausgeführt; `bm_ingest` misst nur noch Markdown.

## Hinweis zur Historie

Eine parallele Session hat zeitgleich `a285bc251` (vector) committet; darin landeten 6 der hier vorgemerkten Löschungen unter `crates/contextra-ingest`. Inhaltlich ist alles auf `main`; die Historie wurde nicht umgeschrieben. **Lehre:** Löschungen erst unmittelbar vor dem eigenen Commit stagen (`git rm` erst am Ende oder `git rm --cached` vermeiden), da andere Sessions im selben Arbeitsbaum committen.

## Nächste Schritte (Reihenfolge laut PLAN §10: 2, 7, 8, 4, 9, 5, 3)

1. **Schritt 2 (`F0.4`, L): Chunker v1 in `chunk.rs`.** Test zuerst: `cjk_chunk_respects_max` (heute 2 457 Token bei Obergrenze 614, Ursache Fensterbreite `hard_limit × 4` Zeichen in `prose/split.rs` und `paged/page.rs`) und `repeated_paragraph_span` (Ursache `canon.text.find` in `chunking/mod.rs::draft_block_range`, nur noch von `email` für Anhänge genutzt). Einheit Wörter nach UAX #29 (300/450/60, 40 Wörter), `heading_path` statt `breadcrumb`, `section_id`, Spannen beim Schneiden. `chunk_cfg_version = 1`. Gegenzeile in `crates/contextra-engine/PLAN.md` §14 (`IngestChunk.section_id`).
2. **Schritt 7 (M):** `types`-Kante, `DocId`/`ContextChunk` aus `chunking/types.rs` ersetzen, `IngestError → ContextraError`.
3. **Schritt 8 (M):** IG-1 PDF-Bombe vor jedem Anschluss an `mcp`/`cli`. `validate_zip_archive` hat noch keinen Produktionsaufrufer; `SafeArchive::new` prüft fest 10 000 Einträge und ignoriert `IngestLimits` (IG-2). Grenzwerte (IG-3) brauchen SPEC- oder Registerfreigabe → Rückfrage.
4. **Schritt 4:** braucht neue Kante `ingest → sys` in `capabilities.toml` → vorher Rückfrage.

## Notizen für mich

- `FormatId` enthält bewusst weiter alle erkannten Formate: `detect` soll „XLSX erkannt, nicht unterstützt“ melden können. Erst entfernen, wenn `detect` das anders löst.
- `ResourceBudget`-Atomics (PLAN §5 Regel 5) sind noch da; sinnvoll zusammen mit Schritt 8 (ein Budget, `&mut`).
- Volltestlauf dauert > 2 min (PDF-/Proptest-Fälle bis ~45 s) → im Hintergrund starten.
- Ziel §9: höchstens 15 `pub fn`; das kommt mit `pub(crate)` in Schritt 2/7, nicht vorher.
